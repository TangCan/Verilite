//! R-01 spike：egui-snarl 缩放与交互可行性（设计 §11.4 R-01、§7.7）。
//! 黑盒验证：注入缩放事件，比较渲染输出中节点标题的屏幕间距。

use std::collections::{HashMap, HashSet};

use egui::{Context, Event, Pos2, RawInput, Rect};
use verilite_app::ui::canvas::Canvas;
use verilite_app::EditorHandle;
use verilite_core::{CircuitGraph, NodeKind, PrimitiveParams, Project};

const LABELS: [&str; 3] = ["Const  a", "Const.out", "Not  b"];

fn project() -> Project {
    let mut p = Project::default();
    p.graphs.insert(0, CircuitGraph::new(0, "top"));
    p.root = 0;
    p.next_graph_id = 1;
    p
}

struct Frame {
    labels: HashMap<&'static str, Pos2>,
    pixels_per_point: f32,
}

impl Frame {
    fn at(&self, text: &str) -> Pos2 {
        *self
            .labels
            .get(text)
            .unwrap_or_else(|| panic!("missing label {text:?}: {:?}", self.labels))
    }

    /// 节点标题到自身端口标签的屏幕距离：同一节点内的固定世界向量，正比于缩放比。
    fn scale(&self) -> f32 {
        (self.at("Const.out") - self.at("Const  a")).length()
    }

    fn spread(&self) -> f32 {
        (self.at("Not  b") - self.at("Const  a")).length()
    }
}

fn frame(
    ctx: &Context,
    canvas: &mut Canvas,
    editor: &mut EditorHandle,
    events: Vec<Event>,
) -> Frame {
    let input = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(1280.0, 800.0))),
        events,
        ..Default::default()
    };
    let mut labels = HashMap::new();
    let active = HashSet::new();
    let mut out = ctx.run_ui(input, |ui| {
        egui::CentralPanel::default().show(ui, |ui| {
            canvas.show(ui, editor, None, &active, 0);
        });
    });
    for cs in &out.shapes {
        collect_labels(&cs.shape, &mut labels);
    }
    let pixels_per_point = out.pixels_per_point;
    out.textures_delta.clear();
    Frame {
        labels,
        pixels_per_point,
    }
}

fn collect_labels(s: &egui::epaint::Shape, out: &mut HashMap<&'static str, Pos2>) {
    match s {
        egui::epaint::Shape::Text(t) => {
            if let Some(name) = LABELS.iter().find(|n| **n == t.galley.text()) {
                out.insert(name, t.pos);
            }
        }
        egui::epaint::Shape::Vec(v) => {
            for c in v {
                collect_labels(c, out);
            }
        }
        _ => {}
    }
}

fn two_nodes() -> EditorHandle {
    let mut editor = EditorHandle::new(project());
    let (a, b) = {
        let mut e = editor.editor();
        (
            e.add_node(0, NodeKind::Const, "a", PrimitiveParams::None)
                .unwrap(),
            e.add_node(0, NodeKind::Not, "b", PrimitiveParams::None)
                .unwrap(),
        )
    };
    editor.editor().move_node(0, a, [0.0, 0.0]).unwrap();
    editor.editor().move_node(0, b, [200.0, 0.0]).unwrap();
    editor
}

fn zoom_events(lines: f32) -> Vec<Event> {
    vec![
        Event::PointerMoved(Pos2::new(640.0, 400.0)),
        Event::MouseWheel {
            unit: egui::MouseWheelUnit::Line,
            delta: egui::vec2(0.0, lines),
            modifiers: egui::Modifiers {
                ctrl: true,
                ..Default::default()
            },
            phase: egui::TouchPhase::Move,
        },
    ]
}

#[test]
fn ctrl_wheel_zoom_in_spreads_nodes_apart() {
    let ctx = Context::default();
    let mut editor = two_nodes();
    let mut canvas = Canvas::new();

    frame(&ctx, &mut canvas, &mut editor, vec![]);
    let base = frame(&ctx, &mut canvas, &mut editor, vec![]);
    frame(&ctx, &mut canvas, &mut editor, zoom_events(1.0));
    let zoomed = frame(&ctx, &mut canvas, &mut editor, vec![]);

    assert!(
        zoomed.scale() > base.scale() * 1.05,
        "zoom in must scale node geometry up: base={} zoomed={}",
        base.scale(),
        zoomed.scale()
    );
    assert!(
        zoomed.spread() > base.spread() * 1.05,
        "zoom in must increase on-screen node spacing: base={} zoomed={}",
        base.spread(),
        zoomed.spread()
    );
    assert_eq!(
        zoomed.pixels_per_point, base.pixels_per_point,
        "canvas zoom must be snarl's own transform, not egui's global zoom factor"
    );
}

