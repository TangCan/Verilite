use std::collections::{HashMap, HashSet};

use verilite_core::{
    boundary_port_name, emission_order, is_legal_identifier, is_reserved, root_source_port_name,
    Direction, GraphId, NodeId, PortId, PortKind, PrimitiveParams, Project,
};

use crate::emit::EmitError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModulePort {
    pub node: NodeId,
    pub port: PortId,
    pub name: String,
    pub direction: Direction,
    pub width: u32,
    pub kind: PortKind,
}

pub fn module_ports(project: &Project, graph: GraphId) -> Result<Vec<ModulePort>, EmitError> {
    let g = project
        .graphs
        .get(&graph)
        .ok_or(EmitError::UnknownGraph(graph))?;
    let mut source_counts = HashMap::new();
    let mut names = HashSet::new();
    let mut ports = Vec::new();

    if graph != project.root {
        let mut ids: Vec<_> = g.nodes.keys().copied().collect();
        ids.sort_unstable();
        if let Some((id, _)) = ids.iter().map(|id| (*id, &g.nodes[id])).find(|(_, node)| {
            matches!(
                node.kind,
                verilite_core::NodeKind::Clock
                    | verilite_core::NodeKind::Reset
                    | verilite_core::NodeKind::Enable
            )
        }) {
            return Err(EmitError::ParamInvalid {
                node: id,
                reason: "source nodes are only allowed in the root graph".into(),
            });
        }
    }

    for id in emission_order(project, graph) {
        let node = &g.nodes[&id];
        let (name, kind) = match node.kind {
            verilite_core::NodeKind::Clock
            | verilite_core::NodeKind::Reset
            | verilite_core::NodeKind::Enable => {
                let nth = source_counts.entry(node.kind).or_insert(0u32);
                let name = root_source_port_name(node, *nth);
                *nth += 1;
                (name, node_port_kind(node))
            }
            verilite_core::NodeKind::Input | verilite_core::NodeKind::Output => {
                let PrimitiveParams::Boundary { port_kind } = node.params else {
                    return Err(EmitError::ParamInvalid {
                        node: id,
                        reason: "boundary params must be Boundary { port_kind }".into(),
                    });
                };
                if graph == project.root && (port_kind != PortKind::Data || is_reserved(&node.name))
                {
                    return Err(EmitError::ParamInvalid {
                        node: id,
                        reason: "root boundaries must be Data and use a non-reserved name".into(),
                    });
                }
                if !is_legal_identifier(&node.name) {
                    return Err(EmitError::ParamInvalid {
                        node: id,
                        reason: format!("invalid Verilog identifier: {}", node.name),
                    });
                }
                (boundary_port_name(node).to_owned(), port_kind)
            }
            _ => continue,
        };

        if !names.insert(name.clone()) {
            return Err(EmitError::ParamInvalid {
                node: id,
                reason: format!("duplicate module port name: {name}"),
            });
        }
        let node_ports: Vec<_> = node.ports.iter().copied().collect();
        if node_ports.len() != 1 {
            return Err(EmitError::ParamInvalid {
                node: id,
                reason: "module boundary must have exactly one port".into(),
            });
        }
        let port = node_ports[0];
        let p = g.ports.get(&port).ok_or(EmitError::ParamInvalid {
            node: id,
            reason: format!("missing port {port}"),
        })?;
        let expected_direction = match node.kind {
            verilite_core::NodeKind::Input
            | verilite_core::NodeKind::Clock
            | verilite_core::NodeKind::Reset
            | verilite_core::NodeKind::Enable => Direction::Out,
            _ => Direction::In,
        };
        if p.direction != expected_direction || p.kind != kind || p.width != 1 && !is_boundary(node)
        {
            return Err(EmitError::ParamInvalid {
                node: id,
                reason: "port shape does not match module boundary".into(),
            });
        }
        ports.push(ModulePort {
            node: id,
            port,
            name,
            direction: if matches!(
                node.kind,
                verilite_core::NodeKind::Input
                    | verilite_core::NodeKind::Clock
                    | verilite_core::NodeKind::Reset
                    | verilite_core::NodeKind::Enable
            ) {
                Direction::In
            } else {
                Direction::Out
            },
            width: p.width,
            kind: p.kind,
        });
    }
    Ok(ports)
}

fn is_boundary(node: &verilite_core::Node) -> bool {
    matches!(
        node.kind,
        verilite_core::NodeKind::Input | verilite_core::NodeKind::Output
    )
}

fn node_port_kind(node: &verilite_core::Node) -> PortKind {
    match node.kind {
        verilite_core::NodeKind::Clock => PortKind::Clock,
        verilite_core::NodeKind::Reset => PortKind::Reset,
        verilite_core::NodeKind::Enable => PortKind::Enable,
        _ => unreachable!(),
    }
}
