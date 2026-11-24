//! T2-03 / T2-04 / T2-05 / T2-06 判据（任务文档 §8.1）：两层嵌套样例展开通过、实例路径可查询；
//! root 保留名输入端口识别为 Clock/Reset/Enable 源节点，第一个 Clock 置 primary；
//! 子图边界按用法推断 PortKind，Output 纯直通传递，竞争推断报 `ParamInvalid`；
//! 位宽不等处插入 Resize（窄→宽 ZeroExtend、宽→窄 Truncate），五个 V 夹具全部展开通过。
//!
//! 夹具是唯一来源：`verilite-tests/fixtures/verilog/`，与 T2-02 的解析判据同一批文件。
//! 夹具覆盖不到的口径（参数特化、别名、多驱动、环与多顶层、拒收形状）用内联源码补，
//! 内联源码只写形状，不重复夹具已覆盖的组合。

use crate::elaborate::{elaborate, instance_paths};
use crate::parse::parse;
use crate::span::Source;
use verilite_core::{
    validate, ClockStimulus, DiagCode, Diagnostic, Direction, Edge, EnableStimulus, GraphId,
    InstancePath, Logic4, LogicVec, NodeId, NodeKind, NodeStimulus, PortKind, PrimitiveParams,
    Project, ResetKind, ResetStimulus, ResizeMode, Severity,
};

fn fixture(name: &str) -> Source {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../verilite-tests/fixtures/verilog")
        .join(name);
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|err| panic!("夹具 {} 读取失败：{err}", path.display()));
    Source::new(name, text)
}

fn render(diags: &[Diagnostic]) -> String {
    diags
        .iter()
        .map(|d| d.message.as_str())
        .collect::<Vec<_>>()
        .join(" / ")
}

fn ok(source: &Source) -> Project {
    let ast = parse(source).unwrap_or_else(|d| panic!("解析失败：{}", render(&d)));
    elaborate(&ast, source).unwrap_or_else(|d| panic!("展开失败：{}", render(&d)))
}

fn err(source: &Source) -> Diagnostic {
    let ast = parse(source).unwrap_or_else(|d| panic!("解析失败：{}", render(&d)));
    let mut d = elaborate(&ast, source).expect_err("预期展开失败");
    assert_eq!(d.len(), 1, "展开不做错误恢复，只应带第一条诊断");
    d.remove(0)
}

fn elaborate_ok(name: &str) -> Project {
    ok(&fixture(name))
}

fn inline(text: &str) -> Project {
    ok(&Source::new("inline.v", text))
}

fn inline_err(text: &str) -> Diagnostic {
    err(&Source::new("inline.v", text))
}

fn graph_named(p: &Project, name: &str) -> GraphId {
    let mut hits: Vec<GraphId> = p
        .graphs
        .iter()
        .filter(|(_, g)| g.name == name)
        .map(|(id, _)| *id)
        .collect();
    hits.sort_unstable();
    assert_eq!(hits.len(), 1, "图名 `{name}` 应恰好出现一次");
    hits[0]
}

fn node_named(p: &Project, graph: GraphId, name: &str) -> NodeId {
    let g = &p.graphs[&graph];
    let id = g.name_index.get(name).copied();
    assert!(id.is_some(), "图 `{}` 里没有节点 `{name}`", g.name);
    id.unwrap()
}

fn count_kind(p: &Project, graph: GraphId, pred: fn(&NodeKind) -> bool) -> usize {
    p.graphs[&graph]
        .nodes
        .values()
        .filter(|n| pred(&n.kind))
        .count()
}

/// 端口形状断言：按槽位序比 `(名字, 方向, 位宽)`。
fn assert_ports(p: &Project, graph: GraphId, node: NodeId, want: &[(&str, Direction, u32)]) {
    let g = &p.graphs[&graph];
    let got: Vec<(String, Direction, u32)> = g.nodes[&node]
        .ports
        .iter()
        .map(|pid| {
            let pt = &g.ports[pid];
            (pt.name.clone(), pt.direction, pt.width)
        })
        .collect();
    let want: Vec<(String, Direction, u32)> = want
        .iter()
        .map(|(n, d, w)| ((*n).to_owned(), *d, *w))
        .collect();
    assert_eq!(got, want, "图 `{}` 节点 `{}`", g.name, g.nodes[&node].name);
}

/// root 源节点断言（FR-VF-11）：NodeKind、`PrimitiveParams::None`、单个 1 位 Out 端口且
/// PortKind 与源类型一致。激励参数不在节点上，另由 `clock_stim` 一类 helper 查。
fn assert_source(p: &Project, name: &str, kind: NodeKind, port_kind: PortKind) -> NodeId {
    let root = p.root;
    let id = node_named(p, root, name);
    let g = &p.graphs[&root];
    assert_eq!(
        g.nodes[&id].kind, kind,
        "root 节点 `{name}` 应为 {kind:?} 源"
    );
    assert_eq!(g.nodes[&id].params, PrimitiveParams::None);
    let port_name = format!("{kind:?}.out");
    assert_ports(p, root, id, &[(&port_name, Direction::Out, 1)]);
    assert_eq!(g.ports[&g.nodes[&id].ports[0]].kind, port_kind);
    id
}

/// 边界节点断言：仍是 Input/Output，params 恒 `Boundary { port_kind }`，且端口 kind 与之一致
/// （推断改的是两处，只改 params 会让 `check_submodule_port` 与兼容矩阵读到旧值）。
fn assert_boundary(p: &Project, graph: GraphId, name: &str, kind: NodeKind, port_kind: PortKind) {
    let id = node_named(p, graph, name);
    let g = &p.graphs[&graph];
    assert_eq!(g.nodes[&id].kind, kind);
    assert_eq!(g.nodes[&id].params, PrimitiveParams::Boundary { port_kind });
    assert_eq!(
        g.ports[&g.nodes[&id].ports[0]].kind, port_kind,
        "边界 `{name}` 的端口 kind 应与 params 一致"
    );
}

/// 某节点某槽位端口的 PortKind：父图 Submodule 的端口 kind 由子图边界决定（需求 §4.6.11）。
fn port_kind(p: &Project, graph: GraphId, node: NodeId, slot: usize) -> PortKind {
    let g = &p.graphs[&graph];
    g.ports[&g.nodes[&node].ports[slot]].kind
}

fn clock_stim(p: &Project, name: &str) -> ClockStimulus {
    p.stimulus
        .clock
        .get(&InstancePath::root(name))
        .cloned()
        .unwrap_or_else(|| panic!("root 时钟 `{name}` 缺激励条目"))
}

fn primary_names(p: &Project) -> Vec<String> {
    let mut names: Vec<String> = p
        .stimulus
        .clock
        .iter()
        .filter(|(_, c)| c.primary)
        .map(|(path, _)| path.0.join("/"))
        .collect();
    names.sort();
    names
}

/// 结构不变量：整张 Project 必须完全通过 `check_all`，**零豁免**。
///
/// 豁免随任务逐条撤销：T2-03 交付时挂着「root 边界用了保留名」与「Data 连到 Clock/Reset/Enable」
/// 两类，T2-04 撤销前者（root 保留名输入成了源节点），T2-05 撤销后者（子图边界按用法推断）。
/// 其余不变量（连线位宽与方向、子模块端口与子图边界一致、图名唯一、DFF 参数归一化、id 水位）
/// 自阶段 0 起就必须成立。
fn assert_fully_sound(p: &Project) {
    let bad: Vec<String> = validate::check_all(p)
        .into_iter()
        .filter(|d| d.severity == Severity::Error)
        .map(|d| d.message)
        .collect();
    assert!(bad.is_empty(), "结构不变量被破坏：{}", bad.join(" / "));
}

fn dff_params(
    p: &Project,
    graph: GraphId,
    node: NodeId,
) -> (Edge, ResetKind, bool, LogicVec, Option<LogicVec>) {
    match &p.graphs[&graph].nodes[&node].params {
        PrimitiveParams::Dff {
            edge,
            reset,
            enable,
            init,
            reset_value,
        } => (*edge, *reset, *enable, init.clone(), reset_value.clone()),
        other => panic!("节点应为 Dff，实为 {other:?}"),
    }
}

fn zeros(w: u32) -> LogicVec {
    LogicVec::filled(w, Logic4::Zero)
}

fn resize_params(p: &Project, graph: GraphId, node: NodeId) -> (u32, ResizeMode) {
    match &p.graphs[&graph].nodes[&node].params {
        PrimitiveParams::Resize { target_width, mode } => (*target_width, *mode),
        other => panic!("节点应为 Resize，实为 {other:?}"),
    }
}

