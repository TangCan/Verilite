//! T3-20（003 T3-20 / 001 §9.3.1）：互逆 fixture 清单、成功分支、拒绝分支与缺口对账。

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicU64, Ordering};

use verilite_core::{
    DiagCode, Edge, GraphId, InstancePath, Logic4, LogicVec, NodeId, NodeKind, PortKind,
    PrimitiveParams, Project, ResetKind, Severity, SubmoduleRef,
};
use verilite_emit::emit::{emit, EmitError};
use verilite_frontend::{import, ImportError};
use verilite_tests::fixture::{fixture_path, lut_fixtures, structural_fixtures, FixtureBuilder};
use verilite_tests::roundtrip::{assert_round_trip, export_and_import};

static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(0);

fn all_fixtures() -> Vec<verilite_tests::fixture::StructuralFixture> {
    structural_fixtures()
        .into_iter()
        .chain(lut_fixtures())
        .collect()
}

fn disk_fixture_paths() -> BTreeSet<String> {
    let root = fixture_path("Input", "pass_through")
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf();
    let mut pending = vec![root.clone()];
    let mut files = BTreeSet::new();
    while let Some(dir) = pending.pop() {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                pending.push(path);
            } else {
                files.insert(
                    path.strip_prefix(&root)
                        .unwrap()
                        .to_string_lossy()
                        .replace('\\', "/"),
                );
            }
        }
    }
    files
}

fn expect_param_invalid(project: &Project, graph: GraphId, reason: &str) {
    match emit(project, graph) {
        Err(EmitError::ParamInvalid { reason: actual, .. }) => {
            assert!(
                actual.contains(reason),
                "expected {reason:?}, got {actual:?}"
            );
        }
        other => panic!("expected ParamInvalid containing {reason:?}, got {other:?}"),
    }
}

fn child_instance(builder: &mut FixtureBuilder, child: GraphId, name: &str) -> NodeId {
    builder.node(
        0,
        NodeKind::Submodule(SubmoduleRef { graph: child }),
        name,
        PrimitiveParams::None,
    )
}

fn import_rejection(project: &Project) {
    let text = emit(project, project.root).expect("async reset export must remain readable");
    assert!(text.contains(" or posedge "), "{text}");
    let id = NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!(
        "verilite-t3-20-async-{}-{id}.v",
        std::process::id()
    ));
    std::fs::write(&path, text).unwrap();
    let result = import(&path);
    std::fs::remove_file(path).unwrap();
    match result {
        Err(ImportError::Validate(diagnostics)) => {
            assert_eq!(diagnostics.len(), 1);
            assert_eq!(diagnostics[0].code, DiagCode::ParamInvalid);
            assert_eq!(diagnostics[0].severity, Severity::Error);
            assert!(diagnostics[0].source.is_some());
        }
        other => panic!("async reset import must fail validation, got {other:?}"),
    }
}

#[test]
fn catalog_has_exactly_34_distinct_sources_and_35_disk_files() {
    let fixtures = all_fixtures();
    assert_eq!(structural_fixtures().len(), 31);
    assert_eq!(lut_fixtures().len(), 3);
    assert_eq!(fixtures.len(), 34);

    let identities: BTreeSet<_> = fixtures
        .iter()
        .map(|fixture| (fixture.kind, fixture.name))
        .collect();
    assert_eq!(identities.len(), 34);
    let serialized: BTreeSet<_> = fixtures
        .iter()
        .map(|fixture| fixture.project.to_json().unwrap())
        .collect();
    assert_eq!(serialized.len(), 34, "distinct sources must not repeat");

    let mut counts = BTreeMap::new();
    for fixture in &fixtures {
        *counts.entry(fixture.kind).or_insert(0) += 1;
    }
    assert_eq!(
        counts,
        BTreeMap::from([
            ("Add", 1),
            ("And", 1),
            ("Concat", 1),
            ("Const", 1),
            ("Dff", 6),
            ("Eq", 1),
            ("Ge", 1),
            ("Gt", 1),
            ("Input", 1),
            ("Le", 1),
            ("LogicNot", 1),
            ("Lt", 1),
            ("Lut", 3),
            ("Mul", 1),
            ("Mux", 1),
            ("Neq", 1),
            ("Not", 1),
            ("Or", 1),
            ("Resize", 2),
            ("Shl", 1),
            ("Shr", 1),
            ("Slice", 1),
            ("Sub", 1),
            ("Submodule", 2),
            ("Xor", 1),
        ])
    );

    let expected_disk: BTreeSet<_> = fixtures
        .iter()
        .map(|fixture| format!("{}/{}.json", fixture.kind, fixture.name))
        .chain(std::iter::once("Output/pass_through.json".to_owned()))
        .collect();
    assert_eq!(expected_disk.len(), 35);
    assert_eq!(disk_fixture_paths(), expected_disk);
    assert_eq!(
        std::fs::read(fixture_path("Input", "pass_through")).unwrap(),
        std::fs::read(fixture_path("Output", "pass_through")).unwrap()
    );
}

