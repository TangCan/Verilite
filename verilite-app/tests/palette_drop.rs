//! T0-11 验收（GUI 通路）：真实鼠标事件驱动的调色板拖出、引脚连线与属性面板。
//! T1b-02 补 9 种 P1 运算的同一条拖出通路（FR-GUI-21）。

mod common;

use common::*;
use egui::Event;
use verilite_app::ui::palette::{self, BEHAVIOR_KINDS, P0_KINDS, P1_KINDS};
use verilite_core::{Direction, NodeKind, PrimitiveParams, SubmoduleRef};

// ---------- 拖出 ----------

#[test]
fn dragging_a_palette_item_creates_a_node_at_the_drop_point() {
    let mut g = Gui::new(project());
    g.settle();
    let out = g.settle();
    let btn = palette_button(&out, NodeKind::Not);
    assert!(btn.x < 140.0, "按钮应在左侧调色板内，实得 {btn:?}");

    g.drag(btn, DROP);
    assert_eq!(g.editor.project().graphs[&0].nodes.len(), 1, "拖出未建节点");
    let (id, node) = g.editor.project().graphs[&0].nodes.iter().next().unwrap();
    assert_eq!(node.kind, NodeKind::Not);
    assert_eq!(node.name, "not_0");

    let pos = g.editor.project().graphs[&0].layout.positions[id];
    let scale = g.canvas.scale();
    let expect = (DROP - egui::vec2(140.0, 0.0)) / scale;
    assert!(
        (pos[0] - expect.x).abs() < 400.0 && (pos[1] - expect.y).abs() < 400.0,
        "落点世界坐标 {pos:?} 与屏幕落点换算 {expect:?} 量级不符（scale={scale}）"
    );
}

#[test]
fn all_twenty_p0_kinds_can_be_dragged_out() {
    let mut g = Gui::with_sub();
    g.settle();
    for (i, kind) in P0_KINDS.into_iter().enumerate() {
        let out = g.settle();
        let btn = palette_button(&out, kind);
        // 落点栅格要留在画布列内（左右两栏 + 激励面板后，画布约 x∈[350,790]）。
        let target = Pos2::new(
            400.0 + (i % 5) as f32 * 70.0,
            200.0 + (i / 5) as f32 * 140.0,
        );
        g.drag(btn, target);
        assert_eq!(
            g.editor.project().graphs[&0].nodes.len(),
            i + 1,
            "{kind:?} 拖出失败，诊断 {:?}",
            g.sink
                .iter()
                .map(|d| (d.code, d.message.clone()))
                .collect::<Vec<_>>()
        );
    }
    assert_eq!(g.canvas.node_count(), 20);
    let kinds: Vec<NodeKind> = g.editor.project().graphs[&0]
        .nodes
        .values()
        .map(|n| n.kind)
        .collect();
    for k in P0_KINDS {
        let want = match k {
            NodeKind::Submodule(_) => NodeKind::Submodule(SubmoduleRef { graph: 1 }),
            other => other,
        };
        assert!(kinds.contains(&want), "{want:?} 未出现在画布上");
    }
}

/// FR-GUI-21：9 种 P1 运算都能从调色板拖到画布上，属性面板给的是「该类型无可编辑参数」。
#[test]
fn all_nine_p1_kinds_can_be_dragged_out() {
    let mut g = Gui::new(project());
    g.settle();
    for (i, kind) in P1_KINDS.into_iter().enumerate() {
        let out = g.settle();
        let btn = palette_button(&out, kind);
        // 三列栅格，落点仍留在画布列内（画布约 x∈[350,790]）。
        let target = Pos2::new(
            400.0 + (i % 3) as f32 * 90.0,
            220.0 + (i / 3) as f32 * 140.0,
        );
        g.drag(btn, target);
        assert_eq!(
            g.editor.project().graphs[&0].nodes.len(),
            i + 1,
            "{kind:?} 拖出失败，诊断 {:?}",
            g.sink
                .iter()
                .map(|d| (d.code, d.message.clone()))
                .collect::<Vec<_>>()
        );
    }
    assert_eq!(g.canvas.node_count(), 9, "9 种 P1 运算都要留在画布上");

    // 最后拖出的是 Ge：类型标签来自 `kind_label`，参数字段恒空（需求 §4.6.4 没给 P1 运算参数）。
    let out = g.settle();
    let t = all_texts(&out);
    assert!(
        t.iter().any(|s| s == "类型：Ge"),
        "属性面板未显示选中节点的类型：{t:?}"
    );
    assert!(
        t.iter().any(|s| s == "该类型无可编辑参数"),
        "P1 运算无参数，属性面板该给这条提示：{t:?}"
    );
}

