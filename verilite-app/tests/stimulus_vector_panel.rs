mod common;

use std::sync::atomic::{AtomicU64, Ordering};

use common::*;
use verilite_app::bridge::load_stimulus_vector_file;
use verilite_app::ui::inspector::Inspector;
use verilite_app::DiagnosticSink;
use verilite_core::{DiagCode, NodeKind, PortKind, PrimitiveParams};

static NEXT_FILE: AtomicU64 = AtomicU64::new(0);

struct VectorFile {
    path: String,
}

impl VectorFile {
    fn new(text: &str) -> Self {
        let id = NEXT_FILE.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("verilite-t4-03-{}-{id}.vvec", std::process::id()));
        std::fs::write(&path, text).unwrap();
        Self {
            path: path.to_string_lossy().into_owned(),
        }
    }
}

impl Drop for VectorFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

fn fixture() -> Gui {
    let mut g = Gui::new(project());
    g.editor
        .editor()
        .add_node(
            0,
            NodeKind::Input,
            "d",
            PrimitiveParams::Boundary {
                port_kind: PortKind::Data,
            },
        )
        .unwrap();
    g.open_inspector(Inspector::Stimulus);
    g
}

fn type_vector_path(g: &mut Gui, out: &egui::FullOutput, current: Option<&str>, path: &str) {
    let field = match current {
        Some(current) => find_text(out, current),
        None => find_text_containing(out, "vector path"),
    } + egui::vec2(4.0, 4.0);
    g.click(field);
    g.frame(vec![ctrl(egui::Key::A)]);
    g.frame(vec![Event::Text(path.to_owned())]);
}

#[test]
fn gui_loads_a_vector_without_editing_or_running_the_project() {
    let file = VectorFile::new("# stimulus\n@0 [d] 1\n@3 [d] 0\n");
    let mut g = fixture();
    let netlist = g.editor.apply().unwrap();
    g.editor.mark_applied();
    g.sim = Some(verilite_app::SimHandle::with_defaults(netlist).unwrap());
    let before_json = g.editor.project().to_json().unwrap();
    let before_revision = g.editor.revision();
    let before_applied = g.editor.applied_revision();

    let mut out = g.settle();
    type_vector_path(&mut g, &out, None, &file.path);
    out = g.settle();
    g.click(find_text(&out, "加载向量") + egui::vec2(4.0, 4.0));
    out = g.settle();

    let status = g.sim.as_ref().unwrap().stimulus_vector_status().unwrap();
    assert_eq!((status.base_tick, status.end_tick), (0, 3));
    assert_eq!((status.total, status.remaining), (2, 2));
    assert_eq!(g.sim.as_ref().unwrap().time().tick, 0, "加载不得自动运行");
    assert_eq!(g.editor.project().to_json().unwrap(), before_json);
    assert_eq!(g.editor.revision(), before_revision);
    assert_eq!(g.editor.applied_revision(), before_applied);
    assert!(has_text(
        &out,
        &format!("{} · 基 tick 0 · 剩余 2/2 · 至 tick 3", file.path)
    ));
    assert!(g.codes().is_empty(), "合法向量不应产生诊断");
}

#[test]
fn a_bad_file_keeps_the_loaded_gui_sequence_and_reports_a_diagnostic() {
    let good = VectorFile::new("@0 [d] 1\n@3 [d] 0\n");
    let bad = VectorFile::new("@0 [d] 2\n");
    let mut g = fixture();
    let netlist = g.editor.apply().unwrap();
    g.editor.mark_applied();
    g.sim = Some(verilite_app::SimHandle::with_defaults(netlist).unwrap());
    let before = g.sim.as_ref().unwrap().stimulus_vector_status();

    let mut out = g.settle();
    type_vector_path(&mut g, &out, None, &good.path);
    out = g.settle();
    g.click(find_text(&out, "加载向量") + egui::vec2(4.0, 4.0));
    let loaded = g.sim.as_ref().unwrap().stimulus_vector_status();

    out = g.settle();
    type_vector_path(&mut g, &out, Some(&good.path), &bad.path);
    out = g.settle();
    g.click(find_text(&out, "加载向量") + egui::vec2(4.0, 4.0));
    let out = g.settle();

    assert_ne!(loaded, before);
    assert_eq!(g.sim.as_ref().unwrap().stimulus_vector_status(), loaded);
    assert_eq!(g.codes(), [DiagCode::ParamInvalid]);
    assert!(g.sink.iter().next().unwrap().message.contains("解析失败"));
    assert!(has_text(
        &out,
        &format!("{} · 基 tick 0 · 剩余 2/2 · 至 tick 3", good.path)
    ));
}

#[test]
fn file_loading_requires_an_applied_model_and_a_simulation_handle() {
    let file = VectorFile::new("@0 [d] 1\n");
    let mut g = fixture();
    let mut sink = DiagnosticSink::new();

    assert!(load_stimulus_vector_file(&file.path, &g.editor, &mut g.sim, &mut sink).is_none());
    assert_eq!(sink.iter().next().unwrap().code, DiagCode::Other);
    assert!(sink.iter().next().unwrap().message.contains("未应用修改"));

    sink.clear();
    let netlist = g.editor.apply().unwrap();
    g.editor.mark_applied();
    let mut no_sim = None;
    assert!(load_stimulus_vector_file(&file.path, &g.editor, &mut no_sim, &mut sink).is_none());
    assert_eq!(sink.iter().next().unwrap().code, DiagCode::Other);
    assert!(sink.iter().next().unwrap().message.contains("无仿真网表"));

    sink.clear();
    g.sim = Some(verilite_app::SimHandle::with_defaults(netlist).unwrap());
    assert!(load_stimulus_vector_file(&file.path, &g.editor, &mut g.sim, &mut sink).is_some());
    assert!(sink.is_empty());
}
