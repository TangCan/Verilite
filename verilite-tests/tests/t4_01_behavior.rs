use verilite_core::{
    bram_address_width, DiagCode, InstancePath, Logic4, LogicVec, NodeKind, PrimitiveParams,
    Project, SignalId,
};
use verilite_emit::emit::emit;
use verilite_sim::{SimConfig, Simulator, StepOutcome};
use verilite_tests::fixture::FixtureBuilder;

fn bits(value: u32, width: u32) -> LogicVec {
    LogicVec::from_slice(
        &(0..width)
            .map(|index| {
                if value & (1 << index) != 0 {
                    Logic4::One
                } else {
                    Logic4::Zero
                }
            })
            .collect::<Vec<_>>(),
    )
}

fn output_signal(netlist: &verilite_core::FlatNetlist, name: &str) -> SignalId {
    let node = netlist
        .instance_paths
        .iter()
        .find_map(|(node, path)| (path == &InstancePath::root(name)).then_some(*node))
        .unwrap();
    netlist
        .ends
        .iter()
        .find_map(|(endpoint, signal)| (endpoint.node == node).then_some(*signal))
        .unwrap()
}

fn settle(sim: &mut Simulator) {
    for _ in 0..32 {
        if sim.step_event().unwrap() == StepOutcome::empty() {
            return;
        }
    }
    panic!("behavior fixture did not settle");
}

fn set(sim: &mut Simulator, name: &str, value: u32, width: u32) {
    sim.schedule_stimulus(
        InstancePath::root(name),
        verilite_core::NodeStimulus::Input(bits(value, width)),
    );
    settle(sim);
}

fn pulse_clock(sim: &mut Simulator) {
    set(sim, "clock_in", 0, 1);
    set(sim, "clock_in", 1, 1);
}

fn bram_project() -> Project {
    bram_projects(1)
}

fn bram_projects(count: usize) -> Project {
    let mut b = FixtureBuilder::new("bram_behavior");
    let clk = b.boundary(
        0,
        NodeKind::Input,
        "clock_in",
        verilite_core::PortKind::Data,
        1,
    );
    let we = b.boundary(0, NodeKind::Input, "we", verilite_core::PortKind::Data, 1);
    for index in 0..count {
        let suffix = if index == 0 {
            String::new()
        } else {
            (index + 1).to_string()
        };
        let write_enable = if index == 0 {
            we
        } else {
            b.boundary(
                0,
                NodeKind::Input,
                &format!("we{suffix}"),
                verilite_core::PortKind::Data,
                1,
            )
        };
        let waddr = b.boundary(
            0,
            NodeKind::Input,
            &format!("waddr{suffix}"),
            verilite_core::PortKind::Data,
            2,
        );
        let wdata = b.boundary(
            0,
            NodeKind::Input,
            &format!("wdata{suffix}"),
            verilite_core::PortKind::Data,
            4,
        );
        let raddr = b.boundary(
            0,
            NodeKind::Input,
            &format!("raddr{suffix}"),
            verilite_core::PortKind::Data,
            2,
        );
        let mem = b.node(
            0,
            NodeKind::Bram,
            &format!("mem{suffix}"),
            PrimitiveParams::Bram { depth: 4, width: 4 },
        );
        let out = b.boundary(
            0,
            NodeKind::Output,
            &format!("dout{suffix}"),
            verilite_core::PortKind::Data,
            4,
        );
        for (input, port) in [
            (clk, 0),
            (write_enable, 1),
            (waddr, 2),
            (wdata, 3),
            (raddr, 4),
        ] {
            b.connect(0, input, mem, port);
        }
        b.connect(0, mem, out, 0);
    }
    let mut project = b.build();
    for (name, value, width) in [
        ("clock_in", 0, 1),
        ("we", 1, 1),
        ("waddr", 0, 2),
        ("wdata", 9, 4),
        ("raddr", 0, 2),
    ] {
        project
            .stimulus
            .inputs
            .insert(InstancePath::root(name), bits(value, width));
    }
    if count > 1 {
        for (name, value, width) in [
            ("we2", 0, 1),
            ("waddr2", 0, 2),
            ("wdata2", 5, 4),
            ("raddr2", 0, 2),
        ] {
            project
                .stimulus
                .inputs
                .insert(InstancePath::root(name), bits(value, width));
        }
    }
    project
}

