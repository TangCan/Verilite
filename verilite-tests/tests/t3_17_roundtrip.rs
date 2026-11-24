use std::collections::{HashMap, HashSet};

use verilite_core::{
    CircuitGraph, LayoutData, NodeKind, PortKind, PrimitiveParams, Project, SubmoduleRef,
};
use verilite_tests::fixture::{pass_through_project, FixtureBuilder};
use verilite_tests::roundtrip::{
    assert_output_copy, assert_project_json_stable, assert_projects_equivalent, assert_round_trip,
    load_fixture, projects_equivalent,
};

#[test]
fn fixture_construction_is_deterministic() {
    assert_eq!(
        pass_through_project().to_json().unwrap(),
        pass_through_project().to_json().unwrap()
    );
}

#[test]
fn input_and_output_directories_share_one_byte_identical_fixture() {
    assert_output_copy("Input", "Output", "pass_through");
    let constructed = pass_through_project();
    let loaded = load_fixture("Input", "pass_through");
    assert_projects_equivalent(&constructed, &loaded);
}

#[test]
fn input_output_fixture_round_trips_with_node_and_wire_bijections() {
    let project = load_fixture("Input", "pass_through");
    let loaded = assert_round_trip(&project);
    let graph = &loaded.project.graphs[&loaded.project.root];
    assert_eq!(graph.nodes.len(), 2);
    assert_eq!(graph.wires.len(), 1);
}

#[test]
fn project_json_save_load_save_is_byte_stable() {
    assert_project_json_stable(&load_fixture("Input", "pass_through"));
}

#[test]
fn graph_equivalence_ignores_names_layout_and_all_ids() {
    let original = pass_through_project();
    let mut changed = original.clone();
    changed = offset_ids(changed);
    let graph = changed.graphs.get_mut(&changed.root).unwrap();
    for node in graph.nodes.values_mut() {
        node.name.push_str("_renamed");
    }
    graph.rebuild_name_index();
    graph.layout = LayoutData {
        positions: HashMap::from([(0, [10.0, 20.0]), (1, [30.0, 40.0])]),
        collapsed: HashSet::from([0]),
        viewport: verilite_core::Viewport {
            center: [5.0, 6.0],
            scale: 2.0,
        },
        bookmarks: Vec::new(),
    };
    assert!(projects_equivalent(&original, &changed));
}

#[test]
fn graph_equivalence_rejects_port_param_and_wire_changes() {
    let original = pass_through_project();

    let mut port = original.clone();
    port.graphs
        .get_mut(&port.root)
        .unwrap()
        .ports
        .values_mut()
        .find(|port| port.width == 4)
        .unwrap()
        .width = 8;
    assert!(!projects_equivalent(&original, &port));

    let mut params = original.clone();
    let input = params.graphs[&params.root]
        .nodes
        .iter()
        .find(|(_, node)| node.kind == NodeKind::Input)
        .map(|(id, _)| *id)
        .unwrap();
    params
        .graphs
        .get_mut(&params.root)
        .unwrap()
        .nodes
        .get_mut(&input)
        .unwrap()
        .params = PrimitiveParams::Boundary {
        port_kind: PortKind::Clock,
    };
    assert!(!projects_equivalent(&original, &params));

    let mut wire = original.clone();
    wire.graphs
        .get_mut(&wire.root)
        .unwrap()
        .wires
        .values_mut()
        .next()
        .unwrap()
        .width = 8;
    assert!(!projects_equivalent(&original, &wire));
}

#[test]
fn submodule_comparison_recurses_and_checks_graph_names() {
    let mut b = FixtureBuilder::new("top");
    let child = b.add_graph("child");
    let child_input = b.boundary(child, NodeKind::Input, "d", PortKind::Data, 4);
    let child_output = b.boundary(child, NodeKind::Output, "q", PortKind::Data, 4);
    b.connect(child, child_input, child_output, 0);

    let input = b.boundary(0, NodeKind::Input, "a", PortKind::Data, 4);
    let instance = b.node(
        0,
        NodeKind::Submodule(SubmoduleRef { graph: child }),
        "u_child",
        PrimitiveParams::None,
    );
    let output = b.boundary(0, NodeKind::Output, "z", PortKind::Data, 4);
    b.connect(0, input, instance, 0);
    b.connect(0, instance, output, 0);
    let project = b.build();
    assert!(projects_equivalent(&project, &project));

    let mut renamed = project.clone();
    renamed.graphs.get_mut(&child).unwrap().name = "other_child".into();
    assert!(!projects_equivalent(&project, &renamed));
}

fn offset_ids(project: Project) -> Project {
    const GRAPH: u64 = 100;
    const NODE: u64 = 1_000;
    const PORT: u64 = 2_000;
    const WIRE: u64 = 3_000;

    let mut graphs = HashMap::new();
    for (id, graph) in project.graphs {
        let id = id + GRAPH;
        let mut moved = CircuitGraph::new(id, graph.name);
        moved.next_node_id = graph.next_node_id + NODE;
        moved.next_port_id = graph.next_port_id + PORT;
        moved.next_wire_id = graph.next_wire_id + WIRE;
        for (node_id, mut node) in graph.nodes {
            if let NodeKind::Submodule(reference) = &mut node.kind {
                reference.graph += GRAPH;
            }
            for port in &mut node.ports {
                *port += PORT;
            }
            moved.nodes.insert(node_id + NODE, node);
        }
        for (port_id, mut port) in graph.ports {
            port.node += NODE;
            moved.ports.insert(port_id + PORT, port);
        }
        for (wire_id, mut wire) in graph.wires {
            wire.from.0 += NODE;
            wire.from.1 += PORT;
            wire.to.0 += NODE;
            wire.to.1 += PORT;
            moved.wires.insert(wire_id + WIRE, wire);
        }
        moved.layout.positions = graph
            .layout
            .positions
            .into_iter()
            .map(|(node, position)| (node + NODE, position))
            .collect();
        moved.layout.collapsed = graph
            .layout
            .collapsed
            .into_iter()
            .map(|node| node + NODE)
            .collect();
        moved.rebuild_name_index();
        graphs.insert(id, moved);
    }
    Project {
        graphs,
        root: project.root + GRAPH,
        stimulus: project.stimulus,
        version: project.version,
        next_graph_id: project.next_graph_id + GRAPH,
    }
}
