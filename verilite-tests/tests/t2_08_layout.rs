//! T2-08 验收（003 T2-08 判据 / 需求 FR-CG-08 / 设计 §6.2.7）：`import` 之后每张图都按拓扑层级
//! 拿到初始位置，画布不再把导入的产物画成一堆重叠在原点的节点。四条判据对五份夹具的**全部图**
//! 逐张跑（`assert_every_graph`），不按夹具挑图。
//!
//! 判据把 001 L111 那句「分层，Input 最左、Output 最右；无节点重叠」逐条换成可断言的量：
//! **① 全覆盖**——每个节点都拿到位（「有环就漏排」是静默失败）；
//! **② 无重叠**——同一张图里任意两节点的槽位按位不等（量槽位不量像素：节点真实包围盒要到
//! 绘制帧才存在，无头测试拿不到，见设计 §6.2.7 的间距常量条）；
//! **③ 边界归位**——`Input` 恒在最左列、`Output` 恒在最右列；
//! **④ 分层随数据流**——每条线的驱动列严格小于消费列，唯二的例外是被断开的入边
//! （指向 `Input` 与指向 `Dff` 的时序反馈）。
//!
//! 与 `verilite-core/src/layout.rs` 单测的分工：那里断算法本身（空图、单节点、环、重心、确定性），
//! 这里只走对外唯一的入口 `import(&Path)`，断五份夹具的真实形状。

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use verilite_core::{
    CircuitGraph, NodeId, NodeKind, Project, LAYOUT_COLUMN_SPACING, LAYOUT_ROW_SPACING,
};
use verilite_frontend::import;

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/verilog")
        .join(name)
}

fn imported(name: &str) -> Project {
    import(&fixture(name))
        .unwrap_or_else(|e| panic!("{name} 应能导入：{e}"))
        .project
}

fn graph_named<'a>(p: &'a Project, name: &str) -> &'a CircuitGraph {
    p.graphs
        .values()
        .find(|g| g.name == name)
        .unwrap_or_else(|| panic!("工程里没有图 {name}"))
}

fn column(g: &CircuitGraph, id: NodeId) -> f32 {
    g.layout
        .positions
        .get(&id)
        .unwrap_or_else(|| panic!("{} 图的节点 {} 没拿到位置", g.name, id))[0]
}

/// ①②③ 三条一次性量完：这是每条夹具判据的底座。
fn assert_layers(g: &CircuitGraph) {
    let positions = &g.layout.positions;
    assert_eq!(
        positions.len(),
        g.nodes.len(),
        "{} 图有节点没排上：{} 个节点只拿到 {} 个位置",
        g.name,
        g.nodes.len(),
        positions.len()
    );

    let slots: HashSet<(u32, u32)> = positions
        .values()
        .map(|[x, y]| (x.to_bits(), y.to_bits()))
        .collect();
    assert_eq!(slots.len(), positions.len(), "{} 图出现了重叠节点", g.name);

    if positions.is_empty() {
        return;
    }
    let leftmost = positions
        .values()
        .map(|p| p[0])
        .fold(f32::INFINITY, f32::min);
    let rightmost = positions
        .values()
        .map(|p| p[0])
        .fold(f32::NEG_INFINITY, f32::max);
    for (id, node) in &g.nodes {
        let x = column(g, *id);
        match node.kind {
            NodeKind::Input => assert_eq!(x, leftmost, "{} 图的边界输入 {} 不在最左列", g.name, id),
            NodeKind::Output => {
                assert_eq!(x, rightmost, "{} 图的边界输出 {} 不在最右列", g.name, id)
            }
            _ => {}
        }
        assert_eq!(
            (x / LAYOUT_COLUMN_SPACING).fract(),
            0.0,
            "{} 图的节点 {} 落在非整列位置 {x}",
            g.name,
            id
        );
    }

    // 同列的行槽位必须是等距的整数倍行距，且逐节点不重复（列按位为键，f32 没有 `Eq`）。
    let mut by_column: HashMap<u32, Vec<f32>> = HashMap::new();
    for p in positions.values() {
        by_column.entry(p[0].to_bits()).or_default().push(p[1]);
    }
    for (x_bits, rows) in by_column {
        let mut rows = rows;
        rows.sort_by(f32::total_cmp);
        for pair in rows.windows(2) {
            let gap = pair[1] - pair[0];
            assert!(
                (gap - LAYOUT_ROW_SPACING).abs() < f32::EPSILON,
                "{} 图第 {} 列的相邻行距是 {gap}，不是 {LAYOUT_ROW_SPACING}",
                g.name,
                f32::from_bits(x_bits)
            );
        }
    }
}

/// ④：除被断开的入边外，每条线都要往右走。
fn assert_flow_left_to_right(g: &CircuitGraph) {
    for (id, w) in &g.wires {
        let to = &g.nodes[&w.to.0];
        if matches!(to.kind, NodeKind::Input | NodeKind::Dff) {
            continue;
        }
        assert!(
            column(g, w.from.0) < column(g, w.to.0),
            "{} 图的线 {id}（{} → {}）没有往右走",
            g.name,
            g.nodes[&w.from.0].name,
            to.name
        );
    }
}

/// 四条判据对一份夹具的**全部图**逐张跑，返回展开结果供各夹具的具体断言复用。
/// ④ 对被断开的入边（指向 `Input` 与指向 `Dff`）就地跳过，故 V3 / V4 的反馈环也在断言集合内。
fn assert_every_graph(name: &str) -> Project {
    let p = imported(name);
    for g in p.graphs.values() {
        assert_layers(g);
        assert_flow_left_to_right(g);
    }
    p
}

