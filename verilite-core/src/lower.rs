//! 图→网表降级（设计 §6.2.3 / §7.3）。
//!
//! 深度优先展开子图，`FlatNodeId` / `SignalId` 在这里分配；`InstancePath` 由 `Node.name` 链构成，
//! 与 `Project::resolve_path` 同域，`StimulusConfig` 才能按路径回填。
//!
//! 子图边界不引入新抽象：Submodule 的第 i 个端口直接别名到子图第 i 个边界节点的端口，父图连线于是
//! 与子图内部同一段电气连接合成一个 `SignalId`——否则 `drivers[net]` 恒为 1，§7.5 的多驱动判据
//! 永不成立（需求 FR-SIM-12「两层嵌套」的前提）。

use std::collections::{HashMap, HashSet};

use crate::diag::{DiagCode, Diagnostic};
use crate::error::LowerError;
use crate::graph::{
    CircuitGraph, Direction, FlatNodeId, GraphId, NodeId, NodeKind, PortId, PortKind,
    PrimitiveParams, SignalId, WireId,
};
use crate::netlist::{FlatEndpoint, FlatNetlist, FlatNode, FlatPort, NodeStimulus, Signal};
use crate::project::Project;
use crate::stimulus::InstancePath;

/// 深度优先展开，产出仿真内核的唯一输入。层次成环报 `CycleDetected`，不产出半截网表。
pub fn lower_to_flat(project: &Project, root: GraphId) -> Result<FlatNetlist, LowerError> {
    let mut lowering = Lowering::default();
    lowering.expand(project, root, &InstancePath::default())?;
    let mut netlist = lowering.finish();
    fill_stimulus(project, &mut netlist);
    drop_unstimulated_boundaries(&mut netlist);
    Ok(netlist)
}

/// Clock-kind 边界未连接：降级成功，这里只做查询（设计 §6.2.3，需求 FR-SIM-12 / OQ-59）。
///
/// 判据是「该边界 Input 的输出 net 上没有别的驱动」——父图没连线时子图内的 `clk` 恒 Z，sim 层按
/// 「时钟不产生沿、该实例时序逻辑不推进」处理（需求 §4.6.5）。
pub fn clock_boundary_warnings(netlist: &FlatNetlist) -> Vec<Diagnostic> {
    let mut ids: Vec<FlatNodeId> = netlist.nodes.keys().copied().collect();
    ids.sort_unstable();
    let mut warnings = Vec::new();
    for node in ids {
        let Some(flat) = netlist.nodes.get(&node) else {
            continue;
        };
        if flat.kind != NodeKind::Input || !is_clock_boundary(&flat.params) {
            continue;
        };
        let Some(path) = netlist.instance_paths.get(&node) else {
            continue;
        };
        let Some(endpoint) = boundary_endpoint(flat, node) else {
            continue;
        };
        let Some(net) = netlist.ends.get(&endpoint) else {
            continue;
        };
        let connected = netlist
            .drivers
            .get(net)
            .is_some_and(|drivers| drivers.iter().any(|driver| *driver != node));
        if !connected {
            warnings.push(
                Diagnostic::warning(
                    DiagCode::ClockBoundaryUnconnected,
                    format!(
                        "clock boundary of instance {path} is not connected: \
                         its sequential logic will not advance"
                    ),
                )
                .at(path.clone()),
            );
        }
    }
    warnings
}

/// 子图边界 Input 是「纯连接」（需求 §4.6.9）：值来自父图，只有面板给了激励值才升格成驱动源。
/// 父图连线已经驱动同一段 net，把它继续留在 `drivers` 里会让每条连上的边界都变成多驱动冲突。
fn drop_unstimulated_boundaries(netlist: &mut FlatNetlist) {
    let pure: HashSet<FlatNodeId> = netlist
        .nodes
        .iter()
        .filter(|(_, flat)| flat.kind == NodeKind::Input)
        .filter_map(|(id, _)| {
            let path = netlist.instance_paths.get(id)?;
            let stimulated = matches!(
                netlist.stimulus.get(path),
                Some(NodeStimulus::Input(_)) | Some(NodeStimulus::Clock { .. })
            );
            (path.0.len() > 1 && !stimulated).then_some(*id)
        })
        .collect();
    for drivers in netlist.drivers.values_mut() {
        drivers.retain(|node| !pure.contains(node));
    }
}

fn is_clock_boundary(params: &PrimitiveParams) -> bool {
    matches!(
        params,
        PrimitiveParams::Boundary {
            port_kind: PortKind::Clock
        }
    )
}

