//! T2-07 验收（003 T2-07 判据前半句 / 需求 FR-VF-01）：导入 Verilog 的诊断在面板可见，
//! 且**校验未通过时当前工程一字不改**。
//!
//! 本机桌面锁屏，故全部走无头 GUI：填路径 → 点「导入 Verilog」，证据取 egui 输出形状
//! （面板行文本）与内核状态（`editor.project()` / `sim` / 画布视图），不校验配色与排版。
//!
//! 与 `verilite-tests/tests/t2_07_import.rs` 的分工：那里判 `import()` 的四类返回与诊断向量，
//! 这里只判 app 侧那一跳——Sink 汇入、面板渲染、以及失败时不换工程。
//! `ImportError::Io` 不带诊断，按设计 §9.3「app 转换」条就地转一条 `Other`，故它也要出现在面板上。
//!
//! 末条 `importing_through_the_toolbar_lays_out_every_node` 属 **T2-08**：它不判分层本身，只判
//! 「顶栏导入这一跳之后画布拿得到位置」——分层判据在 `verilite-tests/tests/t2_08_layout.rs`。

mod common;

use common::*;
use verilite_app::ui::canvas::Canvas;
use verilite_core::{DiagCode, Diagnostic, NodeKind, PortKind, PrimitiveParams};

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
    let shown = if g.paths.verilog.is_empty() {
        "verilog path".to_string()
    } else {
        g.paths.verilog.clone()
    };
    let at = find_text(&g.settle(), &shown) + egui::vec2(4.0, 4.0);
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
fn importing_verilog_discards_the_uncommitted_graph_name() {
    let mut g = occupied();
    let at = find_text(&g.settle(), "新图名") + egui::vec2(4.0, 4.0);
    g.click(at);
    g.frame(vec![ctrl(egui::Key::A)]);
    for ch in "old_counter".chars() {
        g.frame(vec![Event::Text(ch.to_string())]);
    }
    assert!(has_text(&g.settle(), "old_counter"));

    let out = type_and_import(&mut g, &tmp_v("name-reset", Some(CLEAN)));
    assert_ne!(g.node_count(), 2, "导入应真的换掉当前工程");
    assert!(
        !has_text(&out, "old_counter"),
        "Verilog 导入同样不得继承旧工程图名：{:?}",
        all_texts(&out)
    );
}

#[test]
fn importing_verilog_discards_old_simulation_marks() {
    let mut g = occupied();
    let out = g.settle();
    g.click(find_text(&out, "应用修改") + egui::vec2(4.0, 4.0));
    g.settle();
    assert!(g.sim.is_some());
    let moved = g.ids()[0];
    g.editor.editor().move_node(0, moved, [20.0, 20.0]).unwrap();
    let out = g.settle();
    g.click(find_text(&out, "应用修改") + egui::vec2(4.0, 4.0));
    g.settle();
    assert!(g.control.break_at().is_some(), "夹具先留下旧工程断点");

    type_and_import(&mut g, &tmp_v("sim-reset", Some(CLEAN)));
    assert!(g.sim.is_none(), "导入应作废旧仿真句柄");
    assert_eq!(g.control.reset_at(), None);
    assert_eq!(g.control.break_at(), None, "导入不得继承旧断点");
    assert!(g.control.active().is_empty());
    assert_eq!(g.control.readout(), None);
    assert_eq!(g.wave.marks().break_at, None, "新波形不得画出旧工程断点");
}

