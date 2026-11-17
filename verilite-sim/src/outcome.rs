//! 单步步进的结果（设计 §6.3）。
//!
//! `diagnostics` 是本次步进的只读副本；累积队列由 `Simulator::drain_diagnostics` 取走，
//! app 只 push `SimHandle::take_diagnostics` 的结果，不重复 push 本字段（§6.3 语义条）。

use verilite_core::{Diagnostic, SimEvent};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StepOutcome {
    pub events: Vec<SimEvent>,
    pub diagnostics: Vec<Diagnostic>,
}

impl StepOutcome {
    pub fn empty() -> Self {
        Self::default()
    }
}
