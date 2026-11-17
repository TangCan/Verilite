//! 子图管理面板（FR-GUI-20 / FR-GUI-23，设计 §7.7 / §7.8）。
//!
//! 列出全部图（含 root）与各自的引用计数，提供新建 / 打开 / 实例化 / 删除四个入口。
//! 打开走点图名切换：双击画布进入子图的层次导航是阶段 2（T2-09），阶段 0 没有它
//! 就建完子图无处可编。
//!
//! 删除、新建能否落地一律由 core 判定后回传诊断（`SubgraphReferenced` /
//! 图名重复），面板只负责入口与展示，不另立一套校验。

use std::collections::HashSet;

use egui::Ui;
use verilite_core::{GraphId, NodeKind, Project};

use crate::bridge::EditorHandle;
use crate::diag::DiagnosticSink;

/// `graphs` 是 `HashMap`，不排序会让行序逐帧抖动，按钮也就点不准。
pub fn ordered(project: &Project) -> Vec<GraphId> {
    let mut ids: Vec<GraphId> = project.graphs.keys().copied().collect();
    ids.sort_unstable();
    ids
}

/// 引用计数 = 全项目指向该图的 Submodule 实例数。与 core 判定 `SubgraphReferenced`
/// 时扫的是同一个集合，面板显示「引用 0」而删除仍被拒即为口径漂移。
pub fn ref_count(project: &Project, graph: GraphId) -> usize {
    project
        .graphs
        .values()
        .flat_map(|g| g.nodes.values())
        .filter(|n| matches!(n.kind, NodeKind::Submodule(r) if r.graph == graph))
        .count()
}

fn fresh_graph_name(project: &Project) -> String {
    let used: HashSet<&str> = project.graphs.values().map(|g| g.name.as_str()).collect();
    (0u64..)
        .map(|n| format!("sub_{n}"))
        .find(|c| !used.contains(c.as_str()))
        .expect("u64 名空间不会耗尽")
}

/// 实例名以子图名为基：`u0` 这类无语义名靠 UI 现编不如让用户在属性面板里改。
fn fresh_inst_name(project: &Project, parent: GraphId, child: GraphId) -> String {
    let base = &project.graphs[&child].name;
    let used: HashSet<&str> = project
        .graphs
        .get(&parent)
        .map(|g| g.nodes.values().map(|n| n.name.as_str()).collect())
        .unwrap_or_default();
    (0u64..)
        .map(|n| {
            if n == 0 {
                base.clone()
            } else {
                format!("{base}_{n}")
            }
        })
        .find(|c| !used.contains(c.as_str()))
        .expect("u64 名空间不会耗尽")
}

pub struct Graphs {
    new_name: String,
}

impl Graphs {
    pub fn new() -> Self {
        Self {
            new_name: String::new(),
        }
    }

    pub fn show(
        &mut self,
        ui: &mut Ui,
        editor: &mut EditorHandle,
        sink: &mut DiagnosticSink,
        current: &mut GraphId,
    ) {
        ui.heading("子图");
        ui.separator();
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.new_name)
                    .desired_width(64.0)
                    .hint_text("新图名"),
            );
            if ui.button("新建").clicked() {
                let typed = self.new_name.trim().to_owned();
                let name = if typed.is_empty() {
                    fresh_graph_name(editor.project())
                } else {
                    typed
                };
                // 被拒时保留草稿：名字撞车正是要用户改这一个字段。
                if editor.editor().create_subgraph(&name).is_ok() {
                    self.new_name.clear();
                }
            }
        });
        ui.separator();

        egui::ScrollArea::vertical().show(ui, |ui| {
            for id in ordered(editor.project()) {
                let g = &editor.project().graphs[&id];
                let name = g.name.clone();
                let nodes = g.nodes.len();
                let refs = ref_count(editor.project(), id);
                let is_root = editor.project().root == id;

                ui.horizontal(|ui| {
                    if ui.selectable_label(*current == id, name.as_str()).clicked() {
                        *current = id;
                    }
                    ui.weak(format!("{nodes}节点 引用{refs}"));
                });
                ui.horizontal(|ui| {
                    // root 与当前图不给实例化入口：两者都必然成环，而环要到阶段 1a
                    // 降级期 `LowerError::CycleDetected` 才报，UI 侧先挡住。
                    let can_inst = !is_root && id != *current;
                    ui.add_enabled_ui(can_inst, |ui| {
                        if ui.button(format!("实例化 {name}")).clicked() {
                            let inst = fresh_inst_name(editor.project(), *current, id);
                            let _ = editor.editor().instantiate_submodule(*current, id, &inst);
                        }
                    });
                    if !is_root
                        && ui.button(format!("删除 {name}")).clicked()
                        && editor.editor().delete_subgraph(id).is_ok()
                        && *current == id
                    {
                        *current = editor.project().root;
                    }
                });
            }
        });

        sink.push_many(editor.take_diagnostics());
    }
}

impl Default for Graphs {
    fn default() -> Self {
        Self::new()
    }
}
