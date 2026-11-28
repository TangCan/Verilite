#[path = "../../verilite-app/tests/common/mod.rs"]
mod common;

use std::collections::HashSet;
use std::hint::black_box;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use common::*;
use serde_json::{json, Value};
use verilite_app::app::FrameMeter;
use verilite_app::performance::RssSampler;
use verilite_app::{EditorHandle, SimHandle};
use verilite_core::{InstancePath, Project};
use verilite_tests::benchmark::{b2_stimulus, B1_FRAMES_PER_PHASE, B2_CYCLES};

const B1_JSON: &str = include_str!("../benches/data/b1.json");
const B2_JSON: &str = include_str!("../benches/data/b2.json");
const FRAME_BUDGET_MS: f32 = 16.0;
const RSS_LIMIT_BYTES: u64 = 500 * 1024 * 1024;

fn meter_value(meter: &FrameMeter) -> Value {
    json!({
        "frames": meter.frames(),
        "mean_ms": meter.mean_ms(),
        "ema_ms": meter.ema_ms(),
        "peak_ms": meter.peak_ms(),
        "dropped_over_10ms": meter.dropped(),
    })
}

fn measure_frames(g: &mut Gui, scrolling: bool) -> (FrameMeter, Vec<Duration>) {
    let mut meter = FrameMeter::default();
    let mut samples = Vec::with_capacity(B1_FRAMES_PER_PHASE);
    let center = canvas_center(g);
    for _ in 0..B1_FRAMES_PER_PHASE {
        let events = if scrolling {
            vec![
                Event::PointerMoved(center),
                Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Line,
                    delta: egui::vec2(0.0, 1.0),
                    modifiers: Modifiers::default(),
                    phase: egui::TouchPhase::Move,
                },
            ]
        } else {
            Vec::new()
        };
        let started = Instant::now();
        let output = g.frame(events);
        let elapsed = started.elapsed();
        black_box(&output.shapes);
        meter.observe(elapsed);
        samples.push(elapsed);
    }
    (meter, samples)
}

fn zoom_to(g: &mut Gui, target: f32) {
    let center = canvas_center(g);
    for _ in 0..1000 {
        if (g.canvas.scale() - target).abs() <= 0.005 {
            g.settle_transform();
            return;
        }
        let delta = if g.canvas.scale() < target {
            0.25
        } else {
            -0.25
        };
        g.frame(wheel_at(center, delta));
    }
    panic!("zoom did not reach {target}: {}", g.canvas.scale());
}

fn run_b1(output: &PathBuf) {
    let project = Project::from_json(B1_JSON).unwrap().project;
    let mut gui = Gui::new(project);
    for _ in 0..60 {
        black_box(gui.settle().shapes);
    }
    zoom_to(&mut gui, 1.0);

    let (at_100, mut samples) = measure_frames(&mut gui, false);
    zoom_to(&mut gui, 0.5);
    let (at_50, more) = measure_frames(&mut gui, false);
    samples.extend(more);
    let lod_at_50 = format!("{:?}", gui.canvas.lod());
    zoom_to(&mut gui, 1.0);
    let (scrolling, more) = measure_frames(&mut gui, true);
    samples.extend(more);

    let mut overall = FrameMeter::default();
    for sample in &samples {
        overall.observe(*sample);
    }
    let within_budget = [&at_100, &at_50, &scrolling, &overall]
        .iter()
        .all(|meter| meter.mean_ms() <= FRAME_BUDGET_MS && meter.peak_ms() <= FRAME_BUDGET_MS);
    let report = json!({
        "benchmark": "B1",
        "mode": "headless_egui_ui_pass_cpu_proxy",
        "excludes": ["tessellation", "GPU presentation", "physical window input"],
        "frames_per_phase": B1_FRAMES_PER_PHASE,
        "virtual_seconds_per_phase": 5.0,
        "nodes": gui.node_count(),
        "wires": gui.wire_count(),
        "scale_100": 1.0,
        "scale_50": 0.5,
        "lod_at_100": format!("{:?}", gui.canvas.lod()),
        "lod_at_50": lod_at_50,
        "at_100": meter_value(&at_100),
        "at_50": meter_value(&at_50),
        "vertical_scroll": meter_value(&scrolling),
        "overall": meter_value(&overall),
        "frame_budget_ms": FRAME_BUDGET_MS,
        "proxy_within_budget": within_budget,
        "acceptance": "proxy only; B1 requires physical-window human sign-off",
    });
    std::fs::write(output, serde_json::to_string_pretty(&report).unwrap()).unwrap();
    eprintln!("B1 proxy within 16ms mean/peak: {within_budget}");
}

