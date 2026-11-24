//! T2-10 验收（需求 FR-GUI-18，设计 §6.2.1 / §7.7）：多选与封装子模块。
//!
//! 内核 API 的 8 个单测在 `verilite-core/src/editor.rs` 里已覆盖模型侧形状。
//! 这里判 GUI 能把「Shift+点击成组 → 面板封装 → 双击进入 → 面包屑返回 → undo/redo」
//! 整条链走通，且边界端口类型仍由 core 口径回传。

mod common;

use common::*;
use verilite_core::{Direction, GraphId, NodeId, NodeKind, PortKind, PrimitiveParams};

/// 建 `Input a → And g → Not n → Output z`。g、n 可封装，a、z 是边界反例。
fn chain() -> (Gui, NodeId, NodeId) {
    let mut g = Gui::new(project());
    let (input, gate, not, output) = {
        let mut e = g.editor.editor();
        let input = e
            .add_node(
                0,
                NodeKind::Input,
                "a",
                PrimitiveParams::Boundary {
                    port_kind: PortKind::Data,
                },
            )
            .unwrap();
        let gate = e
            .add_node(0, NodeKind::And, "g", PrimitiveParams::None)
            .unwrap();
        let not = e
            .add_node(0, NodeKind::Not, "n", PrimitiveParams::None)
            .unwrap();
        let output = e
            .add_node(
                0,
                NodeKind::Output,
                "z",
                PrimitiveParams::Boundary {
                    port_kind: PortKind::Data,
                },
            )
            .unwrap();
        e.move_node(0, input, [-270.0, -90.0]).unwrap();
        e.move_node(0, gate, [-90.0, 0.0]).unwrap();
        e.move_node(0, not, [90.0, 0.0]).unwrap();
        e.move_node(0, output, [270.0, 90.0]).unwrap();
        (input, gate, not, output)
    };
    let ends = {
        let gr = &g.editor.project().graphs[&0];
        [
            (
                input,
                gr.nodes[&input].ports[0],
                gate,
                gr.nodes[&gate].ports[0],
            ),
            (gate, gr.nodes[&gate].ports[2], not, gr.nodes[&not].ports[0]),
            (
                not,
                gr.nodes[&not].ports[1],
                output,
                gr.nodes[&output].ports[0],
            ),
        ]
    };
    for (from, fp, to, tp) in ends {
        g.editor.editor().connect(0, (from, fp), (to, tp)).unwrap();
    }
    g.settle_transform();
    (g, gate, not)
}

fn body_at(g: &mut Gui, label: &str) -> Pos2 {
    let out = g.settle_transform();
    find_text_containing(&out, label) + egui::vec2(6.0, 8.0)
}

fn button_at(g: &mut Gui, label: &str) -> Pos2 {
    let out = g.settle();
    find_text_containing(&out, label) + egui::vec2(6.0, 6.0)
}

fn graph_names(g: &Gui, graph: GraphId) -> Vec<String> {
    let mut v: Vec<String> = g.editor.project().graphs[&graph]
        .nodes
        .values()
        .map(|n| n.name.clone())
        .collect();
    v.sort();
    v
}

fn graph_by_name(g: &Gui, name: &str) -> GraphId {
    *g.editor
        .project()
        .graphs
        .iter()
        .find(|(_, graph)| graph.name == name)
        .map(|(id, _)| id)
        .unwrap_or_else(|| panic!("未找到名为 {name:?} 的图"))
}

fn instance(g: &Gui, graph: GraphId) -> (NodeId, GraphId) {
    let graph = &g.editor.project().graphs[&graph];
    let (id, node) = graph
        .nodes
        .iter()
        .find(|(_, n)| matches!(n.kind, NodeKind::Submodule(_)))
        .expect("封装后父图应留下一个 Submodule 实例");
    let NodeKind::Submodule(r) = node.kind else {
        unreachable!("上一步已按 Submodule 过滤");
    };
    (*id, r.graph)
}

