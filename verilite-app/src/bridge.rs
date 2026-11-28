//! GUI 与内核之间的唯一通道（设计 §6.6 / §9.3）。

use verilite_core::{
    lower_to_flat, CommandHistory, DiagCode, Diagnostic, FlatNetlist, GraphEditor, GraphId,
    InstancePath, LoadError, LogicVec, Project, SignalId, SimEvent, StimulusVector,
};
use verilite_emit::{emit, EmitError};
use verilite_sim::{
    SimConfig, SimInitError, Simulator, StepOutcome, StimulusVectorStatus, TimeCursor, WaveSlice,
};

/// 面板需要按变体判定步进与状态延续的失败，故内核错误类型经 bridge 再导出，UI 不直接依赖 `verilite_sim`。
pub use verilite_sim::{RebuildError, StepError};

use crate::diag::DiagnosticSink;
use crate::error::ApplyError;

/// 撤销栈深度：阶段 0 验收要能连撤 100 步（§13.1）。
const HISTORY_DEPTH: usize = 100;

/// `run_cycles` 的默认准入上限：需求 FR-GUI-09「运行 N」的 10^6（§6.6）。
pub const DEFAULT_RUN_CYCLES_MAX: u64 = 1_000_000;

/// 默认每帧预算 M（§7.7）；单位与 `run_cycles` 的 `n` 相同 = 一次 `step_*` 调用。
pub const DEFAULT_FRAME_BUDGET: u32 = 256;

pub struct EditorHandle {
    project: Project,
    history: CommandHistory,
    revision: u64,
    applied_revision: u64,
    /// `mark_applied()` 时保存；`discard()` 恢复。初值是传入 `project` 的克隆，
    /// 否则首次 `discard()` 会把已加载的工程清空（§6.6）。
    applied_snapshot: Project,
    diagnostics: Vec<Diagnostic>,
}

impl EditorHandle {
    pub fn new(project: Project) -> Self {
        Self {
            applied_snapshot: project.clone(),
            project,
            history: CommandHistory::new(HISTORY_DEPTH),
            revision: 0,
            applied_revision: 0,
            diagnostics: Vec::new(),
        }
    }

    pub fn editor(&mut self) -> GraphEditor<'_> {
        GraphEditor::new(
            &mut self.project,
            &mut self.history,
            &mut self.revision,
            &mut self.diagnostics,
        )
    }

    pub fn project(&self) -> &Project {
        &self.project
    }

    pub fn is_pending(&self) -> bool {
        self.revision != self.applied_revision
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn applied_revision(&self) -> u64 {
        self.applied_revision
    }

    pub fn take_diagnostics(&mut self) -> Vec<Diagnostic> {
        std::mem::take(&mut self.diagnostics)
    }

    /// 把当前工程降级成网表，**但不提交**。
    ///
    /// 提交要等状态延续也成功：`rebuild` 失败同样得保留 pending（§9.3），所以降级与提交分开，
    /// 中间那步由 app 拿着新网表去延续旧状态，成了再调 [`EditorHandle::mark_applied`]。
    /// 失败时快照与 `applied_revision` 都不动。
    pub fn apply(&mut self) -> Result<FlatNetlist, ApplyError> {
        Ok(lower_to_flat(&self.project, self.project.root)?)
    }

    /// 提交一次成功的应用：留下可恢复的快照，并把 `applied_revision` 追平 `revision`。
    pub fn mark_applied(&mut self) {
        self.applied_snapshot = self.project.clone();
        self.applied_revision = self.revision;
    }

    /// 丢弃未应用的编辑：恢复快照 + 清 history + `revision = applied_revision` + 清 diagnostics。
    pub fn discard(&mut self) {
        let snapshot = self.applied_snapshot.clone();
        self.project = snapshot;
        self.history.clear();
        self.revision = self.applied_revision;
        self.diagnostics.clear();
    }

    /// 打开工程：换入新模型，撤销栈与 revision 一并归零——旧工程的命令撤不到新工程上。
    pub fn open_project(&mut self, project: Project) {
        self.revision = 0;
        self.applied_revision = 0;
        self.diagnostics.clear();
        self.history = CommandHistory::new(HISTORY_DEPTH);
        self.applied_snapshot = project.clone();
        self.project = project;
    }
}

/// 仿真侧唯一通道：内核 `Simulator` + app 层的「运行 N」准入与分片（§6.6）。
///
/// 计量单位是**步**：一步 = 一次 `step_*` 调用。有主时钟时一步 = 一个周期（`step_cycle`），
/// 无主时钟时一步 = 一个 delta（`step_delta`，FR-GUI-09）；`n`、`pending_remaining`、
/// `frame_budget` 三者同单位，故 `min(frame_budget, remaining)` 两侧可直接比较。
#[derive(Debug)]
pub struct SimHandle {
    sim: Simulator,
    run_cycles_max: u64,
    frame_budget: u32,
    /// 分片续跑的剩余步数；`None` = 没有进行中的运行。
    pending_remaining: Option<u64>,
}

