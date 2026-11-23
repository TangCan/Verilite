//! T2-09 验收（需求 SC-05 / FR-GUI-12，设计 §7.7）：层次导航。
//!
//! 判的是「双击进入子图、面包屑返回、返回后父图视口恢复」三件事，全走无头 GUI：
//! 事件注入真实的 `Context::run_ui`，证据取 egui 输出形状与内核状态。夹具是**导入**
//! 出来的两层工程（`top → mid → leaf`），不是手搓的图：SC-05 说的是「深入子模块」，
//! 而阶段 2 里子图本来就先由 Verilog 导入产生。手搓图只用于反例（单击、非实例节点）。
//!
//! 与 `verilite-tests/tests/t2_09_hierarchy.rs` 的分工：那里判导入产物里确有可走的
//! 两层链（模型侧形状），这里判 GUI 走得动、走得回、且回得到原来的取景。
//! 视口这一条依赖 §14.1 C-11 的按图 id：取落点前一律先 `settle_transform`，
//! 否则 snarl 的缩放动画还在走，命中区仍在漂移；双击的帧间隔由 `common` 按
//! `ui::canvas::DOUBLE_CLICK_WINDOW` 造，两次普通 `click` 之间留了更大的间隔。

mod common;

use common::*;
use verilite_core::{GraphId, NodeId, NodeKind};

/// 两层嵌套：top 实例化 mid，mid 实例化 leaf。
const TWO_LEVEL: &str = "module leaf(input a, b, output y);\n and(y, a, b);\nendmodule\n\
 module mid(input a, b, output y);\n leaf u_leaf(.a(a), .b(b), .y(y));\nendmodule\n\
 module top(input a, b, output y);\n mid u_mid(.a(a), .b(b), .y(y));\nendmodule\n";

fn tmp_v(tag: &str, text: &str) -> String {
    let mut p = std::env::temp_dir();
    p.push(format!("verilite-t209-{tag}-{}.v", std::process::id()));
    std::fs::write(&p, text).expect("临时 .v 应可写");
    p.to_string_lossy().to_string()
}

/// 导入一段 Verilog，并等 snarl 的 auto-fit 收敛（变换没停就取坐标，命中区仍在漂移）。
fn imported(tag: &str, text: &str) -> Gui {
    let mut g = Gui::new(project());
    let at = find_text(&g.settle(), "verilog path") + egui::vec2(4.0, 4.0);
    g.click(at);
    g.frame(vec![ctrl(egui::Key::A)]);
    let path = tmp_v(tag, text);
    for ch in path.chars() {
        g.frame(vec![Event::Text(ch.to_string())]);
    }
    let out = g.settle();
    g.click(find_text(&out, "导入 Verilog") + egui::vec2(6.0, 6.0));
    g.settle_transform();
    g
}

fn name_of(g: &Gui, id: GraphId) -> String {
    g.editor.project().graphs[&id].name.clone()
}

fn nodes_of(g: &Gui, id: GraphId) -> usize {
    g.editor.project().graphs[&id].nodes.len()
}

/// 当前图里唯一的实例节点，返回它的 core `NodeId`、实例名与所指子图。
fn only_instance(g: &Gui) -> (NodeId, String, GraphId) {
    let graph = &g.editor.project().graphs[&g.graph];
    let found: Vec<NodeId> = graph
        .nodes
        .iter()
        .filter(|(_, n)| matches!(n.kind, NodeKind::Submodule(_)))
        .map(|(id, _)| *id)
        .collect();
    let [id] = found.as_slice() else {
        panic!(
            "当前图 {} 应有且只有一个实例节点，实得 {} 个",
            graph.name,
            found.len()
        );
    };
    let node = &graph.nodes[id];
    let NodeKind::Submodule(r) = &node.kind else {
        unreachable!("上一步已按 Submodule 过滤");
    };
    (*id, node.name.clone(), r.graph)
}

