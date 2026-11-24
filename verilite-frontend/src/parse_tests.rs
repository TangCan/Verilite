//! T2-02 判据（任务文档 §8.1）：需求 §9.1.2 的 V1 / V2 / V5 样例解析成功，
//! 错误样例给出含文件 / 行 / 列的可读诊断（需求 FR-VF-07）。
//!
//! 夹具是唯一来源：`verilite-tests/fixtures/verilog/`，后续仿真与导出回读测试复用同一批文件。

use crate::ast::{
    AlwaysBody, Ast, Callee, Conn, Dir, Expr, GateKind, Instance, Item, Lhs, Module, NetKind,
    PortList, Sel,
};
use crate::lex::Base;
use crate::parse::parse;
use crate::span::Source;
use verilite_core::{DiagCode, Diagnostic, Severity};

// ---------- 辅助 ----------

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

fn parse_ok(name: &str) -> Ast {
    let source = fixture(name);
    match parse(&source) {
        Ok(ast) => ast,
        Err(diags) => panic!("{name} 解析失败：{}", render(&diags)),
    }
}

/// 解析一段内联源码，断言它失败并交出唯一一条诊断。
fn fail_diag(text: &str) -> Diagnostic {
    let source = Source::new("bad.v", text);
    match parse(&source) {
        Ok(ast) => panic!("本应报错却解析成功（{} 个模块）", ast.modules.len()),
        Err(diags) => {
            assert_eq!(diags.len(), 1, "P0 只报第一条错误");
            let diag = diags.into_iter().next().expect("已断言非空");
            assert_eq!(diag.severity, Severity::Error);
            assert!(
                diag.message.contains("bad.v:"),
                "消息里要带文件与行列定位：{}",
                diag.message
            );
            let loc = diag.source.as_ref().expect("诊断必须带 SourceLoc");
            assert!(
                loc.line >= 1 && loc.column >= 1,
                "定位必须落在具体的行与列：{loc:?}"
            );
            diag
        }
    }
}

fn module_of<'a>(ast: &'a Ast, name: &str) -> &'a Module {
    ast.modules
        .iter()
        .find(|m| m.name.text == name)
        .unwrap_or_else(|| panic!("AST 里没有模块 `{name}`"))
}

fn instances(module: &Module) -> Vec<&Instance> {
    module
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Instance(i) => Some(i),
            _ => None,
        })
        .collect()
}

fn ports(module: &Module) -> Vec<&str> {
    match &module.ports {
        PortList::Ansi(decls) => decls.iter().map(|d| d.name.text.as_str()).collect(),
        PortList::Names(names) => names.iter().map(|i| i.text.as_str()).collect(),
    }
}

fn always_of(module: &Module) -> &crate::ast::Always {
    module
        .items
        .iter()
        .find_map(|item| match item {
            Item::Always(a) => Some(a),
            _ => None,
        })
        .expect("模块里没有 always")
}

// ---------- V1：门级原语 + assign + 表达式子集 ----------

#[test]
fn v1_parses_both_modules_and_keeps_declaration_order() {
    let ast = parse_ok("V1_half_adder.v");
    assert_eq!(ast.file, "V1_half_adder.v");
    let names: Vec<&str> = ast.modules.iter().map(|m| m.name.text.as_str()).collect();
    assert_eq!(names, ["v1_nand_cell", "v1_half_adder"]);
}

#[test]
fn v1_non_ansi_port_list_and_body_direction_decls() {
    let ast = parse_ok("V1_half_adder.v");
    let cell = module_of(&ast, "v1_nand_cell");
    assert!(matches!(cell.ports, PortList::Names(_)));
    assert_eq!(ports(cell), ["a", "b", "ab", "a_or_b"]);
    let dirs: Vec<(String, Dir)> = cell
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Port(p) => Some((p.name.text.clone(), p.dir)),
            _ => None,
        })
        .collect();
    assert_eq!(
        dirs,
        vec![
            ("a".to_owned(), Dir::Input),
            ("b".to_owned(), Dir::Input),
            ("ab".to_owned(), Dir::Output),
            ("a_or_b".to_owned(), Dir::Output),
        ]
    );
}

