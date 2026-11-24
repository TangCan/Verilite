use std::collections::{BTreeMap, HashMap, HashSet};

use verilite_core::{
    Direction, GraphId, InstancePath, Logic4, LogicVec, NodeId, NodeKind, PrimitiveParams, Project,
    ResizeMode,
};

use crate::naming::{module_ports, ModulePort};

#[derive(Debug, thiserror::Error)]
pub enum EmitError {
    #[error("unknown graph {0}")]
    UnknownGraph(GraphId),
    #[error("invalid params at node {node}: {reason}")]
    ParamInvalid { node: NodeId, reason: String },
    #[error("Enable boundary is unsupported at {path:?}")]
    EnableBoundaryUnsupported { path: InstancePath },
    #[error("Lut table contains X at node {node}")]
    LutXTableUnsupported { node: NodeId },
}

pub fn emit(project: &Project, graph: GraphId) -> Result<String, EmitError> {
    let mut graphs = Vec::new();
    collect_graphs(project, graph, &mut Vec::new(), &mut graphs)?;
    let mut modules = Vec::new();
    for id in graphs {
        modules.push(Emitter::new(project, id)?.render());
    }
    Ok(modules.join("\n"))
}

fn collect_graphs(
    project: &Project,
    graph: GraphId,
    stack: &mut Vec<GraphId>,
    output: &mut Vec<GraphId>,
) -> Result<(), EmitError> {
    let g = project
        .graphs
        .get(&graph)
        .ok_or(EmitError::UnknownGraph(graph))?;
    if stack.contains(&graph) {
        return Err(EmitError::ParamInvalid {
            node: 0,
            reason: "recursive Submodule graph reference".into(),
        });
    }
    stack.push(graph);
    let mut ids: Vec<_> = g.nodes.keys().copied().collect();
    ids.sort_unstable();
    for id in ids {
        if let NodeKind::Submodule(reference) = g.nodes[&id].kind {
            collect_graphs(project, reference.graph, stack, output)?;
        }
    }
    stack.pop();
    if !output.contains(&graph) {
        output.push(graph);
    }
    Ok(())
}

struct Emitter<'a> {
    project: &'a Project,
    graph: &'a verilite_core::CircuitGraph,
    ports: Vec<ModulePort>,
    signals: HashMap<(NodeId, u64), String>,
    declarations: BTreeMap<String, u32>,
    body: Vec<String>,
}

impl<'a> Emitter<'a> {
    fn new(project: &'a Project, graph: GraphId) -> Result<Self, EmitError> {
        let g = project
            .graphs
            .get(&graph)
            .ok_or(EmitError::UnknownGraph(graph))?;
        let ports = module_ports(project, graph)?;
        let mut signals = HashMap::new();
        let mut used_names = HashSet::new();
        for p in &ports {
            signals.insert((p.node, p.port), p.name.clone());
            used_names.insert(p.name.clone());
        }

        let mut declarations = BTreeMap::new();
        let mut ids: Vec<_> = g.nodes.keys().copied().collect();
        ids.sort_unstable();
        for id in &ids {
            let node = &g.nodes[id];
            for (slot, port) in node.ports.iter().copied().enumerate() {
                if signals.contains_key(&(*id, port)) {
                    continue;
                }
                let p = g.ports.get(&port).ok_or(EmitError::ParamInvalid {
                    node: *id,
                    reason: format!("missing port {port}"),
                })?;
                let name = fresh_name(format!("verilite_n{id}_p{slot}"), &mut used_names);
                signals.insert((*id, port), name.clone());
                declarations.insert(name, p.width);
            }
        }

        let mut emitter = Self {
            project,
            graph: g,
            ports,
            signals,
            declarations,
            body: Vec::new(),
        };
        for id in ids {
            emitter.map_node(id)?;
        }
        let mut wire_ids: Vec<_> = g.wires.keys().copied().collect();
        wire_ids.sort_unstable();
        for wid in wire_ids {
            emitter.map_wire(wid)?;
        }
        Ok(emitter)
    }

