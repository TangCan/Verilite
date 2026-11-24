use std::collections::BTreeMap;
use std::path::PathBuf;

use verilite_core::{GraphId, NodeKind, Severity};
use verilite_emit::emit;
use verilite_frontend::import;

type PortShape = (String, String, u32, String);
type BoundaryShape = (String, String, u32, String);
type SubmoduleShape = (Vec<PortShape>, Vec<BoundaryShape>);

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/verilog")
        .join(name)
}

fn port_shape(graph: &verilite_core::CircuitGraph, port_id: verilite_core::PortId) -> PortShape {
    let port = &graph.ports[&port_id];
    (
        port.name.clone(),
        format!("{:?}", port.direction),
        port.width,
        format!("{:?}", port.kind),
    )
}

fn child_shape(project: &verilite_core::Project, graph: GraphId) -> Vec<BoundaryShape> {
    let child = &project.graphs[&graph];
    let mut ids: Vec<_> = child
        .nodes
        .iter()
        .filter(|(_, node)| matches!(node.kind, NodeKind::Input | NodeKind::Output))
        .map(|(id, _)| *id)
        .collect();
    ids.sort_unstable();
    ids.into_iter()
        .map(|id| {
            let node = &child.nodes[&id];
            let port = &child.ports[&node.ports[0]];
            (
                format!("{:?}", node.kind),
                node.name.clone(),
                port.width,
                format!("{:?}", port.kind),
            )
        })
        .collect()
}

fn submodules(project: &verilite_core::Project) -> BTreeMap<String, SubmoduleShape> {
    let root = &project.graphs[&GraphId::default()];
    root.nodes
        .values()
        .filter(|node| matches!(node.kind, NodeKind::Submodule(_)))
        .map(|node| {
            let NodeKind::Submodule(reference) = node.kind else {
                unreachable!();
            };
            let ports = node
                .ports
                .iter()
                .map(|port| port_shape(root, *port))
                .collect();
            (
                node.name.clone(),
                (ports, child_shape(project, reference.graph)),
            )
        })
        .collect()
}

#[test]
fn v5_named_submodule_connections_round_trip_with_widths_and_graph_shapes() {
    let original = import(&fixture("V5_two_level.v")).unwrap();
    let text = emit(&original.project, GraphId::default()).unwrap();
    for port in ["a", "y", "clk", "d", "q"] {
        assert!(
            text.contains(&format!(".{port}(")),
            "missing .{port}: {text}"
        );
    }
    assert_eq!(text.matches("module ").count(), 3, "{text}");

    let path = std::env::temp_dir().join(format!("verilite-t3-16-v5-{}.v", std::process::id()));
    std::fs::write(&path, &text).unwrap();
    let loaded = import(&path).unwrap_or_else(|error| panic!("{error:?}\n{text}"));
    std::fs::remove_file(path).unwrap();

    assert!(loaded
        .diagnostics
        .iter()
        .all(|diagnostic| diagnostic.severity != Severity::Error));
    assert_eq!(loaded.project.graphs.len(), original.project.graphs.len());
    assert_eq!(submodules(&original.project), submodules(&loaded.project));
}