#[test]
fn v1_gate_primitives_carry_positional_connections_and_names() {
    let ast = parse_ok("V1_half_adder.v");
    let cell = module_of(&ast, "v1_nand_cell");
    let gates = instances(cell);
    assert_eq!(gates.len(), 5);
    let kinds: Vec<GateKind> = gates
        .iter()
        .map(|g| match g.callee {
            Callee::Gate(k) => k,
            Callee::Module(_) => panic!("门级原语被判成模块实例"),
        })
        .collect();
    assert_eq!(
        kinds,
        vec![
            GateKind::Nand,
            GateKind::Not,
            GateKind::Not,
            GateKind::Not,
            GateKind::Nand
        ]
    );
    assert_eq!(gates[0].name.as_ref().unwrap().text, "u_nand_ab");
    assert_eq!(gates[0].conns.len(), 3);
    assert!(matches!(gates[0].conns[0], Conn::Positional(_)));
    assert!(gates[0].params.is_empty());
}

#[test]
fn v1_assign_expression_subset_is_grouped_by_precedence() {
    let ast = parse_ok("V1_half_adder.v");
    let top = module_of(&ast, "v1_half_adder");
    let rhs = match top
        .items
        .iter()
        .find(|i| matches!(i, Item::Assign(_)))
        .expect("v1_half_adder 里没有 assign")
    {
        Item::Assign(a) => &a.rhs,
        other => panic!("应是 assign，实为 {other:?}"),
    };
    // `(a & ~b) | (~a & b)`：最外层是 Bor，两个操作数各是 Band。
    match rhs {
        Expr::Binary { op, lhs, rhs, .. } => {
            use crate::ast::BinOp;
            assert_eq!(*op, BinOp::Bor);
            for side in [&**lhs, &**rhs] {
                match side {
                    Expr::Binary { op, .. } => assert_eq!(*op, BinOp::Band),
                    other => panic!("两侧都应是 Band，实为 {other:?}"),
                }
            }
        }
        other => panic!("最外层应是二元运算，实为 {other:?}"),
    }
}

#[test]
fn v1_module_instantiation_uses_named_connections() {
    let ast = parse_ok("V1_half_adder.v");
    let top = module_of(&ast, "v1_half_adder");
    let inst = &instances(top)[0];
    match &inst.callee {
        Callee::Module(name) => assert_eq!(name.text, "v1_nand_cell"),
        Callee::Gate(_) => panic!("被判成门级原语"),
    }
    let named: Vec<&str> = inst
        .conns
        .iter()
        .map(|c| match c {
            Conn::Named { port, .. } => port.text.as_str(),
            Conn::Positional(_) => panic!("命名连接里混进了位置连接"),
        })
        .collect();
    assert_eq!(named, ["a", "b", "ab", "a_or_b"]);
}

// ---------- V2：层次、位选与隐式宽度扩展 ----------

#[test]
fn v2_parses_three_modules_and_four_full_adders() {
    let ast = parse_ok("V2_ripple_adder.v");
    let names: Vec<&str> = ast.modules.iter().map(|m| m.name.text.as_str()).collect();
    assert_eq!(names, ["v2_full_adder", "v2_ripple4", "v2_width_top"]);
    let ripple = module_of(&ast, "v2_ripple4");
    assert_eq!(instances(ripple).len(), 4);
}

