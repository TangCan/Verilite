//! T1a-11 验收（设计 §13.2 阶段 1a 验收 / §12.2 golden 口径 / 需求 §12）：
//! 一台 4 位加法计数器从 `Project` 到波形的端到端串演。
//!
//! 与 `verilite-sim` 单测的分工：那里逐条验内核契约（复位五步、rebuild 延续、超限），
//! 这里一律从图出发走 `lower_to_flat`，取的是只有跨 crate 才能验的四件事——降级后的实例路径
//! 对得上（风险 R-04）、多实例状态互不串、Clock 边界只降效那一个实例、复位序列把计数器真的归零。
//!
//! 期望值不写在代码里：读 `fixtures/waveform/counter4.golden.txt`，那份表与同目录的
//! `counter4.v`（Icarus testbench）逐行对应，刻度换算与本机为何仍用静态 golden 见两份文件的文件头。

use std::collections::HashMap;
use verilite_core::{
    clock_boundary_warnings, lower_to_flat, CircuitGraph, ClockStimulus, Direction, Edge,
    FlatNetlist, GraphId, InstancePath, Logic4, LogicVec, Node, NodeId, NodeKind, Port, PortId,
    PortKind, PrimitiveParams, Project, ResetKind, ResetStimulus, SignalId, SmallVec,
    StimulusConfig, SubmoduleRef, Wire,
};
use verilite_sim::{SimConfig, Simulator};

/// 计数器子图的 `GraphId`，父图用 `SubmoduleRef { graph: COUNTER }` 实例化它。
const COUNTER: GraphId = 1;

struct Builder {
    g: CircuitGraph,
}

impl Builder {
    fn new(id: GraphId, name: &str) -> Self {
        Self {
            g: CircuitGraph::new(id, name),
        }
    }

    fn node(&mut self, kind: NodeKind, name: &str, params: PrimitiveParams) -> NodeId {
        let id = self.g.next_node_id;
        self.g.next_node_id += 1;
        self.g.nodes.insert(
            id,
            Node {
                kind,
                name: name.into(),
                ports: SmallVec::new(),
                params,
            },
        );
        id
    }

    fn port(&mut self, node: NodeId, dir: Direction, width: u32, kind: PortKind) -> PortId {
        let id = self.g.next_port_id;
        self.g.next_port_id += 1;
        self.g.ports.insert(
            id,
            Port {
                node,
                name: format!("{kind:?}.{dir:?}"),
                direction: dir,
                width,
                kind,
            },
        );
        self.g.nodes.get_mut(&node).unwrap().ports.push(id);
        id
    }

    fn wire(&mut self, from: (NodeId, PortId), to: (NodeId, PortId), width: u32) {
        let id = self.g.next_wire_id;
        self.g.next_wire_id += 1;
        self.g.wires.insert(id, Wire { from, to, width });
    }

    fn done(mut self) -> CircuitGraph {
        self.g.rebuild_name_index();
        self.g
    }
}

/// 4 位常量，位序按 `LogicVec` 的低位在前。
fn vec4(value: u8) -> LogicVec {
    LogicVec::from_slice(
        &(0..4)
            .map(|i| {
                if value & (1 << i) == 0 {
                    Logic4::Zero
                } else {
                    Logic4::One
                }
            })
            .collect::<Vec<_>>(),
    )
}

fn const4(value: u8) -> PrimitiveParams {
    PrimitiveParams::Const(vec4(value))
}

fn dff(init: u8, reset: ResetKind, reset_value: Option<u8>) -> PrimitiveParams {
    PrimitiveParams::Dff {
        edge: Edge::Posedge,
        reset,
        enable: false,
        init: vec4(init),
        reset_value: reset_value.map(vec4),
    }
}

fn boundary(kind: PortKind) -> PrimitiveParams {
    PrimitiveParams::Boundary { port_kind: kind }
}

fn running_clock(graph: &mut Project, name: &str) {
    graph.stimulus.clock.insert(
        InstancePath::root(name),
        ClockStimulus {
            period_cycles: 1,
            primary: true,
            running: true,
        },
    );
}