/// 图内全部 Resize 节点，按建节点顺序（`Resize`、`Resize_2`…）。
fn resizes(p: &Project, graph: GraphId) -> Vec<NodeId> {
    let mut hits: Vec<NodeId> = p.graphs[&graph]
        .nodes
        .iter()
        .filter(|(_, n)| n.kind == NodeKind::Resize)
        .map(|(id, _)| *id)
        .collect();
    hits.sort_unstable();
    hits
}

/// 指向某节点某槽位端口的连线（按 `to` 找）。
fn wires_into(p: &Project, graph: GraphId, node: NodeId, slot: usize) -> Vec<(NodeId, usize, u32)> {
    let g = &p.graphs[&graph];
    let pid = g.nodes[&node].ports[slot];
    let mut out: Vec<(NodeId, usize, u32)> = g
        .wires
        .values()
        .filter(|w| w.to == (node, pid))
        .map(|w| {
            let slot = g.nodes[&w.from.0]
                .ports
                .iter()
                .position(|p| *p == w.from.1)
                .unwrap();
            (w.from.0, slot, w.width)
        })
        .collect();
    out.sort_unstable();
    out
}

// ---------- 夹具判据 ----------

#[test]
fn v1_keeps_hierarchy_and_degrades_nand_to_and_plus_not() {
    let p = elaborate_ok("V1_half_adder.v");
    assert_eq!(p.graphs.len(), 2);
    let root = p.root;
    assert_eq!(p.graphs[&root].name, "v1_half_adder");
    let blk = graph_named(&p, "v1_nand_cell");
    assert_ne!(root, blk);

    // 顶层：4 个边界 + 1 个 Submodule + 表达式树（Not×2、And×3、Or×1）。
    assert_eq!(p.graphs[&root].nodes.len(), 11);
    assert_eq!(p.graphs[&root].wires.len(), 14);
    let u = node_named(&p, root, "u_cell");
    assert!(matches!(
        p.graphs[&root].nodes[&u].kind,
        NodeKind::Submodule(r) if r.graph == blk
    ));
    assert_ports(
        &p,
        root,
        u,
        &[
            ("a", Direction::In, 1),
            ("b", Direction::In, 1),
            ("ab", Direction::Out, 1),
            ("a_or_b", Direction::Out, 1),
        ],
    );

    // 子电路：两条 nand 各降为 And + Not，三条 not 各一个 Not。
    assert_eq!(count_kind(&p, blk, |k| matches!(k, NodeKind::And)), 2);
    assert_eq!(count_kind(&p, blk, |k| matches!(k, NodeKind::Not)), 5);
    assert_eq!(p.graphs[&blk].nodes.len(), 11);
    assert_eq!(p.graphs[&blk].wires.len(), 11);
    for name in ["u_nand_ab", "u_not_ab", "u_not_a", "u_not_b", "u_nand_or"] {
        node_named(&p, blk, name);
    }

    // V1 的 root 端口名都不是保留名，故本例连子图边界推断那条豁免都不需要。
    assert_fully_sound(&p);
}

#[test]
fn v3_counter_maps_always_to_dff_plus_add_with_zero_init() {
    let p = elaborate_ok("V3_counter4.v");
    assert_eq!(p.graphs.len(), 1);
    let root = p.root;
    assert_eq!(p.graphs[&root].name, "v3_counter4");
    assert_eq!(p.graphs[&root].nodes.len(), 5);
    assert_eq!(p.graphs[&root].wires.len(), 5);

    let q = node_named(&p, root, "q_q");
    assert_ports(
        &p,
        root,
        q,
        &[
            ("Dff.d", Direction::In, 4),
            ("Dff.clk", Direction::In, 1),
            ("Dff.q", Direction::Out, 4),
        ],
    );
    let (edge, reset, enable, init, rv) = dff_params(&p, root, q);
    assert_eq!(edge, Edge::Posedge);
    assert_eq!(reset, ResetKind::None);
    assert!(!enable);
    assert_eq!(init, zeros(4));
    assert_eq!(rv, None);

    // q <= q + 1：Add 的一个操作数来自 Dff.q 自身，另一个是 4 位常量 1。
    let add = node_named(&p, root, "Add");
    assert_ports(
        &p,
        root,
        add,
        &[
            ("Add.in0", Direction::In, 4),
            ("Add.in1", Direction::In, 4),
            ("Add.out", Direction::Out, 4),
        ],
    );
    let konst = node_named(&p, root, "Const");
    assert!(matches!(
        &p.graphs[&root].nodes[&konst].params,
        PrimitiveParams::Const(v) if *v == LogicVec::from_slice(&[Logic4::One, Logic4::Zero, Logic4::Zero, Logic4::Zero])
    ));
    assert_eq!(
        wires_into(&p, root, add, 0),
        vec![(q, 2, 4)],
        "Add.in0 应回接 Dff.q"
    );
    assert_eq!(wires_into(&p, root, add, 1), vec![(konst, 0, 4)]);
    assert_eq!(wires_into(&p, root, q, 0), vec![(add, 2, 4)]);

    let out = node_named(&p, root, "q");
    assert_ports(&p, root, out, &[("Output.in0", Direction::In, 4)]);
    assert_eq!(wires_into(&p, root, out, 0), vec![(q, 2, 4)]);

    // T2-04：`input clk` 成了 Clock 源而不是边界，故 Dff.clk 不再需要 Data→Clock 豁免。
    let clk = assert_source(&p, "clk", NodeKind::Clock, PortKind::Clock);
    assert_eq!(wires_into(&p, root, q, 1), vec![(clk, 0, 1)]);
    assert_eq!(
        clock_stim(&p, "clk"),
        ClockStimulus {
            period_cycles: 1,
            primary: true,
            running: true
        }
    );
    assert_eq!(primary_names(&p), vec!["clk".to_owned()]);
    assert!(p.stimulus.reset.is_empty() && p.stimulus.enable.is_empty());
    assert_fully_sound(&p);
}

#[test]
fn v4_normalizes_reset_value_and_keeps_the_body_reg_init() {
    let p = elaborate_ok("V4_shift8.v");
    assert_eq!(p.graphs.len(), 1);
    let root = p.root;
    assert_eq!(p.graphs[&root].name, "v4_shift8");
    assert_eq!(p.graphs[&root].nodes.len(), 7);

    let q = node_named(&p, root, "q_q");
    assert_ports(
        &p,
        root,
        q,
        &[
            ("Dff.d", Direction::In, 8),
            ("Dff.clk", Direction::In, 1),
            ("Dff.rst", Direction::In, 1),
            ("Dff.q", Direction::Out, 8),
        ],
    );
    let (_, reset, enable, init, rv) = dff_params(&p, root, q);
    assert_eq!(reset, ResetKind::Sync);
    assert!(!enable);
    // 初值来自模块体内的 `reg [7:0] q = 8'b00000000;`（端口声明本身不带初值）。
    assert_eq!(init, zeros(8));
    // 复位常量与初值相同 ⇒ 按需求 §4.6.10 归一化为 None。
    assert_eq!(rv, None);

    // {q[6:0], din}：in0 在最高位侧，故切片接 in0、din 接 in1。
    let cat = node_named(&p, root, "Concat");
    assert!(matches!(
        &p.graphs[&root].nodes[&cat].params,
        PrimitiveParams::Concat { widths } if widths.as_slice() == [7, 1]
    ));
    assert_ports(
        &p,
        root,
        cat,
        &[
            ("Concat.in0", Direction::In, 7),
            ("Concat.in1", Direction::In, 1),
            ("Concat.out", Direction::Out, 8),
        ],
    );
    let slice = node_named(&p, root, "Slice");
    assert!(matches!(
        &p.graphs[&root].nodes[&slice].params,
        PrimitiveParams::Slice { msb: 6, lsb: 0 }
    ));
    // Slice 输入按真实源位宽 8 改写（表里默认只给 msb+1）。
    assert_ports(
        &p,
        root,
        slice,
        &[
            ("Slice.in0", Direction::In, 8),
            ("Slice.out", Direction::Out, 7),
        ],
    );
    let din = node_named(&p, root, "din");
    assert_eq!(wires_into(&p, root, slice, 0), vec![(q, 3, 8)]);
    assert_eq!(wires_into(&p, root, cat, 0), vec![(slice, 1, 7)]);
    assert_eq!(wires_into(&p, root, cat, 1), vec![(din, 0, 1)]);
    assert_eq!(wires_into(&p, root, q, 0), vec![(cat, 2, 8)]);

    // T2-04：非 ANSI 端口表 `(clk, rst, din, q)` 里只有 clk/rst 是保留名，din 仍是 Data 边界。
    let clk = assert_source(&p, "clk", NodeKind::Clock, PortKind::Clock);
    let rst = assert_source(&p, "rst", NodeKind::Reset, PortKind::Reset);
    assert_boundary(&p, root, "din", NodeKind::Input, PortKind::Data);
    assert_boundary(&p, root, "q", NodeKind::Output, PortKind::Data);
    assert_eq!(wires_into(&p, root, q, 1), vec![(clk, 0, 1)]);
    assert_eq!(wires_into(&p, root, q, 2), vec![(rst, 0, 1)]);
    assert_eq!(primary_names(&p), vec!["clk".to_owned()]);
    // 默认同步复位 + 高有效 + 停在非激活电平（需求 §4.6.9）。
    assert_eq!(
        p.stimulus.reset[&InstancePath::root("rst")],
        ResetStimulus {
            active_low: false,
            value: Logic4::Zero
        }
    );
    assert!(p.stimulus.enable.is_empty());
    assert_fully_sound(&p);
}

