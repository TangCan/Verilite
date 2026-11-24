//! sim 层错误类型（设计 §4.10 / §9.2）。

use verilite_core::{InstancePath, SignalId};

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SimInitError {
    #[error("netlist has no nodes")]
    NoNodes,
    /// §9.2 的「信号 ID 冲突」：`signals` 以 `SignalId` 为键，同一 ID 不可能有两个条目，
    /// 能观测到的冲突只会在驱动表里——同一节点在一个信号的驱动列表中出现两次。
    #[error("signal {0} is driven twice by the same node")]
    DuplicateSignal(SignalId),
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum StepError {
    #[error("no primary clock")]
    NoPrimaryClock,
    #[error("delta limit exceeded at tick {tick}")]
    DeltaLimitExceeded { tick: u64 },
    /// 「运行 N」准入只在 app `SimHandle`，内核不产出本变体（设计 §6.6 / §6.7）。
    /// 口径与 `DeltaLimitExceeded` 同构：超限即整次请求拒绝，不钳制、不推进。
    #[error("run request of {requested} steps exceeds the limit of {max}")]
    RunCyclesLimitExceeded { requested: u64, max: u64 },
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RebuildError {
    #[error("incompatible netlist: {0}")]
    IncompatibleNetlist(String),
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum StimulusVectorError {
    #[error("stimulus vector has no events")]
    NoEvents,
    #[error("relative tick {tick} overflows the absolute simulation tick")]
    TickOverflow { tick: u64 },
    #[error("stimulus target {path} is invalid: {reason}")]
    InvalidTarget { path: InstancePath, reason: String },
    #[error("stimulus target {path} is written more than once at tick {tick}")]
    DuplicateEvent { path: InstancePath, tick: u64 },
}
