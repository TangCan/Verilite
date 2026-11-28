use verilite_core::{
    ClockStimulus, Edge, InstancePath, Logic4, LogicVec, NodeKind, PrimitiveParams, Project,
    ResetKind, StimulusEvent, StimulusVector,
};

use crate::fixture::FixtureBuilder;

pub const B1_NODES: usize = 1000;
pub const B1_WIRES: usize = 2000;
pub const B1_FRAMES_PER_PHASE: usize = 300;
pub const B2_LUTS: usize = 200;
pub const B2_DFFS: usize = 200;
pub const B2_OPS: usize = 600;
pub const B2_INPUTS: usize = 10;
pub const B2_CYCLES: u64 = 10_000;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct BenchmarkCounts {
    pub luts: usize,
    pub dffs: usize,
    pub p0_ops: usize,
    pub inputs: usize,
    pub outputs: usize,
    pub constants: usize,
    pub submodules: usize,
    pub clocks: usize,
    pub nodes: usize,
    pub wires: usize,
}

impl BenchmarkCounts {
    pub fn of(project: &Project) -> Self {
        let graph = &project.graphs[&project.root];
        let mut counts = Self {
            nodes: graph.nodes.len(),
            wires: graph.wires.len(),
            ..Self::default()
        };
        for node in graph.nodes.values() {
            match node.kind {
                NodeKind::Lut => counts.luts += 1,
                NodeKind::Dff => counts.dffs += 1,
                NodeKind::Input => counts.inputs += 1,
                NodeKind::Output => counts.outputs += 1,
                NodeKind::Const => counts.constants += 1,
                NodeKind::Submodule(_) => counts.submodules += 1,
                NodeKind::Clock => counts.clocks += 1,
                NodeKind::Add
                | NodeKind::Sub
                | NodeKind::And
                | NodeKind::Or
                | NodeKind::Xor
                | NodeKind::Not
                | NodeKind::LogicNot
                | NodeKind::Mux
                | NodeKind::Slice
                | NodeKind::Concat
                | NodeKind::Resize => counts.p0_ops += 1,
                NodeKind::Reset
                | NodeKind::Enable
                | NodeKind::Mul
                | NodeKind::Shl
                | NodeKind::Shr
                | NodeKind::Eq
                | NodeKind::Neq
                | NodeKind::Lt
                | NodeKind::Le
                | NodeKind::Gt
                | NodeKind::Ge
                | NodeKind::Bram
                | NodeKind::Dsp => {}
            }
        }
        counts
    }
}