#[test]
fn v5_two_level_hierarchy_and_queryable_instance_paths() {
    let p = elaborate_ok("V5_two_level.v");
    assert_eq!(p.graphs.len(), 3);
    let root = p.root;
    assert_eq!(p.graphs[&root].name, "v5_top");
    let and2 = graph_named(&p, "v5_and2");
    // `#(.W(2))` 与默认值相同 ⇒ 不进特化 key，图名就是模块名。
    let reg = graph_named(&p, "v5_reg_slice");

    let paths = instance_paths(&p);
    assert_eq!(
        paths,
        vec![
            (InstancePath(vec!["u_and".to_owned()]), and2),
            (InstancePath(vec!["u_slice".to_owned()]), reg),
        ]
    );

    let u_and = node_named(&p, root, "u_and");
    assert_ports(
        &p,
        root,
        u_and,
        &[("a", Direction::In, 2), ("y", Direction::Out, 2)],
    );
    let u_slice = node_named(&p, root, "u_slice");
    assert_ports(
        &p,
        root,
        u_slice,
        &[
            ("clk", Direction::In, 1),
            ("d", Direction::In, 2),
            ("q", Direction::Out, 2),
        ],
    );
    // 实例端口与子图边界逐槽对齐（check_submodule_port 的口径）。
    assert_eq!(p.graphs[&and2].nodes.len(), 9);
    assert_eq!(p.graphs[&reg].nodes.len(), 4);
    let leaf_q = node_named(&p, reg, "q_q");
    let (_, reset, _, init, rv) = dff_params(&p, reg, leaf_q);
    assert_eq!(reset, ResetKind::None);
    assert_eq!(init, LogicVec::filled(2, Logic4::X));
    assert_eq!(rv, None);

    // T2-04 只认 root：顶层 clk 是 Clock 源。T2-05 起子图的同名 clk 按用法推断为 Clock **边界**
    // （不是源节点——需求 §4.6.11 禁止子图内出现源节点），父图实例端口随子图边界同步。
    let clk = assert_source(&p, "clk", NodeKind::Clock, PortKind::Clock);
    assert_boundary(&p, reg, "clk", NodeKind::Input, PortKind::Clock);
    assert_eq!(count_kind(&p, reg, |k| matches!(k, NodeKind::Clock)), 0);
    assert_eq!(port_kind(&p, root, u_slice, 0), PortKind::Clock);
    assert_eq!(port_kind(&p, root, u_slice, 1), PortKind::Data);
    // q 由 Dff 驱动而不是边界 Input 纯直通，故仍是 Data。
    assert_boundary(&p, reg, "q", NodeKind::Output, PortKind::Data);
    assert_eq!(port_kind(&p, root, u_slice, 2), PortKind::Data);
    assert_eq!(wires_into(&p, root, u_slice, 0), vec![(clk, 0, 1)]);
    assert_eq!(primary_names(&p), vec!["clk".to_owned()]);
    assert_eq!(p.stimulus.clock.len(), 1);
    // 子图边界推断落地后，V5 的「Data 连到 Clock」豁免撤销：整张 Project 零 Error。
    assert_fully_sound(&p);
}

#[test]
fn v2_inserts_zero_extend_resize_at_the_implicit_widening() {
    let p = elaborate_ok("V2_ripple_adder.v");
    assert_eq!(p.graphs.len(), 3);
    let root = p.root;
    assert_eq!(p.graphs[&root].name, "v2_width_top");

    // `assign wide[7:0] = sum;`：sum 是 4 位，wide 是 8 位 → 一个 ZeroExtend。
    let rz = resizes(&p, root);
    assert_eq!(rz.len(), 1, "隐式扩展只应插一个 Resize");
    assert_eq!(resize_params(&p, root, rz[0]), (8, ResizeMode::ZeroExtend));
    // 输入端口位宽必须改写成真实源位宽（port_specs 表里默认 1 位）。
    assert_ports(
        &p,
        root,
        rz[0],
        &[
            ("Resize.in0", Direction::In, 4),
            ("Resize.out", Direction::Out, 8),
        ],
    );

    let u = node_named(&p, root, "u_add");
    let wide = node_named(&p, root, "wide");
    assert_eq!(
        wires_into(&p, root, rz[0], 0),
        vec![(u, 3, 4)],
        "Resize 输入应接 u_add.sum（第 4 个端口）"
    );
    assert_eq!(
        wires_into(&p, root, wide, 0),
        vec![(rz[0], 1, 8)],
        "wide 边界应由 Resize 输出驱动"
    );
    assert_fully_sound(&p);
}

// ---------- root 端口名识别与 primary 置位（T2-04） ----------

#[test]
fn every_reserved_root_input_name_maps_to_its_source_kind() {
    let p = inline(
        "module top(input clk, clock, clk_1, rst, reset, nrst, resetn, rst_1,\n\
         \x20           en, enable, ce, en_1, output y);\n\
         \x20 assign y = clk;\nendmodule\n",
    );
    for (name, kind, pk) in [
        ("clk", NodeKind::Clock, PortKind::Clock),
        ("clock", NodeKind::Clock, PortKind::Clock),
        ("clk_1", NodeKind::Clock, PortKind::Clock),
        ("rst", NodeKind::Reset, PortKind::Reset),
        ("reset", NodeKind::Reset, PortKind::Reset),
        ("nrst", NodeKind::Reset, PortKind::Reset),
        ("resetn", NodeKind::Reset, PortKind::Reset),
        ("rst_1", NodeKind::Reset, PortKind::Reset),
        ("en", NodeKind::Enable, PortKind::Enable),
        ("enable", NodeKind::Enable, PortKind::Enable),
        ("ce", NodeKind::Enable, PortKind::Enable),
        ("en_1", NodeKind::Enable, PortKind::Enable),
    ] {
        assert_source(&p, name, kind, pk);
    }
    assert_eq!(p.stimulus.clock.len(), 3);
    assert_eq!(p.stimulus.reset.len(), 5);
    assert_eq!(p.stimulus.enable.len(), 4);
    assert_eq!(primary_names(&p), vec!["clk".to_owned()]);
    // 导出顺序把 primary 排最前（需求 §7.7 规则二），与识别结果对得上。
    assert_eq!(
        verilite_core::emission_order(&p, p.root)[0],
        node_named(&p, p.root, "clk")
    );
    assert_fully_sound(&p);
}

#[test]
fn primary_follows_the_port_list_order_not_the_body_declaration_order() {
    let p = inline(
        "module top(clk_1, clk, y);\n  input clk;\n  input clk_1;\n  output y;\n\
         \x20 assign y = clk;\nendmodule\n",
    );
    assert_source(&p, "clk", NodeKind::Clock, PortKind::Clock);
    assert_source(&p, "clk_1", NodeKind::Clock, PortKind::Clock);
    assert_eq!(primary_names(&p), vec!["clk_1".to_owned()]);
    assert_eq!(
        clock_stim(&p, "clk"),
        ClockStimulus {
            period_cycles: 1,
            primary: false,
            running: true
        }
    );
    assert_fully_sound(&p);
}

#[test]
fn a_root_without_reserved_names_has_no_source_and_no_stimulus() {
    let p = inline("module top(input d, output y);\n  assign y = ~d;\nendmodule\n");
    assert_boundary(&p, p.root, "d", NodeKind::Input, PortKind::Data);
    assert!(p.stimulus.clock.is_empty());
    assert!(p.stimulus.reset.is_empty());
    assert!(p.stimulus.enable.is_empty());
    assert!(p.stimulus.inputs.is_empty());
    // 零个 primary Clock 合法（需求 §4.6.5），推进改走 step_delta。
    assert_fully_sound(&p);
}

#[test]
fn near_miss_names_stay_data_boundaries() {
    let p = inline(
        "module top(input clock_1, clk_a, CLK, en1, _clk, reset_1, enable_1, output y);\n\
         \x20 assign y = clock_1;\nendmodule\n",
    );
    for name in [
        "clock_1", "clk_a", "CLK", "en1", "_clk", "reset_1", "enable_1",
    ] {
        assert_boundary(&p, p.root, name, NodeKind::Input, PortKind::Data);
    }
    assert!(p.stimulus.clock.is_empty());
    assert!(p.stimulus.reset.is_empty());
    assert!(p.stimulus.enable.is_empty());
    assert_fully_sound(&p);
}

