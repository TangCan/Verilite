//! 积木画布：`CircuitGraph` 与 `egui-snarl` 的双向同步（设计 §7.7）。

use std::collections::{HashMap, HashSet};

use egui::{Pos2, Ui};
use egui_snarl::ui::{BackgroundPattern, PinInfo, SnarlPin, SnarlStyle, SnarlViewer};
use egui_snarl::{InPin, InPinId, NodeId as SnarlNodeId, OutPin, OutPinId, Snarl};
use verilite_core::{
    CircuitGraph, Direction, GraphId, NodeId, NodeKind, PortId, Project, SharedInstancePath,
    SignalId, SubmoduleRef, WireId,
};

use crate::bridge::{EditorHandle, SimHandle};
use crate::ui::echo;
use crate::ui::minimap::Minimap;
use crate::ui::palette::{self, PaletteItem};
use crate::ui::properties;

/// 本帧动过的节点（`Control::active`）的描边色（FR-GUI-08 活跃节点高亮）。
/// 与五档取值色和 pending 提示色都不同：高亮说的是「谁在动」，不是「现在是什么」。
pub const ACTIVE_TINT: egui::Color32 = egui::Color32::from_rgb(90, 210, 230);

/// 编辑期多驱动冲突端口的引脚色（FR-SIM-13、§7.5「GUI 高亮冲突端口」）。
/// 与 `ACTIVE_TINT` 的青色和取值色都分开：冲突说的是「这一头接多了」，不是「这一头在动」。
pub const MULTI_DRIVER_TINT: egui::Color32 = egui::Color32::from_rgb(240, 130, 45);

/// 冲突端口标签的后缀。远档不画端口名（§7.7 LOD 三档），标记只在中/近档出现，
/// 远档靠引脚色表达同一件事——连接保留、不阻止，只是标出来。
pub const MULTI_DRIVER_MARK: &str = " ⚠";

/// snarl 侧节点：持 core `NodeId` 与该方向内的端口顺序，pin 序号即此 Vec 下标。
#[derive(Clone)]
pub struct CanvasNode {
    pub id: NodeId,
    pub inputs: Vec<PortId>,
    pub outputs: Vec<PortId>,
}

/// §7.7 LOD 三档。阈值 0.4 / 1.2 是需求侧口径，不得在别处另立。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lod {
    Far,
    Mid,
    Near,
}

impl Lod {
    pub fn from_scale(scale: f32) -> Self {
        if scale < 0.4 {
            Lod::Far
        } else if scale < 1.2 {
            Lod::Mid
        } else {
            Lod::Near
        }
    }
}

pub struct Canvas {
    snarl: Snarl<CanvasNode>,
    style: SnarlStyle,
    index: HashMap<NodeId, SnarlNodeId>,
    shown_graph: Option<GraphId>,
    selected: Option<NodeId>,
    /// viewer 回调内捕获的世界→屏幕变换；帧结束后查不到（§14.1 C-3）。
    transform: Option<(f32, egui::Vec2)>,
    rendered: usize,
    /// 上一帧各节点的世界矩形，由 `final_node_rect` 收集，供命中测试用。
    node_rects: Vec<(NodeId, egui::Rect)>,
    /// 本帧按下时的屏幕位置与命中节点，留到释放帧判定点击。
    press: Option<(egui::Pos2, Option<NodeId>)>,
    /// 上一帧画布占用的屏幕矩形（观测口径）：无头测试靠它把缩放锚点落在内容上。
    area: Option<egui::Rect>,
    /// 拖拽途中暂存的节点位置，松手那帧才一次性写回内核。
    pending_moves: HashMap<NodeId, [f32; 2]>,
    /// 波形聚焦：上一帧被点中的连线驱动端所属 net（FR-GUI-11「选中连线后聚焦」）。
    focus: Option<SignalId>,
    /// 本帧画出的连线取值片：`(net, 屏幕矩形)`，既是回显的观测口径，也是点击命中的靶子。
    echo_rects: Vec<(SignalId, egui::Rect)>,
    /// 工程代际：换工程时递增，与 `graph` 一起组成视口存储键（§14.1 C-11 / §15 D-13）。
    /// 根图 id 恒为 0，只用图 id 做键会让新工程读回上一份的缩放。
    epoch: u64,
    /// 本帧双击命中的 Submodule 实例所指子图，等调用方换图（FR-GUI-12）。
    /// 与 `ui::diag` 的 pending 定位同一口径：画布收输入、app 改 `current_graph`。
    pending_enter: Option<GraphId>,
    /// 上一次画布按下的 `(节点, 时刻)`，双击进入的判据用它算间隔。
    last_press: Option<(NodeId, f64)>,
    /// 成组选中的节点（Shift+点击逐个加入，再点一次移出），封装子模块的入参（FR-GUI-18）。
    /// 与 `selected` 分开存：属性面板只管单选，成组不该把用户正在编辑的属性带走。
    group: Vec<NodeId>,
    /// 本帧的编辑期多驱动冲突端口集合（FR-SIM-13、§7.5「GUI 高亮冲突端口」）。
    /// 每帧从当前图重算，判定与 `check_graph` 的 `MultiDriver` Warning 同源。
    conflicts: HashSet<(NodeId, PortId)>,
    minimap: Minimap,
}

