use verilite_core::{
    port_specs, CircuitGraph, Direction, GraphId, Node, NodeId, NodeKind, Port, PortId, PortKind,
    PortSpec, PrimitiveParams, Project, SmallVec, Wire, WireId,
};

#[derive(Debug, Default)]
pub struct FixtureBuilder {
    project: Project,
}

impl FixtureBuilder {
    pub fn new(root_name: &str) -> Self {
        let mut project = Project::default();
        project.graphs.insert(0, CircuitGraph::new(0, root_name));
        project.next_graph_id = 1;
        Self { project }
    }

    pub fn add_graph(&mut self, name: &str) -> GraphId {
        let id = self.project.next_graph_id;
        self.project.next_graph_id += 1;
        self.project.graphs.insert(id, CircuitGraph::new(id, name));
        id
    }

    pub fn node(
        &mut self,
        graph: GraphId,
        kind: NodeKind,
        name: &str,
        params: PrimitiveParams,
    ) -> NodeId {
        self.node_with_widths(graph, kind, name, params, |_| {})
    }

    pub fn node_with_widths(
        &mut self,
        graph: GraphId,
        kind: NodeKind,
        name: &str,
        params: PrimitiveParams,
        adjust_widths: impl FnOnce(&mut Vec<PortSpec>),
    ) -> NodeId {
        let mut specs = port_specs(&self.project.graphs, kind, &params);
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
            let port_id = g.next_port_id;
            g.next_port_id += 1;
            g.ports.insert(
                port_id,
                Port {
                    node: id,
                    name: spec.name,
                    direction: spec.direction,
                    width: spec.width,
                    kind: spec.kind,
                },
            );
            node.ports.push(port_id);
        }
        g.nodes.insert(id, node);
        g.rebuild_name_index();
        id
    }

    pub fn boundary(
        &mut self,
        graph: GraphId,
        kind: NodeKind,
        name: &str,
        port_kind: PortKind,
        width: u32,
    ) -> NodeId {
        assert!(matches!(kind, NodeKind::Input | NodeKind::Output));
        self.node_with_widths(
            graph,
            kind,
            name,
            PrimitiveParams::Boundary { port_kind },
            |specs| specs[0].width = width,
        )
    }

    pub fn out_port(&self, graph: GraphId, node: NodeId) -> PortId {
        self.project.graphs[&graph].nodes[&node]
            .ports
            .iter()
            .copied()
            .find(|port| self.project.graphs[&graph].ports[port].direction == Direction::Out)
            .unwrap()
    }

    pub fn input_port(&self, graph: GraphId, node: NodeId, index: usize) -> PortId {
        self.project.graphs[&graph].nodes[&node]
            .ports
            .iter()
            .copied()
            .filter(|port| self.project.graphs[&graph].ports[port].direction == Direction::In)
            .nth(index)
            .unwrap()
    }

    pub fn connect_ports(
        &mut self,
        graph: GraphId,
        from: (NodeId, PortId),
        to: (NodeId, PortId),
    ) -> WireId {
        let g = self.project.graphs.get_mut(&graph).unwrap();
        let id = g.next_wire_id;
        g.next_wire_id += 1;
        g.wires.insert(
            id,
            Wire {
                from,
                to,
                width: g.ports[&from.1].width,
            },
        );
        id
    }

    pub fn connect(
        &mut self,
        graph: GraphId,
        from: NodeId,
        to: NodeId,
        input_index: usize,
    ) -> WireId {
        let from_port = self.out_port(graph, from);
        let to_port = self.input_port(graph, to, input_index);
        self.connect_ports(graph, (from, from_port), (to, to_port))
    }

    pub fn build(self) -> Project {
        self.project
    }
}

pub fn pass_through_project() -> Project {
    let mut b = FixtureBuilder::new("pass_through");
    let input = b.boundary(0, NodeKind::Input, "a", PortKind::Data, 4);
    let output = b.boundary(0, NodeKind::Output, "z", PortKind::Data, 4);
    b.connect(0, input, output, 0);
    b.build()
}

pub fn fixture_path(kind: &str, name: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/export_roundtrip")
        .join(kind)
        .join(format!("{name}.json"))
}

pub fn write_fixture(kind: &str, name: &str, project: &Project) {
    let path = fixture_path(kind, name);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, project.to_json().unwrap()).unwrap();
}
