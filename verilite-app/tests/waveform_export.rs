//! T4-04：导出文件与内核波形历史的解析级对照。

use verilite_app::bridge::EditorHandle;
use verilite_app::ui::wave::MAX_TRACES;
use verilite_app::waveform_export::{collect_signals, render_csv, render_vcd, WaveformSignal};
use verilite_app::{DiagnosticSink, SimHandle};
use verilite_core::{
    CircuitGraph, ClockStimulus, DiagCode, Direction, GraphEditor, InstancePath, Logic4, LogicVec,
    NodeKind, PortId, PrimitiveParams, Project, StimulusVector,
};

fn project() -> Project {
    let mut project = Project::default();
    project.graphs.insert(0, CircuitGraph::new(0, "top"));
    project.root = 0;
    project.next_graph_id = 1;
    project
}

fn port(project: &Project, node: verilite_core::NodeId, direction: Direction) -> PortId {
    let graph = &project.graphs[&0];
    *graph.nodes[&node]
        .ports
        .iter()
        .find(|port| graph.ports[port].direction == direction)
        .unwrap()
}

fn clocked_fixture() -> (EditorHandle, SimHandle) {
    let mut project = project();
    let mut history = verilite_core::CommandHistory::new(100);
    let mut revision = 0;
    let mut diagnostics = Vec::new();
    let (input, output) = {
        let mut editor =
            GraphEditor::new(&mut project, &mut history, &mut revision, &mut diagnostics);
        editor
            .add_node(0, NodeKind::Clock, "clk", PrimitiveParams::None)
            .unwrap();
        let input = editor
            .add_node(
                0,
                NodeKind::Input,
                "d",
                PrimitiveParams::Boundary {
                    port_kind: verilite_core::PortKind::Data,
                },
            )
            .unwrap();
        let output = editor
            .add_node(
                0,
                NodeKind::Output,
                "q",
                PrimitiveParams::Boundary {
                    port_kind: verilite_core::PortKind::Data,
                },
            )
            .unwrap();
        editor
            .set_clock(
                InstancePath::root("clk"),
                ClockStimulus {
                    period_cycles: 1,
                    primary: true,
                    running: true,
                },
            )
            .unwrap();
        (input, output)
    };
    let from = port(&project, input, Direction::Out);
    let to = port(&project, output, Direction::In);
    GraphEditor::new(&mut project, &mut history, &mut revision, &mut diagnostics)
        .connect(0, (input, from), (output, to))
        .unwrap();
    let mut editor = EditorHandle::new(project);
    let netlist = editor.apply().unwrap();
    let mut sim = SimHandle::with_defaults(netlist).unwrap();
    let vector = StimulusVector::parse("@0 [d] 1\n@3 [d] 0\n").unwrap();
    sim.load_stimulus_vector(vector).unwrap();
    for _ in 0..3 {
        sim.step_cycle().unwrap();
    }
    (editor, sim)
}

fn msb(value: &LogicVec) -> String {
    value
        .bits
        .iter()
        .rev()
        .map(|bit| match bit {
            Logic4::Zero => '0',
            Logic4::One => '1',
            Logic4::X => 'x',
            Logic4::Z => 'z',
        })
        .collect()
}

#[derive(Debug)]
struct ParsedVcd {
    declarations: Vec<(u32, String)>,
    changes: Vec<Vec<(u64, String)>>,
}

fn parse_vcd(text: &str) -> ParsedVcd {
    let mut ids = Vec::new();
    let mut declarations = Vec::new();
    let mut changes = Vec::new();
    let mut dump = false;
    let mut tick = 0;
    for line in text.lines() {
        if line == "$enddefinitions $end" {
            dump = true;
            continue;
        }
        if !dump {
            if let Some(rest) = line.strip_prefix("$var wire ") {
                let rest = rest.strip_suffix(" $end").unwrap();
                let mut fields = rest.splitn(4, ' ');
                let width = fields.next().unwrap().parse().unwrap();
                let id = fields.next().unwrap().to_owned();
                let name = fields.next().unwrap().to_owned();
                ids.push(id);
                declarations.push((width, name));
                changes.push(Vec::new());
            }
            continue;
        }
        if line == "$dumpvars" || line == "$end" || line.is_empty() {
            continue;
        }
        if let Some(rest) = line.strip_prefix('#') {
            tick = rest.parse().unwrap();
        } else if let Some(rest) = line.strip_prefix('b') {
            let (value, id) = rest.split_once(' ').unwrap();
            let index = ids.iter().position(|candidate| candidate == id).unwrap();
            changes[index].push((tick, value.to_owned()));
        } else {
            let value = line.chars().next().unwrap().to_string();
            let id = &line[1..];
            let index = ids.iter().position(|candidate| candidate == id).unwrap();
            changes[index].push((tick, value));
        }
    }
    ParsedVcd {
        declarations,
        changes,
    }
}

