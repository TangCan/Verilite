//! 多图容器与持久化（需求 §7.2，设计 §4.2 / §6.2.4 / §10.1.1）。

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::diag::{Diagnostic, Severity};
use crate::error::LoadError;
use crate::graph::{CircuitGraph, GraphId, NodeId, NodeKind};
use crate::stimulus::{InstancePath, StimulusConfig};

const CURRENT_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Project {
    pub graphs: HashMap<GraphId, CircuitGraph>,
    pub root: GraphId,
    pub stimulus: StimulusConfig,
    pub version: u32,
    pub next_graph_id: u64,
}

impl Default for Project {
    fn default() -> Self {
        Self {
            graphs: HashMap::new(),
            root: 0,
            stimulus: StimulusConfig::default(),
            version: CURRENT_VERSION,
            next_graph_id: 0,
        }
    }
}

/// 加载/导入成功的载体：`Project` + `check_all` 全量诊断（含 Warning/Info）。
#[derive(Debug, Clone, PartialEq)]
pub struct LoadedProject {
    pub project: Project,
    pub diagnostics: Vec<Diagnostic>,
}

impl Project {
    pub fn current_version() -> u32 {
        CURRENT_VERSION
    }

    /// 不做校验，只序列化。map 键排序输出，保证保存→加载→保存字节一致（FR-PRJ-01）。
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        let mut value = serde_json::to_value(self)?;
        sort_keys(&mut value);
        serde_json::to_string_pretty(&value)
    }

    pub fn from_json(s: &str) -> Result<LoadedProject, LoadError> {
        use serde::de::Error as _;

        let value: Value = serde_json::from_str(s)?;
        let found = value
            .get("version")
            .and_then(Value::as_u64)
            .ok_or_else(|| LoadError::Json(serde_json::Error::custom("missing field `version`")))?;
        let expected = Self::current_version();
        if found != expected as u64 {
            return Err(LoadError::VersionMismatch {
                found: found as u32,
                expected,
            });
        }
        let mut project: Project = serde_json::from_value(value)?;
        for graph in project.graphs.values_mut() {
            graph.rebuild_name_index();
        }
        let diagnostics = crate::validate::check_all(&project);
        if diagnostics.iter().any(|d| d.severity == Severity::Error) {
            return Err(LoadError::InvalidProject(diagnostics));
        }
        Ok(LoadedProject {
            project,
            diagnostics,
        })
    }

    /// 按实例路径解析到 `(所在图, 节点)`；路径任一段不存在或中间段不是 Submodule 时返回 `None`。
    pub fn resolve_path(&self, path: &InstancePath) -> Option<(GraphId, NodeId)> {
        let mut graph = self.root;
        for (i, name) in path.0.iter().enumerate() {
            let g = self.graphs.get(&graph)?;
            let node = *g.name_index.get(name)?;
            if i + 1 == path.0.len() {
                return Some((graph, node));
            }
            match g.nodes.get(&node)?.kind {
                NodeKind::Submodule(r) => graph = r.graph,
                _ => return None,
            }
        }
        None
    }
}