impl Canvas {
    pub fn new() -> Self {
        // 默认 max_scale=2.0 会顶住 LOD 近景档（§7.7 要求 scale≥1.2 可达且有余量）。
        let style = SnarlStyle {
            min_scale: Some(0.1),
            max_scale: Some(4.0),
            ..SnarlStyle::new()
        };
        Self {
            snarl: Snarl::new(),
            style,
            index: HashMap::new(),
            shown_graph: None,
            selected: None,
            transform: None,
            rendered: 0,
            node_rects: Vec::new(),
            press: None,
            area: None,
            pending_moves: HashMap::new(),
            focus: None,
            echo_rects: Vec::new(),
            epoch: 0,
            pending_enter: None,
            last_press: None,
            group: Vec::new(),
            conflicts: HashSet::new(),
            minimap: Minimap::default(),
        }
    }

    /// 换工程后重建：snarl 索引、视口变换与暂存位置都属于旧模型（§14.1 C-9 / C-11）。
    /// 代际递增把 egui memory 里的旧视口键整体换掉——根图 id 在新工程里还是 0，
    /// 不换代际就会读回上一份工程的缩放（§15 D-13）。
    pub fn reset_view(&mut self) {
        let epoch = self.epoch + 1;
        *self = Self::new();
        self.epoch = epoch;
    }

    pub fn node_count(&self) -> usize {
        self.index.len()
    }

    pub fn wire_count(&self) -> usize {
        self.snarl.wires().count()
    }

    /// 本帧被判为多驱动冲突的目的端口数（FR-SIM-13 的画布观测口径）。
    pub fn conflict_count(&self) -> usize {
        self.conflicts.len()
    }

    pub fn selected(&self) -> Option<NodeId> {
        self.selected
    }

    pub fn select(&mut self, id: Option<NodeId>) {
        self.selected = id;
        self.group.clear();
    }

    /// 成组选中的节点，按点击顺序。
    pub fn group(&self) -> &[NodeId] {
        &self.group
    }

    /// 封装的入参（FR-GUI-18）：成组优先，没成组就是单选的那一个。
    pub fn selected_set(&self) -> Vec<NodeId> {
        if self.group.is_empty() {
            self.selected.into_iter().collect()
        } else {
            self.group.clone()
        }
    }

    /// 双击进入子图的意图（FR-GUI-12 / §7.7）：取走即清，换图由调用方做。
    pub fn take_enter(&mut self) -> Option<GraphId> {
        self.pending_enter.take()
    }

    /// 波形面板的聚焦来源：上一帧点中的连线所属 net。
    pub fn focus(&self) -> Option<SignalId> {
        self.focus
    }

    /// 本帧画出的连线取值片数（FR-GUI-08 回显的观测口径）。
    pub fn echo_chip_count(&self) -> usize {
        self.echo_rects.len()
    }

    /// LOD 分档用的缩放比（§14.1 C-3）。
    pub fn scale(&self) -> f32 {
        self.transform.map(|(s, _)| s).unwrap_or(1.0)
    }

    pub fn lod(&self) -> Lod {
        Lod::from_scale(self.scale())
    }

    /// 上一帧真正进入 viewer 回调的节点数。与 `node_count()`（挂载数）相等即证明
    /// 每帧只重绘挂载集合，视口裁剪的代价没有回流到未挂载节点上（§11.2 B1）。
    pub fn rendered_node_count(&self) -> usize {
        self.rendered
    }

    /// 当前挂载进 snarl 的节点（视口裁剪后的集合）。
    pub fn mounted_ids(&self) -> Vec<NodeId> {
        let mut v: Vec<NodeId> = self.index.keys().copied().collect();
        v.sort_unstable();
        v
    }

    /// 上一帧画布占用的屏幕矩形；首帧之前是 `None`。
    pub fn area(&self) -> Option<egui::Rect> {
        self.area
    }

    pub fn minimap_rect(&self) -> Option<egui::Rect> {
        self.minimap.panel()
    }

    pub fn minimap_node_count(&self) -> usize {
        self.minimap.node_count()
    }

    pub fn minimap_wire_count(&self) -> usize {
        self.minimap.wire_count()
    }

    pub fn minimap_node_rect(&self, id: NodeId) -> Option<egui::Rect> {
        self.minimap.node_rect(id)
    }

    pub fn minimap_viewport_rect(&self) -> Option<egui::Rect> {
        self.minimap.viewport_rect()
    }

    pub fn world_viewport(&self) -> Option<egui::Rect> {
        self.minimap.world_viewport()
    }

    /// 屏幕点 → 世界点（§14.1 C-4：viewer 内的 `Ui` 已是世界坐标，落点须自己换算）。
    pub fn world_at(&self, screen: Pos2) -> Pos2 {
        let (scale, translation) = self.transform.unwrap_or((1.0, egui::Vec2::ZERO));
        (screen - translation) / scale
    }

    /// 视口世界矩形，外扩一屏。`None` 表示还没有变换（图的首帧），
    /// 此时必须全量挂载，否则 snarl 的 auto-fit 只看得到被裁掉的那部分。
    fn visible_world(&self, screen: egui::Rect) -> Option<egui::Rect> {
        self.transform?;
        let view = egui::Rect::from_two_pos(self.world_at(screen.min), self.world_at(screen.max));
        Some(view.expand2(view.size()))
    }

