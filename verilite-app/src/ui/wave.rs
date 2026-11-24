//! 波形面板（需求 FR-GUI-11、设计 §7.7）：画布下方的 `egui_plot` 阶梯线视图。
//!
//! 迹线取的是**已应用网表**的 root 已连接 net 历史（`SimHandle::query_waveform`），一根 net 一条，
//! 以源端「节点名 端口名」命名，按 net ID 升序——排序口径与内核的事件排序一致（§7.2），
//! 面板不再自己排一遍。横轴是 tick，一步 = 一次 `step_*` 调用（§6.6）。
//!
//! 阶梯线不是 `egui_plot` 的图元类型：每次变化写成「旧电平持续到此刻，再垂直跳到新电平」
//! 的两个点，折线自己就成阶梯。`Line` 0.37 没有平滑开关，折线按点直连，竖段不会被磨圆。
//!
//! 「聚焦」是**高亮不是过滤**：点连线上的取值片（`ui::canvas` 的 app 侧叠层，egui-snarl 的
//! wire widget 钩子在 0.12 是死代码）选中一根 net 后，该迹线换成前景色加粗，其余照旧画——
//! 把别的迹线藏起来会让「波形随仿真推进」在下一帧看起来像回归。聚焦由画布在帧末写回，
//! 本面板声明在画布之前，故晚一帧生效（同 §7.7 的诊断口径）。
//!
//! 时间轴上有两类标记，都由控制栏给出、都是 app 侧记下的时刻：复位（需求 §4.6.6：不重置 tick，
//! 只标出按下点）与断点（需求 §4.6.2：「应用修改」把历史整块清空，此处往后的迹线是新的一段记录）。
//! 内核不存标记——`rebuild` 只负责清空历史，「标记断点」是面板的事。

use egui::Ui;
use verilite_core::{CircuitGraph, Direction, GraphId, LogicVec, NodeId, Project, SignalId};

use crate::bridge::{EditorHandle, SimHandle};
use crate::diag::DiagnosticSink;
use crate::ui::echo;
use crate::waveform_export::{export_file, WaveformFormat};

/// 每帧最多画这么多条迹线：迹线数随网表规模线性增长，不设上限会把帧预算花在画图上
/// （NFR-03 B1）。超出时按 net ID 升序取前若干条，聚焦那条始终保留。
pub const MAX_TRACES: usize = 64;

/// 聚焦迹线的颜色：与五档取值色都拉开，否则「聚焦」会被读成某个电平。
pub const FOCUS_TINT: egui::Color32 = egui::Color32::from_rgb(240, 240, 255);

/// 未聚焦迹线的默认色：取值着色属于画布上的连线（FR-GUI-08），波形这里只辨「哪条是聚焦的」。
pub const TRACE_TINT: egui::Color32 = egui::Color32::from_rgb(140, 150, 170);

/// 复位垂直线的颜色（需求 §4.6.6：复位不重置 tick，竖线标出按下时刻）。
pub const RESET_TINT: egui::Color32 = egui::Color32::from_rgb(200, 120, 220);

/// 断点垂直线的颜色：「应用修改」把历史整块清空，此处往后的迹线与之前不是同一段记录（需求 §4.6.2）。
pub const BREAK_TINT: egui::Color32 = egui::Color32::from_rgb(230, 160, 90);

/// 时间轴上的两类标记，都由控制栏给出（需求 §4.6.6 复位、§4.6.2 断点）。
#[derive(Debug, Clone, Copy, Default)]
pub struct Marks {
    pub reset_at: Option<u64>,
    pub break_at: Option<u64>,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct WaveView {
    pub focus: Option<SignalId>,
    pub marks: Marks,
}

impl Marks {
    /// 按画图顺序给出 `(名称, 颜色, tick)`；没有该标记就不出这条线。
    fn lines(&self) -> impl Iterator<Item = (&'static str, egui::Color32, u64)> {
        [
            (self.reset_at, "复位", RESET_TINT),
            (self.break_at, "断点", BREAK_TINT),
        ]
        .into_iter()
        .filter_map(|(at, name, tint)| at.map(|tick| (name, tint, tick)))
    }
}

/// 一条迹线：net、显示名与阶梯点 `[tick, level]`。
#[derive(Debug, Clone, PartialEq)]
pub struct Trace {
    pub signal: SignalId,
    pub name: String,
    pub points: Vec<[f64; 2]>,
    pub focused: bool,
}

#[derive(Debug, Default)]
pub struct Wave {
    traces: Vec<Trace>,
    focus: Option<SignalId>,
    focus_name: String,
    marks: Marks,
    export_path: String,
}

impl Wave {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn traces(&self) -> &[Trace] {
        &self.traces
    }

