//! 降级产物 `FlatNetlist`（需求 §7.3 / 设计 §4.6）。仿真内核的唯一输入。
//!
//! `FlatNodeId` / `SignalId` 由降级分配，与编辑期的 `NodeId` 不同域；`Signal` 由连线隐式生成，
//! 连接关系由三个索引承载：`drivers` 登记驱动侧节点（§7.5 多驱动判据）、`loads` 登记被驱动端口
//! （传播入口）、`ends` 由端点正查所在 net（设计 §4.6 连接索引）。

use std::collections::HashMap;

use crate::graph::{Direction, FlatNodeId, NodeKind, PortKind, PrimitiveParams, SignalId};
use crate::logic::{Logic4, LogicVec};
use crate::stimulus::InstancePath;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlatPort {
    pub name: String,
    pub width: u32,
    pub kind: PortKind,
    pub direction: Direction,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlatNode {
    pub kind: NodeKind,
    pub params: PrimitiveParams,
    pub ports: Vec<FlatPort>,
}

/// 只有位宽：驱动关系在 `FlatNetlist` 的三个索引里，不在信号自身（需求 §7.3、OQ-34）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Signal {
    pub width: u32,
}

/// 端口限定的连线端点；`port` 是 `FlatNode.ports` 的下标（设计 §4.6 连接索引）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FlatEndpoint {
    pub node: FlatNodeId,
    pub port: u8,
}

/// 降级期从 `StimulusConfig` 解出的按实例路径生效的激励。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NodeStimulus {
    Clock {
        period_cycles: u64,
        primary: bool,
        running: bool,
    },
    Reset {
        active_low: bool,
        value: Logic4,
    },
    Enable {
        value: Logic4,
    },
    Input(LogicVec),
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FlatNetlist {
    pub nodes: HashMap<FlatNodeId, FlatNode>,
    pub signals: HashMap<SignalId, Signal>,
    /// net → 驱动侧节点，§7.5 多驱动判据（`len() == 0` 即该 net 为 Z）。
    pub drivers: HashMap<SignalId, Vec<FlatNodeId>>,
    /// net → 被驱动端口，`propagate_downstream` 的唯一入口（设计 §4.6 连接索引）。
    pub loads: HashMap<SignalId, Vec<FlatEndpoint>>,
    /// 输出端口 → 所在 net，节点求值后写回用（设计 §4.6 连接索引）。
    pub ends: HashMap<FlatEndpoint, SignalId>,
    pub instance_paths: HashMap<FlatNodeId, InstancePath>,
    pub stimulus: HashMap<InstancePath, NodeStimulus>,
}

impl FlatNetlist {
    pub fn new() -> Self {
        Self::default()
    }

    /// 网表里是否存在带 `primary: true` 的 Clock 激励（设计 §6.3 `has_primary_clock` 的判据）。
    pub fn has_primary_clock(&self) -> bool {
        self.stimulus
            .values()
            .any(|s| matches!(s, NodeStimulus::Clock { primary: true, .. }))
    }
}
