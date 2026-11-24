//! Verilite core: data model, graph editing API, invariants, lowering, persistence.

pub mod diag;
pub mod editor;
pub mod error;
pub mod event;
pub mod graph;
pub mod layout;
pub mod logic;
pub mod lower;
pub mod naming;
pub mod netlist;
pub mod project;
pub mod stimulus;
pub mod stimulus_vector;
pub mod validate;

pub use diag::{DiagCode, Diagnostic, Severity, SourceLoc};
pub use editor::{
    bram_address_width, port_specs, Change, Command, CommandHistory, EditCommand, EntityRef,
    GraphEditor, PortSpec,
};
pub use error::{EditError, LoadError, LowerError};
pub use event::{EventKind, Phase, SharedInstancePath, SimEvent};
pub use graph::{
    CircuitGraph, Direction, Edge, FlatNodeId, GraphId, Node, NodeId, NodeKind, Port, PortId,
    PortKind, PrimitiveParams, ResetKind, ResizeMode, SignalId, SubmoduleRef, Wire, WireId,
};
pub use layout::{
    auto_layout, Bookmark, LayoutData, Viewport, LAYOUT_COLUMN_SPACING, LAYOUT_ROW_SPACING,
};
pub use logic::{Logic4, LogicVec};
pub use lower::{clock_boundary_warnings, lower_to_flat};
pub use naming::{
    boundary_port_name, emission_order, is_legal_identifier, is_reserved, node_port_name,
    root_source_port_name,
};
pub use netlist::{FlatEndpoint, FlatNetlist, FlatNode, FlatPort, NodeStimulus, Signal};
pub use project::{LoadedProject, Project};
pub use smallvec::SmallVec;
pub use stimulus::{
    ClockStimulus, EnableStimulus, InstancePath, RemovedInstanceKey, ResetStimulus, StimulusConfig,
};
pub use stimulus_vector::{StimulusEvent, StimulusVector, VectorError};