#[test]
fn v2_part_select_on_both_sides_of_assign() {
    let ast = parse_ok("V2_ripple_adder.v");
    let top = module_of(&ast, "v2_width_top");
    let assign = match top.items.last().expect("末条语句应是 assign") {
        Item::Assign(a) => a,
        other => panic!("末条语句应是 assign，实为 {other:?}"),
    };
    match &assign.lhs {
        Lhs::One(value) => {
            assert_eq!(value.base.text, "wide");
            match value.sel.as_ref().expect("位选丢失") {
                Sel::Part { msb, lsb } => {
                    let lit = |e: &Expr| -> (Option<u32>, Base, String) {
                        match e {
                            Expr::Num { lit, .. } => (lit.width, lit.base, lit.digits.clone()),
                            other => panic!("区间端点应是字面量，实为 {other:?}"),
                        }
                    };
                    assert_eq!(lit(msb), (None, Base::Dec, "7".to_owned()));
                    assert_eq!(lit(lsb), (None, Base::Dec, "0".to_owned()));
                }
                Sel::Bit(_) => panic!("`wide[7:0]` 应是部分选"),
            }
        }
        Lhs::Concat { .. } => panic!("左侧不是拼接"),
    }
}

#[test]
fn v2_positional_port_connection_selects_one_bit() {
    let ast = parse_ok("V2_ripple_adder.v");
    let ripple = module_of(&ast, "v2_ripple4");
    let first = &instances(ripple)[0];
    match &first.conns[0] {
        Conn::Named { port, expr } => {
            assert_eq!(port.text, "a");
            match expr.as_ref().expect("连接表达式丢失") {
                Expr::Select { base, sel, .. } => {
                    assert_eq!(base.text, "a");
                    assert!(matches!(sel, Sel::Bit(_)));
                }
                other => panic!("应是位选，实为 {other:?}"),
            }
        }
        Conn::Positional(_) => panic!("应是命名连接"),
    }
}

#[test]
fn v2_widthed_binary_literal_keeps_base_and_digits() {
    let ast = parse_ok("V2_ripple_adder.v");
    let top = module_of(&ast, "v2_width_top");
    let inst = &instances(top)[0];
    let cin = inst
        .conns
        .iter()
        .find_map(|c| match c {
            Conn::Named { port, expr } if port.text == "cin" => expr.as_ref(),
            _ => None,
        })
        .expect("没有 cin 连接");
    match cin {
        Expr::Num { lit, .. } => {
            assert_eq!(lit.width, Some(1));
            assert_eq!(lit.base, Base::Bin);
            assert_eq!(lit.digits, "0");
            assert!(!lit.signed);
        }
        other => panic!("应是字面量，实为 {other:?}"),
    }
}

// ---------- V3：时序、声明初值与 root 时钟 ----------

#[test]
fn v3_ansi_port_carries_net_kind_range_and_init() {
    let ast = parse_ok("V3_counter4.v");
    assert_eq!(ast.modules.len(), 1);
    let counter = &ast.modules[0];
    assert_eq!(counter.name.text, "v3_counter4");
    let decls = match &counter.ports {
        PortList::Ansi(decls) => decls,
        PortList::Names(_) => panic!("V3 应是 ANSI 端口表"),
    };
    assert_eq!(decls.len(), 2);
    assert_eq!(decls[0].dir, Dir::Input);
    assert_eq!(decls[0].name.text, "clk");
    assert_eq!(decls[1].dir, Dir::Output);
    assert_eq!(decls[1].kind, Some(NetKind::Reg));
    assert!(decls[1].range.is_some());
    let init = decls[1].init.as_ref().expect("声明初值丢失（FR-VF-09）");
    match init {
        Expr::Num { lit, .. } => {
            assert_eq!(lit.width, Some(4));
            assert_eq!(lit.digits, "0000");
        }
        other => panic!("初值应是字面量，实为 {other:?}"),
    }
}

#[test]
fn v3_single_nonblocking_assignment_is_plain_body() {
    let ast = parse_ok("V3_counter4.v");
    let always = always_of(&ast.modules[0]);
    assert_eq!(always.clock.text, "clk");
    assert_eq!(always.edge, verilite_core::Edge::Posedge);
    match &always.body {
        AlwaysBody::Plain(nba) => {
            match &nba.lhs {
                Lhs::One(v) => {
                    assert_eq!(v.base.text, "q");
                    assert!(v.sel.is_none());
                }
                other => panic!("左侧应是裸信号，实为 {other:?}"),
            }
            assert!(matches!(&nba.rhs, Expr::Binary { .. }));
        }
        other => panic!("V3 的 always 体应是单条非阻塞赋值，实为 {other:?}"),
    }
}