/// 当前图唯一实例节点的标题落点：`SnarlViewer::title` 画的是 `"Submodule  实例名"`（两个空格）。
/// 标题只在中近景画，故先等缩放动画收敛。
fn instance_body(g: &mut Gui) -> Pos2 {
    let name = only_instance(g).1;
    let out = g.settle_transform();
    find_text(&out, &format!("Submodule  {name}")) + egui::vec2(6.0, 8.0)
}

/// 面包屑上的祖先级：图名在子图面板也列一份，面包屑在顶栏故取最靠上的一处。
fn crumb(out: &egui::FullOutput, name: &str) -> Pos2 {
    let mut hits = find_all(out, name);
    assert!(
        hits.len() >= 2,
        "{name:?} 应同时出现在面包屑与子图面板，实得 {hits:?}"
    );
    hits.sort_by(|a, b| a.y.total_cmp(&b.y));
    hits[0] + egui::vec2(6.0, 6.0)
}

/// 子图面板里的图名行：同名取最靠下的一处（面板在顶栏之下）。
fn panel_row(out: &egui::FullOutput, name: &str) -> Pos2 {
    let mut hits = find_all(out, name);
    hits.sort_by(|a, b| a.y.total_cmp(&b.y));
    let at = *hits.last().expect("子图面板没列出该图名");
    at + egui::vec2(6.0, 6.0)
}

fn crumbs(out: &egui::FullOutput) -> usize {
    find_all(out, "▸").len()
}

// ---------- 双击进入 ----------

#[test]
fn double_clicking_an_instance_enters_its_subgraph() {
    let mut g = imported("enter", TWO_LEVEL);
    let root = g.graph;
    let (_, inst_name, mid) = only_instance(&g);
    assert_eq!(name_of(&g, mid), "mid", "导入没保住两层结构");

    let at = instance_body(&mut g);
    g.double_click(at);

    assert_eq!(g.graph, mid, "双击实例没进入其子图");
    assert_eq!(g.nav.path(), &[root, mid], "导航链没记下来路");
    assert_eq!(
        g.canvas.node_count(),
        nodes_of(&g, mid),
        "进入后画布没换成子图内容"
    );
    assert_eq!(
        g.canvas.selected(),
        None,
        "换图该清掉上一张图的选中（§14.1 C-11 推论 ②）"
    );
    let out = g.settle();
    assert_eq!(
        crumbs(&out),
        1,
        "顶栏没画出一段面包屑：{:?}",
        all_texts(&out)
    );
    assert!(
        !all_texts(&out)
            .iter()
            .any(|s| s.contains(&format!("Submodule  {inst_name}"))),
        "父图的实例节点还画在子图里：{:?}",
        all_texts(&out)
    );
}

#[test]
fn a_second_double_click_descends_another_level() {
    let mut g = imported("deeper", TWO_LEVEL);
    let root = g.graph;
    let mid = only_instance(&g).2;
    let at = instance_body(&mut g);
    g.double_click(at);
    assert_eq!(g.graph, mid, "第一次双击没进入 mid");

    let leaf = only_instance(&g).2;
    assert_eq!(name_of(&g, leaf), "leaf", "mid 里没有指向 leaf 的实例");
    let at = instance_body(&mut g);
    g.double_click(at);

    assert_eq!(g.graph, leaf, "第二次双击没能再下一层");
    assert_eq!(g.nav.path(), &[root, mid, leaf], "三层链没逐层记下");
    let out = g.settle();
    assert_eq!(
        crumbs(&out),
        2,
        "两层嵌套只画出一段分隔符：{:?}",
        all_texts(&out)
    );
    // 「至少两层」的落点：leaf 是叶子，再往下无处可去。
    let leaf_graph = &g.editor.project().graphs[&leaf];
    assert!(
        !leaf_graph
            .nodes
            .values()
            .any(|n| matches!(n.kind, NodeKind::Submodule(_))),
        "leaf 不该再有实例节点"
    );
}

