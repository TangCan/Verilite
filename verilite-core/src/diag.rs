//! 诊断类型（需求 §7.8，设计 §4.7）。`DiagCode` 生产者与严重级见设计 §9.2。

use crate::stimulus::InstancePath;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Severity {
    Error,
    Warning,
    Info,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DiagCode {
    ParseError,
    MultiDriver,
    DeltaLimit,
    UnknownPortKind,
    UnsupportedSyntax,
    WidthMismatch,
    VersionMismatch,
    LutXTableUnsupported,
    SubgraphReferenced,
    PrimaryClockConflict,
    StimulusKeyOrphaned,
    SourceNodeNotRoot,
    DffParamsInvalid,
    ClockBoundaryUnconnected,
    ParamInvalid,
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceLoc {
    pub file: String,
    pub line: u32,
    pub column: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub severity: Severity,
    pub code: DiagCode,
    pub message: String,
    pub source: Option<SourceLoc>,
    pub path: Option<InstancePath>,
}

impl Diagnostic {
    pub fn new(severity: Severity, code: DiagCode, message: impl Into<String>) -> Self {
        Self {
            severity,
            code,
            message: message.into(),
            source: None,
            path: None,
        }
    }

    pub fn error(code: DiagCode, message: impl Into<String>) -> Self {
        Self::new(Severity::Error, code, message)
    }

    pub fn warning(code: DiagCode, message: impl Into<String>) -> Self {
        Self::new(Severity::Warning, code, message)
    }

    pub fn info(code: DiagCode, message: impl Into<String>) -> Self {
        Self::new(Severity::Info, code, message)
    }

    pub fn at(mut self, path: InstancePath) -> Self {
        self.path = Some(path);
        self
    }
}
