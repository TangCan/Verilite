//! 激励面板（FR-GUI-22，设计 §7.7）：与属性面板按页签共用右栏一列（`ui::inspector`）。
//! 按实例路径分组列出 Clock/Reset/Enable/Input 四类源，Input 侧给 toggle 与待生效值写入（时序口径见需求 §4.6.1）。
//!
//! 实例路径由本模块从 root 向下遍历 Submodule 边生成：core 的 `graph_prefixes` 是
//! 私有的，与 `graphs::ref_count` 同理在 app 侧算；成环时按栈跳过，与 core 同口径。

use std::collections::HashMap;

use egui::Ui;
use verilite_core::{
    boundary_port_name, CircuitGraph, ClockStimulus, DiagCode, Diagnostic, Direction,
    EnableStimulus, GraphId, InstancePath, Logic4, LogicVec, Node, NodeId, NodeKind, PortKind,
    PrimitiveParams, Project, ResetStimulus,
};

use crate::bridge::{load_stimulus_vector_file, EditorHandle, SimHandle};
use crate::diag::DiagnosticSink;
use crate::ui::properties::{format_bits, parse_bits};

/// 面板分组；`Ord` 即自上而下的固定展示顺序。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Group {
    Clock,
    Reset,
    Enable,
    RootInput,
    SubInput,
}

impl Group {
    pub fn title(self) -> &'static str {
        match self {
            Group::Clock => "时钟源",
            Group::Reset => "复位源",
            Group::Enable => "使能源",
            Group::RootInput => "root 输入",
            Group::SubInput => "子图边界输入",
        }
    }
}

pub const ALL_GROUPS: [Group; 5] = [
    Group::Clock,
    Group::Reset,
    Group::Enable,
    Group::RootInput,
    Group::SubInput,
];

/// 一行 = 一个实例路径上的一个可激励节点。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub group: Group,
    pub path: InstancePath,
    pub graph: GraphId,
    pub node: NodeId,
    /// 所属实例的 Clock-kind 边界在父图无驱动：该实例时序逻辑不推进（需求 §4.6.5、FR-GUI-22）。
    pub clock_idle: bool,
}

/// root 视角下全部可激励源，按 (分组, 路径) 排序。同一子图多次实例化 → 每份路径各一行。
pub fn rows(project: &Project) -> Vec<Row> {
    let mut out = Vec::new();
    let mut prefix = Vec::new();
    let mut stack = vec![project.root];
    collect(
        project,
        project.root,
        &mut prefix,
        false,
        &mut stack,
        &mut out,
    );
    out.sort_by_key(|r| (r.group, r.path.to_string()));
    out
}

/// 图内节点 id 升序：与 core `graph_prefixes` 的遍历口径一致（`HashMap` 本身无序）。
/// 不能用 `emission_order`——它只排源节点与边界节点，Submodule 不在里面。
fn ids(g: &CircuitGraph) -> Vec<NodeId> {
    let mut v: Vec<NodeId> = g.nodes.keys().copied().collect();
    v.sort_unstable();
    v
}

/// `prefix` 是当前实例链（不含本节点名），`idle` 是本图这次实例化的时钟是否饿着。
fn collect(
    project: &Project,
    graph: GraphId,
    prefix: &mut Vec<String>,
    idle: bool,
    stack: &mut Vec<GraphId>,
    out: &mut Vec<Row>,
) {
    let Some(g) = project.graphs.get(&graph) else {
        return;
    };
    for id in ids(g) {
        let Some(n) = g.nodes.get(&id) else { continue };
        let group = match n.kind {
            NodeKind::Clock => Group::Clock,
            NodeKind::Reset => Group::Reset,
            NodeKind::Enable => Group::Enable,
            NodeKind::Input => {
                if graph == project.root {
                    Group::RootInput
                } else {
                    Group::SubInput
                }
            }
            NodeKind::Submodule(r) => {
                if stack.contains(&r.graph) || !project.graphs.contains_key(&r.graph) {
                    continue;
                }
                prefix.push(n.name.clone());
                stack.push(r.graph);
                collect(
                    project,
                    r.graph,
                    prefix,
                    instance_clock_idle(project, (graph, id), r.graph),
                    stack,
                    out,
                );
                stack.pop();
                prefix.pop();
                continue;
            }
            _ => continue,
        };
        let mut here = prefix.clone();
        here.push(n.name.clone());
        let clock_idle = group == Group::SubInput && idle;
        out.push(Row {
            group,
            path: InstancePath(here),
            graph,
            node: id,
            clock_idle,
        });
    }
}