// ---------- V4：同步复位 if / else ----------

#[test]
fn v4_if_else_becomes_cond_body_with_both_branches() {
    let ast = parse_ok("V4_shift8.v");
    let always = always_of(&ast.modules[0]);
    match &always.body {
        AlwaysBody::Cond(body) => {
            match &body.cond {
                Expr::Name(name) => assert_eq!(name.text, "rst"),
                other => panic!("条件应是裸信号，实为 {other:?}"),
            }
            let taken = body.taken.as_ref().expect("if 分支丢失");
            let update = body.update.as_ref().expect("else 分支丢失");
            match &taken.rhs {
                Expr::Num { lit, .. } => {
                    assert_eq!(lit.width, Some(8));
                    assert_eq!(lit.digits, "00000000");
                }
                other => panic!("复位值应是字面量，实为 {other:?}"),
            }
            match &update.rhs {
                Expr::Concat { items, .. } => {
                    assert_eq!(items.len(), 2);
                    assert!(matches!(&items[0], Expr::Select { .. }));
                    assert!(matches!(&items[1], Expr::Name(_)));
                }
                other => panic!("移位输入应是一级拼接，实为 {other:?}"),
            }
        }
        other => panic!("V4 的 always 体应是 if / else，实为 {other:?}"),
    }
}

#[test]
fn v4_declared_net_keeps_its_own_range_and_init() {
    let ast = parse_ok("V4_shift8.v");
    let nets: Vec<&crate::ast::NetDecl> = ast.modules[0]
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Net(n) => Some(n),
            _ => None,
        })
        .collect();
    assert_eq!(nets.len(), 1);
    assert_eq!(nets[0].kind, NetKind::Reg);
    assert_eq!(nets[0].nets[0].name.text, "q");
    assert!(nets[0].nets[0].range.is_some());
    assert!(nets[0].nets[0].init.is_some());
}

// ---------- V5：两层嵌套与参数化实例 ----------

#[test]
fn v5_keeps_three_modules_and_named_instance_params() {
    let ast = parse_ok("V5_two_level.v");
    let names: Vec<&str> = ast.modules.iter().map(|m| m.name.text.as_str()).collect();
    assert_eq!(names, ["v5_and2", "v5_reg_slice", "v5_top"]);
    let slice = module_of(&ast, "v5_reg_slice");
    assert_eq!(slice.params.len(), 1);
    assert!(!slice.params[0].local);
    assert_eq!(slice.params[0].name.text, "W");
    assert_eq!(ports(slice), ["clk", "d", "q"]);
}

#[test]
fn v5_clock_passes_through_the_hierarchy_unchanged() {
    let ast = parse_ok("V5_two_level.v");
    let top = module_of(&ast, "v5_top");
    let slice = instances(top)
        .into_iter()
        .find(|i| i.name.as_ref().unwrap().text == "u_slice")
        .expect("找不到 u_slice");
    match &slice.params[0] {
        Conn::Named { port, expr } => {
            assert_eq!(port.text, "W");
            match expr.as_ref().expect("参数值丢失") {
                Expr::Num { lit, .. } => assert_eq!(lit.digits, "2"),
                other => panic!("参数应是字面量，实为 {other:?}"),
            }
        }
        Conn::Positional(_) => panic!("`#(.W(2))` 应是命名参数"),
    }
    let clk = slice
        .conns
        .iter()
        .find_map(|c| match c {
            Conn::Named { port, expr } if port.text == "clk" => expr.as_ref(),
            _ => None,
        })
        .expect("没有 clk 连接");
    match clk {
        Expr::Name(name) => assert_eq!(name.text, "clk"),
        other => panic!("clk 应直连顶层同名信号，实为 {other:?}"),
    }
}

