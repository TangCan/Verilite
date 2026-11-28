//! T4-05 golden regression: V1—V5 share stimuli and sampled outputs with Icarus.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use verilite_core::{
    lower_to_flat, InstancePath, Logic4, LogicVec, NodeId, NodeKind, StimulusVector,
};
use verilite_frontend::import;
use verilite_sim::{SimConfig, Simulator};

struct Case {
    name: &'static str,
    verilog: &'static str,
    stimulus: Option<&'static str>,
    outputs: &'static [(&'static str, u32)],
    clocked: bool,
    final_tick: u64,
}

#[derive(Debug)]
struct GoldenRow {
    tick: u64,
    values: BTreeMap<String, LogicVec>,
}

fn fixture_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/waveform")
        .join(name)
}

fn fixture_text(name: &str) -> String {
    fs::read_to_string(fixture_path(name)).unwrap_or_else(|e| panic!("读取 {name} 失败：{e}"))
}

fn verilog_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/verilog")
        .join(name)
}

fn parse_bits(text: &str, width: u32, at: &str) -> LogicVec {
    assert_eq!(text.len(), width as usize, "{at} 位宽应为 {width}");
    LogicVec::from_bits(
        text.chars()
            .rev()
            .map(|ch| match ch {
                '0' => Logic4::Zero,
                '1' => Logic4::One,
                'x' | 'X' => Logic4::X,
                'z' | 'Z' => Logic4::Z,
                _ => panic!("{at} 含非法四态字符 {ch:?}"),
            })
            .collect(),
    )
}

fn golden_rows(name: &str, outputs: &[(&str, u32)]) -> Vec<GoldenRow> {
    let mut rows: Vec<GoldenRow> = Vec::new();
    for raw in fixture_text(name).lines() {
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
            let (signal, bits) = field.split_once('=').expect("golden 字段应为 name=bits");
            let (_, width) = outputs
                .iter()
                .find(|(name, _)| *name == signal)
                .unwrap_or_else(|| panic!("golden 出现未知信号 {signal}"));
            assert!(
                values
                    .insert(signal.to_owned(), parse_bits(bits, *width, signal))
                    .is_none(),
                "golden 行重复信号 {signal}"
            );
        }
        assert_eq!(values.len(), outputs.len(), "golden 行信号数不完整");
        if let Some(previous) = rows.last() {
            assert!(previous.tick < tick, "golden tick 必须严格递增");
        }
        rows.push(GoldenRow { tick, values });
    }
    assert!(!rows.is_empty(), "golden 表不能为空");
    rows
}

fn output_node(project: &verilite_core::Project, name: &str) -> NodeId {
    let graph = &project.graphs[&project.root];
    let node = graph
        .nodes
        .iter()
        .find_map(|(id, node)| (node.name == name).then_some(*id))
        .unwrap_or_else(|| panic!("root 图没有输出 {name}"));
    assert_eq!(graph.nodes[&node].kind, NodeKind::Output);
    assert_eq!(graph.nodes[&node].ports.len(), 1);
    node
}

fn check_case(case: Case) {
    let project = import(&verilog_path(case.verilog))
        .unwrap_or_else(|e| panic!("{} 导入失败：{e:?}", case.verilog))
        .project;
    let netlist = lower_to_flat(&project, project.root).expect("golden 工程应可降级");
    let mut sim = Simulator::new(netlist, SimConfig::default()).expect("golden 网表应可初始化");

    if let Some(name) = case.stimulus {
        let vector = StimulusVector::parse(&fixture_text(name)).expect("golden 激励应可解析");
        vector.validate(&project).expect("golden 激励目标应有效");
        sim.load_stimulus_vector(vector)
            .expect("golden 激励应可装载");
    }

    if case.clocked {
        while sim.time().tick < case.final_tick {
            sim.step_cycle().expect("主时钟应可推进");
            assert!(
                sim.time().tick <= case.final_tick,
                "step_cycle 越过 golden 终点"
            );
        }
    } else {
        while sim.time().tick < case.final_tick {
            let before = sim.time().tick;
            sim.step_event().expect("组合激励事件应可推进");
            sim.step_delta().expect("组合逻辑应可收敛");
            assert!(
                sim.time().tick > before,
                "组合仿真在 tick {before} 停止推进"
            );
        }
    }
    assert_eq!(sim.time().tick, case.final_tick);

    let mut history = BTreeMap::new();
    for (name, _) in case.outputs {
        let node = output_node(&project, name);
        let signal = sim
            .signal_of_port(&InstancePath::root((*name).to_owned()), 0)
            .unwrap_or_else(|| panic!("输出 {name} 没有 net"));
        assert_eq!(sim.query_signal(signal).width, graph_width(&project, node));
        let changes = sim
            .query_waveform(signal)
            .changes
            .iter()
            .map(|(tick, value)| (*tick, value.clone()))
            .collect::<Vec<_>>();
        history.insert((*name).to_owned(), changes);
    }

    let rows = golden_rows(&format!("{}.golden.txt", case.name), case.outputs);
    assert_eq!(rows.last().unwrap().tick, case.final_tick);
    for row in rows {
        for (name, _) in case.outputs {
            let changes = &history[*name];
            let index = changes.partition_point(|(tick, _)| *tick <= row.tick);
            assert!(index > 0, "{} 在 tick {} 之前没有取值", name, row.tick);
            assert_eq!(
                &changes[index - 1].1,
                &row.values[*name],
                "{} 在 tick {} 与 golden 不一致",
                name,
                row.tick
            );
        }
    }
}

fn graph_width(project: &verilite_core::Project, node: verilite_core::NodeId) -> u32 {
    let graph = &project.graphs[&project.root];
    graph.ports[&graph.nodes[&node].ports[0]].width
}

#[test]
fn v1_half_adder_matches_golden_table() {
    check_case(Case {
        name: "V1_half_adder",
        verilog: "V1_half_adder.v",
        stimulus: Some("V1_half_adder.vvec"),
        outputs: &[("co", 1), ("so", 1)],
        clocked: false,
        final_tick: 4,
    });
}

#[test]
fn v2_ripple_adder_matches_golden_table() {
    check_case(Case {
        name: "V2_ripple_adder",
        verilog: "V2_ripple_adder.v",
        stimulus: Some("V2_ripple_adder.vvec"),
        outputs: &[("wide", 8)],
        clocked: false,
        final_tick: 4,
    });
}

#[test]
fn v3_counter_matches_golden_table() {
    check_case(Case {
        name: "V3_counter4",
        verilog: "V3_counter4.v",
        stimulus: None,
        outputs: &[("q", 4)],
        clocked: true,
        final_tick: 30,
    });
}

#[test]
fn v4_shift_register_matches_golden_table() {
    check_case(Case {
        name: "V4_shift8",
        verilog: "V4_shift8.v",
        stimulus: Some("V4_shift8.vvec"),
        outputs: &[("q", 8)],
        clocked: true,
        final_tick: 18,
    });
}

#[test]
fn v5_two_level_matches_golden_table() {
    check_case(Case {
        name: "V5_two_level",
        verilog: "V5_two_level.v",
        stimulus: Some("V5_two_level.vvec"),
        outputs: &[("dout", 2)],
        clocked: true,
        final_tick: 18,
    });
}
