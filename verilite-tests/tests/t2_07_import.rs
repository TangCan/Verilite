//! T2-07 验收（003 T2-07 判据 / 需求 FR-VF-01 / 设计 §6.4 / §12.1）：`import(&Path)` 这一条
//! 公共入口把 `parse` → `elaborate` → `validate::check_all` 串起来，成功与失败两侧都携带诊断。
//!
//! 与 `verilite-frontend/src/*_tests.rs` 的分工：那里断言 crate 内的解析与展开，看不到 `check_all`
//! 是否真的被接上；这里只走对外唯一的入口，取的是只有跨 crate 才能验的四件事——
//! ① `LoadedProject.diagnostics` 与 `check_all` 逐条相等（判据后半句的字面等式）；
//! ② 干净样例为空集、多驱动样例只带一条 `MultiDriver` Warning（设计 §12.1 预写的两行）；
//! ③ 四类失败各归 `Io` / `Parse` / `Elaborate` / `Validate`，且 `Err` 侧向量恒为一条（设计 §6.4）；
//! ④ root 边界保留名的拒收落在 `Validate`——这是 002 §7.6 那句「T2-07 接入 `check_all`」的兑现点。
//!
//! 形状全部实测得出，不靠推断：无驱动的 `output clk` 落在 `Elaborate`（展开期先撞「输出无驱动」），
//! 只有被驱动的才轮到 `Validate`，故保留名这条判据是两条测试而不是一条。

use std::path::PathBuf;

use verilite_core::{validate, DiagCode, Diagnostic, LoadedProject, Severity};
use verilite_frontend::{import, ImportError};

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/verilog")
        .join(name)
}

/// 临时文件名由调用方给死，故并行跑测试不会互相覆盖。
fn inline(name: &str, text: &str) -> PathBuf {
    let dir = std::env::temp_dir().join("verilite-tests");
    std::fs::create_dir_all(&dir).expect("临时目录应可建");
    let path = dir.join(format!("{name}.v"));
    std::fs::write(&path, text).expect("临时夹具应可写");
    path
}

fn codes(diagnostics: &[Diagnostic]) -> Vec<DiagCode> {
    diagnostics.iter().map(|d| d.code).collect()
}

fn errors(diagnostics: &[Diagnostic]) -> Vec<&Diagnostic> {
    diagnostics
        .iter()
        .filter(|d| d.severity == Severity::Error)
        .collect()
}

/// 取出 `Err` 侧携带的诊断向量，顺带断言变体归属，避免四条路径互相冒充。
fn diagnostics_of(e: &ImportError) -> &[Diagnostic] {
    match e {
        ImportError::Io(_) => &[],
        ImportError::Parse(d) | ImportError::Elaborate(d) | ImportError::Validate(d) => d,
    }
}

const FIXTURES: [&str; 5] = [
    "V1_half_adder.v",
    "V2_ripple_adder.v",
    "V3_counter4.v",
    "V4_shift8.v",
    "V5_two_level.v",
];

#[test]
fn every_fixture_carries_exactly_what_check_all_reports() {
    for name in FIXTURES {
        let loaded = import(&fixture(name)).unwrap_or_else(|e| {
            panic!(
                "{} 导入失败：{:?}（诊断 {} 条）",
                name,
                e,
                diagnostics_of(&e).len()
            )
        });
        let LoadedProject {
            project,
            diagnostics,
        } = &loaded;
        // 判据后半句的字面等式：入口带回的就是 `check_all` 的返回值，app 侧不再加工。
        assert_eq!(
            diagnostics,
            &validate::check_all(project),
            "{name} 诊断不一致"
        );
        assert!(
            errors(diagnostics).is_empty(),
            "{name} 应无 Error，实得 {diagnostics:?}"
        );
    }
}

#[test]
fn the_five_fixtures_validate_clean_so_their_diagnostics_are_empty() {
    // 设计 §12.1 预写的成功判据：干净样例为空集。空集是「校验接上了且没有可报的」的合取。
    for name in FIXTURES {
        let loaded = import(&fixture(name)).unwrap_or_else(|e| panic!("{name} 应导入成功：{e:?}"));
        assert!(
            loaded.diagnostics.is_empty(),
            "{} 应空集，实得 {:?}",
            name,
            loaded.diagnostics
        );
    }
}

