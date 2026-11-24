use verilite_core::{
    lower_to_flat, ClockStimulus, Edge, InstancePath, Logic4, LogicVec, NodeKind, PortKind,
    PrimitiveParams, Project, ResetKind, SignalId, StimulusVector,
};
use verilite_sim::{SimConfig, Simulator, StimulusVectorError};
use verilite_tests::fixture::{pass_through_project, FixtureBuilder};

fn vector(project: &Project, text: &str) -> StimulusVector {
    let vector = StimulusVector::parse(text).unwrap();
    vector.validate(project).unwrap();
    vector
}

fn clocked_project() -> Project {
    let mut b = FixtureBuilder::new("vector_clocked");
    let clk = b.node(0, NodeKind::Clock, "clk", PrimitiveParams::None);
    let d = b.boundary(0, NodeKind::Input, "d", PortKind::Data, 1);
    let q = b.boundary(0, NodeKind::Output, "q", PortKind::Data, 1);
    let ff = b.node(
        0,
        NodeKind::Dff,
        "ff",
        PrimitiveParams::Dff {
            edge: Edge::Posedge,
            reset: ResetKind::None,
            enable: false,
            init: LogicVec::from_slice(&[Logic4::Zero]),
            reset_value: None,
        },
    );
    b.connect(0, clk, ff, 1);
    b.connect(0, d, ff, 0);
    b.connect(0, ff, q, 0);
    let mut project = b.build();
    project.stimulus.clock.insert(
        InstancePath::root("clk"),
        ClockStimulus {
            period_cycles: 1,
            primary: true,
            running: true,
        },
    );
    project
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

fn bit(sim: &Simulator, signal: SignalId) -> Logic4 {
    assert_eq!(sim.query_signal(signal).bits.len(), 1);
    sim.query_signal(signal).bits[0]
}

fn apply_next_tick(sim: &mut Simulator) {
    sim.step_event().unwrap();
    sim.step_delta().unwrap();
}

#[test]
fn clocked_vector_writes_before_the_rising_edge_and_holds_after_eof() {
    let project = clocked_project();
    let netlist = lower_to_flat(&project, project.root).unwrap();
    let signal = output_signal(&netlist, "q");
    let mut sim = Simulator::new(netlist, SimConfig::default()).unwrap();
    sim.load_stimulus_vector(vector(&project, "@0 [d] 1\n@3 [d] 0\n@5 [d] 1\n"))
        .unwrap();

    sim.step_cycle().unwrap();
    assert_eq!(
        bit(&sim, signal),
        Logic4::One,
        "tick 0 写入应赶上 tick 0 上升沿"
    );
    assert_eq!(sim.time().tick, 2);
    assert_eq!(sim.stimulus_vector_status().unwrap().remaining, 2);

    sim.step_cycle().unwrap();
    assert_eq!(
        bit(&sim, signal),
        Logic4::Zero,
        "tick 3 写入应赶上 tick 4 上升沿"
    );
    assert_eq!(sim.stimulus_vector_status().unwrap().remaining, 1);
    sim.step_cycle().unwrap();
    assert_eq!(bit(&sim, signal), Logic4::One);
    assert_eq!(sim.stimulus_vector_status().unwrap().remaining, 0);
    sim.step_cycle().unwrap();
    assert_eq!(bit(&sim, signal), Logic4::One, "EOF 后保持最后值");
}

#[test]
fn unclocked_vector_preserves_msb_first_four_state_values() {
    let project = pass_through_project();
    let netlist = lower_to_flat(&project, project.root).unwrap();
    let signal = output_signal(&netlist, "z");
    let mut sim = Simulator::new(netlist, SimConfig::default()).unwrap();
    sim.load_stimulus_vector(vector(&project, "@0 [a] 10xz\n"))
        .unwrap();
    sim.step_event().unwrap();
    sim.step_delta().unwrap();
    assert_eq!(
        sim.query_signal(signal).bits.as_slice(),
        [Logic4::Z, Logic4::X, Logic4::Zero, Logic4::One]
    );
    assert_eq!(sim.time().tick, 0, "无主时钟由事件推进，不空转 tick");
    assert!(sim.step_event().unwrap() == verilite_sim::StepOutcome::empty());
    assert_eq!(
        sim.query_signal(signal).bits.as_slice(),
        [Logic4::Z, Logic4::X, Logic4::Zero, Logic4::One]
    );
}

#[test]
fn replacing_a_vector_removes_its_old_future_events() {
    let project = pass_through_project();
    let netlist = lower_to_flat(&project, project.root).unwrap();
    let signal = output_signal(&netlist, "z");
    let mut sim = Simulator::new(netlist, SimConfig::default()).unwrap();
    sim.load_stimulus_vector(vector(&project, "@0 [a] 0001\n@5 [a] 0000\n"))
        .unwrap();
    sim.load_stimulus_vector(vector(&project, "@0 [a] 0010\n"))
        .unwrap();
    assert_eq!(sim.stimulus_vector_status().unwrap().total, 1);
    apply_next_tick(&mut sim);
    assert_eq!(sim.query_signal(signal).bits[0], Logic4::Zero);
    assert_eq!(sim.time().tick, 0, "旧向量的 tick 5 必须已被移除");
}

#[test]
fn failed_load_preserves_the_previous_vector_and_simulation_state() {
    let project = pass_through_project();
    let netlist = lower_to_flat(&project, project.root).unwrap();
    let signal = output_signal(&netlist, "z");
    let mut sim = Simulator::new(netlist, SimConfig::default()).unwrap();
    sim.load_stimulus_vector(vector(&project, "@0 [a] 0001\n@5 [a] 0000\n"))
        .unwrap();
    let before = sim.stimulus_vector_status();

    let invalid = StimulusVector::parse("@0 [missing] 0001\n").unwrap();
    assert!(matches!(
        sim.load_stimulus_vector(invalid),
        Err(StimulusVectorError::InvalidTarget { .. })
    ));
    assert_eq!(sim.stimulus_vector_status(), before);
    assert_eq!(sim.time().tick, 0);

    apply_next_tick(&mut sim);
    assert_eq!(sim.query_signal(signal).bits[0], Logic4::One);
    assert_eq!(sim.stimulus_vector_status().unwrap().remaining, 1);
}

#[test]
fn rebuild_rearms_only_unconsumed_events_at_their_original_absolute_ticks() {
    let project = clocked_project();
    let netlist = lower_to_flat(&project, project.root).unwrap();
    let signal = output_signal(&netlist, "q");
    let mut sim = Simulator::new(netlist.clone(), SimConfig::default()).unwrap();
    sim.load_stimulus_vector(vector(&project, "@0 [d] 1\n@3 [d] 0\n@5 [d] 1\n"))
        .unwrap();
    sim.step_cycle().unwrap();
    assert_eq!(bit(&sim, signal), Logic4::One);
    assert_eq!(sim.stimulus_vector_status().unwrap().remaining, 2);

    sim.rebuild(netlist).unwrap();
    let status = sim.stimulus_vector_status().unwrap();
    assert_eq!(status.base_tick, 0);
    assert_eq!(status.end_tick, 5);
    assert_eq!(status.remaining, 2, "tick 0 不能重放");
    sim.step_cycle().unwrap();
    assert_eq!(bit(&sim, signal), Logic4::Zero);
    sim.step_cycle().unwrap();
    assert_eq!(bit(&sim, signal), Logic4::One);
}

#[test]
fn rebuild_distinguishes_consumed_current_tick_from_pending_current_tick() {
    let project = pass_through_project();
    let netlist = lower_to_flat(&project, project.root).unwrap();
    let signal = output_signal(&netlist, "z");

    let mut pending = Simulator::new(netlist.clone(), SimConfig::default()).unwrap();
    pending
        .load_stimulus_vector(vector(&project, "@0 [a] 0001\n@1 [a] 0000\n"))
        .unwrap();
    pending.rebuild(netlist.clone()).unwrap();
    assert_eq!(pending.stimulus_vector_status().unwrap().remaining, 2);
    apply_next_tick(&mut pending);
    assert_eq!(pending.time().tick, 0);
    assert_eq!(pending.query_signal(signal).bits[0], Logic4::One);

    let mut consumed = Simulator::new(netlist.clone(), SimConfig::default()).unwrap();
    consumed
        .load_stimulus_vector(vector(&project, "@0 [a] 0001\n@1 [a] 0000\n"))
        .unwrap();
    apply_next_tick(&mut consumed);
    consumed.rebuild(netlist).unwrap();
    assert_eq!(consumed.stimulus_vector_status().unwrap().remaining, 1);
    apply_next_tick(&mut consumed);
    assert_eq!(consumed.time().tick, 1, "tick 0 已消费，不得重放");
    assert_eq!(consumed.query_signal(signal).bits[0], Logic4::Zero);
}

#[test]
fn incompatible_rebuild_and_tick_overflow_are_atomic() {
    let project = pass_through_project();
    let netlist = lower_to_flat(&project, project.root).unwrap();
    let signal = output_signal(&netlist, "z");
    let mut sim = Simulator::new(netlist.clone(), SimConfig::default()).unwrap();
    sim.load_stimulus_vector(vector(&project, "@1 [a] 0001\n"))
        .unwrap();
    sim.step_event().unwrap();
    sim.step_delta().unwrap();
    assert_eq!(sim.time().tick, 1);
    let before = sim.stimulus_vector_status();

    let overflow = StimulusVector::parse("@18446744073709551615 [a] 0001\n").unwrap();
    assert_eq!(
        sim.load_stimulus_vector(overflow),
        Err(StimulusVectorError::TickOverflow { tick: u64::MAX })
    );
    assert_eq!(sim.stimulus_vector_status(), before);

    let mut wider = FixtureBuilder::new("wider");
    let a = wider.boundary(0, NodeKind::Input, "a", PortKind::Data, 5);
    let z = wider.boundary(0, NodeKind::Output, "z", PortKind::Data, 5);
    wider.connect(0, a, z, 0);
    let wider = wider.build();
    let wider_netlist = lower_to_flat(&wider, wider.root).unwrap();
    assert!(sim.rebuild(wider_netlist).is_err());
    assert_eq!(sim.time().tick, 1);
    assert_eq!(sim.stimulus_vector_status(), before);
    assert_eq!(sim.query_signal(signal).bits[0], Logic4::One);
}