    pub fn focus(&self) -> Option<SignalId> {
        self.focus
    }

    /// 聚焦迹线的显示名；没有聚焦时为空串。
    pub fn focus_name(&self) -> &str {
        &self.focus_name
    }

    pub fn marks(&self) -> Marks {
        self.marks
    }

    pub fn show(
        &mut self,
        ui: &mut Ui,
        mut sim: Option<&mut SimHandle>,
        editor: &EditorHandle,
        graph: GraphId,
        view: WaveView,
        sink: &mut DiagnosticSink,
    ) {
        self.focus = view.focus;
        self.marks = view.marks;
        self.traces.clear();
        self.focus_name.clear();

        ui.horizontal(|ui| {
            ui.label("波形导出");
            ui.add(
                egui::TextEdit::singleline(&mut self.export_path)
                    .hint_text("waveform path")
                    .desired_width(220.0),
            );
            if ui.button("导出 VCD").clicked() {
                export_file(
                    &self.export_path,
                    WaveformFormat::Vcd,
                    sim.as_deref_mut(),
                    editor,
                    graph,
                    sink,
                );
            }
            if ui.button("导出 CSV").clicked() {
                export_file(
                    &self.export_path,
                    WaveformFormat::Csv,
                    sim.as_deref_mut(),
                    editor,
                    graph,
                    sink,
                );
            }
        });

        let project = editor.project();
        let Some(handle) = sim else {
            ui.label("波形：无仿真网表，先「应用修改」");
            return;
        };
        if project.root != graph {
            // 画布显示的是图而不是某一次实例，子图的 net 要到层次实例路径可选才有意义。
            ui.label("波形：阶段 1a 只画 root 图的 net，子图实例路径见阶段 1b");
            return;
        }
        let Some(g) = project.graphs.get(&graph) else {
            ui.label("波形：当前图不存在");
            return;
        };

        let mut nets = driven_nets(handle, project, graph, g);
        nets.sort_by_key(|(signal, _)| *signal);
        if let Some(focused) = view.focus {
            if !nets.iter().any(|(s, _)| *s == focused) {
                nets.push((focused, format!("net {focused}")));
            }
        }

        for (signal, name) in nets {
            let focused = view.focus == Some(signal);
            if focused {
                self.focus_name = name.clone();
            } else if self.traces.len() >= MAX_TRACES {
                continue;
            }
            self.traces.push(Trace {
                signal,
                name,
                points: staircase(handle.query_waveform(signal).changes),
                focused,
            });
        }

        ui.horizontal(|ui| {
            ui.label(format!("波形 · {} 条迹线", self.traces.len()));
            if !self.focus_name.is_empty() {
                ui.colored_label(FOCUS_TINT, format!("聚焦 {}", self.focus_name));
            }
            for (name, tint, tick) in self.marks.lines() {
                ui.colored_label(tint, format!("{name} @ {tick}"));
            }
        });

        let bounds = self.level_bounds();
        egui_plot::Plot::new("verilite-wave")
            .min_size(egui::vec2(320.0, 160.0))
            .show(ui, |plot_ui| {
                for trace in &self.traces {
                    let line = egui_plot::Line::new(trace.name.as_str(), trace.points.clone())
                        .width(if trace.focused { 2.5 } else { 1.25 })
                        .color(if trace.focused {
                            FOCUS_TINT
                        } else {
                            TRACE_TINT
                        });
                    plot_ui.line(line);
                }
                if let Some((lo, hi)) = bounds {
                    // 0.37 的 `Line` 没有「不进图例」开关，标记竖线就以各自的名字进图例。
                    for (name, tint, tick) in self.marks.lines() {
                        let line =
                            egui_plot::Line::new(name, vec![[tick as f64, lo], [tick as f64, hi]])
                                .width(1.5)
                                .color(tint);
                        plot_ui.line(line);
                    }
                }
            });
    }

