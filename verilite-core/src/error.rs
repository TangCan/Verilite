//! core 层错误类型（设计 §4.10 / §6.7）。

use crate::diag::Diagnostic;
use crate::graph::{GraphId, NodeId, WireId};

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum EditError {
    /// 只作失败信号；携带 `check_incremental_all` 结果中的首条 `Severity::Error`。
    #[error("{}", .0.message)]
    Diagnostic(Diagnostic),
    #[error("unknown graph {0}")]
    UnknownGraph(GraphId),
    #[error("unknown node {0}")]
    UnknownNode(NodeId),
    #[error("unknown wire {0}")]
    UnknownWire(WireId),
    #[error("history empty")]
    HistoryEmpty,
}

#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error("project version {found} does not match expected {expected}")]
    VersionMismatch { found: u32, expected: u32 },
    /// 仅当含 `Severity::Error` 时返回；携带全量诊断。
    #[error("project failed validation with {} diagnostic(s)", .0.len())]
    InvalidProject(Vec<Diagnostic>),
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LowerError {
    #[error("unknown graph {0}")]
    UnknownGraph(GraphId),
    #[error("subgraph hierarchy cycle: {0:?}")]
    CycleDetected(Vec<GraphId>),
    #[error("{}", .0.message)]
    InvalidGraph(Diagnostic),
}