#[test]
fn ctrl_wheel_zoom_out_pulls_nodes_together() {
    let ctx = Context::default();
    let mut editor = two_nodes();
    let mut canvas = Canvas::new();

    frame(&ctx, &mut canvas, &mut editor, vec![]);
    let base = frame(&ctx, &mut canvas, &mut editor, vec![]);
    frame(&ctx, &mut canvas, &mut editor, zoom_events(-1.0));
    let zoomed = frame(&ctx, &mut canvas, &mut editor, vec![]);

    assert!(
        zoomed.scale() < base.scale() * 0.95,
        "zoom out must scale node geometry down: base={} zoomed={}",
        base.scale(),
        zoomed.scale()
    );
    assert!(
        zoomed.spread() < base.spread() * 0.95,
        "zoom out must decrease on-screen node spacing: base={} zoomed={}",
        base.spread(),
        zoomed.spread()
    );
    assert_eq!(zoomed.pixels_per_point, base.pixels_per_point);
}

#[test]
fn default_scale_range_covers_all_three_lod_tiers() {
    let ctx = Context::default();
    let mut editor = two_nodes();
    let mut canvas = Canvas::new();

    frame(&ctx, &mut canvas, &mut editor, vec![]);
    frame(&ctx, &mut canvas, &mut editor, vec![]);

    // 用 Canvas::scale()（即 §14.1 C-3 的真实通道）而不是文本间距：
    // 远档按 §7.7 不渲染任何文本，文本代理量在那里必然消失。
    let mut min = canvas.scale();
    let mut max = canvas.scale();
    for _ in 0..40 {
        frame(&ctx, &mut canvas, &mut editor, zoom_events(-2.0));
        min = min.min(canvas.scale());
    }
    for _ in 0..40 {
        frame(&ctx, &mut canvas, &mut editor, zoom_events(2.0));
        max = max.max(canvas.scale());
    }

    assert!(min < 0.4, "远档 scale < 0.4 不可达，实测最小 {min}");
    assert!(max >= 1.2, "近档 scale ≥ 1.2 不可达，实测最大 {max}");
}

#[test]
fn zoom_does_not_disturb_world_positions() {
    let ctx = Context::default();
    let mut editor = two_nodes();
    let mut canvas = Canvas::new();
    let before = editor.project().graphs[&0].layout.positions.clone();

    frame(&ctx, &mut canvas, &mut editor, vec![]);
    frame(&ctx, &mut canvas, &mut editor, vec![]);
    frame(&ctx, &mut canvas, &mut editor, zoom_events(1.0));
    frame(&ctx, &mut canvas, &mut editor, vec![]);

    assert_eq!(
        editor.project().graphs[&0].layout.positions,
        before,
        "zoom is a view transform; it must not rewrite LayoutData"
    );
}

/// LOD 分档所需的 scale 读取通道：snarl 把世界→屏幕变换挂在 viewer 所在的 egui layer 上，
/// 只能在 viewer 回调内读取（帧结束后 `layer_id_at` 查不到）。
#[derive(Default)]
struct ScaleProbe {
    scale: f32,
}

impl egui_snarl::ui::SnarlViewer<u32> for ScaleProbe {
    fn title(&mut self, node: &u32) -> String {
        format!("N{node}")
    }
    fn inputs(&mut self, _node: &u32) -> usize {
        1
    }
    fn outputs(&mut self, _node: &u32) -> usize {
        1
    }
    fn show_input(
        &mut self,
        _pin: &egui_snarl::InPin,
        ui: &mut egui::Ui,
        _s: &mut egui_snarl::Snarl<u32>,
    ) -> impl egui_snarl::ui::SnarlPin + 'static {
        if let Some(t) = ui.ctx().layer_transform_to_global(ui.layer_id()) {
            self.scale = t.scaling;
        }
        ui.label("in");
        egui_snarl::ui::PinInfo::circle()
    }
    fn show_output(
        &mut self,
        _pin: &egui_snarl::OutPin,
        ui: &mut egui::Ui,
        _s: &mut egui_snarl::Snarl<u32>,
    ) -> impl egui_snarl::ui::SnarlPin + 'static {
        ui.label("out");
        egui_snarl::ui::PinInfo::circle()
    }
}

fn probe_frame(ctx: &Context, snarl: &mut egui_snarl::Snarl<u32>, events: Vec<Event>) -> f32 {
    let style = egui_snarl::ui::SnarlStyle {
        min_scale: Some(0.1),
        max_scale: Some(4.0),
        ..Default::default()
    };
    let input = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(1280.0, 800.0))),
        events,
        ..Default::default()
    };
    let mut probe = ScaleProbe::default();
    let mut out = ctx.run_ui(input, |ui| {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.style_mut().interaction.selectable_labels = false;
            snarl.show(&mut probe, &style, "scale-probe", ui);
        });
    });
    out.textures_delta.clear();
    probe.scale
}