impl SimHandle {
    pub fn new(
        netlist: FlatNetlist,
        config: SimConfig,
        run_cycles_max: u64,
        frame_budget: u32,
    ) -> Result<Self, SimInitError> {
        Ok(Self {
            sim: Simulator::new(netlist, config)?,
            run_cycles_max,
            frame_budget,
            pending_remaining: None,
        })
    }

    /// 控制栏「应用修改」在**还没有句柄**时的入口：`SimConfig` 与两条上限都取默认，不外泄到 UI。
    /// 已有句柄走 [`SimHandle::rebuild`]。
    pub fn with_defaults(netlist: FlatNetlist) -> Result<Self, SimInitError> {
        Self::new(
            netlist,
            SimConfig::default(),
            DEFAULT_RUN_CYCLES_MAX,
            DEFAULT_FRAME_BUDGET,
        )
    }

    pub fn step_event(&mut self) -> Result<StepOutcome, StepError> {
        self.sim.step_event()
    }

    pub fn step_delta(&mut self) -> Result<StepOutcome, StepError> {
        self.sim.step_delta()
    }

    pub fn step_cycle(&mut self) -> Result<StepOutcome, StepError> {
        self.sim.step_cycle()
    }

    /// 置目标并推进本帧的第一片。
    ///
    /// 准入先于任何推进，且**只看本次请求的 `n`**：历史已推进步数与既有剩余都不参与，
    /// 故 `pending_remaining` 恒 ≤ `run_cycles_max`。
    pub fn run_cycles(&mut self, n: u64) -> Result<StepOutcome, StepError> {
        if n > self.run_cycles_max {
            // 不钳制：改成 max 会让 GUI 显示的「运行 N」与实际推进步数不符（§6.6）。
            // 也不动 pending_remaining：一次被拒的请求不该打断已经在跑的分片。
            return Err(StepError::RunCyclesLimitExceeded {
                requested: n,
                max: self.run_cycles_max,
            });
        }
        if n == 0 {
            self.pending_remaining = None;
            return Ok(StepOutcome::empty());
        }
        // 取代上一次未跑完的剩余，不与其相加。
        self.pending_remaining = Some(n);
        self.advance_run()
    }

    /// 跨帧续跑入口：每帧调一次，推进 `min(frame_budget, remaining)` 步。
    ///
    /// 「暂停即停」不需要取消接口——GUI 停止调用即停止推进，这里对 `None` 返回空 outcome 而不报错。
    pub fn advance_run(&mut self) -> Result<StepOutcome, StepError> {
        let Some(remaining) = self.pending_remaining else {
            return Ok(StepOutcome::empty());
        };
        let steps = remaining.min(self.frame_budget as u64);
        let outcome = self.advance(steps)?;
        self.pending_remaining = match remaining - steps {
            0 => None,
            left => Some(left),
        };
        Ok(outcome)
    }

    pub fn pending_cycles(&self) -> Option<u64> {
        self.pending_remaining
    }

    pub fn query_signal(&self, id: SignalId) -> &LogicVec {
        self.sim.query_signal(id)
    }

    pub fn query_waveform(&mut self, id: SignalId) -> WaveSlice<'_> {
        self.sim.query_waveform(id)
    }

    /// 端点 → net 的读数入口（§7.7 仿真回显与波形取迹）；`slot` 是编辑期 `Node.ports` 下标。
    pub fn signal_of_port(&self, path: &InstancePath, slot: u8) -> Option<SignalId> {
        self.sim.signal_of_port(path, slot)
    }

    pub fn take_events(&mut self) -> Vec<SimEvent> {
        self.sim.drain_events()
    }

    /// 累积诊断队列（§9.3）：app 每帧取走汇入 Sink，不重复 push `StepOutcome.diagnostics`。
    pub fn take_diagnostics(&mut self) -> Vec<Diagnostic> {
        self.sim.drain_diagnostics()
    }

    pub fn run_reset_sequence(&mut self) -> Result<StepOutcome, StepError> {
        self.sim.run_reset_sequence()
    }

    pub fn load_stimulus_vector(
        &mut self,
        vector: StimulusVector,
    ) -> Result<(), verilite_sim::StimulusVectorError> {
        self.sim.load_stimulus_vector(vector)
    }

    pub fn stimulus_vector_status(&self) -> Option<StimulusVectorStatus> {
        self.sim.stimulus_vector_status()
    }

    /// 「应用修改」的状态延续入口（需求 §4.6.2 / §5.7）：换网表但保留 DFF 状态、Input 待生效值与
    /// 时间游标。失败时内核状态一字不改，调用方留着旧句柄继续跑，`pending` 也就自然保留（§9.3）。
    ///
    /// 分片续跑的剩余步数与运行态由 UI 负责清（§7.7：pending 出现即暂停），句柄不自己停。
    pub fn rebuild(&mut self, netlist: FlatNetlist) -> Result<(), RebuildError> {
        self.sim.rebuild(netlist)
    }

    pub fn has_primary_clock(&self) -> bool {
        self.sim.has_primary_clock()
    }

    pub fn time(&self) -> TimeCursor {
        self.sim.time()
    }

    /// 按 `has_primary_clock()` 选步进线并推进 `steps` 步，合并各步的 outcome。
    ///
    /// 选线本身不会撞上 `NoPrimaryClock`（无主时钟走 `step_delta`），但步内仍可能撞上：
    /// 主时钟存在却被激励停掉时 `step_cycle` 报错。此时立即上抛并终止本次运行，
    /// 已推进的步与网表状态保留（§6.6、§9.4）。
    fn advance(&mut self, steps: u64) -> Result<StepOutcome, StepError> {
        let clocked = self.sim.has_primary_clock();
        let mut merged = StepOutcome::empty();
        for _ in 0..steps {
            let step = if clocked {
                self.sim.step_cycle()
            } else {
                self.sim.step_delta()
            };
            match step {
                Ok(outcome) => {
                    merged.events.extend(outcome.events);
                    merged.diagnostics.extend(outcome.diagnostics);
                }
                Err(e) => {
                    self.pending_remaining = None;
                    return Err(e);
                }
            }
        }
        Ok(merged)
    }
}

