//! 主应用状态与面板布局（设计 §7.7 / §11.4）。

use std::path::PathBuf;
use std::time::{Duration, Instant};

use verilite_core::{CircuitGraph, GraphId, Project};

use crate::bridge::{EditorHandle, SimHandle};
use crate::diag::DiagnosticSink;
use crate::startup;
use crate::ui::canvas::Canvas;
use crate::ui::control::Control;
use crate::ui::diag::Diag;
use crate::ui::graphs::Graphs;
use crate::ui::inspector::{self, Inspector};
use crate::ui::keys;
use crate::ui::nav::Nav;
use crate::ui::palette;
use crate::ui::project;
use crate::ui::properties::Properties;
use crate::ui::shortcuts;
use crate::ui::stimulus::Stimulus;
use crate::ui::wave::{Marks, Wave, WaveView};

/// §11.2 帧时间计量的口径：时间常数 1ms 的 EMA，单帧超过 10ms 记一次掉帧。
const EMA_TAU_MS: f32 = 1.0;
const DROP_THRESHOLD_MS: f32 = 10.0;

/// §11.2 帧时间自适配：连续 2s 无输入后降到 10Hz 重绘。
const IDLE_THRESHOLD_S: f64 = 2.0;
const IDLE_REDRAW_MS: u64 = 100;

/// §11.5：B1 帧时间只能由 app 内建计时器测，criterion 驱动不了 egui 帧循环。
/// 计的是面板构建 + tessellation 的 CPU 耗时，不含 GPU 呈现。
#[derive(Debug, Default)]
pub struct FrameMeter {
    ema_ms: f32,
    mean_ms: f32,
    peak_ms: f32,
    dropped: u64,
    frames: u64,
}

impl FrameMeter {
    pub fn observe(&mut self, elapsed: Duration) {
        let ms = elapsed.as_secs_f32() * 1000.0;
        self.frames += 1;
        self.mean_ms += (ms - self.mean_ms) / self.frames as f32;
        let a = ms / (ms + EMA_TAU_MS);
        self.ema_ms += a * (ms - self.ema_ms);
        self.peak_ms = self.peak_ms.max(ms);
        if ms > DROP_THRESHOLD_MS {
            self.dropped += 1;
        }
    }

    pub fn ema_ms(&self) -> f32 {
        self.ema_ms
    }

    pub fn mean_ms(&self) -> f32 {
        self.mean_ms
    }

    pub fn peak_ms(&self) -> f32 {
        self.peak_ms
    }

    pub fn dropped(&self) -> u64 {
        self.dropped
    }

    pub fn frames(&self) -> u64 {
        self.frames
    }

    /// 分段验收：B1 物理窗口按相位读 peak / 掉帧，复位使读数从干净基线累计。
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

pub struct VeriliteApp {
    pub editor: EditorHandle,
    /// 已应用网表的仿真句柄：`None` = 还没「应用修改」或工程已换（§7.7 分层）。
    pub sim: Option<SimHandle>,
    pub sink: DiagnosticSink,
    pub diag: Diag,
    pub canvas: Canvas,
    pub control: Control,
    pub wave: Wave,
    pub properties: Properties,
    pub graphs: Graphs,
    pub stimulus: Stimulus,
    /// 顶栏两个路径框（§13.1 保存 / 加载、§5.2 Verilog 导入）。
    pub paths: project::Paths,
    /// 右栏当前页签。
    pub inspector: Inspector,
    pub current_graph: GraphId,
    /// 层次导航链（FR-GUI-12）：面包屑与双击进入共用的一份视图状态。
    pub nav: Nav,
    started: Instant,
    first_frame_ms: Option<f32>,
    startup_output: Option<PathBuf>,
    frames: FrameMeter,
    /// §11.2：默认连续重绘，连续 2s 无输入降到 10Hz。
    last_input_at: f64,
}

impl VeriliteApp {
    pub fn new() -> Self {
        Self {
            editor: EditorHandle::new(empty_project()),
            sim: None,
            sink: DiagnosticSink::new(),
            diag: Diag::new(),
            canvas: Canvas::new(),
            control: Control::new(),
            wave: Wave::new(),
            properties: Properties::new(),
            graphs: Graphs::new(),
            stimulus: Stimulus::new(),
            paths: project::Paths::default(),
            inspector: Inspector::Properties,
            current_graph: 0,
            nav: Nav::default(),
            started: startup::started_at(),
            first_frame_ms: None,
            startup_output: std::env::var_os("VERILITE_STARTUP_OUTPUT").map(PathBuf::from),
            frames: FrameMeter::default(),
            last_input_at: 0.0,
        }
    }

    /// B4 打点：`main` 入口到首帧 UI 构建完成的毫秒数，不含最终呈现。
    pub fn first_frame_ms(&self) -> Option<f32> {
        self.first_frame_ms
    }