#[test]
fn lod_scale_is_readable_inside_the_viewer() {
    let ctx = Context::default();
    let mut snarl = egui_snarl::Snarl::new();
    snarl.insert_node(Pos2::new(0.0, 0.0), 0u32);
    snarl.insert_node(Pos2::new(200.0, 0.0), 1u32);

    probe_frame(&ctx, &mut snarl, vec![]);
    let base = probe_frame(&ctx, &mut snarl, vec![]);
    assert!(base > 0.0, "snarl must publish a world→screen transform");

    probe_frame(&ctx, &mut snarl, zoom_events(-2.0));
    let out = probe_frame(&ctx, &mut snarl, vec![]);
    assert!(
        out < base,
        "zoom out must lower the published scale: base={base} out={out}"
    );

    for _ in 0..20 {
        probe_frame(&ctx, &mut snarl, zoom_events(2.0));
    }
    let max = probe_frame(&ctx, &mut snarl, vec![]);
    assert!(
        (max - 4.0).abs() < 1e-3,
        "published scale must clamp at the configured max_scale: {max}"
    );

    for _ in 0..20 {
        probe_frame(&ctx, &mut snarl, zoom_events(-2.0));
    }
    let min = probe_frame(&ctx, &mut snarl, vec![]);

    // §7.7 三档阈值 0.4 / 1.2 必须都落在可达区间内。
    assert!(min < 0.4, "LOD 远景档不可达: min={min}");
    assert!(max >= 1.2, "LOD 近景档不可达: max={max}");
}

fn press(pos: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::default(),
    }
}

/// 在 `from` 按下、拖到 `to`、松开，返回松开后的稳定帧。
fn drag(
    ctx: &Context,
    canvas: &mut Canvas,
    editor: &mut EditorHandle,
    from: Pos2,
    to: Pos2,
) -> Frame {
    frame(
        ctx,
        canvas,
        editor,
        vec![Event::PointerMoved(from), press(from, true)],
    );
    for step in 1..=4 {
        let p = from.lerp(to, step as f32 / 4.0);
        frame(ctx, canvas, editor, vec![Event::PointerMoved(p)]);
    }
    frame(
        ctx,
        canvas,
        editor,
        vec![Event::PointerMoved(to), press(to, false)],
    );
    frame(ctx, canvas, editor, vec![])
}

#[test]
fn background_drag_pans_without_touching_layout() {
    let ctx = Context::default();
    let mut editor = two_nodes();
    let mut canvas = Canvas::new();
    let before = editor.project().graphs[&0].layout.positions.clone();

    frame(&ctx, &mut canvas, &mut editor, vec![]);
    let base = frame(&ctx, &mut canvas, &mut editor, vec![]);
    // 空白背景：两节点均在 y=400 一带，取画布左下角。
    let panned = drag(
        &ctx,
        &mut canvas,
        &mut editor,
        Pos2::new(100.0, 700.0),
        Pos2::new(220.0, 740.0),
    );

    let delta = panned.at("Const  a") - base.at("Const  a");
    assert!(
        (delta - egui::vec2(120.0, 40.0)).length() < 2.0,
        "background drag must pan the view by the drag delta: {delta:?}"
    );
    assert_eq!(
        editor.project().graphs[&0].layout.positions,
        before,
        "pan is a view transform; it must not rewrite LayoutData"
    );
}

#[test]
fn node_drag_moves_only_that_node_and_writes_back() {
    let ctx = Context::default();
    let mut editor = two_nodes();
    let mut canvas = Canvas::new();

    frame(&ctx, &mut canvas, &mut editor, vec![]);
    let base = frame(&ctx, &mut canvas, &mut editor, vec![]);
    let b_before = editor.project().graphs[&0].layout.positions[&1];

    let grab = base.at("Not  b") + egui::vec2(10.0, 6.0);
    let after = drag(
        &ctx,
        &mut canvas,
        &mut editor,
        grab,
        grab + egui::vec2(90.0, 60.0),
    );

    let moved_b = after.at("Not  b") - base.at("Not  b");
    assert!(
        (moved_b - egui::vec2(90.0, 60.0)).length() < 2.0,
        "dragged node must follow the pointer: {moved_b:?}"
    );
    assert!(
        (after.at("Const  a") - base.at("Const  a")).length() < 1.0,
        "the other node must not move"
    );

    let positions = &editor.project().graphs[&0].layout.positions;
    assert_eq!(
        positions[&0],
        [0.0, 0.0],
        "untouched node keeps its world position"
    );
    assert_ne!(
        positions[&1], b_before,
        "dragged node position must be written back to core"
    );
}
