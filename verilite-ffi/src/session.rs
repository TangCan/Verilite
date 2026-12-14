//! FFI Session — Editor + optional Sim + diagnostic buffer (IDL §3).

use std::sync::Mutex;

use verilite_core::{
    DiagCode, Diagnostic, EditError, GraphId, LoadError, NodeId, NodeKind, PortId, PrimitiveParams,
    Project, WireId,
};
use verilite_emit::{emit, EmitError};
use verilite_sim::StepError;

use crate::diag_sink::DiagnosticSink;
use crate::dto::{
    FfiDiagnostic, FfiError, FfiErrorCode, FfiLogicVec, FfiNodeView, FfiPortView, FfiResult,
    FfiStepOutcome, FfiStimulusVectorStatus, FfiTimeCursor, FfiWireView, GraphViewSnapshot,
};
use crate::editor::{ApplyError, EditorHandle};
use crate::sim::{step_error_diagnostic, SimHandle};
use crate::version::{AbiVersion, IDL_VERSION};

pub struct Session {
    inner: Mutex<SessionInner>,
}

struct SessionInner {
    editor: EditorHandle,
    sim: Option<SimHandle>,
    sink: DiagnosticSink,
}

impl Session {
    pub fn create() -> Self {
        Self {
            inner: Mutex::new(SessionInner {
                editor: EditorHandle::empty_root("top"),
                sim: None,
                sink: DiagnosticSink::new(),
            }),
        }
    }

    pub fn create_with_host_abi(host: AbiVersion) -> FfiResult<Self> {
        let lib = AbiVersion::current();
        if !lib.is_compatible_with(host) {
            return Err(FfiError::new(
                FfiErrorCode::AbiMismatch,
                format!(
                    "ABI mismatch: library {}.{}, host {}.{} (idl {IDL_VERSION})",
                    lib.major, lib.minor, host.major, host.minor
                ),
            ));
        }
        Ok(Self::create())
    }