#[test]
fn v5_parametrized_range_keeps_expressions() {
    let ast = parse_ok("V5_two_level.v");
    let slice = module_of(&ast, "v5_reg_slice");
    let decls = match &slice.ports {
        PortList::Ansi(decls) => decls,
        PortList::Names(_) => panic!("V5 应是 ANSI 端口表"),
    };
    let range = decls[1].range.as_ref().expect("`[W-1:0]` 区间丢失");
    match (&range.msb, &range.lsb) {
        (Expr::Binary { op, lhs, rhs, .. }, Expr::Num { lit, .. }) => {
            use crate::ast::BinOp;
            assert_eq!(*op, BinOp::Sub);
            match &**lhs {
                Expr::Name(name) => assert_eq!(name.text, "W"),
                other => panic!("上界应是参数名，实为 {other:?}"),
            }
            assert!(matches!(&**rhs, Expr::Num { .. }));
            assert_eq!(lit.digits, "0");
        }
        other => panic!("区间应是 `W-1:0`，实为 {other:?}"),
    }
}

// ---------- 其它子集内形状 ----------

#[test]
fn ansi_direction_applies_to_following_names() {
    let source = Source::new(
        "a.v",
        "module m(input a, b, output reg [1:0] q);\nendmodule\n",
    );
    let ast = parse(&source).unwrap_or_else(|d| panic!("解析失败：{}", render(&d)));
    let decls = match &ast.modules[0].ports {
        PortList::Ansi(decls) => decls,
        PortList::Names(_) => panic!("应是 ANSI 形式"),
    };
    assert_eq!(decls.len(), 3);
    assert_eq!(decls[1].dir, Dir::Input);
    assert_eq!(decls[1].name.text, "b");
    assert_eq!(decls[2].name.text, "q");
    assert_eq!(decls[2].kind, Some(NetKind::Reg));
    assert!(decls[2].range.is_some());
}

#[test]
fn enable_shape_keeps_the_missing_else_as_none() {
    let source = Source::new(
        "e.v",
        "module e(input clk, input en, input d, output reg q);\n  always @(posedge clk) if (en) q <= d;\nendmodule\n",
    );
    let ast = parse(&source).unwrap_or_else(|d| panic!("解析失败：{}", render(&d)));
    match &always_of(&ast.modules[0]).body {
        AlwaysBody::Cond(body) => {
            assert!(body.taken.is_some());
            assert!(body.update.is_none());
        }
        other => panic!("应是使能形状，实为 {other:?}"),
    }
}

#[test]
fn begin_end_is_accepted_as_an_equivalent_wrapper() {
    let source = Source::new(
        "b.v",
        "module b(input clk, input d, output reg q);\n  always @(posedge clk) begin\n    q <= d;\n  end\nendmodule\n",
    );
    let ast = parse(&source).unwrap_or_else(|d| panic!("解析失败：{}", render(&d)));
    assert!(matches!(
        always_of(&ast.modules[0]).body,
        AlwaysBody::Plain(_)
    ));
}

#[test]
fn unnamed_gate_instance_is_allowed() {
    let source = Source::new("g.v", "module g(a, b, y);\n  and (y, a, b);\nendmodule\n");
    let ast = parse(&source).unwrap_or_else(|d| panic!("解析失败：{}", render(&d)));
    let inst = &instances(&ast.modules[0])[0];
    assert!(inst.name.is_none());
    assert_eq!(inst.conns.len(), 3);
}

#[test]
fn all_eight_gate_primitives_lex_as_primitives() {
    let body = ["and", "nand", "or", "nor", "xor", "xnor", "not", "buf"]
        .iter()
        .map(|w| format!("  {w} u_{w} (y, a, b);\n"))
        .collect::<String>();
    let source = Source::new("p.v", format!("module p(a, b, y);\n{body}endmodule\n"));
    let ast = parse(&source).unwrap_or_else(|d| panic!("解析失败：{}", render(&d)));
    assert_eq!(instances(&ast.modules[0]).len(), 8);
}

