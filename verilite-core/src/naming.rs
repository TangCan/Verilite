//! 端口命名规则（需求 §7.7，设计 §6.2.5 / §7.4）。

use crate::graph::{Direction, GraphId, Node, NodeId, NodeKind, PortKind, PrimitiveParams};
use crate::project::Project;
use crate::stimulus::InstancePath;

/// 规则一：节点端口名 = `Kind.role`。`index` 是该方向内的序号；
/// Dff/Mux 用固定槽位序号，功能关闭时对应端口不存在但槽位不变。
pub fn node_port_name(kind: NodeKind, direction: Direction, index: u8) -> String {
    let role = match (kind, direction, index) {
        (NodeKind::Dff, Direction::In, 0) => "d".to_owned(),
        (NodeKind::Dff, Direction::In, 1) => "clk".to_owned(),
        (NodeKind::Dff, Direction::In, 2) => "rst".to_owned(),
        (NodeKind::Dff, Direction::In, 3) => "en".to_owned(),
        (NodeKind::Dff, Direction::Out, _) => "q".to_owned(),
        (NodeKind::Bram, Direction::In, 0) => "clk".to_owned(),
        (NodeKind::Bram, Direction::In, 1) => "we".to_owned(),
        (NodeKind::Bram, Direction::In, 2) => "waddr".to_owned(),
        (NodeKind::Bram, Direction::In, 3) => "wdata".to_owned(),
        (NodeKind::Bram, Direction::In, 4) => "raddr".to_owned(),
        (NodeKind::Bram, Direction::Out, _) => "q".to_owned(),
        (NodeKind::Dsp, Direction::In, 0) => "a".to_owned(),
        (NodeKind::Dsp, Direction::In, 1) => "b".to_owned(),
        (NodeKind::Dsp, Direction::In, 2) => "c".to_owned(),
        (NodeKind::Dsp, Direction::Out, _) => "result".to_owned(),
        (NodeKind::Mux, Direction::In, 2) => "sel".to_owned(),
        (_, Direction::In, i) => format!("in{i}"),
        (_, Direction::Out, 0) => "out".to_owned(),
        (_, Direction::Out, i) => format!("out{i}"),
    };
    format!("{kind:?}.{role}")
}

/// 规则二：`nth == 0` 用基名（primary Clock / 首个 Reset / 首个 Enable），否则 `基名_<nth>`。
pub fn root_source_port_name(node: &Node, nth: u32) -> String {
    let base = match node.kind {
        NodeKind::Clock => "clk",
        NodeKind::Reset => "rst",
        NodeKind::Enable => "en",
        _ => return node.name.clone(),
    };
    if nth == 0 {
        base.to_owned()
    } else {
        format!("{base}_{nth}")
    }
}

/// 规则三：边界模块端口名 = `Node.name`。
pub fn boundary_port_name(node: &Node) -> &str {
    &node.name
}

/// 导出端口声明顺序：① root 源节点（规则二）② 非 Data 边界（Clock→Reset→Enable）③ Data 边界。
pub fn emission_order(project: &Project, graph: GraphId) -> Vec<NodeId> {
    let Some(g) = project.graphs.get(&graph) else {
        return Vec::new();
    };
    let mut ids: Vec<NodeId> = g.nodes.keys().copied().collect();
    ids.sort_unstable();

    let mut out = Vec::new();
    if graph == project.root {
        let mut clocks = Vec::new();
        let mut resets = Vec::new();
        let mut enables = Vec::new();
        for id in &ids {
            match g.nodes[id].kind {
                NodeKind::Clock => clocks.push(*id),
                NodeKind::Reset => resets.push(*id),
                NodeKind::Enable => enables.push(*id),
                _ => {}
            }
        }
        let primary = clocks
            .iter()
            .find(|id| {
                project
                    .stimulus
                    .clock
                    .get(&InstancePath::root(g.nodes[id].name.clone()))
                    .is_some_and(|c| c.primary)
            })
            .or_else(|| clocks.first())
            .copied();
        out.extend(primary);
        out.extend(clocks.iter().copied().filter(|id| Some(*id) != primary));
        out.extend(resets);
        out.extend(enables);
    }

    let kind_rank = |k: PortKind| match k {
        PortKind::Clock => 0u8,
        PortKind::Reset => 1,
        PortKind::Enable => 2,
        PortKind::Data => 3,
    };
    let mut non_data: Vec<(u8, NodeId)> = Vec::new();
    let mut data: Vec<NodeId> = Vec::new();
    for id in &ids {
        let node = &g.nodes[id];
        if !matches!(node.kind, NodeKind::Input | NodeKind::Output) {
            continue;
        }
        match node.params {
            PrimitiveParams::Boundary { port_kind } if port_kind != PortKind::Data => {
                non_data.push((kind_rank(port_kind), *id));
            }
            _ => data.push(*id),
        }
    }
    non_data.sort_unstable();
    out.extend(non_data.into_iter().map(|(_, id)| id));
    out.extend(data);
    out
}