#[test]
fn reset_and_enable_sources_take_their_default_stimulus() {
    let p = inline(
        "module top(input rst, input en, output y, output z);\n\
         \x20 assign y = rst;\n  assign z = en;\nendmodule\n",
    );
    assert_source(&p, "rst", NodeKind::Reset, PortKind::Reset);
    assert_source(&p, "en", NodeKind::Enable, PortKind::Enable);
    assert_eq!(
        p.stimulus.reset[&InstancePath::root("rst")],
        ResetStimulus {
            active_low: false,
            value: Logic4::Zero
        }
    );
    assert_eq!(
        p.stimulus.enable[&InstancePath::root("en")],
        EnableStimulus { value: Logic4::One }
    );
    assert!(p.stimulus.clock.is_empty());
    // Reset/Enable → Output 的 Data 端口属兼容矩阵的「仅观察」，故接 assign 直传是合法的。
    assert_fully_sound(&p);
}

#[test]
fn submodule_ports_named_clk_are_not_recognized_as_sources() {
    let p = inline(
        "module leaf(input clk, input d, output reg q);\n  always @(posedge clk) q <= d;\nendmodule\n\
         module top(input clk, input d, output q);\n  leaf u (.clk(clk), .d(d), .q(q));\nendmodule\n",
    );
    let leaf = graph_named(&p, "leaf");
    // 名字识别只作用于 root（T2-04）；子图同名端口走用法推断，落 Clock **边界**而非源节点。
    assert_boundary(&p, leaf, "clk", NodeKind::Input, PortKind::Clock);
    assert_source(&p, "clk", NodeKind::Clock, PortKind::Clock);
    assert_eq!(count_kind(&p, leaf, |k| matches!(k, NodeKind::Clock)), 0);
    assert_eq!(count_kind(&p, p.root, |k| matches!(k, NodeKind::Clock)), 1);
    assert_eq!(p.stimulus.clock.len(), 1);
    assert_fully_sound(&p);
}

#[test]
fn a_multi_bit_reserved_root_input_is_rejected() {
    let d = inline_err("module top(input [3:0] clk, output y);\n  assign y = clk[0];\nendmodule\n");
    assert_eq!(d.code, DiagCode::ParamInvalid);
    assert!(
        d.message.contains("FR-VF-11")
            && d.message.contains("4 位")
            && d.message.contains("恒 1 位"),
        "应点名识别集与位宽冲突：{}",
        d.message
    );
    assert!(d.message.contains("input [3:0] clk"), "{}", d.message);
    let loc = d.source.expect("诊断须带源码定位");
    assert_eq!(loc.file, "inline.v");
    assert_eq!(loc.line, 1);
}

#[test]
fn a_reserved_root_output_stays_data_for_load_validation_to_reject() {
    let p = inline("module top(input d, output clk);\n  assign clk = d;\nendmodule\n");
    // 源节点只从 input 识别（需求 §4.6.10 把 Clock/Reset/Enable 导出为顶层 input），
    // 故 output clk 仍是 Data 边界，由加载校验按保留名拒收（需求 §7.7 规则三，T2-07 接入）。
    assert_boundary(&p, p.root, "clk", NodeKind::Output, PortKind::Data);
    assert!(p.stimulus.clock.is_empty());
    let bad: Vec<String> = validate::check_all(&p)
        .into_iter()
        .filter(|d| d.severity == Severity::Error)
        .map(|d| d.message)
        .collect();
    assert_eq!(bad.len(), 1, "{bad:?}");
    assert!(bad[0].contains("uses a reserved name"), "{}", bad[0]);
}

#[test]
fn the_recognized_primary_clock_reaches_the_lowered_netlist() {
    let p = elaborate_ok("V3_counter4.v");
    let flat = verilite_core::lower_to_flat(&p, p.root).expect("V3 应可降级");
    assert!(flat.has_primary_clock(), "V3 降级后应有主时钟");
    assert_eq!(
        flat.stimulus[&InstancePath::root("clk")],
        NodeStimulus::Clock {
            period_cycles: 1,
            primary: true,
            running: true
        }
    );
}

// ---------- 子图边界 PortKind 推断（T2-05） ----------

#[test]
fn submodule_reset_port_is_inferred_from_the_if_condition() {
    let p = inline(
        "module leaf(input clk, input rst, input d, output reg q);\n\
         \x20 always @(posedge clk) if (rst) q <= 1'b0; else q <= d;\nendmodule\n\
         module top(input clk, input rst, input d, output q);\n\
         \x20 leaf u (.clk(clk), .rst(rst), .d(d), .q(q));\nendmodule\n",
    );
    let leaf = graph_named(&p, "leaf");
    assert_boundary(&p, leaf, "clk", NodeKind::Input, PortKind::Clock);
    assert_boundary(&p, leaf, "rst", NodeKind::Input, PortKind::Reset);
    assert_boundary(&p, leaf, "d", NodeKind::Input, PortKind::Data);
    // q 由 Dff 驱动，不是边界 Input 纯直通 ⇒ 仍是 Data。
    assert_boundary(&p, leaf, "q", NodeKind::Output, PortKind::Data);
    let u = node_named(&p, p.root, "u");
    assert_eq!(port_kind(&p, p.root, u, 0), PortKind::Clock);
    assert_eq!(port_kind(&p, p.root, u, 1), PortKind::Reset);
    assert_eq!(port_kind(&p, p.root, u, 2), PortKind::Data);
    assert_eq!(port_kind(&p, p.root, u, 3), PortKind::Data);
    let q = node_named(&p, leaf, "q_q");
    let (_, reset, _, _, rv) = dff_params(&p, leaf, q);
    assert_eq!(reset, ResetKind::Sync);
    assert_eq!(rv, Some(zeros(1)));
    assert_fully_sound(&p);
}

#[test]
fn output_boundary_takes_the_kind_of_its_passthrough_input() {
    let p = inline(
        "module leaf(input clk, input rst, input d, output clk_out, output rst_out, output reg q);\n\
         \x20 assign clk_out = clk;\n\x20 assign rst_out = rst;\n\
         \x20 always @(posedge clk) if (rst) q <= 1'b0; else q <= d;\nendmodule\n\
         module top(input clk, input rst, input d, output c2, output r2, output q);\n\
         \x20 leaf u (.clk(clk), .rst(rst), .d(d), .clk_out(c2), .rst_out(r2), .q(q));\nendmodule\n",
    );
    let leaf = graph_named(&p, "leaf");
    assert_boundary(&p, leaf, "clk_out", NodeKind::Output, PortKind::Clock);
    assert_boundary(&p, leaf, "rst_out", NodeKind::Output, PortKind::Reset);
    let u = node_named(&p, p.root, "u");
    assert_eq!(port_kind(&p, p.root, u, 3), PortKind::Clock);
    assert_eq!(port_kind(&p, p.root, u, 4), PortKind::Reset);
    // root 边界恒 Data：Clock/Reset 接进来属兼容矩阵的「仅观察」，不改 root 侧 kind。
    assert_boundary(&p, p.root, "c2", NodeKind::Output, PortKind::Data);
    assert_boundary(&p, p.root, "r2", NodeKind::Output, PortKind::Data);
    assert_fully_sound(&p);
}

#[test]
fn a_replicated_passthrough_is_not_bit_aligned_and_stays_data() {
    let p = inline(
        "module leaf(input clk, input d, output [1:0] y, output reg q);\n\
         \x20 always @(posedge clk) q <= d;\n\
         \x20 assign y[0] = clk;\n\x20 assign y[1] = clk;\nendmodule\n\
         module top(input clk, input d, output [1:0] y, output q);\n\
         \x20 leaf u (.clk(clk), .d(d), .y(y), .q(q));\nendmodule\n",
    );
    let leaf = graph_named(&p, "leaf");
    assert_boundary(&p, leaf, "clk", NodeKind::Input, PortKind::Clock);
    // y[1] 由 clk 的 bit 0 驱动，位号不对齐 ⇒ 不是纯直通。
    assert_boundary(&p, leaf, "y", NodeKind::Output, PortKind::Data);
    let u = node_named(&p, p.root, "u");
    assert_eq!(port_kind(&p, p.root, u, 2), PortKind::Data);
    // 不做零豁免断言：非对齐位要经 Concat 承接，而运算节点端口恒 Data，Clock→Data 进 Concat
    // 由兼容矩阵拒收（需求 §7.5.2）。这个形状本就不是合法图，这里只钉推断结果。
}