fn port_kind(n: &Node) -> Option<PortKind> {
    match n.params {
        PrimitiveParams::Boundary { port_kind } => Some(port_kind),
        _ => None,
    }
}

/// 该实例的时钟是否饿着：子图有 Clock-kind 边界，而父图里一个都没驱动。
/// 驱动与否按实例判定，不按边界判定（需求 §4.6.5：饿着的是整个实例的时序逻辑）。
fn instance_clock_idle(project: &Project, parent: (GraphId, NodeId), child: GraphId) -> bool {
    let Some(g) = project.graphs.get(&child) else {
        return false;
    };
    let mut has_clock_boundary = false;
    for id in ids(g) {
        let Some(n) = g.nodes.get(&id) else { continue };
        if n.kind != NodeKind::Input || port_kind(n) != Some(PortKind::Clock) {
            continue;
        }
        has_clock_boundary = true;
        if is_driven(project, parent.0, parent.1, boundary_port_name(n)) {
            return false;
        }
    }
    has_clock_boundary
}

/// 父图里名字对得上的那个输入端口是否有连线驱动。实例缺少该端口同样算无驱动
/// （实例化之后才加到子图里的边界节点就是这种）。
fn is_driven(project: &Project, parent: GraphId, inst: NodeId, port: &str) -> bool {
    let Some(g) = project.graphs.get(&parent) else {
        return false;
    };
    let Some(node) = g.nodes.get(&inst) else {
        return false;
    };
    node.ports.iter().any(|pid| match g.ports.get(pid) {
        Some(p) if p.direction == Direction::In && p.name == port => {
            g.wires.values().any(|w| w.to == (inst, *pid))
        }
        _ => false,
    })
}

/// 图内声明顺序上的第一个 Clock——无 `clock` 条目时它的 primary 为真（§7.6 同口径）。
fn first_clock(project: &Project, graph: GraphId) -> Option<NodeId> {
    let g = project.graphs.get(&graph)?;
    ids(g)
        .into_iter()
        .find(|id| g.nodes[id].kind == NodeKind::Clock)
}

fn clock_view(project: &Project, row: &Row) -> ClockStimulus {
    project
        .stimulus
        .clock
        .get(&row.path)
        .cloned()
        .unwrap_or(ClockStimulus {
            period_cycles: 1,
            primary: first_clock(project, row.graph) == Some(row.node),
            running: true,
        })
}

/// root 是否有时钟：决定 Input toggle 走「下一沿」还是「立即生效」（需求 §4.6.1）。
fn root_has_primary_clock(project: &Project) -> bool {
    let Some(g) = project.graphs.get(&project.root) else {
        return false;
    };
    let mut seen = false;
    for id in ids(g) {
        let Some(n) = g.nodes.get(&id) else { continue };
        if n.kind != NodeKind::Clock {
            continue;
        }
        match project
            .stimulus
            .clock
            .get(&InstancePath::root(n.name.clone()))
        {
            Some(c) => {
                if c.primary {
                    return true;
                }
            }
            // 首个无条目的 Clock 即 primary，后续无条目的不算。
            None if !seen => return true,
            None => {}
        }
        seen = true;
    }
    false
}

/// toggle 只在当前明确为 1 时置 0，其余（含 x/z 与无条目）置 1：让第一次按下可见。
fn flip(b: Logic4) -> Logic4 {
    if b == Logic4::One {
        Logic4::Zero
    } else {
        Logic4::One
    }
}