#[test]
fn behavioral_ports_address_widths_and_validation_are_closed() {
    for (depth, width) in [(1, 1), (2, 1), (3, 2), (4, 2), (256, 8)] {
        assert_eq!(bram_address_width(depth), width);
    }
    let project = bram_project();
    let diagnostics = verilite_core::validate::check_all(&project);
    assert!(diagnostics.is_empty(), "{diagnostics:#?}");
    let names: Vec<_> = project.graphs[&0]
        .nodes
        .values()
        .find(|node| node.kind == NodeKind::Bram)
        .unwrap()
        .ports
        .iter()
        .map(|port| project.graphs[&0].ports[port].name.as_str())
        .collect();
    assert_eq!(
        names,
        [
            "Bram.clk",
            "Bram.we",
            "Bram.waddr",
            "Bram.wdata",
            "Bram.raddr",
            "Bram.q"
        ]
    );

    let mut invalid = project.clone();
    let node = invalid
        .graphs
        .get_mut(&0)
        .unwrap()
        .nodes
        .values_mut()
        .find(|node| node.kind == NodeKind::Bram)
        .unwrap();
    node.params = PrimitiveParams::Bram { depth: 0, width: 4 };
    assert!(verilite_core::validate::check_all(&invalid)
        .iter()
        .any(|diagnostic| diagnostic.code == DiagCode::ParamInvalid));

    for params in [
        PrimitiveParams::None,
        PrimitiveParams::Lut {
            n_inputs: 1,
            table: vec![Logic4::Zero, Logic4::One],
        },
    ] {
        let mut invalid = project.clone();
        invalid
            .graphs
            .get_mut(&0)
            .unwrap()
            .nodes
            .values_mut()
            .find(|node| node.kind == NodeKind::Bram)
            .unwrap()
            .params = params;
        assert!(verilite_core::validate::check_all(&invalid)
            .iter()
            .any(|diagnostic| diagnostic.code == DiagCode::ParamInvalid
                && diagnostic.message.contains("matching behavioral params")));
    }

    let port_id = project.graphs[&0]
        .nodes
        .values()
        .find(|node| node.kind == NodeKind::Bram)
        .unwrap()
        .ports[2];
    let mut invalid = project.clone();
    invalid
        .graphs
        .get_mut(&0)
        .unwrap()
        .ports
        .get_mut(&port_id)
        .unwrap()
        .name = "Bram.bad".into();
    assert!(verilite_core::validate::check_all(&invalid)
        .iter()
        .any(|diagnostic| diagnostic.code == DiagCode::ParamInvalid
            && diagnostic.message.contains("behavioral contract")));
}

#[test]
fn lowered_bram_reads_writes_and_rebuilds_with_isolated_sparse_state() {
    let project = bram_project();
    let netlist = verilite_core::lower_to_flat(&project, 0).unwrap();
    let q = output_signal(&netlist, "dout");
    let mut sim = Simulator::new(netlist.clone(), SimConfig::default()).unwrap();
    assert_eq!(sim.query_signal(q), &LogicVec::filled(4, Logic4::X));
    set(&mut sim, "clock_in", 1, 1);
    assert_eq!(sim.query_signal(q), &bits(9, 4));

    sim.schedule_stimulus(
        InstancePath::root("clock_in"),
        verilite_core::NodeStimulus::Input(LogicVec::from_slice(&[Logic4::X])),
    );
    settle(&mut sim);
    set(&mut sim, "wdata", 6, 4);
    set(&mut sim, "clock_in", 1, 1);
    assert_eq!(sim.query_signal(q), &bits(9, 4));
    set(&mut sim, "waddr", 2, 2);
    pulse_clock(&mut sim);
    set(&mut sim, "raddr", 2, 2);
    assert_eq!(sim.query_signal(q), &bits(6, 4));
    set(&mut sim, "raddr", 3, 2);
    assert_eq!(sim.query_signal(q), &LogicVec::filled(4, Logic4::X));

    set(&mut sim, "raddr", 0, 2);
    set(&mut sim, "wdata", 15, 4);
    set(&mut sim, "waddr", 3, 2);
    pulse_clock(&mut sim);
    assert_eq!(sim.query_signal(q), &bits(9, 4));
    sim.schedule_stimulus(
        InstancePath::root("waddr"),
        verilite_core::NodeStimulus::Input(LogicVec::from_slice(&[Logic4::X, Logic4::Zero])),
    );
    pulse_clock(&mut sim);
    assert_eq!(sim.query_signal(q), &bits(9, 4));
    set(&mut sim, "waddr", 0, 2);
    sim.schedule_stimulus(
        InstancePath::root("we"),
        verilite_core::NodeStimulus::Input(LogicVec::from_slice(&[Logic4::X])),
    );
    settle(&mut sim);
    pulse_clock(&mut sim);
    assert_eq!(sim.query_signal(q), &bits(9, 4));
    set(&mut sim, "we", 1, 1);
    sim.schedule_stimulus(
        InstancePath::root("wdata"),
        verilite_core::NodeStimulus::Input(LogicVec::filled(4, Logic4::Z)),
    );
    settle(&mut sim);
    pulse_clock(&mut sim);
    assert_eq!(sim.query_signal(q), &LogicVec::filled(4, Logic4::Z));
    set(&mut sim, "wdata", 9, 4);
    pulse_clock(&mut sim);

    sim.rebuild(netlist).unwrap();
    assert_eq!(sim.query_signal(q), &bits(9, 4));
    let mut changed = project;
    changed
        .graphs
        .get_mut(&0)
        .unwrap()
        .nodes
        .values_mut()
        .find(|node| node.kind == NodeKind::Bram)
        .unwrap()
        .params = PrimitiveParams::Bram { depth: 8, width: 4 };
    sim.rebuild(verilite_core::lower_to_flat(&changed, 0).unwrap())
        .unwrap();
    assert_eq!(sim.query_signal(q), &LogicVec::filled(4, Logic4::X));
}