#[test]
fn both_behavior_nodes_can_be_dragged_out() {
    let mut g = Gui::new(project());
    g.settle();
    for (index, kind) in BEHAVIOR_KINDS.into_iter().enumerate() {
        let out = g.settle();
        let button = palette_button(&out, kind);
        g.drag(button, Pos2::new(460.0 + index as f32 * 120.0, 420.0));
        assert_eq!(
            g.editor.project().graphs[&0].nodes.len(),
            index + 1,
            "{kind:?} 拖出失败，诊断 {:?}",
            g.sink
                .iter()
                .map(|d| (d.code, d.message.clone()))
                .collect::<Vec<_>>()
        );
    }
    let nodes: Vec<_> = g.editor.project().graphs[&0].nodes.values().collect();
    for kind in BEHAVIOR_KINDS {
        let node = nodes.iter().find(|node| node.kind == kind).unwrap();
        assert_eq!(node.params, palette::default_params(kind));
    }
}

#[test]
fn dropping_outside_the_canvas_creates_nothing() {
    let mut g = Gui::new(project());
    g.settle();
    let out = g.settle();
    let btn = palette_button(&out, NodeKind::Const);
    // 释放点回到调色板自身：不构成一次投放。
    g.drag(btn, btn + egui::vec2(0.0, 20.0));
    assert_eq!(g.editor.project().graphs[&0].nodes.len(), 0);
}

#[test]
fn a_dropped_node_is_selected_and_shows_in_the_properties_panel() {
    let mut g = Gui::new(project());
    g.settle();
    let out = g.settle();
    let btn = palette_button(&out, NodeKind::Const);
    let out = g.drag(btn, DROP);
    let id = *g.editor.project().graphs[&0].nodes.keys().next().unwrap();
    assert_eq!(g.canvas.selected(), Some(id));
    let t = all_texts(&out);
    assert!(
        t.iter().any(|s| s.contains("属性")),
        "属性面板未渲染标题：{t:?}"
    );
    assert!(
        t.iter().any(|s| s == "not_0" || s == "const_0"),
        "属性面板未显示节点名：{t:?}"
    );
}

// ---------- 连线 ----------

#[test]
fn dragging_between_pins_creates_a_core_wire() {
    let mut g = Gui::new(project());
    {
        let mut e = g.editor.editor();
        let a = e
            .add_node(0, NodeKind::Const, "a", PrimitiveParams::None)
            .unwrap();
        let b = e
            .add_node(0, NodeKind::Not, "b", PrimitiveParams::None)
            .unwrap();
        e.move_node(0, a, [0.0, 0.0]).unwrap();
        e.move_node(0, b, [320.0, 60.0]).unwrap();
    }
    g.settle();
    let out = g.settle();
    let from = pin(&out, "Const.out", Direction::Out);
    let to = pin(&out, "Not.in0", Direction::In);
    g.drag(from, to);
    assert_eq!(
        g.editor.project().graphs[&0].wires.len(),
        1,
        "引脚拖拽未建连线，诊断 {:?}",
        g.sink
            .iter()
            .map(|d| (d.code, d.message.clone()))
            .collect::<Vec<_>>()
    );
    assert_eq!(g.canvas.wire_count(), 1);
}

/// egui-snarl 的断连手势是右键点引脚；拖到空白处只会弹上下文菜单，不删线。
#[test]
fn right_clicking_a_pin_disconnects_and_writes_back() {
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
        e.move_node(0, b, [320.0, 60.0]).unwrap();
        (a, b)
    };
    {
        let g0 = &g.editor.project().graphs[&0];
        let ap = g0.nodes[&a].ports[0];
        let bp = *g0.nodes[&b]
            .ports
            .iter()
            .find(|p| g0.ports[p].name == "Not.in0")
            .unwrap();
        g.editor.editor().connect(0, (a, ap), (b, bp)).unwrap();
    }
    g.settle();
    let out = g.settle();
    assert_eq!(g.canvas.wire_count(), 1);

    g.right_click(pin(&out, "Not.in0", Direction::In));
    g.settle();
    assert_eq!(
        (
            g.editor.project().graphs[&0].wires.len(),
            g.canvas.wire_count()
        ),
        (0, 0),
        "断连未写回内核"
    );
}

