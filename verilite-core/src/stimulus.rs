//! 激励配置（需求 §7.2，设计 §4.5）。键为 `InstancePath`，按实例独立。

use std::collections::HashMap;
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::graph::GraphId;
use crate::logic::{Logic4, LogicVec};

/// 顶层为 `[name]`；子图内为 `[outer, inner, ..., node]`。
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct InstancePath(pub Vec<String>);

impl InstancePath {
    pub fn root(name: impl Into<String>) -> Self {
        Self(vec![name.into()])
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl fmt::Display for InstancePath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}]", self.0.join("/"))
    }
}

impl Serialize for InstancePath {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for InstancePath {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        let inner = s
            .strip_prefix('[')
            .and_then(|r| r.strip_suffix(']'))
            .ok_or_else(|| {
                serde::de::Error::custom(format!("InstancePath must be bracketed: {s:?}"))
            })?;
        let parts = if inner.is_empty() {
            Vec::new()
        } else {
            inner.split('/').map(str::to_owned).collect()
        };
        Ok(Self(parts))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClockStimulus {
    pub period_cycles: u64,
    pub primary: bool,
    pub running: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResetStimulus {
    pub active_low: bool,
    pub value: Logic4,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnableStimulus {
    pub value: Logic4,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemovedInstanceKey {
    pub path: InstancePath,
    pub graph: GraphId,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StimulusConfig {
    pub clock: HashMap<InstancePath, ClockStimulus>,
    pub reset: HashMap<InstancePath, ResetStimulus>,
    pub enable: HashMap<InstancePath, EnableStimulus>,
    pub inputs: HashMap<InstancePath, LogicVec>,
    pub removed_instance_keys: Vec<RemovedInstanceKey>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use Logic4::{One, Zero};

    #[test]
    fn instance_path_json_form() {
        let p = InstancePath(vec!["outer".into(), "inner".into(), "node".into()]);
        assert_eq!(serde_json::to_string(&p).unwrap(), "\"[outer/inner/node]\"");
        assert_eq!(
            serde_json::from_str::<InstancePath>("\"[outer/inner/node]\"").unwrap(),
            p
        );
        let r = InstancePath::root("clk_src");
        assert_eq!(serde_json::to_string(&r).unwrap(), "\"[clk_src]\"");
        assert_eq!(
            serde_json::from_str::<InstancePath>("\"[clk_src]\"").unwrap(),
            r
        );
    }

    #[test]
    fn empty_instance_path_deserializes_for_validate_to_reject() {
        let p: InstancePath = serde_json::from_str("\"[]\"").unwrap();
        assert!(p.is_empty());
        assert_eq!(serde_json::to_string(&p).unwrap(), "\"[]\"");
    }

    #[test]
    fn unbracketed_instance_path_is_rejected() {
        assert!(serde_json::from_str::<InstancePath>("\"outer/inner\"").is_err());
        assert!(serde_json::from_str::<InstancePath>("\"[outer\"").is_err());
        assert!(serde_json::from_str::<InstancePath>("42").is_err());
    }

    #[test]
    fn instance_path_is_a_map_key() {
        let mut m = HashMap::new();
        m.insert(InstancePath::root("a"), 1u32);
        m.insert(InstancePath(vec!["a".into(), "b".into()]), 2);
        assert_eq!(m[&InstancePath::root("a")], 1);
        assert_eq!(m.len(), 2);
    }

    #[test]
    fn stimulus_config_round_trip() {
        let s = StimulusConfig {
            clock: HashMap::from([(
                InstancePath::root("clk_src"),
                ClockStimulus {
                    period_cycles: 1,
                    primary: true,
                    running: true,
                },
            )]),
            reset: HashMap::from([(
                InstancePath::root("rst"),
                ResetStimulus {
                    active_low: false,
                    value: Zero,
                },
            )]),
            enable: HashMap::from([(InstancePath::root("en"), EnableStimulus { value: One })]),
            inputs: HashMap::from([(
                InstancePath::root("d"),
                LogicVec::from_slice(&[Zero, One, Zero, One]),
            )]),
            removed_instance_keys: vec![RemovedInstanceKey {
                path: InstancePath::root("counter"),
                graph: 1,
            }],
        };
        let j = serde_json::to_string(&s).unwrap();
        assert!(j.contains("\"[clk_src]\""));
        assert!(j.contains("\"[d]\""));
        assert_eq!(serde_json::from_str::<StimulusConfig>(&j).unwrap(), s);
    }
}