#[test]
fn bram_instances_do_not_share_memory() {
    let project = bram_projects(2);
    let netlist = verilite_core::lower_to_flat(&project, 0).unwrap();
    let first = output_signal(&netlist, "dout");
    let second = output_signal(&netlist, "dout2");
    let mut sim = Simulator::new(netlist, SimConfig::default()).unwrap();
    set(&mut sim, "clock_in", 1, 1);
    assert_eq!(sim.query_signal(first), &bits(9, 4));
    assert_eq!(sim.query_signal(second), &LogicVec::filled(4, Logic4::X));
    set(&mut sim, "clock_in", 0, 1);
    set(&mut sim, "wdata2", 5, 4);
    set(&mut sim, "we2", 1, 1);
    set(&mut sim, "clock_in", 1, 1);
    assert_eq!(sim.query_signal(first), &bits(9, 4));
    assert_eq!(sim.query_signal(second), &bits(5, 4));
}

#[test]
fn lowered_dsp_matches_unsigned_modular_multiply_accumulate() {
    let mut b = FixtureBuilder::new("dsp_behavior");
    let a = b.boundary(0, NodeKind::Input, "a", verilite_core::PortKind::Data, 4);
    let operand_b = b.boundary(0, NodeKind::Input, "b", verilite_core::PortKind::Data, 4);
    let c = b.boundary(0, NodeKind::Input, "c", verilite_core::PortKind::Data, 4);
    let dsp = b.node(0, NodeKind::Dsp, "mac", PrimitiveParams::Dsp { width: 4 });
    let out = b.boundary(
        0,
        NodeKind::Output,
        "result",
        verilite_core::PortKind::Data,
        4,
    );
    for (input, index) in [(a, 0), (operand_b, 1), (c, 2)] {
        b.connect(0, input, dsp, index);
    }
    b.connect(0, dsp, out, 0);
    let mut project = b.build();
    for (name, value) in [("a", 15), ("b", 15), ("c", 3)] {
        project
            .stimulus
            .inputs
            .insert(InstancePath::root(name), bits(value, 4));
    }
    for params in [PrimitiveParams::Dsp { width: 0 }, PrimitiveParams::None] {
        let mut invalid = project.clone();
        invalid
            .graphs
            .get_mut(&0)
            .unwrap()
            .nodes
            .values_mut()
            .find(|node| node.kind == NodeKind::Dsp)
            .unwrap()
            .params = params;
        assert!(verilite_core::validate::check_all(&invalid)
            .iter()
            .any(|diagnostic| diagnostic.code == DiagCode::ParamInvalid));
    }
    let netlist = verilite_core::lower_to_flat(&project, 0).unwrap();
    let result = output_signal(&netlist, "result");
    let mut sim = Simulator::new(netlist, SimConfig::default()).unwrap();
    assert_eq!(sim.query_signal(result), &bits(4, 4));
    sim.schedule_stimulus(
        InstancePath::root("b"),
        verilite_core::NodeStimulus::Input(LogicVec::filled(4, Logic4::Z)),
    );
    settle(&mut sim);
    assert_eq!(sim.query_signal(result), &LogicVec::filled(4, Logic4::X));
}

#[test]
fn emitted_behavior_modules_have_real_port_named_logic() {
    let project = bram_project();
    let text = emit(&project, 0).unwrap();
    assert!(text.contains("always @(posedge clk)"));
    assert!(text.contains("mem[waddr] <= wdata;"));
    assert!(text.contains("assign q = (raddr < DEPTH) ? mem[raddr]"));
    assert!(text.contains(".clk(verilite_n5_p0)"), "{text}");
    assert!(text.contains(".q(verilite_n5_p5)"));
    assert!(!text.contains(".Bram."));
}