#[test]
fn a_multi_driver_output_is_not_pure_passthrough() {
    let p = inline(
        "module leaf(input clk, input d, output y, output reg q);\n\
         \x20 always @(posedge clk) q <= d;\n\
         \x20 assign y = clk;\n\x20 assign y = d;\nendmodule\n\
         module top(input clk, input d, output y, output q);\n\
         \x20 leaf u (.clk(clk), .d(d), .y(y), .q(q));\nendmodule\n",
    );
    let leaf = graph_named(&p, "leaf");
    assert_boundary(&p, leaf, "clk", NodeKind::Input, PortKind::Clock);
    assert_boundary(&p, leaf, "y", NodeKind::Output, PortKind::Data);
    // 多驱动本身只出 Warning（需求 FR-SIM-13），推断落 Data 不是 Error。
    assert!(validate::check_all(&p)
        .iter()
        .any(|d| d.code == DiagCode::MultiDriver));
    assert_fully_sound(&p);
}

#[test]
fn clock_and_reset_usage_reaches_boundaries_through_forward_assignment_aliases() {
    let p = inline(
        "module leaf(input clk, input rst, input d, output reg q);\n\
         \x20 wire clk_i, rst_i;\n\
         \x20 always @(posedge clk_i) if (rst_i) q <= 1'b0; else q <= d;\n\
         \x20 assign clk_i = clk;\n\x20 assign rst_i = rst;\nendmodule\n\
         module top(input clk, input rst, input d, output q);\n\
         \x20 leaf u (.clk(clk), .rst(rst), .d(d), .q(q));\nendmodule\n",
    );
    let leaf = graph_named(&p, "leaf");
    assert_boundary(&p, leaf, "clk", NodeKind::Input, PortKind::Clock);
    assert_boundary(&p, leaf, "rst", NodeKind::Input, PortKind::Reset);
    assert_boundary(&p, leaf, "d", NodeKind::Input, PortKind::Data);
    let u = node_named(&p, p.root, "u");
    assert_eq!(port_kind(&p, p.root, u, 0), PortKind::Clock);
    assert_eq!(port_kind(&p, p.root, u, 1), PortKind::Reset);
    assert_fully_sound(&p);
}

#[test]
fn conflicting_clock_and_reset_usage_is_param_invalid() {
    let d = inline_err(
        "module leaf(input clk, input p, input d, output reg q, output reg r);\n\
         \x20 always @(posedge p) r <= d;\n\
         \x20 always @(posedge clk) if (p) q <= 1'b0; else q <= d;\nendmodule\n\
         module top(input clk, input p, input d, output q, output r);\n\
         \x20 leaf u (.clk(clk), .p(p), .d(d), .q(q), .r(r));\nendmodule\n",
    );
    assert_eq!(d.code, DiagCode::ParamInvalid);
    assert!(
        d.message.contains("无法唯一推断 PortKind")
            && d.message.contains("§4.6.11")
            && d.message.contains("FR-VF-11"),
        "应点名推断义务与出处：{}",
        d.message
    );
    assert!(
        d.message.contains("leaf") && d.message.contains("`p`"),
        "{}",
        d.message
    );
    // 识别提示：两条竞争证据各自回显用法与源码位置，而不是只说「推断失败」。
    assert!(d.message.contains("敏感列表 ⇒ Clock"), "{}", d.message);
    assert!(d.message.contains("复位条件 ⇒ Reset"), "{}", d.message);
    assert_eq!(d.message.matches("inline.v:2:").count(), 1, "{}", d.message);
    assert_eq!(d.message.matches("inline.v:3:").count(), 1, "{}", d.message);
    let loc = d.source.expect("诊断须带源码定位");
    assert_eq!(loc.file, "inline.v");
    assert_eq!(loc.line, 1);
}

#[test]
fn the_same_kind_used_twice_is_not_a_conflict() {
    let p = inline(
        "module leaf(input clk, input d, output reg q, output reg r);\n\
         \x20 always @(posedge clk) q <= d;\n\x20 always @(posedge clk) r <= d;\nendmodule\n\
         module top(input clk, input d, output q, output r);\n\
         \x20 leaf u (.clk(clk), .d(d), .q(q), .r(r));\nendmodule\n",
    );
    let leaf = graph_named(&p, "leaf");
    assert_boundary(&p, leaf, "clk", NodeKind::Input, PortKind::Clock);
    assert_fully_sound(&p);
}

#[test]
fn a_root_feeder_without_a_reserved_name_cannot_drive_an_inferred_clock() {
    let p = inline(
        "module leaf(input clk, input d, output reg q);\n\
         \x20 always @(posedge clk) q <= d;\nendmodule\n\
         module top(input c, input d, output q);\n\
         \x20 leaf u (.clk(c), .d(d), .q(q));\nendmodule\n",
    );
    let leaf = graph_named(&p, "leaf");
    // root 边界恒 Data 且不参与推断，故 `c` 不是时钟；子图 clk 仍按用法推断为 Clock。
    assert_boundary(&p, p.root, "c", NodeKind::Input, PortKind::Data);
    assert_boundary(&p, leaf, "clk", NodeKind::Input, PortKind::Clock);
    let u = node_named(&p, p.root, "u");
    assert_eq!(port_kind(&p, p.root, u, 0), PortKind::Clock);
    // 展开期不重复拒收：Data→Clock 由兼容矩阵在 validate 侧判 Error（需求 §7.5.2）。
    let bad: Vec<String> = validate::check_all(&p)
        .into_iter()
        .filter(|d| d.severity == Severity::Error)
        .map(|d| d.message)
        .collect();
    assert_eq!(bad.len(), 1, "{bad:?}");
    assert!(bad[0].contains("connects Data to Clock"), "{}", bad[0]);
}

#[test]
fn enable_shape_in_a_submodule_is_still_unsupported() {
    // FR-VF-11 的 Enable 分支（`if (p) q <= d;`）在 P0 导入侧不可达：需求 §4.6.10 把 enable
    // 导入排 P1，该形状在 always 映射处先出 UnsupportedSyntax，故子图里推不出 Enable 边界。
    let d = inline_err(
        "module leaf(input clk, input en, input d, output reg q);\n\
         \x20 always @(posedge clk) if (en) q <= d;\nendmodule\n\
         module top(input clk, input en, input d, output q);\n\
         \x20 leaf u (.clk(clk), .en(en), .d(d), .q(q));\nendmodule\n",
    );
    assert_eq!(d.code, DiagCode::UnsupportedSyntax);
    assert!(d.message.contains("使能形状"), "{}", d.message);
    assert!(d.message.contains("§4.6.10"), "{}", d.message);
}

#[test]
fn inferred_clock_boundaries_reach_the_lowered_netlist() {
    let p = elaborate_ok("V5_two_level.v");
    let flat = verilite_core::lower_to_flat(&p, p.root).expect("V5 应可降级");
    // 推断出的 Clock 边界已连上父图时钟 ⇒ 不触发 FR-SIM-12 的未连接警告。
    assert!(verilite_core::clock_boundary_warnings(&flat).is_empty());

    let unconnected = inline(
        "module leaf(input clk, input d, output reg q);\n\
         \x20 always @(posedge clk) q <= d;\nendmodule\n\
         module top(input clk, input d, output q);\n\
         \x20 leaf u (.clk(), .d(d), .q(q));\nendmodule\n",
    );
    assert_fully_sound(&unconnected);
    let flat = verilite_core::lower_to_flat(&unconnected, unconnected.root).expect("应可降级");
    let warns = verilite_core::clock_boundary_warnings(&flat);
    assert_eq!(warns.len(), 1, "{warns:?}");
    assert_eq!(warns[0].code, DiagCode::ClockBoundaryUnconnected);
}

// ---------- 宽度适配与 Resize 插入（T2-06） ----------

#[test]
fn a_wider_source_is_truncated_to_the_target() {
    let p = inline(
        "module top(input [7:0] a, output [3:0] y);\n  assign y[3:0] = a[7:0];\nendmodule\n",
    );
    let root = p.root;
    let rz = resizes(&p, root);
    assert_eq!(rz.len(), 1);
    assert_eq!(resize_params(&p, root, rz[0]), (4, ResizeMode::Truncate));
    assert_ports(
        &p,
        root,
        rz[0],
        &[
            ("Resize.in0", Direction::In, 8),
            ("Resize.out", Direction::Out, 4),
        ],
    );
    assert_fully_sound(&p);
}

