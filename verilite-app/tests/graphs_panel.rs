//! T0-13 验收：子图管理面板（FR-GUI-20 / FR-GUI-23、FR-CG-13、§7.8）。
//!
//! 全部走无头 GUI：事件注入真实的 `Context::run_ui`，断言只看画出来的文本与内核模型。
//! 每行的按钮都带图名（`实例化 adder`），故 `find_text` 天然唯一，不必按行号取坐标。

mod common;

use common::*;
use verilite_app::ui::graphs;
use verilite_core::{
    CircuitGraph, DiagCode, GraphId, InstancePath, Logic4, LogicVec, NodeId, NodeKind, PortKind,
    PrimitiveParams,
};

/// 子图带一对数据边界节点：空子图实例化后没有端口，测不出实例继承边界。
fn gui_with_sub(name: &str) -> (Gui, GraphId) {
    let mut g = Gui::new(project());
    let sub = g.editor.editor().create_subgraph(name).unwrap();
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
    (g, sub)
}

/// 向面板文本框灌内容：先点字段，全选后逐字符键入。
fn type_into(g: &mut Gui, at: Pos2, text: &str) {
    g.click(at);
    g.frame(vec![ctrl(egui::Key::A)]);
    for ch in text.chars() {
        g.frame(vec![Event::Text(ch.to_string())]);
    }
}

/// 点一处文本控件，返回点完之后收束帧的输出。
fn tap(g: &mut Gui, out: &egui::FullOutput, text: &str) -> egui::FullOutput {
    g.click(find_text(out, text) + egui::vec2(6.0, 6.0));
    g.settle()
}

/// 新图名字段（空字段画的是 ghost 提示文本，位置即字段位置）。
fn name_field(g: &mut Gui) -> Pos2 {
    let out = g.settle();
    find_text(&out, "新图名")
}

/// 经面板新建一个名为 `name` 的子图，返回它的 GraphId。
fn create_via_panel(g: &mut Gui, name: &str) -> GraphId {
    let field = name_field(g);
    type_into(g, field, name);
    let out = g.settle();
    tap(g, &out, "新建");
    let ids = graphs::ordered(g.editor.project());
    ids.into_iter()
        .find(|id| g.editor.project().graphs[id].name == name)
        .unwrap_or_else(|| panic!("面板新建的 {name:?} 没落到内核"))
}

fn graph_names(g: &Gui) -> Vec<String> {
    graphs::ordered(g.editor.project())
        .into_iter()
        .map(|id| g.editor.project().graphs[&id].name.clone())
        .collect()
}

fn instance_ids(g: &Gui, graph: GraphId) -> Vec<NodeId> {
    let mut v: Vec<NodeId> = g.editor.project().graphs[&graph]
        .nodes
        .iter()
        .filter(|(_, n)| matches!(n.kind, NodeKind::Submodule(_)))
        .map(|(id, _)| *id)
        .collect();
    v.sort_unstable();
    v
}

fn path(parts: &[&str]) -> InstancePath {
    InstancePath(parts.iter().map(|s| s.to_string()).collect())
}

fn one() -> LogicVec {
    LogicVec::from_slice(&[Logic4::One])
}

// ---------- 列表与引用计数 ----------

#[test]
fn the_panel_lists_every_graph_with_its_reference_count() {
    let (mut g, sub) = gui_with_sub("adder");
    let out = g.settle();
    for want in ["top", "adder", "0节点 引用0", "2节点 引用0"] {
        assert!(
            has_text(&out, want),
            "{want:?} 未列出：{:?}",
            all_texts(&out)
        );
    }
    assert_eq!(graphs::ref_count(g.editor.project(), sub), 0);

    let out = tap(&mut g, &out, "实例化 adder");
    assert_eq!(graphs::ref_count(g.editor.project(), sub), 1);
    assert!(
        has_text(&out, "2节点 引用1"),
        "实例化后计数未更新：{:?}",
        all_texts(&out)
    );

    let out = tap(&mut g, &out, "实例化 adder");
    assert_eq!(graphs::ref_count(g.editor.project(), sub), 2);
    assert!(
        has_text(&out, "2节点 引用2"),
        "两次实例化只算了一次引用：{:?}",
        all_texts(&out)
    );
}

#[test]
fn the_root_row_has_no_delete_entry() {
    let mut g = Gui::new(project());
    let out = g.settle();
    assert!(has_text(&out, "top"));
    assert!(
        !all_texts(&out).iter().any(|s| s.starts_with("删除")),
        "root 不得提供删除入口：{:?}",
        all_texts(&out)
    );
}

// ---------- 新建 ----------

