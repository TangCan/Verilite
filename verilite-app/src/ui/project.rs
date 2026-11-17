//! 工程文件栏（设计 §13.1 GUI 骨架「保存 / 加载」）。
//!
//! 需求与设计都未规定选路交互（对话框、快捷键、默认路径均未定），阶段 0 先把路径做成
//! 显式输入：路径是用户可见状态，成败一律出诊断，不在 UI 侧造文件策略。

use egui::Ui;
use verilite_core::GraphId;

use crate::bridge::{self, EditorHandle, SimHandle};
use crate::diag::DiagnosticSink;
use crate::ui::canvas::Canvas;

pub fn show(
    ui: &mut Ui,
    path: &mut String,
    editor: &mut EditorHandle,
    sim: &mut Option<SimHandle>,
    canvas: &mut Canvas,
    current_graph: &mut GraphId,
    sink: &mut DiagnosticSink,
) {
    ui.horizontal(|ui| {
        ui.add(
            egui::TextEdit::singleline(path)
                .desired_width(150.0)
                .hint_text("project path"),
        );
        if ui.button("保存工程").clicked() {
            bridge::save_project_file(editor.project(), path, sink);
        }
        if ui.button("打开工程").clicked() {
            if let Some(p) = bridge::load_project_file(path, sink) {
                let root = p.root;
                editor.open_project(p);
                // 换工程 = 旧网表作废：句柄与画布视图一起重建，否则回显读的是上一个工程。
                *sim = None;
                canvas.reset_view();
                *current_graph = root;
            }
        }
    });
}