    /// 全部迹线的电平上下界，供复位垂直线定长短。没有迹线时 `None`。
    fn level_bounds(&self) -> Option<(f64, f64)> {
        let mut bounds: Option<(f64, f64)> = None;
        for trace in &self.traces {
            for &[_, y] in &trace.points {
                let (lo, hi) = bounds.get_or_insert((y, y));
                *lo = lo.min(y);
                *hi = hi.max(y);
            }
        }
        bounds
    }
}

/// 变化序列 → 阶梯点：每个变化先补一个「旧电平拖到此刻」的点，再跳到新电平。
/// 首条记录直接落在自己的电平上——历史的第一条就是该 net 的初值。
pub fn staircase(changes: &[(u64, LogicVec)]) -> Vec<[f64; 2]> {
    let mut points = Vec::with_capacity(changes.len() * 2);
    let mut previous: Option<f64> = None;
    for (tick, value) in changes {
        let level = echo::wave_level(value);
        if let Some(old) = previous {
            points.push([*tick as f64, old]);
        }
        points.push([*tick as f64, level]);
        previous = Some(level);
    }
    points
}

/// root 已连接 net：优先列输出端口，再补只能从目的端解析的源端（如 Submodule 输出）。
/// 显示名取源端「节点名 端口名」，同一 net 只保留一条。
pub(crate) fn driven_nets(
    handle: &SimHandle,
    project: &Project,
    graph: GraphId,
    g: &CircuitGraph,
) -> Vec<(SignalId, String)> {
    let mut ids: Vec<NodeId> = g.nodes.keys().copied().collect();
    ids.sort_unstable();
    let mut out = Vec::new();
    for id in ids {
        let n = &g.nodes[&id];
        for pid in &n.ports {
            if g.ports[pid].direction != Direction::Out {
                continue;
            }
            let Some(signal) = echo::endpoint_signal(handle, project, graph, id, *pid) else {
                continue;
            };
            if out.iter().any(|(s, _)| *s == signal) {
                continue;
            }
            out.push((signal, format!("{} {}", n.name, g.ports[pid].name)));
        }
    }
    for wire in g.wires.values() {
        let Some(signal) = echo::endpoint_signal(handle, project, graph, wire.from.0, wire.from.1)
            .or_else(|| echo::endpoint_signal(handle, project, graph, wire.to.0, wire.to.1))
        else {
            continue;
        };
        if out.iter().any(|(s, _)| *s == signal) {
            continue;
        }
        out.push((
            signal,
            format!(
                "{} {}",
                g.nodes[&wire.from.0].name, g.ports[&wire.from.1].name
            ),
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use verilite_core::Logic4;
    use verilite_core::Logic4::*;

    fn change(tick: u64, bits: &[Logic4]) -> (u64, LogicVec) {
        (tick, LogicVec::from_slice(bits))
    }

    #[test]
    fn a_change_becomes_a_hold_point_then_a_vertical_step() {
        let points = staircase(&[change(0, &[Zero]), change(2, &[One]), change(4, &[Zero])]);
        assert_eq!(
            points,
            vec![[0.0, 1.0], [2.0, 1.0], [2.0, 3.0], [4.0, 3.0], [4.0, 1.0],]
        );
    }

    #[test]
    fn an_unknown_first_value_steps_like_any_other_change() {
        let points = staircase(&[change(0, &[X]), change(1, &[One])]);
        assert_eq!(points, vec![[0.0, 2.0], [1.0, 2.0], [1.0, 3.0]]);
    }

    #[test]
    fn no_history_means_no_points() {
        assert!(staircase(&[]).is_empty());
    }

    #[test]
    fn level_bounds_span_every_trace() {
        let mut w = Wave::new();
        w.traces.push(Trace {
            signal: 0,
            name: "a".into(),
            points: vec![[0.0, 1.0], [1.0, 0.0]],
            focused: false,
        });
        w.traces.push(Trace {
            signal: 1,
            name: "b".into(),
            points: vec![[0.0, 3.0], [2.0, 2.0]],
            focused: false,
        });
        assert_eq!(w.level_bounds(), Some((0.0, 3.0)));
    }

    #[test]
    fn the_focus_and_the_two_time_marks_are_distinguishable() {
        assert_eq!(MAX_TRACES, 64);
        assert_ne!(FOCUS_TINT, RESET_TINT);
        assert_ne!(TRACE_TINT, FOCUS_TINT);
        assert_ne!(BREAK_TINT, RESET_TINT);
        assert_ne!(BREAK_TINT, FOCUS_TINT);
        assert_ne!(BREAK_TINT, TRACE_TINT);
    }

    #[test]
    fn only_marks_with_a_tick_become_a_vertical_line() {
        let one: Vec<(String, u64)> = Marks {
            reset_at: Some(4),
            break_at: None,
        }
        .lines()
        .map(|(name, _, tick)| (name.to_string(), tick))
        .collect();
        assert_eq!(one, vec![("复位".to_string(), 4)]);
        assert_eq!(Marks::default().lines().count(), 0, "没有标记就不该画线");

        let both: Vec<u64> = Marks {
            reset_at: Some(4),
            break_at: Some(9),
        }
        .lines()
        .map(|(_, _, tick)| tick)
        .collect();
        assert_eq!(both, vec![4, 9], "复位与断点各一条，互不覆盖");
    }
}