#[test]
fn typing_a_name_and_clicking_new_creates_that_graph() {
    let mut g = Gui::new(project());
    let id = create_via_panel(&mut g, "counter");
    let p = g.editor.project();
    assert_eq!(p.graphs.len(), 2);
    assert_eq!(p.graphs[&id].name, "counter");
    assert!(p.graphs[&id].nodes.is_empty());
    assert_eq!(g.editor.revision(), 1, "新建必须是一条可撤销的编辑");
}

#[test]
fn an_empty_name_field_falls_back_to_a_generated_name() {
    let mut g = Gui::new(project());
    let out = g.settle();
    let out = tap(&mut g, &out, "新建");
    assert!(
        graph_names(&g).contains(&"sub_0".to_owned()),
        "空名未生成默认名：{:?}",
        graph_names(&g)
    );
    tap(&mut g, &out, "新建");
    assert!(
        graph_names(&g).contains(&"sub_1".to_owned()),
        "默认名撞了已有图名：{:?}",
        graph_names(&g)
    );
}

#[test]
fn a_duplicate_graph_name_is_refused_without_touching_the_model() {
    let (mut g, _) = gui_with_sub("adder");
    let before = g.editor.revision();
    let field = name_field(&mut g);
    type_into(&mut g, field, "adder");
    let out = g.settle();
    tap(&mut g, &out, "新建");

    assert_eq!(g.editor.project().graphs.len(), 2, "重名图不得落库");
    assert_eq!(g.editor.revision(), before, "被拒的编辑不得产生撤销记录");
    let hits = g
        .sink
        .iter()
        .filter(|d| d.message.contains("duplicate graph name"))
        .count();
    assert_eq!(
        hits,
        1,
        "重名拒绝未回传诊断：{:?}",
        g.sink
            .iter()
            .map(|d| (d.code, d.message.clone()))
            .collect::<Vec<_>>()
    );
}

#[test]
fn opening_another_project_discards_the_uncommitted_graph_name() {
    let mut g = Gui::new(project());
    let field = name_field(&mut g);
    type_into(&mut g, field, "old_counter");
    let out = g.settle();
    assert!(has_text(&out, "old_counter"), "夹具只留下未提交命名草稿");
    assert!(!graph_names(&g).contains(&"old_counter".to_owned()));

    let before = g.editor.project().clone();
    let missing = std::env::temp_dir().join(format!(
        "verilite-graph-project-missing-{}.json",
        std::process::id()
    ));
    g.paths.project = missing.to_string_lossy().into_owned();
    let out = g.settle();
    g.click(find_text(&out, "打开工程") + egui::vec2(4.0, 4.0));
    let out = g.settle();
    assert_eq!(g.editor.project(), &before, "打不开就不能换掉当前工程");
    assert!(
        has_text(&out, "old_counter"),
        "打开失败必须保留当前工程的草稿"
    );

    let path = std::env::temp_dir().join(format!(
        "verilite-graph-project-reset-{}.json",
        std::process::id()
    ));
    let mut next = project();
    next.graphs.insert(0, CircuitGraph::new(0, "next"));
    std::fs::write(&path, next.to_json().unwrap()).unwrap();
    g.paths.project = path.to_string_lossy().into_owned();
    let out = g.settle();
    g.click(find_text(&out, "打开工程") + egui::vec2(4.0, 4.0));
    let out = g.settle();
    assert_eq!(g.editor.project().graphs[&0].name, "next");
    assert!(
        !has_text(&out, "old_counter"),
        "新工程不得显示旧工程未提交的图名：{:?}",
        all_texts(&out)
    );

    tap(&mut g, &out, "新建");
    assert!(
        graph_names(&g).contains(&"sub_0".to_owned()),
        "换工程后新建应使用新工程的默认名：{:?}",
        graph_names(&g)
    );
    let _ = std::fs::remove_file(&path);
}

// ---------- 实例化 ----------
#[test]
fn instantiating_from_the_panel_inherits_the_child_boundary_ports() {
    let (mut g, sub) = gui_with_sub("adder");
    let out = g.settle();
    assert!(
        has_text(&out, "实例化 adder"),
        "adder 行没有实例化入口：{:?}",
        all_texts(&out)
    );
    let out = tap(&mut g, &out, "实例化 adder");

    {
        let p = g.editor.project();
        let inst = &p.graphs[&0].nodes[&instance_ids(&g, 0)[0]];
        let names: Vec<&str> = inst
            .ports
            .iter()
            .map(|pid| p.graphs[&0].ports[pid].name.as_str())
            .collect();
        assert_eq!(inst.name, "adder", "实例名应取自子图名");
        assert_eq!(names, ["d", "q"], "端口未随子图边界生成：{names:?}");
    }

    tap(&mut g, &out, "实例化 adder");
    let names: Vec<String> = instance_ids(&g, 0)
        .into_iter()
        .map(|id| g.editor.project().graphs[&0].nodes[&id].name.clone())
        .collect();
    assert_eq!(
        names,
        ["adder", "adder_1"],
        "重复实例化未自动改名：{names:?}"
    );
    assert_eq!(graphs::ref_count(g.editor.project(), sub), 2);
}

