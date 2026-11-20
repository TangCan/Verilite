#![allow(dead_code)]
//! GUI 无头交互测试的公共装置（T0-11 起复用）。
//!
//! 本机桌面锁屏，无法目视窗口，故一律以 egui 输出形状 + 内核模型状态作为交互证据：
//! 事件注入走真实 `Context::run_ui`，目标坐标从上一帧画出来的形状里取，不硬编码像素偏移。

// 测试文件 `use common::*;` 一次即可拿到需要的事件类型与几何类型。
use egui::{Context, RawInput, Rect};
pub use egui::{Event, Key, Modifiers, Pos2};
use verilite_app::diag::DiagnosticSink;
use verilite_app::ui::canvas::Canvas;
use verilite_app::ui::control::Control;
use verilite_app::ui::diag::Diag;
use verilite_app::ui::graphs::Graphs;
use verilite_app::ui::inspector::{self, Inspector};
use verilite_app::ui::keys;
use verilite_app::ui::palette;
use verilite_app::ui::project;
use verilite_app::ui::properties::Properties;
use verilite_app::ui::shortcuts;
use verilite_app::ui::stimulus::Stimulus;
use verilite_app::ui::wave::{Marks, Wave};
use verilite_app::{EditorHandle, SimHandle};
use verilite_core::{
    CircuitGraph, Direction, GraphId, NodeId, NodeKind, PortKind, PrimitiveParams, Project,
};

pub fn project() -> Project {
    let mut p = Project::default();
    p.graphs.insert(0, CircuitGraph::new(0, "top"));
    p.root = 0;
    p.next_graph_id = 1;
    p
}

pub const SCREEN: Rect = Rect::from_min_max(Pos2::ZERO, Pos2::new(1280.0, 800.0));

/// 画布中部的投放点，避开左右两栏。
pub const DROP: Pos2 = Pos2::new(700.0, 420.0);

pub struct Gui {
    pub ctx: Context,
    pub canvas: Canvas,
    pub editor: EditorHandle,
    pub props: Properties,
    pub graphs: Graphs,
    pub stim: Stimulus,
    /// 底栏诊断面板；与 `VeriliteApp::diag` 同构。
    pub diag: Diag,
    /// 右栏当前页签；与 `VeriliteApp::inspector` 同构。
    pub inspector: Inspector,
    /// 与 `VeriliteApp::sim` 同构：控制栏「应用修改」建的仿真句柄。
    pub sim: Option<SimHandle>,
    pub control: Control,
    pub wave: Wave,
    pub paths: project::Paths,
    pub sink: DiagnosticSink,
    pub graph: GraphId,
}

impl Gui {
    pub fn new(p: Project) -> Self {
        Self {
            ctx: Context::default(),
            canvas: Canvas::new(),
            editor: EditorHandle::new(p),
            props: Properties::new(),
            graphs: Graphs::new(),
            stim: Stimulus::new(),
            diag: Diag::new(),
            inspector: Inspector::Properties,
            sim: None,
            control: Control::new(),
            wave: Wave::new(),
            paths: project::Paths::default(),
            sink: DiagnosticSink::new(),
            graph: 0,
        }
    }

    /// Submodule 的端口来自子图边界节点，空子图实例化后无端口。
    pub fn with_sub() -> Self {
        let mut g = Self::new(project());
        let sub = g.editor.editor().create_subgraph("sub").unwrap();
        let data = PrimitiveParams::Boundary {
            port_kind: PortKind::Data,
        };
        g.editor
            .editor()
            .add_node(sub, NodeKind::Input, "d", data.clone())
            .unwrap();
        g.editor
            .editor()
            .add_node(sub, NodeKind::Output, "q", data)
            .unwrap();
        g
    }

    pub fn node_count(&self) -> usize {
        self.editor.project().graphs[&self.graph].nodes.len()
    }

    pub fn wire_count(&self) -> usize {
        self.editor.project().graphs[&self.graph].wires.len()
    }

    pub fn position(&self, id: NodeId) -> Pos2 {
        let [x, y] = self.editor.project().graphs[&self.graph].layout.positions[&id];
        Pos2::new(x, y)
    }

    pub fn ids(&self) -> Vec<NodeId> {
        let mut v: Vec<NodeId> = self.editor.project().graphs[&self.graph]
            .nodes
            .keys()
            .copied()
            .collect();
        v.sort_unstable();
        v
    }

