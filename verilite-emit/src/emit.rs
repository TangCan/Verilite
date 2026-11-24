use std::collections::{BTreeMap, HashMap, HashSet};

use verilite_core::{
    Direction, GraphId, InstancePath, Logic4, LogicVec, NodeId, NodeKind, PortKind,
    PrimitiveParams, Project, ResetKind, ResizeMode,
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
    reject_enable_boundaries(project, graph, &mut Vec::new())?;
    validate_boundary_kinds(project, &graphs)?;
    let mut modules = Vec::new();
    for id in &graphs {
        modules.push(Emitter::new(project, *id)?.render());
    }
    let mut output = Vec::new();
    for kind in used_stubs(project, &graphs)? {
        output.push(stub_module(kind));
    }
    output.extend(modules);
    Ok(output.join("\n"))
}

fn reject_enable_boundaries(
    project: &Project,
    graph: GraphId,
    path: &mut Vec<String>,
) -> Result<(), EmitError> {
    let g = &project.graphs[&graph];
    let mut ids: Vec<_> = g.nodes.keys().copied().collect();
    ids.sort_unstable();
    for id in ids {
        let node = &g.nodes[&id];
        if graph != project.root
            && matches!(node.kind, NodeKind::Input | NodeKind::Output)
            && node.params
                == (PrimitiveParams::Boundary {
                    port_kind: PortKind::Enable,
                })
        {
            path.push(node.name.clone());
            return Err(EmitError::EnableBoundaryUnsupported {
                path: InstancePath(path.clone()),
            });
        }
        if let NodeKind::Submodule(reference) = node.kind {
            path.push(node.name.clone());
            reject_enable_boundaries(project, reference.graph, path)?;
            path.pop();
        }
    }
    Ok(())
}

fn validate_boundary_kinds(project: &Project, graphs: &[GraphId]) -> Result<(), EmitError> {
    for graph in graphs {
        if *graph == project.root {
            continue;
        }
        let g = &project.graphs[graph];
        let mut ids: Vec<_> = g.nodes.keys().copied().collect();
        ids.sort_unstable();
        let mut inputs = HashMap::new();
        for id in &ids {
            let node = &g.nodes[id];
            if node.kind == NodeKind::Input {
                let (port_id, port) = boundary_port(g, *id)?;
                let inferred = infer_input_kind(g, *id, port_id)?;
                if port.kind != inferred {
                    return Err(invalid(
                        *id,
                        format!(
                            "boundary declares {:?}, but its usage infers {inferred:?}; PortKind is not uniquely inferable",
                            port.kind
                        ),
                    ));
                }
                inputs.insert((*id, port_id), inferred);
            }
        }
        for id in ids {
            let node = &g.nodes[&id];
            if node.kind != NodeKind::Output {
                continue;
            }
            let (port_id, port) = boundary_port(g, id)?;
            let mut incoming = g.wires.values().filter(|wire| wire.to == (id, port_id));
            let inferred = match (incoming.next(), incoming.next()) {
                (Some(wire), None)
                    if g.nodes[&wire.from.0].kind == NodeKind::Input
                        && wire.width == port.width
                        && g.ports.get(&wire.from.1).is_some_and(|source| {
                            source.direction == Direction::Out && source.width == port.width
                        })
                        && inputs.contains_key(&wire.from) =>
                {
                    inputs[&wire.from]
                }
                _ => PortKind::Data,
            };
            if port.kind != inferred {
                return Err(invalid(
                    id,
                    format!(
                        "boundary declares {:?}, but its source infers {inferred:?}; non-Data outputs must be same-width passthroughs",
                        port.kind
                    ),
                ));
            }
        }
    }
    Ok(())
}

fn boundary_port(
    graph: &verilite_core::CircuitGraph,
    node: NodeId,
) -> Result<(u64, &verilite_core::Port), EmitError> {
    let n = &graph.nodes[&node];
    if n.ports.len() != 1 {
        return Err(invalid(node, "module boundary must have exactly one port"));
    }
    let port = n.ports[0];
    graph
        .ports
        .get(&port)
        .map(|p| (port, p))
        .ok_or_else(|| invalid(node, format!("missing port {port}")))
}

fn infer_input_kind(
    graph: &verilite_core::CircuitGraph,
    node_id: NodeId,
    port: u64,
) -> Result<PortKind, EmitError> {
    let mut wire_ids: Vec<_> = graph.wires.keys().copied().collect();
    wire_ids.sort_unstable();
    let mut evidence = Vec::new();
    for id in wire_ids {
        let wire = &graph.wires[&id];
        if wire.from != (node_id, port) {
            continue;
        }
        let Some(target) = graph.ports.get(&wire.to.1) else {
            continue;
        };
        if target.direction == Direction::In
            && matches!(
                graph.nodes[&wire.to.0].kind,
                NodeKind::Dff | NodeKind::Submodule(_)
            )
            && target.kind != PortKind::Data
        {
            evidence.push(target.kind);
        }
    }
    let Some(first) = evidence.first() else {
        return Ok(PortKind::Data);
    };
    if evidence.iter().any(|kind| kind != first) {
        return Err(invalid(
            node_id,
            format!(
                "boundary has conflicting control uses {evidence:?}; PortKind is not uniquely inferable"
            ),
        ));
    }
    Ok(*first)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum StubKind {
    Bram,
    Dsp,
}

fn used_stubs(project: &Project, graphs: &[GraphId]) -> Result<Vec<StubKind>, EmitError> {
    let mut used = Vec::new();
    for graph in graphs {
        let g = &project.graphs[graph];
        let mut ids: Vec<_> = g.nodes.keys().copied().collect();
        ids.sort_unstable();
        for id in ids {
            let kind = match g.nodes[&id].kind {
                NodeKind::Bram => StubKind::Bram,
                NodeKind::Dsp => StubKind::Dsp,
                _ => continue,
            };
            if graphs
                .iter()
                .any(|id| project.graphs[id].name == stub_module_name(kind))
            {
                return Err(invalid(
                    id,
                    "graph name conflicts with an undelivered primitive stub",
                ));
            }
            if !used.contains(&kind) {
                used.push(kind);
            }
        }
    }
    used.sort_unstable();
    Ok(used)
}

fn stub_module_name(kind: StubKind) -> &'static str {
    match kind {
        StubKind::Bram => "verilite_bram_stub",
        StubKind::Dsp => "verilite_dsp_stub",
    }
}