    /// FR-GUI-06 / B1 的观测口径。
    pub fn frames(&self) -> &FrameMeter {
        &self.frames
    }
}

impl Default for VeriliteApp {
    fn default() -> Self {
        Self::new()
    }
}

/// §11.4：冷启动不加载上次项目，直接进空工程。
fn empty_project() -> Project {
    let mut p = Project::default();
    p.graphs.insert(0, CircuitGraph::new(0, "top"));
    p.root = 0;
    p.next_graph_id = 1;
    p
}

impl eframe::App for VeriliteApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let t0 = Instant::now();
        let (now, has_input) = ui.input(|i| (i.time, !i.events.is_empty()));
        if has_input {
            self.last_input_at = now;
        }

        shortcuts::handle(ui.ctx(), &mut self.editor);
        if ui.input(|i| i.key_pressed(egui::Key::F9)) {
            self.frames.reset();
        }

        // 导航链每帧对齐：子图面板点图名、诊断定位、换工程都是不经面包屑的跳切（§7.7）。
        self.nav.sync(self.current_graph);
        let mut crumb = None;

        egui::Panel::top("menu").show(ui, |ui| {
            project::show(
                ui,
                &mut self.paths,
                &mut self.editor,
                &mut self.sim,
                project::ProjectViews {
                    canvas: &mut self.canvas,
                    current_graph: &mut self.current_graph,
                    stimulus: &mut self.stimulus,
                    graphs: &mut self.graphs,
                    control: &mut self.control,
                },
                &mut self.sink,
            );
            ui.separator();
            ui.horizontal(|ui| {
                ui.strong("Verilite");
                ui.separator();
                if let Some(idx) = self.nav.bar(ui, self.editor.project()) {
                    crumb = self.nav.back_to(idx);
                }
                ui.separator();
                ui.label(format!("graph: {}", self.current_graph));
                ui.separator();
                ui.label(format!(
                    "nodes: {}/{}",
                    self.canvas.node_count(),
                    self.editor
                        .project()
                        .graphs
                        .get(&self.current_graph)
                        .map(|g| g.nodes.len())
                        .unwrap_or(0)
                ));
                ui.separator();
                ui.label(format!("lod: {:?}", self.canvas.lod()));
                if let Some(ms) = self.first_frame_ms {
                    ui.separator();
                    ui.label(format!("first frame: {ms:.0} ms"));
                }
                if self.frames.frames() > 0 {
                    ui.separator();
                    ui.label(format!(
                        "frame: {:.1} ms (peak {:.1}, 掉帧 {})",
                        self.frames.ema_ms(),
                        self.frames.peak_ms(),
                        self.frames.dropped()
                    ))
                    .on_hover_text("F9 复位帧计（B1 分段验收用）");
                }
            });
        });

        // 面包屑的返回落在画布之前：本帧就按目标图绘制，不必多等一帧。
        if let Some(graph) = crumb {
            self.current_graph = graph;
        }

        // 第二条顶栏：菜单栏只管工程与视图，步进与读数集中在这一行（FR-GUI-09）。
        egui::Panel::top("control").show(ui, |ui| {
            self.control
                .show(ui, &mut self.editor, &mut self.sim, &mut self.sink);
        });

        egui::Panel::bottom("diagnostics")
            .resizable(true)
            .default_size(120.0)
            .show(ui, |ui| {
                let model = self.editor.project();
                self.diag
                    .show(ui, model, &mut self.sink, &mut self.current_graph);
            });

        egui::Panel::left("palette")
            .resizable(true)
            .default_size(140.0)
            .show(ui, |ui| {
                palette::show(ui, self.editor.project(), self.current_graph);
            });

        egui::Panel::left("graphs")
            .resizable(true)
            .default_size(210.0)
            .show(ui, |ui| {
                // 画布在面板之后才绘制：这一帧拿到的选中是上一帧的快照，与属性面板同一条滞后通道。
                let picked = self.canvas.selected_set();
                self.graphs.show(
                    ui,
                    &mut self.editor,
                    &mut self.sink,
                    &mut self.current_graph,
                    &picked,
                );
            });

        // 属性、激励与已删除键按页签共用一列：并列会把画布压窄，垂直并列又两头都不够高。
        egui::Panel::right("inspector")
            .resizable(true)
            .default_size(280.0)
            .show(ui, |ui| {
                inspector::tab_bar(ui, &mut self.inspector);
                match self.inspector {
                    Inspector::Properties => {
                        let selected = self.canvas.selected();
                        self.properties.show(
                            ui,
                            &mut self.editor,
                            &mut self.sink,
                            self.current_graph,
                            selected,
                        );
                    }
                    Inspector::Stimulus => {
                        self.stimulus
                            .show(ui, &mut self.editor, &mut self.sim, &mut self.sink);
                    }
                    Inspector::Keys => {
                        keys::show(ui, &mut self.editor, &mut self.sink);
                    }
                }
            });