#[test]
fn comments_and_blank_lines_are_skipped() {
    let source = Source::new(
        "c.v",
        "// 行注释\n/* 块\n注释 */\nmodule c(/* 内联 */ a, b);\n  assign a = ~b; // 尾注释\nendmodule\n",
    );
    let ast = parse(&source).unwrap_or_else(|d| panic!("解析失败：{}", render(&d)));
    assert_eq!(ports(&ast.modules[0]), ["a", "b"]);
}

#[test]
fn ternary_shift_and_compare_operators_all_parse() {
    let source = Source::new(
        "o.v",
        "module o(input [3:0] a, input [3:0] b, input s, output [3:0] y);\n  assign y = s ? (a << 1) : (b >> 1);\n  assign w = (a == b) | (a < b) ^ (a >= b) & ~a;\nendmodule\n",
    );
    let ast = parse(&source).unwrap_or_else(|d| panic!("解析失败：{}", render(&d)));
    let first = match &ast.modules[0].items[0] {
        Item::Assign(a) => &a.rhs,
        other => panic!("应是 assign，实为 {other:?}"),
    };
    assert!(matches!(first, Expr::Ternary { .. }));
    assert_eq!(ast.modules[0].items.len(), 2);
}

// ---------- 错误报告：文件 / 行 / 列 + 两类码分工 ----------

#[test]
fn division_is_rejected_with_exact_location() {
    let diag = fail_diag("module m(input a, input b, output y);\n  assign y = a / b;\nendmodule\n");
    assert_eq!(diag.code, DiagCode::UnsupportedSyntax);
    let loc = diag.source.clone().unwrap();
    assert_eq!((loc.line, loc.column), (2, 16));
    assert!(diag.message.contains("除法"), "{}", diag.message);
    assert!(diag.message.contains("4.6.4"), "{}", diag.message);
    assert!(
        diag.message.contains("assign y = a / b"),
        "消息要带上出错行原文"
    );
}

#[test]
fn async_reset_sensitivity_is_parsed_for_the_validation_gate() {
    let source = Source::new(
        "async.v",
        "module m(input clk, input rst, output reg q);\n  always @(posedge clk or posedge rst) if (rst) q <= 1'b0; else q <= 1'b1;\nendmodule\n",
    );
    let ast = parse(&source).unwrap();
    let always = always_of(&ast.modules[0]);
    assert_eq!(always.async_reset.as_ref().unwrap().text, "rst");
    assert!(matches!(always.body, AlwaysBody::Cond(_)));
}

#[test]
fn async_reset_with_a_negative_reset_edge_is_rejected() {
    let diag = fail_diag(
        "module m(input clk, input rst, output reg q);\n  always @(posedge clk or negedge rst) q <= 1'b0;\nendmodule\n",
    );
    assert_eq!(diag.code, DiagCode::UnsupportedSyntax);
    assert!(diag.message.contains("敏感表"), "{}", diag.message);
}

#[test]
fn combinational_sensitivity_is_rejected() {
    let diag = fail_diag("module m(input a, output y);\n  always @(*) y = a;\nendmodule\n");
    assert_eq!(diag.code, DiagCode::UnsupportedSyntax);
    assert_eq!(diag.source.unwrap().line, 2);
}

#[test]
fn blocking_assign_inside_always_is_rejected() {
    let diag = fail_diag(
        "module m(input clk, input d, output reg q);\n  always @(posedge clk) q = d;\nendmodule\n",
    );
    assert_eq!(diag.code, DiagCode::UnsupportedSyntax);
    assert_eq!(diag.source.unwrap().line, 2);
    assert!(diag.message.contains("非阻塞"), "{}", diag.message);
}

#[test]
fn multiple_statements_in_one_begin_block_are_rejected() {
    let diag = fail_diag(
        "module m(input clk, input d, output reg q, r);\n  always @(posedge clk) begin\n    q <= d;\n    r <= d;\n  end\nendmodule\n",
    );
    assert_eq!(diag.code, DiagCode::UnsupportedSyntax);
    assert_eq!(diag.source.unwrap().line, 4);
}