    fn render(self) -> String {
        let mut lines = vec![format!("module {}(", self.graph.name)];
        for (i, p) in self.ports.iter().enumerate() {
            let comma = if i + 1 == self.ports.len() { "" } else { "," };
            lines.push(format!(
                "    {} [{}:0] {}{comma}",
                direction(p.direction),
                p.width.saturating_sub(1),
                p.name
            ));
        }
        lines.push(");".into());
        for (name, width) in self.declarations {
            lines.push(format!("  wire [{}:0] {name};", width_minus_one(width)));
        }
        lines.extend(self.body.into_iter().map(|line| format!("  {line}")));
        lines.push("endmodule".into());
        lines.join("\n") + "\n"
    }

    fn map_node(&mut self, id: NodeId) -> Result<(), EmitError> {
        let node = &self.graph.nodes[&id];
        if let NodeKind::Submodule(reference) = node.kind {
            return self.map_submodule(id, reference.graph);
        }
        let Some((out_port, out)) = self.node_port(id, Direction::Out) else {
            return Ok(());
        };
        let target = self.signal(id, out_port)?;
        let expression = match node.kind {
            NodeKind::Input
            | NodeKind::Output
            | NodeKind::Clock
            | NodeKind::Reset
            | NodeKind::Enable => return Ok(()),
            NodeKind::Const => {
                let PrimitiveParams::Const(value) = &node.params else {
                    return Err(invalid(id, "Const params must contain a LogicVec"));
                };
                literal(value)
            }
            NodeKind::Add => format!("{} + {}", self.input(id, 0)?, self.input(id, 1)?),
            NodeKind::Sub => format!("{} - {}", self.input(id, 0)?, self.input(id, 1)?),
            NodeKind::Mul => format!("{} * {}", self.input(id, 0)?, self.input(id, 1)?),
            NodeKind::And => format!("{} & {}", self.input(id, 0)?, self.input(id, 1)?),
            NodeKind::Or => format!("{} | {}", self.input(id, 0)?, self.input(id, 1)?),
            NodeKind::Xor => format!("{} ^ {}", self.input(id, 0)?, self.input(id, 1)?),
            NodeKind::Not => format!("~{}", self.input(id, 0)?),
            NodeKind::LogicNot => format!("!{}", self.input(id, 0)?),
            NodeKind::Shl => format!("{} << {}", self.input(id, 0)?, self.input(id, 1)?),
            NodeKind::Shr => format!("{} >> {}", self.input(id, 0)?, self.input(id, 1)?),
            NodeKind::Eq => format!("{} == {}", self.input(id, 0)?, self.input(id, 1)?),
            NodeKind::Neq => format!("{} != {}", self.input(id, 0)?, self.input(id, 1)?),
            NodeKind::Lt => format!("{} < {}", self.input(id, 0)?, self.input(id, 1)?),
            NodeKind::Le => format!("{} <= {}", self.input(id, 0)?, self.input(id, 1)?),
            NodeKind::Gt => format!("{} > {}", self.input(id, 0)?, self.input(id, 1)?),
            NodeKind::Ge => format!("{} >= {}", self.input(id, 0)?, self.input(id, 1)?),
            NodeKind::Mux => format!(
                "{} ? {} : {}",
                self.input(id, 2)?,
                self.input(id, 1)?,
                self.input(id, 0)?
            ),
            NodeKind::Slice => {
                let PrimitiveParams::Slice { msb, lsb } = node.params else {
                    return Err(invalid(id, "Slice params must contain msb/lsb"));
                };
                if lsb > msb {
                    return Err(invalid(id, "Slice lsb must not exceed msb"));
                }
                let input = self.input(id, 0)?;
                if msb == lsb {
                    format!("{input}[{msb}]")
                } else {
                    format!("{input}[{msb}:{lsb}]")
                }
            }
            NodeKind::Concat => {
                let PrimitiveParams::Concat { widths } = &node.params else {
                    return Err(invalid(id, "Concat params must contain widths"));
                };
                let mut terms = Vec::new();
                for i in 0..widths.len() {
                    terms.push(self.input(id, i as u8)?);
                }
                format!("{{{}}}", terms.join(", "))
            }
            NodeKind::Resize => {
                let PrimitiveParams::Resize {
                    target_width,
                    mode: ResizeMode::ZeroExtend | ResizeMode::Truncate,
                } = node.params
                else {
                    return Err(invalid(id, "Resize must use ZeroExtend or Truncate"));
                };
                if out.width != target_width {
                    return Err(invalid(
                        id,
                        "Resize output width does not match target_width",
                    ));
                }
                self.input(id, 0)?
            }
            _ => {
                return Err(invalid(
                    id,
                    &format!("NodeKind {:?} export is not implemented", node.kind),
                ));
            }
        };
        self.body.push(format!(
            "assign {target} [{}:0] = {expression};",
            width_minus_one(out.width)
        ));
        Ok(())
    }