/// 计数器子图：`q <= q + step`，时钟与步进都从边界进来。
///
/// 边界节点按 `NodeId` 升序成为父图实例的端口顺序，即 `[clk, step, q]`。
fn counter_child() -> CircuitGraph {
    let mut b = Builder::new(COUNTER, "counter");
    let clk = b.node(NodeKind::Input, "clk", boundary(PortKind::Clock));
    let step = b.node(NodeKind::Input, "step", boundary(PortKind::Data));
    let qo = b.node(NodeKind::Output, "q", boundary(PortKind::Data));
    let ff = b.node(NodeKind::Dff, "ff", dff(0, ResetKind::None, None));
    let next = b.node(NodeKind::Add, "next", PrimitiveParams::None);
    let clk_out = b.port(clk, Direction::Out, 1, PortKind::Clock);
    let step_out = b.port(step, Direction::Out, 4, PortKind::Data);
    let q_in = b.port(qo, Direction::In, 4, PortKind::Data);
    let ff_d = b.port(ff, Direction::In, 4, PortKind::Data);
    let ff_clk = b.port(ff, Direction::In, 1, PortKind::Clock);
    let ff_q = b.port(ff, Direction::Out, 4, PortKind::Data);
    let n_step = b.port(next, Direction::In, 4, PortKind::Data);
    let n_q = b.port(next, Direction::In, 4, PortKind::Data);
    let n_out = b.port(next, Direction::Out, 4, PortKind::Data);
    b.wire((clk, clk_out), (ff, ff_clk), 1);
    b.wire((step, step_out), (next, n_step), 4);
    b.wire((ff, ff_q), (next, n_q), 4);
    b.wire((next, n_out), (ff, ff_d), 4);
    b.wire((ff, ff_q), (qo, q_in), 4);
    b.done()
}

/// 顶层：主时钟 + 两个步进常量（`u0` 加 1、`u1` 加 2），实例化两台同一个子图。
///
/// `wire_second_clock` 为 `false` 时 `u1` 的时钟边界不接线，即需求 §4.6.9 的 Clock 边界场景。
fn twin_project(wire_second_clock: bool) -> Project {
    let mut b = Builder::new(0, "top");
    let clk = b.node(NodeKind::Clock, "clk", PrimitiveParams::None);
    let one = b.node(NodeKind::Const, "one", const4(1));
    let two = b.node(NodeKind::Const, "two", const4(2));
    let mut made = Vec::new();
    for name in ["u0", "u1"] {
        let u = b.node(
            NodeKind::Submodule(SubmoduleRef { graph: COUNTER }),
            name,
            PrimitiveParams::None,
        );
        let clk_in = b.port(u, Direction::In, 1, PortKind::Clock);
        let step_in = b.port(u, Direction::In, 4, PortKind::Data);
        let _ = b.port(u, Direction::Out, 4, PortKind::Data);
        made.push((u, clk_in, step_in));
    }
    let clk_out = b.port(clk, Direction::Out, 1, PortKind::Clock);
    let one_out = b.port(one, Direction::Out, 4, PortKind::Data);
    let two_out = b.port(two, Direction::Out, 4, PortKind::Data);
    let (u0, u0_clk, u0_step) = made[0];
    let (u1, u1_clk, u1_step) = made[1];
    b.wire((clk, clk_out), (u0, u0_clk), 1);
    b.wire((one, one_out), (u0, u0_step), 4);
    b.wire((two, two_out), (u1, u1_step), 4);
    if wire_second_clock {
        b.wire((clk, clk_out), (u1, u1_clk), 1);
    }
    let mut project = Project {
        graphs: HashMap::from([(0, b.done()), (COUNTER, counter_child())]),
        root: 0,
        stimulus: StimulusConfig::default(),
        version: Project::current_version(),
        next_graph_id: 2,
    };
    running_clock(&mut project, "clk");
    project
}