#[test]
fn v1_lays_out_root_and_subcell_as_two_independent_layers() {
    let p = assert_every_graph("V1_half_adder.v");
    let root = &p.graphs[&p.root];
    let subcell = graph_named(&p, "v1_nand_cell");

    let a = node_named(root, "a");
    let u_cell = node_named(root, "u_cell");
    let or = node_named(root, "Or");
    let so = node_named(root, "so");
    assert_eq!(column(root, a), 0.0);
    assert_eq!(column(root, u_cell), LAYOUT_COLUMN_SPACING);
    assert!(column(root, or) < column(root, so), "Or 应排在边界输出左侧");

    // 两张图各自从第 0 列起算：子图不是父图的一部分，不能要求跨图对齐。
    assert_eq!(column(subcell, node_named(subcell, "a")), 0.0);
}

#[test]
fn v2_ripple_chain_walks_one_column_per_full_adder() {
    let p = assert_every_graph("V2_ripple_adder.v");
    let ripple = graph_named(&p, "v2_ripple4");

    // 行波进位加法器的经典读法：四个全加器各占一列，从左到右依次进位。
    let carry: Vec<f32> = ["u_fa0", "u_fa1", "u_fa2", "u_fa3"]
        .iter()
        .map(|n| column(ripple, node_named(ripple, n)))
        .collect();
    for pair in carry.windows(2) {
        assert_eq!(
            pair[1] - pair[0],
            LAYOUT_COLUMN_SPACING,
            "四个全加器没有各占一列：{carry:?}"
        );
    }
}

#[test]
fn v2_resize_sits_between_the_submodule_and_its_boundary() {
    let p = assert_every_graph("V2_ripple_adder.v");
    let top = &p.graphs[&p.root];

    let add = node_named(top, "u_add");
    let resize = top
        .nodes
        .iter()
        .find(|(_, n)| n.kind == NodeKind::Resize)
        .map(|(id, _)| *id)
        .expect("T2-06 应已插入 Resize");
    let wide = node_named(top, "wide");
    assert!(column(top, add) < column(top, resize));
    assert!(column(top, resize) < column(top, wide));
}

#[test]
fn v3_counter_loop_is_broken_at_the_dff_not_left_stacked() {
    let p = assert_every_graph("V3_counter4.v");
    let g = &p.graphs[&p.root];

    // 环在 `Dff.q → Add → Dff.d` 上：断开后 Dff 成为该图的源列起点，Add 落在它右边。
    let q = node_named(g, "q_q");
    let add = g
        .nodes
        .iter()
        .find(|(_, n)| n.kind == NodeKind::Add)
        .map(|(id, _)| *id)
        .expect("计数器必有 Add");
    assert_eq!(column(g, q), 0.0);
    assert_eq!(column(g, add), LAYOUT_COLUMN_SPACING);
    assert!(column(g, node_named(g, "q")) > column(g, add));
}

#[test]
fn v4_shift_register_lays_its_feedback_to_the_right() {
    let p = assert_every_graph("V4_shift8.v");
    let g = &p.graphs[&p.root];

    let q = node_named(g, "q_q");
    assert_eq!(column(g, q), 0.0, "移位器的 Dff 是反馈环的断开点");
    for name in ["din", "clk", "rst"] {
        assert_eq!(
            column(g, node_named(g, name)),
            0.0,
            "{name} 应与 Dff 同处源列"
        );
    }
    assert!(column(g, node_named(g, "q")) > column(g, q));
}

#[test]
fn v5_does_not_need_the_dff_break_so_the_dff_keeps_its_topology_column() {
    let p = assert_every_graph("V5_two_level.v");

    // V5 的三张图都无环，故走第一档分层：`Dff` 的入边不断，它落在自己的输入右边而不是源列。
    let slice = graph_named(&p, "v5_reg_slice");
    let q = node_named(slice, "q_q");
    assert!(column(slice, q) > 0.0, "无环图不该动用 Dff 断边");
    assert_eq!(column(slice, q), LAYOUT_COLUMN_SPACING);
    assert!(column(slice, node_named(slice, "q")) > column(slice, q));
}

#[test]
fn importing_twice_gives_the_same_layout() {
    for name in [
        "V1_half_adder.v",
        "V2_ripple_adder.v",
        "V3_counter4.v",
        "V4_shift8.v",
        "V5_two_level.v",
    ] {
        let first = imported(name);
        let second = imported(name);
        for (id, graph) in &first.graphs {
            assert_eq!(
                graph.layout.positions, second.graphs[id].layout.positions,
                "{name} 的图 {id} 两次导入排出了不同位置"
            );
        }
    }
}

/// 按名字取节点：`name_index` 是 `#[serde(skip)]` 的加速表，夹具不保证已重建，故直接扫节点表。
fn node_named(g: &CircuitGraph, name: &str) -> NodeId {
    let mut ids: Vec<NodeId> = g
        .nodes
        .iter()
        .filter(|(_, n)| n.name == name)
        .map(|(id, _)| *id)
        .collect();
    ids.sort_unstable();
    ids.into_iter()
        .next()
        .unwrap_or_else(|| panic!("{} 图里没有节点 {name}", g.name))
}