    fn map_submodule(&mut self, id: NodeId, child: GraphId) -> Result<(), EmitError> {
        let node = &self.graph.nodes[&id];
        let child_graph = self
            .project
            .graphs
            .get(&child)
            .ok_or(EmitError::UnknownGraph(child))?;
        if !verilite_core::is_legal_identifier(&node.name)
            || !verilite_core::is_legal_identifier(&child_graph.name)
        {
            return Err(invalid(
                id,
                "Submodule and child graph names must be legal identifiers",
            ));
        }
        let mut connections = Vec::new();
        for port in &node.ports {
            let p = self
                .graph
                .ports
                .get(port)
                .ok_or_else(|| invalid(id, &format!("missing Submodule port {port}")))?;
            connections.push(format!(".{}({})", p.name, self.signal(id, *port)?));
        }
        self.body.push(format!(
            "{} {} ({});",
            child_graph.name,
            node.name,
            connections.join(", ")
        ));
        Ok(())
    }

    fn map_wire(&mut self, id: u64) -> Result<(), EmitError> {
        let wire = self.graph.wires.get(&id).ok_or(EmitError::ParamInvalid {
            node: 0,
            reason: format!("missing wire {id}"),
        })?;
        let from = self.signal(wire.from.0, wire.from.1)?;
        let to = self.signal(wire.to.0, wire.to.1)?;
        self.body.push(format!(
            "assign {to} [{}:0] = {from};",
            width_minus_one(wire.width)
        ));
        Ok(())
    }

    fn node_port(&self, id: NodeId, direction: Direction) -> Option<(u64, &verilite_core::Port)> {
        self.graph.nodes[&id].ports.iter().find_map(|port| {
            let p = self.graph.ports.get(port)?;
            (p.direction == direction).then_some((*port, p))
        })
    }

    fn input(&self, id: NodeId, index: u8) -> Result<String, EmitError> {
        let node = &self.graph.nodes[&id];
        let port = node
            .ports
            .iter()
            .copied()
            .filter(|port| self.graph.ports[port].direction == Direction::In)
            .nth(index as usize)
            .ok_or_else(|| invalid(id, &format!("missing input slot {index}")))?;
        self.signal(id, port)
    }

    fn signal(&self, node: NodeId, port: u64) -> Result<String, EmitError> {
        self.signals
            .get(&(node, port))
            .cloned()
            .ok_or_else(|| invalid(node, &format!("missing signal for port {port}")))
    }
}

fn fresh_name(base: String, used: &mut HashSet<String>) -> String {
    let mut name = base.clone();
    let mut suffix = 1u32;
    while !used.insert(name.clone()) {
        name = format!("{base}_{suffix}");
        suffix += 1;
    }
    name
}