pub fn b1_project() -> Project {
    let mut b = FixtureBuilder::new("benchmark_b1");
    let child = b.add_graph("benchmark_b1_child");
    let child_in = b.boundary(
        child,
        NodeKind::Input,
        "d",
        verilite_core::PortKind::Data,
        1,
    );
    let child_out = b.boundary(
        child,
        NodeKind::Output,
        "q",
        verilite_core::PortKind::Data,
        1,
    );
    b.connect(child, child_in, child_out, 0);

    let inputs: Vec<_> = (0..100)
        .map(|i| {
            b.boundary(
                0,
                NodeKind::Input,
                &format!("in{i}"),
                verilite_core::PortKind::Data,
                1,
            )
        })
        .collect();
    let outputs: Vec<_> = (0..100)
        .map(|i| {
            b.boundary(
                0,
                NodeKind::Output,
                &format!("out{i}"),
                verilite_core::PortKind::Data,
                1,
            )
        })
        .collect();
    let constants: Vec<_> = (0..100)
        .map(|i| {
            b.node(
                0,
                NodeKind::Const,
                &format!("const{i}"),
                PrimitiveParams::Const(LogicVec::from_slice(&[Logic4::Zero])),
            )
        })
        .collect();
    let luts: Vec<_> = (0..200)
        .map(|i| {
            b.node(
                0,
                NodeKind::Lut,
                &format!("lut{i}"),
                PrimitiveParams::Lut {
                    n_inputs: 2,
                    table: vec![Logic4::Zero, Logic4::One, Logic4::One, Logic4::Zero],
                },
            )
        })
        .collect();
    let dffs: Vec<_> = (0..200)
        .map(|i| {
            b.node(
                0,
                NodeKind::Dff,
                &format!("dff{i}"),
                PrimitiveParams::Dff {
                    edge: Edge::Posedge,
                    reset: ResetKind::None,
                    enable: false,
                    init: LogicVec::from_slice(&[Logic4::X]),
                    reset_value: None,
                },
            )
        })
        .collect();
    let ops: Vec<_> = (0..200)
        .map(|i| b.node(0, NodeKind::Mux, &format!("mux{i}"), PrimitiveParams::None))
        .collect();
    let submodules: Vec<_> = (0..100)
        .map(|i| {
            b.node(
                0,
                NodeKind::Submodule(verilite_core::SubmoduleRef { graph: child }),
                &format!("sub{i}"),
                PrimitiveParams::None,
            )
        })
        .collect();

    let mut sources = constants;
    sources.extend(inputs.iter().copied());
    sources.extend(luts.iter().copied());
    sources.extend(dffs.iter().copied());
    sources.extend(ops.iter().copied());
    sources.extend(submodules.iter().copied());

    let mut destinations = Vec::new();
    for &node in &luts {
        destinations.push((node, 0));
        destinations.push((node, 1));
    }
    for &node in &dffs {
        destinations.push((node, 0));
    }
    for &node in &ops {
        destinations.extend([(node, 0), (node, 1), (node, 2)]);
    }
    destinations.extend(outputs.iter().map(|&node| (node, 0)));
    destinations.extend(submodules.iter().map(|&node| (node, 0)));
    assert_eq!(destinations.len(), 1400);

    for (i, &(to, input)) in destinations.iter().enumerate() {
        let mut from = sources[i % sources.len()];
        if from == to {
            from = sources[(i + 1) % sources.len()];
        }
        b.connect(0, from, to, input);
    }
    for i in 0..(B1_WIRES - destinations.len()) {
        let (to, input) = destinations[i % destinations.len()];
        let mut from = sources[(i * 17 + 3) % sources.len()];
        if from == to {
            from = sources[(i * 17 + 4) % sources.len()];
        }
        b.connect(0, from, to, input);
    }

    let mut project = b.build();
    let graph = project.graphs.get_mut(&0).unwrap();
    let mut node_ids: Vec<_> = graph.nodes.keys().copied().collect();
    node_ids.sort_unstable();
    for (index, node) in node_ids.into_iter().enumerate() {
        let column = index % 40;
        let row = index / 40;
        graph
            .layout
            .positions
            .insert(node, [column as f32 * 260.0, row as f32 * 220.0]);
    }
    graph.rebuild_name_index();
    project
}

pub fn b2_project() -> Project {
    let mut b = FixtureBuilder::new("benchmark_b2");
    let clock = b.node(0, NodeKind::Clock, "clk", PrimitiveParams::None);
    let inputs: Vec<_> = (0..B2_INPUTS)
        .map(|i| {
            b.boundary(
                0,
                NodeKind::Input,
                &format!("in{i}"),
                verilite_core::PortKind::Data,
                1,
            )
        })
        .collect();
    let output = b.boundary(0, NodeKind::Output, "out", verilite_core::PortKind::Data, 1);
    let mut previous = inputs[0];

    for stage in 0..B2_DFFS {
        let input = inputs[stage % B2_INPUTS];
        let add = b.node(
            0,
            NodeKind::Add,
            &format!("add{stage}"),
            PrimitiveParams::None,
        );
        let xor = b.node(
            0,
            NodeKind::Xor,
            &format!("xor{stage}"),
            PrimitiveParams::None,
        );
        let and = b.node(
            0,
            NodeKind::And,
            &format!("and{stage}"),
            PrimitiveParams::None,
        );
        let lut = b.node(
            0,
            NodeKind::Lut,
            &format!("lut{stage}"),
            PrimitiveParams::Lut {
                n_inputs: 2,
                table: vec![Logic4::Zero, Logic4::One, Logic4::One, Logic4::Zero],
            },
        );
        let dff = b.node(
            0,
            NodeKind::Dff,
            &format!("dff{stage}"),
            PrimitiveParams::Dff {
                edge: Edge::Posedge,
                reset: ResetKind::None,
                enable: false,
                init: LogicVec::from_slice(&[Logic4::X]),
                reset_value: None,
            },
        );
        b.connect(0, previous, add, 0);
        b.connect(0, input, add, 1);
        b.connect(0, add, xor, 0);
        b.connect(0, previous, xor, 1);
        b.connect(0, xor, and, 0);
        b.connect(0, previous, and, 1);
        b.connect(0, and, lut, 0);
        b.connect(0, xor, lut, 1);
        b.connect(0, lut, dff, 0);
        b.connect(0, clock, dff, 1);
        previous = dff;
    }
    b.connect(0, previous, output, 0);

    let mut project = b.build();
    project.stimulus.clock.insert(
        InstancePath::root("clk"),
        ClockStimulus {
            period_cycles: 1,
            primary: true,
            running: true,
        },
    );
    let graph = project.graphs.get_mut(&0).unwrap();
    let mut node_ids: Vec<_> = graph.nodes.keys().copied().collect();
    node_ids.sort_unstable();
    for (index, node) in node_ids.into_iter().enumerate() {
        let column = index % 50;
        let row = index / 50;
        graph
            .layout
            .positions
            .insert(node, [column as f32 * 180.0, row as f32 * 90.0]);
    }
    graph.rebuild_name_index();
    project
}

