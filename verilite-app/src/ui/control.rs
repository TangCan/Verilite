//! 控制栏（需求 FR-GUI-09、设计 §7.7 / §6.6）：菜单栏下方的第二条顶栏。
//!
//! 步进口径与 `SimHandle` 一致：**一步 = 一次 `step_*` 调用**。有主时钟时单步 = 一个周期
//! （`step_cycle`），无主时钟时单步 = 一个事件（`step_event`）；「运行 N」的分片由句柄自己
//! 记账，本栏每帧只调一次 `advance_run()`（FR-GUI-09、§6.6）。
//!
//! 按钮的点击判定与动作在同一行里顺序完成，读数画在动作之后：同帧点「单步」即见新 tick，
//! 不必等下一帧。UI 只经 `bridge` 拿内核类型（`StepError` 由 bridge 再导出）。
//!
//! 「丢弃修改」是七入口里唯一不碰句柄的一个：它只把工程回退到 `mark_applied` 留下的快照，
//! 仿真时间、DFF 状态与波形断点标记都留在已应用的那张网表上（需求 §4.6.2）。

use std::collections::HashSet;

use egui::Ui;
use verilite_core::{DiagCode, Diagnostic, SharedInstancePath};

use crate::bridge::{
    step_error_diagnostic, EditorHandle, SimHandle, StepError, DEFAULT_RUN_CYCLES_MAX,
};
use crate::diag::DiagnosticSink;
use crate::error::ApplyError;

/// 「运行 N」输入框的默认值（需求 FR-GUI-09）。
pub const DEFAULT_RUN_N: u64 = 100;

/// 「运行 N」的上界，与句柄的准入上限同一个常量：UI 先给界，句柄仍是最终裁判（§6.6）。
pub const RUN_N_MAX: u64 = DEFAULT_RUN_CYCLES_MAX;

/// 单步反馈持续的帧数（FR-GUI-08「单步有短暂反馈」）。按帧而非按秒：无头测试里
/// `Context::run_ui` 的时间由注入的事件决定，按秒的标记在收束帧里判不出来。
pub const FEEDBACK_FRAMES: u32 = 3;

/// 「模型已改，未应用」的提示色：pending 不是错误，不进 `DiagCode`，只在顶栏给个颜色。
pub const PENDING_TINT: egui::Color32 = egui::Color32::from_rgb(220, 180, 60);

/// 一帧的仿真读数，是 `TimeCursor` 的 app 侧快照：内核类型不外泄到面板字段。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Readout {
    pub tick: u64,
    pub cycle: Option<u64>,
    pub delta: u32,
}

#[derive(Debug)]
pub struct Control {
    /// 「运行 N」输入框的当前值。
    pub n: u64,
    /// 运行中：每帧续跑一片，暂停即停（剩余步数留在句柄里，§6.6）。
    pub running: bool,
    /// 本帧有值变化的驱动节点实例路径（FR-GUI-08 活跃节点高亮）。
    active: HashSet<SharedInstancePath>,
    /// 复位时刻的 tick：波形据此画垂直线（需求 §4.6.6）。换网表即失效。
    reset_at: Option<u64>,
    /// 「应用修改」清空波形历史的时刻：历史整块作废、时间不回滚，故画一根断点竖线说清这里断开
    /// （需求 §4.6.2「P0 清空并标记断点」）。新建句柄没有「之前的历史」，因此不标。
    break_at: Option<u64>,
    feedback: u32,
    readout: Option<Readout>,
}

impl Default for Control {
    fn default() -> Self {
        Self::new()
    }
}

impl Control {
    pub fn new() -> Self {
        Self {
            n: DEFAULT_RUN_N,
            running: false,
            active: HashSet::new(),
            reset_at: None,
            break_at: None,
            feedback: 0,
            readout: None,
        }
    }

    pub fn active(&self) -> &HashSet<SharedInstancePath> {
        &self.active
    }

    pub fn reset_at(&self) -> Option<u64> {
        self.reset_at
    }

    /// 「应用修改」清空波形历史的时刻（需求 §4.6.2）。
    pub fn break_at(&self) -> Option<u64> {
        self.break_at
    }

    pub fn readout(&self) -> Option<Readout> {
        self.readout
    }

    /// FR-GUI-08「单步有短暂反馈」的可见标记，按帧衰减。
    pub fn shows_feedback(&self) -> bool {
        self.feedback > 0
    }

    /// 换网表后作废与旧网表绑定的显示状态：活跃集合按旧实例路径记的、运行态跑的是旧句柄，读数则是
    /// 上一张网表的快照。时间本身不回滚（需求 §4.6.2「撤销不回滚仿真时间」），下一帧重新取。
    pub fn forget_run(&mut self) {
        self.active.clear();
        self.readout = None;
        self.running = false;
    }