#[test]
fn else_if_chain_is_rejected() {
    let diag = fail_diag(
        "module m(input clk, input a, input b, output reg q);\n  always @(posedge clk) if (a) q <= 1'b0; else if (b) q <= 1'b1;\nendmodule\n",
    );
    assert_eq!(diag.code, DiagCode::UnsupportedSyntax);
    assert!(diag.message.contains("else if"), "{}", diag.message);
}

#[test]
fn reduction_operator_is_rejected() {
    let diag = fail_diag("module m(input [3:0] a, output y);\n  assign y = &a;\nendmodule\n");
    assert_eq!(diag.code, DiagCode::UnsupportedSyntax);
    assert_eq!(diag.source.unwrap().line, 2);
    assert!(diag.message.contains("归约"), "{}", diag.message);
}

#[test]
fn logical_and_is_rejected() {
    let diag =
        fail_diag("module m(input a, input b, output y);\n  assign y = a && b;\nendmodule\n");
    assert_eq!(diag.code, DiagCode::UnsupportedSyntax);
    assert_eq!(diag.source.unwrap().column, 16);
}

#[test]
fn nested_concat_is_rejected() {
    let diag = fail_diag("module m(input a, input b, input c, output [2:0] y);\n  assign y = {a, {b, c}};\nendmodule\n");
    assert_eq!(diag.code, DiagCode::UnsupportedSyntax);
    assert!(diag.message.contains("只允许一级"), "{}", diag.message);
}

#[test]
fn replicated_concat_is_rejected() {
    let diag = fail_diag("module m(input a, output [3:0] y);\n  assign y = {4{a}};\nendmodule\n");
    assert_eq!(diag.code, DiagCode::UnsupportedSyntax);
    assert_eq!(diag.source.unwrap().column, 15);
}

#[test]
fn indexed_part_select_is_rejected() {
    let diag =
        fail_diag("module m(input [7:0] a, output [1:0] y);\n  assign y = a[0 +: 2];\nendmodule\n");
    assert_eq!(diag.code, DiagCode::UnsupportedSyntax);
}

#[test]
fn function_call_is_rejected() {
    let diag = fail_diag("module m(input a, output y);\n  assign y = mybuf(a);\nendmodule\n");
    assert_eq!(diag.code, DiagCode::UnsupportedSyntax);
    assert!(diag.message.contains("mybuf"), "{}", diag.message);
}

#[test]
fn system_task_is_rejected() {
    let diag =
        fail_diag("module m(input a, output y);\n  assign y = a;\n  $display(y);\nendmodule\n");
    assert_eq!(diag.code, DiagCode::UnsupportedSyntax);
    assert_eq!(diag.source.unwrap().line, 3);
    assert!(diag.message.contains("$display"), "{}", diag.message);
}

#[test]
fn case_statement_is_rejected_as_unsupported_not_syntax_error() {
    let diag = fail_diag(
        "module m(input clk, input [1:0] s, output reg q);\n  always @(posedge clk) case (s)\n    2'b00: q <= 1'b0;\n  endcase\nendmodule\n",
    );
    assert_eq!(diag.code, DiagCode::UnsupportedSyntax);
    assert!(diag.message.contains("case"), "{}", diag.message);
}

#[test]
fn initial_block_is_rejected_with_the_init_value_hint() {
    let diag = fail_diag("module m(output reg q);\n  initial q = 1'b0;\nendmodule\n");
    assert_eq!(diag.code, DiagCode::UnsupportedSyntax);
    assert!(diag.message.contains("FR-VF-09"), "{}", diag.message);
}

#[test]
fn inout_port_is_rejected() {
    let diag = fail_diag("module m(input a, inout b, output y);\n  assign y = a;\nendmodule\n");
    assert_eq!(diag.code, DiagCode::UnsupportedSyntax);
    assert!(diag.message.contains("inout"), "{}", diag.message);
}