#[test]
fn the_root_and_current_rows_cannot_be_instantiated() {
    // 只有 root 可开：root 既是 root 也是当前图，按钮置灰且点了没反应。
    let mut g = Gui::new(project());
    let out = g.settle();
    assert!(has_text(&out, "实例化 top"));
    tap(&mut g, &out, "实例化 top");
    assert_eq!(
        g.editor.project().graphs[&0].nodes.len(),
        0,
        "自实例化必须无效"
    );

    let sub = create_via_panel(&mut g, "adder");
    g.graph = sub;
    let out = g.settle();
    tap(&mut g, &out, "实例化 adder");
    assert!(
        g.editor.project().graphs[&sub].nodes.is_empty(),
        "当前图不得塞进自己"
    );
    assert_eq!(
        g.editor.project().graphs[&0].nodes.len(),
        0,
        "root 也不能被子图实例化"
    );
}

// ---------- 删除 ----------

#[test]
fn deleting_a_referenced_subgraph_is_refused_with_subgraph_referenced() {
    let (mut g, sub) = gui_with_sub("adder");
    let out = g.settle();
    let out = tap(&mut g, &out, "实例化 adder");
    assert_eq!(graphs::ref_count(g.editor.project(), sub), 1);

    tap(&mut g, &out, "删除 adder");

    assert!(
        g.editor.project().graphs.contains_key(&sub),
        "被引用的子图不得删除"
    );
    assert!(
        g.codes().contains(&DiagCode::SubgraphReferenced),
        "拒绝删除未给出 SubgraphReferenced：{:?}",
        g.codes()
    );
}

#[test]
fn deleting_the_instance_frees_the_subgraph_for_removal() {
    let (mut g, sub) = gui_with_sub("adder");
    let out = g.settle();
    let out = tap(&mut g, &out, "实例化 adder");
    tap(&mut g, &out, "删除 adder");
    assert!(
        g.editor.project().graphs.contains_key(&sub),
        "引用未解除就删掉了"
    );

    let inst = instance_ids(&g, 0)[0];
    g.editor.editor().remove_node(0, inst).unwrap();
    assert_eq!(graphs::ref_count(g.editor.project(), sub), 0);

    let out = g.settle();
    tap(&mut g, &out, "删除 adder");
    assert!(
        !g.editor.project().graphs.contains_key(&sub),
        "解除引用后仍删不掉"
    );
    assert_eq!(graph_names(&g), ["top"]);
}

#[test]
fn deleting_the_open_graph_falls_back_to_the_root() {
    let mut g = Gui::new(project());
    let sub = create_via_panel(&mut g, "adder");
    let out = g.settle();
    let out = tap(&mut g, &out, "adder");
    assert_eq!(g.graph, sub, "点子图名没切过去");

    tap(&mut g, &out, "删除 adder");
    assert_eq!(g.graph, 0, "当前图被删后必须回到 root");
    assert!(!g.editor.project().graphs.contains_key(&sub));
}

// ---------- 打开 ----------

#[test]
fn clicking_a_graph_name_moves_the_canvas_to_that_graph() {
    let (mut g, sub) = gui_with_sub("adder");
    let out = g.settle();
    assert_eq!(g.canvas.node_count(), 0, "开局停在空 root");

    let out = tap(&mut g, &out, "adder");

    assert_eq!(g.graph, sub);
    assert_eq!(g.canvas.node_count(), 2, "画布没跟着切到子图");
    for want in ["Input  d", "Output  q"] {
        assert!(
            has_text(&out, want),
            "子图节点未渲染：{want:?} 不在 {:?}",
            all_texts(&out)
        );
    }
}

#[test]
fn edits_made_in_the_open_subgraph_do_not_touch_the_root() {
    let (mut g, sub) = gui_with_sub("adder");
    let out = g.settle();
    tap(&mut g, &out, "adder");

    g.editor
        .editor()
        .add_node(sub, NodeKind::Not, "n0", PrimitiveParams::None)
        .unwrap();
    let out = g.settle();

    assert_eq!(g.editor.project().graphs[&sub].nodes.len(), 3);
    assert_eq!(
        g.editor.project().graphs[&0].nodes.len(),
        0,
        "子图编辑漏进了 root"
    );
    assert!(has_text(&out, "Not  n0"), "子图新节点没画在当前画布上");
}