    pub fn forget_project(&mut self) {
        self.forget_run();
        self.reset_at = None;
        self.break_at = None;
        self.feedback = 0;
    }

    pub fn show(
        &mut self,
        ui: &mut Ui,
        editor: &mut EditorHandle,
        sim: &mut Option<SimHandle>,
        sink: &mut DiagnosticSink,
    ) {
        if self.feedback > 0 {
            self.feedback -= 1;
        }
        // 模型一改就暂停，不等「应用修改」：pending 期间跑的是旧网表，画布上却是新图，
        // 再推进就把两者错开了（设计 §5.7 的暂停点）。
        if editor.is_pending() {
            self.running = false;
        }

        // 续跑：句柄被换掉或清空（换工程、丢弃编辑）时自动退出运行态。
        if self.running {
            match sim.as_mut() {
                None => self.running = false,
                Some(handle) => {
                    let stepped = handle.advance_run();
                    self.report(stepped, handle, sink);
                    // 跑完 N 步自动退出运行态：留在运行态会把单步与运行按钮永久灰着。
                    if handle.pending_cycles().is_none() {
                        self.running = false;
                    }
                }
            }
        }

        let live = sim.is_some();
        ui.horizontal(|ui| {
            ui.label("仿真");
            ui.separator();
            let apply = ui.add(egui::Button::new("应用修改")).clicked();
            // 「丢弃修改」只在 pending 时可用：没有未应用的编辑时它无事可做，留着只会让人以为能撤销仿真。
            let discard = ui
                .add_enabled(editor.is_pending(), egui::Button::new("丢弃修改"))
                .clicked();
            let single = ui
                .add_enabled(live && !self.running, egui::Button::new("单步"))
                .clicked();
            ui.add_enabled(
                live && !self.running,
                egui::DragValue::new(&mut self.n).range(1..=RUN_N_MAX),
            );
            let run = ui
                .add_enabled(live && !self.running, egui::Button::new("运行"))
                .clicked();
            let pause = ui
                .add_enabled(live && self.running, egui::Button::new("暂停"))
                .clicked();
            let reset = ui.add_enabled(live, egui::Button::new("复位")).clicked();

            if apply {
                self.apply(editor, sim, sink);
            }
            if discard {
                // 只回退编辑：句柄、仿真时间与波形断点标记都属于已应用的那张网表，丢弃未应用的改动
                // 不动它们（需求 §4.6.2）。
                editor.discard();
            }
            if single {
                self.single_step(sim, sink);
            }
            if run {
                self.start_run(sim, sink);
            }
            if pause {
                // 暂停即停：剩余步数留在句柄里，再点「运行」重新置目标（§6.6）。
                self.running = false;
            }
            if reset {
                self.reset(sim, sink);
            }

            ui.separator();
            if editor.is_pending() {
                ui.colored_label(PENDING_TINT, "模型已改，未应用");
                ui.separator();
            }
            match sim.as_ref() {
                None => {
                    ui.label("无仿真网表：先「应用修改」");
                }
                Some(handle) => {
                    let t = handle.time();
                    ui.label(format!(
                        "tick {} · cycle {} · delta {}",
                        t.tick,
                        t.cycle.map(|c| c.to_string()).unwrap_or_else(|| "-".into()),
                        t.delta
                    ));
                    if self.feedback > 0 {
                        ui.strong("刚步进");
                    }
                    if self.running {
                        match handle.pending_cycles() {
                            Some(left) => ui.label(format!("运行中 剩 {left}")),
                            None => ui.label("运行中"),
                        };
                    }
                }
            }
        });

        if self.running {
            // 空闲降频（§11.2）会把重绘压到 10Hz；运行期间由控制栏自己请求下一帧。
            ui.ctx().request_repaint();
        }

        self.settle(sim);
    }

    /// 单步：有主时钟走一个周期，无主时钟走一个事件（需求 FR-GUI-09）。
    fn single_step(&mut self, sim: &mut Option<SimHandle>, sink: &mut DiagnosticSink) {
        let Some(handle) = sim.as_mut() else {
            return;
        };
        let stepped = if handle.has_primary_clock() {
            handle.step_cycle()
        } else {
            handle.step_event()
        };
        self.report(stepped, handle, sink);
    }

    /// 「运行」= 置目标并推进本帧第一片；跑完（剩余为 `None`）就不再要续跑帧。
    fn start_run(&mut self, sim: &mut Option<SimHandle>, sink: &mut DiagnosticSink) {
        let Some(handle) = sim.as_mut() else {
            return;
        };
        let n = self.n;
        let started = handle.run_cycles(n);
        if started.is_ok() {
            self.running = handle.pending_cycles().is_some();
        }
        self.report(started, handle, sink);
    }