fn stub_module(kind: StubKind) -> String {
    match kind {
        StubKind::Bram => "module verilite_bram_stub #(\n    parameter DEPTH = 1,\n    parameter WIDTH = 1,\n    parameter ADDR_WIDTH = 1\n)(\n    input clk,\n    input we,\n    input [ADDR_WIDTH-1:0] waddr,\n    input [WIDTH-1:0] wdata,\n    input [ADDR_WIDTH-1:0] raddr,\n    output [WIDTH-1:0] q\n);\n    reg [WIDTH-1:0] mem [0:DEPTH-1];\n    always @(posedge clk) begin\n        if (we && waddr < DEPTH) begin\n            mem[waddr] <= wdata;\n        end\n    end\n    assign q = (raddr < DEPTH) ? mem[raddr] : {WIDTH{1'bx}};\nendmodule\n".to_owned(),
        StubKind::Dsp => "module verilite_dsp_stub #(\n    parameter WIDTH = 1\n)(\n    input [WIDTH-1:0] a,\n    input [WIDTH-1:0] b,\n    input [WIDTH-1:0] c,\n    output [WIDTH-1:0] result\n);\n    assign result = a * b + c;\nendmodule\n".to_owned(),
    }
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

#[derive(Debug, Clone)]
enum Declaration {
    Wire {
        width: u32,
    },
    Reg {
        width: u32,
        initial: Option<LogicVec>,
    },
}

struct Emitter<'a> {
    project: &'a Project,
    graph: &'a verilite_core::CircuitGraph,
    ports: Vec<ModulePort>,
    signals: HashMap<(NodeId, u64), String>,
    declarations: BTreeMap<String, Declaration>,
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
                declarations.insert(name, Declaration::Wire { width: p.width });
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
        for (name, declaration) in self.declarations {
            match declaration {
                Declaration::Wire { width } => {
                    lines.push(format!("  wire [{}:0] {name};", width_minus_one(width)));
                }
                Declaration::Reg { width, initial } => {
                    let initial = initial
                        .map(|value| format!(" = {}", literal(&value)))
                        .unwrap_or_default();
                    lines.push(format!(
                        "  reg [{}:0] {name}{initial};",
                        width_minus_one(width)
                    ));
                }
            }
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
            NodeKind::Bram | NodeKind::Dsp => return self.map_stub(id),
            NodeKind::Dff => return self.map_dff(id),
            NodeKind::Lut => return self.map_lut(id),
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
                    format!("NodeKind {:?} export is not implemented", node.kind),
                ));
            }
        };
        self.body.push(format!(
            "assign {target} [{}:0] = {expression};",
            width_minus_one(out.width)
        ));
        Ok(())
    }

    fn map_lut(&mut self, id: NodeId) -> Result<(), EmitError> {
        let node = &self.graph.nodes[&id];
        let PrimitiveParams::Lut { n_inputs, table } = &node.params else {
            return Err(invalid(id, "Lut params must contain n_inputs/table"));
        };
        if table.contains(&Logic4::X) {
            return Err(EmitError::LutXTableUnsupported { node: id });
        }
        let n = *n_inputs as usize;
        if n == 0 || n > 8 {
            return Err(invalid(id, "Lut n_inputs must be in 1..=8"));
        }
        if table.len() != 1usize << n {
            return Err(invalid(
                id,
                format!("Lut table has {} entries, expected {}", table.len(), 1 << n),
            ));
        }
        let inputs: Vec<_> = node
            .ports
            .iter()
            .copied()
            .filter_map(|port| self.graph.ports.get(&port).map(|p| (port, p)))
            .filter(|(_, p)| p.direction == Direction::In)
            .collect();
        let (out_port, out) = self
            .node_port(id, Direction::Out)
            .ok_or_else(|| invalid(id, "missing Lut output"))?;
        if inputs.len() != n
            || node.ports.len() != n + 1
            || out.width != 1
            || out.kind != PortKind::Data
            || inputs
                .iter()
                .any(|(_, p)| p.width != 1 || p.kind != PortKind::Data)
        {
            return Err(invalid(
                id,
                "Lut ports must be n one-bit Data inputs and one output",
            ));
        }

        let mut minterms = Vec::new();
        for (row, bit) in table.iter().enumerate() {
            if *bit == Logic4::Zero {
                continue;
            }
            let mut literals = Vec::with_capacity(n);
            for input in 0..n {
                let signal = self.input(id, input as u8)?;
                literals.push(if row & (1usize << (n - 1 - input)) == 0 {
                    format!("~{signal}")
                } else {
                    signal
                });
            }
            minterms.push(format!("({})", literals.join(" & ")));
        }
        let expression = if minterms.is_empty() {
            "1'b0".into()
        } else {
            minterms.join(" | ")
        };
        let target = self.signal(id, out_port)?;
        self.body
            .push(format!("assign {target} [0:0] = {expression};"));
        Ok(())
    }

    fn map_dff(&mut self, id: NodeId) -> Result<(), EmitError> {
        let node = &self.graph.nodes[&id];
        let PrimitiveParams::Dff {
            edge,
            reset,
            enable,
            init,
            reset_value,
        } = &node.params
        else {
            return Err(invalid(
                id,
                "Dff params must contain edge/reset/enable/init",
            ));
        };
        if init.width == 0 {
            return Err(invalid(id, "Dff width must be nonzero"));
        }
        if *reset == ResetKind::None && reset_value.is_some() {
            return Err(invalid(id, "Dff reset_value requires a reset kind"));
        }
        if reset_value.as_ref() == Some(init) {
            return Err(invalid(id, "Dff reset_value must differ from init"));
        }
        if reset_value
            .as_ref()
            .is_some_and(|value| value.width != init.width)
        {
            return Err(invalid(id, "Dff reset_value width does not match init"));
        }

        let inputs: Vec<_> = node
            .ports
            .iter()
            .copied()
            .filter_map(|port| self.graph.ports.get(&port).map(|p| (port, p)))
            .filter(|(_, p)| p.direction == Direction::In)
            .collect();
        let input_count = 2 + usize::from(*reset != ResetKind::None) + usize::from(*enable);
        if inputs.len() != input_count || node.ports.len() != input_count + 1 {
            return Err(invalid(id, "Dff ports do not match its params"));
        }
        for (slot, (_, port)) in inputs.iter().enumerate() {
            let (width, kind) = match slot {
                0 => (init.width, PortKind::Data),
                1 => (1, PortKind::Clock),
                2 if *reset != ResetKind::None => (1, PortKind::Reset),
                2 | 3 if *enable => (1, PortKind::Enable),
                _ => return Err(invalid(id, "Dff input slot has an invalid kind")),
            };
            if port.width != width || port.kind != kind {
                return Err(invalid(id, format!("invalid Dff input slot {slot}")));
            }
        }
        let (out_port, out) = self
            .node_port(id, Direction::Out)
            .ok_or_else(|| invalid(id, "missing Dff output"))?;
        if out.width != init.width || out.kind != PortKind::Data {
            return Err(invalid(id, "Dff output must be Data with init width"));
        }

        let target = self.signal(id, out_port)?;
        let data = self.input(id, 0)?;
        let clock = self.input(id, 1)?;
        let edge = match edge {
            verilite_core::Edge::Posedge => "posedge",
            verilite_core::Edge::Negedge => "negedge",
        };
        let reset_event = if *reset == ResetKind::Async {
            format!(" or posedge {}", self.input(id, 2)?)
        } else {
            String::new()
        };
        let update = if *enable {
            format!(
                "if ({}) {target} <= {data};",
                self.input(id, (input_count - 1) as u8)?
            )
        } else {
            format!("{target} <= {data};")
        };
        let statement = match reset {
            ResetKind::None => update,
            ResetKind::Sync | ResetKind::Async => {
                let reset = self.input(id, 2)?;
                let value = literal(reset_value.as_ref().unwrap_or(init));
                format!("if ({reset}) {target} <= {value}; else {update}")
            }
        };
        let initial = (!init.bits.iter().all(|bit| *bit == Logic4::X)).then(|| init.clone());
        self.declarations.insert(
            target.clone(),
            Declaration::Reg {
                width: init.width,
                initial,
            },
        );
        self.body
            .push(format!("always @({edge} {clock}{reset_event}) {statement}"));
        Ok(())
    }

    fn map_stub(&mut self, id: NodeId) -> Result<(), EmitError> {
        let node = &self.graph.nodes[&id];
        if !verilite_core::is_legal_identifier(&node.name) {
            return Err(invalid(
                id,
                "behavior instance name must be a legal identifier",
            ));
        }
        let (kind, width, parameters) = match node.kind {
            NodeKind::Bram => {
                let PrimitiveParams::Bram { depth, width } = node.params else {
                    return Err(invalid(id, "Bram params must contain depth and width"));
                };
                if depth == 0 || width == 0 {
                    return Err(invalid(id, "Bram depth and width must be nonzero"));
                }
                (
                    StubKind::Bram,
                    width,
                    format!(
                        ".DEPTH({depth}), .WIDTH({width}), .ADDR_WIDTH({})",
                        verilite_core::bram_address_width(depth)
                    ),
                )
            }
            NodeKind::Dsp => {
                let PrimitiveParams::Dsp { width } = node.params else {
                    return Err(invalid(id, "Dsp params must contain width"));
                };
                if width == 0 {
                    return Err(invalid(id, "Dsp width must be nonzero"));
                }
                (StubKind::Dsp, width, format!(".WIDTH({width})"))
            }
            _ => unreachable!(),
        };
        let expected =
            verilite_core::port_specs(&std::collections::HashMap::new(), node.kind, &node.params);
        let valid = node.ports.len() == expected.len()
            && node.ports.iter().zip(&expected).all(|(port_id, spec)| {
                self.graph.ports.get(port_id).is_some_and(|port| {
                    port.node == id
                        && port.name == spec.name
                        && port.direction == spec.direction
                        && port.width == spec.width
                        && port.kind == spec.kind
                })
            });
        if !valid || width == 0 {
            return Err(invalid(
                id,
                "behavior ports do not match the primitive contract",
            ));
        }
        let mut connections = Vec::new();
        for port_id in &node.ports {
            let port = self
                .graph
                .ports
                .get(port_id)
                .ok_or_else(|| invalid(id, format!("missing behavior port {port_id}")))?;
            let role = port
                .name
                .rsplit_once('.')
                .map_or(port.name.as_str(), |(_, role)| role);
            connections.push(format!(".{role}({})", self.signal(id, *port_id)?));
        }
        self.body.push(format!(
            "{} #({parameters}) {} ({});",
            stub_module_name(kind),
            node.name,
            connections.join(", ")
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
                .ok_or_else(|| invalid(id, format!("missing Submodule port {port}")))?;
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
            .ok_or_else(|| invalid(id, format!("missing input slot {index}")))?;
        self.signal(id, port)
    }

    fn signal(&self, node: NodeId, port: u64) -> Result<String, EmitError> {
        self.signals
            .get(&(node, port))
            .cloned()
            .ok_or_else(|| invalid(node, format!("missing signal for port {port}")))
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

fn invalid(node: NodeId, reason: impl Into<String>) -> EmitError {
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
            self.connect_input(from, to, 0);
        }

        fn connect_input(&mut self, from: NodeId, to: NodeId, index: usize) {
            self.connect_input_in(0, from, to, index);
        }

        fn connect_input_in(&mut self, graph: GraphId, from: NodeId, to: NodeId, index: usize) {
            let g = self.project.graphs.get_mut(&graph).unwrap();
            let fp = port(g, from, Direction::Out);
            let tp = g.nodes[&to]
                .ports
                .iter()
                .copied()
                .filter(|port| g.ports[port].direction == Direction::In)
                .nth(index)
                .unwrap();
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

    fn binary_fixture(kind: NodeKind, width: u32) -> String {
        let mut b = Builder::new();
        let a = b.boundary(NodeKind::Input, "a", width);
        let c = b.boundary(NodeKind::Input, "b", width);
        let op = b.node(kind, "op", PrimitiveParams::None, width);
        let z = b.boundary(NodeKind::Output, "z", width);
        b.connect(a, op);
        b.connect(c, op);
        b.connect(op, z);
        emit(&b.project, 0).unwrap()
    }

    fn unary_fixture(kind: NodeKind, input_width: u32, output_width: u32) -> String {
        let mut b = Builder::new();
        let a = b.boundary(NodeKind::Input, "a", input_width);
        let op = b.node_in(0, kind, "op", PrimitiveParams::None, |specs| {
            specs[0].width = input_width;
            specs[1].width = output_width;
        });
        let z = b.boundary(NodeKind::Output, "z", output_width);
        b.connect(a, op);
        b.connect(op, z);
        emit(&b.project, 0).unwrap()
    }

    fn comparison_fixture(kind: NodeKind) -> String {
        let mut b = Builder::new();
        let a = b.boundary(NodeKind::Input, "a", 4);
        let c = b.boundary(NodeKind::Input, "b", 4);
        let op = b.node_in(0, kind, "op", PrimitiveParams::None, |specs| {
            specs[0].width = 4;
            specs[1].width = 4;
            specs[2].width = 1;
        });
        let z = b.boundary(NodeKind::Output, "z", 1);
        b.connect(a, op);
        b.connect(c, op);
        b.connect(op, z);
        emit(&b.project, 0).unwrap()
    }

    fn shift_fixture(kind: NodeKind) -> String {
        let mut b = Builder::new();
        let data = b.boundary(NodeKind::Input, "data", 4);
        let amount = b.boundary(NodeKind::Input, "amount", 3);
        let op = b.node_in(0, kind, "op", PrimitiveParams::None, |specs| {
            specs[0].width = 4;
            specs[1].width = 3;
            specs[2].width = 4;
        });
        let z = b.boundary(NodeKind::Output, "z", 4);
        b.connect(data, op);
        b.connect(amount, op);
        b.connect(op, z);
        emit(&b.project, 0).unwrap()
    }

    fn dff_project(
        edge: verilite_core::Edge,
        reset: ResetKind,
        enable: bool,
        init: LogicVec,
        reset_value: Option<LogicVec>,
    ) -> Builder {
        let mut b = Builder::new();
        let data = b.boundary(NodeKind::Input, "d", init.width);
        let clock = b.node(NodeKind::Clock, "clk", PrimitiveParams::None, 1);
        let reset_node = (reset != ResetKind::None)
            .then(|| b.node(NodeKind::Reset, "rst", PrimitiveParams::None, 1));
        let enable_node = enable.then(|| b.node(NodeKind::Enable, "en", PrimitiveParams::None, 1));
        let width = init.width;
        let dff = b.shaped_node(
            NodeKind::Dff,
            "state",
            PrimitiveParams::Dff {
                edge,
                reset,
                enable,
                init,
                reset_value,
            },
        );
        let q = b.boundary(NodeKind::Output, "q", width);
        b.connect(data, dff);
        b.connect_input(clock, dff, 1);
        if let Some(reset_node) = reset_node {
            b.connect_input(reset_node, dff, 2);
        }
        if let Some(enable_node) = enable_node {
            b.connect_input(enable_node, dff, input_slot(reset, enable));
        }
        b.connect(dff, q);
        b
    }

    fn dff_fixture(
        edge: verilite_core::Edge,
        reset: ResetKind,
        enable: bool,
        init: LogicVec,
        reset_value: Option<LogicVec>,
    ) -> String {
        let b = dff_project(edge, reset, enable, init, reset_value);
        emit(&b.project, 0).unwrap()
    }

    fn input_slot(reset: ResetKind, enable: bool) -> usize {
        2 + usize::from(reset != ResetKind::None) + usize::from(enable) - 1
    }

    fn lut_project(n_inputs: u8, table: Vec<Logic4>) -> Builder {
        let mut b = Builder::new();
        let inputs: Vec<_> = (0..n_inputs)
            .map(|index| b.boundary(NodeKind::Input, &format!("in{index}"), 1))
            .collect();
        let lut = b.shaped_node(
            NodeKind::Lut,
            "lookup",
            PrimitiveParams::Lut { n_inputs, table },
        );
        let output = b.boundary(NodeKind::Output, "result", 1);
        for (index, input) in inputs.into_iter().enumerate() {
            b.connect_input(input, lut, index);
        }
        b.connect(lut, output);
        b
    }

    fn zero4() -> LogicVec {
        LogicVec::from_slice(&[Logic4::Zero; 4])
    }

    fn ones4() -> LogicVec {
        LogicVec::from_slice(&[Logic4::One; 4])
    }

    #[test]
    fn lut_two_input_sop_uses_the_first_input_as_the_high_index_bit() {
        let b = lut_project(
            2,
            vec![Logic4::Zero, Logic4::One, Logic4::One, Logic4::Zero],
        );
        let text = emit(&b.project, 0).unwrap();
        assert!(
            text.contains("assign verilite_n2_p2 [0:0] = (~verilite_n2_p0 & verilite_n2_p1) | (verilite_n2_p0 & ~verilite_n2_p1);"),
            "{text}"
        );
    }

    #[test]
    fn lut_one_and_four_input_tables_cover_zero_and_full_minterm_expansion() {
        let zero = lut_project(1, vec![Logic4::Zero, Logic4::Zero]);
        let text = emit(&zero.project, 0).unwrap();
        assert!(
            text.contains("assign verilite_n1_p1 [0:0] = 1'b0;"),
            "{text}"
        );

        let full = lut_project(4, vec![Logic4::One; 16]);
        let text = emit(&full.project, 0).unwrap();
        let assignment = text
            .lines()
            .find(|line| line.contains("assign verilite_n4_p4 "))
            .unwrap();
        assert_eq!(assignment.matches('(').count(), 16, "{assignment}");
        assert!(
            assignment
                .contains("(~verilite_n4_p0 & verilite_n4_p1 & verilite_n4_p2 & verilite_n4_p3)"),
            "{text}"
        );
        assert!(
            assignment
                .contains("(verilite_n4_p0 & verilite_n4_p1 & verilite_n4_p2 & verilite_n4_p3)"),
            "{text}"
        );
    }

    #[test]
    fn lut_six_input_table_expands_all_sixty_four_minterms() {
        let b = lut_project(6, vec![Logic4::One; 64]);
        let text = emit(&b.project, 0).unwrap();
        let assignment = text
            .lines()
            .find(|line| line.contains("assign verilite_n6_p6 "))
            .unwrap();
        assert_eq!(assignment.matches('(').count(), 64, "{assignment}");
        assert!(assignment.contains("verilite_n6_p5"), "{text}");
    }

    #[test]
    fn lut_z_table_entry_is_emitted_as_a_readable_minterm() {
        let b = lut_project(1, vec![Logic4::Z, Logic4::Zero]);
        let text = emit(&b.project, 0).unwrap();
        assert!(
            text.contains("assign verilite_n1_p1 [0:0] = (~verilite_n1_p0);"),
            "{text}"
        );
    }

    #[test]
    fn lut_x_table_entry_is_rejected_with_its_node() {
        let b = lut_project(2, vec![Logic4::One, Logic4::X, Logic4::Zero, Logic4::One]);
        assert!(matches!(
            emit(&b.project, 0),
            Err(EmitError::LutXTableUnsupported { node: 2 })
        ));
    }

    #[test]
    fn lut_rejects_invalid_params_and_port_shapes() {
        for b in [
            lut_project(0, vec![]),
            lut_project(9, vec![Logic4::Zero; 512]),
            lut_project(2, vec![Logic4::Zero; 3]),
        ] {
            assert!(matches!(
                emit(&b.project, 0),
                Err(EmitError::ParamInvalid { .. })
            ));
        }

        let mut b = Builder::new();
        b.node(NodeKind::Lut, "lookup", PrimitiveParams::None, 1);
        assert!(matches!(
            emit(&b.project, 0),
            Err(EmitError::ParamInvalid { .. })
        ));

        let mut b = lut_project(2, vec![Logic4::Zero; 4]);
        let input = port(&b.project.graphs[&0], 2, Direction::In);
        b.project
            .graphs
            .get_mut(&0)
            .unwrap()
            .ports
            .get_mut(&input)
            .unwrap()
            .width = 2;
        assert!(matches!(
            emit(&b.project, 0),
            Err(EmitError::ParamInvalid { .. })
        ));
    }

    #[test]
    fn dff_posedge_without_reset_preserves_declaration_initial_value() {
        let text = dff_fixture(
            verilite_core::Edge::Posedge,
            ResetKind::None,
            false,
            ones4(),
            None,
        );
        assert!(
            text.contains("reg [3:0] verilite_n2_p2 = 4'b1111;"),
            "{text}"
        );
        assert!(
            text.contains("always @(posedge verilite_n2_p1) verilite_n2_p2 <= verilite_n2_p0;"),
            "{text}"
        );
        assert!(!text.contains("wire [3:0] verilite_n2_p2"));
    }

    #[test]
    fn dff_negedge_without_reset_uses_negative_clock_edge() {
        let text = dff_fixture(
            verilite_core::Edge::Negedge,
            ResetKind::None,
            false,
            zero4(),
            None,
        );
        assert!(
            text.contains("always @(negedge verilite_n2_p1) verilite_n2_p2 <= verilite_n2_p0;"),
            "{text}"
        );
    }

    #[test]
    fn dff_sync_reset_uses_init_when_reset_value_is_normalized_away() {
        let text = dff_fixture(
            verilite_core::Edge::Posedge,
            ResetKind::Sync,
            false,
            ones4(),
            None,
        );
        assert!(text.contains(
            "always @(posedge verilite_n3_p1) if (verilite_n3_p2) verilite_n3_p3 <= 4'b1111; else verilite_n3_p3 <= verilite_n3_p0;"
        ), "{text}");
    }

    #[test]
    fn dff_negedge_sync_reset_prefers_an_independent_reset_value() {
        let text = dff_fixture(
            verilite_core::Edge::Negedge,
            ResetKind::Sync,
            false,
            ones4(),
            Some(zero4()),
        );
        assert!(text.contains(
            "always @(negedge verilite_n3_p1) if (verilite_n3_p2) verilite_n3_p3 <= 4'b0000; else verilite_n3_p3 <= verilite_n3_p0;"
        ), "{text}");
    }

    #[test]
    fn dff_async_reset_is_readable_for_both_clock_edges() {
        for edge in [verilite_core::Edge::Posedge, verilite_core::Edge::Negedge] {
            let text = dff_fixture(edge, ResetKind::Async, false, zero4(), None);
            let clock = match edge {
                verilite_core::Edge::Posedge => "posedge",
                verilite_core::Edge::Negedge => "negedge",
            };
            assert!(text.contains(&format!(
                "always @({clock} verilite_n3_p1 or posedge verilite_n3_p2) if (verilite_n3_p2) verilite_n3_p3 <= 4'b0000; else verilite_n3_p3 <= verilite_n3_p0;"
            )), "{text}");
        }
    }

    #[test]
    fn dff_all_x_init_omits_the_declaration_initializer() {
        let init = LogicVec::from_slice(&[Logic4::X; 4]);
        let text = dff_fixture(
            verilite_core::Edge::Posedge,
            ResetKind::Sync,
            false,
            init,
            None,
        );
        assert!(text.contains("reg [3:0] verilite_n3_p3;"), "{text}");
        assert!(!text.contains("verilite_n3_p3 ="), "{text}");
        assert!(
            text.contains("if (verilite_n3_p2) verilite_n3_p3 <= 4'bxxxx;"),
            "{text}"
        );
    }

    #[test]
    fn dff_enable_guards_the_update_after_reset() {
        let text = dff_fixture(
            verilite_core::Edge::Posedge,
            ResetKind::Sync,
            true,
            zero4(),
            Some(ones4()),
        );
        assert!(text.contains("always @(posedge verilite_n4_p1) if (verilite_n4_p2) verilite_n4_p4 <= 4'b1111; else if (verilite_n4_p3) verilite_n4_p4 <= verilite_n4_p0;"), "{text}");
    }

    #[test]
    fn dff_enable_without_reset_uses_the_enable_slot() {
        let text = dff_fixture(
            verilite_core::Edge::Posedge,
            ResetKind::None,
            true,
            zero4(),
            None,
        );
        assert!(
            text.contains("always @(posedge verilite_n3_p1) if (verilite_n3_p2) verilite_n3_p3 <= verilite_n3_p0;"),
            "{text}"
        );
    }

    #[test]
    fn dff_rejects_params_that_violate_core_invariants() {
        let cases = [
            (ResetKind::None, Some(ones4())),
            (ResetKind::Sync, Some(ones4())),
            (ResetKind::Sync, Some(LogicVec::from_slice(&[Logic4::Zero]))),
        ];
        for (reset, reset_value) in cases {
            let b = dff_project(
                verilite_core::Edge::Posedge,
                reset,
                false,
                ones4(),
                reset_value,
            );
            assert!(matches!(
                emit(&b.project, 0),
                Err(EmitError::ParamInvalid { .. })
            ));
        }
    }

    #[test]
    fn dff_rejects_mismatched_data_and_control_ports() {
        let mut b = dff_project(
            verilite_core::Edge::Posedge,
            ResetKind::None,
            false,
            ones4(),
            None,
        );
        let g = b.project.graphs.get_mut(&0).unwrap();
        g.ports.get_mut(&0).unwrap().kind = PortKind::Clock;
        assert!(matches!(
            emit(&b.project, 0),
            Err(EmitError::ParamInvalid { .. })
        ));
    }

    fn passthrough_child(b: &mut Builder, graph: GraphId, name: &str, width: u32) {
        b.add_graph(graph, name);
        let input = b.boundary_in(graph, NodeKind::Input, "a", PortKind::Data, width);
        let output = b.boundary_in(graph, NodeKind::Output, "z", PortKind::Data, width);
        b.connect_input_in(graph, input, output, 0);
    }

    #[test]
    fn submodule_instance_uses_named_connections_and_preserves_mixed_widths() {
        let mut b = Builder::new();
        b.add_graph(1, "mixed_child");
        let input = b.boundary_in(1, NodeKind::Input, "d_in", PortKind::Data, 8);
        let output = b.boundary_in(1, NodeKind::Output, "d_out", PortKind::Data, 4);
        let resize = b.node_in(
            1,
            NodeKind::Resize,
            "resize",
            PrimitiveParams::Resize {
                target_width: 4,
                mode: ResizeMode::ZeroExtend,
            },
            |specs| specs[0].width = 8,
        );
        b.connect_input_in(1, input, resize, 0);
        b.connect_input_in(1, resize, output, 0);

        let source = b.boundary(NodeKind::Input, "source", 8);
        let child = b.shaped_node(
            NodeKind::Submodule(verilite_core::SubmoduleRef { graph: 1 }),
            "u_child",
            PrimitiveParams::None,
        );
        let result = b.boundary(NodeKind::Output, "result", 4);
        b.connect(source, child);
        b.connect(child, result);

        let text = emit(&b.project, 0).unwrap();
        assert!(text.contains("input [7:0] d_in"), "{text}");
        assert!(text.contains("output [3:0] d_out"), "{text}");
        assert!(
            text.contains("mixed_child u_child (.d_in(verilite_n1_p0), .d_out(verilite_n1_p1));"),
            "{text}"
        );
        assert!(text.find("module mixed_child(") < text.find("module pass_through("));
    }

    #[test]
    fn recursive_submodules_emit_each_graph_once_in_postorder() {
        let mut b = Builder::new();
        passthrough_child(&mut b, 2, "inner_child", 8);
        b.add_graph(1, "outer_child");
        let outer_input = b.boundary_in(1, NodeKind::Input, "a", PortKind::Data, 8);
        let inner = b.node_in(
            1,
            NodeKind::Submodule(verilite_core::SubmoduleRef { graph: 2 }),
            "u_inner",
            PrimitiveParams::None,
            |_| {},
        );
        let outer_output = b.boundary_in(1, NodeKind::Output, "z", PortKind::Data, 8);
        b.connect_input_in(1, outer_input, inner, 0);
        b.connect_input_in(1, inner, outer_output, 0);

        let source = b.boundary(NodeKind::Input, "source", 8);
        let outer = b.shaped_node(
            NodeKind::Submodule(verilite_core::SubmoduleRef { graph: 1 }),
            "u_outer",
            PrimitiveParams::None,
        );
        let result = b.boundary(NodeKind::Output, "result", 8);
        b.connect(source, outer);
        b.connect(outer, result);

        let text = emit(&b.project, 0).unwrap();
        let inner_at = text.find("module inner_child(").unwrap();
        let outer_at = text.find("module outer_child(").unwrap();
        let root_at = text.find("module pass_through(").unwrap();
        assert!(inner_at < outer_at && outer_at < root_at, "{text}");
        assert_eq!(text.matches("module inner_child(").count(), 1);
        assert_eq!(text.matches("module outer_child(").count(), 1);
        assert!(
            text.contains("inner_child u_inner (.a(verilite_n1_p0), .z(verilite_n1_p1));"),
            "{text}"
        );
        assert!(
            text.contains("outer_child u_outer (.a(verilite_n1_p0), .z(verilite_n1_p1));"),
            "{text}"
        );
    }

    #[test]
    fn shared_child_graph_is_emitted_once_for_multiple_instances() {
        let mut b = Builder::new();
        passthrough_child(&mut b, 1, "shared_child", 8);
        let a = b.boundary(NodeKind::Input, "a", 8);
        let bb = b.boundary(NodeKind::Input, "b", 8);
        let u0 = b.shaped_node(
            NodeKind::Submodule(verilite_core::SubmoduleRef { graph: 1 }),
            "u0",
            PrimitiveParams::None,
        );
        let u1 = b.shaped_node(
            NodeKind::Submodule(verilite_core::SubmoduleRef { graph: 1 }),
            "u1",
            PrimitiveParams::None,
        );
        let y0 = b.boundary(NodeKind::Output, "y0", 8);
        let y1 = b.boundary(NodeKind::Output, "y1", 8);
        b.connect(a, u0);
        b.connect(u0, y0);
        b.connect(bb, u1);
        b.connect(u1, y1);

        let text = emit(&b.project, 0).unwrap();
        assert_eq!(text.matches("module shared_child(").count(), 1, "{text}");
        assert!(
            text.contains("shared_child u0 (.a(verilite_n2_p0), .z(verilite_n2_p1));"),
            "{text}"
        );
        assert!(
            text.contains("shared_child u1 (.a(verilite_n3_p0), .z(verilite_n3_p1));"),
            "{text}"
        );
    }

    fn child_enable_project() -> Builder {
        let mut b = Builder::new();
        b.add_graph(1, "enabled_child");
        b.boundary_in(1, NodeKind::Input, "ce", PortKind::Enable, 1);
        b.node(
            NodeKind::Submodule(verilite_core::SubmoduleRef { graph: 1 }),
            "u_child",
            PrimitiveParams::None,
            1,
        );
        b
    }

    #[test]
    fn reachable_enable_boundary_reports_its_instance_path() {
        let b = child_enable_project();
        assert!(matches!(
            emit(&b.project, 0),
            Err(EmitError::EnableBoundaryUnsupported { path })
                if path == InstancePath(vec!["u_child".into(), "ce".into()])
        ));
    }

    #[test]
    fn nested_enable_boundary_reports_the_full_instance_path() {
        let mut b = Builder::new();
        b.add_graph(1, "outer_child");
        b.add_graph(2, "inner_child");
        b.boundary_in(2, NodeKind::Input, "ce", PortKind::Enable, 1);
        b.node_in(
            1,
            NodeKind::Submodule(verilite_core::SubmoduleRef { graph: 2 }),
            "u_inner",
            PrimitiveParams::None,
            |_| {},
        );
        b.node(
            NodeKind::Submodule(verilite_core::SubmoduleRef { graph: 1 }),
            "u_outer",
            PrimitiveParams::None,
            1,
        );
        assert!(matches!(
            emit(&b.project, 0),
            Err(EmitError::EnableBoundaryUnsupported { path })
                if path == InstancePath(vec!["u_outer".into(), "u_inner".into(), "ce".into()])
        ));
    }

    #[test]
    fn unreachable_enable_boundary_does_not_block_root_export() {
        let mut b = Builder::new();
        b.add_graph(1, "unused_child");
        b.boundary_in(1, NodeKind::Input, "ce", PortKind::Enable, 1);
        assert!(emit(&b.project, 0).is_ok());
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
        let r0 = b.node(NodeKind::Reset, "r0", PrimitiveParams::None, 1);
        let r1 = b.node(NodeKind::Reset, "r1", PrimitiveParams::None, 1);
        let e0 = b.node(NodeKind::Enable, "e0", PrimitiveParams::None, 1);
        let e1 = b.node(NodeKind::Enable, "e1", PrimitiveParams::None, 1);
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
        assert_eq!(names, ["clk", "clk_1", "rst", "rst_1", "en", "en_1", "a"]);
        assert_ne!(c0, c1);
        assert_ne!(r0, r1);
        assert_ne!(e0, e1);
        assert_ne!(a, r0);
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
    fn add_maps_to_a_target_width_expression() {
        let text = binary_fixture(NodeKind::Add, 4);
        assert!(text.contains("assign verilite_n2_p2 [3:0] = verilite_n2_p0 + verilite_n2_p1;"));
    }

    #[test]
    fn sub_maps_to_subtraction() {
        let text = binary_fixture(NodeKind::Sub, 4);
        assert!(text.contains("assign verilite_n2_p2 [3:0] = verilite_n2_p0 - verilite_n2_p1;"));
    }

    #[test]
    fn and_maps_to_bitwise_and() {
        let text = binary_fixture(NodeKind::And, 4);
        assert!(text.contains("assign verilite_n2_p2 [3:0] = verilite_n2_p0 & verilite_n2_p1;"));
    }

    #[test]
    fn or_maps_to_bitwise_or() {
        let text = binary_fixture(NodeKind::Or, 4);
        assert!(text.contains("assign verilite_n2_p2 [3:0] = verilite_n2_p0 | verilite_n2_p1;"));
    }

    #[test]
    fn xor_maps_to_bitwise_xor() {
        let text = binary_fixture(NodeKind::Xor, 4);
        assert!(text.contains("assign verilite_n2_p2 [3:0] = verilite_n2_p0 ^ verilite_n2_p1;"));
    }

    #[test]
    fn mul_maps_to_target_width_multiplication() {
        let text = binary_fixture(NodeKind::Mul, 4);
        assert!(text.contains("assign verilite_n2_p2 [3:0] = verilite_n2_p0 * verilite_n2_p1;"));
    }

    #[test]
    fn shl_maps_to_logical_left_shift_with_an_independent_amount_width() {
        let text = shift_fixture(NodeKind::Shl);
        assert!(text.contains("assign verilite_n2_p2 [3:0] = verilite_n2_p0 << verilite_n2_p1;"));
    }

    #[test]
    fn shr_maps_to_logical_right_shift_with_an_independent_amount_width() {
        let text = shift_fixture(NodeKind::Shr);
        assert!(text.contains("assign verilite_n2_p2 [3:0] = verilite_n2_p0 >> verilite_n2_p1;"));
    }

    #[test]
    fn eq_maps_to_a_one_bit_equality_comparison() {
        let text = comparison_fixture(NodeKind::Eq);
        assert!(text.contains("assign verilite_n2_p2 [0:0] = verilite_n2_p0 == verilite_n2_p1;"));
    }

    #[test]
    fn neq_maps_to_a_one_bit_inequality_comparison() {
        let text = comparison_fixture(NodeKind::Neq);
        assert!(text.contains("assign verilite_n2_p2 [0:0] = verilite_n2_p0 != verilite_n2_p1;"));
    }

    #[test]
    fn lt_maps_to_a_one_bit_less_than_comparison() {
        let text = comparison_fixture(NodeKind::Lt);
        assert!(text.contains("assign verilite_n2_p2 [0:0] = verilite_n2_p0 < verilite_n2_p1;"));
    }

    #[test]
    fn le_maps_to_a_one_bit_less_than_or_equal_comparison() {
        let text = comparison_fixture(NodeKind::Le);
        assert!(text.contains("assign verilite_n2_p2 [0:0] = verilite_n2_p0 <= verilite_n2_p1;"));
    }

    #[test]
    fn gt_maps_to_a_one_bit_greater_than_comparison() {
        let text = comparison_fixture(NodeKind::Gt);
        assert!(text.contains("assign verilite_n2_p2 [0:0] = verilite_n2_p0 > verilite_n2_p1;"));
    }

    #[test]
    fn ge_maps_to_a_one_bit_greater_than_or_equal_comparison() {
        let text = comparison_fixture(NodeKind::Ge);
        assert!(text.contains("assign verilite_n2_p2 [0:0] = verilite_n2_p0 >= verilite_n2_p1;"));
    }

    #[test]
    fn bram_exports_parameterized_synchronous_write_and_combinational_read() {
        let mut b = Builder::new();
        let a = b.boundary(NodeKind::Input, "a", 8);
        let bram = b.shaped_node(
            NodeKind::Bram,
            "memory",
            PrimitiveParams::Bram {
                depth: 256,
                width: 8,
            },
        );
        let z = b.boundary(NodeKind::Output, "z", 8);
        b.connect(a, bram);
        b.connect(bram, z);
        let text = emit(&b.project, 0).unwrap();
        let stub = text.split("module pass_through").next().unwrap();
        assert!(stub.contains("module verilite_bram_stub #("));
        assert!(stub.contains("parameter DEPTH = 1"));
        assert!(stub.contains("parameter WIDTH = 1"));
        assert!(stub.contains("always @(posedge clk)"));
        assert!(stub.contains("mem[waddr] <= wdata;"));
        assert!(stub.contains("assign q = (raddr < DEPTH) ? mem[raddr]"));
        assert!(text.contains(
            "verilite_bram_stub #(.DEPTH(256), .WIDTH(8), .ADDR_WIDTH(8)) memory (.clk(verilite_n1_p0), .we(verilite_n1_p1), .waddr(verilite_n1_p2), .wdata(verilite_n1_p3), .raddr(verilite_n1_p4), .q(verilite_n1_p5));"
        ));
        assert_eq!(text.matches("module verilite_bram_stub").count(), 1);
    }

    #[test]
    fn dsp_exports_parameterized_unsigned_multiply_accumulate() {
        let mut b = Builder::new();
        let a = b.boundary(NodeKind::Input, "a", 16);
        let dsp = b.shaped_node(
            NodeKind::Dsp,
            "multiplier",
            PrimitiveParams::Dsp { width: 16 },
        );
        let z = b.boundary(NodeKind::Output, "z", 16);
        b.connect(a, dsp);
        b.connect(dsp, z);
        let text = emit(&b.project, 0).unwrap();
        let stub = text.split("module pass_through").next().unwrap();
        assert!(stub.contains("module verilite_dsp_stub #("));
        assert!(stub.contains("parameter WIDTH = 1"));
        assert!(stub.contains("assign result = a * b + c;"));
        assert!(text.contains(
            "verilite_dsp_stub #(.WIDTH(16)) multiplier (.a(verilite_n1_p0), .b(verilite_n1_p1), .c(verilite_n1_p2), .result(verilite_n1_p3));"
        ));
        assert_eq!(text.matches("module verilite_dsp_stub").count(), 1);
    }

    #[test]
    fn not_maps_to_bitwise_complement() {
        let text = unary_fixture(NodeKind::Not, 4, 4);
        assert!(
            text.contains("assign verilite_n1_p1 [3:0] = ~verilite_n1_p0;"),
            "{text}"
        );
    }

    #[test]
    fn logic_not_maps_to_a_one_bit_logical_complement() {
        let text = unary_fixture(NodeKind::LogicNot, 4, 1);
        assert!(text.contains("assign verilite_n1_p1 [0:0] = !verilite_n1_p0;"));
    }

    #[test]
    fn mux_uses_in1_for_true_and_in0_for_false() {
        let mut b = Builder::new();
        let zero = b.boundary(NodeKind::Input, "zero", 4);
        let one = b.boundary(NodeKind::Input, "one", 4);
        let sel = b.boundary(NodeKind::Input, "sel", 1);
        let mux = b.node_in(0, NodeKind::Mux, "mux", PrimitiveParams::None, |specs| {
            specs[0].width = 4;
            specs[1].width = 4;
            specs[2].width = 1;
            specs[3].width = 4;
        });
        let z = b.boundary(NodeKind::Output, "z", 4);
        b.connect(zero, mux);
        b.connect(one, mux);
        b.connect(sel, mux);
        b.connect(mux, z);
        let text = emit(&b.project, 0).unwrap();
        assert!(text.contains(
            "assign verilite_n3_p3 [3:0] = verilite_n3_p2 ? verilite_n3_p1 : verilite_n3_p0;"
        ));
    }

    #[test]
    fn slice_maps_to_bit_and_part_selects() {
        for (msb, lsb, select) in [(2, 2, "[2]"), (5, 2, "[5:2]")] {
            let mut b = Builder::new();
            let a = b.boundary(NodeKind::Input, "a", 8);
            let slice = b.shaped_node(
                NodeKind::Slice,
                "slice",
                PrimitiveParams::Slice { msb, lsb },
            );
            let width = msb - lsb + 1;
            let z = b.boundary(NodeKind::Output, "z", width);
            b.connect(a, slice);
            b.connect(slice, z);
            let text = emit(&b.project, 0).unwrap();
            assert!(text.contains(&format!(
                "assign verilite_n1_p1 [{}:0] = verilite_n1_p0{select};",
                width - 1
            )));
        }
    }

    #[test]
    fn concat_keeps_in0_on_the_high_side_and_declared_widths() {
        let mut b = Builder::new();
        let high = b.boundary(NodeKind::Input, "high", 2);
        let low = b.boundary(NodeKind::Input, "low", 1);
        let concat = b.shaped_node(
            NodeKind::Concat,
            "concat",
            PrimitiveParams::Concat {
                widths: SmallVec::from_slice(&[2, 1]),
            },
        );
        let z = b.boundary(NodeKind::Output, "z", 3);
        b.connect(high, concat);
        b.connect(low, concat);
        b.connect(concat, z);
        let text = emit(&b.project, 0).unwrap();
        assert!(text.contains("assign verilite_n2_p2 [2:0] = {verilite_n2_p0, verilite_n2_p1};"));
    }

    #[test]
    fn resize_zero_extension_and_truncation_use_implicit_assignment() {
        for (input_width, target_width, mode, range) in [
            (2, 4, ResizeMode::ZeroExtend, "[3:0]"),
            (4, 2, ResizeMode::Truncate, "[1:0]"),
        ] {
            let mut b = Builder::new();
            let a = b.boundary(NodeKind::Input, "a", input_width);
            let resize = b.node_in(
                0,
                NodeKind::Resize,
                "resize",
                PrimitiveParams::Resize { target_width, mode },
                |specs| specs[0].width = input_width,
            );
            let z = b.boundary(NodeKind::Output, "z", target_width);
            b.connect(a, resize);
            b.connect(resize, z);
            let text = emit(&b.project, 0).unwrap();
            assert!(text.contains(&format!("assign verilite_n1_p1 {range} = verilite_n1_p0;")));
        }
    }

    #[test]
    fn resize_sign_extension_is_rejected_while_p0_does_not_support_it() {
        let mut b = Builder::new();
        let a = b.boundary(NodeKind::Input, "a", 2);
        let resize = b.shaped_node(
            NodeKind::Resize,
            "resize",
            PrimitiveParams::Resize {
                target_width: 4,
                mode: ResizeMode::SignExtend,
            },
        );
        let z = b.boundary(NodeKind::Output, "z", 4);
        b.connect(a, resize);
        b.connect(resize, z);
        assert!(matches!(
            emit(&b.project, 0),
            Err(EmitError::ParamInvalid { .. })
        ));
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

    fn add_sync_dff(b: &mut Builder, graph: GraphId, name: &str, width: u32) -> NodeId {
        b.node_in(
            graph,
            NodeKind::Dff,
            name,
            PrimitiveParams::Dff {
                edge: verilite_core::Edge::Posedge,
                reset: ResetKind::Sync,
                enable: false,
                init: LogicVec::from_slice(&vec![Logic4::Zero; width as usize]),
                reset_value: Some(LogicVec::from_slice(&vec![Logic4::One; width as usize])),
            },
            |_| {},
        )
    }

    #[test]
    fn child_boundaries_keep_port_kinds_widths_and_export_order() {
        let mut b = Builder::new();
        b.add_graph(1, "child");
        let data = b.boundary_in(1, NodeKind::Input, "d_in", PortKind::Data, 8);
        let reset = b.boundary_in(1, NodeKind::Input, "rst_b", PortKind::Reset, 1);
        let output = b.boundary_in(1, NodeKind::Output, "d_out", PortKind::Data, 4);
        let clock = b.boundary_in(1, NodeKind::Input, "clk_b", PortKind::Clock, 1);
        let reset_2 = b.boundary_in(1, NodeKind::Input, "rst_2", PortKind::Reset, 1);
        let resize = b.node_in(
            1,
            NodeKind::Resize,
            "resize",
            PrimitiveParams::Resize {
                target_width: 4,
                mode: ResizeMode::ZeroExtend,
            },
            |specs| specs[0].width = 8,
        );
        let state = add_sync_dff(&mut b, 1, "state", 4);
        let state_2 = add_sync_dff(&mut b, 1, "state_2", 4);
        b.connect_input_in(1, data, resize, 0);
        b.connect_input_in(1, resize, state, 0);
        b.connect_input_in(1, clock, state, 1);
        b.connect_input_in(1, reset, state, 2);
        b.connect_input_in(1, state, output, 0);
        b.connect_input_in(1, resize, state_2, 0);
        b.connect_input_in(1, clock, state_2, 1);
        b.connect_input_in(1, reset_2, state_2, 2);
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
        assert_eq!(names, ["clk_b", "rst_b", "rst_2", "d_in", "d_out"]);
        assert!(text.contains("input [7:0] d_in"));
        assert!(text.contains("output [3:0] d_out"));
    }

    #[test]
    fn non_data_input_without_control_usage_is_not_inferable() {
        for kind in [PortKind::Clock, PortKind::Reset] {
            let mut b = Builder::new();
            b.add_graph(1, "child");
            b.boundary_in(1, NodeKind::Input, "control", kind, 1);
            assert!(matches!(
                emit(&b.project, 1),
                Err(EmitError::ParamInvalid { node: 0, reason })
                    if reason.contains("usage infers Data")
            ));
        }
    }

    #[test]
    fn conflicting_control_usage_is_not_inferable() {
        let mut b = Builder::new();
        b.add_graph(1, "child");
        let control = b.boundary_in(1, NodeKind::Input, "control", PortKind::Clock, 1);
        let data = b.boundary_in(1, NodeKind::Input, "d", PortKind::Data, 1);
        let dff = add_sync_dff(&mut b, 1, "state", 1);
        b.connect_input_in(1, data, dff, 0);
        b.connect_input_in(1, control, dff, 1);
        b.connect_input_in(1, control, dff, 2);
        assert!(matches!(
            emit(&b.project, 1),
            Err(EmitError::ParamInvalid { node: 0, reason })
                if reason.contains("conflicting control uses")
        ));
    }

    #[test]
    fn repeated_uses_of_one_control_kind_are_inferable() {
        let mut b = Builder::new();
        b.add_graph(1, "child");
        let clock = b.boundary_in(1, NodeKind::Input, "clk", PortKind::Clock, 1);
        let reset = b.boundary_in(1, NodeKind::Input, "rst", PortKind::Reset, 1);
        let data = b.boundary_in(1, NodeKind::Input, "d", PortKind::Data, 1);
        let state = add_sync_dff(&mut b, 1, "state", 1);
        let state_2 = add_sync_dff(&mut b, 1, "state_2", 1);
        b.connect_input_in(1, data, state, 0);
        b.connect_input_in(1, clock, state, 1);
        b.connect_input_in(1, reset, state, 2);
        b.connect_input_in(1, clock, state_2, 1);
        b.connect_input_in(1, reset, state_2, 2);
        assert!(emit(&b.project, 1).is_ok());
    }

    #[test]
    fn non_data_outputs_inherit_kind_only_through_pure_passthroughs() {
        let mut b = Builder::new();
        b.add_graph(1, "child");
        let clock = b.boundary_in(1, NodeKind::Input, "clk", PortKind::Clock, 1);
        let reset = b.boundary_in(1, NodeKind::Input, "rst", PortKind::Reset, 1);
        let data = b.boundary_in(1, NodeKind::Input, "d", PortKind::Data, 1);
        let state = add_sync_dff(&mut b, 1, "state", 1);
        let clock_out = b.boundary_in(1, NodeKind::Output, "clk_out", PortKind::Clock, 1);
        let reset_out = b.boundary_in(1, NodeKind::Output, "rst_out", PortKind::Reset, 1);
        let data_out = b.boundary_in(1, NodeKind::Output, "q", PortKind::Data, 1);
        b.connect_input_in(1, data, state, 0);
        b.connect_input_in(1, clock, state, 1);
        b.connect_input_in(1, reset, state, 2);
        b.connect_input_in(1, clock, clock_out, 0);
        b.connect_input_in(1, reset, reset_out, 0);
        b.connect_input_in(1, state, data_out, 0);
        let text = emit(&b.project, 1).unwrap();
        assert!(text.contains("output [0:0] clk_out"));
        assert!(text.contains("output [0:0] rst_out"));
    }

    #[test]
    fn non_data_output_cannot_hide_a_data_producer() {
        let mut b = Builder::new();
        b.add_graph(1, "child");
        let clock = b.boundary_in(1, NodeKind::Input, "clk", PortKind::Clock, 1);
        let data = b.boundary_in(1, NodeKind::Input, "d", PortKind::Data, 1);
        let state = add_sync_dff(&mut b, 1, "state", 1);
        let output = b.boundary_in(1, NodeKind::Output, "clk_out", PortKind::Clock, 1);
        b.connect_input_in(1, data, state, 0);
        b.connect_input_in(1, clock, state, 1);
        b.connect_input_in(1, state, output, 0);
        assert!(matches!(
            emit(&b.project, 1),
            Err(EmitError::ParamInvalid { node: 3, reason })
                if reason.contains("non-Data outputs must be same-width passthroughs")
        ));
    }

    #[test]
    fn data_output_cannot_hide_a_clock_passthrough() {
        let mut b = Builder::new();
        b.add_graph(1, "child");
        let clock = b.boundary_in(1, NodeKind::Input, "clk", PortKind::Clock, 1);
        let data = b.boundary_in(1, NodeKind::Input, "d", PortKind::Data, 1);
        let state = add_sync_dff(&mut b, 1, "state", 1);
        let output = b.boundary_in(1, NodeKind::Output, "observed", PortKind::Data, 1);
        b.connect_input_in(1, data, state, 0);
        b.connect_input_in(1, clock, state, 1);
        b.connect_input_in(1, clock, output, 0);
        assert!(matches!(
            emit(&b.project, 1),
            Err(EmitError::ParamInvalid { node: 3, reason })
                if reason.contains("source infers Clock")
        ));
    }

    #[test]
    fn async_reset_boundary_remains_readable_without_changing_inference() {
        let mut b = Builder::new();
        b.add_graph(1, "child");
        let clock = b.boundary_in(1, NodeKind::Input, "clk", PortKind::Clock, 1);
        let reset = b.boundary_in(1, NodeKind::Input, "rst", PortKind::Reset, 1);
        let data = b.boundary_in(1, NodeKind::Input, "d", PortKind::Data, 1);
        let state = b.node_in(
            1,
            NodeKind::Dff,
            "state",
            PrimitiveParams::Dff {
                edge: verilite_core::Edge::Posedge,
                reset: ResetKind::Async,
                enable: false,
                init: LogicVec::from_slice(&[Logic4::Zero]),
                reset_value: Some(LogicVec::from_slice(&[Logic4::One])),
            },
            |_| {},
        );
        b.connect_input_in(1, data, state, 0);
        b.connect_input_in(1, clock, state, 1);
        b.connect_input_in(1, reset, state, 2);
        assert!(emit(&b.project, 1).is_ok());
    }

    #[test]
    fn submodule_control_ports_provide_boundary_usage_evidence() {
        let mut b = Builder::new();
        b.add_graph(2, "leaf");
        let leaf_data = b.boundary_in(2, NodeKind::Input, "d", PortKind::Data, 1);
        let leaf_clock = b.boundary_in(2, NodeKind::Input, "clk", PortKind::Clock, 1);
        let leaf_reset = b.boundary_in(2, NodeKind::Input, "rst", PortKind::Reset, 1);
        let state = add_sync_dff(&mut b, 2, "state", 1);
        let leaf_output = b.boundary_in(2, NodeKind::Output, "q", PortKind::Data, 1);
        b.connect_input_in(2, leaf_data, state, 0);
        b.connect_input_in(2, leaf_clock, state, 1);
        b.connect_input_in(2, leaf_reset, state, 2);
        b.connect_input_in(2, state, leaf_output, 0);

        b.add_graph(1, "middle");
        let data = b.boundary_in(1, NodeKind::Input, "d", PortKind::Data, 1);
        let clock = b.boundary_in(1, NodeKind::Input, "clk", PortKind::Clock, 1);
        let reset = b.boundary_in(1, NodeKind::Input, "rst", PortKind::Reset, 1);
        let leaf = b.node_in(
            1,
            NodeKind::Submodule(verilite_core::SubmoduleRef { graph: 2 }),
            "u_leaf",
            PrimitiveParams::None,
            |_| {},
        );
        let output = b.boundary_in(1, NodeKind::Output, "q", PortKind::Data, 1);
        b.connect_input_in(1, data, leaf, 0);
        b.connect_input_in(1, clock, leaf, 1);
        b.connect_input_in(1, reset, leaf, 2);
        b.connect_input_in(1, leaf, output, 0);
        assert!(emit(&b.project, 1).is_ok());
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