    /// 先 core→snarl 同步，再渲染，最后 snarl→core 回写。
    ///
    /// `sim` 与 `active` 是只读旁路：仿真回显取的是**已应用网表**的值（FR-GUI-08），
    /// 画布既不步进也不改句柄，故与 `editor` 的可变借用互不相干。
    pub fn show(
        &mut self,
        ui: &mut Ui,
        editor: &mut EditorHandle,
        sim: Option<&SimHandle>,
        active: &HashSet<SharedInstancePath>,
        graph: GraphId,
    ) {
        if self.shown_graph != Some(graph) {
            self.snarl = Snarl::new();
            self.index.clear();
            self.shown_graph = Some(graph);
            self.selected = None;
            // 每张图的 auto-fit 缩放互不相干；留着上一张的变换会让首帧错误裁剪。
            self.transform = None;
            self.pending_moves.clear();
            // 聚焦的是 net ID，换图后同一 ID 属于另一张网表，留着会把波形指到别处。
            self.focus = None;
            // 双击进入的那一按留在 `press` 里：换图后紧跟的释放帧会拿父图的节点 ID
            // 去选子图里的同号节点（ID 是工程级计数，跨图会撞）。
            self.press = None;
            // 双击的两击必须在同一张图的同一节点上：留着上一张图的按下会让跨图的两击连成进入。
            self.last_press = None;
            // 成组同理：节点 ID 跨图会撞，留着上一张图的组等于把封装目标指到别的图上。
            self.group.clear();
            self.minimap.clear_graph();
        }

        // snarl 不给节点做视口裁剪（实测 500 节点全量进入 viewer 回调），
        // §11.2 B1 只能由挂载集合自己控制。
        let rect = ui.max_rect();
        self.area = Some(rect);
        let view = self.visible_world(rect);
        let mounted = match editor.project().graphs.get(&graph) {
            Some(g) => self.mount_set(g, view),
            None => HashSet::new(),
        };
        self.sync_from_core(editor.project(), graph, &mounted);

        // 冲突集合按当前图的模型重算，不缓存到编辑动作上：§7.5 的编辑期判定只有
        // `validate::multi_driven_ports` 一处，画布高亮与诊断面板的 MultiDriver Warning
        // 共用同一份，两边不可能漂移（连线本帧回写，故高亮在下一帧落地）。
        self.conflicts = match editor.project().graphs.get(&graph) {
            Some(g) => verilite_core::validate::multi_driven_ports(g)
                .into_iter()
                .collect(),
            None => HashSet::new(),
        };

        // egui 默认把 label 变成可选中文本，其拖拽选区会吞掉 snarl 的节点拖动（§14.1 C-1）。
        ui.style_mut().interaction.selectable_labels = false;

        let mut viewer = Viewer {
            graph: editor.project().graphs.get(&graph),
            project: editor.project(),
            graph_id: graph,
            sim,
            active,
            selected: self.selected,
            group: self.group.clone(),
            conflicts: self.conflicts.clone(),
            default_pin_fill: self
                .style
                .pin_fill
                .unwrap_or(ui.style().visuals.widgets.active.bg_fill),
            lod: self.lod(),
            transform: None,
            view_transform: None,
            jump_to: self.minimap.take_jump(),
            viewport_world: None,
            viewport_screen: None,
            observed_sizes: Vec::new(),
            rendered: 0,
            node_rects: Vec::new(),
        };
        // snarl 的 auto-fit 变换与节点矩形存在 egui memory 里，键就是这个 id。多张图
        // 共用一个 id 会让切过去的图拿到上一张的视图状态：实测不再 auto-fit（变换恒
        // 1.0）、节点标题一个字都不画。每张图一份 id，顺带把各自的视口隔开；再叠上
        // 工程代际，换工程后旧键整段失效（§15 D-13）。
        let area = format!("verilite-canvas-{}-{}", self.epoch, graph);
        self.snarl.show(&mut viewer, &self.style, &area, ui);
        self.rendered = viewer.rendered;
        self.node_rects = std::mem::take(&mut viewer.node_rects);
        self.minimap.observe(&viewer.observed_sizes);
        if let (Some(world), Some(screen)) = (viewer.viewport_world, viewer.viewport_screen) {
            self.minimap.set_viewport(world, screen);
        }
        if viewer.transform.is_some() {
            self.transform = viewer.transform;
        }
        self.draw_echo_chips(ui, editor.project(), graph, sim);
        if let Some(g) = editor.project().graphs.get(&graph) {
            self.minimap.show(ui, rect, g);
        }

        let dropped_from_palette = self.accept_palette_drop(ui, editor, graph);
        if !dropped_from_palette {
            self.detect_click_selection(ui, editor.project(), graph);
        }
        // 拖拽判定必须在回写前读：松手帧的 `any_released()` 为真，`any_down()` 已为假。
        let dragging = ui.input(|i| i.pointer.any_down());
        self.write_back(editor, graph, dragging);

        if let Some(id) = self.selected {
            if !editor.project().graphs[&graph].nodes.contains_key(&id) {
                self.selected = None;
            }
        }
    }

