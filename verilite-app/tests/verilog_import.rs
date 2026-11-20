//! T2-07 验收（003 T2-07 判据前半句 / 需求 FR-VF-01）：导入 Verilog 的诊断在面板可见，
//! 且**校验未通过时当前工程一字不改**。
//!
//! 本机桌面锁屏，故全部走无头 GUI：填路径 → 点「导入 Verilog」，证据取 egui 输出形状
//! （面板行文本）与内核状态（`editor.project()` / `sim` / 画布视图），不校验配色与排版。
//!
//! 与 `verilite-tests/tests/t2_07_import.rs` 的分工：那里判 `import()` 的四类返回与诊断向量，
//! 这里只判 app 侧那一跳——Sink 汇入、面板渲染、以及失败时不换工程。
//! `ImportError::Io` 不带诊断，按设计 §9.3「app 转换」条就地转一条 `Other`，故它也要出现在面板上。

mod common;

use common::*;
use verilite_app::ui::canvas::Canvas;
use verilite_core::{DiagCode, NodeKind, PortKind, PrimitiveParams};

const CLEAN: &str = "module top(input a, b, output y);\n and(y, a, b);\nendmodule\n";
const MULTI_DRIVER: &str =
    "module top(input a, b, output y);\n assign y = a;\n assign y = b;\nendmodule\n";
/// root 边界保留名 + 有驱动 → 展开通过、`check_all` 拒收（本快照 §4.2）。
const RESERVED: &str = "module top(input a, output clk);\n assign clk = a;\nendmodule\n";

fn tmp_v(tag: &str, text: Option<&str>) -> String {
    let mut p = std::env::temp_dir();
    p.push(format!("verilite-t207-{tag}-{}.v", std::process::id()));
    match text {
        Some(s) => std::fs::write(&p, s).expect("临时 .v 应可写"),
        None => {
            let _ = std::fs::remove_file(&p);
        }
    }
    p.to_string_lossy().to_string()
}

/// 顶栏 Verilog 路径字段：空字段画的是 ghost 提示，位置即字段位置。
fn set_verilog_path(g: &mut Gui, path: &str) {
    let at = find_text(&g.settle(), "verilog path") + egui::vec2(4.0, 4.0);
    g.click(at);
    g.frame(vec![ctrl(egui::Key::A)]);
    for ch in path.chars() {
        g.frame(vec![Event::Text(ch.to_string())]);
    }
    g.settle();
}

fn tap_import(g: &mut Gui) -> egui::FullOutput {
    let out = g.settle();
    g.click(find_text(&out, "导入 Verilog") + egui::vec2(6.0, 6.0));
    g.settle()
}

fn type_and_import(g: &mut Gui, path: &str) -> egui::FullOutput {
    set_verilog_path(g, path);
    tap_import(g)
}

/// root 里放两个边界节点，用来让「工程没被换掉」与「换了」两件事都可观察。
fn occupied() -> Gui {
    let mut g = Gui::new(project());
    let data = PrimitiveParams::Boundary {
        port_kind: PortKind::Data,
    };
    g.editor
        .editor()
        .add_node(0, NodeKind::Input, "keep", data.clone())
        .expect("root 应可放输入边界");
    g.editor
        .editor()
        .add_node(0, NodeKind::Output, "kept", data)
        .expect("root 应可放输出边界");
    g.settle();
    g
}

#[test]
fn importing_replaces_the_project_and_leaves_the_panel_empty() {
    let mut g = occupied();
    let before = g.editor.project().clone();
    let out = type_and_import(&mut g, &tmp_v("clean", Some(CLEAN)));
    assert_ne!(g.editor.project(), &before, "导入应换掉当前工程");
    assert_eq!(g.node_count(), 4, "a / b / y 三个边界 + 一个 And");
    assert!(g.wire_count() > 0, "导入的图应带连线");
    assert!(g.sink.is_empty(), "干净样例不该留诊断：{:?}", g.codes());
    assert!(has_text(&out, "诊断 (0)"), "{:?}", all_texts(&out));
}

