//! 桌面端结构化 Verilog 导出：真实控件、当前图目标与失败无副作用。

mod common;

use std::sync::atomic::{AtomicU64, Ordering};

use common::*;
use verilite_core::{DiagCode, NodeKind, PortKind, PrimitiveParams, Severity};

static NEXT_FILE: AtomicU64 = AtomicU64::new(0);

struct ExportFile {
    path: String,
}

impl ExportFile {
    fn new() -> Self {
        let id = NEXT_FILE.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "verilite-verilog-export-{}-{id}.v",
            std::process::id()
        ));
        let path = path.to_string_lossy().into_owned();
        let _ = std::fs::remove_file(&path);
        Self { path }
    }
}

impl Drop for ExportFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

fn type_export_path(gui: &mut Gui, current: Option<&str>, path: &str) {
    let shown = current.unwrap_or("verilog export path");
    let field = find_text(&gui.settle(), shown) + egui::vec2(4.0, 4.0);
    gui.click(field);
    gui.frame(vec![ctrl(egui::Key::A)]);
    gui.frame(vec![Event::Text(path.to_owned())]);
    gui.settle();
}

#[test]
fn toolbar_exposes_verilog_export() {
    let mut gui = Gui::new(project());
    let out = gui.settle();
    assert!(
        has_text(&out, "导出 Verilog"),
        "desktop toolbar must expose the existing emit capability"
    );
}

#[test]
fn gui_exports_the_current_graph_without_changing_project_or_simulation() {
    let file = ExportFile::new();
    let mut gui = Gui::with_sub();
    let subgraph = gui
        .editor
        .project()
        .graphs
        .iter()
        .find_map(|(id, graph)| (*id != 0 && graph.name == "sub").then_some(*id))
        .unwrap();
    gui.graph = subgraph;
    gui.editor
        .editor()
        .add_node(
            0,
            NodeKind::Input,
            "root_input",
            PrimitiveParams::Boundary {
                port_kind: PortKind::Data,
            },
        )
        .unwrap();
    let netlist = gui.editor.apply().unwrap();
    gui.editor.mark_applied();
    gui.sim = Some(verilite_app::SimHandle::with_defaults(netlist).unwrap());
    let before_project = gui.editor.project().to_json().unwrap();
    let before_revision = gui.editor.revision();
    let before_applied = gui.editor.applied_revision();
    let before_time = gui.sim.as_ref().unwrap().time();

    type_export_path(&mut gui, None, &file.path);
    let out = gui.settle();
    gui.click(find_text(&out, "导出 Verilog") + egui::vec2(4.0, 4.0));
    gui.settle();

    assert_eq!(
        std::fs::read_to_string(&file.path).unwrap(),
        verilite_emit::emit(gui.editor.project(), subgraph).unwrap()
    );
    assert!(
        gui.sink.is_empty(),
        "诊断 {:?}",
        gui.sink
            .iter()
            .map(|diag| (diag.code, diag.message.as_str()))
            .collect::<Vec<_>>()
    );
    assert_eq!(gui.editor.project().to_json().unwrap(), before_project);
    assert_eq!(gui.editor.revision(), before_revision);
    assert_eq!(gui.editor.applied_revision(), before_applied);
    let after_time = gui.sim.as_ref().unwrap().time();
    assert_eq!(after_time.tick, before_time.tick);
    assert_eq!(after_time.cycle, before_time.cycle);
    assert_eq!(after_time.phase, before_time.phase);
}

#[test]
fn gui_export_rejections_are_diagnosed_and_keep_the_project_unchanged() {
    let mut gui = Gui::new(project());
    let before_project = gui.editor.project().to_json().unwrap();

    type_export_path(&mut gui, None, "   ");
    let out = gui.settle();
    gui.click(find_text(&out, "导出 Verilog") + egui::vec2(4.0, 4.0));
    assert_eq!(gui.codes(), [DiagCode::Other]);
    assert!(gui.sink.iter().all(|diag| diag.severity == Severity::Error));
    assert!(gui
        .sink
        .iter()
        .last()
        .unwrap()
        .message
        .contains("path is empty"));
    assert_eq!(gui.editor.project().to_json().unwrap(), before_project);

    gui.sink.clear();
    let directory = std::env::temp_dir().to_string_lossy().into_owned();
    type_export_path(&mut gui, Some("   "), &directory);
    let out = gui.settle();
    gui.click(find_text(&out, "导出 Verilog") + egui::vec2(4.0, 4.0));
    assert_eq!(gui.codes(), [DiagCode::Other]);
    assert!(gui
        .sink
        .iter()
        .last()
        .unwrap()
        .message
        .contains("write Verilog"));
    assert_eq!(gui.editor.project().to_json().unwrap(), before_project);
}
