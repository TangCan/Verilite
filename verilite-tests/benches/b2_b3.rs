use std::hint::black_box;

use criterion::{criterion_group, criterion_main, BatchSize, Criterion};
use verilite_core::{lower_to_flat, Project};
use verilite_sim::{SimConfig, Simulator, TimeCursor};
use verilite_tests::benchmark::{b2_project, b2_stimulus, B2_CYCLES};

const B2_JSON: &str = include_str!("data/b2.json");

fn run_b2(
    netlist: verilite_core::FlatNetlist,
    stimulus: verilite_core::StimulusVector,
) -> TimeCursor {
    let mut sim = Simulator::new(netlist, SimConfig::default()).unwrap();
    sim.load_stimulus_vector(stimulus).unwrap();
    for _ in 0..B2_CYCLES {
        black_box(sim.step_cycle().unwrap());
        black_box(sim.drain_events());
    }
    sim.time()
}

fn benchmark(c: &mut Criterion) {
    let project = b2_project();
    let netlist = lower_to_flat(&project, project.root).unwrap();
    let stimulus = b2_stimulus();
    c.bench_function("B2 simulation/10000 cycles", |b| {
        b.iter_batched(
            || (netlist.clone(), stimulus.clone()),
            |(netlist, stimulus)| black_box(run_b2(netlist, stimulus)),
            BatchSize::SmallInput,
        )
    });

    c.bench_function("B3 project load", |b| {
        b.iter(|| black_box(Project::from_json(black_box(B2_JSON)).unwrap()))
    });
}

criterion_group!(benches, benchmark);
criterion_main!(benches);
