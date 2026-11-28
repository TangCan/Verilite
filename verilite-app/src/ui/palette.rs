//! 节点调色板（需求 §7.9 唯一清单、FR-GUI-02；P1 运算 9 种见 FR-GUI-21）。

use egui::Ui;
use verilite_core::{GraphId, NodeKind, PrimitiveParams, Project};

/// P0 核心 20 种，顺序与需求 §7.9 表一致。
pub const P0_KINDS: [NodeKind; 20] = [
    NodeKind::Input,
    NodeKind::Output,
    NodeKind::Const,
    NodeKind::Dff,
    NodeKind::Lut,
    NodeKind::Clock,
    NodeKind::Reset,
    NodeKind::Enable,
    NodeKind::Add,
    NodeKind::Sub,
    NodeKind::And,
    NodeKind::Or,
    NodeKind::Xor,
    NodeKind::Not,
    NodeKind::LogicNot,
    NodeKind::Mux,
    NodeKind::Slice,
    NodeKind::Concat,
    NodeKind::Resize,
    NodeKind::Submodule(verilite_core::SubmoduleRef { graph: 0 }),
];

/// 拖拽载荷：调色板 → 画布。
#[derive(Clone, Copy)]
pub struct PaletteItem(pub NodeKind);

/// P1 运算 9 种（需求 §1.2 的 P1 表、FR-GUI-21）。
///
/// 不计入需求 §7.9 的「P0 核心 20 种」，故 `P0_KINDS` 与 A10 的「20 种」口径都不因它变动。
pub const P1_KINDS: [NodeKind; 9] = [
    NodeKind::Mul,
    NodeKind::Shl,
    NodeKind::Shr,
    NodeKind::Eq,
    NodeKind::Neq,
    NodeKind::Lt,
    NodeKind::Le,
    NodeKind::Gt,
    NodeKind::Ge,
];

pub const BEHAVIOR_KINDS: [NodeKind; 2] = [NodeKind::Bram, NodeKind::Dsp];

/// FR-CG-15：Clock/Reset/Enable 只允许存在于 root，子图调色板不提供这三类。
///
/// 清单 = P0 的 20 种（过滤后）+ P1 的 9 种 + 阶段 4 行为节点 2 种：root 31 项、子图 28 项。
pub fn kinds_for(project: &Project, graph: GraphId) -> Vec<NodeKind> {
    let is_root = project.root == graph;
    P0_KINDS
        .iter()
        .copied()
        .filter(|k| is_root || !matches!(k, NodeKind::Clock | NodeKind::Reset | NodeKind::Enable))
        .chain(P1_KINDS)
        .chain(BEHAVIOR_KINDS)
        .collect()
}

/// 新节点的默认参数：必须让 `add_node` 生成的端口自洽，否则拖出即报错。
pub fn default_params(kind: NodeKind) -> PrimitiveParams {
    use verilite_core::{Edge, Logic4, LogicVec, PortKind, ResetKind, ResizeMode};
    match kind {
        NodeKind::Input | NodeKind::Output => PrimitiveParams::Boundary {
            port_kind: PortKind::Data,
        },
        NodeKind::Const => PrimitiveParams::Const(LogicVec::filled(1, Logic4::Zero)),
        NodeKind::Bram => PrimitiveParams::Bram {
            depth: 16,
            width: 8,
        },
        NodeKind::Dsp => PrimitiveParams::Dsp { width: 8 },
        NodeKind::Lut => PrimitiveParams::Lut {
            n_inputs: 2,
            table: vec![Logic4::Zero; 4],
        },
        NodeKind::Dff => PrimitiveParams::Dff {
            edge: Edge::Posedge,
            reset: ResetKind::None,
            enable: false,
            init: LogicVec::filled(1, Logic4::Zero),
            reset_value: None,
        },
        NodeKind::Slice => PrimitiveParams::Slice { msb: 0, lsb: 0 },
        NodeKind::Concat => PrimitiveParams::Concat {
            widths: [1, 1].into_iter().collect(),
        },
        NodeKind::Resize => PrimitiveParams::Resize {
            target_width: 1,
            mode: ResizeMode::ZeroExtend,
        },
        _ => PrimitiveParams::None,
    }
}

pub fn kind_label(kind: NodeKind) -> &'static str {
    match kind {
        NodeKind::Input => "Input",
        NodeKind::Output => "Output",
        NodeKind::Const => "Const",
        NodeKind::Clock => "Clock",
        NodeKind::Reset => "Reset",
        NodeKind::Enable => "Enable",
        NodeKind::Dff => "DFF",
        NodeKind::Bram => "BRAM",
        NodeKind::Dsp => "DSP",
        NodeKind::Lut => "LUT",
        NodeKind::Add => "Add",
        NodeKind::Sub => "Sub",
        NodeKind::And => "And",
        NodeKind::Or => "Or",
        NodeKind::Xor => "Xor",
        NodeKind::Not => "Not",
        NodeKind::LogicNot => "LogicNot",
        NodeKind::Mux => "Mux",
        NodeKind::Slice => "Slice",
        NodeKind::Concat => "Concat",
        NodeKind::Resize => "Resize",
        NodeKind::Mul => "Mul",
        NodeKind::Shl => "Shl",
        NodeKind::Shr => "Shr",
        NodeKind::Eq => "Eq",
        NodeKind::Neq => "Neq",
        NodeKind::Lt => "Lt",
        NodeKind::Le => "Le",
        NodeKind::Gt => "Gt",
        NodeKind::Ge => "Ge",
        NodeKind::Submodule(_) => "Submodule",
    }
}

/// 远档 LOD 的信号色：按节点在电路中的角色分类（§7.7「轮廓+信号色」）。
pub fn role_color(kind: NodeKind) -> egui::Color32 {
    match kind {
        NodeKind::Clock | NodeKind::Reset | NodeKind::Enable => egui::Color32::from_rgb(90, 70, 30),
        NodeKind::Input | NodeKind::Output => egui::Color32::from_rgb(35, 60, 90),
        NodeKind::Dff | NodeKind::Bram => egui::Color32::from_rgb(65, 45, 85),
        NodeKind::Submodule(_) => egui::Color32::from_rgb(30, 70, 65),
        _ => egui::Color32::from_rgb(48, 48, 52),
    }
}

/// 下一个可用的默认节点名：`<kind 小写>_<n>`，避开图内已用名。
pub fn fresh_name(project: &Project, graph: GraphId, kind: NodeKind) -> String {
    let base = kind_label(kind).to_ascii_lowercase();
    let used: std::collections::HashSet<&str> = project
        .graphs
        .get(&graph)
        .map(|g| g.nodes.values().map(|n| n.name.as_str()).collect())
        .unwrap_or_default();
    let mut n = 0;
    loop {
        let candidate = format!("{base}_{n}");
        if !used.contains(candidate.as_str()) {
            return candidate;
        }
        n += 1;
    }
}

pub fn show(ui: &mut Ui, project: &Project, graph: GraphId) {
    ui.heading("调色板");
    ui.separator();
    egui::ScrollArea::vertical().show(ui, |ui| {
        for kind in kinds_for(project, graph) {
            let label = kind_label(kind);
            // 默认 button 只有 click sense，不足以触发 egui 的拖拽载荷。
            let response = ui.add(egui::Button::new(label).sense(egui::Sense::click_and_drag()));
            if response.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
            }
            response.dnd_set_drag_payload(PaletteItem(kind));
        }
    });
}
