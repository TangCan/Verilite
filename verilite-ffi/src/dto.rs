//! Wire DTOs for the FFI session IDL (owned, no borrows across the boundary).

use serde::{Deserialize, Serialize};
use verilite_core::{
    Diagnostic, Direction, GraphId, InstancePath, Logic4, LogicVec, NodeId, NodeKind, PortId,
    PortKind, PrimitiveParams, SignalId, SimEvent, WireId,
};
use verilite_sim::{StepOutcome, StimulusVectorStatus, TimeCursor};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FfiSourceLoc {
    pub file: String,
    pub line: u32,
    pub column: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FfiDiagnostic {
    /// `Error` / `Warning` / `Info` (core `Severity` has no serde).
    pub severity: String,
    /// Debug name of `DiagCode`.
    pub code: String,
    pub message: String,
    pub source: Option<FfiSourceLoc>,
    /// Instance path segments (IDL open Q1: structured segments).
    pub path: Option<Vec<String>>,
}

impl From<&Diagnostic> for FfiDiagnostic {
    fn from(d: &Diagnostic) -> Self {
        Self {
            severity: format!("{:?}", d.severity),
            code: format!("{:?}", d.code),
            message: d.message.clone(),
            source: d.source.as_ref().map(|s| FfiSourceLoc {
                file: s.file.clone(),
                line: s.line,
                column: s.column,
            }),
            path: d.path.as_ref().map(|p| p.0.clone()),
        }
    }
}

impl From<Diagnostic> for FfiDiagnostic {
    fn from(d: Diagnostic) -> Self {
        FfiDiagnostic::from(&d)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FfiLogicVec {
    pub bits: Vec<Logic4>,
}

impl From<&LogicVec> for FfiLogicVec {
    fn from(v: &LogicVec) -> Self {
        Self {
            bits: v.bits.iter().copied().collect(),
        }
    }
}

impl From<&FfiLogicVec> for LogicVec {
    fn from(v: &FfiLogicVec) -> Self {
        LogicVec::from_slice(&v.bits)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FfiTimeCursor {
    pub tick: u64,
    pub cycle: Option<u64>,
    /// `Rising` / `Falling`.
    pub phase: &'static str,
    pub delta: u32,
}

impl From<TimeCursor> for FfiTimeCursor {
    fn from(t: TimeCursor) -> Self {
        Self {
            tick: t.tick,
            cycle: t.cycle,
            phase: match t.phase {
                verilite_core::Phase::Rising => "Rising",
                verilite_core::Phase::Falling => "Falling",
            },
            delta: t.delta,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FfiSimEvent {
    pub time: u64,
    pub cycle: Option<u64>,
    pub delta: u32,
    pub phase: String,
    pub signal: SignalId,
    pub old: FfiLogicVec,
    pub new: FfiLogicVec,
    pub kind: String,
    pub path: Option<Vec<String>>,
}

impl From<&SimEvent> for FfiSimEvent {
    fn from(e: &SimEvent) -> Self {
        Self {
            time: e.time,
            cycle: e.cycle,
            delta: e.delta,
            phase: format!("{:?}", e.phase),
            signal: e.signal,
            old: FfiLogicVec::from(&e.old),
            new: FfiLogicVec::from(&e.new),
            kind: format!("{:?}", e.kind),
            path: e.path.as_ref().map(|p| p.0.clone()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FfiStepOutcome {
    pub events: Vec<FfiSimEvent>,
    pub diagnostics: Vec<FfiDiagnostic>,
}

impl From<&StepOutcome> for FfiStepOutcome {
    fn from(o: &StepOutcome) -> Self {
        Self {
            events: o.events.iter().map(FfiSimEvent::from).collect(),
            diagnostics: o.diagnostics.iter().map(FfiDiagnostic::from).collect(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FfiStimulusVectorStatus {
    pub base_tick: u64,
    pub end_tick: u64,
    pub total: usize,
    pub remaining: usize,
}

impl From<StimulusVectorStatus> for FfiStimulusVectorStatus {
    fn from(s: StimulusVectorStatus) -> Self {
        Self {
            base_tick: s.base_tick,
            end_tick: s.end_tick,
            total: s.total,
            remaining: s.remaining,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FfiPortView {
    pub id: PortId,
    pub name: String,
    pub direction: Direction,
    pub width: u32,
    pub kind: PortKind,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FfiNodeView {
    pub id: NodeId,
    pub kind: NodeKind,
    pub name: String,
    pub ports: Vec<FfiPortView>,
    pub position: Option<[f32; 2]>,
    pub params_json: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FfiWireView {
    pub id: WireId,
    pub from_node: NodeId,
    pub from_port: PortId,
    pub to_node: NodeId,
    pub to_port: PortId,
    pub width: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GraphViewSnapshot {
    pub graph_id: GraphId,
    pub revision: u64,
    pub nodes: Vec<FfiNodeView>,
    pub wires: Vec<FfiWireView>,
}

/// Stable error codes (IDL §4.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FfiErrorCode {
    LoadJson,
    LoadVersionMismatch,
    LoadInvalid,
    ApplyLower,
    ApplyRebuild,
    StepNoPrimaryClock,
    StepRunLimit,
    StepDeltaLimit,
    SimInit,
    Edit,
    Emit,
    Import,
    StimulusVector,
    AbiMismatch,
    Internal,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FfiError {
    pub code: FfiErrorCode,
    pub message: String,
    pub diagnostics: Vec<FfiDiagnostic>,
}

impl FfiError {
    pub fn new(code: FfiErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            diagnostics: Vec::new(),
        }
    }

    pub fn with_diagnostics(mut self, diags: impl IntoIterator<Item = FfiDiagnostic>) -> Self {
        self.diagnostics.extend(diags);
        self
    }
}

pub type FfiResult<T> = Result<T, FfiError>;

/// Edit intent for M1 stubs (IDL §6.1). Params default to `PrimitiveParams::None` when omitted.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EditAddNode {
    pub graph: GraphId,
    pub kind: NodeKind,
    pub name: String,
    pub params: Option<PrimitiveParams>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditConnect {
    pub graph: GraphId,
    pub from_node: NodeId,
    pub from_port: PortId,
    pub to_node: NodeId,
    pub to_port: PortId,
}

/// Convert core InstancePath helper for stimulus / locate.
pub fn path_from_segments(segments: &[String]) -> InstancePath {
    InstancePath(segments.to_vec())
}