    /// 调色板拖入：屏幕落点换算为世界坐标后建节点（§14.1 C-4）。返回是否消费了本次释放。
    fn accept_palette_drop(
        &mut self,
        ui: &mut Ui,
        editor: &mut EditorHandle,
        graph: GraphId,
    ) -> bool {
        // 不注册任何 widget：snarl 的背景拖拽会挡住后来者的 hover，
        // 走 Response::dnd_release_payload 永远收不到载荷。
        let rect = ui.max_rect();
        if !ui.ctx().input(|i| i.pointer.any_released()) {
            return false;
        }
        let Some(pos) = ui.ctx().pointer_interact_pos() else {
            return false;
        };
        if !rect.contains(pos) || self.minimap.contains(pos) {
            return false;
        }
        let Some(item) = egui::DragAndDrop::take_payload::<PaletteItem>(ui.ctx()) else {
            return false;
        };
        // 拖拽的按下发生在调色板面板里，不消费掉会污染下一帧的点击判定。
        self.press = None;
        let world = self.world_at(pos);

        let kind = match item.0 {
            NodeKind::Submodule(_) => {
                let target = editor
                    .project()
                    .graphs
                    .keys()
                    .copied()
                    .filter(|g| *g != graph)
                    .min();
                match target {
                    Some(g) => NodeKind::Submodule(SubmoduleRef { graph: g }),
                    None => return true,
                }
            }
            other => other,
        };
        let name = palette::fresh_name(editor.project(), graph, kind);
        let params = palette::default_params(kind);
        let added = editor.editor().add_node(graph, kind, &name, params);
        if let Ok(id) = added {
            let _ = editor.editor().move_node(graph, id, [world.x, world.y]);
            self.selected = Some(id);
        }
        true
    }

