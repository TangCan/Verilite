use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};

use verilite_core::{
    CircuitGraph, GraphId, LoadedProject, NodeId, NodeKind, PortId, Project, Severity,
};
use verilite_emit::emit;
use verilite_frontend::import;

use crate::fixture::fixture_path;

static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(0);

type Endpoint = (NodeId, PortId);
type NodeMap = HashMap<NodeId, NodeId>;

pub fn load_fixture(kind: &str, name: &str) -> Project {
    let path = fixture_path(kind, name);
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    Project::from_json(&text)
        .unwrap_or_else(|error| panic!("{}: {error:?}", path.display()))
        .project
}

pub fn assert_output_copy(input_kind: &str, output_kind: &str, name: &str) {
    let input = fixture_path(input_kind, name);
    let output = fixture_path(output_kind, name);
    assert_eq!(
        std::fs::read(&input).unwrap(),
        std::fs::read(&output).unwrap(),
        "{} must be a byte-identical copy of {}",
        output.display(),
        input.display()
    );
}

pub fn assert_project_json_stable(project: &Project) {
    let first = project.to_json().unwrap();
    let loaded = Project::from_json(&first).unwrap();
    let second = loaded.project.to_json().unwrap();
    assert_eq!(first, second, "save/load/save must be byte-identical");
}

pub fn export_and_import(project: &Project) -> LoadedProject {
    let text = emit(project, project.root).expect("fixture export must succeed");
    assert_eq!(
        text,
        emit(project, project.root).expect("repeat export"),
        "repeated export must be byte-identical"
    );
    let id = NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed);
    let path =
        std::env::temp_dir().join(format!("verilite-roundtrip-{}-{id}.v", std::process::id()));
    std::fs::write(&path, text).expect("temporary Verilog must be writable");
    let result = import(&path);
    std::fs::remove_file(&path).expect("temporary Verilog must be removed");
    let loaded = result.unwrap_or_else(|error| panic!("round-trip import failed: {error:?}"));
    assert!(loaded
        .diagnostics
        .iter()
        .all(|diagnostic| diagnostic.severity != Severity::Error));
    loaded
}

pub fn assert_round_trip(project: &Project) -> LoadedProject {
    let loaded = export_and_import(project);
    assert_projects_equivalent(project, &loaded.project);
    loaded
}

pub fn assert_projects_equivalent(left: &Project, right: &Project) {
    assert!(
        projects_equivalent(left, right),
        "projects are not structurally equivalent"
    );
}

pub fn projects_equivalent(left: &Project, right: &Project) -> bool {
    let left_graphs = reachable_graphs(left);
    let right_graphs = reachable_graphs(right);
    if left_graphs.len() != right_graphs.len() {
        return false;
    }
    left_graphs.iter().all(|left_id| {
        let name = &left.graphs[left_id].name;
        right_graphs
            .iter()
            .find(|right_id| &right.graphs[right_id].name == name)
            .is_some_and(|right_id| graphs_equivalent(left, *left_id, right, *right_id))
    })
}

pub fn graphs_equivalent(
    left_project: &Project,
    left: GraphId,
    right_project: &Project,
    right: GraphId,
) -> bool {
    let mut stack = HashSet::new();
    GraphComparison {
        left_project,
        right_project,
        left,
        right,
        stack: &mut stack,
    }
    .run()
}

fn reachable_graphs(project: &Project) -> Vec<GraphId> {
    let mut pending = vec![project.root];
    let mut graphs = Vec::new();
    while let Some(id) = pending.pop() {
        if graphs.contains(&id) {
            continue;
        }
        graphs.push(id);
        let graph = &project.graphs[&id];
        for node in graph.nodes.values() {
            if let NodeKind::Submodule(reference) = node.kind {
                pending.push(reference.graph);
            }
        }
    }
    graphs.sort_unstable();
    graphs
}

struct GraphComparison<'a> {
    left_project: &'a Project,
    right_project: &'a Project,
    left: GraphId,
    right: GraphId,
    stack: &'a mut HashSet<(GraphId, GraphId)>,
}