// ---------- 面包屑返回 ----------

#[test]
fn the_breadcrumb_returns_to_the_graph_it_names() {
    let mut g = imported("back", TWO_LEVEL);
    let root = g.graph;
    let mid = only_instance(&g).2;
    let at = instance_body(&mut g);
    g.double_click(at);
    assert_eq!(g.graph, mid);

    let out = g.settle();
    let at = crumb(&out, &name_of(&g, root));
    g.click(at);
    g.settle_transform();

    assert_eq!(g.graph, root, "点面包屑的父级没返回");
    assert_eq!(g.nav.path(), &[root], "返回后链没截断到该级");
    assert_eq!(crumbs(&g.settle()), 0, "回到 root 后面包屑还留着分隔符");
    assert_eq!(
        g.canvas.node_count(),
        nodes_of(&g, root),
        "返回后画布没换回父图"
    );
}

#[test]
fn the_breadcrumb_jumps_straight_to_a_grandparent() {
    let mut g = imported("grandparent", TWO_LEVEL);
    let root = g.graph;
    let at = instance_body(&mut g);
    g.double_click(at);
    let mid = g.graph;
    let mid_name = name_of(&g, mid);
    let at = instance_body(&mut g);
    g.double_click(at);
    assert_eq!(g.nav.path().len(), 3, "没走到第三层");
    assert_eq!(crumbs(&g.settle()), 2, "三层链该有两段分隔符");

    let out = g.settle();
    g.click(crumb(&out, &name_of(&g, root)));
    g.settle_transform();

    assert_eq!(g.graph, root, "点链首没直接回到 root");
    assert_eq!(g.nav.path(), &[root], "跳过中间层后链上还剩祖先");
    let out = g.settle();
    assert_eq!(crumbs(&out), 0, "回到 root 后还画着祖先");
    assert_eq!(
        find_all(&out, &mid_name).len(),
        1,
        "面包屑上还留着被跳过的中间层 {mid_name:?}（另一处是子图面板的列表行）"
    );
}

#[test]
fn returning_restores_the_viewport_of_the_graph_you_came_from() {
    let mut g = imported("viewport", TWO_LEVEL);
    let root = g.graph;
    // 轻幅度缩小：既让父图缩放离开 auto-fit 值，又不至于把要双击的实例节点推出视口。
    g.zoom(-1.0, 2);
    let parent_zoom = g.canvas.scale();
    assert!(
        (parent_zoom - 1.0).abs() > f32::EPSILON,
        "缩放没生效，后面的等式就没有信息量"
    );

    let at = instance_body(&mut g);
    g.double_click(at);
    g.settle_transform();
    let child_zoom = g.canvas.scale();
    assert_ne!(child_zoom, parent_zoom, "子图不该继承父图的取景");

    let out = g.settle();
    let at = crumb(&out, &name_of(&g, root));
    g.click(at);
    g.settle_transform();
    let back = g.canvas.scale();
    assert!(
        (back - parent_zoom).abs() < 1e-3,
        "返回后父图视口没恢复：进入前 {parent_zoom}，子图 {child_zoom}，返回后 {back}"
    );
}

// ---------- 反例：不是双击、不是实例 ----------

#[test]
fn two_single_clicks_select_without_entering() {
    let mut g = imported("single", TWO_LEVEL);
    let root = g.graph;
    let inst = only_instance(&g).0;
    let at = instance_body(&mut g);
    g.click(at);
    g.click(at);

    assert_eq!(g.graph, root, "两次单击被当成了双击");
    assert_eq!(g.nav.path(), &[root], "没进入也不该记下导航链");
    assert_eq!(g.canvas.selected(), Some(inst), "单击实例节点仍要能选中");
}