fn csv_fields(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = line.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '"' if quoted && chars.peek() == Some(&'"') => {
                chars.next();
                field.push('"');
            }
            '"' => quoted = !quoted,
            ',' if !quoted => {
                fields.push(std::mem::take(&mut field));
            }
            _ => field.push(ch),
        }
    }
    assert!(!quoted, "CSV 引号未闭合");
    fields.push(field);
    fields
}

fn parse_csv(text: &str) -> Vec<(u64, Option<u64>, String, String)> {
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some("tick,cycle,signal,value"));
    lines
        .map(|line| {
            let fields = csv_fields(line);
            (
                fields[0].parse().unwrap(),
                fields[1].parse().ok(),
                fields[2].clone(),
                fields[3].clone(),
            )
        })
        .collect()
}

#[test]
fn parsed_vcd_and_csv_match_the_simulator_change_points() {
    let (editor, mut sim) = clocked_fixture();
    let signals = collect_signals(&mut sim, editor.project(), 0);
    assert_eq!(signals.len(), 2, "clk 与 d/q 两个已连接 net");
    assert!(signals.iter().all(|signal| !signal.changes.is_empty()));

    let parsed = parse_vcd(&render_vcd(&signals));
    assert_eq!(parsed.declarations.len(), signals.len());
    for (index, signal) in signals.iter().enumerate() {
        let expected_name = signal.name.replace([' ', '$'], "_");
        assert_eq!(parsed.declarations[index], (signal.width, expected_name));
        let expected: Vec<_> = signal
            .changes
            .iter()
            .map(|(tick, value)| (*tick, msb(value)))
            .collect();
        assert_eq!(parsed.changes[index], expected, "{}", signal.name);
    }

    let rows = parse_csv(&render_csv(&signals, Some(2)));
    let mut expected = Vec::new();
    for (index, signal) in signals.iter().enumerate() {
        for (tick, value) in &signal.changes {
            expected.push((
                *tick,
                index,
                Some(*tick / 2),
                signal.name.clone(),
                msb(value),
            ));
        }
    }
    expected.sort_by_key(|(tick, index, _, _, _)| (*tick, *index));
    let actual: Vec<_> = rows
        .into_iter()
        .map(|(tick, cycle, name, value)| {
            let index = signals
                .iter()
                .position(|signal| signal.name == name)
                .unwrap();
            (tick, index, cycle, name, value)
        })
        .collect();
    assert_eq!(actual, expected);
}

#[test]
fn vcd_identifiers_remain_unique_beyond_the_single_character_range() {
    let signals: Vec<_> = (0..128)
        .map(|index| WaveformSignal {
            signal: index as u32,
            name: format!("n{index}"),
            width: 1,
            changes: vec![(0, LogicVec::from_slice(&[Logic4::Zero]))],
        })
        .collect();
    let parsed = parse_vcd(&render_vcd(&signals));
    assert_eq!(parsed.declarations.len(), 128);
    assert!(parsed.changes.iter().all(|changes| changes.len() == 1));
    let text = render_vcd(&signals);
    let mut ids: Vec<_> = text
        .lines()
        .filter_map(|line| line.strip_prefix("$var wire 1 "))
        .map(|line| line.split_once(' ').unwrap().0.to_owned())
        .collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), 128);
}