fn select_pair(g: &mut Gui) {
    let at = body_at(g, "And  g");
    g.shift_click(at);
    let at = body_at(g, "Not  n");
    g.shift_click(at);
}

fn encapsulate_pair(g: &mut Gui) {
    select_pair(g);
    let out = g.settle_transform();
    assert!(
        has_text(&out, "封装 2 个"),
        "面板没统计成组数量：{:?}",
        all_texts(&out)
    );
    let at = button_at(g, "封装 2 个");
    g.click(at);
    g.settle_transform();
}

#[test]
fn shift_click_toggles_the_group_and_the_panel_count() {
    let (mut g, gate, not) = chain();
    assert!(g.canvas.group().is_empty());
    assert!(has_text(&g.settle(), "封装 0 个"));

    let at = body_at(&mut g, "And  g");
    g.shift_click(at);
    assert_eq!(g.canvas.group(), &[gate], "首次 Shift+点击未加入成组");
    let out = g.settle();
    assert!(
        has_text(&out, "封装 1 个"),
        "面板未显示单选数量：{:?}",
        all_texts(&out)
    );
    assert!(!has_text(&out, "Shift+点击画布可多选"));

    let at = body_at(&mut g, "Not  n");
    g.shift_click(at);
    assert_eq!(
        g.canvas.group(),
        &[gate, not],
        "第二次 Shift+点击未追加成组"
    );
    let out = g.settle();
    assert!(
        has_text(&out, "封装 2 个"),
        "面板未显示多选数量：{:?}",
        all_texts(&out)
    );

    let at = body_at(&mut g, "And  g");
    g.shift_click(at);
    assert_eq!(
        g.canvas.group(),
        &[not],
        "再次 Shift+点击同一节点未移出成组"
    );
    let out = g.settle();
    assert!(
        has_text(&out, "封装 1 个"),
        "移出后计数未回落：{:?}",
        all_texts(&out)
    );
}

#[test]
fn clicking_disabled_encapsulate_button_changes_nothing() {
    let (mut g, ..) = chain();
    let before = g.editor.project().clone();
    let at = button_at(&mut g, "封装 0 个");
    g.click(at);
    g.settle_transform();
    assert_eq!(
        g.editor.project(),
        &before,
        "未选中任何节点时封装按钮不应落地"
    );
    assert_eq!(g.editor.project().graphs.len(), 1);
}

#[test]
fn shift_selecting_two_nodes_then_clicking_encapsulate_builds_the_child_graph() {
    let (mut g, _, _) = chain();
    let parent_wires = g.editor.project().graphs[&0].wires.len();
    encapsulate_pair(&mut g);

    let child = graph_by_name(&g, "sub_0");
    assert_eq!(g.editor.project().graphs.len(), 2, "封装未创建子图");
    assert_eq!(graph_names(&g, 0), ["a", "sub_0", "z"], "父图节点集合不对");
    assert_eq!(
        graph_names(&g, child),
        ["a", "g", "n", "z"],
        "子图节点集合不对"
    );
    assert_eq!(instance(&g, 0).1, child, "实例没有指向新子图");
    assert_eq!(g.canvas.group(), &[] as &[NodeId], "封装后成组未清空");

    let parent = &g.editor.project().graphs[&0];
    let (inst_id, _) = instance(&g, 0);
    let inst = &parent.nodes[&inst_id];
    let ports: Vec<(String, Direction)> = inst
        .ports
        .iter()
        .map(|p| (parent.ports[p].name.clone(), parent.ports[p].direction))
        .collect();
    assert_eq!(
        ports,
        [
            ("a".to_owned(), Direction::In),
            ("z".to_owned(), Direction::Out)
        ]
    );
    assert_eq!(parent.wires.len(), 2, "跨界连线没有留在父图");
    assert_eq!(
        g.editor.project().graphs[&child].wires.len(),
        parent_wires,
        "子图连线数不对"
    );
}