#[test]
fn lhs_width_back_propagates_into_both_add_operands() {
    // FR-VF-10 的进位判据形状：8 位 + 8 位落到 9 位目标，两个操作数各补一个 ZeroExtend。
    let p = inline(
        "module top(input [7:0] a, b, output [8:0] c);\n\
         \x20 assign c[8:0] = a[7:0] + b[7:0];\nendmodule\n",
    );
    let root = p.root;
    let rz = resizes(&p, root);
    assert_eq!(rz.len(), 2, "两个操作数各一个 Resize");
    for id in &rz {
        assert_eq!(resize_params(&p, root, *id), (9, ResizeMode::ZeroExtend));
        assert_ports(
            &p,
            root,
            *id,
            &[
                ("Resize.in0", Direction::In, 8),
                ("Resize.out", Direction::Out, 9),
            ],
        );
    }
    let add = node_named(&p, root, "Add");
    assert_ports(
        &p,
        root,
        add,
        &[
            ("Add.in0", Direction::In, 9),
            ("Add.in1", Direction::In, 9),
            ("Add.out", Direction::Out, 9),
        ],
    );
    assert_eq!(wires_into(&p, root, add, 0), vec![(rz[0], 1, 9)]);
    assert_eq!(wires_into(&p, root, add, 1), vec![(rz[1], 1, 9)]);
    let c = node_named(&p, root, "c");
    assert_eq!(wires_into(&p, root, c, 0), vec![(add, 2, 9)]);
    assert_fully_sound(&p);
}

#[test]
fn nested_expressions_resize_at_every_level() {
    let p = inline(
        "module top(input [3:0] a, b, input [7:0] c, output [8:0] y);\n\
         \x20 assign y[8:0] = (a[3:0] + b[3:0]) + c[7:0];\nendmodule\n",
    );
    let root = p.root;
    let rz = resizes(&p, root);
    assert_eq!(rz.len(), 3, "内层两个 4→9、外层一个 8→9");
    assert_eq!(resize_params(&p, root, rz[0]), (9, ResizeMode::ZeroExtend));
    assert_eq!(resize_params(&p, root, rz[1]), (9, ResizeMode::ZeroExtend));
    assert_eq!(resize_params(&p, root, rz[2]), (9, ResizeMode::ZeroExtend));
    assert_eq!(count_kind(&p, root, |k| matches!(k, NodeKind::Add)), 2);
    assert_fully_sound(&p);
}

#[test]
fn a_sized_literal_narrower_than_the_target_is_zero_extended() {
    let p = inline("module top(output [7:0] y);\n  assign y[7:0] = 4'b0001;\nendmodule\n");
    let root = p.root;
    let rz = resizes(&p, root);
    assert_eq!(rz.len(), 1);
    assert_eq!(resize_params(&p, root, rz[0]), (8, ResizeMode::ZeroExtend));
    let konst = node_named(&p, root, "Const");
    assert_ports(&p, root, konst, &[("Const.out", Direction::Out, 4)]);
    assert_eq!(wires_into(&p, root, rz[0], 0), vec![(konst, 0, 4)]);
    assert_fully_sound(&p);
}

#[test]
fn an_unsized_literal_never_needs_a_resize() {
    let p = inline("module top(output [7:0] y);\n  assign y[7:0] = 1;\nendmodule\n");
    let root = p.root;
    assert!(resizes(&p, root).is_empty(), "无位宽字面量取上下文位宽");
    let konst = node_named(&p, root, "Const");
    assert_ports(&p, root, konst, &[("Const.out", Direction::Out, 8)]);
    assert_fully_sound(&p);
}

#[test]
fn a_part_select_source_is_sliced_before_it_is_resized() {
    let p = inline(
        "module top(input [7:0] a, output [7:0] y);\n  assign y[7:0] = a[3:0];\nendmodule\n",
    );
    let root = p.root;
    let rz = resizes(&p, root);
    assert_eq!(rz.len(), 1);
    assert_eq!(resize_params(&p, root, rz[0]), (8, ResizeMode::ZeroExtend));
    let slice = node_named(&p, root, "Slice");
    assert_ports(
        &p,
        root,
        slice,
        &[
            ("Slice.in0", Direction::In, 8),
            ("Slice.out", Direction::Out, 4),
        ],
    );
    assert_eq!(
        wires_into(&p, root, rz[0], 0),
        vec![(slice, 1, 4)],
        "Resize 的源是位选视图，故先 Slice 再 Resize"
    );
    assert_fully_sound(&p);
}

#[test]
fn a_dff_operand_is_adapted_to_the_register_width() {
    let p = inline(
        "module top(input clk, input [3:0] a, output reg [7:0] q);\n\
         \x20 always @(posedge clk) q <= a[3:0];\nendmodule\n",
    );
    let root = p.root;
    let rz = resizes(&p, root);
    assert_eq!(rz.len(), 1);
    assert_eq!(resize_params(&p, root, rz[0]), (8, ResizeMode::ZeroExtend));
    let dff = node_named(&p, root, "q_q");
    assert_eq!(wires_into(&p, root, dff, 0), vec![(rz[0], 1, 8)]);
    assert_fully_sound(&p);
}

// ---------- 层次与实例路径 ----------

#[test]
fn three_level_hierarchy_yields_multi_segment_instance_paths() {
    let p = inline(
        "module leaf(input d, output q);\n  assign q = d;\nendmodule\n\
         module mid(input d, output q);\n  leaf u_leaf (.d(d), .q(q));\nendmodule\n\
         module top(input d, output q);\n  mid u_mid (.d(d), .q(q));\nendmodule\n",
    );
    assert_eq!(p.graphs.len(), 3);
    let mid = graph_named(&p, "mid");
    let leaf = graph_named(&p, "leaf");
    assert_eq!(
        instance_paths(&p),
        vec![
            (InstancePath(vec!["u_mid".to_owned()]), mid),
            (
                InstancePath(vec!["u_mid".to_owned(), "u_leaf".to_owned()]),
                leaf
            ),
        ]
    );
    assert_fully_sound(&p);
}

#[test]
fn instance_paths_are_prefixes_of_the_lowered_leaf_paths() {
    let p = elaborate_ok("V5_two_level.v");
    let flat = verilite_core::lower_to_flat(&p, p.root).expect("V5 应可降级");
    let leaves: Vec<Vec<String>> = flat.instance_paths.values().map(|p| p.0.clone()).collect();
    for (path, _) in instance_paths(&p) {
        assert!(
            leaves
                .iter()
                .any(|leaf| leaf.len() > path.0.len() && leaf[..path.0.len()] == path.0[..]),
            "实例路径 {path} 应是降级后某个叶子路径的前缀"
        );
    }
}

// ---------- 参数特化 ----------

#[test]
fn equal_parameter_environments_share_one_subgraph() {
    let p = inline(
        "module blk #(parameter W = 2)(input [W-1:0] a, output [W-1:0] y);\n\
         \x20 assign y = ~a;\nendmodule\n\
         module top(input [1:0] d, output [1:0] q0, q1);\n\
         \x20 blk u0 (.a(d), .y(q0));\n\
         \x20 blk #(.W(2)) u1 (.a(d), .y(q1));\nendmodule\n",
    );
    assert_eq!(p.graphs.len(), 2);
    let blk = graph_named(&p, "blk");
    let root = p.root;
    for name in ["u0", "u1"] {
        let n = node_named(&p, root, name);
        assert!(matches!(
            p.graphs[&root].nodes[&n].kind,
            NodeKind::Submodule(r) if r.graph == blk
        ));
    }
    assert_fully_sound(&p);
}

#[test]
fn different_parameter_environments_get_distinct_named_graphs() {
    let p = inline(
        "module blk #(parameter W = 1)(input [W-1:0] a, output [W-1:0] y);\n\
         \x20 assign y = ~a;\nendmodule\n\
         module top(input [3:0] d, output [1:0] q0, output [3:0] q1);\n\
         \x20 blk #(.W(2)) u0 (.a(d[1:0]), .y(q0));\n\
         \x20 blk #(.W(4)) u1 (.a(d), .y(q1));\nendmodule\n",
    );
    assert_eq!(p.graphs.len(), 3);
    let small = graph_named(&p, "blk#W=2");
    let big = graph_named(&p, "blk#W=4");
    assert_ne!(small, big);
    let root = p.root;
    let u0 = node_named(&p, root, "u0");
    let u1 = node_named(&p, root, "u1");
    assert_ports(
        &p,
        root,
        u0,
        &[("a", Direction::In, 2), ("y", Direction::Out, 2)],
    );
    assert_ports(
        &p,
        root,
        u1,
        &[("a", Direction::In, 4), ("y", Direction::Out, 4)],
    );
    assert!(matches!(p.graphs[&root].nodes[&u0].kind, NodeKind::Submodule(r) if r.graph == small));
    assert!(matches!(p.graphs[&root].nodes[&u1].kind, NodeKind::Submodule(r) if r.graph == big));
    // 图名唯一是 check_project 的 Error 项，特化命名必须避开它。
    assert_fully_sound(&p);
}