#[test]
fn octal_and_signed_literals_are_rejected() {
    for (text, needle) in [
        (
            "module m(output [3:0] y);\n  assign y = 4'o17;\nendmodule\n",
            "八进制",
        ),
        (
            "module m(output [3:0] y);\n  assign y = 4'sb0001;\nendmodule\n",
            "带符号",
        ),
    ] {
        let diag = fail_diag(text);
        assert_eq!(diag.code, DiagCode::UnsupportedSyntax);
        assert!(diag.message.contains(needle), "{}", diag.message);
    }
}

#[test]
fn unsized_tick_literal_is_rejected() {
    let diag = fail_diag("module m(output [3:0] y);\n  assign y = 'b1010;\nendmodule\n");
    assert_eq!(diag.code, DiagCode::UnsupportedSyntax);
}

#[test]
fn string_literal_is_rejected() {
    let diag = fail_diag("module m(output [7:0] y);\n  assign y = \"ab\";\nendmodule\n");
    assert_eq!(diag.code, DiagCode::UnsupportedSyntax);
}

#[test]
fn compiler_directive_is_rejected() {
    let diag = fail_diag("`define W 4\nmodule m(output y);\n  assign y = 1'b0;\nendmodule\n");
    assert_eq!(diag.code, DiagCode::UnsupportedSyntax);
    assert_eq!(diag.source.unwrap().line, 1);
}

#[test]
fn unnamed_module_instance_is_a_syntax_error() {
    let diag = fail_diag("module sub(a);\nendmodule\nmodule m;\n  sub (1'b0);\nendmodule\n");
    assert_eq!(diag.code, DiagCode::ParseError);
    assert!(diag.message.contains("实例名"), "{}", diag.message);
}

#[test]
fn missing_endmodule_is_a_syntax_error_at_end_of_file() {
    let diag = fail_diag("module m(input a);\n  assign a = 1'b0;\n");
    assert_eq!(diag.code, DiagCode::ParseError);
    assert!(diag.message.contains("endmodule"), "{}", diag.message);
    assert_eq!(diag.source.unwrap().line, 3);
}

#[test]
fn missing_semicolon_points_at_the_next_token() {
    let diag =
        fail_diag("module m(input a, output y);\n  assign y = a\n  assign a = y;\nendmodule\n");
    assert_eq!(diag.code, DiagCode::ParseError);
    assert_eq!(diag.source.unwrap().line, 3);
    assert!(diag.message.contains("`;`"), "{}", diag.message);
}

#[test]
fn unknown_character_is_a_syntax_error_with_line_and_column() {
    let diag = fail_diag("module m(input a, output y);\n  assign y = a；\nendmodule\n");
    assert_eq!(diag.code, DiagCode::ParseError);
    let loc = diag.source.clone().unwrap();
    assert_eq!((loc.line, loc.column), (2, 15));
    assert!(diag.message.contains("无法识别的字符"), "{}", diag.message);
}

#[test]
fn unterminated_block_comment_is_a_syntax_error() {
    let diag = fail_diag("module m(input a, output y);\n  /* 没收尾\n  assign y = a;\nendmodule\n");
    assert_eq!(diag.code, DiagCode::ParseError);
    assert_eq!(diag.source.unwrap().line, 2);
}

#[test]
fn empty_file_is_a_syntax_error() {
    let diag = fail_diag("// 只有注释\n");
    assert_eq!(diag.code, DiagCode::ParseError);
    assert!(diag.message.contains("没有任何"), "{}", diag.message);
}

#[test]
fn every_diagnostic_carries_file_line_and_column_in_the_message() {
    let samples = [
        "module m(input a, output y);\n  assign y = a / b;\nendmodule\n",
        "module m(input a, output y);\n  assign y = a\nendmodule\n",
        "module m(input a, inout b);\nendmodule\n",
    ];
    for text in samples {
        let diag = fail_diag(text);
        let loc = diag.source.as_ref().expect("必须带 SourceLoc");
        assert_eq!(loc.file, "bad.v");
        assert!(
            diag.message
                .contains(&format!("（bad.v:{}:{}）", loc.line, loc.column)),
            "消息里的定位要与 SourceLoc 一致：{}",
            diag.message
        );
    }
}