fn toggled(cur: Option<&LogicVec>) -> LogicVec {
    let Some(v) = cur else {
        return LogicVec::from_slice(&[Logic4::One]);
    };
    let mut bits: Vec<Logic4> = v.bits.iter().copied().collect();
    if let Some(lsb) = bits.first_mut() {
        *lsb = flip(*lsb);
    } else {
        bits.push(Logic4::One);
    }
    LogicVec::from_slice(&bits)
}

pub struct Stimulus {
    vector_path: String,
    loaded_vector: Option<(u64, String)>,
    /// Input 待生效值的编辑草稿。提交失败时保留，正是要用户改这一个字段。
    drafts: HashMap<InstancePath, String>,
    /// 周期拖动中的中间值：每帧都从内核重读的话，松手帧只剩最后一小步增量。
    periods: HashMap<InstancePath, u64>,
}

impl Stimulus {
    pub fn new() -> Self {
        Self {
            vector_path: String::new(),
            loaded_vector: None,
            drafts: HashMap::new(),
            periods: HashMap::new(),
        }
    }

    pub fn forget_project(&mut self) {
        self.loaded_vector = None;
        self.drafts.clear();
        self.periods.clear();
    }

    pub fn show(
        &mut self,
        ui: &mut Ui,
        editor: &mut EditorHandle,
        sim: &mut Option<SimHandle>,
        sink: &mut DiagnosticSink,
    ) {
        ui.strong("激励序列（.vvec）");
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.vector_path)
                    .desired_width(160.0)
                    .hint_text("vector path"),
            );
            if ui.button("加载向量").clicked() {
                if let Some(status) =
                    load_stimulus_vector_file(&self.vector_path, editor, sim, sink)
                {
                    self.loaded_vector = Some((status.base_tick, self.vector_path.clone()));
                }
            }
        });
        ui.weak("UTF-8：@相对tick [实例/路径] MSB-first位串；只驱动 Input，加载不自动运行");
        if let (Some((base, path)), Some(status)) = (
            &self.loaded_vector,
            sim.as_ref().and_then(SimHandle::stimulus_vector_status),
        ) {
            ui.strong(format!(
                "{} · 基 tick {base} · 剩余 {}/{} · 至 tick {}",
                path, status.remaining, status.total, status.end_tick
            ));
        }
        ui.separator();
        let all = rows(editor.project());
        let timed = root_has_primary_clock(editor.project());
        egui::ScrollArea::vertical().show(ui, |ui| {
            for group in ALL_GROUPS {
                ui.strong(group.title());
                let picked: Vec<&Row> = all.iter().filter(|r| r.group == group).collect();
                if picked.is_empty() {
                    ui.weak("（无）");
                }
                for row in picked {
                    match group {
                        Group::Clock => self.clock_row(ui, editor, row),
                        Group::Reset => reset_row(ui, editor, row),
                        Group::Enable => enable_row(ui, editor, row),
                        Group::RootInput | Group::SubInput => {
                            self.input_row(ui, editor, sink, row, timed)
                        }
                    }
                }
                ui.separator();
            }
        });
        sink.push_many(editor.take_diagnostics());
    }

    fn input_row(
        &mut self,
        ui: &mut Ui,
        editor: &mut EditorHandle,
        sink: &mut DiagnosticSink,
        row: &Row,
        timed: bool,
    ) {
        let stored = editor.project().stimulus.inputs.get(&row.path).cloned();
        let mut draft = self
            .drafts
            .get(&row.path)
            .cloned()
            .unwrap_or_else(|| stored.as_ref().map(format_bits).unwrap_or_default());
        let mut write = false;
        let mut toggle = false;
        // 路径独占一行：280px 的右栏放不下「路径 + 字段」一行。
        ui.label(row.path.to_string());
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut draft)
                    .desired_width(48.0)
                    .hint_text("x"),
            );
            if ui.button("写入").clicked() {
                write = true;
            }
            if ui.button("toggle").clicked() {
                toggle = true;
            }
        });
        ui.weak(if row.group == Group::SubInput {
            if row.clock_idle {
                "该实例时序逻辑不推进"
            } else {
                "沿父实例时钟生效"
            }
        } else if timed {
            "下一主时钟上升沿生效"
        } else {
            "立即生效（图内无主时钟）"
        });

        if toggle {
            let next = toggled(stored.as_ref());
            draft = format_bits(&next);
            let _ = editor.editor().set_input(row.path.clone(), next);
        }
        if write {
            match parse_bits(&draft) {
                Ok(v) => {
                    draft = format_bits(&v);
                    let _ = editor.editor().set_input(row.path.clone(), v);
                }
                Err(msg) => sink.push(Diagnostic::error(DiagCode::ParamInvalid, msg)),
            }
        }
        // 语法失败的草稿也留着：报错正是要用户改这一个字段。
        self.drafts.insert(row.path.clone(), draft);
    }

    fn clock_row(&mut self, ui: &mut Ui, editor: &mut EditorHandle, row: &Row) {
        let cur = clock_view(editor.project(), row);
        let mut period = self
            .periods
            .get(&row.path)
            .copied()
            .unwrap_or(cur.period_cycles);
        let mut primary = cur.primary;
        let mut running = cur.running;
        let mut dragging = false;
        ui.label(row.path.to_string());
        ui.horizontal(|ui| {
            ui.label("周期");
            let resp = ui.add(egui::DragValue::new(&mut period).speed(1.0));
            dragging = resp.dragged();
            ui.checkbox(&mut primary, "primary");
            ui.checkbox(&mut running, "运行");
        });
        if dragging {
            // 拖动期间只攒中间值：逐帧提交会把撤销栈刷成一串像素步长。
            self.periods.insert(row.path.clone(), period);
            return;
        }
        if let Some(p) = self.periods.remove(&row.path) {
            period = p;
        }
        if period != cur.period_cycles || primary != cur.primary || running != cur.running {
            let next = ClockStimulus {
                period_cycles: period.max(1),
                primary,
                running,
            };
            let _ = editor.editor().set_clock(row.path.clone(), next);
        }
    }
}