/// 边界节点对外的那一个端口：Input 取输出端口，Output 取输入端口。
fn boundary_endpoint(flat: &FlatNode, node: FlatNodeId) -> Option<FlatEndpoint> {
    let direction = match flat.kind {
        NodeKind::Input => Direction::Out,
        NodeKind::Output => Direction::In,
        _ => return None,
    };
    let port = outer_port(flat, direction)?;
    Some(FlatEndpoint { node, port })
}

fn outer_port(flat: &FlatNode, direction: Direction) -> Option<u8> {
    let index = flat
        .ports
        .iter()
        .position(|port| port.direction == direction)?;
    u8::try_from(index).ok()
}

#[derive(Default)]
struct Lowering {
    nodes: HashMap<FlatNodeId, FlatNode>,
    instance_paths: HashMap<FlatNodeId, InstancePath>,
    /// net 分类的并查集父指针；根恒为类内最小端点，故 net 归属与连线顺序无关。
    parent: HashMap<FlatEndpoint, FlatEndpoint>,
    next_node: FlatNodeId,
    /// 展开栈：同一张图在一条路径上出现两次才是环，被多处实例化不是。
    stack: Vec<GraphId>,
}

impl Lowering {
    /// 展开一张图实例，返回它的边界端口，顺序即父图 Submodule 节点端口的顺序。
    fn expand(
        &mut self,
        project: &Project,
        graph: GraphId,
        path: &InstancePath,
    ) -> Result<Vec<FlatEndpoint>, LowerError> {
        if self.stack.contains(&graph) {
            let mut cycle = self.stack.clone();
            cycle.push(graph);
            return Err(LowerError::CycleDetected(cycle));
        }
        let source = project
            .graphs
            .get(&graph)
            .ok_or(LowerError::UnknownGraph(graph))?;
        self.stack.push(graph);

        // (图内节点, 图内端口) → 平铺端点。Submodule 的端口指向子图边界节点的端口，于是父图的一条
        // 连线在并查集里直接落到子图内部同一段 net 上。
        let mut endpoint_of: HashMap<(NodeId, PortId), FlatEndpoint> = HashMap::new();
        let mut boundaries: Vec<FlatEndpoint> = Vec::new();
        let mut node_ids: Vec<NodeId> = source.nodes.keys().copied().collect();
        node_ids.sort_unstable();
        for node in node_ids {
            let source_node = &source.nodes[&node];
            if let NodeKind::Submodule(reference) = source_node.kind {
                let child_path = child(path, &source_node.name);
                let child_boundaries = self.expand(project, reference.graph, &child_path)?;
                for (port, boundary) in source_node.ports.iter().zip(&child_boundaries) {
                    endpoint_of.insert((node, *port), *boundary);
                }
                continue;
            }
            let flat = flat_node(source_node, source);
            let outer = matches!(source_node.kind, NodeKind::Input | NodeKind::Output)
                .then(|| {
                    let direction = if source_node.kind == NodeKind::Input {
                        Direction::Out
                    } else {
                        Direction::In
                    };
                    outer_port(&flat, direction)
                })
                .flatten();
            let id = self.allocate(flat, child(path, &source_node.name));
            for (index, port_id) in source_node.ports.iter().enumerate() {
                let Ok(slot) = u8::try_from(index) else {
                    continue;
                };
                let endpoint = FlatEndpoint {
                    node: id,
                    port: slot,
                };
                endpoint_of.insert((node, *port_id), endpoint);
                if Some(slot) == outer {
                    boundaries.push(endpoint);
                }
            }
        }

        let mut wire_ids: Vec<WireId> = source.wires.keys().copied().collect();
        wire_ids.sort_unstable();
        for wire in wire_ids {
            let source_wire = &source.wires[&wire];
            let from = endpoint(&endpoint_of, source_wire.from, wire)?;
            let to = endpoint(&endpoint_of, source_wire.to, wire)?;
            self.union(from, to);
        }
        self.stack.pop();
        Ok(boundaries)
    }

    fn allocate(&mut self, node: FlatNode, path: InstancePath) -> FlatNodeId {
        let id = self.next_node;
        self.next_node += 1;
        self.nodes.insert(id, node);
        self.instance_paths.insert(id, path);
        id
    }