    /// 与 `app.rs` 同构的布局：顶栏工程文件 + 控制栏 / 底栏诊断 + 波形 /
    /// 左调色板 + 子图管理 / 右检视器（属性｜激励｜已删除键页签）/ 中画布。
    pub fn frame(&mut self, events: Vec<Event>) -> egui::FullOutput {
        let input = RawInput {
            screen_rect: Some(SCREEN),
            events,
            ..Default::default()
        };
        let mut out = self.ctx.run_ui(input, |ui| {
            shortcuts::handle(ui.ctx(), &mut self.editor);
            egui::Panel::top("menu").show(ui, |ui| {
                project::show(
                    ui,
                    &mut self.paths,
                    &mut self.editor,
                    &mut self.sim,
                    &mut self.canvas,
                    &mut self.graph,
                    &mut self.sink,
                );
            });
            egui::Panel::top("control").show(ui, |ui| {
                self.control
                    .show(ui, &mut self.editor, &mut self.sim, &mut self.sink);
            });
            // 面板高度取到能整段装下分级列表：120px 的默认格会被滚动裁掉断言目标。
            egui::Panel::bottom("diagnostics")
                .resizable(false)
                .default_size(260.0)
                .show(ui, |ui| {
                    let model = self.editor.project();
                    self.diag.show(ui, model, &mut self.sink, &mut self.graph);
                });
            egui::Panel::left("palette")
                .resizable(false)
                .default_size(140.0)
                .show(ui, |ui| {
                    let graph = self.graph;
                    palette::show(ui, self.editor.project(), graph);
                });
            // 声明在 palette 之后 → 排在它右侧，画布再往内收。
            egui::Panel::left("graphs")
                .resizable(false)
                .default_size(210.0)
                .show(ui, |ui| {
                    self.graphs
                        .show(ui, &mut self.editor, &mut self.sink, &mut self.graph);
                });
            // 属性、激励与已删除键按页签共用一列，与 app.rs 同构。
            egui::Panel::right("inspector")
                .resizable(false)
                .default_size(280.0)
                .show(ui, |ui| {
                    inspector::tab_bar(ui, &mut self.inspector);
                    match self.inspector {
                        Inspector::Properties => {
                            let graph = self.graph;
                            let selected = self.canvas.selected();
                            self.props
                                .show(ui, &mut self.editor, &mut self.sink, graph, selected);
                        }
                        Inspector::Stimulus => {
                            self.stim.show(ui, &mut self.editor, &mut self.sink);
                        }
                        Inspector::Keys => {
                            keys::show(ui, &mut self.editor, &mut self.sink);
                        }
                    }
                });
            // 与 app.rs 同序：波形在检视器之后、画布之前声明，故聚焦晚一帧生效。
            egui::Panel::bottom("wave")
                .resizable(false)
                .default_size(220.0)
                .show(ui, |ui| {
                    let graph = self.graph;
                    let focus = self.canvas.focus();
                    let marks = Marks {
                        reset_at: self.control.reset_at(),
                        break_at: self.control.break_at(),
                    };
                    self.wave.show(
                        ui,
                        self.sim.as_ref(),
                        self.editor.project(),
                        graph,
                        focus,
                        marks,
                    );
                });
            egui::CentralPanel::default().show(ui, |ui| {
                let graph = self.graph;
                let active = self.control.active();
                self.canvas
                    .show(ui, &mut self.editor, self.sim.as_ref(), active, graph);
            });
            // 与 app.rs 同序：定位的选中落在画布之后，否则会被同帧换图清掉。
            if let Some((_, id)) = self.diag.take_locate() {
                self.canvas.select(Some(id));
            }
            self.sink.push_many(self.editor.take_diagnostics());
            if let Some(handle) = &mut self.sim {
                self.sink.push_many(handle.take_diagnostics());
            }
        });
        out.textures_delta.clear();
        out
    }

    /// 切到指定检视器页签：右栏两块面板按页签绘制，取落点前得先打开那一页。
    pub fn open_inspector(&mut self, tab: Inspector) {
        let at = find_text(&self.settle(), tab.label()) + egui::vec2(4.0, 4.0);
        self.click(at);
    }

