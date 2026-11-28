//! T4-05: compare the emitted BRAM/DSP modules and simulator against one golden table.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use verilite_app::waveform_export::{render_csv, render_vcd, WaveformSignal};
use verilite_core::{
    lower_to_flat, InstancePath, Logic4, LogicVec, NodeKind, PortKind, PrimitiveParams, Project,
    StimulusVector,
};
use verilite_emit::emit::emit;
use verilite_sim::{SimConfig, Simulator};
use verilite_tests::fixture::FixtureBuilder;

const FIXTURE_MARKER: &str = "\n// T4-05 testbench\n";
const OUTPUTS: &[(&str, u32)] = &[("q", 4), ("result", 4)];
const FINAL_TICK: u64 = 16;

#[derive(Debug)]
struct GoldenRow {
    tick: u64,
    values: BTreeMap<String, LogicVec>,
}

fn fixture_text(name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/waveform")
        .join(name);
    fs::read_to_string(path)
        .unwrap_or_else(|error| panic!("读取 {name} 失败：{error}"))
        .replace("\r\n", "\n")
}

fn behavior_project() -> Project {
    let mut builder = FixtureBuilder::new("t405_behavior");
    let clock = builder.boundary(0, NodeKind::Input, "clock_in", PortKind::Data, 1);
    let we = builder.boundary(0, NodeKind::Input, "we", PortKind::Data, 1);
    let waddr = builder.boundary(0, NodeKind::Input, "waddr", PortKind::Data, 2);
    let wdata = builder.boundary(0, NodeKind::Input, "wdata", PortKind::Data, 4);
    let raddr = builder.boundary(0, NodeKind::Input, "raddr", PortKind::Data, 2);
    let a = builder.boundary(0, NodeKind::Input, "a", PortKind::Data, 4);
    let operand_b = builder.boundary(0, NodeKind::Input, "b", PortKind::Data, 4);
    let c = builder.boundary(0, NodeKind::Input, "c", PortKind::Data, 4);
    let memory = builder.node(
        0,
        NodeKind::Bram,
        "memory",
        PrimitiveParams::Bram { depth: 4, width: 4 },
    );
    let mac = builder.node(0, NodeKind::Dsp, "mac", PrimitiveParams::Dsp { width: 4 });
    let q = builder.boundary(0, NodeKind::Output, "q", PortKind::Data, 4);
    let result = builder.boundary(0, NodeKind::Output, "result", PortKind::Data, 4);
    for (input, port) in [(clock, 0), (we, 1), (waddr, 2), (wdata, 3), (raddr, 4)] {
        builder.connect(0, input, memory, port);
    }
    for (input, port) in [(a, 0), (operand_b, 1), (c, 2)] {
        builder.connect(0, input, mac, port);
    }
    builder.connect(0, memory, q, 0);
    builder.connect(0, mac, result, 0);
    builder.build()
}

fn behavior_simulation() -> (Project, Simulator) {
    let project = behavior_project();
    let netlist = lower_to_flat(&project, project.root).expect("行为工程应可降级");
    let mut sim = Simulator::new(netlist, SimConfig::default()).expect("行为网表应可初始化");
    let vector =
        StimulusVector::parse(&fixture_text("T4_05_behavior.vvec")).expect("行为激励应可解析");
    vector.validate(&project).expect("行为激励目标应有效");
    sim.load_stimulus_vector(vector).expect("行为激励应可装载");

    while sim.time().tick < FINAL_TICK {
        let before = sim.time().tick;
        sim.step_event().expect("行为激励事件应可推进");
        sim.step_delta().expect("行为逻辑应可收敛");
        assert!(
            sim.time().tick > before,
            "行为仿真在 tick {before} 停止推进"
        );
    }
    assert_eq!(sim.time().tick, FINAL_TICK);
    (project, sim)
}

fn parse_bits(text: &str, width: u32, name: &str) -> LogicVec {
    assert_eq!(text.len(), width as usize, "{name} 位宽应为 {width}");
    LogicVec::from_bits(
        text.chars()
            .rev()
            .map(|ch| match ch {
                '0' => Logic4::Zero,
                '1' => Logic4::One,
                'x' | 'X' => Logic4::X,
                'z' | 'Z' => Logic4::Z,
                _ => panic!("{name} 含非法四态字符 {ch:?}"),
            })
            .collect(),
    )
}