impl Default for Stimulus {
    fn default() -> Self {
        Self::new()
    }
}

fn reset_row(ui: &mut Ui, editor: &mut EditorHandle, row: &Row) {
    let cur = editor
        .project()
        .stimulus
        .reset
        .get(&row.path)
        .cloned()
        // 默认给非激活电平（需求 §4.6.9）。
        .unwrap_or(ResetStimulus {
            active_low: false,
            value: Logic4::Zero,
        });
    let mut active_low = cur.active_low;
    let mut value = cur.value;
    ui.label(row.path.to_string());
    ui.horizontal(|ui| {
        ui.checkbox(&mut active_low, "低有效");
        ui.label("值");
        logic_picker(ui, &mut value);
    });
    if active_low != cur.active_low || value != cur.value {
        let _ = editor
            .editor()
            .set_reset(row.path.clone(), ResetStimulus { active_low, value });
    }
}

fn enable_row(ui: &mut Ui, editor: &mut EditorHandle, row: &Row) {
    let cur = editor
        .project()
        .stimulus
        .enable
        .get(&row.path)
        .cloned()
        .unwrap_or(EnableStimulus { value: Logic4::One });
    let mut value = cur.value;
    ui.label(row.path.to_string());
    ui.horizontal(|ui| {
        ui.label("值");
        logic_picker(ui, &mut value);
    });
    if value != cur.value {
        let _ = editor
            .editor()
            .set_enable(row.path.clone(), EnableStimulus { value });
    }
}

fn logic_picker(ui: &mut Ui, value: &mut Logic4) {
    for (bit, text) in [
        (Logic4::Zero, "0"),
        (Logic4::One, "1"),
        (Logic4::X, "x"),
        (Logic4::Z, "z"),
    ] {
        ui.selectable_value(value, bit, text);
    }
}