#[test]
fn encapsulation_creates_data_boundary_ports() {
    let (mut g, _, _) = chain();
    encapsulate_pair(&mut g);
    let child = graph_by_name(&g, "sub_0");
    let graph = &g.editor.project().graphs[&child];
    let a = graph
        .nodes
        .values()
        .find(|n| n.name == "a")
        .expect("子图缺少边界 a");
    let z = graph
        .nodes
        .values()
        .find(|n| n.name == "z")
        .expect("子图缺少边界 z");
    let boundary = PrimitiveParams::Boundary {
        port_kind: PortKind::Data,
    };
    assert_eq!(a.kind, NodeKind::Input);
    assert_eq!(a.params, boundary);
    assert_eq!(z.kind, NodeKind::Output);
    assert_eq!(z.params, boundary);
}

#[test]
fn encapsulating_a_boundary_node_is_rejected() {
    let (mut g, _, _) = chain();
    let before = g.editor.project().clone();
    let at = body_at(&mut g, "Input  a");
    g.shift_click(at);
    assert_eq!(g.canvas.group().len(), 1, "夹具未点中边界节点");
    let out = g.settle();
    assert!(
        has_text(&out, "封装 1 个"),
        "反例夹具未打开按钮：{:?}",
        all_texts(&out)
    );
    let at = button_at(&mut g, "封装 1 个");
    g.click(at);
    g.settle_transform();
    assert_eq!(g.editor.project(), &before, "边界节点被 GUI 入口误封装");
    assert_eq!(g.editor.project().graphs.len(), 1);
}

#[test]
fn the_encapsulated_instance_can_be_entered_and_returned_through_the_breadcrumb() {
    let (mut g, _, _) = chain();
    encapsulate_pair(&mut g);
    let child = graph_by_name(&g, "sub_0");
    let root = g.graph;

    let at = body_at(&mut g, "Submodule  sub_0");
    g.double_click(at);
    assert_eq!(g.graph, child, "双击封装产物没有进入子图");
    assert_eq!(g.nav.path(), &[root, child], "进入后导航链不对");
    assert_eq!(g.canvas.node_count(), 4, "子图内容没有换到画布");
    let out = g.settle();
    assert!(
        has_text(&out, "Not  n"),
        "进入子图后没画出迁移节点：{:?}",
        all_texts(&out)
    );

    let mut crumbs = find_all(&out, "top");
    crumbs.sort_by(|a, b| a.y.total_cmp(&b.y));
    let top = *crumbs.first().expect("面包屑没有父级 top");
    g.click(top + egui::vec2(6.0, 6.0));
    g.settle_transform();
    assert_eq!(g.graph, root, "点面包屑父级没有返回");
    assert_eq!(g.nav.path(), &[root], "返回后导航链未截断");
    let out = g.settle();
    assert!(
        has_text(&out, "Submodule  sub_0"),
        "返回后父图没重新画出实例"
    );
}

#[test]
fn undo_and_redo_restore_the_encapsulation_exactly() {
    let (mut g, _, _) = chain();
    let before = g.editor.project().clone();
    encapsulate_pair(&mut g);
    let after = g.editor.project().clone();
    let child = graph_by_name(&g, "sub_0");

    g.frame(vec![ctrl(Key::Z)]);
    g.settle_transform();
    assert_eq!(g.editor.project(), &before, "Ctrl+Z 未撤销封装");
    assert!(
        !g.editor.project().graphs.contains_key(&child),
        "撤销后子图仍在"
    );
    assert_eq!(graph_names(&g, 0), ["a", "g", "n", "z"]);

    g.frame(vec![ctrl(Key::Y)]);
    g.settle_transform();
    assert_eq!(g.editor.project(), &after, "Ctrl+Y 未把封装重做回来");
    assert!(
        g.editor.project().graphs.contains_key(&child),
        "重做后子图未恢复"
    );
}