fn invalid(node: NodeId, reason: &str) -> EmitError {
    EmitError::ParamInvalid {
        node,
        reason: reason.into(),
    }
}

fn direction(direction: Direction) -> &'static str {
    match direction {
        Direction::In => "input",
        Direction::Out => "output",
    }
}

fn width_minus_one(width: u32) -> u32 {
    width.saturating_sub(1)
}

fn literal(value: &LogicVec) -> String {
    let bits: String = value
        .bits
        .iter()
        .rev()
        .map(|bit| match bit {
            Logic4::Zero => '0',
            Logic4::One => '1',
            Logic4::X => 'x',
            Logic4::Z => 'z',
        })
        .collect();
    format!("{}'b{bits}", value.width)
}

#[cfg(test)]
mod tests {
    use super::*;
    use verilite_core::{port_specs, CircuitGraph, Node, Port, PortKind, SmallVec, Wire};

    struct Builder {
        project: Project,
    }

    impl Builder {
        fn new() -> Self {
            let mut project = Project::default();
            project
                .graphs
                .insert(0, CircuitGraph::new(0, "pass_through"));
            Self { project }
        }

        fn node(
            &mut self,
            kind: NodeKind,
            name: &str,
            params: PrimitiveParams,
            width: u32,
        ) -> NodeId {
            self.node_in(0, kind, name, params, |specs| {
                for spec in specs {
                    spec.width = width;
                }
            })
        }

        fn shaped_node(&mut self, kind: NodeKind, name: &str, params: PrimitiveParams) -> NodeId {
            self.node_in(0, kind, name, params, |_| {})
        }

        fn node_in(
            &mut self,
            graph: GraphId,
            kind: NodeKind,
            name: &str,
            params: PrimitiveParams,
            adjust_widths: impl FnOnce(&mut Vec<verilite_core::PortSpec>),
        ) -> NodeId {
            let graphs = self.project.graphs.clone();
            let mut specs = port_specs(&graphs, kind, &params);
            adjust_widths(&mut specs);
            let g = self.project.graphs.get_mut(&graph).unwrap();
            let id = g.next_node_id;
            g.next_node_id += 1;
            let mut node = Node {
                kind,
                name: name.into(),
                ports: SmallVec::new(),
                params,
            };
            for spec in specs {
                let pid = g.next_port_id;
                g.next_port_id += 1;
                g.ports.insert(
                    pid,
                    Port {
                        node: id,
                        name: spec.name,
                        direction: spec.direction,
                        width: spec.width,
                        kind: spec.kind,
                    },
                );
                node.ports.push(pid);
            }
            g.nodes.insert(id, node);
            g.rebuild_name_index();
            id
        }

        fn connect(&mut self, from: NodeId, to: NodeId) {
            let g = self.project.graphs.get_mut(&0).unwrap();
            let fp = port(g, from, Direction::Out);
            let tp = port(g, to, Direction::In);
            let width = g.ports[&fp].width;
            let id = g.next_wire_id;
            g.next_wire_id += 1;
            g.wires.insert(
                id,
                Wire {
                    from: (from, fp),
                    to: (to, tp),
                    width,
                },
            );
        }

        fn boundary(&mut self, kind: NodeKind, name: &str, width: u32) -> NodeId {
            self.boundary_in(0, kind, name, PortKind::Data, width)
        }

        fn boundary_in(
            &mut self,
            graph: GraphId,
            kind: NodeKind,
            name: &str,
            port_kind: PortKind,
            width: u32,
        ) -> NodeId {
            self.node_in(
                graph,
                kind,
                name,
                PrimitiveParams::Boundary { port_kind },
                |specs| specs[0].width = width,
            )
        }

        fn add_graph(&mut self, id: GraphId, name: &str) {
            self.project.graphs.insert(id, CircuitGraph::new(id, name));
            self.project.next_graph_id = self.project.next_graph_id.max(id + 1);
        }
    }

