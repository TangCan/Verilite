use std::collections::BTreeMap;
use std::path::PathBuf;

use verilite_core::{GraphId, Severity};
use verilite_emit::emit;
use verilite_frontend::import;

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/verilog")
        .join(name)
}

fn shape(
    graph: &verilite_core::CircuitGraph,
) -> BTreeMap<(String, String, Vec<(String, String, u32, String)>), usize> {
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