#[test]
fn importing_verilog_replaces_old_diagnostics() {
    let mut g = occupied();
    g.sink
        .push(Diagnostic::error(DiagCode::WidthMismatch, "旧工程诊断"));
    let before = g.editor.project().clone();
    let out = type_and_import(&mut g, &tmp_v("diag-absent", None));
    assert_eq!(g.editor.project(), &before, "导入失败不能换掉当前工程");
    assert!(has_text(&out, "旧工程诊断"), "导入失败必须保留旧诊断");
    assert!(
        g.codes().contains(&DiagCode::Other),
        "导入失败须追加本条诊断"
    );

    let out = type_and_import(&mut g, &tmp_v("diag-multidrv", Some(MULTI_DRIVER)));
    assert_ne!(g.editor.project(), &before, "成功导入应换掉当前工程");
    assert_eq!(
        g.codes(),
        vec![DiagCode::MultiDriver],
        "导入只应保留本次加载诊断"
    );
    assert!(!has_text(&out, "旧工程诊断"));
    assert!(has_text(&out, "警告（1）"), "{:?}", all_texts(&out));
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
    // T2-08 之后这一条不能再用「挂载数 == 节点数」：自动布局把节点铺到 0..640 图空间，而视口裁剪
    // 只挂载落在可见世界矩形内的节点（`ui/canvas.rs` 的 `visible_world`）。此前所有节点叠在原点，
    // 等号成立只是重叠的副产品。这里改判「索引确已换成新工程的集合」。
    let graph = &g.editor.project().graphs[&g.editor.project().root];
    let mounted = g.canvas.mounted_ids();
    assert!(!mounted.is_empty(), "画布应仍挂载新工程的节点");
    assert!(
        mounted.iter().all(|id| graph.nodes.contains_key(id)),
        "snarl 索引里残留了不属于新工程的节点：{mounted:?}"
    );
    assert!(
        has_text(&out, "无仿真网表：先「应用修改」"),
        "{:?}",
        all_texts(&out)
    );
}

#[test]
fn a_replaced_project_gets_a_fresh_viewport() {
    // §15 D-13 于本版关闭：`Canvas::reset_view()` 递增工程代际，视口存储键随之换成
    // `verilite-canvas-<epoch>-<graph>`（见 `ui/canvas.rs`）。换工程后根图 id 仍是 0，
    // 但键里的代际变了，上一份工程的缩放不再被读回。此前该测试钉的是残留现状。
    let mut g = occupied();
    set_verilog_path(&mut g, &tmp_v("zoom", Some(CLEAN)));
    g.zoom(3.0, 4);
    let zoomed = g.canvas.scale();
    assert_ne!(zoomed, Canvas::new().scale(), "缩放应已生效");
    tap_import(&mut g);
    let out = g.settle_transform();
    let after = g.canvas.scale();
    assert_ne!(after, zoomed, "换工程后不应读回上一份工程的缩放");
    assert!(
        after < zoomed,
        "新工程首帧应由 snarl auto-fit 重新取景，实测缩放 {after} 不小于残留值 {zoomed}：{:?}",
        all_texts(&out)
    );
    // 视口干净了，T2-08 铺开的 0..640 图空间才该整张进索引（D-13 未关时被裁到只剩最左列）。
    assert_eq!(
        g.canvas.node_count(),
        g.node_count(),
        "全新视口下整张图都应挂载"
    );
}

#[test]
fn importing_through_the_toolbar_lays_out_every_node() {
    // T2-08 的 GUI 侧一跳：画布读的是 `layout.positions`，缺位置时回落到 `[0.0, 0.0]`
    // （`ui/canvas.rs` 的三处 `unwrap_or`）。故只要顶栏导入后每个节点都有各自的槽位，
    // 画布就不可能再把整份导入画成一坨。分层的判据本体在 `t2_08_layout.rs`。
    let mut g = occupied();
    set_verilog_path(&mut g, &tmp_v("layout", Some(CLEAN)));
    tap_import(&mut g);
    let p = g.editor.project();
    let graph = &p.graphs[&p.root];
    assert_eq!(
        graph.layout.positions.len(),
        graph.nodes.len(),
        "GUI 导入后仍有节点没排上位置"
    );
    let slots: std::collections::HashSet<(u32, u32)> = graph
        .layout
        .positions
        .values()
        .map(|[x, y]| (x.to_bits(), y.to_bits()))
        .collect();
    assert_eq!(slots.len(), graph.nodes.len(), "导入的节点彼此重叠");
    assert!(
        graph.layout.positions.values().all(|p| *p != [0.0, 0.0]),
        "仍有节点落在回落原点"
    );
}