    /// 连线取值回显（FR-GUI-08）。
    ///
    /// egui-snarl 0.12 的 `has_wire_widget`/`show_wire_widget` 在整个 crate 里没有调用点
    /// （§14.1 R-01 复核），连线上的文字只能由画布自己叠：在 snarl 的变换之外把世界中点
    /// 换算回屏幕，再画进 Foreground 层。叠层只画不注册 widget，点击交给 `echo_rects`
    /// 手动命中，否则会把 snarl 的引脚与连线交互挡掉（§14.1 C-7）。
    fn draw_echo_chips(
        &mut self,
        ui: &Ui,
        project: &Project,
        graph: GraphId,
        sim: Option<&SimHandle>,
    ) {
        self.echo_rects.clear();
        let (Some(sim), Some(g)) = (sim, project.graphs.get(&graph)) else {
            return;
        };
        // 远档画字只会糊成一团：那一档读的是电平分布，不是逐根连线（§7.7 LOD 三档）。
        if self.lod() == Lod::Far || g.wires.is_empty() {
            return;
        }
        let Some((scale, translation)) = self.transform else {
            return;
        };
        let rects: HashMap<NodeId, egui::Rect> = self.node_rects.iter().copied().collect();
        let painter = egui::Painter::new(
            ui.ctx().clone(),
            egui::LayerId::new(
                egui::Order::Foreground,
                egui::Id::new(format!("verilite-echo-{graph}")),
            ),
            ui.clip_rect(),
        );
        // HashMap 的迭代顺序每帧变；固定顺序才能让命中测试与叠层内容和 `echo_chip_count` 稳定。
        let mut wires: Vec<_> = g.wires.values().collect();
        wires.sort_by_key(|w| (w.from.0, w.from.1, w.to.0));
        for w in wires {
            let (Some(from), Some(to)) = (rects.get(&w.from.0), rects.get(&w.to.0)) else {
                continue;
            };
            let Some(signal) = echo::endpoint_signal(sim, project, graph, w.from.0, w.from.1)
                .or_else(|| echo::endpoint_signal(sim, project, graph, w.to.0, w.to.1))
            else {
                continue;
            };
            let value = sim.query_signal(signal);
            let world = from.right_center().lerp(to.left_center(), 0.5);
            let center = translation + world.to_vec2() * scale;
            let rect = egui::Rect::from_center_size(center.to_pos2(), egui::vec2(18.0, 15.0));
            let state = echo::state_of(value);
            painter.rect_filled(rect, 2.0, egui::Color32::from_black_alpha(190));
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                echo::label(value),
                egui::FontId::monospace(11.0),
                state.color(),
            );
            self.echo_rects.push((signal, rect));
        }
    }

    /// 本帧的连线取值片是否被点中；点中即把波形聚焦切到那条 net。
    fn hit_test_echo(&self, screen: Pos2) -> Option<SignalId> {
        self.echo_rects
            .iter()
            .rev()
            .find(|(_, r)| r.contains(screen))
            .map(|(s, _)| *s)
    }

    /// 手动命中测试选中节点：注册 widget 会挡住 snarl 的引脚交互（§14.1 C-7）。
    /// egui 在释放帧就清空了 `press_origin`，故按下位置须自己跨帧记。
    /// 位移超过 4px 视作拖拽而非点击；落在空白处取消选中。
    /// 同一节点上的第二击（egui 的 `click_count == 2`）若是 Submodule 实例，转成换图意图。
    fn detect_click_selection(&mut self, ui: &mut Ui, project: &Project, graph: GraphId) {
        // 只认落在画布内的按下：属性面板等其它面板里的点击不得取消画布选中。
        let canvas_rect = ui.max_rect();
        let (pressed, released, pos, now) = ui.ctx().input(|i| {
            (
                i.pointer.button_pressed(egui::PointerButton::Primary),
                i.pointer.button_released(egui::PointerButton::Primary),
                i.pointer.interact_pos(),
                i.time,
            )
        });
        let Some(pos) = pos else { return };
        if self.minimap.contains(pos) {
            self.press = None;
            self.last_press = None;
            return;
        }
        let scale = self.scale();
        if pressed {
            if !canvas_rect.contains(pos) {
                self.press = None;
                self.last_press = None;
                return;
            }
            let hit = self.hit_test_node(self.world_at(pos));
            self.press = Some((pos, hit));
            // 进入判据放在按下帧而非释放帧：双击的计数是按下时递增的，
            // 等释放就要把「第二击后拖出节点」也算成进入。
            // 不用 egui 的 `button_double_clicked`：它按屏幕位移累计点击数，不认命中的是不是
            // 同一个节点，而「双击进入」判的是实例节点本身（FR-GUI-12）。
            let doubled = match (hit, self.last_press) {
                (Some(id), Some((prev, at))) => id == prev && now - at < DOUBLE_CLICK_WINDOW,
                _ => false,
            };
            self.last_press = hit.map(|id| (id, now));
            if doubled {
                self.pending_enter = submodule_child(project, graph, hit);
            }
            return;
        }
        if released {
            let Some((origin, node)) = self.press.take() else {
                return;
            };
            if !canvas_rect.contains(pos) || (pos - origin).length() > 4.0 / scale {
                return;
            }
            // 连线片优先：它的矩形整个落在两节点之间，且「点连线」是波形聚焦唯一的入口。
            // 命中连线就不动节点选中；点到节点或空白则同时清掉聚焦。
            if let Some(signal) = self.hit_test_echo(pos) {
                self.focus = Some(signal);
            } else if ui.ctx().input(|i| i.modifiers.shift) {
                // Shift+点击只增减成组、不动单选：封装的节点组是逐个点出来的（FR-GUI-18）。
                self.focus = None;
                if let Some(id) = node {
                    if let Some(at) = self.group.iter().position(|x| *x == id) {
                        self.group.remove(at);
                    } else {
                        self.group.push(id);
                    }
                }
            } else {
                self.focus = None;
                self.selected = node;
                self.group.clear();
            }
        }
    }

    /// 后收集者在上，故反向找。
    fn hit_test_node(&self, world: egui::Pos2) -> Option<NodeId> {
        self.node_rects
            .iter()
            .rev()
            .find(|(_, r)| r.contains(world))
            .map(|(id, _)| *id)
    }

    /// 本帧应挂载进 snarl 的节点。
    ///
    /// 首帧（还没有变换）全量挂载，否则 snarl 的 auto-fit 只看得到被裁掉的局部。
    /// 视口落在空白处时保留离视口中心最近的 1 个节点：变换只能从 viewer 回调里读到
    /// （§14.1 C-3），一个都不挂就再也读不到新变换，视口会永久卡在旧位置。
    fn mount_set(&self, g: &CircuitGraph, view: Option<egui::Rect>) -> HashSet<NodeId> {
        let Some(view) = view else {
            return g.nodes.keys().copied().collect();
        };
        let mut keep: HashSet<NodeId> = g
            .nodes
            .keys()
            .filter(|id| {
                view.contains(anchor(g, **id))
                    || self.selected == Some(**id)
                    || self.group.contains(id)
            })
            .copied()
            .collect();
        if keep.is_empty() {
            if let Some(id) = g.nodes.keys().min_by(|a, b| {
                anchor(g, **a)
                    .distance(view.center())
                    .total_cmp(&anchor(g, **b).distance(view.center()))
            }) {
                keep.insert(*id);
            }
        }
        keep
    }

    fn sync_from_core(&mut self, project: &Project, graph: GraphId, keep: &HashSet<NodeId>) {
        let Some(g) = project.graphs.get(&graph) else {
            return;
        };
        // 删掉节点后组里会留下野 ID：封装的入参必须只含这张图上真实存在的节点。
        self.group.retain(|id| g.nodes.contains_key(id));

        let live: Vec<NodeId> = g.nodes.keys().copied().collect();
        let stale: Vec<NodeId> = self
            .index
            .keys()
            .filter(|id| !keep.contains(id) || !g.nodes.contains_key(id))
            .copied()
            .collect();
        for id in stale {
            if let Some(sid) = self.index.remove(&id) {
                self.snarl.remove_node(sid);
            }
        }

        let mut sorted = live;
        sorted.sort_unstable();
        for id in sorted {
            if self.index.contains_key(&id) || !keep.contains(&id) {
                continue;
            }
            let node = &g.nodes[&id];
            let mut inputs = Vec::new();
            let mut outputs = Vec::new();
            for pid in &node.ports {
                match g.ports[pid].direction {
                    Direction::In => inputs.push(*pid),
                    Direction::Out => outputs.push(*pid),
                }
            }
            let pos = g.layout.positions.get(&id).copied().unwrap_or([0.0, 0.0]);
            let sid = self.snarl.insert_node(
                Pos2::new(pos[0], pos[1]),
                CanvasNode {
                    id,
                    inputs,
                    outputs,
                },
            );
            self.index.insert(id, sid);
        }

        let desired = desired_wires(g, &self.index);
        let present: Vec<(OutPinId, InPinId)> = self.snarl.wires().collect();
        for (o, i) in present {
            if !desired.contains(&(o, i)) {
                self.snarl.disconnect(o, i);
            }
        }
        for (o, i) in desired {
            if !self.snarl.wires().any(|w| w == (o, i)) {
                self.snarl.connect(o, i);
            }
        }
    }

    fn write_back(&mut self, editor: &mut EditorHandle, graph: GraphId, dragging: bool) {
        // 位置只在松手那帧提交一次：逐帧写回会让一次拖拽吃掉几十层撤销栈，
        // Ctrl+Z 就退化成「撤销 1/20 次拖拽」。
        let moved: Vec<(NodeId, [f32; 2])> = self
            .snarl
            .nodes_pos_ids()
            .map(|(_, pos, n)| (n.id, [pos.x, pos.y]))
            .collect();
        for (id, pos) in moved {
            let g = &editor.project().graphs[&graph];
            if !g.nodes.contains_key(&id) {
                continue;
            }
            // 内核没记录位置时按插入时的默认 [0,0] 比，否则每个新建节点都会
            // 凭空产生一条 MoveNode 命令。
            let current = g.layout.positions.get(&id).copied().unwrap_or([0.0, 0.0]);
            if current != pos {
                self.pending_moves.insert(id, pos);
            }
        }
        if !dragging {
            let flush: Vec<(NodeId, [f32; 2])> = self.pending_moves.drain().collect();
            for (id, pos) in flush {
                let _ = editor.editor().move_node(graph, id, pos);
            }
        }

        let wanted = desired_wires(&editor.project().graphs[&graph], &self.index);
        let actual: Vec<(OutPinId, InPinId)> = self.snarl.wires().collect();
        for (o, i) in actual.iter().copied() {
            if !wanted.contains(&(o, i)) {
                if let Some((from, to)) = self.resolve_pins(editor.project(), graph, o, i) {
                    let _ = editor.editor().connect(graph, from, to);
                }
            }
        }

        // 用户在画布上断开的连线：core 有、snarl 无。
        let dropped: Vec<WireId> = editor.project().graphs[&graph]
            .wires
            .iter()
            .filter(|(_, w)| {
                match (
                    pin_ids(
                        &self.index,
                        w.from.0,
                        w.from.1,
                        &editor.project().graphs[&graph],
                    ),
                    pin_ids(
                        &self.index,
                        w.to.0,
                        w.to.1,
                        &editor.project().graphs[&graph],
                    ),
                ) {
                    (Some((sn, sp)), Some((dn, dp))) => {
                        let o = OutPinId {
                            node: sn,
                            output: sp,
                        };
                        let i = InPinId {
                            node: dn,
                            input: dp,
                        };
                        wanted.contains(&(o, i)) && !actual.contains(&(o, i))
                    }
                    _ => false,
                }
            })
            .map(|(id, _)| *id)
            .collect();
        for id in dropped {
            let _ = editor.editor().disconnect(graph, id);
        }
    }

    fn resolve_pins(
        &self,
        project: &Project,
        graph: GraphId,
        o: OutPinId,
        i: InPinId,
    ) -> Option<((NodeId, PortId), (NodeId, PortId))> {
        let g = project.graphs.get(&graph)?;
        let from = self.snarl.get_node(o.node)?;
        let to = self.snarl.get_node(i.node)?;
        Some((
            (from.id, *from.outputs.get(o.output)?),
            (to.id, *to.inputs.get(i.input)?),
        ))
        .filter(|((fn_, fp), (tn, tp))| {
            g.nodes.contains_key(fn_)
                && g.nodes.contains_key(tn)
                && g.ports.contains_key(fp)
                && g.ports.contains_key(tp)
        })
    }
}