#[test]
fn a_validation_failure_is_visible_and_keeps_the_current_project() {
    // FR-VF-01 的两半：诊断在面板可见 + 未通过不改动当前 `Project`。
    let mut g = occupied();
    let before = g.editor.project().clone();
    let out = type_and_import(&mut g, &tmp_v("reserved", Some(RESERVED)));
    assert_eq!(
        g.editor.project(),
        &before,
        "校验未通过必须原样保留当前工程"
    );
    assert_eq!(g.codes(), vec![DiagCode::ParamInvalid], "{:?}", g.codes());
    assert!(
        has_text(&out, "root boundary `clk` uses a reserved name"),
        "拒收文案没进面板：{:?}",
        all_texts(&out)
    );
    assert!(has_text(&out, "错误（1）"), "错误段计数没更新");
}

#[test]
fn a_read_failure_shows_the_app_side_diagnostic() {
    // `ImportError::Io` 不自带诊断，由 app 就地转一条 `Other`（设计 §6.7 这行本就写 `Other`）。
    let mut g = occupied();
    let before = g.editor.project().clone();
    let out = type_and_import(&mut g, &tmp_v("absent", None));
    assert_eq!(g.editor.project(), &before, "读失败同样不许动工程");
    assert_eq!(g.codes(), vec![DiagCode::Other], "{:?}", g.codes());
    assert!(
        all_texts(&out)
            .iter()
            .any(|t| t.contains("read `") && t.contains("failed")),
        "转换出的读失败诊断没进面板：{:?}",
        all_texts(&out)
    );
}

#[test]
fn a_successful_import_with_warnings_shows_them() {
    // 成功侧也带诊断（本快照 §4.3）：多驱动只出 Warning，工程照样被换掉。
    let mut g = occupied();
    let out = type_and_import(&mut g, &tmp_v("multidrv", Some(MULTI_DRIVER)));
    assert_eq!(g.codes(), vec![DiagCode::MultiDriver], "{:?}", g.codes());
    assert!(
        has_text(&out, "MultiDriver"),
        "Warning 行的 DiagCode 没渲染：{:?}",
        all_texts(&out)
    );
    assert!(has_text(&out, "警告（1）"), "警告段计数没更新");
    // 该形状只有 a / b / y 三个边界（两条 `assign` 是别名，不产节点），故 3 个节点。
    assert_eq!(g.node_count(), 3, "Warning 不拒收，工程应换成导入结果");
}

#[test]
fn importing_drops_the_sim_handle_and_rebuilds_the_canvas() {
    let mut g = occupied();
    set_verilog_path(&mut g, &tmp_v("reset", Some(CLEAN)));
    // 先起一台仿真、缩放并选中一个节点，好在导入后核对句柄作废、挂载集合换成新工程。
    let out = g.settle();
    g.click(find_text(&out, "应用修改") + egui::vec2(6.0, 6.0));
    g.settle();
    assert!(g.sim.is_some(), "「应用修改」应建出仿真句柄");
    let before = g.editor.project().clone();
    g.zoom(3.0, 4);
    let first = g.ids()[0];
    g.canvas.select(Some(first));

    let out = tap_import(&mut g);
    assert_ne!(g.editor.project(), &before, "导入本身要真的换工程");
    assert!(g.sim.is_none(), "换工程 = 旧网表作废");
    assert_eq!(g.canvas.selected(), None, "选中应被清空");
    assert_eq!(
        g.canvas.node_count(),
        g.node_count(),
        "snarl 索引应换成新工程的节点集合"
    );
    assert!(
        has_text(&out, "无仿真网表：先「应用修改」"),
        "{:?}",
        all_texts(&out)
    );
}

#[test]
fn a_replaced_project_keeps_the_previous_zoom() {
    // 已知缺口（本快照 §4.11 登记，待作者定）：`Canvas::reset_view()` 只重建 `Snarl` 与
    // `transform`，而 snarl 的视口状态存在 egui memory 里、键是 `verilite-canvas-<graph>`
    // （见 `ui/canvas.rs` 里 §14.1 C-11 那条注释）。换工程后 graph 仍是 0，故 id 不变、
    // 上一份缩放被原样读回。「换工程 = 视口重建」这条 `ui::project::open()` 的注释口径
    // 实际只对句柄与索引成立。此处如实钉住现状，不是规定它应当如此。
    let mut g = occupied();
    set_verilog_path(&mut g, &tmp_v("zoom", Some(CLEAN)));
    g.zoom(3.0, 4);
    let zoomed = g.canvas.scale();
    assert_ne!(zoomed, Canvas::new().scale(), "缩放应已生效");
    tap_import(&mut g);
    assert_eq!(g.canvas.scale(), zoomed, "现状：缩放跨工程残留");
}
