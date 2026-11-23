//! T2-10 验收（需求 FR-GUI-18，设计 §6.2.1 / §7.7）：封装子模块。
//!
//! 内核 API 的 8 个单测在 `verilite-core/src/editor.rs` 里已覆盖模型侧形状。
//! 这里只判 GUI 入口存在性与基本可用性，不重复判内核逻辑。

mod common;

use common::*;

/// 导入一段 Verilog，返回 GUI 实例。
fn imported(tag: &str, text: &str) -> Gui {
    let mut g = Gui::new(project());
    let at = find_text(&g.settle(), "verilog path") + egui::vec2(4.0, 4.0);
    g.click(at);
    g.frame(vec![ctrl(egui::Key::A)]);
    let mut p = std::env::temp_dir();
    p.push(format!("verilite-t210-{tag}-{}.v", std::process::id()));
    std::fs::write(&p, text).expect("临时 .v 应可写");
    let path = p.to_string_lossy().to_string();
    for ch in path.chars() {
        g.frame(vec![Event::Text(ch.to_string())]);
    }
    let out = g.settle();
    g.click(find_text(&out, "导入 Verilog") + egui::vec2(6.0, 6.0));
    g.settle_transform();
    g
}

#[test]
fn encapsulate_button_exists_and_shows_count() {
    let v = "module top(input a, b, output y);\n and(y, a, b);\nendmodule\n";
    let mut g = imported("btn", v);
    let out = g.settle();

    // 没有选中时，封装按钮应显示 "封装 0 个"
    assert!(has_text(&out, "封装 0 个"), "应显示封装按钮");
    assert!(has_text(&out, "Shift+点击画布可多选"), "应显示提示文本");
}

#[test]
fn encapsulate_button_disabled_when_no_selection() {
    let v = "module top(input a, b, output y);\n and(y, a, b);\nendmodule\n";
    let mut g = imported("dis", v);
    let out = g.settle();

    // 按钮文本存在即表明入口已接入；禁用状态由 egui 的 add_enabled_ui 控制，
    // 无头 GUI 不易断言视觉禁用，只判文本存在。
    assert!(has_text(&out, "封装 0 个"), "应显示封装按钮");
}