    fn port(g: &CircuitGraph, node: NodeId, direction: Direction) -> u64 {
        g.nodes[&node]
            .ports
            .iter()
            .copied()
            .find(|port| g.ports[port].direction == direction)
            .unwrap()
    }

    #[test]
    fn unknown_graph_is_rejected() {
        let project = Project::default();
        assert!(matches!(emit(&project, 9), Err(EmitError::UnknownGraph(9))));
    }

    #[test]
    fn pass_through_is_deterministic_and_uses_declared_port_names() {
        let mut b = Builder::new();
        let a = b.boundary(NodeKind::Input, "a", 4);
        let z = b.boundary(NodeKind::Output, "z", 4);
        b.connect(a, z);
        let first = emit(&b.project, 0).unwrap();
        assert_eq!(first, emit(&b.project, 0).unwrap());
        assert!(first.contains("input [3:0] a"));
        assert!(first.contains("output [3:0] z"));
        assert!(first.contains("assign z [3:0] = a;"));
        assert_eq!(first.lines().next(), Some("module pass_through("));
        assert!(first.ends_with("endmodule\n"));
    }

    #[test]
    fn map_order_does_not_depend_on_hash_map_iteration() {
        let mut b = Builder::new();
        let a = b.boundary(NodeKind::Input, "a", 1);
        let z = b.boundary(NodeKind::Output, "z", 1);
        b.connect(a, z);
        let expected = emit(&b.project, 0).unwrap();
        let mut other = b.project.clone();
        let g = other.graphs.get_mut(&0).unwrap();
        let nodes: Vec<_> = g.nodes.iter().map(|(id, n)| (*id, n.clone())).collect();
        g.nodes.clear();
        for (id, node) in nodes.into_iter().rev() {
            g.nodes.insert(id, node);
        }
        assert_eq!(emit(&other, 0).unwrap(), expected);
    }

    #[test]
    fn v1_half_adder_maps_without_node_merging() {
        let mut b = Builder::new();
        let a = b.boundary(NodeKind::Input, "a", 1);
        let bb = b.boundary(NodeKind::Input, "b", 1);
        let sum = b.boundary(NodeKind::Output, "sum", 1);
        let carry = b.boundary(NodeKind::Output, "carry", 1);
        let xor = b.node(NodeKind::Xor, "sum_gate", PrimitiveParams::None, 1);
        let and = b.node(NodeKind::And, "carry_gate", PrimitiveParams::None, 1);
        b.connect(a, xor);
        b.connect(bb, xor);
        b.connect(a, and);
        b.connect(bb, and);
        b.connect(xor, sum);
        b.connect(and, carry);
        let text = emit(&b.project, 0).unwrap();
        assert!(text.contains(" = verilite_n4_p0 ^ verilite_n4_p1;"));
        assert!(text.contains(" = verilite_n5_p0 & verilite_n5_p1;"));
        assert_eq!(text.matches("assign ").count(), 8);
    }

    #[test]
    fn root_source_names_and_order_follow_primary_clock() {
        let mut b = Builder::new();
        let c0 = b.node(NodeKind::Clock, "c0", PrimitiveParams::None, 1);
        let c1 = b.node(NodeKind::Clock, "c1", PrimitiveParams::None, 1);
        let r = b.node(NodeKind::Reset, "r", PrimitiveParams::None, 1);
        let a = b.boundary(NodeKind::Input, "a", 1);
        b.project.stimulus.clock.insert(
            InstancePath::root("c1"),
            verilite_core::ClockStimulus {
                period_cycles: 1,
                primary: true,
                running: true,
            },
        );
        let text = emit(&b.project, 0).unwrap();
        let header = text.split(");").next().unwrap();
        let names: Vec<_> = header
            .lines()
            .skip(1)
            .map(|line| {
                line.trim()
                    .trim_end_matches(',')
                    .split_whitespace()
                    .last()
                    .unwrap()
            })
            .collect();
        assert_eq!(names, ["clk", "clk_1", "rst", "a"]);
        assert_ne!(c0, c1);
        assert_ne!(a, r);
    }