fn run_b3(output: &PathBuf) {
    let started = Instant::now();
    let project = Project::from_json(B2_JSON).unwrap().project;
    let parsed = started.elapsed();
    let mut gui = Gui::new(project);
    let constructed = started.elapsed();
    let first = gui.settle();
    black_box(&first.shapes);
    let first_frame_ready = started.elapsed();
    let second = gui.settle();
    black_box(&second.shapes);
    let second_frame_ready = started.elapsed();
    let within_budget = first_frame_ready <= Duration::from_millis(1000);
    let report = json!({
        "benchmark": "B3",
        "mode": "headless_egui_first_frame_proxy",
        "excludes": ["process launch", "GPU presentation", "physical window visibility"],
        "project_json_parse_ms": parsed.as_secs_f64() * 1000.0,
        "gui_construct_ms": constructed.saturating_sub(parsed).as_secs_f64() * 1000.0,
        "first_frame_ms": first_frame_ready.saturating_sub(constructed).as_secs_f64() * 1000.0,
        "time_to_first_frame_ms": first_frame_ready.as_secs_f64() * 1000.0,
        "time_to_second_frame_ms": second_frame_ready.as_secs_f64() * 1000.0,
        "nodes": gui.node_count(),
        "wires": gui.wire_count(),
        "budget_ms": 1000,
        "proxy_within_budget": within_budget,
        "acceptance": "proxy only; B3 requires physical-window human sign-off",
    });
    std::fs::write(output, serde_json::to_string_pretty(&report).unwrap()).unwrap();
    eprintln!(
        "B3 time to first frame {:.2}ms, within 1000ms: {within_budget}",
        first_frame_ready.as_secs_f64() * 1000.0
    );
}

fn history_stats(editor: &EditorHandle, sim: &mut SimHandle) -> (usize, usize, usize, u64) {
    let project = editor.project();
    let graph = &project.graphs[&project.root];
    let mut nodes: Vec<_> = graph.nodes.iter().collect();
    nodes.sort_by_key(|(id, _)| **id);
    let mut seen = HashSet::new();
    let mut signals = 0;
    let mut at_capacity = 0;
    let mut max_changes = 0;
    let mut total_changes = 0;
    for (_, node) in nodes {
        for (slot, _) in node.ports.iter().enumerate() {
            let Ok(slot) = u8::try_from(slot) else {
                continue;
            };
            let Some(signal) = sim.signal_of_port(&InstancePath::root(&node.name), slot) else {
                continue;
            };
            if !seen.insert(signal) {
                continue;
            }
            signals += 1;
            let changes = sim.query_waveform(signal).changes.len();
            at_capacity += usize::from(changes == 10_000);
            max_changes = max_changes.max(changes);
            total_changes += changes as u64;
        }
    }
    (signals, at_capacity, max_changes, total_changes)
}

fn run_b5(output: &PathBuf) {
    let mut sampler = RssSampler::new();
    let baseline_rss = sampler.sample_bytes();
    let project = Project::from_json(B2_JSON).unwrap().project;
    let mut editor = EditorHandle::new(project);
    let netlist = editor.apply().unwrap();
    editor.mark_applied();
    let mut sim = SimHandle::with_defaults(netlist).unwrap();
    sim.load_stimulus_vector(b2_stimulus()).unwrap();
    let rss_after_load = sampler.sample_bytes();

    let started = Instant::now();
    sim.run_cycles(B2_CYCLES).unwrap();
    while sim.pending_cycles().is_some() {
        sim.advance_run().unwrap();
    }
    let elapsed = started.elapsed();
    let rss_after_run = sampler.sample_bytes();
    let (signals, at_capacity, max_changes, total_changes) = history_stats(&editor, &mut sim);
    assert!(
        at_capacity > 0,
        "no waveform reached the 10000-point capacity"
    );
    let report = json!({
        "benchmark": "B5",
        "mode": "app_rss_sampler_sysinfo_process_rss",
        "cycles": B2_CYCLES,
        "simulation_ms": elapsed.as_secs_f64() * 1000.0,
        "baseline_rss_bytes": baseline_rss,
        "rss_after_vector_load_bytes": rss_after_load,
        "rss_after_run_bytes": rss_after_run,
        "peak_sampled_rss_bytes": rss_after_run.max(rss_after_load).max(baseline_rss),
        "rss_limit_bytes": RSS_LIMIT_BYTES,
        "within_rss_budget": rss_after_run <= RSS_LIMIT_BYTES,
        "includes_applied_snapshot": true,
        "history_capacity_per_signal": 10_000,
        "connected_signals": signals,
        "signals_at_capacity": at_capacity,
        "max_changes_on_a_signal": max_changes,
        "total_change_points": total_changes,
        "final_cycle": sim.time().cycle,
    });
    std::fs::write(output, serde_json::to_string_pretty(&report).unwrap()).unwrap();
    eprintln!(
        "B5 RSS {:.1} MiB, {} signals at 10000-point capacity",
        rss_after_run as f64 / 1024.0 / 1024.0,
        at_capacity
    );
}

fn main() {
    let mut args = std::env::args().skip(1);
    let benchmark = args.next().unwrap_or_else(|| "b1".into());
    let output = PathBuf::from(
        args.next()
            .unwrap_or_else(|| format!("target/runtime-{benchmark}.json")),
    );
    match benchmark.as_str() {
        "b1" => run_b1(&output),
        "b3" => run_b3(&output),
        "b5" => run_b5(&output),
        other => panic!("unknown benchmark {other}; expected b1, b3 or b5"),
    }
}