    fn union(&mut self, a: FlatEndpoint, b: FlatEndpoint) {
        let (a, b) = (find(&self.parent, a), find(&self.parent, b));
        if a == b {
            return;
        }
        // 大根挂到小根下：类根即类内最小端点，net 归属不受连线顺序影响。
        if a < b {
            self.parent.insert(b, a);
        } else {
            self.parent.insert(a, b);
        }
    }

    /// 并查集收口成 `SignalId`：端点升序遍历，第一次见到的类根分配一个新 net。
    fn finish(self) -> FlatNetlist {
        let mut netlist = FlatNetlist {
            nodes: self.nodes,
            instance_paths: self.instance_paths,
            ..FlatNetlist::default()
        };
        let mut ids: Vec<FlatNodeId> = netlist.nodes.keys().copied().collect();
        ids.sort_unstable();
        let mut ports: Vec<(FlatEndpoint, Direction, u32)> = Vec::new();
        for id in ids {
            let node = &netlist.nodes[&id];
            for (index, port) in node.ports.iter().enumerate() {
                let Ok(slot) = u8::try_from(index) else {
                    continue;
                };
                ports.push((
                    FlatEndpoint {
                        node: id,
                        port: slot,
                    },
                    port.direction,
                    port.width,
                ));
            }
        }
        ports.sort_by_key(|(endpoint, _, _)| *endpoint);

        let mut roots: HashMap<FlatEndpoint, SignalId> = HashMap::new();
        let mut next_signal: SignalId = 0;
        for (endpoint, direction, width) in ports {
            let root = find(&self.parent, endpoint);
            let net = match roots.get(&root) {
                Some(net) => *net,
                None => {
                    let net = next_signal;
                    next_signal += 1;
                    roots.insert(root, net);
                    net
                }
            };
            netlist.ends.insert(endpoint, net);
            let signal = netlist.signals.entry(net).or_insert(Signal { width });
            signal.width = signal.width.max(width);
            match direction {
                Direction::Out => {
                    let drivers = netlist.drivers.entry(net).or_default();
                    if !drivers.contains(&endpoint.node) {
                        drivers.push(endpoint.node);
                    }
                }
                Direction::In => netlist.loads.entry(net).or_default().push(endpoint),
            }
        }
        netlist
    }
}

fn flat_node(node: &crate::Node, graph: &CircuitGraph) -> FlatNode {
    let ports = node
        .ports
        .iter()
        .filter_map(|port| graph.ports.get(port))
        .map(|port| FlatPort {
            name: port.name.clone(),
            width: port.width,
            kind: port.kind,
            direction: port.direction,
        })
        .collect();
    FlatNode {
        kind: node.kind,
        params: node.params.clone(),
        ports,
    }
}

/// 按实例路径把 `StimulusConfig` 填进网表。路径落不到节点、或条目类别与节点类型不符的一律不填：
/// `removed_instance_keys` 里的孤键就是这种（无匹配实例，由 app 在加载时诊断，不进网表）。
fn fill_stimulus(project: &Project, netlist: &mut FlatNetlist) {
    let kinds: HashMap<InstancePath, NodeKind> = netlist
        .instance_paths
        .iter()
        .filter_map(|(id, path)| netlist.nodes.get(id).map(|flat| (path.clone(), flat.kind)))
        .collect();
    let stimulus = &project.stimulus;
    fill(&mut netlist.stimulus, &kinds, &stimulus.clock, |config| {
        (
            NodeKind::Clock,
            NodeStimulus::Clock {
                period_cycles: config.period_cycles,
                primary: config.primary,
                running: config.running,
            },
        )
    });
    fill(&mut netlist.stimulus, &kinds, &stimulus.reset, |config| {
        (
            NodeKind::Reset,
            NodeStimulus::Reset {
                active_low: config.active_low,
                value: config.value,
            },
        )
    });
    fill(&mut netlist.stimulus, &kinds, &stimulus.enable, |config| {
        (
            NodeKind::Enable,
            NodeStimulus::Enable {
                value: config.value,
            },
        )
    });
    fill(&mut netlist.stimulus, &kinds, &stimulus.inputs, |value| {
        (NodeKind::Input, NodeStimulus::Input(value.clone()))
    });
}