#[test]
fn catalog_covers_26_subject_kinds_without_counting_support_nodes_as_fixtures() {
    let mut subjects: BTreeSet<_> = all_fixtures()
        .iter()
        .flat_map(|fixture| {
            if fixture.kind == "Input" {
                vec!["Input", "Output"]
            } else {
                vec![fixture.kind]
            }
        })
        .collect();
    assert_eq!(subjects.len(), 26);
    for excluded in ["Clock", "Reset", "Enable", "Bram", "Dsp"] {
        assert!(
            !subjects.remove(excluded),
            "{excluded} is not a fixture subject"
        );
    }
    assert!(subjects.contains("Lut"));

    let present: BTreeSet<_> = all_fixtures()
        .iter()
        .flat_map(|fixture| fixture.project.graphs.values())
        .flat_map(|graph| graph.nodes.values())
        .filter(|node| {
            !matches!(
                node.kind,
                NodeKind::Clock | NodeKind::Reset | NodeKind::Enable
            )
        })
        .map(|node| match node.kind {
            NodeKind::Submodule(_) => "Submodule".to_owned(),
            kind => format!("{kind:?}"),
        })
        .collect();
    let present_names: BTreeSet<_> = present.iter().map(String::as_str).collect();
    assert_eq!(present_names, subjects);
}

#[test]
fn all_34_distinct_fixtures_export_and_import_successfully() {
    for fixture in structural_fixtures() {
        assert_round_trip(&fixture.project);
    }
    for fixture in lut_fixtures() {
        export_and_import(&fixture.project);
    }
}

#[test]
fn non_inferable_port_kinds_have_decidable_param_invalid_branches() {
    let mut orphan = FixtureBuilder::new("orphan_control_root");
    let child = orphan.add_graph("orphan_control_child");
    orphan.boundary(child, NodeKind::Input, "control", PortKind::Clock, 1);
    let instance = child_instance(&mut orphan, child, "u_child");
    let control = orphan.boundary(0, NodeKind::Input, "control", PortKind::Data, 1);
    orphan.connect(0, control, instance, 0);
    expect_param_invalid(
        &orphan.build(),
        0,
        "boundary declares Clock, but its usage infers Data",
    );

    let mut conflict = FixtureBuilder::new("conflicting_control_root");
    let child = conflict.add_graph("conflicting_control_child");
    let control = conflict.boundary(child, NodeKind::Input, "control", PortKind::Clock, 1);
    let data = conflict.boundary(child, NodeKind::Input, "d", PortKind::Data, 1);
    let dff = conflict.node(
        child,
        NodeKind::Dff,
        "state",
        PrimitiveParams::Dff {
            edge: Edge::Posedge,
            reset: ResetKind::Sync,
            enable: false,
            init: LogicVec::from_slice(&[Logic4::Zero]),
            reset_value: None,
        },
    );
    conflict.connect(child, data, dff, 0);
    conflict.connect(child, control, dff, 1);
    conflict.connect(child, control, dff, 2);
    let instance = child_instance(&mut conflict, child, "u_child");
    let clock = conflict.node(0, NodeKind::Clock, "clk", PrimitiveParams::None);
    let root_data = conflict.boundary(0, NodeKind::Input, "d", PortKind::Data, 1);
    conflict.connect(0, clock, instance, 0);
    conflict.connect(0, root_data, instance, 1);
    expect_param_invalid(&conflict.build(), 0, "conflicting control uses");

    let mut output = FixtureBuilder::new("hidden_data_root");
    let child = output.add_graph("hidden_data_child");
    let clock = output.boundary(child, NodeKind::Input, "clk", PortKind::Clock, 1);
    let data = output.boundary(child, NodeKind::Input, "d", PortKind::Data, 1);
    let dff = output.node(
        child,
        NodeKind::Dff,
        "state",
        PrimitiveParams::Dff {
            edge: Edge::Posedge,
            reset: ResetKind::None,
            enable: false,
            init: LogicVec::from_slice(&[Logic4::Zero]),
            reset_value: None,
        },
    );
    let observed = output.boundary(child, NodeKind::Output, "observed", PortKind::Clock, 1);
    output.connect(child, data, dff, 0);
    output.connect(child, clock, dff, 1);
    output.connect(child, dff, observed, 0);
    let instance = child_instance(&mut output, child, "u_child");
    let root_clock = output.node(0, NodeKind::Clock, "clk", PrimitiveParams::None);
    let root_data = output.boundary(0, NodeKind::Input, "d", PortKind::Data, 1);
    let root_output = output.boundary(0, NodeKind::Output, "q", PortKind::Data, 1);
    output.connect(0, root_clock, instance, 0);
    output.connect(0, root_data, instance, 1);
    output.connect(0, instance, root_output, 0);
    expect_param_invalid(
        &output.build(),
        0,
        "non-Data outputs must be same-width passthroughs",
    );
}