// ---------- 属性面板 ----------

#[test]
fn selecting_a_node_by_clicking_its_body_opens_its_parameters() {
    let mut g = Gui::new(project());
    let id = g
        .editor
        .editor()
        .add_node(
            0,
            NodeKind::Const,
            "c",
            palette::default_params(NodeKind::Const),
        )
        .unwrap();
    g.editor.editor().move_node(0, id, [0.0, 0.0]).unwrap();
    g.settle();
    // 参数摘要只在近景画，而单节点图的 auto-fit 停在 1.105（中档）：以标题为锚放大，
    // snarl 钉住指针下的世界点，节点不会被推出视口。
    let title = find_text(&g.settle_transform(), "Const  c");
    let out = g.zoom_at(title, 1.0, 3);
    // 节点体渲染参数摘要，点它即选中。
    let body = find_text(&out, "= 1'b0") + egui::vec2(4.0, 4.0);
    g.click(body);
    assert_eq!(g.canvas.selected(), Some(id), "点击节点体未选中");
    let out = g.settle();
    let t = all_texts(&out);
    assert!(
        t.iter().any(|s| s.contains('●')),
        "选中节点标题未标记：{t:?}"
    );
}

#[test]
fn the_properties_panel_edits_the_selected_node_through_the_gui() {
    let mut g = Gui::new(project());
    let id = g
        .editor
        .editor()
        .add_node(
            0,
            NodeKind::Const,
            "c",
            palette::default_params(NodeKind::Const),
        )
        .unwrap();
    g.settle();
    g.canvas.select(Some(id));
    let out = g.settle();
    let t = all_texts(&out);
    assert!(t.iter().any(|s| s == "0"), "Const 位串字段未渲染：{t:?}");

    // 面板文本框：定位到右栏内的位串文本，全选后键入新值。
    let field = find_text(&out, "0");
    assert!(
        field.x > 1000.0,
        "位串字段应在右侧属性面板内，实得 {field:?}"
    );
    g.click(field);
    g.frame(vec![ctrl(egui::Key::A)]);
    for ch in ['1', '0', '1'] {
        g.frame(vec![Event::Text(ch.to_string())]);
    }
    let out = g.settle();
    let apply = find_text(&out, "应用") + egui::vec2(6.0, 6.0);
    g.click(apply);
    g.settle();

    assert_eq!(
        g.editor.project().graphs[&0].nodes[&id].params,
        PrimitiveParams::Const(verilite_core::LogicVec::from_slice(&[
            verilite_core::Logic4::One,
            verilite_core::Logic4::Zero,
            verilite_core::Logic4::One,
        ])),
        "GUI 应用未写回内核，诊断 {:?}",
        g.sink
            .iter()
            .map(|d| (d.code, d.message.clone()))
            .collect::<Vec<_>>()
    );
}

#[test]
fn an_illegal_value_typed_into_the_panel_lands_in_the_diagnostic_sink() {
    let mut g = Gui::new(project());
    let id = g
        .editor
        .editor()
        .add_node(
            0,
            NodeKind::Const,
            "c",
            palette::default_params(NodeKind::Const),
        )
        .unwrap();
    g.settle();
    g.canvas.select(Some(id));
    let out = g.settle();
    let field = find_text(&out, "0");
    g.click(field);
    g.frame(vec![ctrl(egui::Key::A)]);
    g.frame(vec![Event::Text("q".into())]);
    let out = g.settle();
    let apply = find_text(&out, "应用") + egui::vec2(6.0, 6.0);
    g.click(apply);
    g.settle();

    assert!(
        g.sink
            .iter()
            .any(|d| d.code == verilite_core::DiagCode::ParamInvalid),
        "非法位串未产生 ParamInvalid，实得 {:?}",
        g.sink.iter().map(|d| d.code).collect::<Vec<_>>()
    );
    assert_eq!(
        g.editor.project().graphs[&0].nodes[&id].params,
        palette::default_params(NodeKind::Const),
        "被拒绝的编辑不得改动模型"
    );
}