    /// 复位按需求 §4.6.6 的五步序列跑，且**不重置 tick**：按下时刻先记下来，波形画竖线用它。
    fn reset(&mut self, sim: &mut Option<SimHandle>, sink: &mut DiagnosticSink) {
        let Some(handle) = sim.as_mut() else {
            return;
        };
        self.reset_at = Some(handle.time().tick);
        self.running = false;
        let stepped = handle.run_reset_sequence();
        self.report(stepped, handle, sink);
    }

    /// 「应用修改」：降级 → 状态延续 → 提交编辑，三步只在全部成功时才走到底。
    ///
    /// 已有句柄就地 `rebuild`（保留 DFF 状态、Input 待生效值与仿真时间，需求 §4.6.2），没有句柄才
    /// 按默认限制新建一只。任何一步失败都**不提交**：旧句柄继续跑在旧网表上，pending 留在顶栏（§9.3）。
    fn apply(
        &mut self,
        editor: &mut EditorHandle,
        sim: &mut Option<SimHandle>,
        sink: &mut DiagnosticSink,
    ) {
        let netlist = match editor.apply() {
            Ok(netlist) => netlist,
            Err(e) => {
                sink.push(e.to_diagnostic());
                return;
            }
        };
        // 先把句柄从 `Option` 里取出来：延续失败要原样放回去，成功路径才在末尾统一装回。
        let started = match sim.take() {
            Some(mut handle) => match handle.rebuild(netlist) {
                Ok(()) => {
                    let tick = handle.time().tick;
                    Ok((handle, Some(tick)))
                }
                Err(e) => {
                    *sim = Some(handle);
                    Err(ApplyError::Rebuild(e).to_diagnostic())
                }
            },
            None => match SimHandle::with_defaults(netlist) {
                // 全新句柄没有「被清空的历史」，标断点反而是假信号。
                Ok(handle) => Ok((handle, None)),
                // 网表降级出来了却建不起句柄 = 空网表一类的初始化失败，落点同为 `Other`（§9.3）。
                Err(e) => Err(Diagnostic::error(DiagCode::Other, e.to_string())),
            },
        };
        let (handle, break_at) = match started {
            Ok(applied) => applied,
            Err(diag) => {
                sink.push(diag);
                return;
            }
        };
        *sim = Some(handle);
        editor.mark_applied();
        self.forget_run();
        self.reset_at = None;
        self.break_at = break_at;
    }

    /// 步进结果的统一处置：成功记反馈帧数并取读数；失败出诊断并终止本次运行
    /// （`pending_remaining` 已由句柄清空，§6.6）。
    fn report<T>(
        &mut self,
        stepped: Result<T, StepError>,
        handle: &SimHandle,
        sink: &mut DiagnosticSink,
    ) {
        match stepped {
            Ok(_) => self.feedback = FEEDBACK_FRAMES,
            Err(e) => {
                sink.push(step_error_diagnostic(&e));
                self.running = false;
            }
        }
        let t = handle.time();
        self.readout = Some(Readout {
            tick: t.tick,
            cycle: t.cycle,
            delta: t.delta,
        });
    }

    /// 事件队列每帧收口一次：活跃集合说的是「本帧改动了谁」，不跨帧累积。
    fn settle(&mut self, sim: &mut Option<SimHandle>) {
        self.active.clear();
        let Some(handle) = sim.as_mut() else {
            self.readout = None;
            return;
        };
        for event in handle.take_events() {
            if let Some(path) = event.path {
                self.active.insert(path);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_run_n_bounds_are_the_handle_constants() {
        assert_eq!(DEFAULT_RUN_N, 100);
        assert_eq!(RUN_N_MAX, 1_000_000);
    }

    #[test]
    fn a_fresh_bar_carries_no_run_state() {
        let c = Control::new();
        assert!(!c.running);
        assert_eq!(c.n, DEFAULT_RUN_N);
        assert!(c.active().is_empty());
        assert_eq!(c.reset_at(), None);
        assert_eq!(c.readout(), None);
        assert!(!c.shows_feedback());
    }

    #[test]
    fn forgetting_a_run_drops_readout_highlight_and_running() {
        use verilite_core::InstancePath;

        let mut c = Control::new();
        c.running = true;
        c.readout = Some(Readout {
            tick: 4,
            cycle: Some(2),
            delta: 0,
        });
        c.active.insert(InstancePath::root("clk").into());

        c.forget_run();
        assert!(!c.running);
        assert_eq!(c.readout(), None);
        assert!(c.active().is_empty());
    }

    #[test]
    fn feedback_lasts_the_documented_number_of_frames() {
        let mut c = Control::new();
        c.feedback = FEEDBACK_FRAMES;
        for _ in 0..FEEDBACK_FRAMES {
            assert!(c.shows_feedback());
            c.feedback -= 1;
        }
        assert!(!c.shows_feedback(), "标记只活 {FEEDBACK_FRAMES} 帧");
    }
}