impl Default for Canvas {
    fn default() -> Self {
        Self::new()
    }
}

/// 双击进入的判据窗口（秒）：两次按在同一节点上、间隔小于它才算进入。
/// egui 0.36 没把这个时长按钮开放成可配项，故画布自带一个常量；
/// 无头测试按 `verilite_app::ui::canvas::DOUBLE_CLICK_WINDOW` 引用同一个数造帧。
pub const DOUBLE_CLICK_WINDOW: f64 = 0.3;

/// 双击进入的目标：命中的节点是指向现存子图的 Submodule 实例才给换图意图。
/// 子图不在 `project.graphs` 里时不给：那条链只能由「删除仍被引用计数拦住」的
/// core 判定产生，真出现时宁可什么都不做，也不把画布切到空图上。
fn submodule_child(project: &Project, graph: GraphId, node: Option<NodeId>) -> Option<GraphId> {
    let NodeKind::Submodule(r) = &project.graphs.get(&graph)?.nodes.get(&node?)?.kind else {
        return None;
    };
    project.graphs.contains_key(&r.graph).then_some(r.graph)
}

/// 节点的裁剪锚点：世界坐标原点。外扩一屏的余量远大于单节点尺寸，不必算包围盒。
fn anchor(g: &CircuitGraph, id: NodeId) -> Pos2 {
    let [x, y] = g.layout.positions.get(&id).copied().unwrap_or([0.0, 0.0]);
    Pos2::new(x, y)
}