/// `HashMap` 的迭代顺序不得进入结果，故先按路径排序（设计 §14.1 R-04）。
fn fill<T>(
    into: &mut HashMap<InstancePath, NodeStimulus>,
    kinds: &HashMap<InstancePath, NodeKind>,
    table: &HashMap<InstancePath, T>,
    build: impl Fn(&T) -> (NodeKind, NodeStimulus),
) {
    let mut keys: Vec<&InstancePath> = table.keys().collect();
    keys.sort_by_key(|path| path.to_string());
    for path in keys {
        let Some(&expected) = kinds.get(path) else {
            continue;
        };
        let (kind, value) = build(&table[path]);
        if kind == expected {
            into.insert(path.clone(), value);
        }
    }
}

fn endpoint(
    endpoint_of: &HashMap<(NodeId, PortId), FlatEndpoint>,
    at: (NodeId, PortId),
    wire: WireId,
) -> Result<FlatEndpoint, LowerError> {
    endpoint_of.get(&at).copied().ok_or_else(|| {
        LowerError::InvalidGraph(Diagnostic::error(
            DiagCode::Other,
            format!(
                "wire {wire} uses port {} of node {}, which the node does not own",
                at.1, at.0
            ),
        ))
    })
}

fn find(parent: &HashMap<FlatEndpoint, FlatEndpoint>, endpoint: FlatEndpoint) -> FlatEndpoint {
    let mut current = endpoint;
    while let Some(next) = parent.get(&current) {
        current = *next;
    }
    current
}