    pub fn idl_version(&self) -> &'static str {
        IDL_VERSION
    }

    pub fn abi_version(&self) -> AbiVersion {
        AbiVersion::current()
    }

    fn lock(&self) -> FfiResult<std::sync::MutexGuard<'_, SessionInner>> {
        self.inner
            .lock()
            .map_err(|_| FfiError::new(FfiErrorCode::Internal, "session mutex poisoned"))
    }

    pub fn project_to_json(&self) -> FfiResult<String> {
        let g = self.lock()?;
        g.editor
            .project()
            .to_json()
            .map_err(|e| FfiError::new(FfiErrorCode::Internal, format!("serialize failed: {e}")))
    }

    pub fn load_project_json(&self, json: &str) -> FfiResult<()> {
        let mut g = self.lock()?;
        match Project::from_json(json) {
            Ok(loaded) => {
                g.sink.push_many(loaded.diagnostics);
                g.editor.open_project(loaded.project);
                g.sim = None;
                Ok(())
            }
            Err(e) => {
                let diags = load_error_diagnostics(&e);
                g.sink.push_many(diags.iter().cloned());
                Err(map_load_error(e).with_diagnostics(diags.iter().map(FfiDiagnostic::from)))
            }
        }
    }

    pub fn export_verilog(&self, graph: GraphId) -> FfiResult<String> {
        let g = self.lock()?;
        match emit(g.editor.project(), graph) {
            Ok(text) => Ok(text),
            Err(error) => {
                let diag = emit_error_diagnostic(&error);
                Err(FfiError::new(FfiErrorCode::Emit, error.to_string())
                    .with_diagnostics([FfiDiagnostic::from(diag)]))
            }
        }
    }

    pub fn revision(&self) -> FfiResult<u64> {
        Ok(self.lock()?.editor.revision())
    }

    pub fn applied_revision(&self) -> FfiResult<u64> {
        Ok(self.lock()?.editor.applied_revision())
    }

    pub fn is_pending(&self) -> FfiResult<bool> {
        Ok(self.lock()?.editor.is_pending())
    }

    pub fn take_diagnostics(&self) -> FfiResult<Vec<FfiDiagnostic>> {
        let mut g = self.lock()?;
        let mut out: Vec<_> = g.sink.take_all().iter().map(FfiDiagnostic::from).collect();
        out.extend(g.editor.take_diagnostics().iter().map(FfiDiagnostic::from));
        if let Some(sim) = g.sim.as_mut() {
            out.extend(sim.take_diagnostics().iter().map(FfiDiagnostic::from));
        }
        Ok(out)
    }

    pub fn discard(&self) -> FfiResult<()> {
        let mut g = self.lock()?;
        g.editor.discard();
        Ok(())
    }

    pub fn edit_add_node(
        &self,
        graph: GraphId,
        kind: NodeKind,
        name: &str,
        params: Option<PrimitiveParams>,
    ) -> FfiResult<NodeId> {
        let mut g = self.lock()?;
        let params = params.unwrap_or(PrimitiveParams::None);
        g.editor
            .editor()
            .add_node(graph, kind, name, params)
            .map_err(map_edit_error)
    }

    pub fn edit_connect(
        &self,
        graph: GraphId,
        from_node: NodeId,
        from_port: PortId,
        to_node: NodeId,
        to_port: PortId,
    ) -> FfiResult<WireId> {
        let mut g = self.lock()?;
        g.editor
            .editor()
            .connect(graph, (from_node, from_port), (to_node, to_port))
            .map_err(map_edit_error)
    }

    pub fn edit_move_node(&self, graph: GraphId, node: NodeId, pos: [f32; 2]) -> FfiResult<()> {
        let mut g = self.lock()?;
        g.editor
            .editor()
            .move_node(graph, node, pos)
            .map_err(map_edit_error)
    }

    pub fn edit_remove_node(&self, graph: GraphId, node: NodeId) -> FfiResult<()> {
        let mut g = self.lock()?;
        g.editor
            .editor()
            .remove_node(graph, node)
            .map_err(map_edit_error)
    }

    pub fn undo(&self) -> FfiResult<()> {
        let mut g = self.lock()?;
        g.editor.editor().undo().map_err(map_edit_error)
    }

    pub fn redo(&self) -> FfiResult<()> {
        let mut g = self.lock()?;
        g.editor.editor().redo().map_err(map_edit_error)
    }

    pub fn apply_and_rebuild(&self) -> FfiResult<()> {
        let mut g = self.lock()?;
        let netlist = g.editor.apply().map_err(map_apply_error)?;
        match g.sim.as_mut() {
            None => match SimHandle::with_defaults(netlist) {
                Ok(sim) => {
                    g.sim = Some(sim);
                    g.editor.mark_applied();
                    Ok(())
                }
                Err(e) => Err(FfiError::new(FfiErrorCode::SimInit, e.to_string())),
            },
            Some(sim) => match sim.rebuild(netlist) {
                Ok(()) => {
                    g.editor.mark_applied();
                    Ok(())
                }
                Err(e) => Err(FfiError::new(FfiErrorCode::ApplyRebuild, e.to_string())),
            },
        }
    }

    pub fn step_cycle(&self) -> FfiResult<FfiStepOutcome> {
        let mut g = self.lock()?;
        let sim = g
            .sim
            .as_mut()
            .ok_or_else(|| FfiError::new(FfiErrorCode::SimInit, "no simulation; apply first"))?;
        match sim.step_cycle() {
            Ok(outcome) => Ok(FfiStepOutcome::from(&outcome)),
            Err(e) => {
                let diag = step_error_diagnostic(&e);
                g.sink.push(diag.clone());
                Err(map_step_error(e).with_diagnostics([FfiDiagnostic::from(diag)]))
            }
        }
    }

    pub fn step_delta(&self) -> FfiResult<FfiStepOutcome> {
        let mut g = self.lock()?;
        let sim = g
            .sim
            .as_mut()
            .ok_or_else(|| FfiError::new(FfiErrorCode::SimInit, "no simulation; apply first"))?;
        match sim.step_delta() {
            Ok(outcome) => Ok(FfiStepOutcome::from(&outcome)),
            Err(e) => {
                let diag = step_error_diagnostic(&e);
                g.sink.push(diag.clone());
                Err(map_step_error(e).with_diagnostics([FfiDiagnostic::from(diag)]))
            }
        }
    }

    pub fn run_cycles(&self, n: u64) -> FfiResult<FfiStepOutcome> {
        let mut g = self.lock()?;
        let sim = g
            .sim
            .as_mut()
            .ok_or_else(|| FfiError::new(FfiErrorCode::SimInit, "no simulation; apply first"))?;
        match sim.run_cycles(n) {
            Ok(outcome) => Ok(FfiStepOutcome::from(&outcome)),
            Err(e) => {
                let diag = step_error_diagnostic(&e);
                g.sink.push(diag.clone());
                Err(map_step_error(e).with_diagnostics([FfiDiagnostic::from(diag)]))
            }
        }
    }

    pub fn advance_run(&self) -> FfiResult<FfiStepOutcome> {
        let mut g = self.lock()?;
        let sim = g
            .sim
            .as_mut()
            .ok_or_else(|| FfiError::new(FfiErrorCode::SimInit, "no simulation; apply first"))?;
        match sim.advance_run() {
            Ok(outcome) => Ok(FfiStepOutcome::from(&outcome)),
            Err(e) => {
                let diag = step_error_diagnostic(&e);
                g.sink.push(diag.clone());
                Err(map_step_error(e).with_diagnostics([FfiDiagnostic::from(diag)]))
            }
        }
    }

    pub fn pending_cycles(&self) -> FfiResult<Option<u64>> {
        let g = self.lock()?;
        Ok(g.sim.as_ref().and_then(|s| s.pending_cycles()))
    }

    pub fn has_primary_clock(&self) -> FfiResult<bool> {
        let g = self.lock()?;
        Ok(g.sim
            .as_ref()
            .map(|s| s.has_primary_clock())
            .unwrap_or(false))
    }

    pub fn time(&self) -> FfiResult<Option<FfiTimeCursor>> {
        let g = self.lock()?;
        Ok(g.sim.as_ref().map(|s| FfiTimeCursor::from(s.time())))
    }

    pub fn load_stimulus_vector_text(&self, text: &str) -> FfiResult<FfiStimulusVectorStatus> {
        let mut g = self.lock()?;
        if g.editor.is_pending() {
            let d = Diagnostic::error(DiagCode::Other, "模型有未应用修改：先应用修改，再加载向量");
            g.sink.push(d.clone());
            return Err(
                FfiError::new(FfiErrorCode::StimulusVector, d.message.clone())
                    .with_diagnostics([FfiDiagnostic::from(d)]),
            );
        }
        if g.sim.is_none() {
            let d = Diagnostic::error(DiagCode::Other, "无仿真网表：先应用修改，再加载向量");
            g.sink.push(d.clone());
            return Err(
                FfiError::new(FfiErrorCode::StimulusVector, d.message.clone())
                    .with_diagnostics([FfiDiagnostic::from(d)]),
            );
        }
        let vector = verilite_core::StimulusVector::parse(text).map_err(|e| {
            FfiError::new(
                FfiErrorCode::StimulusVector,
                format!("vector parse failed: {e}"),
            )
        })?;
        vector.validate(g.editor.project()).map_err(|e| {
            FfiError::new(
                FfiErrorCode::StimulusVector,
                format!("vector validate failed: {e}"),
            )
        })?;
        let sim = g
            .sim
            .as_mut()
            .ok_or_else(|| FfiError::new(FfiErrorCode::SimInit, "no simulation"))?;
        sim.load_stimulus_vector(vector)
            .map_err(|e| FfiError::new(FfiErrorCode::StimulusVector, e.to_string()))?;
        Ok(sim
            .stimulus_vector_status()
            .map(FfiStimulusVectorStatus::from)
            .unwrap_or(FfiStimulusVectorStatus {
                base_tick: 0,
                end_tick: 0,
                total: 0,
                remaining: 0,
            }))
    }

    pub fn graph_snapshot(&self, graph: GraphId) -> FfiResult<GraphViewSnapshot> {
        let g = self.lock()?;
        let project = g.editor.project();
        let cg = project
            .graphs
            .get(&graph)
            .ok_or_else(|| FfiError::new(FfiErrorCode::Edit, format!("unknown graph {graph}")))?;
        let mut nodes = Vec::new();
        for (id, node) in &cg.nodes {
            let ports = node
                .ports
                .iter()
                .filter_map(|pid| {
                    cg.ports.get(pid).map(|p| FfiPortView {
                        id: *pid,
                        name: p.name.clone(),
                        direction: p.direction,
                        width: p.width,
                        kind: p.kind,
                    })
                })
                .collect();
            let params_json = serde_json::to_string(&node.params).unwrap_or_else(|_| "null".into());
            nodes.push(FfiNodeView {
                id: *id,
                kind: node.kind,
                name: node.name.clone(),
                ports,
                position: cg.layout.positions.get(id).copied(),
                params_json,
            });
        }
        nodes.sort_by_key(|n| n.id);
        let mut wires = Vec::new();
        for (id, w) in &cg.wires {
            wires.push(FfiWireView {
                id: *id,
                from_node: w.from.0,
                from_port: w.from.1,
                to_node: w.to.0,
                to_port: w.to.1,
                width: w.width,
            });
        }
        wires.sort_by_key(|w| w.id);
        Ok(GraphViewSnapshot {
            graph_id: graph,
            revision: g.editor.revision(),
            nodes,
            wires,
        })
    }

    pub fn root_graph(&self) -> FfiResult<GraphId> {
        Ok(self.lock()?.editor.root_graph())
    }

    pub fn query_signal(&self, id: verilite_core::SignalId) -> FfiResult<FfiLogicVec> {
        let g = self.lock()?;
        let sim = g
            .sim
            .as_ref()
            .ok_or_else(|| FfiError::new(FfiErrorCode::SimInit, "no simulation; apply first"))?;
        Ok(FfiLogicVec::from(sim.query_signal(id)))
    }
}