/// 加载并把成功与失败路径的诊断全部汇入 Sink（设计 §9.3）。
pub fn load_project(json: &str, sink: &mut DiagnosticSink) -> Result<Project, LoadError> {
    match Project::from_json(json) {
        Ok(loaded) => {
            sink.push_many(loaded.diagnostics);
            Ok(loaded.project)
        }
        Err(e) => {
            sink.push_many(load_error_diagnostics(&e));
            Err(e)
        }
    }
}

/// 读取、解析并按当前工程校验整份向量，最后才替换仿真句柄里的序列。
pub fn load_stimulus_vector_file(
    path: &str,
    editor: &EditorHandle,
    sim: &mut Option<SimHandle>,
    sink: &mut DiagnosticSink,
) -> Option<StimulusVectorStatus> {
    if editor.is_pending() {
        sink.push(Diagnostic::error(
            DiagCode::Other,
            "模型有未应用修改：先应用修改，再加载向量",
        ));
        return None;
    }
    if sim.is_none() {
        sink.push(Diagnostic::error(
            DiagCode::Other,
            "无仿真网表：先应用修改，再加载向量",
        ));
        return None;
    }
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => {
            sink.push(Diagnostic::error(
                DiagCode::Other,
                format!("read `{path}` failed: {error}"),
            ));
            return None;
        }
    };
    let vector = match StimulusVector::parse(&text) {
        Ok(vector) => vector,
        Err(error) => {
            sink.push(Diagnostic::error(
                DiagCode::ParamInvalid,
                format!("向量 `{path}` 解析失败：{error}"),
            ));
            return None;
        }
    };
    if let Err(error) = vector.validate(editor.project()) {
        sink.push(Diagnostic::error(
            DiagCode::ParamInvalid,
            format!("向量 `{path}` 校验失败：{error}"),
        ));
        return None;
    }
    let handle = sim.as_mut().expect("checked above");
    if let Err(error) = handle.load_stimulus_vector(vector) {
        sink.push(Diagnostic::error(
            DiagCode::ParamInvalid,
            format!("向量 `{path}` 与当前仿真网表不兼容，旧序列保持不变：{error}"),
        ));
        return None;
    }
    handle.stimulus_vector_status()
}

/// `StepError` → `Diagnostic`（设计 §6.7）：`DeltaLimitExceeded` 用 `DeltaLimit`，其余取 `Other`。
///
/// 三类失败都终止本次运行（`pending_remaining` 已清空），app 侧不必再调暂停。
pub fn step_error_diagnostic(e: &StepError) -> Diagnostic {
    match e {
        StepError::NoPrimaryClock | StepError::RunCyclesLimitExceeded { .. } => {
            Diagnostic::error(DiagCode::Other, e.to_string())
        }
        StepError::DeltaLimitExceeded { .. } => {
            Diagnostic::error(DiagCode::DeltaLimit, e.to_string())
        }
    }
}

/// 写工程文件。失败只出诊断，返回成败供调用方决定后续动作。
pub fn save_project_file(project: &Project, path: &str, sink: &mut DiagnosticSink) -> bool {
    let json = match project.to_json() {
        Ok(j) => j,
        Err(e) => {
            sink.push(Diagnostic::error(
                DiagCode::Other,
                format!("serialize failed: {e}"),
            ));
            return false;
        }
    };
    if let Err(e) = std::fs::write(path, json) {
        sink.push(Diagnostic::error(
            DiagCode::Other,
            format!("write `{path}` failed: {e}"),
        ));
        return false;
    }
    true
}

