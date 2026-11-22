//! 布局数据（需求 §7.2 / §7.8，设计 §4.8）。不参与仿真语义。

use std::cmp::Ordering;
use std::collections::{BTreeMap, HashMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::graph::{CircuitGraph, NodeId, NodeKind};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Viewport {
    pub center: [f32; 2],
    pub scale: f32,
}

impl Default for Viewport {
    fn default() -> Self {
        Self {
            center: [0.0, 0.0],
            scale: 1.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Bookmark {
    pub name: String,
    pub node: Option<NodeId>,
    pub viewport: Viewport,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct LayoutData {
    pub positions: HashMap<NodeId, [f32; 2]>,
    pub collapsed: HashSet<NodeId>,
    pub viewport: Viewport,
    pub bookmarks: Vec<Bookmark>,
}

/// 自动布局的列间距（图空间）。按 snarl 默认节点盒的最宽情形留白：判据量的是槽位序号，
/// 不是渲染像素——节点真实包围盒要到绘制帧才存在，无头测试拿不到（002 §6.2.7）。
pub const LAYOUT_COLUMN_SPACING: f32 = 320.0;
/// 自动布局的同列行间距，取值同上。
pub const LAYOUT_ROW_SPACING: f32 = 160.0;

/// 按拓扑层级为整张图生成初始位置（需求 FR-CG-08）：源节点落在最左列，`Output` 边界落在最右列，
/// 同列按行槽位纵向排开、每列绕 `y = 0` 居中。返回按 `NodeId` 升序的位置表，同图两次调用逐条相同。
///
/// 分层分三档退让，**只在真出了环才多断一刀**：① 只断指向边界 `Input` 的入边（合法图里不该有，
/// 出现即按源节点处理，否则「Input 最左」立不住）；② 再断指向 `Dff` 的入边——计数器与移位器的
/// 反馈环就长在这上面（V3 的 `Dff.q → Add → Dff.d`、V4 的 `Dff.q → Concat → Slice → Dff.d`）；
/// ③ 断完仍有环（画布手画的组合环，展开与校验都不拒收）时按节点号最小者先断，保证收敛。
/// 走 ① 就够的图（V1、V2、V5 的全部子图）拿到的是完整拓扑层号，`Dff` 不会被强拉到源节点那一列。
pub fn auto_layout(graph: &CircuitGraph) -> Vec<(NodeId, [f32; 2])> {
    let mut node_ids: Vec<NodeId> = graph.nodes.keys().copied().collect();
    node_ids.sort_unstable();
    let (rank, preds) = layering(graph, &node_ids);

    let mut columns: BTreeMap<usize, Vec<NodeId>> = BTreeMap::new();
    for id in &node_ids {
        columns.entry(rank[id]).or_default().push(*id);
    }

    // 每列内部按前驱的行号重心排序（减少跨列交叉），同值退回节点号，故整体确定。
    let mut row: HashMap<NodeId, usize> = HashMap::new();
    for column in columns.values_mut() {
        let mut keyed: Vec<(f64, NodeId)> = column
            .iter()
            .map(|id| (barycenter(&preds[id], &row), *id))
            .collect();
        keyed.sort_by(|a, b| {
            a.0.partial_cmp(&b.0)
                .unwrap_or(Ordering::Equal)
                .then(a.1.cmp(&b.1))
        });
        column.clear();
        for (index, (_, id)) in keyed.iter().enumerate() {
            column.push(*id);
            row.insert(*id, index);
        }
    }

    let mut out = Vec::with_capacity(node_ids.len());
    for (column, ids) in &columns {
        let middle = (ids.len() - 1) as f32 / 2.0;
        for (index, id) in ids.iter().enumerate() {
            let y = (index as f32 - middle) * LAYOUT_ROW_SPACING;
            out.push((*id, [*column as f32 * LAYOUT_COLUMN_SPACING, y]));
        }
    }
    out.sort_by_key(|(id, _)| *id);
    out
}

/// 一档分层的产物：节点 → 层号，加上分层实际采用的前驱表（后者供同列重心排序复用）。
type Layers = (HashMap<NodeId, usize>, HashMap<NodeId, Vec<NodeId>>);

/// 三档分层的驱动器：某一档还有节点定不了层就换下一档，兜底档必收敛。
fn layering(graph: &CircuitGraph, node_ids: &[NodeId]) -> Layers {
    rank_layers(graph, node_ids, false, false)
        .or_else(|| rank_layers(graph, node_ids, true, false))
        .or_else(|| rank_layers(graph, node_ids, true, true))
        .expect("兜底档每轮至少断掉一条入边，分层不可能不收敛")
}

/// 一档分层。`break_dff` 决定是否连指向 `Dff` 的入边一起断；`force` 决定定不了层时是报错退出
/// （`None`，交给下一档）还是按节点号最小的先断边硬推。
fn rank_layers(
    graph: &CircuitGraph,
    node_ids: &[NodeId],
    break_dff: bool,
    force: bool,
) -> Option<Layers> {
    let mut preds = layer_inputs(graph, break_dff);
    let mut rank: HashMap<NodeId, usize> = HashMap::new();
    let mut pending = node_ids.to_vec();
    while !pending.is_empty() {
        let mut blocked = Vec::new();
        let mut progressed = false;
        for id in pending {
            let ready = preds[&id].iter().all(|p| rank.contains_key(p));
            if !ready {
                blocked.push(id);
                continue;
            }
            let r = preds[&id]
                .iter()
                .map(|p| rank[p] + 1)
                .max()
                .unwrap_or_default();
            rank.insert(id, r);
            progressed = true;
        }
        if !progressed {
            if !force {
                return None;
            }
            // 断环兜底：取本轮节点号最小者，把它尚未定层的前驱边断掉，保证这一轮有进展。
            let id = blocked[0];
            preds
                .get_mut(&id)
                .expect("待排节点必有前驱表项")
                .retain(|p| rank.contains_key(p));
        }
        pending = blocked;
    }

    // `Output` 一律焊在最右列：直通到边界的节点按拓扑只会落在很靠左的列，需求要的是「最右」。
    let last = rank
        .iter()
        .filter(|(id, _)| !matches!(graph.nodes[id].kind, NodeKind::Output))
        .map(|(_, r)| *r)
        .max();
    let rightmost = last.map_or(0, |r| r + 1);
    for (id, r) in rank.iter_mut() {
        if matches!(graph.nodes[id].kind, NodeKind::Output) {
            *r = rightmost;
        }
    }

    Some((rank, preds))
}

/// 分层用的前驱表：只留参与数据流向的边，故自环、指向边界 `Input` 的边恒不在内，指向 `Dff` 的边
/// 只在第 ②③ 档断开。
fn layer_inputs(graph: &CircuitGraph, break_dff: bool) -> HashMap<NodeId, Vec<NodeId>> {
    let mut preds: HashMap<NodeId, Vec<NodeId>> =
        graph.nodes.keys().map(|id| (*id, Vec::new())).collect();
    let mut edges: Vec<(NodeId, NodeId)> = graph
        .wires
        .values()
        .map(|w| (w.from.0, w.to.0))
        .filter(|(from, to)| from != to)
        .collect();
    edges.sort_unstable();
    edges.dedup();
    for (from, to) in edges {
        let skip = match graph.nodes[&to].kind {
            NodeKind::Input => true,
            NodeKind::Dff => break_dff,
            _ => false,
        };
        if skip {
            continue;
        }
        preds.get_mut(&to).expect("线的两端都在节点表里").push(from);
    }
    preds
}

fn barycenter(preds: &[NodeId], row: &HashMap<NodeId, usize>) -> f64 {
    let rows: Vec<usize> = preds.iter().filter_map(|p| row.get(p).copied()).collect();
    if rows.is_empty() {
        return 0.0;
    }
    rows.iter().map(|r| *r as f64).sum::<f64>() / rows.len() as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_viewport_is_identity() {
        let l = LayoutData::default();
        assert_eq!(l.viewport.center, [0.0, 0.0]);
        assert_eq!(l.viewport.scale, 1.0);
        assert!(l.positions.is_empty() && l.collapsed.is_empty() && l.bookmarks.is_empty());
    }

    #[test]
    fn layout_round_trip() {
        let l = LayoutData {
            positions: HashMap::from([(1u64, [10.5, -20.0]), (2, [0.0, 0.0])]),
            collapsed: HashSet::from([2u64]),
            viewport: Viewport {
                center: [3.0, 4.0],
                scale: 0.5,
            },
            bookmarks: vec![Bookmark {
                name: "start".into(),
                node: Some(1),
                viewport: Viewport::default(),
            }],
        };
        let j = serde_json::to_string(&l).unwrap();
        assert_eq!(serde_json::from_str::<LayoutData>(&j).unwrap(), l);
    }

    #[test]
    fn bookmark_node_is_optional() {
        let b = Bookmark {
            name: "free".into(),
            node: None,
            viewport: Viewport::default(),
        };
        let j = serde_json::to_string(&b).unwrap();
        assert!(j.contains("null"));
        assert_eq!(serde_json::from_str::<Bookmark>(&j).unwrap(), b);
    }

    // ---------- 自动布局（需求 FR-CG-08）----------

    use crate::graph::{Node, Wire};

    /// 布局只读节点类型与线的两端，故测试夹具不建端口。
    struct Fix {
        g: CircuitGraph,
    }

    impl Fix {
        fn new() -> Self {
            Self {
                g: CircuitGraph::new(0, "fix"),
            }
        }

        fn node(&mut self, kind: NodeKind, name: &str) -> NodeId {
            let id = self.g.next_node_id;
            self.g.next_node_id += 1;
            self.g.nodes.insert(
                id,
                Node {
                    kind,
                    name: name.into(),
                    ports: smallvec::SmallVec::new(),
                    params: crate::graph::PrimitiveParams::None,
                },
            );
            id
        }

        fn wire(&mut self, from: NodeId, to: NodeId) {
            let id = self.g.next_wire_id;
            self.g.next_wire_id += 1;
            self.g.wires.insert(
                id,
                Wire {
                    from: (from, 0),
                    to: (to, 0),
                    width: 1,
                },
            );
        }

        fn laid_out(&self) -> Vec<(NodeId, [f32; 2])> {
            auto_layout(&self.g)
        }
    }

    fn slot(laid: &[(NodeId, [f32; 2])], id: NodeId) -> [f32; 2] {
        laid.iter()
            .find(|(n, _)| *n == id)
            .map(|(_, p)| *p)
            .unwrap_or_else(|| panic!("节点 {id} 没拿到位置"))
    }

    fn column(laid: &[(NodeId, [f32; 2])], id: NodeId) -> f32 {
        slot(laid, id)[0]
    }

    /// 重叠判定按位比：`f32` 只有 `PartialEq`，为测尺寸再造一层包装不值当。
    fn distinct_slots(laid: &[(NodeId, [f32; 2])]) -> usize {
        let mut keys: Vec<(u32, u32)> = laid
            .iter()
            .map(|(_, p)| (p[0].to_bits(), p[1].to_bits()))
            .collect();
        keys.sort_unstable();
        keys.dedup();
        keys.len()
    }

    fn rightmost(laid: &[(NodeId, [f32; 2])]) -> f32 {
        laid.iter().map(|(_, p)| p[0]).fold(0.0f32, f32::max)
    }

    #[test]
    fn empty_graph_layouts_to_nothing() {
        let f = Fix::new();
        assert!(f.laid_out().is_empty());
    }

    #[test]
    fn single_node_takes_the_first_slot() {
        let mut f = Fix::new();
        let a = f.node(NodeKind::Const, "k");
        assert_eq!(f.laid_out(), vec![(a, [0.0, 0.0])]);
    }

    #[test]
    fn chain_pushes_each_stage_one_column_right() {
        let mut f = Fix::new();
        let i = f.node(NodeKind::Input, "i");
        let n = f.node(NodeKind::Not, "n");
        let o = f.node(NodeKind::Output, "o");
        f.wire(i, n);
        f.wire(n, o);
        let laid = f.laid_out();
        assert_eq!(column(&laid, i), 0.0);
        assert_eq!(column(&laid, n), LAYOUT_COLUMN_SPACING);
        assert_eq!(column(&laid, o), 2.0 * LAYOUT_COLUMN_SPACING);
    }

    #[test]
    fn fan_out_shares_a_column_and_keeps_row_spacing() {
        let mut f = Fix::new();
        let i = f.node(NodeKind::Input, "i");
        let a = f.node(NodeKind::Not, "a");
        let b = f.node(NodeKind::Not, "b");
        let o = f.node(NodeKind::Or, "o");
        f.wire(i, a);
        f.wire(i, b);
        f.wire(a, o);
        f.wire(b, o);
        let laid = f.laid_out();
        assert_eq!(column(&laid, a), column(&laid, b));
        assert_eq!(column(&laid, o), 2.0 * LAYOUT_COLUMN_SPACING);
        let dy = (slot(&laid, a)[1] - slot(&laid, b)[1]).abs();
        assert_eq!(dy, LAYOUT_ROW_SPACING);
    }

    #[test]
    fn every_node_gets_its_own_slot() {
        let mut f = Fix::new();
        let mut ids = Vec::new();
        for k in 0..6 {
            ids.push(f.node(NodeKind::Input, &format!("i{k}")));
        }
        for pair in ids.windows(2) {
            f.wire(pair[0], pair[1]);
        }
        let laid = f.laid_out();
        assert_eq!(distinct_slots(&laid), ids.len(), "自动布局出现了重叠");
        assert_eq!(laid.len(), ids.len());
    }

    #[test]
    fn counter_loop_breaks_at_the_dff() {
        // V3 的形状：Dff.q → Add → Dff.d，环在图内，仿真心不拒（002 §7.2 的 delta_limit 收口）。
        let mut f = Fix::new();
        let clk = f.node(NodeKind::Clock, "clk");
        let q = f.node(NodeKind::Dff, "q_q");
        let add = f.node(NodeKind::Add, "Add");
        let o = f.node(NodeKind::Output, "q");
        f.wire(clk, q);
        f.wire(q, add);
        f.wire(add, q);
        f.wire(q, o);
        let laid = f.laid_out();
        assert_eq!(laid.len(), 4);
        assert_eq!(column(&laid, q), 0.0, "Dff 是最左列的起点");
        assert!(column(&laid, add) > column(&laid, q));
        assert_eq!(column(&laid, o), rightmost(&laid));
        assert_eq!(distinct_slots(&laid), 4);
    }

    #[test]
    fn combinational_loop_still_places_every_node() {
        // 画布手画的组合环：展开与校验都不拒收，分层必须自己断一环而不是漏排。
        let mut f = Fix::new();
        let a = f.node(NodeKind::Not, "a");
        let b = f.node(NodeKind::Not, "b");
        let c = f.node(NodeKind::Not, "c");
        f.wire(a, b);
        f.wire(b, c);
        f.wire(c, a);
        let laid = f.laid_out();
        assert_eq!(laid.len(), 3);
        assert_eq!(distinct_slots(&laid), 3);
    }

    #[test]
    fn self_loop_does_not_stall_the_layering() {
        let mut f = Fix::new();
        let i = f.node(NodeKind::Input, "i");
        let n = f.node(NodeKind::Not, "n");
        f.wire(i, n);
        f.wire(n, n);
        let laid = f.laid_out();
        assert_eq!(laid.len(), 2);
        assert!(column(&laid, n) > column(&laid, i));
    }

    #[test]
    fn driven_input_node_never_leaves_the_first_column() {
        let mut f = Fix::new();
        let i = f.node(NodeKind::Input, "i");
        let n = f.node(NodeKind::Not, "n");
        f.wire(n, i);
        let laid = f.laid_out();
        assert_eq!(column(&laid, i), 0.0);
    }

    #[test]
    fn directly_driven_output_jumps_to_the_rightmost_column() {
        let mut f = Fix::new();
        let i = f.node(NodeKind::Input, "i");
        let o = f.node(NodeKind::Output, "o");
        let a = f.node(NodeKind::Not, "a");
        let b = f.node(NodeKind::Not, "b");
        f.wire(i, o);
        f.wire(i, a);
        f.wire(a, b);
        let laid = f.laid_out();
        assert_eq!(
            column(&laid, o),
            rightmost(&laid),
            "直通边界不该停在链路中间"
        );
        assert!(column(&laid, o) > column(&laid, b));
    }

    #[test]
    fn layout_is_deterministic_and_sorted_by_node_id() {
        let mut f = Fix::new();
        let mut ids = Vec::new();
        for k in 0..5 {
            ids.push(f.node(NodeKind::Not, &format!("n{k}")));
        }
        for pair in ids.windows(2) {
            f.wire(pair[0], pair[1]);
        }
        f.wire(ids[4], ids[0]);
        let first = f.laid_out();
        let second = f.laid_out();
        assert_eq!(first, second);
        let mut sorted = first.clone();
        sorted.sort_by_key(|(id, _)| *id);
        assert_eq!(first, sorted);
    }

    #[test]
    fn columns_are_centered_on_the_row_axis() {
        let mut f = Fix::new();
        for k in 0..4 {
            f.node(NodeKind::Input, &format!("i{k}"));
        }
        let laid = f.laid_out();
        assert_eq!(rightmost(&laid), 0.0);
        let mut ys: Vec<f32> = laid.iter().map(|(_, p)| p[1]).collect();
        ys.sort_by(f32::total_cmp);
        assert_eq!(ys.first().copied(), Some(-1.5 * LAYOUT_ROW_SPACING));
        assert_eq!(ys.last().copied(), Some(1.5 * LAYOUT_ROW_SPACING));
    }
}
