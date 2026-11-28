use std::collections::BTreeSet;

use verilite_core::{
    Edge, Logic4, NodeKind, PortKind, PrimitiveParams, Project, ResetKind, ResizeMode,
};
use verilite_tests::fixture::{fixture_path, structural_fixtures};
use verilite_tests::roundtrip::{
    assert_output_copy, assert_project_json_stable, assert_projects_equivalent, assert_round_trip,
    load_fixture,
};

#[test]
fn catalog_has_31_distinct_sources_covering_25_graph_equivalence_kinds() {
    let fixtures = structural_fixtures();
    assert_eq!(fixtures.len(), 31);

    let sources: BTreeSet<_> = fixtures
        .iter()
        .map(|fixture| (fixture.kind, fixture.name))
        .collect();
    assert_eq!(sources.len(), 31);
    let serialized: BTreeSet<_> = fixtures
        .iter()
        .map(|fixture| fixture.project.to_json().unwrap())
        .collect();
    assert_eq!(
        serialized.len(),
        31,
        "fixture sources must not be duplicated"
    );

    let mut tested: BTreeSet<_> = fixtures
        .iter()
        .flat_map(|fixture| {
            if fixture.kind == "Input" {
                vec!["Input", "Output"]
            } else {
                vec![fixture.kind]
            }
        })
        .collect();
    let expected = BTreeSet::from([
        "Add",
        "And",
        "Concat",
        "Const",
        "Dff",
        "Eq",
        "Ge",
        "Gt",
        "Input",
        "Le",
        "LogicNot",
        "Lt",
        "Mul",
        "Mux",
        "Neq",
        "Not",
        "Or",
        "Output",
        "Resize",
        "Shl",
        "Shr",
        "Slice",
        "Sub",
        "Submodule",
        "Xor",
    ]);
    assert_eq!(tested, expected);
    for excluded in ["Clock", "Reset", "Enable", "Bram", "Dsp", "Lut"] {
        assert!(
            !tested.remove(excluded),
            "{excluded} must not be a tested kind"
        );
    }
}

#[test]
fn exclusions_do_not_masquerade_as_functional_round_trips() {
    for fixture in structural_fixtures() {
        for graph in fixture.project.graphs.values() {
            for node in graph.nodes.values() {
                assert!(!matches!(
                    node.kind,
                    NodeKind::Bram | NodeKind::Dsp | NodeKind::Lut
                ));
                if let PrimitiveParams::Dff { reset, .. } = &node.params {
                    assert_ne!(*reset, ResetKind::Async);
                }
            }
        }
    }

    let dff_clock_count = structural_fixtures()
        .iter()
        .filter(|fixture| fixture.kind == "Dff")
        .flat_map(|fixture| fixture.project.graphs.values())
        .flat_map(|graph| graph.nodes.values())
        .filter(|node| node.kind == NodeKind::Clock)
        .count();
    assert_eq!(
        dff_clock_count, 6,
        "auxiliary Clock nodes still participate"
    );
}

#[test]
fn every_structural_fixture_is_disk_backed_json_stable_and_round_trips() {
    for fixture in structural_fixtures() {
        let path = fixture_path(fixture.kind, fixture.name);
        assert_eq!(
            std::fs::read_to_string(&path)
                .unwrap()
                .replace("\r\n", "\n"),
            fixture.project.to_json().unwrap(),
            "{} must match the deterministic constructor",
            path.display()
        );
        let loaded = load_fixture(fixture.kind, fixture.name);
        assert_projects_equivalent(&fixture.project, &loaded);
        assert_project_json_stable(&loaded);
        assert_round_trip(&loaded);
        if fixture.kind == "Input" {
            assert_output_copy("Input", "Output", fixture.name);
        }
    }
}

#[test]
fn dff_fixtures_cover_four_forms_and_two_normalization_cases() {
    let fixtures: Vec<_> = structural_fixtures()
        .into_iter()
        .filter(|fixture| fixture.kind == "Dff")
        .collect();
    assert_eq!(fixtures.len(), 6);

    let mut forms = Vec::new();
    let mut known_init = 0;
    let mut explicit_reset_value = 0;
    for fixture in fixtures {
        let node = fixture.project.graphs[&fixture.project.root]
            .nodes
            .values()
            .find(|node| node.kind == NodeKind::Dff)
            .unwrap();
        let PrimitiveParams::Dff {
            edge,
            reset,
            init,
            reset_value,
            ..
        } = &node.params
        else {
            unreachable!();
        };
        if !forms.contains(&(*edge, *reset)) {
            forms.push((*edge, *reset));
        }
        if !init.bits.iter().all(|bit| *bit == Logic4::X) {
            known_init += 1;
        }
        if reset_value.is_some() {
            explicit_reset_value += 1;
        }
    }
    assert_eq!(forms.len(), 4);
    for form in [
        (Edge::Posedge, ResetKind::None),
        (Edge::Posedge, ResetKind::Sync),
        (Edge::Negedge, ResetKind::None),
        (Edge::Negedge, ResetKind::Sync),
    ] {
        assert!(forms.contains(&form), "missing Dff form {form:?}");
    }
    assert_eq!(known_init, 2);
    assert_eq!(explicit_reset_value, 1);
}

#[test]
fn resize_fixtures_cover_zero_extension_and_truncation() {
    let modes: Vec<_> = structural_fixtures()
        .into_iter()
        .filter(|fixture| fixture.kind == "Resize")
        .map(|fixture| {
            fixture.project.graphs[&fixture.project.root]
                .nodes
                .values()
                .find(|node| node.kind == NodeKind::Resize)
                .and_then(|node| match &node.params {
                    PrimitiveParams::Resize { mode, .. } => Some(*mode),
                    _ => None,
                })
                .unwrap()
        })
        .collect();
    assert_eq!(modes.len(), 2);
    assert!(modes.contains(&ResizeMode::ZeroExtend));
    assert!(modes.contains(&ResizeMode::Truncate));
}

#[test]
fn clock_submodule_fixture_preserves_the_clock_port_kind() {
    let project: Project = structural_fixtures()
        .into_iter()
        .find(|fixture| fixture.name == "submodule_clock")
        .unwrap()
        .project;
    let loaded = assert_round_trip(&project);
    let root = &loaded.project.graphs[&loaded.project.root];
    let instance = root
        .nodes
        .values()
        .find(|node| matches!(node.kind, NodeKind::Submodule(_)))
        .unwrap();
    let clock = instance
        .ports
        .iter()
        .map(|port| &root.ports[port])
        .find(|port| port.name == "clk")
        .unwrap();
    assert_eq!(clock.kind, PortKind::Clock);
}
