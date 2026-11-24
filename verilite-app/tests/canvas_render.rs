//! 画布无头渲染验证：直接驱动 egui，检查 tessellation 输出。
//! 本机桌面锁屏，无法目视窗口，故以 egui 输出形状与文本作为渲染证据。

use std::collections::HashSet;

use egui::{Context, Pos2, RawInput, Rect};
use verilite_app::ui::canvas::Canvas;
use verilite_app::EditorHandle;
use verilite_core::{CircuitGraph, GraphId, NodeKind, PortKind, PrimitiveParams, Project};

fn project() -> Project {
    let mut p = Project::default();
    p.graphs.insert(0, CircuitGraph::new(0, "top"));
    p.root = 0;
    p.next_graph_id = 1;
    p
}

/// 同一 `Context` 跨帧复用：snarl 的节点矩形存在 egui memory 里，换 Context 会丢。
fn render(
    ctx: &Context,
    canvas: &mut Canvas,
    editor: &mut EditorHandle,
    graph: GraphId,
) -> egui::FullOutput {
    let input = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(1280.0, 800.0))),
        ..Default::default()
    };
    let mut out = ctx.run_ui(input, |ui| {
        let active = HashSet::new();
        egui::CentralPanel::default().show(ui, |ui| {
            canvas.show(ui, editor, None, &active, graph);
        });
    });
    out.textures_delta.clear();
    out
}

fn texts(out: &egui::FullOutput) -> Vec<String> {
    out.shapes
        .iter()
        .filter_map(|cs| match &cs.shape {
            egui::epaint::Shape::Text(t) => Some(t.galley.text().to_owned()),
            _ => None,
        })
        .collect()
}

/// 连线被 snarl 画成嵌在 `Shape::Vec` 里的 `Path`，必须递归计数。
fn count_paths(shapes: &[egui::epaint::ClippedShape]) -> usize {
    fn walk(s: &egui::epaint::Shape) -> usize {
        match s {
            egui::epaint::Shape::Path(_) => 1,
            egui::epaint::Shape::Vec(v) => v.iter().map(walk).sum(),
            _ => 0,
        }
    }
    shapes.iter().map(|cs| walk(&cs.shape)).sum()
}

fn boundary(kind: PortKind) -> PrimitiveParams {
    PrimitiveParams::Boundary { port_kind: kind }
}

#[test]
fn empty_graph_renders_a_canvas() {
    let ctx = Context::default();
    let mut editor = EditorHandle::new(project());
    let mut canvas = Canvas::new();
    let out = render(&ctx, &mut canvas, &mut editor, 0);
    assert_eq!(canvas.node_count(), 0);
    assert!(!out.shapes.is_empty(), "canvas must paint something");
    assert!(texts(&out).contains(&"Overview".to_owned()));
    assert!(texts(&out).contains(&"empty graph".to_owned()));
    assert!(texts(&out).iter().all(|text| {
        !text.starts_with("Const  ") && !text.starts_with("Not  ") && text != "Const.out"
    }));
}

#[test]
fn nodes_render_titles_and_port_names() {
    let ctx = Context::default();
    let mut editor = EditorHandle::new(project());
    {
        let mut e = editor.editor();
        e.add_node(0, NodeKind::Clock, "clk", PrimitiveParams::None)
            .unwrap();
        e.add_node(0, NodeKind::Input, "data_in", boundary(PortKind::Data))
            .unwrap();
        e.add_node(0, NodeKind::Not, "inv", PrimitiveParams::None)
            .unwrap();
    }
    let mut canvas = Canvas::new();
    render(&ctx, &mut canvas, &mut editor, 0);
    let out = render(&ctx, &mut canvas, &mut editor, 0);
    assert_eq!(canvas.node_count(), 3);

    let t = texts(&out);
    assert!(
        t.iter().any(|s| s.contains("Clock") && s.contains("clk")),
        "{t:?}"
    );
    assert!(
        t.iter()
            .any(|s| s.contains("Input") && s.contains("data_in")),
        "{t:?}"
    );
    assert!(
        t.iter().any(|s| s.contains("Not") && s.contains("inv")),
        "{t:?}"
    );
    assert!(t.iter().any(|s| s == "Not.in0"), "{t:?}");
    assert!(t.iter().any(|s| s == "Not.out"), "{t:?}");
}

/// FR-GUI-21 的渲染判据：9 种 P1 运算各画出标题与 `in0` / `in1` / `out` 三个引脚名。
#[test]
fn p1_operators_render_titles_and_port_names() {
    use verilite_app::ui::palette::{kind_label, P1_KINDS};

    let ctx = Context::default();
    let mut editor = EditorHandle::new(project());
    let mut canvas = Canvas::new();
    let mut placed = Vec::new();
    for (i, kind) in P1_KINDS.into_iter().enumerate() {
        let name = format!("p{i}");
        let id = editor
            .editor()
            .add_node(0, kind, &name, PrimitiveParams::None)
            .unwrap();
        editor
            .editor()
            .move_node(
                0,
                id,
                [60.0 + (i % 3) as f32 * 300.0, 60.0 + (i / 3) as f32 * 200.0],
            )
            .unwrap();
        placed.push((kind_label(kind), name));
    }

    render(&ctx, &mut canvas, &mut editor, 0);
    let out = render(&ctx, &mut canvas, &mut editor, 0);
    assert_eq!(canvas.node_count(), 9);

    let t = texts(&out);
    for (label, name) in placed {
        assert!(
            t.iter()
                .any(|s| s.contains(label) && s.contains(name.as_str())),
            "{label} 的标题与实例名没画出来：{t:?}"
        );
        for port in ["in0", "in1", "out"] {
            let pin = format!("{label}.{port}");
            assert!(t.iter().any(|s| s == &pin), "{pin} 未画成引脚名：{t:?}");
        }
    }
}