fn golden_rows() -> Vec<GoldenRow> {
    let mut rows: Vec<GoldenRow> = Vec::new();
    for raw in fixture_text("T4_05_behavior.golden.txt").lines() {
        let line = raw.split('#').next().unwrap_or(raw).trim();
        if line.is_empty() {
            continue;
        }
        let mut fields = line.split_whitespace();
        let tick = fields
            .next()
            .expect("golden 行缺少 tick")
            .parse::<u64>()
            .expect("golden tick 应为 u64");
        let mut values = BTreeMap::new();
        for field in fields {
            let (name, bits) = field.split_once('=').expect("golden 字段应为 name=bits");
            let (_, width) = OUTPUTS
                .iter()
                .find(|(candidate, _)| *candidate == name)
                .unwrap_or_else(|| panic!("golden 出现未知信号 {name}"));
            assert!(
                values
                    .insert(name.to_owned(), parse_bits(bits, *width, name))
                    .is_none(),
                "golden 行重复信号 {name}"
            );
        }
        assert_eq!(values.len(), OUTPUTS.len(), "golden 行信号数不完整");
        if let Some(previous) = rows.last() {
            assert!(previous.tick < tick, "golden tick 必须严格递增");
        }
        rows.push(GoldenRow { tick, values });
    }
    assert!(!rows.is_empty(), "golden 表不能为空");
    rows
}

#[test]
fn emitted_bram_dsp_and_simulator_match_the_golden_table() {
    let project = behavior_project();
    let fixture = fixture_text("T4_05_behavior.v");
    let (device, testbench) = fixture
        .split_once(FIXTURE_MARKER)
        .expect("行为夹具缺少 testbench 分隔标记");
    assert_eq!(
        device,
        emit(&project, 0).unwrap(),
        "emit 输出与入库夹具漂移"
    );
    assert!(testbench.contains("module t405_behavior_tb;"));
    assert!(testbench.contains("$display(\"%0d q=%b result=%b\", sample + 1, q, result);"));
    assert!(testbench.contains("$test$plusargs(\"dump_vcd\")"));
    assert!(testbench.contains("$dumpvars(1, t405_behavior_tb);"));

    let (project, mut sim) = behavior_simulation();
    let rows = golden_rows();
    assert_eq!(rows.last().unwrap().tick, FINAL_TICK);
    let graph = &project.graphs[&project.root];
    for (name, width) in OUTPUTS {
        let output = graph
            .nodes
            .values()
            .find(|node| node.name == *name)
            .unwrap_or_else(|| panic!("root 图没有输出 {name}"));
        assert_eq!(output.kind, NodeKind::Output);
        let port = &graph.ports[&output.ports[0]];
        assert_eq!(port.width, *width, "{name} 图端口位宽不正确");
        let signal = sim
            .signal_of_port(&InstancePath::root(*name), 0)
            .unwrap_or_else(|| panic!("输出 {name} 没有 net"));
        assert_eq!(sim.query_signal(signal).width, *width);
        let changes = sim
            .query_waveform(signal)
            .changes
            .iter()
            .map(|(tick, value)| (*tick, value.clone()))
            .collect::<Vec<_>>();
        for row in &rows {
            let index = changes.partition_point(|(tick, _)| *tick <= row.tick);
            assert!(index > 0, "{name} 在 tick {} 之前没有取值", row.tick);
            assert_eq!(
                &changes[index - 1].1,
                &row.values[*name],
                "{name} 在 tick {} 与 golden 不一致",
                row.tick
            );
        }
    }
}

#[test]
fn exported_vcd_and_csv_match_the_committed_waveforms() {
    let (project, mut sim) = behavior_simulation();
    let signals: Vec<_> = OUTPUTS
        .iter()
        .map(|(name, width)| {
            let signal = sim
                .signal_of_port(&InstancePath::root(*name), 0)
                .unwrap_or_else(|| panic!("输出 {name} 没有 net"));
            assert_eq!(sim.query_signal(signal).width, *width);
            WaveformSignal {
                signal,
                name: (*name).to_owned(),
                width: *width,
                changes: sim.query_waveform(signal).changes.to_vec(),
            }
        })
        .collect();
    assert_eq!(project.root, 0);
    assert_eq!(
        render_vcd(&signals),
        fixture_text("T4_05_behavior.verilite.vcd"),
        "Verilite VCD 与入库波形漂移"
    );
    assert_eq!(
        render_csv(&signals, None),
        fixture_text("T4_05_behavior.verilite.csv"),
        "Verilite CSV 与入库波形漂移"
    );
}