fn pin_ids(
    index: &HashMap<NodeId, SnarlNodeId>,
    node: NodeId,
    port: PortId,
    g: &CircuitGraph,
) -> Option<(SnarlNodeId, usize)> {
    let sid = *index.get(&node)?;
    let n = &g.nodes[&node];
    let dir = g.ports[&port].direction;
    let slot = n
        .ports
        .iter()
        .filter(|p| g.ports[p].direction == dir)
        .position(|p| *p == port)?;
    Some((sid, slot))
}

fn desired_wires(
    g: &CircuitGraph,
    index: &HashMap<NodeId, SnarlNodeId>,
) -> Vec<(OutPinId, InPinId)> {
    let mut out: Vec<(OutPinId, InPinId)> = g
        .wires
        .values()
        .filter_map(|w| {
            let (sn, sp) = pin_ids(index, w.from.0, w.from.1, g)?;
            let (dn, dp) = pin_ids(index, w.to.0, w.to.1, g)?;
            Some((
                OutPinId {
                    node: sn,
                    output: sp,
                },
                InPinId {
                    node: dn,
                    input: dp,
                },
            ))
        })
        .collect();
    out.sort_by_key(|(o, i)| (o.node.0, o.output, i.node.0, i.input));
    out
}

struct Viewer<'a> {
    graph: Option<&'a CircuitGraph>,
    project: &'a Project,
    graph_id: GraphId,
    sim: Option<&'a SimHandle>,
    active: &'a HashSet<SharedInstancePath>,
    selected: Option<NodeId>,
    group: Vec<NodeId>,
    conflicts: HashSet<(NodeId, PortId)>,
    default_pin_fill: egui::Color32,
    lod: Lod,
    transform: Option<(f32, egui::Vec2)>,
    view_transform: Option<egui::emath::TSTransform>,
    jump_to: Option<(egui::Pos2, egui::Rect)>,
    viewport_world: Option<egui::Rect>,
    viewport_screen: Option<egui::Rect>,
    observed_sizes: Vec<(NodeId, egui::Vec2)>,
    rendered: usize,
    node_rects: Vec<(NodeId, egui::Rect)>,
}

impl Viewer<'_> {
    fn port_label(&self, port: PortId) -> String {
        if self.lod == Lod::Far {
            return String::new();
        }
        let Some(g) = self.graph else {
            return String::new();
        };
        let p = &g.ports[&port];
        if p.width > 1 {
            format!("{} [{}]", p.name, p.width)
        } else {
            p.name.clone()
        }
    }

    fn capture_transform(&mut self, ui: &Ui) {
        if let Some(t) = ui.ctx().layer_transform_to_global(ui.layer_id()) {
            self.transform = Some((t.scaling, t.translation));
        }
    }

    /// 某端口的当前生效值；没有仿真网表、非 root 图或端口不在本次降级的网表里都取不到。
    fn endpoint_value(&self, node: NodeId, port: PortId) -> Option<verilite_core::LogicVec> {
        let sim = self.sim?;
        echo::endpoint_value(sim, self.project, self.graph_id, node, port)
    }

    /// 节点的驱动侧取值：远档的「信号色」取第一个解析得开的输出端口。
    fn output_state(&self, node: NodeId) -> Option<echo::State> {
        let g = self.graph?;
        let n = g.nodes.get(&node)?;
        for pid in &n.ports {
            if g.ports[pid].direction != Direction::Out {
                continue;
            }
            if let Some(value) = self.endpoint_value(node, *pid) {
                return Some(echo::state_of(&value));
            }
        }
        None
    }

    /// 该节点本帧是否动过：实例路径解析不到（非 root）就不高亮。
    fn is_active(&self, node: NodeId) -> bool {
        let Some(path) = echo::node_path(self.project, self.graph_id, node) else {
            return false;
        };
        self.active.contains(&path)
    }

    /// 冲突端口的引脚：填充与描边都换成警示色，其余形状不变。
    fn pin_info(&self, conflict: bool) -> PinInfo {
        if conflict {
            PinInfo::circle()
                .with_fill(MULTI_DRIVER_TINT)
                .with_stroke(egui::Stroke::new(1.5, MULTI_DRIVER_TINT))
                // PinInfo 未显式指定时用填充色画线；冲突引脚只染色，不能顺手改变连线颜色。
                .with_wire_color(self.default_pin_fill)
        } else {
            PinInfo::circle()
        }
    }

    /// 引脚行 = 端口名（冲突时带标记后缀）+ 引脚。`target` 为 `None` 是 snarl 里
    /// 节点已不存在的兜底帧，与改动前一样画空标签和默认引脚。
    fn pin_row(&mut self, target: Option<(NodeId, PortId)>, ui: &mut Ui) -> PinInfo {
        let conflict = match target {
            Some((node, port)) => self.conflicts.contains(&(node, port)),
            None => false,
        };
        let mut label = match target {
            Some((_, port)) => self.port_label(port),
            None => String::new(),
        };
        // 远档没有端口名可标，冲突只靠引脚色（§7.7 LOD 三档）。
        if conflict && self.lod != Lod::Far {
            label.push_str(MULTI_DRIVER_MARK);
        }
        ui.label(label);
        self.pin_info(conflict)
    }
}