#[test]
fn derived_parameter_uses_the_overridden_value() {
    let p = inline(
        "module blk #(parameter W = 2, parameter N = W * 2)\n\
         \x20 (input [N-1:0] a, output [N-1:0] y);\n\
         \x20 assign y = a;\nendmodule\n\
         module top(input [7:0] d, output [7:0] q);\n\
         \x20 blk #(.W(4)) u (.a(d), .y(q));\nendmodule\n",
    );
    let blk = graph_named(&p, "blk#W=4");
    let a = node_named(&p, blk, "a");
    let y = node_named(&p, blk, "y");
    assert_ports(&p, blk, a, &[("Input.out", Direction::Out, 8)]);
    assert_ports(&p, blk, y, &[("Output.in0", Direction::In, 8)]);
    assert_fully_sound(&p);
}

#[test]
fn positional_parameter_override_follows_declaration_order() {
    let p = inline(
        "module blk #(parameter W = 2, parameter K = 1)(input [W-1:0] a, output [W-1:0] y);\n\
         \x20 assign y = a ^ K;\nendmodule\n\
         module top(input [2:0] d, output [2:0] q);\n\
         \x20 blk #(3) u (.a(d), .y(q));\nendmodule\n",
    );
    let blk = graph_named(&p, "blk#W=3");
    let a = node_named(&p, blk, "a");
    assert_ports(&p, blk, a, &[("Input.out", Direction::Out, 3)]);
    assert_fully_sound(&p);
}

// ---------- 数据路径映射 ----------

#[test]
fn buf_is_a_zero_node_alias() {
    let p = inline(
        "module top(input a, output y);\n  wire t;\n  buf (t, a);\n  buf (y, t);\nendmodule\n",
    );
    let root = p.root;
    assert_eq!(p.graphs[&root].nodes.len(), 2);
    assert_eq!(p.graphs[&root].wires.len(), 1);
    let a = node_named(&p, root, "a");
    let y = node_named(&p, root, "y");
    assert_eq!(wires_into(&p, root, y, 0), vec![(a, 0, 1)]);
    assert_fully_sound(&p);
}

#[test]
fn forward_reference_is_resolved_by_the_second_pass() {
    let p =
        inline("module top(input a, output y);\n  assign y = a & t;\n  assign t = a;\nendmodule\n");
    let root = p.root;
    // t 未声明 ⇒ 隐式 1 位 wire；读在写之前也须连上。
    assert_eq!(p.graphs[&root].nodes.len(), 3);
    assert_eq!(p.graphs[&root].wires.len(), 3);
    let a = node_named(&p, root, "a");
    let and = node_named(&p, root, "And");
    assert_eq!(wires_into(&p, root, and, 0), vec![(a, 0, 1)]);
    assert_eq!(wires_into(&p, root, and, 1), vec![(a, 0, 1)]);
    assert_fully_sound(&p);
}

#[test]
fn multi_driver_is_kept_as_two_wires_and_only_warns() {
    let p =
        inline("module top(input a, b, output y);\n  assign y = a;\n  assign y = b;\nendmodule\n");
    let root = p.root;
    let y = node_named(&p, root, "y");
    let a = node_named(&p, root, "a");
    let b = node_named(&p, root, "b");
    assert_eq!(
        wires_into(&p, root, y, 0),
        vec![(a, 0, 1), (b, 0, 1)],
        "多驱动不得被静默丢弃"
    );
    let diags = validate::check_all(&p);
    assert!(
        diags
            .iter()
            .any(|d| d.code == DiagCode::MultiDriver && d.severity == Severity::Warning),
        "多驱动应由 validate 出 Warning：{}",
        render(&diags)
    );
    assert_fully_sound(&p);
}

#[test]
fn ternary_maps_to_mux_with_yes_on_in1() {
    let p = inline("module top(input s, a, b, output y);\n  assign y = s ? a : b;\nendmodule\n");
    let root = p.root;
    let mux = node_named(&p, root, "Mux");
    assert_ports(
        &p,
        root,
        mux,
        &[
            ("Mux.in0", Direction::In, 1),
            ("Mux.in1", Direction::In, 1),
            ("Mux.sel", Direction::In, 1),
            ("Mux.out", Direction::Out, 1),
        ],
    );
    let s = node_named(&p, root, "s");
    let a = node_named(&p, root, "a");
    let b = node_named(&p, root, "b");
    // Mux 语义 `sel ? in1 : in0`：no 接 in0、yes 接 in1。
    assert_eq!(wires_into(&p, root, mux, 0), vec![(b, 0, 1)]);
    assert_eq!(wires_into(&p, root, mux, 1), vec![(a, 0, 1)]);
    assert_eq!(wires_into(&p, root, mux, 2), vec![(s, 0, 1)]);
    assert_fully_sound(&p);
}

#[test]
fn comparison_output_is_one_bit_while_inputs_keep_operand_width() {
    let p = inline("module top(input [3:0] a, b, output y);\n  assign y = a == b;\nendmodule\n");
    let root = p.root;
    let eq = node_named(&p, root, "Eq");
    assert_ports(
        &p,
        root,
        eq,
        &[
            ("Eq.in0", Direction::In, 4),
            ("Eq.in1", Direction::In, 4),
            ("Eq.out", Direction::Out, 1),
        ],
    );
    let y = node_named(&p, root, "y");
    assert_eq!(wires_into(&p, root, y, 0), vec![(eq, 2, 1)]);
    assert_fully_sound(&p);
}

#[test]
fn unsized_literal_takes_the_context_width() {
    let p = inline("module top(input [3:0] a, output [3:0] y);\n  assign y = a + 1;\nendmodule\n");
    let root = p.root;
    let add = node_named(&p, root, "Add");
    assert_ports(
        &p,
        root,
        add,
        &[
            ("Add.in0", Direction::In, 4),
            ("Add.in1", Direction::In, 4),
            ("Add.out", Direction::Out, 4),
        ],
    );
    let konst = node_named(&p, root, "Const");
    assert!(matches!(
        &p.graphs[&root].nodes[&konst].params,
        PrimitiveParams::Const(v) if v.width == 4
    ));
    assert_fully_sound(&p);
}

#[test]
fn part_select_becomes_a_slice_with_the_real_source_width() {
    let p = inline("module top(input [7:0] a, output [2:0] y);\n  assign y = a[5:3];\nendmodule\n");
    let root = p.root;
    let slice = node_named(&p, root, "Slice");
    assert!(matches!(
        &p.graphs[&root].nodes[&slice].params,
        PrimitiveParams::Slice { msb: 5, lsb: 3 }
    ));
    assert_ports(
        &p,
        root,
        slice,
        &[
            ("Slice.in0", Direction::In, 8),
            ("Slice.out", Direction::Out, 3),
        ],
    );
    let a = node_named(&p, root, "a");
    let y = node_named(&p, root, "y");
    assert_eq!(wires_into(&p, root, slice, 0), vec![(a, 0, 8)]);
    assert_eq!(wires_into(&p, root, y, 0), vec![(slice, 1, 3)]);
    assert_fully_sound(&p);
}

#[test]
fn concat_lvalue_splits_the_source_across_targets() {
    let p = inline("module top(input [1:0] d, output a, b);\n  assign {a, b} = d;\nendmodule\n");
    let root = p.root;
    let a = node_named(&p, root, "a");
    let b = node_named(&p, root, "b");
    let d = node_named(&p, root, "d");
    // 拼接左值 {a, b}：a 取最高位 d[1]、b 取 d[0]，各经一个 Slice。
    assert_eq!(p.graphs[&root].nodes.len(), 5);
    let slices: Vec<NodeId> = p.graphs[&root]
        .nodes
        .iter()
        .filter(|(_, n)| matches!(n.kind, NodeKind::Slice))
        .map(|(id, _)| *id)
        .collect();
    assert_eq!(slices.len(), 2);
    assert_eq!(wires_into(&p, root, a, 0).len(), 1);
    assert_eq!(wires_into(&p, root, b, 0).len(), 1);
    for s in slices {
        assert_eq!(wires_into(&p, root, s, 0), vec![(d, 0, 2)]);
    }
    assert_fully_sound(&p);
}

#[test]
fn reset_value_differing_from_init_is_kept() {
    let p = inline(
        "module top(input clk, rst, input [3:0] d, output reg [3:0] q = 4'b0000);\n\
         \x20 always @(posedge clk)\n    if (rst) q <= 4'b1010; else q <= d;\nendmodule\n",
    );
    let root = p.root;
    let q = node_named(&p, root, "q_q");
    let (_, reset, _, init, rv) = dff_params(&p, root, q);
    assert_eq!(reset, ResetKind::Sync);
    assert_eq!(init, zeros(4));
    assert_eq!(
        rv,
        Some(LogicVec::from_slice(&[
            Logic4::Zero,
            Logic4::One,
            Logic4::Zero,
            Logic4::One
        ]))
    );
    let rst = node_named(&p, root, "rst");
    assert_eq!(wires_into(&p, root, q, 2), vec![(rst, 0, 1)]);
    assert_fully_sound(&p);
}