#[test]
fn reachable_enable_boundary_reports_its_full_instance_path() {
    let mut b = FixtureBuilder::new("enable_root");
    let child = b.add_graph("enable_child");
    b.boundary(child, NodeKind::Input, "ce", PortKind::Enable, 1);
    child_instance(&mut b, child, "u_child");
    match emit(&b.build(), 0) {
        Err(EmitError::EnableBoundaryUnsupported { path }) => {
            assert_eq!(path, InstancePath(vec!["u_child".into(), "ce".into()]));
        }
        other => panic!("expected reachable Enable boundary rejection, got {other:?}"),
    }
}

#[test]
fn async_reset_dff_is_readable_but_import_rejects_param_invalid() {
    for edge in [Edge::Posedge, Edge::Negedge] {
        let mut b = FixtureBuilder::new("async_root");
        let clock = b.node(0, NodeKind::Clock, "clk", PrimitiveParams::None);
        let reset = b.node(0, NodeKind::Reset, "rst", PrimitiveParams::None);
        let data = b.boundary(0, NodeKind::Input, "d", PortKind::Data, 1);
        let dff = b.node(
            0,
            NodeKind::Dff,
            "state",
            PrimitiveParams::Dff {
                edge,
                reset: ResetKind::Async,
                enable: false,
                init: LogicVec::from_slice(&[Logic4::Zero]),
                reset_value: Some(LogicVec::from_slice(&[Logic4::One])),
            },
        );
        let out = b.boundary(0, NodeKind::Output, "q", PortKind::Data, 1);
        b.connect(0, data, dff, 0);
        b.connect(0, clock, dff, 1);
        b.connect(0, reset, dff, 2);
        b.connect(0, dff, out, 0);
        import_rejection(&b.build());
    }
}

#[test]
fn excluded_areas_remain_explicit_instead_of_masquerading_as_round_trips() {
    for fixture in all_fixtures() {
        for graph in fixture.project.graphs.values() {
            for node in graph.nodes.values() {
                assert!(!matches!(node.kind, NodeKind::Bram | NodeKind::Dsp));
                if let PrimitiveParams::Dff { reset, .. } = &node.params {
                    assert_ne!(*reset, ResetKind::Async);
                }
            }
        }
    }

    for (kind, params, width, module, marker) in [
        (
            NodeKind::Bram,
            PrimitiveParams::Bram {
                depth: 16,
                width: 8,
            },
            8,
            "verilite_bram_stub",
            "always @(posedge clk)",
        ),
        (
            NodeKind::Dsp,
            PrimitiveParams::Dsp { width: 8 },
            8,
            "verilite_dsp_stub",
            "assign result = a * b + c;",
        ),
    ] {
        let mut b = FixtureBuilder::new("stub_gap");
        let input = b.boundary(0, NodeKind::Input, "a", PortKind::Data, width);
        let stub = b.node(0, kind, "stub", params);
        let out = b.boundary(0, NodeKind::Output, "z", PortKind::Data, width);
        b.connect(0, input, stub, 0);
        b.connect(0, stub, out, 0);
        let text = emit(&b.build(), 0).unwrap();
        assert!(text.contains(&format!("module {module} #(")));
        let body = text
            .split(&format!("module {module} #("))
            .nth(1)
            .unwrap()
            .split("endmodule")
            .next()
            .unwrap();
        assert!(body.contains(marker), "{module}: {body}");
    }
}