fn load_error_diagnostics(e: &LoadError) -> Vec<Diagnostic> {
    match e {
        LoadError::InvalidProject(ds) => ds.clone(),
        LoadError::Json(err) => vec![Diagnostic::error(DiagCode::ParseError, err.to_string())],
        LoadError::VersionMismatch { found, expected } => vec![Diagnostic::error(
            DiagCode::VersionMismatch,
            format!("project version {found} does not match expected {expected}"),
        )],
    }
}

fn map_load_error(e: LoadError) -> FfiError {
    match e {
        LoadError::Json(err) => FfiError::new(FfiErrorCode::LoadJson, err.to_string()),
        LoadError::VersionMismatch { found, expected } => FfiError::new(
            FfiErrorCode::LoadVersionMismatch,
            format!("project version {found} does not match expected {expected}"),
        ),
        LoadError::InvalidProject(_) => FfiError::new(FfiErrorCode::LoadInvalid, "invalid project"),
    }
}

fn map_edit_error(e: EditError) -> FfiError {
    FfiError::new(FfiErrorCode::Edit, e.to_string())
}

fn map_apply_error(e: ApplyError) -> FfiError {
    match e {
        ApplyError::Lower(e) => FfiError::new(FfiErrorCode::ApplyLower, e.to_string()),
        ApplyError::Rebuild(e) => FfiError::new(FfiErrorCode::ApplyRebuild, e.to_string()),
    }
}

fn map_step_error(e: StepError) -> FfiError {
    match e {
        StepError::NoPrimaryClock => FfiError::new(FfiErrorCode::StepNoPrimaryClock, e.to_string()),
        StepError::RunCyclesLimitExceeded { .. } => {
            FfiError::new(FfiErrorCode::StepRunLimit, e.to_string())
        }
        StepError::DeltaLimitExceeded { .. } => {
            FfiError::new(FfiErrorCode::StepDeltaLimit, e.to_string())
        }
    }
}

fn emit_error_diagnostic(error: &EmitError) -> Diagnostic {
    let code = match error {
        EmitError::UnknownGraph(_) => DiagCode::Other,
        EmitError::ParamInvalid { .. } | EmitError::EnableBoundaryUnsupported { .. } => {
            DiagCode::ParamInvalid
        }
        EmitError::LutXTableUnsupported { .. } => DiagCode::LutXTableUnsupported,
    };
    Diagnostic::error(code, error.to_string())
}
