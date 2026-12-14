//! FRB-oriented free functions (IDL default binding: flutter_rust_bridge 2.11).
//!
//! These wrap [`crate::session::Session`] so a future `flutter_rust_bridge_codegen`
//! pass can attribute them with `#[frb]` without changing semantics. Enabling the
//! `frb` cargo feature pulls in `flutter_rust_bridge` for hosts that generate bindings.

use verilite_core::{GraphId, NodeId, NodeKind, PortId, PrimitiveParams, SignalId, WireId};

use crate::dto::{
    FfiDiagnostic, FfiLogicVec, FfiResult, FfiStepOutcome, FfiStimulusVectorStatus, FfiTimeCursor,
    GraphViewSnapshot,
};
use crate::session::Session;
use crate::version::{AbiVersion, ABI_MAJOR, ABI_MINOR, IDL_VERSION};

#[cfg(feature = "frb")]
pub use flutter_rust_bridge;

pub fn ffi_idl_version() -> String {
    IDL_VERSION.to_string()
}

pub fn ffi_abi_major() -> u16 {
    ABI_MAJOR
}

pub fn ffi_abi_minor() -> u16 {
    ABI_MINOR
}

pub fn session_create() -> Session {
    Session::create()
}

pub fn session_create_checked(host_major: u16, host_minor: u16) -> FfiResult<Session> {
    Session::create_with_host_abi(AbiVersion {
        major: host_major,
        minor: host_minor,
    })
}

pub fn session_project_to_json(session: &Session) -> FfiResult<String> {
    session.project_to_json()
}

pub fn session_load_project_json(session: &Session, json: String) -> FfiResult<()> {
    session.load_project_json(&json)
}

pub fn session_export_verilog(session: &Session, graph: GraphId) -> FfiResult<String> {
    session.export_verilog(graph)
}

pub fn session_revision(session: &Session) -> FfiResult<u64> {
    session.revision()
}

pub fn session_applied_revision(session: &Session) -> FfiResult<u64> {
    session.applied_revision()
}

pub fn session_is_pending(session: &Session) -> FfiResult<bool> {
    session.is_pending()
}

pub fn session_take_diagnostics(session: &Session) -> FfiResult<Vec<FfiDiagnostic>> {
    session.take_diagnostics()
}

pub fn session_discard(session: &Session) -> FfiResult<()> {
    session.discard()
}

pub fn session_edit_add_node(
    session: &Session,
    graph: GraphId,
    kind: NodeKind,
    name: String,
    params: Option<PrimitiveParams>,
) -> FfiResult<NodeId> {
    session.edit_add_node(graph, kind, &name, params)
}

pub fn session_edit_connect(
    session: &Session,
    graph: GraphId,
    from_node: NodeId,
    from_port: PortId,
    to_node: NodeId,
    to_port: PortId,
) -> FfiResult<WireId> {
    session.edit_connect(graph, from_node, from_port, to_node, to_port)
}

pub fn session_edit_move_node(
    session: &Session,
    graph: GraphId,
    node: NodeId,
    x: f32,
    y: f32,
) -> FfiResult<()> {
    session.edit_move_node(graph, node, [x, y])
}

pub fn session_undo(session: &Session) -> FfiResult<()> {
    session.undo()
}

pub fn session_redo(session: &Session) -> FfiResult<()> {
    session.redo()
}

pub fn session_apply_and_rebuild(session: &Session) -> FfiResult<()> {
    session.apply_and_rebuild()
}

pub fn session_step_cycle(session: &Session) -> FfiResult<FfiStepOutcome> {
    session.step_cycle()
}

pub fn session_step_delta(session: &Session) -> FfiResult<FfiStepOutcome> {
    session.step_delta()
}

pub fn session_run_cycles(session: &Session, n: u64) -> FfiResult<FfiStepOutcome> {
    session.run_cycles(n)
}

pub fn session_advance_run(session: &Session) -> FfiResult<FfiStepOutcome> {
    session.advance_run()
}

pub fn session_pending_cycles(session: &Session) -> FfiResult<Option<u64>> {
    session.pending_cycles()
}

pub fn session_has_primary_clock(session: &Session) -> FfiResult<bool> {
    session.has_primary_clock()
}

pub fn session_time(session: &Session) -> FfiResult<Option<FfiTimeCursor>> {
    session.time()
}

pub fn session_load_stimulus_vector_text(
    session: &Session,
    text: String,
) -> FfiResult<FfiStimulusVectorStatus> {
    session.load_stimulus_vector_text(&text)
}

pub fn session_graph_snapshot(session: &Session, graph: GraphId) -> FfiResult<GraphViewSnapshot> {
    session.graph_snapshot(graph)
}

pub fn session_root_graph(session: &Session) -> FfiResult<GraphId> {
    session.root_graph()
}

pub fn session_query_signal(session: &Session, id: SignalId) -> FfiResult<FfiLogicVec> {
    session.query_signal(id)
}