/// 保留名集：`clk`/`clock`/`clk_<n>`/`rst`/`reset`/`nrst`/`resetn`/`rst_<n>`/`en`/`enable`/`ce`/`en_<n>`。
pub fn is_reserved(name: &str) -> bool {
    if matches!(
        name,
        "clk" | "clock" | "rst" | "reset" | "nrst" | "resetn" | "en" | "enable" | "ce"
    ) {
        return true;
    }
    ["clk_", "rst_", "en_"].iter().any(|prefix| {
        name.strip_prefix(prefix)
            .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
    })
}

/// 合法 Verilog 标识符 `[A-Za-z_][A-Za-z0-9_$]*`。
pub fn is_legal_identifier(name: &str) -> bool {
    let mut chars = name.chars();
    match chars.next() {
        Some(c) if c.is_ascii_alphabetic() || c == '_' => {}
        _ => return false,
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$')
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graph::CircuitGraph;
    use crate::stimulus::ClockStimulus;
    use smallvec::SmallVec;

    fn node(kind: NodeKind, name: &str, params: PrimitiveParams) -> Node {
        Node {
            kind,
            name: name.into(),
            ports: SmallVec::new(),
            params,
        }
    }

    fn boundary(kind: PortKind) -> PrimitiveParams {
        PrimitiveParams::Boundary { port_kind: kind }
    }

    #[test]
    fn rule_one_expression_nodes() {
        assert_eq!(node_port_name(NodeKind::Add, Direction::In, 0), "Add.in0");
        assert_eq!(node_port_name(NodeKind::Add, Direction::In, 1), "Add.in1");
        assert_eq!(node_port_name(NodeKind::Add, Direction::Out, 0), "Add.out");
        assert_eq!(node_port_name(NodeKind::Mux, Direction::In, 2), "Mux.sel");
        assert_eq!(node_port_name(NodeKind::Mux, Direction::In, 0), "Mux.in0");
        assert_eq!(node_port_name(NodeKind::Mux, Direction::Out, 0), "Mux.out");
        assert_eq!(
            node_port_name(NodeKind::Concat, Direction::In, 7),
            "Concat.in7"
        );
        assert_eq!(
            node_port_name(NodeKind::LogicNot, Direction::Out, 0),
            "LogicNot.out"
        );
        assert_eq!(
            node_port_name(NodeKind::Resize, Direction::In, 0),
            "Resize.in0"
        );
    }

    #[test]
    fn rule_one_dff_slots_are_stable() {
        for (i, role) in [(0u8, "d"), (1, "clk"), (2, "rst"), (3, "en")] {
            assert_eq!(
                node_port_name(NodeKind::Dff, Direction::In, i),
                format!("Dff.{role}")
            );
        }
        assert_eq!(node_port_name(NodeKind::Dff, Direction::Out, 0), "Dff.q");
    }

    #[test]
    fn rule_one_sources_and_boundaries() {
        assert_eq!(
            node_port_name(NodeKind::Clock, Direction::Out, 0),
            "Clock.out"
        );
        assert_eq!(
            node_port_name(NodeKind::Reset, Direction::Out, 0),
            "Reset.out"
        );
        assert_eq!(
            node_port_name(NodeKind::Enable, Direction::Out, 0),
            "Enable.out"
        );
        assert_eq!(
            node_port_name(NodeKind::Input, Direction::Out, 0),
            "Input.out"
        );
        assert_eq!(
            node_port_name(NodeKind::Output, Direction::In, 0),
            "Output.in0"
        );
        assert_eq!(
            node_port_name(NodeKind::Const, Direction::Out, 0),
            "Const.out"
        );
        assert_eq!(node_port_name(NodeKind::Lut, Direction::In, 3), "Lut.in3");
    }

    #[test]
    fn rule_two_source_module_ports() {
        let c = node(NodeKind::Clock, "anything", PrimitiveParams::None);
        assert_eq!(root_source_port_name(&c, 0), "clk");
        assert_eq!(root_source_port_name(&c, 1), "clk_1");
        assert_eq!(root_source_port_name(&c, 12), "clk_12");
        let r = node(NodeKind::Reset, "x", PrimitiveParams::None);
        assert_eq!(root_source_port_name(&r, 0), "rst");
        assert_eq!(root_source_port_name(&r, 3), "rst_3");
        let e = node(NodeKind::Enable, "x", PrimitiveParams::None);
        assert_eq!(root_source_port_name(&e, 0), "en");
        assert_eq!(root_source_port_name(&e, 2), "en_2");
    }

    #[test]
    fn rule_three_boundary_module_port_is_node_name() {
        let n = node(NodeKind::Input, "data_in", boundary(PortKind::Data));
        assert_eq!(boundary_port_name(&n), "data_in");
        let o = node(NodeKind::Output, "q$1", boundary(PortKind::Clock));
        assert_eq!(boundary_port_name(&o), "q$1");
    }

    fn project_with(kinds: &[(NodeKind, &str, PrimitiveParams)]) -> Project {
        let mut p = Project::default();
        let mut g = CircuitGraph::new(0, "top");
        for (i, (kind, name, params)) in kinds.iter().enumerate() {
            g.nodes
                .insert(i as NodeId, node(*kind, name, params.clone()));
        }
        g.next_node_id = kinds.len() as u64;
        g.rebuild_name_index();
        p.graphs.insert(0, g);
        p.next_graph_id = 1;
        p
    }

    #[test]
    fn emission_order_root_sources_then_data_boundaries() {
        let p = project_with(&[
            (NodeKind::Input, "d", boundary(PortKind::Data)),
            (NodeKind::Enable, "e0", PrimitiveParams::None),
            (NodeKind::Clock, "c1", PrimitiveParams::None),
            (NodeKind::Reset, "r0", PrimitiveParams::None),
            (NodeKind::Clock, "c0", PrimitiveParams::None),
            (NodeKind::Output, "q", boundary(PortKind::Data)),
            (NodeKind::Enable, "e1", PrimitiveParams::None),
            (NodeKind::Reset, "r1", PrimitiveParams::None),
        ]);
        assert_eq!(emission_order(&p, 0), [2, 4, 3, 7, 1, 6, 0, 5]);
    }

    #[test]
    fn emission_order_honours_explicit_primary() {
        let mut p = project_with(&[
            (NodeKind::Clock, "c0", PrimitiveParams::None),
            (NodeKind::Clock, "c1", PrimitiveParams::None),
            (NodeKind::Clock, "c2", PrimitiveParams::None),
        ]);
        p.stimulus.clock.insert(
            InstancePath::root("c2"),
            ClockStimulus {
                period_cycles: 1,
                primary: true,
                running: true,
            },
        );
        assert_eq!(emission_order(&p, 0), [2, 0, 1]);
    }

    #[test]
    fn emission_order_subgraph_non_data_first() {
        let mut p = project_with(&[
            (NodeKind::Input, "d", boundary(PortKind::Data)),
            (NodeKind::Output, "q", boundary(PortKind::Data)),
        ]);
        let mut sub = CircuitGraph::new(1, "sub");
        for (i, (kind, name, pk)) in [
            (NodeKind::Input, "en_b", PortKind::Enable),
            (NodeKind::Input, "clk_b", PortKind::Clock),
            (NodeKind::Output, "d_out", PortKind::Data),
            (NodeKind::Input, "rst_b", PortKind::Reset),
            (NodeKind::Input, "clk_c", PortKind::Clock),
            (NodeKind::Input, "d_in", PortKind::Data),
        ]
        .into_iter()
        .enumerate()
        {
            sub.nodes
                .insert(i as NodeId, node(kind, name, boundary(pk)));
        }
        sub.next_node_id = 6;
        sub.rebuild_name_index();
        p.graphs.insert(1, sub);
        p.next_graph_id = 2;
        assert_eq!(emission_order(&p, 1), [1, 4, 3, 0, 2, 5]);
        assert_eq!(emission_order(&p, 0), [0, 1]);
        assert!(emission_order(&p, 99).is_empty());
    }

    #[test]
    fn reserved_names() {
        for n in [
            "clk", "clock", "rst", "reset", "nrst", "resetn", "en", "enable", "ce", "clk_1",
            "clk_12", "rst_1", "rst_7", "en_1", "en_99",
        ] {
            assert!(is_reserved(n), "{n}");
        }
    }

    #[test]
    fn non_reserved_names() {
        for n in [
            "clk_", "rst_", "en_", "clk_0x", "clk_a", "clock_1", "reset_1", "enable_1", "data",
            "q0", "CLK", "clkk", "en1", "", "_clk",
        ] {
            assert!(!is_reserved(n), "{n}");
        }
    }

    #[test]
    fn legal_identifiers() {
        for n in ["a", "_a", "A$1", "data_0", "_", "q3"] {
            assert!(is_legal_identifier(n), "{n}");
        }
        for n in ["", "1a", "a-b", "a.b", "a b", "a/b", "[a]", "a[0]", "数据"] {
            assert!(!is_legal_identifier(n), "{n}");
        }
    }
}