        // 波形紧贴画布，诊断留在最底：读仿真时眼睛在画布与波形之间来回，不该隔一栏诊断。
        egui::Panel::bottom("wave")
            .resizable(true)
            .default_size(220.0)
            .show(ui, |ui| {
                let marks = Marks {
                    reset_at: self.control.reset_at(),
                    break_at: self.control.break_at(),
                };
                self.wave.show(
                    ui,
                    self.sim.as_mut(),
                    &self.editor,
                    self.current_graph,
                    WaveView {
                        focus: self.canvas.focus(),
                        marks,
                    },
                    &mut self.sink,
                );
            });

        egui::CentralPanel::default().show(ui, |ui| {
            let active = self.control.active();
            self.canvas.show(
                ui,
                &mut self.editor,
                self.sim.as_ref(),
                active,
                self.current_graph,
            );
            // 双击进入子图：换图取在画布之后，与 `diag` 的 pending 定位同一条通道（§7.7）。
            if let Some(child) = self.canvas.take_enter() {
                self.nav.enter(child);
                self.current_graph = child;
            }
        });

        // 定位的选中要落在画布之后：同帧换图会把画布选中清掉（见 ui::diag 的 pending）。
        if let Some((_, id)) = self.diag.take_locate() {
            self.canvas.select(Some(id));
        }

        self.sink.push_many(self.editor.take_diagnostics());
        if let Some(handle) = &mut self.sim {
            // 内核侧诊断的固定汇入点（§9.3）；步进失败本身已由控制栏转换，不重复 push。
            self.sink.push_many(handle.take_diagnostics());
        }

        self.frames.observe(t0.elapsed());

        // 空闲降频只会减少重绘，不会增加：卡死风险为零，代价是 2s 无输入后
        // 每 100ms 一次。仿真运行期间由 §7.7 控制栏自行请求重绘（阶段 1a）。
        if now - self.last_input_at > IDLE_THRESHOLD_S {
            ui.ctx()
                .request_repaint_after(Duration::from_millis(IDLE_REDRAW_MS));
        }

        if self.first_frame_ms.is_none() {
            let elapsed_ms = self.started.elapsed().as_secs_f64() * 1000.0;
            self.first_frame_ms = Some(elapsed_ms as f32);
            if let Some(path) = self.startup_output.take() {
                let report = serde_json::json!({
                    "benchmark": "B4",
                    "mode": "main_to_first_ui_cpu_proxy",
                    "main_to_first_ui_ms": elapsed_ms,
                    "limit_ms": 2000.0,
                    "proxy_within_budget": elapsed_ms <= 2000.0,
                    "window_presented_measured": false,
                    "acceptance": "proxy only; B4 requires physical-window human sign-off",
                });
                if let Err(error) =
                    std::fs::write(&path, serde_json::to_string_pretty(&report).unwrap())
                {
                    eprintln!("failed to write startup benchmark {path:?}: {error}");
                }
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ms(v: f32) -> Duration {
        Duration::from_secs_f32(v / 1000.0)
    }

    #[test]
    fn frame_meter_tracks_mean_peak_and_drops() {
        let mut m = FrameMeter::default();
        for _ in 0..10 {
            m.observe(ms(8.0));
        }
        m.observe(ms(40.0));
        for _ in 0..10 {
            m.observe(ms(8.0));
        }
        assert_eq!(m.frames(), 21);
        assert_eq!(m.dropped(), 1, "只有超过 10ms 的单帧计为掉帧");
        assert!((m.peak_ms() - 40.0).abs() < 1.0, "peak={}", m.peak_ms());
        assert!(m.ema_ms() < m.peak_ms(), "EMA 必须被慢帧拉高但不等于峰值");
    }

    #[test]
    fn frame_meter_ema_converges_to_a_steady_frame_time() {
        let mut m = FrameMeter::default();
        for _ in 0..50 {
            m.observe(ms(4.0));
        }
        assert!((m.ema_ms() - 4.0).abs() < 0.1, "ema={}", m.ema_ms());
        assert_eq!(m.dropped(), 0);
    }

    #[test]
    fn frame_meter_reset_clears_every_counter() {
        let mut m = FrameMeter::default();
        for _ in 0..3 {
            m.observe(ms(20.0));
        }
        assert_eq!(m.frames(), 3);
        assert_eq!(m.dropped(), 3);
        m.reset();
        assert_eq!(m.frames(), 0);
        assert_eq!(m.dropped(), 0);
        assert_eq!(m.peak_ms(), 0.0);
        assert_eq!(m.mean_ms(), 0.0);
        assert_eq!(m.ema_ms(), 0.0);
    }
}
