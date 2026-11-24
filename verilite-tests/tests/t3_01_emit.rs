use std::collections::BTreeMap;
use std::path::PathBuf;

use verilite_core::{GraphId, Severity};
use verilite_emit::emit;
use verilite_frontend::{import, ImportError};

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/verilog")
        .join(name)
}

fn round_trip(name: &str) {
    let original = import(&fixture(name)).unwrap_or_else(|e| panic!("{name}: {e:?}"));
    assert!(original
        .diagnostics
        .iter()
        .all(|d| d.severity != Severity::Error));
    let text = emit(&original.project, 0).expect("export should succeed");
    assert_eq!(text, emit(&original.project, 0).expect("repeat export"));

    let path = std::env::temp_dir().join(format!("verilite-t3-01-{name}-{}.v", std::process::id()));
    std::fs::write(&path, &text).expect("write exported Verilog");
    let loaded = import(&path).unwrap_or_else(|e| panic!("{name} round trip: {e:?}"));
    std::fs::remove_file(path).expect("remove exported Verilog");
    assert!(loaded
        .diagnostics
        .iter()
        .all(|d| d.severity != Severity::Error));

    let before = &original.project.graphs[&GraphId::default()];
    let after = &loaded.project.graphs[&GraphId::default()];
    assert_eq!(shape(before), shape(after), "{name}");
    assert_eq!(before.wires.len(), after.wires.len(), "{name}");
}

fn shape(graph: &verilite_core::CircuitGraph) -> BTreeMap<(String, String, u32, String), usize> {
    let mut result = BTreeMap::new();
    for node in graph.nodes.values() {
        let ports: Vec<_> = node
            .ports
            .iter()
            .map(|id| {
                let p = &graph.ports[id];
                (p.name.clone(), p.direction, p.width, p.kind)
            })
            .collect();
        *result
            .entry((
                format!("{:?}", node.kind),
                node.name.clone(),
                0,
                String::new(),
            ))
            .or_default() += 1;
        for (name, direction, width, kind) in ports {
            *result
                .entry((
                    format!("{:?}", node.kind),
                    name,
                    width,
                    format!("{direction:?}/{kind:?}"),
                ))
                .or_default() += 1;
        }
    }
    result
}

#[test]
fn v1_half_adder_exports_and_imports_with_the_same_node_and_port_shapes() {
    round_trip("V1_half_adder.v");
}

#[test]
fn exported_text_is_byte_stable_across_repeated_calls() {
    let loaded = import(&fixture("V1_half_adder.v")).unwrap();
    let first = emit(&loaded.project, 0).unwrap();
    for _ in 0..20 {
        assert_eq!(first, emit(&loaded.project, 0).unwrap());
    }
}

#[test]
fn public_error_type_identifies_an_unknown_graph() {
    let loaded = import(&fixture("V1_half_adder.v")).unwrap();
    assert!(matches!(
        emit(&loaded.project, 99),
        Err(verilite_emit::EmitError::UnknownGraph(99))
    ));
}

#[test]
fn v1_preserves_logic_and_submodule_nodes_without_optimization() {
    let loaded = import(&fixture("V1_half_adder.v")).unwrap();
    let counts = |graph: &verilite_core::CircuitGraph| {
        let mut counts = BTreeMap::new();
        for node in graph.nodes.values() {
            *counts.entry(format!("{:?}", node.kind)).or_insert(0usize) += 1;
        }
        counts
    };
    let before = counts(&loaded.project.graphs[&0]);
    assert_eq!(before["Submodule(SubmoduleRef { graph: 1 })"], 1);
    let text = emit(&loaded.project, 0).unwrap();
    assert!(text.contains("v1_nand_cell u_cell (.a("));
    let path = std::env::temp_dir().join(format!("verilite-t3-01-shapes-{}.v", std::process::id()));
    std::fs::write(&path, text).unwrap();
    let back = import(&path).unwrap_or_else(|e: ImportError| panic!("{e:?}"));
    std::fs::remove_file(path).unwrap();
    assert_eq!(before, counts(&back.project.graphs[&0]));
}
