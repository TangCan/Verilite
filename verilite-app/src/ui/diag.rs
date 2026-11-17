//! 诊断面板（FR-GUI-16，设计 §7.7 / §9.3）：底栏按严重级分段列出 `DiagnosticSink`，
//! 带 `InstancePath` 的条目一键定位到节点（切当前图 + 选中该节点）。
//!
//! 分级只认 `Severity` 三档：段头给条数与显隐开关，关掉不删条目，只不画。
//! 定位一律重新 `resolve_path`：诊断是历史，实例可能已经被改名或删掉。

use egui::{Color32, Ui};
use verilite_core::{DiagCode, Diagnostic, GraphId, NodeId, Project, Severity};

use crate::diag::DiagnosticSink;

pub const ALL_SEVERITIES: [Severity; 3] = [Severity::Error, Severity::Warning, Severity::Info];

/// 孤键高亮色：诊断面板与 FR-GUI-24 面板共用，两处指的是同一条 `StimulusKeyOrphaned`。
pub const ORPHAN: Color32 = Color32::from_rgb(232, 106, 45);

pub fn label(sev: Severity) -> &'static str {
    match sev {
        Severity::Error => "错误",
        Severity::Warning => "警告",
        Severity::Info => "提示",
    }
}

fn sev_index(sev: Severity) -> usize {
    match sev {
        Severity::Error => 0,
        Severity::Warning => 1,
        Severity::Info => 2,
    }
}

fn accent(sev: Severity) -> Color32 {
    match sev {
        Severity::Error => Color32::from_rgb(220, 80, 80),
        Severity::Warning => Color32::from_rgb(214, 178, 74),
        Severity::Info => Color32::from_rgb(110, 160, 210),
    }
}

fn count(sink: &DiagnosticSink, sev: Severity) -> usize {
    sink.iter().filter(|d| d.severity == sev).count()
}

/// 诊断落点：路径解析不到实例（已改名 / 已删）就不给定位入口。
pub fn locate(project: &Project, d: &Diagnostic) -> Option<(GraphId, NodeId)> {
    d.path.as_ref().and_then(|p| project.resolve_path(p))
}

fn row_color(d: &Diagnostic) -> Color32 {
    if d.code == DiagCode::StimulusKeyOrphaned {
        ORPHAN
    } else {
        accent(d.severity)
    }
}

pub struct Diag {
    shown: [bool; ALL_SEVERITIES.len()],
    /// 定位请求：诊断面板画在画布之前，同一帧里 `Canvas::select` 会被换图重置吃掉
    /// （`Canvas::show` 见 `shown_graph` 变了就清选中），所以只记下来等画布之后取走。
    pending: Option<(GraphId, NodeId)>,
}

impl Diag {
    pub fn new() -> Self {
        Self {
            shown: [true; 3],
            pending: None,
        }
    }

    /// 本帧要定位到的节点（已在面板里换好图）；取走即消费。
    pub fn take_locate(&mut self) -> Option<(GraphId, NodeId)> {
        self.pending.take()
    }

    pub fn show(
        &mut self,
        ui: &mut Ui,
        project: &Project,
        sink: &mut DiagnosticSink,
        current: &mut GraphId,
    ) {
        ui.horizontal(|ui| {
            ui.strong(format!("诊断 ({})", sink.len()));
            for sev in ALL_SEVERITIES {
                let text = format!("{} {}", label(sev), count(sink, sev));
                ui.toggle_value(&mut self.shown[sev_index(sev)], text);
            }
            if sink.dropped_count() > 0 {
                ui.label(format!("已丢弃 {} 条", sink.dropped_count()));
            }
            if ui.button("清空").clicked() {
                sink.clear();
            }
        });
        ui.separator();

        let shown = self.shown;
        egui::ScrollArea::vertical().show(ui, |ui| {
            for sev in ALL_SEVERITIES {
                if !shown[sev_index(sev)] {
                    continue;
                }
                let items: Vec<&Diagnostic> = sink.iter().filter(|d| d.severity == sev).collect();
                if items.is_empty() {
                    continue;
                }
                ui.colored_label(accent(sev), format!("{}（{}）", label(sev), items.len()));
                for d in items {
                    ui.horizontal(|ui| {
                        ui.colored_label(row_color(d), format!("{:?}", d.code));
                        ui.label(d.message.as_str());
                        let target = locate(project, d);
                        ui.add_enabled_ui(target.is_some(), |ui| {
                            if ui.button("定位").clicked() {
                                if let Some((graph, id)) = target {
                                    *current = graph;
                                    self.pending = Some((graph, id));
                                }
                            }
                        });
                    });
                }
            }
        });
    }
}

impl Default for Diag {
    fn default() -> Self {
        Self::new()
    }
}