#[test]
fn negedge_always_keeps_its_edge() {
    let p = inline(
        "module top(input clk, d, output reg q);\n  always @(negedge clk) q <= d;\nendmodule\n",
    );
    let root = p.root;
    let q = node_named(&p, root, "q_q");
    let (edge, reset, _, init, _) = dff_params(&p, root, q);
    assert_eq!(edge, Edge::Negedge);
    assert_eq!(reset, ResetKind::None);
    assert_eq!(init, LogicVec::filled(1, Logic4::X));
    assert_fully_sound(&p);
}

// ---------- 拒收与定位 ----------

#[test]
fn undriven_net_read_is_param_invalid() {
    let d =
        inline_err("module top(input a, output y);\n  wire t;\n  assign y = a & t;\nendmodule\n");
    assert_eq!(d.code, DiagCode::ParamInvalid);
    assert!(d.message.contains("无驱动却被读取"), "{}", d.message);
}

#[test]
fn bit_select_out_of_range_is_param_invalid() {
    let d = inline_err("module top(input [1:0] a, output y);\n  assign y = a[2];\nendmodule\n");
    assert_eq!(d.code, DiagCode::ParamInvalid);
    assert!(d.message.contains("位选越界"), "{}", d.message);
}

#[test]
fn gate_fan_in_other_than_two_is_unsupported() {
    let d = inline_err("module top(input a, b, c, output y);\n  and (y, a, b, c);\nendmodule\n");
    assert_eq!(d.code, DiagCode::UnsupportedSyntax);
    assert!(d.message.contains("只支持 2 个输入"), "{}", d.message);

    let d = inline_err("module top(input a, b, output y);\n  not (y, a, b);\nendmodule\n");
    assert_eq!(d.code, DiagCode::UnsupportedSyntax);
    assert!(d.message.contains("只支持 1 个输入"), "{}", d.message);
}

#[test]
fn enable_shape_is_unsupported() {
    let d = inline_err(
        "module top(input clk, en, d, output reg q);\n  always @(posedge clk) if (en) q <= d;\nendmodule\n",
    );
    assert_eq!(d.code, DiagCode::UnsupportedSyntax);
    assert!(d.message.contains("使能形状"), "{}", d.message);
    assert!(d.message.contains("§4.6.10"), "{}", d.message);
}

#[test]
fn non_constant_reset_branch_is_unsupported() {
    let d = inline_err(
        "module top(input clk, rst, d, output reg q);\n\
         \x20 always @(posedge clk) if (rst) q <= d; else q <= ~q;\nendmodule\n",
    );
    assert_eq!(d.code, DiagCode::UnsupportedSyntax);
    assert!(d.message.contains("右值不是常量"), "{}", d.message);
}

#[test]
fn if_else_on_different_signals_is_unsupported() {
    let d = inline_err(
        "module top(input clk, rst, d, output reg a, b);\n\
         \x20 always @(posedge clk) if (rst) a <= 1'b0; else b <= d;\nendmodule\n",
    );
    assert_eq!(d.code, DiagCode::UnsupportedSyntax);
    assert!(d.message.contains("不同信号"), "{}", d.message);
}

#[test]
fn instantiation_cycle_below_the_root_is_rejected() {
    let d = inline_err(
        "module top(input d, output q);\n  a u (.d(d), .q(q));\nendmodule\n\
         module a(input d, output q);\n  b u (.d(d), .q(q));\nendmodule\n\
         module b(input d, output q);\n  a u (.d(d), .q(q));\nendmodule\n",
    );
    assert_eq!(d.code, DiagCode::Other);
    assert!(d.message.contains("模块实例化出现环"), "{}", d.message);
    assert!(d.message.contains("a → b → a"), "{}", d.message);
}

#[test]
fn all_modules_instantiated_means_no_root() {
    let d = inline_err(
        "module a(input d, output q);\n  b u (.d(d), .q(q));\nendmodule\n\
         module b(input d, output q);\n  a u (.d(d), .q(q));\nendmodule\n",
    );
    assert_eq!(d.code, DiagCode::Other);
    assert!(d.message.contains("找不到顶层"), "{}", d.message);
}

#[test]
fn multiple_top_modules_are_rejected() {
    let d = inline_err(
        "module t1(input a, output y);\n  assign y = a;\nendmodule\n\
         module t2(input a, output y);\n  assign y = ~a;\nendmodule\n",
    );
    assert_eq!(d.code, DiagCode::Other);
    assert!(
        d.message.contains("多个未被实例化的顶层模块"),
        "{}",
        d.message
    );
    assert!(d.message.contains("t1、t2"), "{}", d.message);
}

#[test]
fn unknown_module_is_rejected() {
    let d = inline_err("module top(input d, output q);\n  nope u (.d(d), .q(q));\nendmodule\n");
    assert_eq!(d.code, DiagCode::Other);
    assert!(d.message.contains("未定义的模块 `nope`"), "{}", d.message);
}

#[test]
fn duplicate_module_definition_is_rejected() {
    let d = inline_err(
        "module m(input a, output y);\n  assign y = a;\nendmodule\n\
         module m(input a, output y);\n  assign y = ~a;\nendmodule\n",
    );
    assert_eq!(d.code, DiagCode::Other);
    assert!(d.message.contains("重复定义"), "{}", d.message);
}

#[test]
fn unknown_submodule_port_is_rejected() {
    let d = inline_err(
        "module blk(input a, output y);\n  assign y = a;\nendmodule\n\
         module top(input d, output q);\n  blk u (.a(d), .z(q));\nendmodule\n",
    );
    assert_eq!(d.code, DiagCode::ParamInvalid);
    assert!(d.message.contains("没有端口 `z`"), "{}", d.message);
}

#[test]
fn instance_input_port_adapts_a_narrower_signal_by_zero_extension() {
    let p = inline(
        "module blk(input [1:0] a, output [1:0] y);\n  assign y = a;\nendmodule\n\
         module top(input d, output [1:0] q);\n  blk u (.a(d), .y(q));\nendmodule\n",
    );
    let root = p.root;
    let rz = resizes(&p, root);
    assert_eq!(rz.len(), 1);
    assert_eq!(resize_params(&p, root, rz[0]), (2, ResizeMode::ZeroExtend));
    assert_ports(
        &p,
        root,
        rz[0],
        &[
            ("Resize.in0", Direction::In, 1),
            ("Resize.out", Direction::Out, 2),
        ],
    );
    let u = node_named(&p, root, "u");
    assert_eq!(wires_into(&p, root, u, 0), vec![(rz[0], 1, 2)]);
    assert_fully_sound(&p);
}

#[test]
fn instance_output_port_width_mismatch_is_still_rejected() {
    // 适配只作用于表达式源；输出端口接的是赋值目标，两侧位宽都由声明定死（需求 §4.6.4）。
    let d = inline_err(
        "module blk(input d, output [1:0] y);\n  assign y = {d, d};\nendmodule\n\
         module top(input d, output q);\n  blk u (.d(d), .y(q));\nendmodule\n",
    );
    assert_eq!(d.code, DiagCode::WidthMismatch);
    assert!(d.message.contains("输出侧不做宽度适配"), "{}", d.message);
}

#[test]
fn non_ansi_port_without_direction_decl_is_rejected() {
    let d = inline_err("module top(a, y);\n  input a;\n  assign y = a;\nendmodule\n");
    assert_eq!(d.code, DiagCode::ParamInvalid);
    assert!(d.message.contains("缺方向声明"), "{}", d.message);
}

#[test]
fn port_and_body_decl_widths_must_agree() {
    let d = inline_err(
        "module top(clk, d, q);\n  input clk;\n  input d;\n  output [3:0] q;\n\
         \x20 reg [7:0] q;\n  always @(posedge clk) q <= d;\nendmodule\n",
    );
    assert_eq!(d.code, DiagCode::WidthMismatch);
    assert!(d.message.contains("端口位宽 4"), "{}", d.message);
    assert!(d.message.contains("reg 声明位宽 8"), "{}", d.message);
}

#[test]
fn every_diagnostic_carries_file_line_and_column() {
    // 五个 V 夹具自 T2-06 起全部展开通过，定位判据改用内联拒收形状。
    let d = inline_err("module top(a, y);\n  input a;\n  assign y = a;\nendmodule\n");
    let loc = d.source.expect("须带定位");
    assert_eq!(loc.file, "inline.v");
    assert!(d
        .message
        .contains(&format!("{}:{}:{}", loc.file, loc.line, loc.column)));
    assert_eq!(d.severity, Severity::Error);
}