    /// 无新输入的收束帧：用于读取上一帧动作的稳定结果。
    pub fn settle(&mut self) -> egui::FullOutput {
        self.frame(vec![])
    }

    /// 收到缩放变换落定为止：一次滚轮事件后 snarl 还要好几帧才把缩放比收敛到位，
    /// 变换没停就取坐标，引脚命中区仍在漂移（§14.1 C-8）。
    pub fn settle_transform(&mut self) -> egui::FullOutput {
        let mut out = self.settle();
        for _ in 0..60 {
            let prev = self.canvas.scale();
            out = self.settle();
            if (self.canvas.scale() - prev).abs() < 1e-6 {
                return out;
            }
        }
        out
    }

    /// 拖拽：按下 → 分步移动 → 释放 → 收束帧。分步是必要的，egui 靠位移判定 drag。
    pub fn drag(&mut self, from: Pos2, to: Pos2) -> egui::FullOutput {
        self.frame(vec![Event::PointerMoved(from), button(from, true, false)]);
        for i in 1..=4 {
            let t = i as f32 / 4.0;
            self.frame(vec![Event::PointerMoved(from.lerp(to, t))]);
        }
        self.frame(vec![Event::PointerMoved(to), button(to, false, false)]);
        self.settle()
    }

    pub fn click(&mut self, pos: Pos2) {
        self.frame(vec![Event::PointerMoved(pos), button(pos, true, false)]);
        self.frame(vec![Event::PointerMoved(pos), button(pos, false, false)]);
    }

    /// egui-snarl 的断连手势：右键点引脚（§14.1 C-6）。
    pub fn right_click(&mut self, pos: Pos2) {
        self.frame(vec![Event::PointerMoved(pos), button(pos, true, true)]);
        self.frame(vec![Event::PointerMoved(pos), button(pos, false, true)]);
    }

    /// Ctrl+滚轮缩放：`lines` 为正放大。缩放以指针位置为锚，故先移动指针。
    pub fn zoom(&mut self, lines: f32, steps: usize) -> egui::FullOutput {
        for _ in 0..steps {
            self.frame(wheel_at(SCREEN.center(), lines));
        }
        self.settle()
    }

    pub fn key(&mut self, key: Key, modifiers: Modifiers) -> egui::FullOutput {
        self.frame(vec![Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        }])
    }

    /// 在世界坐标上铺 `cols`×`rows` 个 Const，间距远大于视口：裁剪与帧预算的夹具。
    pub fn scatter(&mut self, cols: usize, rows: usize, pitch: f32) {
        let mut i = 0;
        for r in 0..rows {
            for c in 0..cols {
                let id = self
                    .editor
                    .editor()
                    .add_node(
                        self.graph,
                        NodeKind::Const,
                        &format!("c{i}"),
                        PrimitiveParams::None,
                    )
                    .unwrap();
                self.editor
                    .editor()
                    .move_node(self.graph, id, [c as f32 * pitch, r as f32 * pitch])
                    .unwrap();
                i += 1;
            }
        }
    }

    pub fn codes(&self) -> Vec<verilite_core::DiagCode> {
        self.sink.iter().map(|d| d.code).collect()
    }
}

pub fn button(pos: Pos2, pressed: bool, secondary: bool) -> Event {
    Event::PointerButton {
        pos,
        button: if secondary {
            egui::PointerButton::Secondary
        } else {
            egui::PointerButton::Primary
        },
        pressed,
        modifiers: Modifiers::default(),
    }
}

pub fn press(pos: Pos2, pressed: bool) -> Event {
    button(pos, pressed, false)
}

pub fn wheel_at(at: Pos2, lines: f32) -> Vec<Event> {
    vec![
        Event::PointerMoved(at),
        Event::MouseWheel {
            unit: egui::MouseWheelUnit::Line,
            delta: egui::vec2(0.0, lines),
            modifiers: Modifiers {
                ctrl: true,
                command: true,
                ..Default::default()
            },
            phase: egui::TouchPhase::Move,
        },
    ]
}

pub fn ctrl(key: Key) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers {
            ctrl: true,
            command: true,
            ..Default::default()
        },
    }
}

pub fn ctrl_shift(key: Key) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers {
            ctrl: true,
            command: true,
            shift: true,
            ..Default::default()
        },
    }
}

