//! app 层错误类型（设计 §6.7）。

use verilite_core::{DiagCode, Diagnostic, LowerError};

use crate::bridge::RebuildError;

/// 「应用修改」的失败面：降级失败，或降级成功但状态延续不下来。
///
/// 失败只作信号，app 不动 `applied_snapshot` / `applied_revision`，pending 因此保留（§9.3）。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ApplyError {
    #[error(transparent)]
    Lower(#[from] LowerError),
    #[error(transparent)]
    Rebuild(#[from] RebuildError),
}

impl ApplyError {
    /// 设计 §6.7 的映射：`InvalidGraph` 携带原 `DiagCode`，其余取 `Other`。
    pub fn to_diagnostic(&self) -> Diagnostic {
        match self {
            ApplyError::Lower(LowerError::InvalidGraph(diag)) => diag.clone(),
            ApplyError::Lower(other) => Diagnostic::error(DiagCode::Other, other.to_string()),
            ApplyError::Rebuild(other) => Diagnostic::error(DiagCode::Other, other.to_string()),
        }
    }
}
