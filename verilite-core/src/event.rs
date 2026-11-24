//! 仿真事件（需求 §7.4 / 设计 §4.7）。`DiagCode` / `Severity` 见 `crate::diag`，事件不携带诊断
//! （OQ-34 删掉了 `EventKind::Diagnostic` 变体）。

use std::sync::Arc;

use crate::graph::SignalId;
use crate::logic::LogicVec;
use crate::stimulus::InstancePath;

pub type SharedInstancePath = Arc<InstancePath>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Phase {
    Rising,
    Falling,
}

impl Phase {
    pub fn opposite(self) -> Self {
        match self {
            Phase::Rising => Phase::Falling,
            Phase::Falling => Phase::Rising,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EventKind {
    SignalChange,
    ClockEdge,
    ResetAssert,
    ResetRelease,
}

/// `time` 为 tick，`cycle` 为主时钟周期数（无主时钟时为 `None`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SimEvent {
    pub time: u64,
    pub cycle: Option<u64>,
    pub delta: u32,
    pub phase: Phase,
    pub signal: SignalId,
    pub old: LogicVec,
    pub new: LogicVec,
    pub kind: EventKind,
    pub path: Option<SharedInstancePath>,
}
