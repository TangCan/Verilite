//! T2-09 验收（003 T2-09 判据「至少两层嵌套可进入/返回」/ 需求 FR-GUI-12 / 设计 §7.7）的**模型侧一半**：
//! 导入产物里确实存在一条可以走深、也能原路退回的实例链。
//!
//! 这里不碰 GUI，只把「进入」与「返回」翻译成图结构上的形状：
//! **① 走得深**——V2 的行波进位加法器给出 `v2_width_top → v2_ripple4 → v2_full_adder` 三级，
//! 即两次进入（判据要的是「至少两层」，一级都不给的夹具判不过）；
//! **② 指得着**——每个 `Submodule` 实例节点都指向工程里现存的**另一张**图，既不悬空也不自指，
//! 否则「进入」等于跳到空白或原地打转；
//! **③ 回得去**——实例图无环（走深不会出不来），且每张图都从 root 可达（面包屑的每一级都是真来路，
//! 不存在退不回去的孤儿图）；
//! **④ 有得看**——链上每一级都有边界端口，进去以后画布上不是空的。
//!
//! 与 `verilite-app/tests/hierarchy_nav.rs` 的分工：那里判 GUI 走得动、走得回、且回得到原来的取景，
//! 这里判产物里确有可走的两层链；两边共用同一份夹具，任一侧改动都要复跑另一侧。

use std::collections::HashSet;
use std::path::PathBuf;

use verilite_core::{CircuitGraph, GraphId, NodeKind, Project};
use verilite_frontend::import;

const FIXTURES: [&str; 5] = [
    "V1_half_adder.v",
    "V2_ripple_adder.v",
    "V3_counter4.v",
    "V4_shift8.v",
    "V5_two_level.v",
];

fn imported(name: &str) -> Project {
    import(
        &PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("fixtures/verilog")
            .join(name),
    )
    .unwrap_or_else(|e| panic!("{name} 应能导入：{e}"))
    .project
}

fn graph(p: &Project, id: GraphId) -> &CircuitGraph {
    p.graphs
        .get(&id)
        .unwrap_or_else(|| panic!("工程里没有图 {id}"))
}

fn named(p: &Project, name: &str) -> GraphId {
    p.graphs
        .iter()
        .find(|(_, g)| g.name == name)
        .map(|(id, _)| *id)
        .unwrap_or_else(|| panic!("工程里没有名为 {name} 的图"))
}

/// 一张图里全部实例节点指向的子图，按 ID 排序去重：DFS 的分支顺序要确定，读数才可复现。
fn kids(p: &Project, at: GraphId) -> Vec<GraphId> {
    let mut out: Vec<GraphId> = graph(p, at)
        .nodes
        .values()
        .filter_map(|n| match n.kind {
            NodeKind::Submodule(r) => Some(r.graph),
            _ => None,
        })
        .collect();
    out.sort_unstable();
    out.dedup();
    out
}

fn count_kind(g: &CircuitGraph, want: NodeKind) -> usize {
    g.nodes.values().filter(|n| n.kind == want).count()
}

/// 从 `at` 往下能走的最长一条链（含 `at` 自己）；实例图有环则判不出来，返回 `None`。
fn longest_chain(p: &Project, at: GraphId) -> Option<Vec<GraphId>> {
    fn walk(
        p: &Project,
        at: GraphId,
        on_path: &mut Vec<GraphId>,
        best: &mut Vec<GraphId>,
    ) -> Option<()> {
        if on_path.contains(&at) {
            return None;
        }
        on_path.push(at);
        if on_path.len() > best.len() {
            *best = on_path.clone();
        }
        for kid in kids(p, at) {
            walk(p, kid, on_path, best)?;
        }
        on_path.pop();
        Some(())
    }
    let mut on_path = Vec::new();
    let mut best = Vec::new();
    walk(p, at, &mut on_path, &mut best)?;
    Some(best)
}

/// ②：所有夹具的所有实例节点。
#[test]
fn every_instance_points_at_another_live_graph() {
    for name in FIXTURES {
        let p = imported(name);
        let mut total = 0usize;
        for (id, g) in &p.graphs {
            for node in g.nodes.values() {
                let NodeKind::Submodule(r) = node.kind else {
                    continue;
                };
                total += 1;
                assert_ne!(
                    r.graph, *id,
                    "{name} 的 {id} 图里实例 {:?} 指向自己：进入等于原地打转",
                    node.name
                );
                assert!(
                    p.graphs.contains_key(&r.graph),
                    "{name} 的 {id} 图里实例 {:?} 指向不存在的图 {}",
                    node.name,
                    r.graph
                );
            }
        }
        // V3/V4 是单模块夹具，本来就没有实例；其余三份必须至少有一个，否则 ② 是空判。
        let single_module = matches!(name, "V3_counter4.v" | "V4_shift8.v");
        if single_module {
            assert_eq!(total, 0, "{name} 不该有实例节点");
        } else {
            assert!(total > 0, "{name} 一个实例都没有，② 成了空判");
        }
    }
}