#[test]
fn a_multi_driver_net_imports_with_one_warning_and_no_error() {
    // 设计 §12.1 预写的多驱动判据：导入成功 + 一条 `MultiDriver` Warning。
    let path = inline(
        "t2_07_multi_driver",
        "module top(input a, b, output y);\n assign y = a; assign y = b;\nendmodule\n",
    );
    let loaded = import(&path).unwrap_or_else(|e| panic!("多驱动应导入成功：{e:?}"));
    assert_eq!(
        codes(&loaded.diagnostics),
        vec![DiagCode::MultiDriver],
        "应恰一条 `MultiDriver`"
    );
    assert_eq!(
        loaded.diagnostics[0].severity,
        Severity::Warning,
        "多驱动是 Warning，不参与拒收判定"
    );
    assert_eq!(loaded.diagnostics, validate::check_all(&loaded.project));
}

#[test]
fn a_missing_file_fails_as_io() {
    let path = std::env::temp_dir().join("verilite-tests/t2_07_absent_file.v");
    let _ = std::fs::remove_file(&path);
    match import(&path) {
        Err(ImportError::Io(err)) => assert_eq!(
            err.kind(),
            std::io::ErrorKind::NotFound,
            "缺失文件应是 NotFound，实得 {err:?}"
        ),
        other => panic!("缺失文件应落 `Io`，实得 {other:?}"),
    }
}

#[test]
fn an_undriven_reserved_output_fails_during_elaboration() {
    // `output clk` 无驱动时展开期先报「无驱动却被读取」，根本走不到校验（本快照 §4.2）。
    let path = inline("t2_07_clk_undriven", "module top(output clk);\nendmodule\n");
    let err = import(&path).expect_err("无驱动的 `output clk` 应被拒收");
    assert!(
        matches!(err, ImportError::Elaborate(_)),
        "应落 `Elaborate`，实得 {err:?}"
    );
    let d = &diagnostics_of(&err)[0];
    assert_eq!(d.code, DiagCode::ParamInvalid);
    assert!(
        d.message.contains("无驱动却被读取"),
        "应报「无驱动却被读取」，实得 {:?}",
        d.message
    );
}

#[test]
fn a_driven_reserved_output_fails_validation() {
    // 同名的第二种形状才轮到 `check_all`：这是 T2-07 之前不可达、本轮新兑现的验收点。
    let path = inline(
        "t2_07_clk_driven",
        "module top(input a, output clk);\n assign clk = a;\nendmodule\n",
    );
    let err = import(&path).expect_err("root 边界保留名应被拒收");
    assert!(
        matches!(err, ImportError::Validate(_)),
        "应落 `Validate`，实得 {err:?}"
    );
    let d = &diagnostics_of(&err)[0];
    assert_eq!(d.code, DiagCode::ParamInvalid);
    assert_eq!(d.severity, Severity::Error, "拒收必须由 Error 触发");
    assert_eq!(
        d.message, "root boundary `clk` uses a reserved name",
        "保留名文案应出自 `check_root_boundary`"
    );
}

#[test]
fn failure_vectors_carry_one_diagnostic_named_by_basename() {
    // 设计 §6.4「失败只带第一条」：`Parse` 与 `Elaborate` 两条路径各取到恰一条，
    // 且文件名取路径末段（与夹具 `Source` 命名同口径，面板上才不会出现整条绝对路径）。
    // 门级原语走的是与实例化同一个产生式，逗号形式在解析期就停——落 `Parse` 而非 `Elaborate`。
    let parse = inline(
        "t2_07_parse_shape",
        "module top(input a, b, output y);\n notgate y, a, b;\nendmodule\n",
    );
    let err = import(&parse).expect_err("逗号形式的门级原语应被拒收");
    let ds = diagnostics_of(&err);
    assert!(
        matches!(err, ImportError::Parse(_)),
        "应落 `Parse`，实得 {err:?}"
    );
    assert_eq!(ds.len(), 1, "失败侧应恰一条，实得 {ds:?}");
    let loc = ds[0].source.as_ref().expect("解析诊断应带源码位置");
    assert_eq!(loc.file, "t2_07_parse_shape.v");
    assert_eq!((loc.line, loc.column), (2, 11), "应指到逗号所在的那一处");
    assert_eq!(ds[0].code, DiagCode::ParseError);
    assert!(
        ds[0].message.contains("t2_07_parse_shape.v:2:11"),
        "文案应内嵌「（文件:行:列）」，实得 {:?}",
        ds[0].message
    );

    let elaborate = inline(
        "t2_07_elaborate_shape",
        "module top(output clk);\nendmodule\n",
    );
    let err = import(&elaborate).expect_err("无驱动输出应被拒收");
    let ds = diagnostics_of(&err);
    assert_eq!(ds.len(), 1, "失败侧应恰一条，实得 {ds:?}");
    let loc = ds[0].source.as_ref().expect("展开诊断应带源码位置");
    assert_eq!(loc.file, "t2_07_elaborate_shape.v");
    assert_eq!((loc.line, loc.column), (1, 12), "应指到 `output` 声明处");
}
