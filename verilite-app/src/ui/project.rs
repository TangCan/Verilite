//! 工程文件栏（设计 §13.1 GUI 骨架「保存 / 加载」）与 Verilog 导入入口（设计 §5.2）。
//!
//! 需求与设计都未规定选路交互（对话框、快捷键、默认路径均未定），阶段 0 先把路径做成
//! 显式输入：路径是用户可见状态，成败一律出诊断，不在 UI 侧造文件策略。
//! 工程 JSON、Verilog 导入与导出各用一个路径框，避免把不同格式的操作误导向同一文件。

use egui::Ui;
use verilite_core::{GraphId, Project};

use crate::bridge::{self, EditorHandle, SimHandle};
use crate::diag::DiagnosticSink;
use crate::ui::canvas::Canvas;
use crate::ui::control::Control;
use crate::ui::graphs::Graphs;
use crate::ui::stimulus::Stimulus;

/// 顶栏三个路径框的用户可见状态。
#[derive(Default)]
pub struct Paths {
    pub project: String,
    pub verilog: String,
    pub verilog_export: String,
}

/// 成功换工程时必须一起重置的工程专属视图状态。
pub struct ProjectViews<'a> {
    pub canvas: &'a mut Canvas,
    pub current_graph: &'a mut GraphId,
    pub stimulus: &'a mut Stimulus,
    pub graphs: &'a mut Graphs,
    pub control: &'a mut Control,
}

pub fn show(
    ui: &mut Ui,
    paths: &mut Paths,
    editor: &mut EditorHandle,
    sim: &mut Option<SimHandle>,
    views: ProjectViews<'_>,
    sink: &mut DiagnosticSink,
) {
    let ProjectViews {
        canvas,
        current_graph,
        stimulus,
        graphs,
        control,
    } = views;
    ui.horizontal(|ui| {
        ui.add(
            egui::TextEdit::singleline(&mut paths.project)
                .desired_width(150.0)
                .hint_text("project path"),
        );
        if ui.button("保存工程").clicked() {
            bridge::save_project_file(editor.project(), &paths.project, sink);
        }
        if ui.button("打开工程").clicked() {
            // 先无裁剪收集：成功时换成新工程诊断，失败时原样追加。
            let mut loaded = DiagnosticSink::with_capacity(usize::MAX);
            match bridge::load_project_file(&paths.project, &mut loaded) {
                Some(p) => {
                    sink.clear();
                    sink.push_many(loaded.iter().cloned());
                    open(p, editor, sim, canvas, current_graph, stimulus, graphs);
                    control.forget_project();
                }
                None => sink.push_many(loaded.iter().cloned()),
            }
        }
        ui.separator();
        ui.add(
            egui::TextEdit::singleline(&mut paths.verilog)
                .desired_width(150.0)
                .hint_text("verilog path"),
        );
        if ui.button("导入 Verilog").clicked() {
            let mut loaded = DiagnosticSink::with_capacity(usize::MAX);
            match bridge::import_verilog_file(&paths.verilog, &mut loaded) {
                Some(p) => {
                    sink.clear();
                    sink.push_many(loaded.iter().cloned());
                    open(p, editor, sim, canvas, current_graph, stimulus, graphs);
                    control.forget_project();
                }
                None => sink.push_many(loaded.iter().cloned()),
            }
        }
        ui.separator();
        ui.add(
            egui::TextEdit::singleline(&mut paths.verilog_export)
                .desired_width(120.0)
                .hint_text("verilog export path"),
        );
        if ui.button("导出 Verilog").clicked() {
            bridge::export_verilog_file(
                editor.project(),
                *current_graph,
                &paths.verilog_export,
                sink,
            );
        }
    });
}

/// 换工程 = 旧网表与工程专属编辑状态作废，否则回显读的是上一个工程。
fn open(
    p: Project,
    editor: &mut EditorHandle,
    sim: &mut Option<SimHandle>,
    canvas: &mut Canvas,
    current_graph: &mut GraphId,
    stimulus: &mut Stimulus,
    graphs: &mut Graphs,
) {
    let root = p.root;
    editor.open_project(p);
    *sim = None;
    canvas.reset_view();
    stimulus.forget_project();
    graphs.forget_project();
    *current_graph = root;
}