#[test]
fn wired_graph_paints_more_than_unwired() {
    let mut editor = EditorHandle::new(project());
    let (a, b) = {
        let mut e = editor.editor();
        let a = e
            .add_node(0, NodeKind::Const, "a", PrimitiveParams::None)
            .unwrap();
        let b = e
            .add_node(0, NodeKind::Not, "b", PrimitiveParams::None)
            .unwrap();
        (a, b)
    };
    let (ap, bp) = {
        let g = &editor.project().graphs[&0];
        let ap = *g.nodes[&a].ports.first().unwrap();
        let bp = *g.nodes[&b]
            .ports
            .iter()
            .find(|p| g.ports[p].name == "Not.in0")
            .unwrap();
        (ap, bp)
    };
    editor.editor().connect(0, (a, ap), (b, bp)).unwrap();
    assert_eq!(editor.project().graphs[&0].wires.len(), 1);
    editor.editor().move_node(0, a, [0.0, 0.0]).unwrap();
    editor.editor().move_node(0, b, [300.0, 120.0]).unwrap();

    let ctx = Context::default();
    let mut canvas = Canvas::new();
    render(&ctx, &mut canvas, &mut editor, 0);
    let wired = render(&ctx, &mut canvas, &mut editor, 0);

    let mut plain = EditorHandle::new(project());
    let (pa, pb) = {
        let mut e = plain.editor();
        let pa = e
            .add_node(0, NodeKind::Const, "a", PrimitiveParams::None)
            .unwrap();
        let pb = e
            .add_node(0, NodeKind::Not, "b", PrimitiveParams::None)
            .unwrap();
        (pa, pb)
    };
    plain.editor().move_node(0, pa, [0.0, 0.0]).unwrap();
    plain.editor().move_node(0, pb, [300.0, 120.0]).unwrap();
    let ctx2 = Context::default();
    let mut canvas2 = Canvas::new();
    render(&ctx2, &mut canvas2, &mut plain, 0);
    let unwired = render(&ctx2, &mut canvas2, &mut plain, 0);

    assert_eq!(canvas.wire_count(), 1);
    assert_eq!(canvas2.wire_count(), 0);
    assert_eq!(
        count_paths(&wired.shapes),
        count_paths(&unwired.shapes) + 1,
        "one wire must add exactly one painted path"
    );
}

#[test]
fn canvas_tracks_core_additions_and_removals() {
    let ctx = Context::default();
    let mut editor = EditorHandle::new(project());
    let mut canvas = Canvas::new();
    render(&ctx, &mut canvas, &mut editor, 0);
    assert_eq!(canvas.node_count(), 0);

    let id = editor
        .editor()
        .add_node(0, NodeKind::Const, "c", PrimitiveParams::None)
        .unwrap();
    let out = render(&ctx, &mut canvas, &mut editor, 0);
    assert_eq!(canvas.node_count(), 1);
    assert!(texts(&out).contains(&"Const  c".to_owned()));

    editor.editor().remove_node(0, id).unwrap();
    let out = render(&ctx, &mut canvas, &mut editor, 0);
    assert_eq!(canvas.node_count(), 0);
    assert!(!texts(&out).contains(&"Const  c".to_owned()));
    assert!(texts(&out).contains(&"empty graph".to_owned()));
}

#[test]
fn layout_positions_are_written_back_to_core() {
    let ctx = Context::default();
    let mut editor = EditorHandle::new(project());
    let id = editor
        .editor()
        .add_node(0, NodeKind::Const, "c", PrimitiveParams::None)
        .unwrap();
    editor.editor().move_node(0, id, [120.0, -40.0]).unwrap();

    let mut canvas = Canvas::new();
    render(&ctx, &mut canvas, &mut editor, 0);
    render(&ctx, &mut canvas, &mut editor, 0);

    assert_eq!(
        editor.project().graphs[&0]
            .layout
            .positions
            .get(&id)
            .copied(),
        Some([120.0, -40.0])
    );
}

#[test]
fn switching_graphs_resets_the_canvas() {
    let ctx = Context::default();
    let mut editor = EditorHandle::new(project());
    editor
        .editor()
        .add_node(0, NodeKind::Const, "a", PrimitiveParams::None)
        .unwrap();
    let sub = editor.editor().create_subgraph("child").unwrap();
    editor
        .editor()
        .add_node(sub, NodeKind::Input, "d", boundary(PortKind::Data))
        .unwrap();

    let mut canvas = Canvas::new();
    render(&ctx, &mut canvas, &mut editor, 0);
    assert_eq!(canvas.node_count(), 1);
    render(&ctx, &mut canvas, &mut editor, sub);
    let out = render(&ctx, &mut canvas, &mut editor, sub);
    assert_eq!(canvas.node_count(), 1);
    assert!(texts(&out).iter().any(|s| s.contains('d')));
    assert!(!texts(&out).iter().any(|s| s.contains("Const")));
}
