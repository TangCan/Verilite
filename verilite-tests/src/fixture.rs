use verilite_core::{
    port_specs, CircuitGraph, Direction, Edge, GraphId, Logic4, LogicVec, Node, NodeId, NodeKind,
    Port, PortId, PortKind, PortSpec, PrimitiveParams, Project, ResetKind, ResizeMode, SmallVec,
    SubmoduleRef, Wire, WireId,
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

pub struct StructuralFixture {
    pub kind: &'static str,
    pub name: &'static str,
    pub project: Project,
}

pub fn structural_fixtures() -> Vec<StructuralFixture> {
    let x4 = || LogicVec::from_slice(&[Logic4::X; 4]);
    let known4 = || LogicVec::from_slice(&[Logic4::Zero, Logic4::One, Logic4::Zero, Logic4::One]);
    let reset4 = || LogicVec::from_slice(&[Logic4::One; 4]);
    vec![
        structural("Add", "add", binary_project(NodeKind::Add, "add")),
        structural("Sub", "sub", binary_project(NodeKind::Sub, "sub")),
        structural("And", "and", binary_project(NodeKind::And, "and")),
        structural("Or", "or", binary_project(NodeKind::Or, "or")),
        structural("Xor", "xor", binary_project(NodeKind::Xor, "xor")),
        structural("Not", "not", unary_project(NodeKind::Not, "not")),
        structural(
            "LogicNot",
            "logic_not",
            unary_project(NodeKind::LogicNot, "logic_not"),
        ),
        structural("Mux", "mux", mux_project()),
        structural("Slice", "slice", slice_project()),
        structural("Concat", "concat", concat_project()),
        structural(
            "Resize",
            "resize_zero_extend",
            resize_project("resize_zero_extend", 4, 8, ResizeMode::ZeroExtend),
        ),
        structural(
            "Resize",
            "resize_truncate",
            resize_project("resize_truncate", 8, 4, ResizeMode::Truncate),
        ),
        structural("Mul", "mul", binary_project(NodeKind::Mul, "mul")),
        structural("Shl", "shl", binary_project(NodeKind::Shl, "shl")),
        structural("Shr", "shr", binary_project(NodeKind::Shr, "shr")),
        structural("Eq", "eq", binary_project(NodeKind::Eq, "eq")),
        structural("Neq", "neq", binary_project(NodeKind::Neq, "neq")),
        structural("Lt", "lt", binary_project(NodeKind::Lt, "lt")),
        structural("Le", "le", binary_project(NodeKind::Le, "le")),
        structural("Gt", "gt", binary_project(NodeKind::Gt, "gt")),
        structural("Ge", "ge", binary_project(NodeKind::Ge, "ge")),
        structural(
            "Dff",
            "dff_posedge_none",
            dff_project(
                "dff_posedge_none",
                Edge::Posedge,
                ResetKind::None,
                x4(),
                None,
            ),
        ),
        structural(
            "Dff",
            "dff_posedge_sync",
            dff_project(
                "dff_posedge_sync",
                Edge::Posedge,
                ResetKind::Sync,
                x4(),
                None,
            ),
        ),
        structural(
            "Dff",
            "dff_negedge_none",
            dff_project(
                "dff_negedge_none",
                Edge::Negedge,
                ResetKind::None,
                x4(),
                None,
            ),
        ),
        structural(
            "Dff",
            "dff_negedge_sync",
            dff_project(
                "dff_negedge_sync",
                Edge::Negedge,
                ResetKind::Sync,
                x4(),
                None,
            ),
        ),
        structural(
            "Dff",
            "dff_posedge_sync_init",
            dff_project(
                "dff_posedge_sync_init",
                Edge::Posedge,
                ResetKind::Sync,
                known4(),
                None,
            ),
        ),
        structural(
            "Dff",
            "dff_posedge_sync_reset_value",
            dff_project(
                "dff_posedge_sync_reset_value",
                Edge::Posedge,
                ResetKind::Sync,
                known4(),
                Some(reset4()),
            ),
        ),
        structural("Submodule", "submodule_basic", basic_submodule_project()),
        structural("Submodule", "submodule_clock", clock_submodule_project()),
        structural("Const", "const", const_project()),
        structural("Input", "pass_through", pass_through_project()),
    ]
}

pub fn write_structural_fixtures() {
    for fixture in structural_fixtures() {
        write_fixture(fixture.kind, fixture.name, &fixture.project);
        if fixture.kind == "Input" {
            write_fixture("Output", fixture.name, &fixture.project);
        }
    }
}

pub fn lut_fixtures() -> Vec<StructuralFixture> {
    vec![
        structural(
            "Lut",
            "lut_2_all_zero",
            lut_project("lut_2_all_zero", 2, vec![Logic4::Zero; 4]),
        ),
        structural(
            "Lut",
            "lut_4_all_one",
            lut_project("lut_4_all_one", 4, vec![Logic4::One; 16]),
        ),
        structural(
            "Lut",
            "lut_6_mixed_parity",
            lut_project(
                "lut_6_mixed_parity",
                6,
                (0u32..64)
                    .map(|index| {
                        if index.count_ones() % 2 == 0 {
                            Logic4::Zero
                        } else {
                            Logic4::One
                        }
                    })
                    .collect(),
            ),
        ),
    ]
}

pub fn write_lut_fixtures() {
    for fixture in lut_fixtures() {
        write_fixture(fixture.kind, fixture.name, &fixture.project);
    }
}

fn lut_project(name: &str, n_inputs: u8, table: Vec<Logic4>) -> Project {
    let mut b = FixtureBuilder::new(name);
    let inputs: Vec<_> = (0..n_inputs)
        .map(|i| b.boundary(0, NodeKind::Input, &format!("in{i}"), PortKind::Data, 1))
        .collect();
    let lut = b.node(
        0,
        NodeKind::Lut,
        "lookup",
        PrimitiveParams::Lut { n_inputs, table },
    );
    let out = b.boundary(0, NodeKind::Output, "y", PortKind::Data, 1);
    for (i, input) in inputs.into_iter().enumerate() {
        b.connect(0, input, lut, i);
    }
    b.connect(0, lut, out, 0);
    b.build()
}

fn structural(kind: &'static str, name: &'static str, project: Project) -> StructuralFixture {
    StructuralFixture {
        kind,
        name,
        project,
    }
}

fn binary_project(kind: NodeKind, name: &str) -> Project {
    let mut b = FixtureBuilder::new(&format!("fixture_{name}"));
    let a = b.boundary(0, NodeKind::Input, "a", PortKind::Data, 1);
    let c = b.boundary(0, NodeKind::Input, "b", PortKind::Data, 1);
    let op = b.node(0, kind, "op", PrimitiveParams::None);
    let out = b.boundary(0, NodeKind::Output, "z", PortKind::Data, 1);
    b.connect(0, a, op, 0);
    b.connect(0, c, op, 1);
    b.connect(0, op, out, 0);
    b.build()
}

fn unary_project(kind: NodeKind, name: &str) -> Project {
    let mut b = FixtureBuilder::new(&format!("fixture_{name}"));
    let a = b.boundary(0, NodeKind::Input, "a", PortKind::Data, 1);
    b.boundary(0, NodeKind::Input, "unused", PortKind::Data, 1);
    let op = b.node(0, kind, "op", PrimitiveParams::None);
    let out = b.boundary(0, NodeKind::Output, "z", PortKind::Data, 1);
    b.connect(0, a, op, 0);
    b.connect(0, op, out, 0);
    b.build()
}

fn mux_project() -> Project {
    let mut b = FixtureBuilder::new("mux");
    let a = b.boundary(0, NodeKind::Input, "a", PortKind::Data, 1);
    let sel = b.boundary(0, NodeKind::Input, "sel", PortKind::Data, 1);
    let mux = b.node(0, NodeKind::Mux, "mux", PrimitiveParams::None);
    let out = b.boundary(0, NodeKind::Output, "z", PortKind::Data, 1);
    b.connect(0, a, mux, 0);
    b.connect(0, sel, mux, 1);
    b.connect(0, sel, mux, 2);
    b.connect(0, mux, out, 0);
    b.build()
}

fn slice_project() -> Project {
    let mut b = FixtureBuilder::new("slice");
    let a = b.boundary(0, NodeKind::Input, "a", PortKind::Data, 6);
    let slice = b.node(
        0,
        NodeKind::Slice,
        "slice",
        PrimitiveParams::Slice { msb: 5, lsb: 2 },
    );
    let out = b.boundary(0, NodeKind::Output, "z", PortKind::Data, 4);
    b.connect(0, a, slice, 0);
    b.connect(0, slice, out, 0);
    b.build()
}

fn concat_project() -> Project {
    let mut b = FixtureBuilder::new("concat");
    let a = b.boundary(0, NodeKind::Input, "a", PortKind::Data, 3);
    let c = b.boundary(0, NodeKind::Input, "b", PortKind::Data, 5);
    let concat = b.node(
        0,
        NodeKind::Concat,
        "concat",
        PrimitiveParams::Concat {
            widths: SmallVec::from_slice(&[3, 5]),
        },
    );
    let out = b.boundary(0, NodeKind::Output, "z", PortKind::Data, 8);
    b.connect(0, a, concat, 0);
    b.connect(0, c, concat, 1);
    b.connect(0, concat, out, 0);
    b.build()
}

fn resize_project(name: &str, input_width: u32, target_width: u32, mode: ResizeMode) -> Project {
    let mut b = FixtureBuilder::new(name);
    let a = b.boundary(0, NodeKind::Input, "a", PortKind::Data, input_width);
    let resize = b.node_with_widths(
        0,
        NodeKind::Resize,
        "resize",
        PrimitiveParams::Resize { target_width, mode },
        |specs| specs[0].width = input_width,
    );
    let out = b.boundary(0, NodeKind::Output, "z", PortKind::Data, target_width);
    b.connect(0, a, resize, 0);
    b.connect(0, resize, out, 0);
    b.build()
}

fn dff_project(
    name: &str,
    edge: Edge,
    reset: ResetKind,
    init: LogicVec,
    reset_value: Option<LogicVec>,
) -> Project {
    let mut b = FixtureBuilder::new(name);
    let width = init.width;
    let clk = b.node(0, NodeKind::Clock, "clk", PrimitiveParams::None);
    let d = b.boundary(0, NodeKind::Input, "d", PortKind::Data, width);
    b.boundary(0, NodeKind::Input, "reset_in", PortKind::Data, 1);
    let out = b.boundary(0, NodeKind::Output, "q", PortKind::Data, width);
    let dff = b.node(
        0,
        NodeKind::Dff,
        "dff",
        PrimitiveParams::Dff {
            edge,
            reset,
            enable: false,
            init,
            reset_value,
        },
    );
    b.connect(0, clk, dff, 1);
    b.connect(0, d, dff, 0);
    if reset != ResetKind::None {
        let rst = b.node(0, NodeKind::Reset, "rst", PrimitiveParams::None);
        b.connect(0, rst, dff, 2);
    }
    b.connect(0, dff, out, 0);
    b.build()
}

fn basic_submodule_project() -> Project {
    let mut b = FixtureBuilder::new("submodule_basic");
    let child = b.add_graph("pass_through_child");
    let child_input = b.boundary(child, NodeKind::Input, "d", PortKind::Data, 4);
    let child_output = b.boundary(child, NodeKind::Output, "q", PortKind::Data, 4);
    b.connect(child, child_input, child_output, 0);

    let input = b.boundary(0, NodeKind::Input, "a", PortKind::Data, 4);
    let instance = b.node(
        0,
        NodeKind::Submodule(SubmoduleRef { graph: child }),
        "u_child",
        PrimitiveParams::None,
    );
    let output = b.boundary(0, NodeKind::Output, "z", PortKind::Data, 4);
    b.connect(0, input, instance, 0);
    b.connect(0, instance, output, 0);
    b.build()
}

fn clock_submodule_project() -> Project {
    let mut b = FixtureBuilder::new("submodule_clock");
    let child = b.add_graph("clocked_child");
    let child_clk = b.boundary(child, NodeKind::Input, "clk", PortKind::Clock, 1);
    let child_input = b.boundary(child, NodeKind::Input, "d", PortKind::Data, 4);
    let child_output = b.boundary(child, NodeKind::Output, "q", PortKind::Data, 4);
    let dff = b.node(
        child,
        NodeKind::Dff,
        "dff",
        PrimitiveParams::Dff {
            edge: Edge::Posedge,
            reset: ResetKind::None,
            enable: false,
            init: LogicVec::from_slice(&[Logic4::X; 4]),
            reset_value: None,
        },
    );
    b.connect(child, child_clk, dff, 1);
    b.connect(child, child_input, dff, 0);
    b.connect(child, dff, child_output, 0);

    let clk = b.node(0, NodeKind::Clock, "clk", PrimitiveParams::None);
    let input = b.boundary(0, NodeKind::Input, "a", PortKind::Data, 4);
    let instance = b.node(
        0,
        NodeKind::Submodule(SubmoduleRef { graph: child }),
        "u_child",
        PrimitiveParams::None,
    );
    let output = b.boundary(0, NodeKind::Output, "z", PortKind::Data, 4);
    b.connect(0, clk, instance, 0);
    b.connect(0, input, instance, 1);
    b.connect(0, instance, output, 0);
    b.build()
}

fn const_project() -> Project {
    let mut b = FixtureBuilder::new("const");
    let value = LogicVec::from_slice(&[Logic4::One, Logic4::Zero, Logic4::One, Logic4::Zero]);
    let constant = b.node(
        0,
        NodeKind::Const,
        "constant",
        PrimitiveParams::Const(value),
    );
    let out = b.boundary(0, NodeKind::Output, "z", PortKind::Data, 4);
    b.connect(0, constant, out, 0);
    b.build()
}
