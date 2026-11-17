//! T2-03 判据（任务文档 §8.1）：两层嵌套样例展开通过、实例路径可查询。
//!
//! 夹具是唯一来源：`verilite-tests/fixtures/verilog/`，与 T2-02 的解析判据同一批文件。
//! 夹具覆盖不到的口径（参数特化、别名、多驱动、环与多顶层、拒收形状）用内联源码补，
//! 内联源码只写形状，不重复夹具已覆盖的组合。

use verilite_core::{
    validate, DiagCode, Diagnostic, Direction, Edge, GraphId, InstancePath, Logic4, LogicVec,
    NodeId, NodeKind, PrimitiveParams, Project, ResetKind, Severity,
};
use verilite_frontend::elaborate::{elaborate, instance_paths};
use verilite_frontend::parse::parse;
use verilite_frontend::span::Source;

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

fn elaborate_err(name: &str) -> Diagnostic {
    err(&fixture(name))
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

/// 结构不变量：除 T2-04 / T2-05 明确尚未做的两类外不得有 Error。
///
/// 豁免一「root 边界用了保留名」：root 端口名识别与改名属 T2-04，本阶段沿用源码名。
/// 豁免二「Data 连到 Clock / Reset / Enable」：边界 PortKind 推断属 T2-05，本阶段所有边界
/// 一律 Data，而 `Dff.clk` / `Dff.rst` 按端口形状表恒为 Clock / Reset kind。
/// 其余不变量（连线位宽与方向、子模块端口与子图边界一致、图名唯一、DFF 参数归一化、
/// id 水位）在本阶段就必须成立。
fn assert_sound(p: &Project) {
    let deferred = [
        "uses a reserved name",
        "connects Data to Clock",
        "connects Data to Reset",
        "connects Data to Enable",
    ];
    let bad: Vec<String> = validate::check_all(p)
        .into_iter()
        .filter(|d| d.severity == Severity::Error)
        .filter(|d| !deferred.iter().any(|s| d.message.contains(s)))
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

    // V1 的 root 端口名都不是保留名，故本例连「保留名」这条豁免都不需要。
    let errors: Vec<String> = validate::check_all(&p)
        .into_iter()
        .filter(|d| d.severity == Severity::Error)
        .map(|d| d.message)
        .collect();
    assert!(
        errors.is_empty(),
        "V1 应完全通过 check_all：{}",
        errors.join(" / ")
    );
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
    assert_sound(&p);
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
    assert_sound(&p);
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
    assert_sound(&p);
}

#[test]
fn v2_width_mismatch_points_at_the_resize_marker() {
    let d = elaborate_err("V2_ripple_adder.v");
    assert_eq!(d.code, DiagCode::WidthMismatch);
    assert!(
        d.message.contains("源 4 位、目标 8 位"),
        "应指出真实位宽差：{}",
        d.message
    );
    assert!(
        d.message.contains("Resize") && d.message.contains("T2-06"),
        "应把 Resize 插入指给归属任务：{}",
        d.message
    );
    let loc = d.source.expect("诊断须带源码定位");
    assert_eq!(loc.file, "V2_ripple_adder.v");
    assert_eq!(loc.line, 39);
    assert!(d.message.contains("assign wide[7:0] = sum;"));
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
    assert_sound(&p);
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
    assert_sound(&p);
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
    assert_sound(&p);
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
    assert_sound(&p);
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
    assert_sound(&p);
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
    assert_sound(&p);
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
    assert_sound(&p);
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
    assert_sound(&p);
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
    assert_sound(&p);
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
    assert_sound(&p);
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
    assert_sound(&p);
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
    assert_sound(&p);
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
    assert_sound(&p);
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
    assert_sound(&p);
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
    assert_sound(&p);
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
fn width_mismatch_between_instance_port_and_signal_is_reported() {
    let d = inline_err(
        "module blk(input [1:0] a, output [1:0] y);\n  assign y = a;\nendmodule\n\
         module top(input d, output q);\n  blk u (.a(d), .y(q));\nendmodule\n",
    );
    assert_eq!(d.code, DiagCode::WidthMismatch);
    assert!(d.message.contains("源 1 位、目标 2 位"), "{}", d.message);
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
    let d = elaborate_err("V2_ripple_adder.v");
    let loc = d.source.expect("须带定位");
    assert!(d
        .message
        .contains(&format!("{}:{}:{}", loc.file, loc.line, loc.column)));
    assert_eq!(d.severity, Severity::Error);
}