/// 显式排序，不依赖 `serde_json::Map` 的后端实现（`preserve_order` 特性会改为插入序）。
fn sort_keys(value: &mut Value) {
    match value {
        Value::Object(map) => {
            let mut entries: Vec<(String, Value)> = std::mem::take(map).into_iter().collect();
            entries.sort_by(|a, b| a.0.cmp(&b.0));
            for (k, mut v) in entries {
                sort_keys(&mut v);
                map.insert(k, v);
            }
        }
        Value::Array(items) => items.iter_mut().for_each(sort_keys),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graph::{Direction, Node, Port, PortKind, PrimitiveParams, Wire};
    use crate::logic::{Logic4, LogicVec};
    use crate::stimulus::{ClockStimulus, RemovedInstanceKey};
    use smallvec::SmallVec;

    fn sample() -> Project {
        let mut g = CircuitGraph::new(0, "top");
        let clk = g.next_node_id;
        g.next_node_id += 1;
        g.nodes.insert(
            clk,
            Node {
                kind: NodeKind::Clock,
                name: "clk_src".into(),
                ports: SmallVec::new(),
                params: PrimitiveParams::None,
            },
        );
        let pid = g.next_port_id;
        g.next_port_id += 1;
        g.ports.insert(
            pid,
            Port {
                node: clk,
                name: "Clock.out".into(),
                direction: Direction::Out,
                width: 1,
                kind: PortKind::Clock,
            },
        );
        g.nodes.get_mut(&clk).unwrap().ports.push(pid);
        g.layout.positions.insert(clk, [100.0, 100.0]);
        g.rebuild_name_index();

        let mut sub = CircuitGraph::new(1, "counter");
        sub.rebuild_name_index();

        Project {
            graphs: HashMap::from([(0, g), (1, sub)]),
            root: 0,
            stimulus: StimulusConfig {
                clock: HashMap::from([(
                    InstancePath::root("clk_src"),
                    ClockStimulus {
                        period_cycles: 1,
                        primary: true,
                        running: true,
                    },
                )]),
                ..StimulusConfig::default()
            },
            version: Project::current_version(),
            next_graph_id: 2,
        }
    }

    #[test]
    fn save_load_save_is_byte_identical() {
        let p = sample();
        let a = p.to_json().unwrap();
        let loaded = Project::from_json(&a).unwrap();
        let b = loaded.project.to_json().unwrap();
        assert_eq!(a, b);
        assert_eq!(loaded.project, p);
    }

    #[test]
    fn map_keys_are_sorted() {
        let mut p = sample();
        for id in [2u64, 10, 3, 20] {
            let mut g = CircuitGraph::new(id, format!("g{id}"));
            g.rebuild_name_index();
            p.graphs.insert(id, g);
        }
        p.next_graph_id = 21;
        let json = p.to_json().unwrap();
        let keys: Vec<String> = json
            .lines()
            .filter(|l| l.starts_with("    \"") && l.ends_with(": {"))
            .filter_map(|l| l[5..].split('"').next().map(str::to_owned))
            .filter(|k| !k.is_empty() && k.bytes().all(|b| b.is_ascii_digit()))
            .collect();
        assert_eq!(keys, ["0", "1", "10", "2", "20", "3"]);
    }

    #[test]
    fn repeated_saves_are_stable() {
        let p = sample();
        let first = p.to_json().unwrap();
        for _ in 0..20 {
            let loaded = Project::from_json(&first).unwrap();
            assert_eq!(loaded.project.to_json().unwrap(), first);
        }
    }

    #[test]
    fn missing_version_is_json_error() {
        let err = Project::from_json(r#"{"root":0,"graphs":{},"next_graph_id":0}"#).unwrap_err();
        assert!(matches!(err, LoadError::Json(_)), "{err:?}");
    }

    #[test]
    fn version_mismatch_is_rejected() {
        let p = sample();
        let json = p
            .to_json()
            .unwrap()
            .replace("\"version\": 1", "\"version\": 2");
        let err = Project::from_json(&json).unwrap_err();
        assert!(
            matches!(
                err,
                LoadError::VersionMismatch {
                    found: 2,
                    expected: 1
                }
            ),
            "{err:?}"
        );
    }

    #[test]
    fn malformed_json_is_json_error() {
        assert!(matches!(
            Project::from_json("{").unwrap_err(),
            LoadError::Json(_)
        ));
        assert!(matches!(
            Project::from_json("").unwrap_err(),
            LoadError::Json(_)
        ));
    }

    #[test]
    fn name_index_is_rebuilt_on_load() {
        let p = sample();
        let loaded = Project::from_json(&p.to_json().unwrap()).unwrap();
        let g = &loaded.project.graphs[&0];
        assert_eq!(g.name_index["clk_src"], 0);
        assert!(!p.to_json().unwrap().contains("name_index"));
    }

    #[test]
    fn instance_path_keys_survive_round_trip() {
        let mut p = sample();
        p.stimulus.inputs.insert(
            InstancePath(vec!["counter".into(), "d".into()]),
            LogicVec::from_slice(&[Logic4::Zero, Logic4::One]),
        );
        p.stimulus.removed_instance_keys.push(RemovedInstanceKey {
            path: InstancePath::root("counter"),
            graph: 1,
        });
        let json = p.to_json().unwrap();
        assert!(json.contains("\"[counter/d]\""));
        let loaded = Project::from_json(&json).unwrap();
        assert_eq!(loaded.project.stimulus, p.stimulus);
    }

    #[test]
    fn resolve_path_walks_submodules() {
        let mut p = sample();
        let sub = p.graphs.get_mut(&1).unwrap();
        sub.nodes.insert(
            0,
            Node {
                kind: NodeKind::Input,
                name: "d".into(),
                ports: SmallVec::new(),
                params: PrimitiveParams::Boundary {
                    port_kind: PortKind::Data,
                },
            },
        );
        sub.next_node_id = 1;
        sub.rebuild_name_index();

        let top = p.graphs.get_mut(&0).unwrap();
        top.nodes.insert(
            1,
            Node {
                kind: NodeKind::Submodule(crate::graph::SubmoduleRef { graph: 1 }),
                name: "counter".into(),
                ports: SmallVec::new(),
                params: PrimitiveParams::None,
            },
        );
        top.next_node_id = 2;
        top.rebuild_name_index();

        assert_eq!(p.resolve_path(&InstancePath::root("clk_src")), Some((0, 0)));
        assert_eq!(
            p.resolve_path(&InstancePath(vec!["counter".into(), "d".into()])),
            Some((1, 0))
        );
        assert_eq!(p.resolve_path(&InstancePath::root("nope")), None);
        assert_eq!(p.resolve_path(&InstancePath::root("counter")), Some((0, 1)));
        assert_eq!(
            p.resolve_path(&InstancePath(vec!["clk_src".into(), "d".into()])),
            None
        );
        assert_eq!(p.resolve_path(&InstancePath::default()), None);
    }

    #[test]
    fn wire_and_layout_survive_round_trip() {
        let mut p = sample();
        let g = p.graphs.get_mut(&0).unwrap();
        let out_node = g.next_node_id;
        g.next_node_id += 1;
        g.nodes.insert(
            out_node,
            Node {
                kind: NodeKind::Output,
                name: "q".into(),
                ports: SmallVec::new(),
                params: PrimitiveParams::Boundary {
                    port_kind: PortKind::Data,
                },
            },
        );
        let in_port = g.next_port_id;
        g.next_port_id += 1;
        g.ports.insert(
            in_port,
            Port {
                node: out_node,
                name: "Output.in".into(),
                direction: Direction::In,
                width: 1,
                kind: PortKind::Data,
            },
        );
        g.nodes.get_mut(&out_node).unwrap().ports.push(in_port);
        g.wires.insert(
            0,
            Wire {
                from: (0, 0),
                to: (out_node, in_port),
                width: 1,
            },
        );
        g.next_wire_id = 1;
        g.layout.collapsed.insert(0);
        g.layout.viewport = crate::layout::Viewport {
            center: [1.5, -2.5],
            scale: 0.25,
        };
        g.rebuild_name_index();
        let layout = g.layout.clone();
        let json = p.to_json().unwrap();
        let loaded = Project::from_json(&json).unwrap();
        assert_eq!(loaded.project.graphs[&0].layout, layout);
        assert_eq!(loaded.project.graphs[&0].wires, p.graphs[&0].wires);
        assert_eq!(loaded.project.to_json().unwrap(), json);
    }
}