    #[test]
    fn constant_preserves_all_four_logic_values() {
        let mut b = Builder::new();
        let value = LogicVec::from_slice(&[Logic4::Zero, Logic4::One, Logic4::X, Logic4::Z]);
        let c = b.shaped_node(NodeKind::Const, "c", PrimitiveParams::Const(value));
        let z = b.boundary(NodeKind::Output, "z", 4);
        b.connect(c, z);
        let text = emit(&b.project, 0).unwrap();
        assert!(text.contains("4'bzx10"));
    }

    #[test]
    fn input_and_output_boundaries_keep_bus_width_and_internal_direction() {
        let mut b = Builder::new();
        let a = b.boundary(NodeKind::Input, "data_in", 8);
        let z = b.boundary(NodeKind::Output, "data_out", 8);
        b.connect(a, z);
        let text = emit(&b.project, 0).unwrap();
        assert!(text.contains("input [7:0] data_in"));
        assert!(text.contains("output [7:0] data_out"));
        assert!(text.contains("assign data_out [7:0] = data_in;"));
        assert_eq!(text.matches("assign ").count(), 1);
    }

    #[test]
    fn child_boundaries_keep_port_kinds_widths_and_export_order() {
        let mut b = Builder::new();
        b.add_graph(1, "child");
        b.boundary_in(1, NodeKind::Input, "d_in", PortKind::Data, 8);
        b.boundary_in(1, NodeKind::Input, "en_b", PortKind::Enable, 1);
        b.boundary_in(1, NodeKind::Input, "rst_b", PortKind::Reset, 1);
        b.boundary_in(1, NodeKind::Output, "d_out", PortKind::Data, 4);
        b.boundary_in(1, NodeKind::Input, "clk_b", PortKind::Clock, 1);
        b.boundary_in(1, NodeKind::Input, "rst_2", PortKind::Reset, 1);
        let text = emit(&b.project, 1).unwrap();
        let header = text.split(");").next().unwrap();
        let names: Vec<_> = header
            .lines()
            .skip(1)
            .map(|line| {
                line.trim()
                    .trim_end_matches(',')
                    .split_whitespace()
                    .last()
                    .unwrap()
            })
            .collect();
        assert_eq!(names, ["clk_b", "rst_b", "rst_2", "en_b", "d_in", "d_out"]);
        assert!(text.contains("input [7:0] d_in"));
        assert!(text.contains("output [3:0] d_out"));
    }

    #[test]
    fn source_nodes_are_rejected_outside_root() {
        for kind in [NodeKind::Clock, NodeKind::Reset, NodeKind::Enable] {
            let mut b = Builder::new();
            b.add_graph(1, "child");
            b.node_in(1, kind, "source", PrimitiveParams::None, |specs| {
                specs[0].width = 1
            });
            assert!(matches!(
                emit(&b.project, 1),
                Err(EmitError::ParamInvalid { .. })
            ));
        }
    }

    #[test]
    fn root_rejects_non_data_boundary_nodes() {
        for port_kind in [PortKind::Clock, PortKind::Reset, PortKind::Enable] {
            let mut b = Builder::new();
            b.boundary_in(0, NodeKind::Input, "port", port_kind, 1);
            assert!(matches!(
                emit(&b.project, 0),
                Err(EmitError::ParamInvalid { .. })
            ));
        }
    }

    #[test]
    fn invalid_boundary_name_is_rejected_before_output() {
        let mut b = Builder::new();
        b.boundary(NodeKind::Input, "a-b", 1);
        assert!(matches!(
            emit(&b.project, 0),
            Err(EmitError::ParamInvalid { .. })
        ));
    }
}
