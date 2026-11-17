//! 图数据结构（需求 §7.2 / §7.8，设计 §4.0 / §4.2 / §4.3 / §4.4）。

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use smallvec::SmallVec;

use crate::layout::LayoutData;
use crate::logic::{Logic4, LogicVec};

pub type GraphId = u64;
pub type NodeId = u64;
pub type WireId = u64;
pub type PortId = u64;
pub type FlatNodeId = u32;
pub type SignalId = u32;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PortKind {
    Data,
    Clock,
    Reset,
    Enable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Direction {
    In,
    Out,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Edge {
    Posedge,
    Negedge,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ResetKind {
    None,
    Sync,
    Async,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ResizeMode {
    ZeroExtend,
    SignExtend,
    Truncate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SubmoduleRef {
    pub graph: GraphId,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum NodeKind {
    Input,
    Output,
    Const,
    Clock,
    Reset,
    Enable,
    Dff,
    Bram,
    Dsp,
    Lut,
    Add,
    Sub,
    And,
    Or,
    Xor,
    Not,
    LogicNot,
    Mux,
    Slice,
    Concat,
    Resize,
    Mul,
    Shl,
    Shr,
    Eq,
    Neq,
    Lt,
    Le,
    Gt,
    Ge,
    Submodule(SubmoduleRef),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PrimitiveParams {
    None,
    Const(LogicVec),
    Lut {
        n_inputs: u8,
        table: Vec<Logic4>,
    },
    Dff {
        edge: Edge,
        reset: ResetKind,
        enable: bool,
        init: LogicVec,
        reset_value: Option<LogicVec>,
    },
    Boundary {
        port_kind: PortKind,
    },
    Slice {
        msb: u32,
        lsb: u32,
    },
    Concat {
        widths: SmallVec<[u32; 8]>,
    },
    Resize {
        target_width: u32,
        mode: ResizeMode,
    },
    Bram {
        depth: usize,
        width: u32,
    },
    Dsp {
        width: u32,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Node {
    pub kind: NodeKind,
    pub name: String,
    pub ports: SmallVec<[PortId; 8]>,
    pub params: PrimitiveParams,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Port {
    pub node: NodeId,
    pub name: String,
    pub direction: Direction,
    pub width: u32,
    pub kind: PortKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Wire {
    pub from: (NodeId, PortId),
    pub to: (NodeId, PortId),
    pub width: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CircuitGraph {
    pub id: GraphId,
    pub name: String,
    pub nodes: HashMap<NodeId, Node>,
    pub wires: HashMap<WireId, Wire>,
    pub ports: HashMap<PortId, Port>,
    pub layout: LayoutData,
    #[serde(skip)]
    pub name_index: HashMap<String, NodeId>,
    pub next_node_id: u64,
    pub next_wire_id: u64,
    pub next_port_id: u64,
}

impl CircuitGraph {
    pub fn new(id: GraphId, name: impl Into<String>) -> Self {
        Self {
            id,
            name: name.into(),
            nodes: HashMap::new(),
            wires: HashMap::new(),
            ports: HashMap::new(),
            layout: LayoutData::default(),
            name_index: HashMap::new(),
            next_node_id: 0,
            next_wire_id: 0,
            next_port_id: 0,
        }
    }

    pub fn rebuild_name_index(&mut self) {
        self.name_index = self
            .nodes
            .iter()
            .map(|(id, n)| (n.name.clone(), *id))
            .collect();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Direction::{In, Out};
    use Logic4::{One, Zero};
    use PortKind::{Clock as ClockKind, Data, Reset as ResetKindPort};

    struct Builder {
        g: CircuitGraph,
    }

    impl Builder {
        fn node(&mut self, kind: NodeKind, name: &str, params: PrimitiveParams) -> NodeId {
            let id = self.g.next_node_id;
            self.g.next_node_id += 1;
            self.g.nodes.insert(
                id,
                Node {
                    kind,
                    name: name.into(),
                    ports: SmallVec::new(),
                    params,
                },
            );
            id
        }

        fn port(
            &mut self,
            node: NodeId,
            name: &str,
            dir: Direction,
            width: u32,
            kind: PortKind,
        ) -> PortId {
            let id = self.g.next_port_id;
            self.g.next_port_id += 1;
            self.g.ports.insert(
                id,
                Port {
                    node,
                    name: name.into(),
                    direction: dir,
                    width,
                    kind,
                },
            );
            self.g.nodes.get_mut(&node).unwrap().ports.push(id);
            id
        }

        fn wire(&mut self, from: (NodeId, PortId), to: (NodeId, PortId), width: u32) -> WireId {
            let id = self.g.next_wire_id;
            self.g.next_wire_id += 1;
            self.g.wires.insert(id, Wire { from, to, width });
            id
        }
    }

    /// 4 位计数器：Const(1) + Add 增量器 + Concat 反馈 + 4 个 1 位 Dff + 4 个 Slice 取位。
    fn counter4() -> CircuitGraph {
        let mut b = Builder {
            g: CircuitGraph::new(0, "counter4"),
        };

        let clk = b.node(NodeKind::Clock, "clk", PrimitiveParams::None);
        let rst = b.node(NodeKind::Reset, "rst", PrimitiveParams::None);
        let one = b.node(
            NodeKind::Const,
            "one",
            PrimitiveParams::Const(LogicVec::from_slice(&[One, Zero, Zero, Zero])),
        );
        let add = b.node(NodeKind::Add, "inc", PrimitiveParams::None);
        let cat = b.node(
            NodeKind::Concat,
            "fb",
            PrimitiveParams::Concat {
                widths: SmallVec::from_slice(&[1, 1, 1, 1]),
            },
        );

        let clk_out = b.port(clk, "Clock.out", Out, 1, ClockKind);
        let rst_out = b.port(rst, "Reset.out", Out, 1, ResetKindPort);
        let one_out = b.port(one, "Const.out", Out, 4, Data);
        let add_in0 = b.port(add, "Add.in0", In, 4, Data);
        let add_in1 = b.port(add, "Add.in1", In, 4, Data);
        let add_out = b.port(add, "Add.out", Out, 4, Data);
        let cat_out = b.port(cat, "Concat.out", Out, 4, Data);

        b.wire((one, one_out), (add, add_in1), 4);
        b.wire((cat, cat_out), (add, add_in0), 4);

        let mut q_out = Vec::new();
        for i in 0..4u32 {
            let name = format!("q{i}");
            let dff = b.node(
                NodeKind::Dff,
                &name,
                PrimitiveParams::Dff {
                    edge: Edge::Posedge,
                    reset: ResetKind::Sync,
                    enable: false,
                    init: LogicVec::from_slice(&[Zero]),
                    reset_value: None,
                },
            );
            let slice = b.node(
                NodeKind::Slice,
                &format!("bit{i}"),
                PrimitiveParams::Slice { msb: i, lsb: i },
            );

            let d = b.port(dff, "Dff.d", In, 1, Data);
            let c = b.port(dff, "Dff.clk", In, 1, ClockKind);
            let r = b.port(dff, "Dff.rst", In, 1, ResetKindPort);
            let q = b.port(dff, "Dff.q", Out, 1, Data);
            let sin = b.port(slice, "Slice.in", In, 4, Data);
            let sout = b.port(slice, "Slice.out", Out, 1, Data);
            let cin = b.port(cat, &format!("Concat.in{i}"), In, 1, Data);

            b.wire((add, add_out), (slice, sin), 4);
            b.wire((slice, sout), (dff, d), 1);
            b.wire((clk, clk_out), (dff, c), 1);
            b.wire((rst, rst_out), (dff, r), 1);
            b.wire((dff, q), (cat, cin), 1);
            q_out.push(q);
        }

        b.g.layout.positions.insert(clk, [-200.0, 0.0]);
        b.g.layout.viewport.scale = 1.0;
        b.g.rebuild_name_index();
        b.g
    }

    #[test]
    fn builds_four_bit_counter() {
        let g = counter4();
        assert_eq!(g.nodes.len(), 13);
        assert_eq!(g.ports.len(), 35);
        assert_eq!(g.wires.len(), 22);
        assert_eq!(
            g.nodes.values().filter(|n| n.kind == NodeKind::Dff).count(),
            4
        );
        assert_eq!(g.name_index.len(), g.nodes.len());
        assert_eq!(g.name_index["q3"], 11);
        for (id, n) in &g.nodes {
            assert_eq!(g.name_index[&n.name], *id);
            for p in &n.ports {
                assert_eq!(g.ports[p].node, *id);
            }
        }
        for w in g.wires.values() {
            assert_eq!(g.ports[&w.from.1].node, w.from.0);
            assert_eq!(g.ports[&w.to.1].node, w.to.0);
            assert_eq!(g.ports[&w.from.1].direction, Out);
            assert_eq!(g.ports[&w.to.1].direction, In);
            assert_eq!(g.ports[&w.from.1].width, w.width);
            assert_eq!(g.ports[&w.to.1].width, w.width);
        }
    }

    #[test]
    fn node_kind_has_thirty_one_variants() {
        let kinds = [
            NodeKind::Input,
            NodeKind::Output,
            NodeKind::Const,
            NodeKind::Clock,
            NodeKind::Reset,
            NodeKind::Enable,
            NodeKind::Dff,
            NodeKind::Bram,
            NodeKind::Dsp,
            NodeKind::Lut,
            NodeKind::Add,
            NodeKind::Sub,
            NodeKind::And,
            NodeKind::Or,
            NodeKind::Xor,
            NodeKind::Not,
            NodeKind::LogicNot,
            NodeKind::Mux,
            NodeKind::Slice,
            NodeKind::Concat,
            NodeKind::Resize,
            NodeKind::Mul,
            NodeKind::Shl,
            NodeKind::Shr,
            NodeKind::Eq,
            NodeKind::Neq,
            NodeKind::Lt,
            NodeKind::Le,
            NodeKind::Gt,
            NodeKind::Ge,
            NodeKind::Submodule(SubmoduleRef { graph: 1 }),
        ];
        assert_eq!(kinds.len(), 31);
        let unique: std::collections::HashSet<_> = kinds.iter().collect();
        assert_eq!(unique.len(), 31);
    }

    #[test]
    fn name_index_is_not_serialized() {
        let g = counter4();
        let json = serde_json::to_string(&g).unwrap();
        assert!(!json.contains("name_index"));
        let back: CircuitGraph = serde_json::from_str(&json).unwrap();
        assert!(back.name_index.is_empty());
        assert_eq!(back.nodes, g.nodes);
        assert_eq!(back.wires, g.wires);
        assert_eq!(back.ports, g.ports);
        assert_eq!(back.layout, g.layout);
    }

    #[test]
    fn rebuild_name_index_after_load() {
        let g = counter4();
        let mut back: CircuitGraph =
            serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
        back.rebuild_name_index();
        assert_eq!(back.name_index, g.name_index);
    }

    #[test]
    fn params_round_trip() {
        let all = vec![
            PrimitiveParams::None,
            PrimitiveParams::Const(LogicVec::from_slice(&[One, Zero])),
            PrimitiveParams::Lut {
                n_inputs: 2,
                table: vec![Zero, One, One, Zero],
            },
            PrimitiveParams::Dff {
                edge: Edge::Negedge,
                reset: ResetKind::Async,
                enable: true,
                init: LogicVec::from_slice(&[One]),
                reset_value: Some(LogicVec::from_slice(&[Zero])),
            },
            PrimitiveParams::Boundary {
                port_kind: PortKind::Enable,
            },
            PrimitiveParams::Slice { msb: 7, lsb: 4 },
            PrimitiveParams::Concat {
                widths: SmallVec::from_slice(&[4, 4]),
            },
            PrimitiveParams::Resize {
                target_width: 8,
                mode: ResizeMode::ZeroExtend,
            },
            PrimitiveParams::Bram {
                depth: 256,
                width: 8,
            },
            PrimitiveParams::Dsp { width: 16 },
        ];
        for p in all {
            let j = serde_json::to_string(&p).unwrap();
            assert_eq!(serde_json::from_str::<PrimitiveParams>(&j).unwrap(), p);
        }
    }

    #[test]
    fn id_aliases_are_unsigned() {
        let _: GraphId = 0u64;
        let _: NodeId = 0u64;
        let _: WireId = 0u64;
        let _: PortId = 0u64;
        let _: FlatNodeId = 0u32;
        let _: SignalId = 0u32;
    }
}