/// 顶层单台带异步复位的计数器：`init = 5`、复位归 0、步长 1。
///
/// 复位端口只有 `ResetKind != None` 时才存在，故与子图那台分开建。
fn reset_project() -> Project {
    let mut b = Builder::new(0, "top");
    let clk = b.node(NodeKind::Clock, "clk", PrimitiveParams::None);
    let rst = b.node(NodeKind::Reset, "rst", PrimitiveParams::None);
    let one = b.node(NodeKind::Const, "one", const4(1));
    let ff = b.node(NodeKind::Dff, "ff", dff(5, ResetKind::Async, Some(0)));
    let next = b.node(NodeKind::Add, "next", PrimitiveParams::None);
    let qo = b.node(NodeKind::Output, "q", boundary(PortKind::Data));
    let clk_out = b.port(clk, Direction::Out, 1, PortKind::Clock);
    let rst_out = b.port(rst, Direction::Out, 1, PortKind::Reset);
    let one_out = b.port(one, Direction::Out, 4, PortKind::Data);
    let ff_d = b.port(ff, Direction::In, 4, PortKind::Data);
    let ff_clk = b.port(ff, Direction::In, 1, PortKind::Clock);
    let ff_rst = b.port(ff, Direction::In, 1, PortKind::Reset);
    let ff_q = b.port(ff, Direction::Out, 4, PortKind::Data);
    let q_in = b.port(qo, Direction::In, 4, PortKind::Data);
    let n_one = b.port(next, Direction::In, 4, PortKind::Data);
    let n_q = b.port(next, Direction::In, 4, PortKind::Data);
    let n_out = b.port(next, Direction::Out, 4, PortKind::Data);
    b.wire((clk, clk_out), (ff, ff_clk), 1);
    b.wire((rst, rst_out), (ff, ff_rst), 1);
    b.wire((one, one_out), (next, n_one), 4);
    b.wire((ff, ff_q), (next, n_q), 4);
    b.wire((next, n_out), (ff, ff_d), 4);
    b.wire((ff, ff_q), (qo, q_in), 4);
    let mut project = Project {
        graphs: HashMap::from([(0, b.done())]),
        root: 0,
        stimulus: StimulusConfig::default(),
        version: Project::current_version(),
        next_graph_id: 1,
    };
    running_clock(&mut project, "clk");
    project.stimulus.reset.insert(
        InstancePath::root("rst"),
        ResetStimulus {
            active_low: false,
            value: Logic4::Zero,
        },
    );
    project
}

fn lower(project: &Project) -> FlatNetlist {
    lower_to_flat(project, project.root).expect("counter project lowers")
}

fn sim(project: &Project) -> Simulator {
    Simulator::new(lower(project), SimConfig::default()).expect("counter netlist is accepted")
}

/// 4 位 net 的取值转十进制；出现 X/Z 即失败——golden 序列必须全是已知电平。
fn known(value: &LogicVec, at: &str) -> u8 {
    let mut bits = value.bits.iter();
    (0..4)
        .map(|i| match bits.next() {
            Some(Logic4::Zero) => 0,
            Some(Logic4::One) => 1 << i,
            other => panic!("{at} bit {i} is {other:?}, expected a known level"),
        })
        .sum()
}

fn q_net(sim: &Simulator, path: &InstancePath, slot: u8) -> SignalId {
    sim.signal_of_port(path, slot)
        .unwrap_or_else(|| panic!("no net at {path} port {slot}"))
}

/// 某个实例端口所在 net 的当前取值。
fn level(sim: &Simulator, path: &InstancePath, slot: u8) -> u8 {
    known(sim.query_signal(q_net(sim, path, slot)), &path.to_string())
}

/// 某个实例端口所在 net 的波形历史（`tick`, 值）。
fn waveform(sim: &mut Simulator, path: &InstancePath, slot: u8) -> Vec<(u64, u8)> {
    sim.query_waveform(q_net(sim, path, slot))
        .changes
        .iter()
        .map(|(tick, value)| (*tick, known(value, &format!("{path} @ tick {tick}"))))
        .collect()
}

fn instance_q(instance: &str) -> InstancePath {
    InstancePath(vec![instance.into(), "q".into()])
}

/// golden 表：`<沿序> 4'bNNNN`，由 `fixtures/waveform/counter4.v` 生成，口径见该文件文件头。
fn golden() -> Vec<u8> {
    include_str!("../fixtures/waveform/counter4.golden.txt")
        .lines()
        .filter_map(|line| {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                return None;
            }
            let literal = line
                .split_whitespace()
                .nth(1)?
                .strip_prefix("4'b")
                .expect("golden 值写作 4'bNNNN");
            u8::from_str_radix(literal, 2).ok()
        })
        .collect()
}