/// 读工程文件；成败与 `LoadedProject` 两侧诊断都汇入 Sink。
pub fn load_project_file(path: &str, sink: &mut DiagnosticSink) -> Option<Project> {
    let json = match std::fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            sink.push(Diagnostic::error(
                DiagCode::Other,
                format!("read `{path}` failed: {e}"),
            ));
            return None;
        }
    };
    load_project(&json, sink).ok()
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

/// 导入 Verilog；成功与失败两侧的诊断都汇入 Sink（设计 §5.2 / §9.3）。
/// 失败返回 `None`，调用方据此保持当前工程不动（需求 FR-VF-01）。
pub fn import_verilog_file(path: &str, sink: &mut DiagnosticSink) -> Option<Project> {
    match verilite_frontend::import(std::path::Path::new(path)) {
        Ok(loaded) => {
            sink.push_many(loaded.diagnostics);
            Some(loaded.project)
        }
        Err(e) => {
            sink.push_many(import_error_diagnostics(&e, path));
            None
        }
    }
}

/// 导出当前图的结构化 Verilog（设计 §6.7）。
pub fn export_verilog_file(
    project: &Project,
    graph: GraphId,
    path: &str,
    sink: &mut DiagnosticSink,
) -> bool {
    if path.trim().is_empty() {
        sink.push(Diagnostic::error(
            DiagCode::Other,
            "Verilog export path is empty",
        ));
        return false;
    }
    let text = match emit(project, graph) {
        Ok(text) => text,
        Err(error) => {
            sink.push(emit_error_diagnostic(&error));
            return false;
        }
    };
    if let Err(error) = std::fs::write(path, text) {
        sink.push(Diagnostic::error(
            DiagCode::Other,
            format!("write Verilog `{path}` failed: {error}"),
        ));
        return false;
    }
    true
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

/// `ImportError::Io` 不自带诊断，按 §9.3「app 转换」条就地转一条；其余三类原样汇入、不重复转换。
fn import_error_diagnostics(e: &verilite_frontend::ImportError, path: &str) -> Vec<Diagnostic> {
    use verilite_frontend::ImportError;
    match e {
        ImportError::Io(err) => vec![Diagnostic::error(
            DiagCode::Other,
            format!("read `{path}` failed: {err}"),
        )],
        ImportError::Parse(ds) | ImportError::Elaborate(ds) | ImportError::Validate(ds) => {
            ds.clone()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use verilite_core::{
        CircuitGraph, ClockStimulus, EditError, InstancePath, LowerError, NodeKind, PortKind,
        PrimitiveParams, Severity, SubmoduleRef,
    };
    use verilite_sim::{SimConfig, StepError};

    fn project() -> Project {
        let mut p = Project::default();
        p.graphs.insert(0, CircuitGraph::new(0, "top"));
        p.root = 0;
        p.next_graph_id = 1;
        p
    }

    #[test]
    fn emit_errors_use_the_documented_diagnostic_codes() {
        let cases = [
            (EmitError::UnknownGraph(99), DiagCode::Other),
            (
                EmitError::ParamInvalid {
                    node: 7,
                    reason: "bad params".into(),
                },
                DiagCode::ParamInvalid,
            ),
            (
                EmitError::EnableBoundaryUnsupported {
                    path: InstancePath::root("u0"),
                },
                DiagCode::ParamInvalid,
            ),
            (
                EmitError::LutXTableUnsupported { node: 8 },
                DiagCode::LutXTableUnsupported,
            ),
        ];
        for (error, code) in cases {
            let diagnostic = emit_error_diagnostic(&error);
            assert_eq!(diagnostic.code, code, "{error}");
            assert_eq!(diagnostic.severity, Severity::Error, "{error}");
            assert!(!diagnostic.message.is_empty(), "{error}");
        }
    }

    #[test]
    fn unknown_graph_export_does_not_touch_the_destination() {
        let path =
            std::env::temp_dir().join(format!("verilite-emit-unknown-{}.v", std::process::id()));
        std::fs::write(&path, "keep me").unwrap();
        let project = project();
        let before = project.to_json().unwrap();
        let mut sink = DiagnosticSink::new();

        assert!(!export_verilog_file(
            &project,
            99,
            path.to_str().unwrap(),
            &mut sink
        ));
        assert_eq!(sink.iter().last().unwrap().code, DiagCode::Other);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "keep me");
        assert_eq!(project.to_json().unwrap(), before);
        let _ = std::fs::remove_file(path);
    }

    fn boundary(kind: PortKind) -> PrimitiveParams {
        PrimitiveParams::Boundary { port_kind: kind }
    }

    #[test]
    fn new_handle_is_not_pending() {
        let h = EditorHandle::new(project());
        assert!(!h.is_pending());
        assert_eq!(h.revision(), 0);
        assert_eq!(h.applied_revision(), 0);
        assert_eq!(h.project().graphs.len(), 1);
    }

    #[test]
    fn apply_loweres_the_project_and_mark_applied_clears_pending() {
        let mut h = EditorHandle::new(project());
        h.editor()
            .add_node(0, NodeKind::Const, "c", PrimitiveParams::None)
            .unwrap();
        assert!(h.is_pending());

        let netlist = h.apply().unwrap();
        assert_eq!(netlist.nodes.len(), 1);
        assert_eq!(h.project().graphs[&0].nodes.len(), 1);
        assert!(
            h.is_pending(),
            "降级不等于提交：状态延续还没答应，pending 不能先清（§9.3）"
        );

        h.mark_applied();
        assert_eq!(h.revision(), h.applied_revision());
        assert!(!h.is_pending());
    }

    /// rebuild 失败时要能退回「不提交」：这正是降级与提交分两步的理由。
    #[test]
    fn an_uncommitted_apply_leaves_the_previous_revision_applied() {
        let mut h = EditorHandle::new(project());
        h.editor()
            .add_node(0, NodeKind::Const, "c", PrimitiveParams::None)
            .unwrap();
        h.apply().unwrap();
        h.mark_applied();

        h.editor()
            .add_node(0, NodeKind::Const, "d", PrimitiveParams::None)
            .unwrap();
        h.apply().unwrap();
        assert_eq!(h.applied_revision(), 1);
        assert!(h.is_pending());

        h.discard();
        assert_eq!(h.project().graphs[&0].nodes.len(), 1);
        assert!(!h.is_pending());
    }

    #[test]
    fn a_failed_apply_keeps_the_previous_snapshot_and_pending() {
        let mut h = EditorHandle::new(project());
        h.editor()
            .add_node(0, NodeKind::Const, "c", PrimitiveParams::None)
            .unwrap();
        assert_eq!(h.apply().unwrap().nodes.len(), 1);
        h.mark_applied();

        // 自实例化编辑期合法（§13.1），环要到降级才暴露。
        h.editor()
            .add_node(
                0,
                NodeKind::Submodule(SubmoduleRef { graph: 0 }),
                "me",
                PrimitiveParams::None,
            )
            .unwrap();
        assert_eq!(
            h.apply().unwrap_err(),
            ApplyError::Lower(LowerError::CycleDetected(vec![0, 0]))
        );
        assert!(h.is_pending(), "失败的 apply 不推进 applied_revision");
        assert_eq!(h.applied_revision(), 1);

        h.discard();
        assert_eq!(
            h.project().graphs[&0].nodes.len(),
            1,
            "回到上一次 apply 成功的快照"
        );
        assert!(!h.is_pending());
    }

    #[test]
    fn apply_failure_carries_a_diagnostic_for_the_panel() {
        let mut h = EditorHandle::new(project());
        h.editor()
            .add_node(
                0,
                NodeKind::Submodule(SubmoduleRef { graph: 0 }),
                "me",
                PrimitiveParams::None,
            )
            .unwrap();
        let diag = h.apply().unwrap_err().to_diagnostic();
        assert_eq!(diag.code, DiagCode::Other);
        assert_eq!(diag.severity, Severity::Error);
        assert!(diag.message.contains("cycle"), "{}", diag.message);
    }

    #[test]
    fn discard_restores_the_applied_project_and_clears_history() {
        let mut h = EditorHandle::new(project());
        h.editor()
            .add_node(0, NodeKind::Const, "c", PrimitiveParams::None)
            .unwrap();
        h.apply().unwrap();
        h.mark_applied();
        h.editor()
            .add_node(0, NodeKind::Const, "d", PrimitiveParams::None)
            .unwrap();
        assert_eq!(h.revision(), 2);

        h.discard();
        assert_eq!(h.project().graphs[&0].nodes.len(), 1);
        assert_eq!(h.revision(), h.applied_revision());
        assert!(!h.is_pending());
        assert!(
            h.take_diagnostics().is_empty(),
            "discard 清掉暂存的编辑诊断"
        );

        assert!(!h.editor().can_undo());
        assert!(matches!(h.editor().undo(), Err(EditError::HistoryEmpty)));
    }

    #[test]
    fn the_first_discard_restores_the_loaded_project() {
        let loaded = project();
        let mut h = EditorHandle::new(loaded.clone());
        h.editor()
            .add_node(0, NodeKind::Const, "c", PrimitiveParams::None)
            .unwrap();
        h.discard();
        assert_eq!(
            h.project(),
            &loaded,
            "未 apply 过时 discard 不得清空已加载工程"
        );
        assert!(!h.is_pending());
    }

    #[test]
    fn opening_a_project_rebases_the_snapshot() {
        let mut h = EditorHandle::new(project());
        h.editor()
            .add_node(0, NodeKind::Const, "stale", PrimitiveParams::None)
            .unwrap();
        let next = project();
        h.open_project(next.clone());
        assert_eq!(h.project(), &next);
        assert!(!h.is_pending());
        assert_eq!(h.revision(), 0);

        h.editor()
            .add_node(0, NodeKind::Const, "c", PrimitiveParams::None)
            .unwrap();
        h.discard();
        assert_eq!(
            h.project(),
            &next,
            "discard 回到新工程的打开态，而不是旧工程"
        );
    }

    #[test]
    fn successful_edit_bumps_revision_and_marks_pending() {
        let mut h = EditorHandle::new(project());
        h.editor()
            .add_node(0, NodeKind::Const, "c", PrimitiveParams::None)
            .unwrap();
        assert_eq!(h.revision(), 1);
        assert!(h.is_pending());
    }

    #[test]
    fn rejected_edit_keeps_revision_and_still_reports_diagnostic() {
        let mut h = EditorHandle::new(project());
        h.editor()
            .add_node(0, NodeKind::Const, "c", PrimitiveParams::None)
            .unwrap();
        let err = h
            .editor()
            .add_node(0, NodeKind::Input, "clk", boundary(PortKind::Data))
            .unwrap_err();
        assert!(matches!(err, verilite_core::EditError::Diagnostic(_)));
        assert_eq!(h.revision(), 1);
        assert_eq!(h.project().graphs[&0].nodes.len(), 1);
        let ds = h.take_diagnostics();
        assert!(ds
            .iter()
            .any(|d| d.code == DiagCode::ParamInvalid && d.severity == Severity::Error));
    }

    #[test]
    fn take_diagnostics_drains_the_staging_buffer() {
        let mut h = EditorHandle::new(project());
        assert!(h
            .editor()
            .add_node(0, NodeKind::Input, "clk", boundary(PortKind::Data))
            .is_err());
        assert!(!h.take_diagnostics().is_empty());
        assert!(h.take_diagnostics().is_empty());
    }

    #[test]
    fn every_frame_drain_reaches_the_sink() {
        let mut h = EditorHandle::new(project());
        let mut sink = DiagnosticSink::new();
        for i in 0..5 {
            h.editor()
                .add_node(0, NodeKind::Const, &format!("c{i}"), PrimitiveParams::None)
                .unwrap();
            assert!(h
                .editor()
                .add_node(0, NodeKind::Input, "clk", boundary(PortKind::Data))
                .is_err());
            sink.push_many(h.take_diagnostics());
        }
        assert_eq!(h.revision(), 5);
        assert_eq!(sink.len(), 5);
        assert_eq!(sink.dropped_count(), 0);
        assert!(sink.iter().all(|d| d.code == DiagCode::ParamInvalid));
    }

    #[test]
    fn load_success_feeds_loaded_project_diagnostics() {
        let json = project().to_json().unwrap();
        let mut sink = DiagnosticSink::new();
        let p = load_project(&json, &mut sink).unwrap();
        assert_eq!(p.graphs.len(), 1);
        assert_eq!(sink.len(), verilite_core::validate::check_all(&p).len());
    }

    #[test]
    fn load_invalid_project_feeds_every_diagnostic() {
        let mut p = project();
        for _ in 0..3 {
            let g = p.graphs.get_mut(&0).unwrap();
            let id = g.next_node_id;
            g.next_node_id += 1;
            g.nodes.insert(
                id,
                verilite_core::Node {
                    kind: NodeKind::Const,
                    name: "dup".into(),
                    ports: Default::default(),
                    params: PrimitiveParams::None,
                },
            );
        }
        let json = p.to_json().unwrap();

        let mut sink = DiagnosticSink::new();
        let err = load_project(&json, &mut sink).unwrap_err();
        let LoadError::InvalidProject(ds) = &err else {
            panic!("expected InvalidProject")
        };
        assert_eq!(ds.len(), 2);
        assert_eq!(sink.len(), ds.len());
        for (a, b) in sink.iter().zip(ds) {
            assert_eq!(a, b);
        }
    }

    #[test]
    fn load_json_error_is_converted_to_a_diagnostic() {
        let mut sink = DiagnosticSink::new();
        let err = load_project("{ not json", &mut sink).unwrap_err();
        assert!(matches!(err, LoadError::Json(_)));
        assert_eq!(sink.len(), 1);
        let d = sink.iter().next().unwrap();
        assert_eq!(d.code, DiagCode::ParseError);
        assert_eq!(d.severity, Severity::Error);
    }

    #[test]
    fn load_version_mismatch_is_converted_to_a_diagnostic() {
        let mut p = project();
        p.version = Project::current_version() + 1;
        let json = p.to_json().unwrap();
        let mut sink = DiagnosticSink::new();
        let err = load_project(&json, &mut sink).unwrap_err();
        assert!(matches!(err, LoadError::VersionMismatch { .. }));
        assert_eq!(sink.len(), 1);
        let d = sink.iter().next().unwrap();
        assert_eq!(d.code, DiagCode::VersionMismatch);
        assert_eq!(d.severity, Severity::Error);
        assert!(d.message.contains("does not match expected"));
    }

    /// 只有一个 `clk` 的工程。`running = false` 时主时钟仍然存在，只是被激励停着——
    /// `has_primary_clock()` 为真，`step_cycle` 仍报 `NoPrimaryClock`（需求 §4.6.5）。
    fn clocked_netlist(running: bool) -> FlatNetlist {
        clock_netlist(1, running)
    }

    /// 同上，但时钟周期可配：`rebuild` 要换一张「激励不一样」的网表来验证重新播种。
    fn clock_netlist(period_cycles: u64, running: bool) -> FlatNetlist {
        let mut p = project();
        let mut history = CommandHistory::new(8);
        let mut revision = 0u64;
        let mut diagnostics = Vec::new();
        GraphEditor::new(&mut p, &mut history, &mut revision, &mut diagnostics)
            .add_node(0, NodeKind::Clock, "clk", PrimitiveParams::None)
            .unwrap();
        p.stimulus.clock.insert(
            InstancePath::root("clk"),
            ClockStimulus {
                period_cycles,
                primary: true,
                running,
            },
        );
        lower_to_flat(&p, 0).unwrap()
    }

    /// 无主时钟的网表：只有一个 Const，`run_cycles` 只能走 `step_delta`。
    fn unclocked_netlist() -> FlatNetlist {
        let mut h = EditorHandle::new(project());
        h.editor()
            .add_node(0, NodeKind::Const, "c", PrimitiveParams::None)
            .unwrap();
        h.apply().unwrap()
    }

    fn sim(netlist: FlatNetlist, max: u64, budget: u32) -> SimHandle {
        SimHandle::new(netlist, SimConfig::default(), max, budget).unwrap()
    }

    #[test]
    fn run_cycles_slices_the_run_and_keeps_the_remaining_across_frames() {
        let mut h = sim(clocked_netlist(true), 1_000, 2);
        // P0 主时钟 period_cycles = 1 ⇒ 一步 = 一个周期 = 2 tick（需求 §4.6.7）。
        h.run_cycles(5).unwrap();
        assert_eq!(h.time().tick, 4, "首帧只推进 min(2, 5) 步");
        assert_eq!(h.pending_cycles(), Some(3), "剩余步数跨帧保留");

        h.advance_run().unwrap();
        assert_eq!(h.time().tick, 8);
        assert_eq!(h.pending_cycles(), Some(1));

        h.advance_run().unwrap();
        assert_eq!(h.time().tick, 10);
        assert_eq!(h.pending_cycles(), None, "归零后是 None，可判定运行已结束");

        let out = h.advance_run().unwrap();
        assert!(out.events.is_empty() && out.diagnostics.is_empty());
        assert_eq!(h.time().tick, 10, "没有进行中的运行就不推进（暂停即停）");
    }

    #[test]
    fn an_over_cap_request_is_rejected_without_touching_the_run() {
        let mut h = sim(clocked_netlist(true), 10, 2);
        h.run_cycles(8).unwrap();
        let (tick, pending) = (h.time().tick, h.pending_cycles());
        assert_eq!(pending, Some(6));

        assert_eq!(
            h.run_cycles(11).unwrap_err(),
            StepError::RunCyclesLimitExceeded {
                requested: 11,
                max: 10
            }
        );
        assert_eq!(h.pending_cycles(), pending, "被拒的请求不打断在跑的分片");
        assert_eq!(h.time().tick, tick, "拒绝不推进任何一步");

        // 恰好等于上限通过准入；置位是取代而非累加。
        h.run_cycles(10).unwrap();
        assert_eq!(h.pending_cycles(), Some(8), "取代之前的 6，不与之相加");
    }

    #[test]
    fn an_unclocked_run_steps_deltas() {
        let mut h = sim(unclocked_netlist(), 1_000, 256);
        assert!(!h.has_primary_clock());
        let out = h.run_cycles(3).unwrap();
        assert!(out.diagnostics.is_empty());
        assert_eq!(h.time().tick, 0, "step_delta 不推进 tick");
        assert_eq!(h.time().cycle, None, "无主时钟的 cycle 恒为 None");
        assert_eq!(h.pending_cycles(), None, "3 步在预算内一次跑完");

        // 计步口径不变：预算小于请求时仍按步分片。
        let mut tight = sim(unclocked_netlist(), 1_000, 2);
        tight.run_cycles(5).unwrap();
        assert_eq!(tight.pending_cycles(), Some(3));
        tight.advance_run().unwrap();
        assert_eq!(tight.pending_cycles(), Some(1));

        // 撞上车周期线仍然是 NoPrimaryClock——只有直接调用会走到这条错。
        assert_eq!(h.step_cycle().unwrap_err(), StepError::NoPrimaryClock);
    }

    #[test]
    fn a_stopped_primary_clock_ends_the_run_at_the_first_step() {
        let mut h = sim(clocked_netlist(false), 1_000, 4);
        assert!(h.has_primary_clock(), "激励停着不等于没有主时钟");
        assert_eq!(h.run_cycles(4).unwrap_err(), StepError::NoPrimaryClock);
        assert_eq!(h.pending_cycles(), None, "步内出错即终止本次运行");
        assert_eq!(h.time().tick, 0, "第一步就失败，故没有已推进的步");
    }

    #[test]
    fn zero_steps_never_enters_slicing() {
        let mut h = sim(clocked_netlist(true), 100, 4);
        h.run_cycles(10).unwrap();
        assert_eq!(h.pending_cycles(), Some(6));
        let tick = h.time().tick;

        let out = h.run_cycles(0).unwrap();
        assert!(out.events.is_empty() && out.diagnostics.is_empty());
        assert_eq!(h.pending_cycles(), None, "n == 0 不进分片");
        assert_eq!(h.time().tick, tick);
    }

    #[test]
    fn step_errors_map_to_the_documented_diagnostic_codes() {
        let cases = [
            StepError::NoPrimaryClock,
            StepError::DeltaLimitExceeded { tick: 7 },
            StepError::RunCyclesLimitExceeded {
                requested: 2_000_000,
                max: 1_000_000,
            },
        ];
        let mapped: Vec<(DiagCode, Severity)> = cases
            .iter()
            .map(|e| {
                let d = step_error_diagnostic(e);
                (d.code, d.severity)
            })
            .collect();
        assert_eq!(
            mapped,
            [
                (DiagCode::Other, Severity::Error),
                (DiagCode::DeltaLimit, Severity::Error),
                (DiagCode::Other, Severity::Error),
            ]
        );
        assert!(step_error_diagnostic(&cases[1]).message.contains('7'));
        assert!(step_error_diagnostic(&cases[2]).message.contains("2000000"));
    }

    #[test]
    fn the_kernel_queues_are_drained_through_the_handle() {
        let mut h = sim(clocked_netlist(true), 100, 2);
        h.run_cycles(2).unwrap();
        assert!(!h.take_events().is_empty(), "时钟沿事件经 handle 取走");
        assert!(h.take_events().is_empty(), "取走即清空");
        assert!(
            h.take_diagnostics().is_empty(),
            "孤立时钟不产生诊断；通道仍需可用"
        );
        assert_eq!(
            h.query_signal(u32::MAX),
            &LogicVec::from_slice(&[]),
            "未登记信号不 panic"
        );
        assert_eq!(h.query_signal(0).width, 1, "转发内核里时钟 net 的当前值");
        assert!(
            !h.query_waveform(0).changes.is_empty(),
            "两个 tick 的沿已进波形历史"
        );
    }

    #[test]
    fn an_empty_netlist_is_refused_at_construction() {
        let err = SimHandle::new(
            FlatNetlist::new(),
            SimConfig::default(),
            DEFAULT_RUN_CYCLES_MAX,
            DEFAULT_FRAME_BUDGET,
        )
        .unwrap_err();
        assert_eq!(err, SimInitError::NoNodes);
        assert_eq!(DEFAULT_RUN_CYCLES_MAX, 1_000_000);
        assert_eq!(DEFAULT_FRAME_BUDGET, 256);
    }

    /// 「应用修改」走的是同一个句柄：时间一格不退，历史从当前 tick 重新起记，激励按新网表重播种。
    #[test]
    fn a_rebuild_through_the_handle_keeps_the_time_and_restarts_the_history() {
        let mut h = sim(clocked_netlist(true), 100, 2);
        h.run_cycles(3).unwrap();
        let tick = h.time().tick;
        assert!(!h.query_waveform(0).changes.is_empty());

        h.rebuild(clock_netlist(2, true)).unwrap();
        assert_eq!(h.time().tick, tick, "换网表不回滚仿真时间（需求 §4.6.2）");
        assert!(h.has_primary_clock());
        assert_eq!(
            h.query_waveform(0).changes.first().unwrap().0,
            tick,
            "旧历史一条不留，从当前 tick 重新起记"
        );

        let before = h.time().tick;
        h.step_cycle().unwrap();
        assert_eq!(
            h.time().tick - before,
            4,
            "周期 2 ⇒ 一步 4 tick：时钟参数取的是新网表的激励，不是旧句柄里的那份"
        );
    }

    /// 内核拒收 = 旧网表照旧在跑，且 `pending` 由调用方留着（§9.3）。
    #[test]
    fn a_refused_rebuild_leaves_the_running_netlist_untouched() {
        let mut h = sim(clocked_netlist(true), 100, 2);
        h.run_cycles(2).unwrap();
        let (tick, wave) = (h.time().tick, h.query_waveform(0).changes.to_vec());

        let err = h.rebuild(FlatNetlist::new()).unwrap_err();
        assert!(
            matches!(err, RebuildError::IncompatibleNetlist(_)),
            "{err:?}"
        );
        assert_eq!(h.time().tick, tick, "拒绝不推进也不回滚任何一格");
        assert_eq!(
            h.query_waveform(0).changes,
            &wave[..],
            "旧网表的状态与历史都留在句柄里"
        );

        let diag = ApplyError::Rebuild(err).to_diagnostic();
        assert_eq!(diag.code, DiagCode::Other);
        assert_eq!(diag.severity, Severity::Error);
        assert!(
            diag.message.contains("incompatible netlist"),
            "{}",
            diag.message
        );
    }
}