#[test]
fn collection_is_not_limited_by_the_rendering_trace_cap() {
    let mut project = project();
    let (inputs, outputs): (Vec<_>, Vec<_>) = {
        let mut history = verilite_core::CommandHistory::new(100);
        let mut revision = 0;
        let mut diagnostics = Vec::new();
        let mut pairs = Vec::new();
        for index in 0..=MAX_TRACES {
            let (input, output) = {
                let mut editor =
                    GraphEditor::new(&mut project, &mut history, &mut revision, &mut diagnostics);
                let input = editor
                    .add_node(
                        0,
                        NodeKind::Const,
                        &format!("c{index}"),
                        PrimitiveParams::None,
                    )
                    .unwrap();
                let output = editor
                    .add_node(
                        0,
                        NodeKind::Not,
                        &format!("n{index}"),
                        PrimitiveParams::None,
                    )
                    .unwrap();
                (input, output)
            };
            let from = port(&project, input, Direction::Out);
            let to = port(&project, output, Direction::In);
            let mut editor =
                GraphEditor::new(&mut project, &mut history, &mut revision, &mut diagnostics);
            editor.connect(0, (input, from), (output, to)).unwrap();
            pairs.push((input, output));
        }
        pairs.into_iter().unzip()
    };
    assert_eq!(inputs.len(), MAX_TRACES + 1);
    assert_eq!(outputs.len(), MAX_TRACES + 1);
    let mut editor = EditorHandle::new(project);
    let netlist = editor.apply().unwrap();
    let mut sim = SimHandle::with_defaults(netlist).unwrap();
    let signals = collect_signals(&mut sim, editor.project(), 0);
    assert!(signals.len() > MAX_TRACES, "实得 {} 条", signals.len());
}

#[test]
fn export_admission_rejections_do_not_write_or_change_state() {
    let path = std::env::temp_dir().join(format!(
        "verilite-t4-04-preserve-{}.vcd",
        std::process::id()
    ));
    std::fs::write(&path, "keep me").unwrap();
    let (mut editor, mut sim) = clocked_fixture();
    let before = editor.project().to_json().unwrap();
    let before_time = sim.time();
    let mut sink = DiagnosticSink::new();

    assert!(!verilite_app::waveform_export::export_file(
        "",
        verilite_app::waveform_export::WaveformFormat::Vcd,
        Some(&mut sim),
        &editor,
        0,
        &mut sink
    ));
    assert_eq!(sink.iter().last().unwrap().code, DiagCode::Other);
    sink.clear();
    assert!(!verilite_app::waveform_export::export_file(
        path.to_str().unwrap(),
        verilite_app::waveform_export::WaveformFormat::Vcd,
        None,
        &editor,
        0,
        &mut sink
    ));
    assert_eq!(sink.iter().last().unwrap().code, DiagCode::Other);
    sink.clear();
    assert!(!verilite_app::waveform_export::export_file(
        path.to_str().unwrap(),
        verilite_app::waveform_export::WaveformFormat::Vcd,
        Some(&mut sim),
        &editor,
        99,
        &mut sink
    ));
    assert!(sink.iter().last().unwrap().message.contains("root 图"));
    sink.clear();
    assert!(!verilite_app::waveform_export::export_file(
        std::env::temp_dir().to_str().unwrap(),
        verilite_app::waveform_export::WaveformFormat::Csv,
        Some(&mut sim),
        &editor,
        0,
        &mut sink
    ));
    assert!(sink
        .iter()
        .last()
        .unwrap()
        .message
        .contains("write waveform"));
    sink.clear();
    editor
        .editor()
        .add_node(0, NodeKind::Const, "pending", PrimitiveParams::None)
        .unwrap();
    assert!(!verilite_app::waveform_export::export_file(
        path.to_str().unwrap(),
        verilite_app::waveform_export::WaveformFormat::Vcd,
        Some(&mut sim),
        &editor,
        0,
        &mut sink
    ));
    assert_eq!(sink.iter().last().unwrap().code, DiagCode::Other);
    assert!(sink.iter().last().unwrap().message.contains("未应用修改"));
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "keep me");
    assert_eq!(sim.time().tick, before_time.tick);
    assert_eq!(sim.time().cycle, before_time.cycle);
    assert_ne!(
        editor.project().to_json().unwrap(),
        before,
        "夹具本身造成了 pending"
    );
    let _ = std::fs::remove_file(path);
}
