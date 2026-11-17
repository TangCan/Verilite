//! 已删除实例键面板（FR-GUI-24，设计 §7.8）：列出 `removed_instance_keys`，
//! 提供「恢复」（仅当路径当前指向同一子图的实例）与「清理」；无匹配条目高亮并附
//! `StimulusKeyOrphaned` 说明。
//!
//! 成败判定全在 core：`recover_removed_key` / `clear_removed_key` 各自再校验一次，
//! 本模块的匹配检查只决定按钮可点，不是第二套规则。被拒诊断由 core 写进
//! `EditorHandle::take_diagnostics`，面板收进 sink 即出现在诊断面板。

use egui::Ui;
use verilite_core::{NodeKind, Project, RemovedInstanceKey};

use crate::bridge::EditorHandle;
use crate::diag::DiagnosticSink;
use crate::ui::diag::ORPHAN;

/// 与 core 的恢复前提同口径：路径解析到的节点必须是指向 `key.graph` 的 Submodule 实例。
/// core 没把这个判定开放出来，app 侧只能自扫一遍——两处漂移会表现为「按钮能点但被拒」。
pub fn has_instance(project: &Project, key: &RemovedInstanceKey) -> bool {
    let Some((parent, id)) = project.resolve_path(&key.path) else {
        return false;
    };
    let Some(node) = project.graphs.get(&parent).and_then(|g| g.nodes.get(&id)) else {
        return false;
    };
    matches!(node.kind, NodeKind::Submodule(r) if r.graph == key.graph)
}

pub fn show(ui: &mut Ui, editor: &mut EditorHandle, sink: &mut DiagnosticSink) {
    ui.heading("已删除键");
    ui.separator();
    let keys = editor.project().stimulus.removed_instance_keys.clone();
    if keys.is_empty() {
        ui.weak("暂无已删除实例键");
    }
    for key in keys {
        let matched = has_instance(editor.project(), &key);
        let text = format!("{} (graph {})", key.path, key.graph);
        ui.horizontal(|ui| {
            if matched {
                ui.label(text.as_str());
            } else {
                ui.colored_label(ORPHAN, text.as_str());
            }
            ui.add_enabled_ui(matched, |ui| {
                if ui.button("恢复").clicked() {
                    let _ = editor.editor().recover_removed_key(&key);
                }
            });
            if ui.button("清理").clicked() {
                let _ = editor.editor().clear_removed_key(&key);
            }
        });
        if !matched {
            ui.weak("StimulusKeyOrphaned：无匹配实例，重新实例化同路径同子图即可恢复");
        }
    }
    sink.push_many(editor.take_diagnostics());
}