fn child(path: &InstancePath, name: &str) -> InstancePath {
    let mut segments = path.0.clone();
    segments.push(name.to_owned());
    InstancePath(segments)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diag::Severity;
    use crate::graph::{Edge, ResetKind};
    use crate::graph::{Node, Port, SubmoduleRef, Wire};
    use crate::logic::{Logic4, LogicVec};
    use crate::stimulus::{ClockStimulus, EnableStimulus, StimulusConfig};
    use smallvec::SmallVec;
    use Logic4::{One, Zero};

    struct Builder {
        g: CircuitGraph,
    }

    impl Builder {
        fn new(id: GraphId, name: &str) -> Self {
            Self {
                g: CircuitGraph::new(id, name),
            }
        }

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

        fn port(&mut self, node: NodeId, dir: Direction, width: u32, kind: PortKind) -> PortId {
            let id = self.g.next_port_id;
            self.g.next_port_id += 1;
            self.g.ports.insert(
                id,
                Port {
                    node,
                    name: format!("{kind:?}.{dir:?}"),
                    direction: dir,
                    width,
                    kind,
                },
            );
            self.g.nodes.get_mut(&node).unwrap().ports.push(id);
            id
        }

        fn wire(&mut self, from: (NodeId, PortId), to: (NodeId, PortId), width: u32) {
            let id = self.g.next_wire_id;
            self.g.next_wire_id += 1;
            self.g.wires.insert(id, Wire { from, to, width });
        }

        fn done(mut self) -> CircuitGraph {
            self.g.rebuild_name_index();
            self.g
        }
    }

    fn boundary(kind: PortKind) -> PrimitiveParams {
        PrimitiveParams::Boundary { port_kind: kind }
    }

    fn value(bits: &[Logic4]) -> PrimitiveParams {
        PrimitiveParams::Const(LogicVec::from_slice(bits))
    }

    fn vec_(bits: &[Logic4]) -> LogicVec {
        LogicVec::from_slice(bits)
    }

    /// 叶子子图：`a`(边界 4 位) + `one`(Const) → `sum`(Add) → `y`(边界 4 位)。
    fn leaf() -> CircuitGraph {
        let mut b = Builder::new(1, "leaf");
        let a = b.node(NodeKind::Input, "a", boundary(PortKind::Data));
        let one = b.node(NodeKind::Const, "one", value(&[One, Zero, Zero, Zero]));
        let sum = b.node(NodeKind::Add, "sum", PrimitiveParams::None);
        let y = b.node(NodeKind::Output, "y", boundary(PortKind::Data));
        let a_out = b.port(a, Direction::Out, 4, PortKind::Data);
        let one_out = b.port(one, Direction::Out, 4, PortKind::Data);
        let s0 = b.port(sum, Direction::In, 4, PortKind::Data);
        let s1 = b.port(sum, Direction::In, 4, PortKind::Data);
        let s_out = b.port(sum, Direction::Out, 4, PortKind::Data);
        let y_in = b.port(y, Direction::In, 4, PortKind::Data);
        b.wire((a, a_out), (sum, s0), 4);
        b.wire((one, one_out), (sum, s1), 4);
        b.wire((sum, s_out), (y, y_in), 4);
        b.done()
    }

    /// 顶层：`four`(Const 4 位) → `u0`(实例化 leaf) → `q`(输出边界)，另有两个未接线的源节点
    /// `clk`(Clock) 与 `sw`(顶层输入边界)，供激励回填与类型不符的用例使用。
    ///
    /// `u0` 的端口顺序即子图边界节点按 `NodeId` 升序：`[a 输入, y 输出]`。
    fn top(leaf: GraphId) -> CircuitGraph {
        let mut b = Builder::new(0, "top");
        let four = b.node(NodeKind::Const, "four", value(&[Zero, One, Zero, Zero]));
        let clk = b.node(NodeKind::Clock, "clk", PrimitiveParams::None);
        let sw = b.node(NodeKind::Input, "sw", boundary(PortKind::Data));
        let u0 = b.node(
            NodeKind::Submodule(SubmoduleRef { graph: leaf }),
            "u0",
            PrimitiveParams::None,
        );
        let q = b.node(NodeKind::Output, "q", boundary(PortKind::Data));
        let four_out = b.port(four, Direction::Out, 4, PortKind::Data);
        let _ = b.port(clk, Direction::Out, 1, PortKind::Clock);
        let _ = b.port(sw, Direction::Out, 4, PortKind::Data);
        let u_in = b.port(u0, Direction::In, 4, PortKind::Data);
        let u_out = b.port(u0, Direction::Out, 4, PortKind::Data);
        let q_in = b.port(q, Direction::In, 4, PortKind::Data);
        b.wire((four, four_out), (u0, u_in), 4);
        b.wire((u0, u_out), (q, q_in), 4);
        b.done()
    }

    fn project_with(graphs: [(GraphId, CircuitGraph); 2], stimulus: StimulusConfig) -> Project {
        Project {
            graphs: HashMap::from(graphs),
            root: 0,
            stimulus,
            version: Project::current_version(),
            next_graph_id: 2,
        }
    }

    fn project() -> Project {
        project_with([(0, top(1)), (1, leaf())], StimulusConfig::default())
    }

    fn path_of(netlist: &FlatNetlist, node: FlatNodeId) -> &InstancePath {
        &netlist.instance_paths[&node]
    }

    fn by_path(netlist: &FlatNetlist, segments: &[&str]) -> FlatNodeId {
        let want = InstancePath(segments.iter().map(|s| (*s).to_owned()).collect());
        *netlist
            .instance_paths
            .iter()
            .find(|(_, path)| **path == want)
            .map(|(id, _)| id)
            .unwrap_or_else(|| panic!("no instance at {want}"))
    }

    fn net_of(netlist: &FlatNetlist, node: FlatNodeId, port: usize) -> SignalId {
        netlist.ends[&FlatEndpoint {
            node,
            port: port as u8,
        }]
    }

    #[test]
    fn two_level_nesting_keeps_paths_and_merges_boundary_nets() {
        let netlist = lower_to_flat(&project(), 0).unwrap();

        // 顶层 4 个节点 + 子图 4 个节点；Submodule 本身不进网表。
        assert_eq!(netlist.nodes.len(), 8, "Submodule 节点本身不进网表");
        assert_eq!(
            netlist
                .nodes
                .values()
                .filter(|f| f.kind == NodeKind::Input)
                .count(),
            2,
            "顶层 sw 与子图边界 a"
        );
        assert_eq!(
            path_of(&netlist, by_path(&netlist, &["four"])).to_string(),
            "[four]"
        );
        assert_eq!(
            path_of(&netlist, by_path(&netlist, &["u0", "a"])).to_string(),
            "[u0/a]"
        );
        assert_eq!(
            path_of(&netlist, by_path(&netlist, &["u0", "sum"])).to_string(),
            "[u0/sum]"
        );

        // 父图连线与子图 a 的输出端口是同一段电气连接。
        let four = by_path(&netlist, &["four"]);
        let a = by_path(&netlist, &["u0", "a"]);
        let sum = by_path(&netlist, &["u0", "sum"]);
        let driven = net_of(&netlist, four, 0);
        assert_eq!(driven, net_of(&netlist, a, 0));
        assert_eq!(driven, net_of(&netlist, sum, 0));

        // 连上的纯边界不升格成驱动源，否则每条连线都是自冲突。
        assert_eq!(netlist.drivers[&driven], vec![four]);

        // 子图求值链完整：one → sum.in1，sum.out → 父图 q.in。
        assert_eq!(
            netlist.drivers[&net_of(&netlist, by_path(&netlist, &["u0", "one"]), 0)],
            vec![by_path(&netlist, &["u0", "one"])]
        );
        let q = by_path(&netlist, &["q"]);
        let y_net = net_of(&netlist, q, 0);
        assert_eq!(netlist.drivers[&y_net], vec![sum]);
        assert_eq!(netlist.loads[&y_net].len(), 2, "y 的输入端与 q 的输入端");
    }

    #[test]
    fn a_parent_wire_onto_a_child_output_net_is_a_two_driver_net() {
        let mut b = Builder::new(0, "top");
        let four = b.node(NodeKind::Const, "four", value(&[Zero, One, Zero, Zero]));
        let pad = b.node(NodeKind::Const, "pad", value(&[Zero]));
        let u0 = b.node(
            NodeKind::Submodule(SubmoduleRef { graph: 1 }),
            "u0",
            PrimitiveParams::None,
        );
        let four_out = b.port(four, Direction::Out, 4, PortKind::Data);
        let pad_out = b.port(pad, Direction::Out, 4, PortKind::Data);
        let u_in = b.port(u0, Direction::In, 4, PortKind::Data);
        let u_out = b.port(u0, Direction::Out, 4, PortKind::Data);
        b.wire((four, four_out), (u0, u_in), 4);
        b.wire((pad, pad_out), (u0, u_out), 4);
        let project = project_with([(0, b.done()), (1, leaf())], StimulusConfig::default());

        let netlist = lower_to_flat(&project, 0).unwrap();
        let sum = by_path(&netlist, &["u0", "sum"]);
        let pad = by_path(&netlist, &["pad"]);
        let drivers = &netlist.drivers[&net_of(&netlist, sum, 2)];
        assert_eq!(
            drivers.len(),
            2,
            "父图 pad 直接接进子图输出边界才算得出多驱动：{drivers:?}"
        );
        assert!(drivers.contains(&sum) && drivers.contains(&pad));
    }

    /// 子图：`clk`(Clock 边界) + `d`(Data 边界) → `ff`(DFF) → `q`(Data 边界)。
    /// 边界按 `NodeId` 升序，即父图 `u0` 的端口顺序 `[clk, d, q]`。
    fn clkuser() -> CircuitGraph {
        let mut b = Builder::new(1, "clkuser");
        let clk = b.node(NodeKind::Input, "clk", boundary(PortKind::Clock));
        let d = b.node(NodeKind::Input, "d", boundary(PortKind::Data));
        let q = b.node(NodeKind::Output, "q", boundary(PortKind::Data));
        let ff = b.node(
            NodeKind::Dff,
            "ff",
            PrimitiveParams::Dff {
                edge: Edge::Posedge,
                reset: ResetKind::None,
                enable: false,
                init: vec_(&[Zero]),
                reset_value: None,
            },
        );
        let clk_out = b.port(clk, Direction::Out, 1, PortKind::Clock);
        let d_out = b.port(d, Direction::Out, 1, PortKind::Data);
        let q_in = b.port(q, Direction::In, 1, PortKind::Data);
        let ff_d = b.port(ff, Direction::In, 1, PortKind::Data);
        let ff_clk = b.port(ff, Direction::In, 1, PortKind::Clock);
        let ff_q = b.port(ff, Direction::Out, 1, PortKind::Data);
        b.wire((clk, clk_out), (ff, ff_clk), 1);
        b.wire((d, d_out), (ff, ff_d), 1);
        b.wire((ff, ff_q), (q, q_in), 1);
        b.done()
    }

    /// 顶层实例化 `clkuser`；`connect` 决定是否给时钟边界连线。
    fn user_top(connect: bool) -> CircuitGraph {
        let mut b = Builder::new(0, "top");
        let src = b.node(NodeKind::Clock, "clk_src", PrimitiveParams::None);
        let hi = b.node(NodeKind::Const, "hi", value(&[One]));
        let u0 = b.node(
            NodeKind::Submodule(SubmoduleRef { graph: 1 }),
            "u0",
            PrimitiveParams::None,
        );
        let src_out = b.port(src, Direction::Out, 1, PortKind::Clock);
        let hi_out = b.port(hi, Direction::Out, 1, PortKind::Data);
        let u_clk = b.port(u0, Direction::In, 1, PortKind::Clock);
        let u_d = b.port(u0, Direction::In, 1, PortKind::Data);
        let _ = b.port(u0, Direction::Out, 1, PortKind::Data);
        b.wire((hi, hi_out), (u0, u_d), 1);
        if connect {
            b.wire((src, src_out), (u0, u_clk), 1);
        }
        b.done()
    }

    fn user_project(connect: bool) -> Project {
        project_with(
            [(0, user_top(connect)), (1, clkuser())],
            StimulusConfig::default(),
        )
    }

    #[test]
    fn an_unconnected_clock_boundary_lowers_and_warns() {
        let netlist = lower_to_flat(&user_project(false), 0).unwrap();
        let warnings = clock_boundary_warnings(&netlist);
        assert_eq!(warnings.len(), 1);
        assert_eq!(warnings[0].code, DiagCode::ClockBoundaryUnconnected);
        assert_eq!(warnings[0].severity, Severity::Warning);
        assert_eq!(
            warnings[0].path,
            Some(InstancePath(vec!["u0".into(), "clk".into()]))
        );

        // 未连线的时钟边界 net 无驱动：sim 层按 clk 恒 Z、DFF 保持处理。
        let clk = by_path(&netlist, &["u0", "clk"]);
        assert!(
            netlist
                .drivers
                .get(&net_of(&netlist, clk, 0))
                .is_none_or(|drivers| drivers.is_empty()),
            "时钟边界未连接时不得有驱动源"
        );
    }

    #[test]
    fn a_wired_clock_boundary_lowers_without_warnings() {
        let netlist = lower_to_flat(&user_project(true), 0).unwrap();
        assert!(clock_boundary_warnings(&netlist).is_empty());

        // 驱动源是父图时钟源，不是边界自己：并查集把两个端点合成同一段 net。
        let clk = by_path(&netlist, &["u0", "clk"]);
        let drivers = &netlist.drivers[&net_of(&netlist, clk, 0)];
        assert_eq!(
            drivers,
            &vec![by_path(&netlist, &["clk_src"])],
            "连上的时钟边界不升格成驱动源"
        );
    }

    #[test]
    fn a_hierarchy_cycle_is_rejected_without_a_partial_netlist() {
        let mut a = Builder::new(0, "a");
        let u = a.node(
            NodeKind::Submodule(SubmoduleRef { graph: 1 }),
            "u",
            PrimitiveParams::None,
        );
        let _ = a.port(u, Direction::In, 1, PortKind::Data);
        let mut b = Builder::new(1, "b");
        let back = b.node(
            NodeKind::Submodule(SubmoduleRef { graph: 0 }),
            "back",
            PrimitiveParams::None,
        );
        let _ = b.port(back, Direction::In, 1, PortKind::Data);
        let project = project_with([(0, a.done()), (1, b.done())], StimulusConfig::default());

        assert_eq!(
            lower_to_flat(&project, 0).unwrap_err(),
            LowerError::CycleDetected(vec![0, 1, 0])
        );
    }

    #[test]
    fn a_self_instantiating_graph_is_a_cycle() {
        let mut b = Builder::new(0, "top");
        let me = b.node(
            NodeKind::Submodule(SubmoduleRef { graph: 0 }),
            "me",
            PrimitiveParams::None,
        );
        let _ = b.port(me, Direction::In, 1, PortKind::Data);
        let project = Project {
            graphs: HashMap::from([(0, b.done())]),
            root: 0,
            stimulus: StimulusConfig::default(),
            version: Project::current_version(),
            next_graph_id: 1,
        };
        assert_eq!(
            lower_to_flat(&project, 0).unwrap_err(),
            LowerError::CycleDetected(vec![0, 0])
        );
    }

    #[test]
    fn an_unknown_root_is_rejected() {
        let mut b = Builder::new(0, "top");
        let c = b.node(NodeKind::Const, "c", value(&[One]));
        let _ = b.port(c, Direction::Out, 1, PortKind::Data);
        let project = Project {
            graphs: HashMap::from([(0, b.done())]),
            root: 0,
            stimulus: StimulusConfig::default(),
            version: Project::current_version(),
            next_graph_id: 1,
        };
        assert_eq!(
            lower_to_flat(&project, 7).unwrap_err(),
            LowerError::UnknownGraph(7)
        );
    }

    #[test]
    fn stimulus_is_indexed_by_instance_path() {
        let project = project_with(
            [(0, top(1)), (1, leaf())],
            StimulusConfig {
                clock: HashMap::from([(
                    InstancePath::root("clk"),
                    ClockStimulus {
                        period_cycles: 2,
                        primary: true,
                        running: true,
                    },
                )]),
                inputs: HashMap::from([(
                    InstancePath(vec!["u0".into(), "a".into()]),
                    vec_(&[One, One, Zero, Zero]),
                )]),
                ..StimulusConfig::default()
            },
        );
        let netlist = lower_to_flat(&project, 0).unwrap();

        assert_eq!(
            netlist.stimulus[&InstancePath(vec!["u0".into(), "a".into()])],
            NodeStimulus::Input(vec_(&[One, One, Zero, Zero]))
        );
        assert!(netlist.has_primary_clock());

        // 面板给过值的边界升格成驱动源，父图连线于是构成多驱动。
        let a = by_path(&netlist, &["u0", "a"]);
        let four = by_path(&netlist, &["four"]);
        assert_eq!(
            netlist.drivers[&net_of(&netlist, a, 0)],
            vec![four, a],
            "有激励的边界保留驱动身份"
        );
    }

    #[test]
    fn entries_that_do_not_match_a_node_are_not_filled() {
        let project = project_with(
            [(0, top(1)), (1, leaf())],
            StimulusConfig {
                inputs: HashMap::from([
                    (InstancePath::root("sw"), vec_(&[One, Zero, One, One])),
                    (InstancePath::root("clk"), vec_(&[One])),
                    (InstancePath::root("ghost"), vec_(&[Zero])),
                    (InstancePath(vec!["u0".into(), "gone".into()]), vec_(&[One])),
                ]),
                enable: HashMap::from([(
                    InstancePath::root("four"),
                    EnableStimulus { value: One },
                )]),
                removed_instance_keys: vec![
                    crate::stimulus::RemovedInstanceKey {
                        path: InstancePath::root("ghost"),
                        graph: 1,
                    },
                    crate::stimulus::RemovedInstanceKey {
                        path: InstancePath(vec!["u0".into(), "gone".into()]),
                        graph: 1,
                    },
                ],
                ..StimulusConfig::default()
            },
        );
        let netlist = lower_to_flat(&project, 0).unwrap();

        assert_eq!(
            netlist.stimulus[&InstancePath::root("sw")],
            NodeStimulus::Input(vec_(&[One, Zero, One, One]))
        );
        assert_eq!(
            netlist.stimulus.len(),
            1,
            "孤键与类型不符的条目都不进网表：{:?}",
            netlist.stimulus
        );
    }

    #[test]
    fn lowering_is_deterministic_and_ids_are_dense() {
        let once = lower_to_flat(&project(), 0).unwrap();
        let twice = lower_to_flat(&project(), 0).unwrap();
        assert_eq!(once, twice);

        let mut ids: Vec<FlatNodeId> = once.nodes.keys().copied().collect();
        ids.sort_unstable();
        assert_eq!(ids, (0..ids.len() as u32).collect::<Vec<_>>());
        let mut nets: Vec<SignalId> = once.signals.keys().copied().collect();
        nets.sort_unstable();
        assert_eq!(nets, (0..nets.len() as u32).collect::<Vec<_>>());
        assert!(
            once.ends.values().all(|net| once.signals.contains_key(net)),
            "每个端点的 net 都有位宽登记"
        );
        assert!(
            once.loads
                .values()
                .all(|loads| loads.iter().all(|e| once.ends.contains_key(e))),
            "loads 里的端点都在正查表里"
        );
    }

    #[test]
    fn a_wire_onto_an_unowned_port_is_an_invalid_graph() {
        let mut b = Builder::new(0, "top");
        let c = b.node(NodeKind::Const, "c", value(&[One]));
        let out = b.port(c, Direction::Out, 1, PortKind::Data);
        let other = b.node(NodeKind::Const, "d", value(&[Zero]));
        let _ = b.port(other, Direction::Out, 1, PortKind::Data);
        b.g.wires.insert(
            0,
            Wire {
                from: (c, out),
                to: (other, out),
                width: 1,
            },
        );
        b.g.next_wire_id = 1;
        let project = Project {
            graphs: HashMap::from([(0, b.done())]),
            root: 0,
            stimulus: StimulusConfig::default(),
            version: Project::current_version(),
            next_graph_id: 1,
        };
        let err = lower_to_flat(&project, 0).unwrap_err();
        let LowerError::InvalidGraph(diag) = err else {
            panic!("期望 InvalidGraph，得到 {err:?}");
        };
        assert_eq!(diag.code, DiagCode::Other);
        assert!(diag.message.contains("does not own"), "{}", diag.message);
    }
}