/// ③ 的前半：实例图无环——有环的链进去就退不出来。
#[test]
fn the_instance_chain_terminates() {
    for name in FIXTURES {
        let p = imported(name);
        let chain = longest_chain(&p, p.root);
        assert!(
            chain.is_some(),
            "{name} 的实例图有环：从 root 走深回不到尽头"
        );
    }
}

/// ③ 的后半：每张图都从 root 可达——面包屑的每一级都得是真来路。
#[test]
fn every_graph_is_reachable_from_the_root() {
    for name in FIXTURES {
        let p = imported(name);
        let mut seen: HashSet<GraphId> = HashSet::new();
        let mut todo = vec![p.root];
        while let Some(at) = todo.pop() {
            if !seen.insert(at) {
                continue;
            }
            todo.extend(kids(&p, at));
        }
        assert_eq!(
            seen,
            p.graphs.keys().copied().collect::<HashSet<_>>(),
            "{name} 里有从 root 走不到的图：面包屑退不回它，它也不该被导入留下"
        );
    }
}

/// ①：V2 给出两次进入的链，且链上的名字逐级对得上模块名。
#[test]
fn the_ripple_fixture_holds_two_entry_levels() {
    let p = imported("V2_ripple_adder.v");
    let chain = longest_chain(&p, p.root).expect("V2 的实例图应无环");
    assert_eq!(
        chain
            .iter()
            .map(|id| graph(&p, *id).name.clone())
            .collect::<Vec<_>>(),
        ["v2_width_top", "v2_ripple4", "v2_full_adder"],
        "V2 应给出 root → 中间层 → 叶子 的三级链"
    );
    assert_eq!(chain.len(), 3, "V2 的链长就是三级");
    assert!(
        chain.len() >= 3,
        "判据要「至少两层嵌套可进入」：三级链才算两次进入"
    );
    assert_eq!(p.root, chain[0], "链首必须是 root");
}

/// ① 的边界：只有一层嵌套的夹具给不出第二次进入——判据在 V5 上收到一级。
#[test]
fn a_one_level_fixture_gives_exactly_one_entry() {
    let p = imported("V5_two_level.v");
    let chain = longest_chain(&p, p.root).expect("V5 的实例图应无环");
    assert_eq!(
        chain.len(),
        2,
        "V5 顶层并列两个子模块，最深的链是两级（一次进入）"
    );
    assert_eq!(
        graph(&p, p.root)
            .nodes
            .values()
            .filter(|n| matches!(n.kind, NodeKind::Submodule(_)))
            .count(),
        2,
        "V5 顶层该有两个实例节点"
    );
}

/// ① 的终点：走到叶子之后没有下一级可进——「到底」是可断言的，不是靠画布空白判断。
#[test]
fn the_end_of_the_chain_has_no_more_instances() {
    let p = imported("V2_ripple_adder.v");
    let leaf = named(&p, "v2_full_adder");
    assert!(
        kids(&p, leaf).is_empty(),
        "叶子 {leaf} 还有实例：V2 的链不止三级"
    );
    let mid = named(&p, "v2_ripple4");
    assert_eq!(
        kids(&p, mid),
        vec![leaf],
        "中间层去掉的实例应只指向那一张叶子图"
    );
}

/// ② 的去重面：四个 full_adder 实例共用同一张子图——面包屑按图 ID 截断就够，不需要实例路径。
#[test]
fn sibling_instances_of_one_module_share_one_graph() {
    let p = imported("V2_ripple_adder.v");
    let mid = graph(&p, named(&p, "v2_ripple4"));
    let refs: Vec<GraphId> = mid
        .nodes
        .values()
        .filter_map(|n| match n.kind {
            NodeKind::Submodule(r) => Some(r.graph),
            _ => None,
        })
        .collect();
    assert_eq!(refs.len(), 4, "u_fa0—u_fa3 四个实例都要在图上");
    assert_eq!(
        refs.iter().collect::<HashSet<_>>().len(),
        1,
        "同一模块的四个实例各自展开成一张图：层次没保留，导航链会虚胖：{refs:?}"
    );
}

/// ④：链上每一级都有边界端口与内容——进去以后画布上不是空的。
#[test]
fn each_level_of_the_chain_has_its_own_boundary() {
    let p = imported("V2_ripple_adder.v");
    let chain = longest_chain(&p, p.root).expect("V2 的实例图应无环");
    for id in chain {
        let g = graph(&p, id);
        let inputs = count_kind(g, NodeKind::Input);
        let outputs = count_kind(g, NodeKind::Output);
        assert!(
            inputs > 0 && outputs > 0,
            "{} 图边界端口缺失：in={inputs} out={outputs}",
            g.name
        );
        assert!(
            g.nodes.len() > inputs + outputs,
            "{} 图除边界端口之外没有内容：nodes={}",
            g.name,
            g.nodes.len()
        );
    }
}