impl SnarlViewer<CanvasNode> for Viewer<'_> {
    fn current_transform(
        &mut self,
        to_global: &mut egui::emath::TSTransform,
        _snarl: &mut Snarl<CanvasNode>,
    ) {
        if let Some((center, screen)) = self.jump_to.take() {
            to_global.translation =
                screen.center().to_vec2() - center.to_vec2() * to_global.scaling;
        }
        self.view_transform = Some(*to_global);
    }

    fn draw_background(
        &mut self,
        background: Option<&BackgroundPattern>,
        viewport: &egui::Rect,
        snarl_style: &SnarlStyle,
        style: &egui::Style,
        painter: &egui::Painter,
        _snarl: &Snarl<CanvasNode>,
    ) {
        self.viewport_world = Some(*viewport);
        self.viewport_screen = self
            .view_transform
            .map(|transform| transform.mul_rect(*viewport));
        if let Some(background) = background {
            background.draw(viewport, snarl_style, style, painter);
        }
    }

    fn title(&mut self, node: &CanvasNode) -> String {
        let Some(g) = self.graph else {
            return String::new();
        };
        let n = &g.nodes[&node.id];
        if self.lod == Lod::Far {
            return String::new();
        }
        let mark = if self.selected == Some(node.id) || self.group.contains(&node.id) {
            "● "
        } else {
            ""
        };
        format!("{mark}{}  {}", palette::kind_label(n.kind), n.name)
    }

    fn node_frame(
        &mut self,
        default: egui::Frame,
        node: SnarlNodeId,
        _inputs: &[InPin],
        _outputs: &[OutPin],
        snarl: &Snarl<CanvasNode>,
    ) -> egui::Frame {
        self.rendered += 1;
        let Some(g) = self.graph else { return default };
        let Some(cn) = snarl.get_node(node) else {
            return default;
        };
        let Some(n) = g.nodes.get(&cn.id) else {
            return default;
        };
        let mut frame = egui::Frame {
            fill: palette::role_color(n.kind),
            ..default
        };
        // 远档只留轮廓 + 信号色：这一档要看的是电平分布，不是元件种类（§7.7 LOD 三档）。
        if self.lod == Lod::Far {
            if let Some(state) = self.output_state(cn.id) {
                frame.fill = state.color();
                frame.stroke = egui::Stroke::new(2.0, state.color());
            }
        }
        // 活跃高亮压过信号色：本帧谁动了，比它现在是什么更该先看见（FR-GUI-08）。
        if self.is_active(cn.id) {
            frame.stroke = egui::Stroke::new(3.0, ACTIVE_TINT);
        }
        frame
    }

    fn inputs(&mut self, node: &CanvasNode) -> usize {
        node.inputs.len()
    }

    fn outputs(&mut self, node: &CanvasNode) -> usize {
        node.outputs.len()
    }

    fn has_body(&mut self, _node: &CanvasNode) -> bool {
        self.lod == Lod::Near
    }

    fn show_body(
        &mut self,
        node: SnarlNodeId,
        _inputs: &[InPin],
        _outputs: &[OutPin],
        ui: &mut Ui,
        snarl: &mut Snarl<CanvasNode>,
    ) {
        self.capture_transform(ui);
        let Some(cn) = snarl.get_node(node) else {
            return;
        };
        let id = cn.id;
        let Some(g) = self.graph else { return };
        let Some(n) = g.nodes.get(&id) else { return };

        let text = properties::summary(n.kind, &n.params);
        if !text.is_empty() {
            ui.label(text);
        }
    }

    /// 只收集节点世界矩形，不注册任何 widget：
    /// 在这里 `ui.interact(rect, Sense::click())` 会挡住引脚右键（§14.1 C-7）。
    fn final_node_rect(
        &mut self,
        node: SnarlNodeId,
        rect: egui::Rect,
        ui: &mut Ui,
        snarl: &mut Snarl<CanvasNode>,
    ) {
        self.capture_transform(ui);
        if let Some(cn) = snarl.get_node(node) {
            self.node_rects.push((cn.id, rect));
            self.observed_sizes.push((cn.id, rect.size()));
        }
    }

    fn show_input(
        &mut self,
        pin: &InPin,
        ui: &mut Ui,
        snarl: &mut Snarl<CanvasNode>,
    ) -> impl SnarlPin + 'static {
        self.capture_transform(ui);
        let target = snarl
            .get_node(pin.id.node)
            .and_then(|n| n.inputs.get(pin.id.input).map(|p| (n.id, *p)));
        self.pin_row(target, ui)
    }

    fn show_output(
        &mut self,
        pin: &OutPin,
        ui: &mut Ui,
        snarl: &mut Snarl<CanvasNode>,
    ) -> impl SnarlPin + 'static {
        self.capture_transform(ui);
        let target = snarl
            .get_node(pin.id.node)
            .and_then(|n| n.outputs.get(pin.id.output).map(|p| (n.id, *p)));
        self.pin_row(target, ui)
    }
}