pub fn b2_stimulus() -> StimulusVector {
    StimulusVector {
        events: (0..B2_CYCLES)
            .map(|cycle| StimulusEvent {
                tick: cycle * 2,
                path: InstancePath::root(format!("in{}", cycle % B2_INPUTS as u64)),
                value: LogicVec::from_slice(&[if (cycle / B2_INPUTS as u64).is_multiple_of(2) {
                    Logic4::One
                } else {
                    Logic4::Zero
                }]),
                line: cycle as usize + 1,
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn b1_has_the_required_shape() {
        let project = b1_project();
        assert_eq!(
            BenchmarkCounts::of(&project),
            BenchmarkCounts {
                luts: 200,
                dffs: 200,
                p0_ops: 200,
                inputs: 100,
                outputs: 100,
                constants: 100,
                submodules: 100,
                clocks: 0,
                nodes: B1_NODES,
                wires: B1_WIRES,
            }
        );
        let json = project.to_json().unwrap();
        assert_eq!(Project::from_json(&json).unwrap().project, project);
    }

    #[test]
    fn b2_has_the_required_pipeline_and_input_rate() {
        let project = b2_project();
        let counts = BenchmarkCounts::of(&project);
        assert_eq!(counts.luts, B2_LUTS);
        assert_eq!(counts.dffs, B2_DFFS);
        assert_eq!(counts.p0_ops, B2_OPS);
        assert_eq!(counts.inputs, B2_INPUTS);
        assert_eq!(counts.outputs, 1);
        assert_eq!(counts.clocks, 1);
        assert_eq!(counts.nodes, B2_LUTS + B2_DFFS + B2_OPS + B2_INPUTS + 2);
        assert_eq!(counts.wires, 2001);
        let vector = b2_stimulus();
        assert_eq!(vector.events.len(), B2_CYCLES as usize);
        for cycle in 0..B2_CYCLES {
            assert_eq!(vector.events[cycle as usize].tick, cycle * 2);
        }
        let json = project.to_json().unwrap();
        assert_eq!(Project::from_json(&json).unwrap().project, project);
    }

    #[test]
    fn committed_json_matches_the_generators() {
        assert_eq!(
            include_str!("../benches/data/b1.json").replace("\r\n", "\n"),
            b1_project().to_json().unwrap()
        );
        assert_eq!(
            include_str!("../benches/data/b2.json").replace("\r\n", "\n"),
            b2_project().to_json().unwrap()
        );
    }

    #[test]
    fn b2_lowers_and_advances() {
        let project = b2_project();
        let netlist = verilite_core::lower_to_flat(&project, project.root).unwrap();
        let mut sim =
            verilite_sim::Simulator::new(netlist, verilite_sim::SimConfig::default()).unwrap();
        sim.load_stimulus_vector(b2_stimulus()).unwrap();
        for _ in 0..32 {
            sim.step_cycle().unwrap();
        }
        assert_eq!(sim.time().cycle, Some(32));
    }
}
