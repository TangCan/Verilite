//! T3-19（003 T3-19 / 001 §9.3.1）：Lut 导出回读后逐真值表向量比较功能与仿真变化点。

use verilite_core::{lower_to_flat, InstancePath, Logic4, LogicVec, Project};
use verilite_sim::{SimConfig, Simulator};
use verilite_tests::fixture::{fixture_path, lut_fixtures};
use verilite_tests::roundtrip::{assert_project_json_stable, export_and_import, load_fixture};

fn stimulate(mut project: Project, index: u32, n_inputs: u8) -> Project {
    for input in 0..n_inputs {
        let bit = if (index >> (n_inputs - 1 - input)) & 1 == 1 {
            Logic4::One
        } else {
            Logic4::Zero
        };
        project.stimulus.inputs.insert(
            InstancePath::root(format!("in{input}")),
            LogicVec::from_slice(&[bit]),
        );
    }
    project
}

fn output_trace(project: &Project, context: &str) -> Vec<(u64, LogicVec)> {
    let flat = lower_to_flat(project, project.root).unwrap_or_else(|error| {
        panic!("{context} should lower: {error:?}");
    });
    let mut sim = Simulator::new(flat, SimConfig::default())
        .unwrap_or_else(|error| panic!("{context} should simulate: {error:?}"));
    let net = sim
        .signal_of_port(&InstancePath::root("y"), 0)
        .unwrap_or_else(|| panic!("{context} should expose output y"));
    let value = sim.query_signal(net).clone();
    let changes = sim.query_waveform(net).changes.to_vec();
    assert!(
        !changes.is_empty(),
        "{context} should record power-up output"
    );
    assert_eq!(
        changes.last().map(|(_, value)| value),
        Some(&value),
        "{context} waveform should end at the current value"
    );
    assert_eq!(value.width, 1, "{context} output width");
    changes
}

#[test]
fn catalog_has_three_distinct_lut_tables_and_shapes() {
    let fixtures = lut_fixtures();
    assert_eq!(fixtures.len(), 3);
    assert_eq!(
        fixtures
            .iter()
            .map(|fixture| (
                fixture.kind,
                fixture.name,
                fixture.project.to_json().unwrap()
            ))
            .collect::<std::collections::HashSet<_>>()
            .len(),
        3
    );

    let tables: Vec<_> = fixtures
        .iter()
        .map(|fixture| {
            let graph = &fixture.project.graphs[&fixture.project.root];
            let lut = graph
                .nodes
                .values()
                .find(|node| node.kind == verilite_core::NodeKind::Lut)
                .unwrap();
            let verilite_core::PrimitiveParams::Lut { n_inputs, table } = &lut.params else {
                unreachable!();
            };
            (*n_inputs, table.clone())
        })
        .collect();
    assert_eq!(tables[0], (2, vec![Logic4::Zero; 4]));
    assert_eq!(tables[1], (4, vec![Logic4::One; 16]));
    assert_eq!(tables[2].0, 6);
    assert_eq!(tables[2].1.len(), 64);
    assert!(tables[2].1.contains(&Logic4::Zero));
    assert!(tables[2].1.contains(&Logic4::One));
    assert_eq!(
        tables[2].1,
        (0u32..64)
            .map(|index| {
                if index.count_ones() % 2 == 0 {
                    Logic4::Zero
                } else {
                    Logic4::One
                }
            })
            .collect::<Vec<_>>()
    );
}

#[test]
fn every_lut_fixture_is_disk_backed_json_stable_and_round_trips() {
    for fixture in lut_fixtures() {
        assert_project_json_stable(&fixture.project);
        let path = fixture_path(fixture.kind, fixture.name);
        assert_eq!(
            std::fs::read_to_string(&path)
                .unwrap()
                .replace("\r\n", "\n"),
            fixture.project.to_json().unwrap(),
            "{} must match the deterministic constructor",
            path.display()
        );
        assert_eq!(
            load_fixture(fixture.kind, fixture.name).to_json().unwrap(),
            fixture.project.to_json().unwrap()
        );
        export_and_import(&fixture.project);
    }
}

#[test]
fn every_truth_table_vector_preserves_function_and_waveform() {
    for fixture in lut_fixtures() {
        let loaded = export_and_import(&fixture.project);
        let graph = &fixture.project.graphs[&fixture.project.root];
        let lut = graph
            .nodes
            .values()
            .find(|node| node.kind == verilite_core::NodeKind::Lut)
            .unwrap();
        let verilite_core::PrimitiveParams::Lut { n_inputs, table } = &lut.params else {
            unreachable!();
        };

        for index in 0..(1u32 << n_inputs) {
            let original = stimulate(fixture.project.clone(), index, *n_inputs);
            let imported = stimulate(loaded.project.clone(), index, *n_inputs);
            let original_trace =
                output_trace(&original, &format!("{} vector {index}", fixture.name));
            let imported_trace =
                output_trace(&imported, &format!("{} vector {index}", fixture.name));
            assert_eq!(
                imported_trace, original_trace,
                "{} vector {index}: output waveform differs",
                fixture.name
            );
            assert_eq!(
                imported_trace.last().unwrap().1.bits.as_slice(),
                &[table[index as usize]][..],
                "{} vector {index}: output differs from the truth table",
                fixture.name
            );
        }
    }
}
