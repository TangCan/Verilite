//! T4-02 验收（FR-GUI-14）：全局小地图、真实视口矩形与点击跳转。

mod common;

use common::*;
use verilite_app::ui::canvas::Canvas;
use verilite_app::EditorHandle;
use verilite_core::{NodeKind, PrimitiveParams};

fn linked_pair() -> Gui {
    let mut g = Gui::new(project());
    let (a, b) = {
        let mut e = g.editor.editor();
        let a = e
            .add_node(0, NodeKind::Const, "a", PrimitiveParams::None)
            .unwrap();
        let b = e
            .add_node(0, NodeKind::Not, "b", PrimitiveParams::None)
            .unwrap();
        e.move_node(0, a, [0.0, 0.0]).unwrap();
        e.move_node(0, b, [1800.0, 900.0]).unwrap();
        (a, b)
    };
    {
        let graph = &g.editor.project().graphs[&0];
        let output = graph.nodes[&a].ports[0];
        let input = *graph.nodes[&b]
            .ports
            .iter()
            .find(|port| graph.ports[port].name == "Not.in0")
            .unwrap();
        g.editor
            .editor()
            .connect(0, (a, output), (b, input))
            .unwrap();
    }
    g.settle();
    g.settle();
    g
}

fn zoom_in(g: &mut Gui) {
    for _ in 0..6 {
        g.zoom_at(content_center(g), 3.0, 1);
        g.settle_transform();
    }
}

#[test]
fn minimap_includes_unmounted_nodes_wires_and_the_exact_viewport() {
    let mut g = linked_pair();
    zoom_in(&mut g);
    let ids = g.ids();
    assert_eq!(g.canvas.node_count(), 1, "夹具必须先裁掉一个节点");
    let positions = g.editor.project().graphs[&0].layout.positions.clone();

    let out = g.settle();
    let panel = g.canvas.minimap_rect().expect("画布应显示小地图");
    assert!(has_text(&out, "Overview"));
    assert_eq!(g.canvas.minimap_node_count(), ids.len());
    assert_eq!(g.canvas.minimap_wire_count(), 1);
    for id in ids {
        let rect = g
            .canvas
            .minimap_node_rect(id)
            .expect("全图节点都应在小地图中");
        assert!(panel.contains_rect(rect), "节点缩略图越出面板：{rect:?}");
    }
    let viewport = g.canvas.minimap_viewport_rect().expect("应画出当前视口");
    assert!(panel.contains_rect(viewport));
    assert!(g.canvas.world_viewport().is_some());
    assert_eq!(
        g.editor.project().graphs[&0].layout.positions,
        positions,
        "小地图只是视图，不得改写布局"
    );
}

#[test]
fn clicking_an_unmounted_node_recenters_without_editing_or_navigating() {
    let mut g = linked_pair();
    zoom_in(&mut g);
    let ids = g.ids();
    let target = *ids
        .iter()
        .find(|id| !g.canvas.mounted_ids().contains(id))
        .expect("夹具必须先裁掉一个节点");
    let untouched = *ids.iter().find(|id| **id != target).unwrap();
    g.canvas.select(Some(untouched));
    let positions = g.editor.project().graphs[&0].layout.positions.clone();
    let graph = g.graph;
    let nav = g.nav.path().to_vec();
    let scale = g.canvas.scale();

    let target_rect = g.canvas.minimap_node_rect(target).unwrap();
    let before = g.canvas.world_viewport().unwrap().center();
    g.click(target_rect.center());
    g.settle();
    let after = g.canvas.world_viewport().unwrap().center();

    assert!((before - after).length() > 500.0, "视口没有跳到远端节点");
    assert!(
        g.canvas.mounted_ids().contains(&target),
        "跳转后目标节点未挂载"
    );
    assert!(
        (after - g.position(target)).length() < 120.0,
        "目标未落在视口中心附近"
    );
    assert_eq!(g.canvas.scale(), scale, "点击跳转不得改变缩放");
    assert_eq!(g.canvas.selected(), Some(untouched), "小地图点击不得改选中");
    assert_eq!(g.editor.project().graphs[&0].layout.positions, positions);
    assert_eq!(g.graph, graph);
    assert_eq!(g.nav.path(), nav);
}

#[test]
fn minimap_viewport_tracks_pan_and_zoom_without_moving_nodes() {
    let mut g = linked_pair();
    let positions = g.editor.project().graphs[&0].layout.positions.clone();
    let before_world = g.canvas.world_viewport().unwrap();
    let start = g.canvas.area().unwrap().min + egui::vec2(30.0, 70.0);

    g.drag(start, start + egui::vec2(90.0, 45.0));
    let panned_world = g.canvas.world_viewport().unwrap();
    let panned_screen = g.canvas.minimap_viewport_rect().unwrap();
    assert!((panned_world.center() - before_world.center()).length() > 10.0);
    assert!(g.canvas.area().unwrap().contains_rect(panned_screen));

    zoom_in(&mut g);
    let zoomed = g.canvas.world_viewport().unwrap();
    assert!(
        zoomed.width() < panned_world.width(),
        "放大后世界视口应变窄"
    );
    assert!(g.canvas.minimap_viewport_rect().is_some());
    assert_eq!(g.editor.project().graphs[&0].layout.positions, positions);
}

#[test]
fn empty_graph_and_graph_switch_do_not_reuse_stale_minimap_targets() {
    let mut g = Gui::new(project());
    let out = g.settle();
    assert!(has_text(&out, "empty graph"));
    let viewport = g.canvas.world_viewport().unwrap();
    g.click(g.canvas.minimap_rect().unwrap().center());
    g.settle();
    assert_eq!(g.canvas.world_viewport(), Some(viewport));
    assert_eq!(g.canvas.node_count(), 0);

    let child = g.editor.editor().create_subgraph("child").unwrap();
    g.editor
        .editor()
        .add_node(child, NodeKind::Not, "child", PrimitiveParams::None)
        .unwrap();
    g.graph = child;
    g.settle();
    assert_eq!(g.canvas.minimap_node_count(), 1);
    assert_eq!(g.graph, child, "小地图不得切换层次图");

    g.canvas.reset_view();
    g.settle();
    assert_eq!(g.canvas.minimap_node_count(), 1);
    assert!(g.canvas.world_viewport().is_some());
}

#[test]
fn tiny_canvas_hides_minimap_and_still_renders() {
    let ctx = egui::Context::default();
    let mut editor = EditorHandle::new(project());
    let mut canvas = Canvas::new();
    let active = std::collections::HashSet::new();
    for _ in 0..2 {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(120.0, 100.0),
            )),
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                canvas.show(ui, &mut editor, None, &active, 0);
            });
        });
        out.textures_delta.clear();
    }
    assert!(canvas.minimap_rect().is_none());
}