impl GraphComparison<'_> {
    fn run(&mut self) -> bool {
        if self.left_project.graphs[&self.left].name != self.right_project.graphs[&self.right].name
        {
            return false;
        }
        if !self.stack.insert((self.left, self.right)) {
            return true;
        }
        let result = self.compare();
        self.stack.remove(&(self.left, self.right));
        result
    }

    fn compare(&mut self) -> bool {
        let left = &self.left_project.graphs[&self.left];
        let right = &self.right_project.graphs[&self.right];
        if left.nodes.len() != right.nodes.len()
            || left.ports.len() != right.ports.len()
            || left.wires.len() != right.wires.len()
        {
            return false;
        }
        let mut left_ids: Vec<_> = left.nodes.keys().copied().collect();
        left_ids.sort_unstable();
        let mut right_ids: Vec<_> = right.nodes.keys().copied().collect();
        right_ids.sort_unstable();
        let mut candidates = HashMap::new();
        for left_id in &left_ids {
            let matches: Vec<_> = right_ids
                .iter()
                .copied()
                .filter(|right_id| self.nodes_match(left, right, *left_id, *right_id))
                .collect();
            if matches.is_empty() {
                return false;
            }
            candidates.insert(*left_id, matches);
        }
        self.match_nodes(
            &left_ids,
            &candidates,
            &mut NodeMap::new(),
            &mut HashSet::new(),
        )
    }

    fn match_nodes(
        &mut self,
        left_ids: &[NodeId],
        candidates: &HashMap<NodeId, Vec<NodeId>>,
        mapping: &mut NodeMap,
        used: &mut HashSet<NodeId>,
    ) -> bool {
        if mapping.len() == left_ids.len() {
            return self.wires_match(mapping);
        }
        let next = left_ids
            .iter()
            .copied()
            .filter(|id| !mapping.contains_key(id))
            .min_by_key(|id| {
                candidates[id]
                    .iter()
                    .filter(|candidate| !used.contains(candidate))
                    .count()
            });
        let Some(left_id) = next else {
            return true;
        };
        for right_id in &candidates[&left_id] {
            if !used.insert(*right_id) {
                continue;
            }
            mapping.insert(left_id, *right_id);
            if self.match_nodes(left_ids, candidates, mapping, used) {
                return true;
            }
            mapping.remove(&left_id);
            used.remove(right_id);
        }
        false
    }

    fn nodes_match(
        &mut self,
        left: &CircuitGraph,
        right: &CircuitGraph,
        left_id: NodeId,
        right_id: NodeId,
    ) -> bool {
        let left_node = &left.nodes[&left_id];
        let right_node = &right.nodes[&right_id];
        if left_node.params != right_node.params || left_node.ports.len() != right_node.ports.len()
        {
            return false;
        }
        for (left_port, right_port) in left_node.ports.iter().zip(&right_node.ports) {
            if port_shape(left, *left_port) != port_shape(right, *right_port) {
                return false;
            }
        }
        match (left_node.kind, right_node.kind) {
            (NodeKind::Submodule(left_ref), NodeKind::Submodule(right_ref)) => {
                self.child_equivalent(left_ref.graph, right_ref.graph)
            }
            (left_kind, right_kind) => left_kind == right_kind,
        }
    }

    fn child_equivalent(&mut self, left: GraphId, right: GraphId) -> bool {
        GraphComparison {
            left_project: self.left_project,
            right_project: self.right_project,
            left,
            right,
            stack: self.stack,
        }
        .run()
    }

    fn wires_match(&self, mapping: &NodeMap) -> bool {
        let left = &self.left_project.graphs[&self.left];
        let right = &self.right_project.graphs[&self.right];
        let mut available: HashMap<(Endpoint, Endpoint, u32), usize> = HashMap::new();
        for wire in right.wires.values() {
            *available
                .entry((wire.from, wire.to, wire.width))
                .or_default() += 1;
        }
        for wire in left.wires.values() {
            let (Some(from), Some(to)) = (
                mapped_port(left, right, mapping, wire.from.1),
                mapped_port(left, right, mapping, wire.to.1),
            ) else {
                return false;
            };
            let Some(count) = available.get_mut(&(
                (mapping[&wire.from.0], from),
                (mapping[&wire.to.0], to),
                wire.width,
            )) else {
                return false;
            };
            if *count == 0 {
                return false;
            }
            *count -= 1;
        }
        true
    }
}

fn port_shape(graph: &CircuitGraph, port: PortId) -> (String, String, u32, String) {
    let port = &graph.ports[&port];
    (
        port.name.clone(),
        format!("{:?}", port.direction),
        port.width,
        format!("{:?}", port.kind),
    )
}

fn mapped_port(
    left: &CircuitGraph,
    right: &CircuitGraph,
    mapping: &NodeMap,
    port: PortId,
) -> Option<PortId> {
    let left_port = left.ports.get(&port)?;
    let right_node = mapping.get(&left_port.node)?;
    let index = left.nodes[&left_port.node]
        .ports
        .iter()
        .position(|candidate| *candidate == port)?;
    right.nodes.get(right_node)?.ports.get(index).copied()
}
