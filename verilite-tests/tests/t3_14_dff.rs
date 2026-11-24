use std::collections::BTreeMap;
use std::path::PathBuf;

use verilite_core::{DiagCode, GraphId, PrimitiveParams, ResetKind, Severity};
use verilite_emit::emit;
use verilite_frontend::{import, ImportError};

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/verilog")
        .join(name)
}

type PortShape = (String, String, u32, String);
type NodeShape = (String, String, Vec<PortShape>);
type StructuralShape = BTreeMap<NodeShape, usize>;

fn shape(graph: &verilite_core::CircuitGraph) -> StructuralShape {
    let mut result = BTreeMap::new();
    for node in graph.nodes.values() {
        let ports = node
            .ports
            .iter()
            .map(|id| {
                let port = &graph.ports[id];
                (
                    port.name.clone(),
                    format!("{:?}", port.direction),
                    port.width,
                    format!("{:?}", port.kind),
                )
            })
            .collect();
        let name = if node.kind == verilite_core::NodeKind::Dff {
            String::new()
        } else {
            node.name.clone()
        };
        *result
            .entry((format!("{:?}", node.kind), name, ports))
            .or_default() += 1;
    }
    result
}

fn round_trip(name: &str) {
    let original = import(&fixture(name)).unwrap();
    assert!(original
        .diagnostics
        .iter()
        .all(|d| d.severity != Severity::Error));
    let text = emit(&original.project, 0).unwrap();
    assert!(text.contains("reg ["));
    assert!(text.contains("always @("));
    let path = std::env::temp_dir().join(format!("verilite-t3-14-{name}-{}.v", std::process::id()));
    std::fs::write(&path, text).unwrap();
    let loaded = import(&path).unwrap_or_else(|error| panic!("{name}: {error:?}"));
    std::fs::remove_file(path).unwrap();
    assert!(loaded
        .diagnostics
        .iter()
        .all(|d| d.severity != Severity::Error));
    let before = &original.project.graphs[&GraphId::default()];
    let after = &loaded.project.graphs[&GraphId::default()];
    assert_eq!(shape(before), shape(after), "{name}");
    assert_eq!(before.wires.len(), after.wires.len(), "{name}");
}

#[test]
fn v3_counter_initial_value_round_trips() {
    round_trip("V3_counter4.v");
}

#[test]
fn v4_shift_register_sync_reset_round_trips() {
    round_trip("V4_shift8.v");
}

#[test]
fn async_reset_export_is_readable_but_rejected_by_import_validation() {
    for edge in [verilite_core::Edge::Posedge, verilite_core::Edge::Negedge] {
        let mut project = import(&fixture("V4_shift8.v")).unwrap().project;
        let graph = project.graphs.get_mut(&GraphId::default()).unwrap();
        let node = graph
            .nodes
            .values_mut()
            .find(|node| node.kind == verilite_core::NodeKind::Dff)
            .unwrap();
        let PrimitiveParams::Dff {
            edge: current_edge,
            reset,
            ..
        } = &mut node.params
        else {
            unreachable!();
        };
        *current_edge = edge;
        *reset = ResetKind::Async;
        let text = emit(&project, 0).expect("async export must remain readable");
        assert!(text.contains(" or posedge "), "{text}");
        let name = format!("verilite-t3-07-{:?}-{}.v", edge, std::process::id());
        let path = std::env::temp_dir().join(name);
        std::fs::write(&path, text).unwrap();
        let error = import(&path).expect_err("async import must be rejected");
        std::fs::remove_file(path).unwrap();
        match error {
            ImportError::Validate(diagnostics) => {
                assert_eq!(diagnostics.len(), 1);
                assert_eq!(diagnostics[0].code, DiagCode::ParamInvalid);
                assert_eq!(diagnostics[0].severity, Severity::Error);
                assert!(diagnostics[0].source.is_some());
            }
            other => panic!("async reset must fail validation, got {other:?}"),
        }
    }
}
