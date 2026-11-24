//! T4-04：真实 egui 控件导出 VCD / CSV，以及拒绝路径的无副作用。

mod common;

use std::sync::atomic::{AtomicU64, Ordering};

use common::*;
use verilite_app::waveform_export::{collect_signals, render_csv, render_vcd};
use verilite_core::{
    ClockStimulus, DiagCode, Direction, InstancePath, NodeKind, PortId, PortKind, PrimitiveParams,
    Severity,
};

static NEXT_FILE: AtomicU64 = AtomicU64::new(0);

struct ExportFile {
    path: String,
}

impl ExportFile {
    fn new(extension: &str) -> Self {
        let id = NEXT_FILE.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "verilite-t4-04-{}-{id}.{extension}",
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

fn port(g: &Gui, node: verilite_core::NodeId, direction: Direction) -> PortId {
    let graph = &g.editor.project().graphs[&0];
    *graph.nodes[&node]
        .ports
        .iter()
        .find(|port| graph.ports[port].direction == direction)
        .unwrap()
}

fn fixture() -> Gui {
    let mut g = Gui::new(project());
    g.editor
        .editor()
        .add_node(0, NodeKind::Clock, "clk", PrimitiveParams::None)
        .unwrap();
    let input = g
        .editor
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
    let output = g
        .editor
        .editor()
        .add_node(
            0,
            NodeKind::Output,
            "q",
            PrimitiveParams::Boundary {
                port_kind: PortKind::Data,
            },
        )
        .unwrap();
    g.editor
        .editor()
        .set_clock(
            InstancePath::root("clk"),
            ClockStimulus {
                period_cycles: 1,
                primary: true,
                running: true,
            },
        )
        .unwrap();
    let from = port(&g, input, Direction::Out);
    let to = port(&g, output, Direction::In);
    g.editor
        .editor()
        .connect(0, (input, from), (output, to))
        .unwrap();
    g
}

fn apply(g: &mut Gui) {
    let netlist = g.editor.apply().unwrap();
    g.editor.mark_applied();
    g.sim = Some(verilite_app::SimHandle::with_defaults(netlist).unwrap());
}

fn type_export_path(g: &mut Gui, out: &egui::FullOutput, current: Option<&str>, path: &str) {
    let field = match current {
        Some(current) => find_text(out, current),
        None => find_text_containing(out, "waveform path"),
    } + egui::vec2(4.0, 4.0);
    g.click(field);
    g.frame(vec![ctrl(egui::Key::A)]);
    g.frame(vec![Event::Text(path.to_owned())]);
}

#[test]
fn gui_exports_both_formats_without_editing_or_advancing_the_simulation() {
    let vcd = ExportFile::new("vcd");
    let csv = ExportFile::new("csv");
    let mut g = fixture();
    apply(&mut g);
    for _ in 0..3 {
        g.sim.as_mut().unwrap().step_cycle().unwrap();
    }
    let before_project = g.editor.project().to_json().unwrap();
    let before_revision = g.editor.revision();
    let before_applied = g.editor.applied_revision();
    let before_time = g.sim.as_ref().unwrap().time();

    let mut out = g.settle();
    type_export_path(&mut g, &out, None, &vcd.path);
    out = g.settle();
    g.click(find_text(&out, "导出 VCD") + egui::vec2(4.0, 4.0));
    out = g.settle();
    type_export_path(&mut g, &out, Some(&vcd.path), &csv.path);
    out = g.settle();
    g.click(find_text(&out, "导出 CSV") + egui::vec2(4.0, 4.0));
    g.settle();

    let signals = collect_signals(g.sim.as_mut().unwrap(), g.editor.project(), 0);
    assert_eq!(
        std::fs::read_to_string(&vcd.path).unwrap(),
        render_vcd(&signals)
    );
    assert_eq!(
        std::fs::read_to_string(&csv.path).unwrap(),
        render_csv(&signals, Some(2))
    );
    assert!(g.codes().is_empty(), "诊断 {:?}", g.codes());
    assert!(g.sink.iter().all(|diag| diag.severity != Severity::Error));
    assert!(!g.wave.traces().is_empty(), "VCD 导出后波形面板仍可用");
    assert_eq!(g.editor.project().to_json().unwrap(), before_project);
    assert_eq!(g.editor.revision(), before_revision);
    assert_eq!(g.editor.applied_revision(), before_applied);
    assert_eq!(g.sim.as_ref().unwrap().time().tick, before_time.tick);
    assert_eq!(g.sim.as_ref().unwrap().time().cycle, before_time.cycle);
    assert_eq!(g.sim.as_ref().unwrap().time().phase, before_time.phase);
}

#[test]
fn gui_export_rejections_keep_the_destination_and_simulation_unchanged() {
    let file = ExportFile::new("csv");
    let mut g = fixture();
    g.editor.mark_applied();
    let before_project = g.editor.project().to_json().unwrap();

    let mut out = g.settle();
    type_export_path(&mut g, &out, None, &file.path);
    out = g.settle();
    g.click(find_text(&out, "导出 CSV") + egui::vec2(4.0, 4.0));
    assert!(!std::path::Path::new(&file.path).exists());
    assert_eq!(g.codes(), [DiagCode::Other]);
    let messages: Vec<_> = g.sink.iter().map(|diag| diag.message.as_str()).collect();
    assert!(
        messages
            .last()
            .is_some_and(|message| message.contains("无仿真网表")),
        "{messages:?}"
    );
    assert_eq!(g.editor.project().to_json().unwrap(), before_project);

    apply(&mut g);
    std::fs::write(&file.path, "keep me").unwrap();
    let before_time = g.sim.as_ref().unwrap().time();
    g.editor
        .editor()
        .add_node(0, NodeKind::Const, "pending", PrimitiveParams::None)
        .unwrap();
    let out = g.settle();
    g.click(find_text(&out, "导出 VCD") + egui::vec2(4.0, 4.0));
    assert_eq!(std::fs::read_to_string(&file.path).unwrap(), "keep me");
    assert!(g.sink.iter().last().unwrap().message.contains("未应用修改"));
    assert_eq!(g.sim.as_ref().unwrap().time().tick, before_time.tick);
    assert_eq!(g.sim.as_ref().unwrap().time().cycle, before_time.cycle);
}