/// 精确匹配一整条 galley 文本，返回其左上角屏幕坐标。
pub fn find_text(out: &egui::FullOutput, text: &str) -> Pos2 {
    fn walk(s: &egui::epaint::Shape, text: &str, out: &mut Option<Pos2>) {
        match s {
            egui::epaint::Shape::Text(t) if t.galley.text() == text => *out = Some(t.pos),
            egui::epaint::Shape::Vec(v) => {
                for c in v {
                    walk(c, text, out);
                }
            }
            _ => {}
        }
    }
    let mut hit = None;
    for cs in &out.shapes {
        walk(&cs.shape, text, &mut hit);
    }
    hit.unwrap_or_else(|| panic!("未渲染出文本 {text:?}，实得 {:?}", all_texts(out)))
}

/// 列表类面板会把同一文本画出多次（每行一个），按绘制顺序返回全部左上角。
pub fn find_all(out: &egui::FullOutput, text: &str) -> Vec<Pos2> {
    fn walk(s: &egui::epaint::Shape, text: &str, out: &mut Vec<Pos2>) {
        match s {
            egui::epaint::Shape::Text(t) if t.galley.text() == text => out.push(t.pos),
            egui::epaint::Shape::Vec(v) => {
                for c in v {
                    walk(c, text, out);
                }
            }
            _ => {}
        }
    }
    let mut hit = Vec::new();
    for cs in &out.shapes {
        walk(&cs.shape, text, &mut hit);
    }
    hit
}

pub fn has_text(out: &egui::FullOutput, text: &str) -> bool {
    all_texts(out).iter().any(|s| s == text)
}

/// 子串匹配：标题带选中标记、位宽等前后缀，精确匹配不了。
pub fn find_text_containing(out: &egui::FullOutput, needle: &str) -> Pos2 {
    fn walk(s: &egui::epaint::Shape, needle: &str, out: &mut Option<Pos2>) {
        match s {
            egui::epaint::Shape::Text(t) if t.galley.text().contains(needle) => *out = Some(t.pos),
            egui::epaint::Shape::Vec(v) => {
                for c in v {
                    walk(c, needle, out);
                }
            }
            _ => {}
        }
    }
    let mut hit = None;
    for cs in &out.shapes {
        walk(&cs.shape, needle, &mut hit);
    }
    hit.unwrap_or_else(|| panic!("未渲染出含 {needle:?} 的文本，实得 {:?}", all_texts(out)))
}

pub fn all_texts(out: &egui::FullOutput) -> Vec<String> {
    fn walk(s: &egui::epaint::Shape, out: &mut Vec<String>) {
        match s {
            egui::epaint::Shape::Text(t) => out.push(t.galley.text().to_owned()),
            egui::epaint::Shape::Vec(v) => {
                for c in v {
                    walk(c, out);
                }
            }
            _ => {}
        }
    }
    let mut v = Vec::new();
    for cs in &out.shapes {
        walk(&cs.shape, &mut v);
    }
    v
}

/// 调色板按钮内的可点位置：文本左上角向右下偏一点，确保落在按钮矩形内。
pub fn palette_button(out: &egui::FullOutput, kind: NodeKind) -> Pos2 {
    find_text(out, palette::kind_label(kind)) + egui::vec2(4.0, 4.0)
}

/// snarl 把引脚画成圆点：按端口标签的左右侧取最近圆心，避免硬编码偏移。
pub fn pin(out: &egui::FullOutput, label: &str, dir: Direction) -> Pos2 {
    fn walk(s: &egui::epaint::Shape, out: &mut Vec<Pos2>) {
        match s {
            egui::epaint::Shape::Circle(c) => out.push(c.center),
            egui::epaint::Shape::Vec(v) => {
                for c in v {
                    walk(c, out);
                }
            }
            _ => {}
        }
    }
    let mut dots = Vec::new();
    for cs in &out.shapes {
        walk(&cs.shape, &mut dots);
    }
    let p = find_text(out, label);
    let side = |c: &Pos2| {
        if dir == Direction::Out {
            c.x > p.x
        } else {
            c.x < p.x
        }
    };
    dots.into_iter()
        .filter(|c| side(c) && (c.y - p.y).abs() < 24.0)
        .min_by(|a, b| a.distance(p).total_cmp(&b.distance(p)))
        .unwrap_or_else(|| panic!("{label:?} 附近没有引脚圆点，标签在 {p:?}"))
}