// ---------- 改名迁移（FR-CG-16） ----------

#[test]
fn renaming_an_instance_migrates_the_whole_subtree_of_stimulus_keys() {
    let (mut g, sub) = gui_with_sub("adder");
    let out = g.settle();
    tap(&mut g, &out, "实例化 adder");

    let inst = instance_ids(&g, 0)[0];
    g.editor
        .editor()
        .set_input(path(&["adder", "d"]), one())
        .unwrap_or_else(|e| panic!("子图内部 Input 的激励键写不进去：{e:?}"));

    g.canvas.select(Some(inst));
    let out = g.settle();
    // 同名的图名标签在左栏、实例名字段在右栏，按 x 取右栏那一处。
    let field = find_all(&out, "adder").into_iter().find(|p| p.x > 1000.0);
    let Some(field) = field else {
        panic!("右侧属性面板没有实例名字段，实得 {:?}", all_texts(&out))
    };
    type_into(&mut g, field, "u1");
    let out = g.settle();
    tap(&mut g, &out, "应用");

    assert_eq!(g.editor.project().graphs[&0].nodes[&inst].name, "u1");
    let keys: Vec<String> = g
        .editor
        .project()
        .stimulus
        .inputs
        .keys()
        .map(|k| k.to_string())
        .collect();
    assert!(
        g.editor
            .project()
            .stimulus
            .inputs
            .contains_key(&path(&["u1", "d"])),
        "子树激励键未随实例名迁移，实得 {keys:?}"
    );
    assert!(
        !g.editor
            .project()
            .stimulus
            .inputs
            .contains_key(&path(&["adder", "d"])),
        "旧前缀残留：{keys:?}"
    );
    assert_eq!(
        graphs::ref_count(g.editor.project(), sub),
        1,
        "改名不得动引用计数"
    );
}

#[test]
fn applying_an_invalid_dsp_draft_keeps_the_original_node() {
    let mut g = Gui::new(project());
    let out = g.settle();
    let button = palette_button(&out, NodeKind::Dsp);
    g.drag(button, Pos2::new(460.0, 420.0));
    g.canvas.selected().unwrap();
    let before = g.editor.project().clone();
    let revision = g.editor.revision();
    let out = g.settle();
    let name = find_all(&out, "dsp_0")
        .into_iter()
        .find(|p| p.x > 1000.0)
        .unwrap();
    type_into(&mut g, name, "renamed");
    let out = g.settle();
    let width = find_text(&out, "width") + egui::vec2(50.0, 6.0);
    type_into(&mut g, width, "0");
    let out = g.settle();
    tap(&mut g, &out, "应用");

    assert_eq!(g.editor.project(), &before, "点击应用不得留下部分草稿");
    assert_eq!(g.editor.revision(), revision);
    assert!(
        g.sink.iter().any(|d| d.code == DiagCode::ParamInvalid),
        "非法 DSP 位宽应给出 ParamInvalid：{:?}",
        g.sink.iter().map(|d| d.code).collect::<Vec<_>>()
    );
}

#[test]
fn renaming_an_instance_onto_an_existing_name_is_refused_and_keeps_the_keys() {
    let (mut g, _) = gui_with_sub("adder");
    g.editor
        .editor()
        .add_node(0, NodeKind::Const, "keep", PrimitiveParams::None)
        .unwrap();
    let out = g.settle();
    tap(&mut g, &out, "实例化 adder");

    let inst = instance_ids(&g, 0)[0];
    g.editor
        .editor()
        .set_input(path(&["adder", "d"]), one())
        .unwrap();

    g.canvas.select(Some(inst));
    let out = g.settle();
    let field = find_all(&out, "adder")
        .into_iter()
        .find(|p| p.x > 1000.0)
        .unwrap();
    type_into(&mut g, field, "keep");
    let out = g.settle();
    tap(&mut g, &out, "应用");

    assert_eq!(
        g.editor.project().graphs[&0].nodes[&inst].name,
        "adder",
        "重名改名不得落地"
    );
    assert!(
        g.editor
            .project()
            .stimulus
            .inputs
            .contains_key(&path(&["adder", "d"])),
        "被拒改名不得迁移激励键"
    );
    assert_eq!(g.editor.project().graphs[&0].nodes[&inst].ports.len(), 2);
}