#[test]
fn two_quick_clicks_on_different_nodes_do_not_enter() {
    // 「同一节点」这一要件单独钉：两击都落在双击窗口之内（`quick_click` 只推进两帧），
    // 但落点分属两个节点，故 `last_press` 的 `NodeId` 不相等，不构成进入。
    // 「窗口」那一要件由 `two_single_clicks_select_without_entering` 钉，两条各管一半。
    let mut g = imported("diff", TWO_LEVEL);
    let root = g.graph;
    let inst = only_instance(&g).0;
    let port = {
        let graph = &g.editor.project().graphs[&root];
        graph
            .nodes
            .iter()
            .find(|(_, n)| matches!(n.kind, NodeKind::Input))
            .map(|(id, n)| (*id, n.name.clone()))
            .expect("root 没有 Input 边界节点")
    };
    // 两个落点都在动手之前取好：`instance_body` 里的 `settle_transform` 会走帧，
    // 夹在两击之间就把窗口推过去了。
    let out = g.settle_transform();
    let on_port = find_text(&out, &format!("Input  {}", port.1)) + egui::vec2(6.0, 8.0);
    let on_inst = instance_body(&mut g);
    g.quick_click(on_port);
    g.quick_click(on_inst);

    assert_eq!(g.graph, root, "窗口内连点两个节点被当成了双击");
    assert_eq!(g.nav.path(), &[root], "没进入也不该记下导航链");
    assert_eq!(g.canvas.selected(), Some(inst), "第二击该照常选上实例节点");
}

#[test]
fn double_clicking_a_non_instance_node_leaves_the_graph_alone() {
    let mut g = imported("plain", TWO_LEVEL);
    let root = g.graph;
    let out = g.settle_transform();
    // root 的边界节点标题形如 `Input  a`，与实例节点同样可命中，但没有可进入的子图。
    let port = {
        let graph = &g.editor.project().graphs[&root];
        graph
            .nodes
            .iter()
            .find(|(_, n)| matches!(n.kind, NodeKind::Input))
            .map(|(id, n)| (*id, n.name.clone()))
            .expect("root 没有 Input 边界节点")
    };
    let at = find_text(&out, &format!("Input  {}", port.1)) + egui::vec2(6.0, 8.0);
    g.double_click(at);

    assert_eq!(g.graph, root, "双击非实例节点也换了图");
    assert_eq!(g.nav.path(), &[root]);
    assert_eq!(
        g.canvas.selected(),
        Some(port.0),
        "双击的第一击就该选中该节点"
    );
}

// ---------- 链与外部换图渠道的一致性 ----------

#[test]
fn a_panel_jump_clears_the_chain() {
    let mut g = imported("panel", TWO_LEVEL);
    let root = g.graph;
    let at = instance_body(&mut g);
    g.double_click(at);
    assert_eq!(g.nav.path().len(), 2, "没进入子图，链就只有 root");

    let out = g.settle();
    let at = panel_row(&out, &name_of(&g, root));
    g.click(at);

    assert_eq!(g.graph, root, "子图面板点图名没换图");
    assert_eq!(g.nav.path(), &[root], "跳切之后旧来路还挂在链上");
    assert_eq!(crumbs(&g.settle()), 0, "跳切后面包屑还画着祖先");
}

#[test]
fn an_empty_graph_offers_nothing_to_enter() {
    // 手搓一张空的子图实例：`SubmoduleRef` 指向现存但没有节点的空图，仍然可以进入
    // （进入后画布空着），因为它「有没有内容」不是导航的判据。反向的形状——实例指向
    // 已不存在的图——由 core 的引用计数拦在删除期（§7.8），故这里不测。
    let mut g = Gui::with_sub();
    let sub = *g
        .editor
        .project()
        .graphs
        .keys()
        .find(|id| **id != 0)
        .expect("with_sub 建了子图");
    let _ = g.editor.editor().instantiate_submodule(0, sub, "u0");
    let at = instance_body(&mut g);
    g.double_click(at);
    assert_eq!(g.graph, sub, "面板实例化的子图没能由双击进入");
    assert_eq!(g.nav.path(), &[0, sub]);
}
