//! 布局数据（需求 §7.2 / §7.8，设计 §4.8）。不参与仿真语义。

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::graph::NodeId;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Viewport {
    pub center: [f32; 2],
    pub scale: f32,
}

impl Default for Viewport {
    fn default() -> Self {
        Self {
            center: [0.0, 0.0],
            scale: 1.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Bookmark {
    pub name: String,
    pub node: Option<NodeId>,
    pub viewport: Viewport,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct LayoutData {
    pub positions: HashMap<NodeId, [f32; 2]>,
    pub collapsed: HashSet<NodeId>,
    pub viewport: Viewport,
    pub bookmarks: Vec<Bookmark>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_viewport_is_identity() {
        let l = LayoutData::default();
        assert_eq!(l.viewport.center, [0.0, 0.0]);
        assert_eq!(l.viewport.scale, 1.0);
        assert!(l.positions.is_empty() && l.collapsed.is_empty() && l.bookmarks.is_empty());
    }

    #[test]
    fn layout_round_trip() {
        let l = LayoutData {
            positions: HashMap::from([(1u64, [10.5, -20.0]), (2, [0.0, 0.0])]),
            collapsed: HashSet::from([2u64]),
            viewport: Viewport {
                center: [3.0, 4.0],
                scale: 0.5,
            },
            bookmarks: vec![Bookmark {
                name: "start".into(),
                node: Some(1),
                viewport: Viewport::default(),
            }],
        };
        let j = serde_json::to_string(&l).unwrap();
        assert_eq!(serde_json::from_str::<LayoutData>(&j).unwrap(), l);
    }

    #[test]
    fn bookmark_node_is_optional() {
        let b = Bookmark {
            name: "free".into(),
            node: None,
            viewport: Viewport::default(),
        };
        let j = serde_json::to_string(&b).unwrap();
        assert!(j.contains("null"));
        assert_eq!(serde_json::from_str::<Bookmark>(&j).unwrap(), b);
    }
}