#[test]
fn the_counter_waveform_matches_the_golden_table() {
    let project = twin_project(true);
    let mut sim = sim(&project);
    // 第 n 次 `step_cycle` 走到 tick `2n` 并吃掉那里的上升沿，故 N 个上升沿只需 N-1 次步进。
    for _ in 1..golden().len() {
        sim.step_cycle().unwrap();
    }
    let got = waveform(&mut sim, &instance_q("u0"), 0);
    let (birth, edges) = got.split_first().expect("波形至少有一条上电记录");
    assert_eq!(
        *birth,
        (0, 0),
        "第一条是 bootstrap 落的上电初值，不进 golden 沿序"
    );
    let want: Vec<(u64, u8)> = golden()
        .iter()
        .enumerate()
        .map(|(index, value)| (2 * index as u64, *value))
        .collect();
    assert_eq!(edges, &want[..], "上升沿的取值与沿间隔须逐条等于 golden 表");
}

#[test]
fn two_instances_of_one_child_count_independently() {
    let project = twin_project(true);
    let netlist = lower(&project);
    let mut inside: Vec<String> = netlist
        .instance_paths
        .values()
        .filter(|path| path.0.len() > 1)
        .map(ToString::to_string)
        .collect();
    inside.sort();
    assert_eq!(
        inside,
        [
            "[u0/clk]",
            "[u0/ff]",
            "[u0/next]",
            "[u0/q]",
            "[u0/step]",
            "[u1/clk]",
            "[u1/ff]",
            "[u1/next]",
            "[u1/q]",
            "[u1/step]",
        ],
        "子图 5 个节点各挂一份实例前缀路径（FR-SIM-12 / 风险 R-04）：两台的 `ff` 不是同一个键"
    );
    let mut sim = Simulator::new(netlist, SimConfig::default()).unwrap();
    for _ in 0..3 {
        sim.step_cycle().unwrap();
    }
    assert_eq!(level(&sim, &instance_q("u0"), 0), 4, "u0 步长 1");
    assert_eq!(
        level(&sim, &instance_q("u1"), 0),
        8,
        "u1 步长 2：同图同参数的两台实例各自计数，状态互不串"
    );
}

#[test]
fn an_unconnected_clock_boundary_freezes_only_that_instance() {
    let netlist = lower(&twin_project(false));
    let warnings = clock_boundary_warnings(&netlist);
    assert_eq!(warnings.len(), 1, "只有 u1 的时钟边界未接线");
    assert_eq!(
        warnings[0].path,
        Some(InstancePath(vec!["u1".into(), "clk".into()])),
        "降效按实例路径报告，不是一条全局警告"
    );

    let mut sim = Simulator::new(netlist, SimConfig::default()).unwrap();
    for _ in 0..3 {
        sim.step_cycle().unwrap();
    }
    assert_eq!(level(&sim, &instance_q("u0"), 0), 4, "接了时钟的那台照常计");
    assert_eq!(
        level(&sim, &instance_q("u1"), 0),
        0,
        "没时钟的那台一个沿都收不到，q 停在上电初值（需求 §4.6.5 / §4.6.9）"
    );
}

#[test]
fn the_reset_sequence_returns_the_counter_to_its_reset_value() {
    let mut sim = sim(&reset_project());
    assert_eq!(level(&sim, &InstancePath::root("q"), 0), 5);
    sim.step_cycle().unwrap();
    sim.step_cycle().unwrap();
    assert_eq!(
        level(&sim, &InstancePath::root("q"), 0),
        8,
        "复位前先跑起来：init=5 起，2 次步进吃掉 3 个上升沿即 5+3"
    );

    let tick = sim.time().tick;
    sim.run_reset_sequence().unwrap();
    assert_eq!(
        level(&sim, &InstancePath::root("q"), 0),
        0,
        "异步复位压过 init=5，序列结束即复位值（需求 §4.6.6 步骤 2/3）"
    );
    assert_eq!(
        sim.time().tick - tick,
        2,
        "步骤 3 按一个主周期推进，复位序列不回滚仿真时间"
    );
    sim.step_cycle().unwrap();
    assert_eq!(
        level(&sim, &InstancePath::root("q"), 0),
        1,
        "步骤 3 按整周期推进，序列结束时时钟相位与开始一致（§7.2），故释放后的第一次步进只吃一个上升沿"
    );
}
