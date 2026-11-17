//! 右栏检视器的页签（设计 §7.7 面板落点）。
//!
//! 三块面板并列会把 1280×800 下的画布压窄，垂直并列又让每块都不够高；
//! 故按页签共用同一列，画布尺寸与阶段 0 其余布局保持一致。

use egui::Ui;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Inspector {
    Properties,
    Stimulus,
    Keys,
}

pub const TABS: [Inspector; 3] = [Inspector::Properties, Inspector::Stimulus, Inspector::Keys];

impl Inspector {
    pub fn label(self) -> &'static str {
        match self {
            Inspector::Properties => "属性",
            Inspector::Stimulus => "激励",
            Inspector::Keys => "已删除键",
        }
    }
}

/// 页签条本身：调用方按返回的当前页签画对应面板。
pub fn tab_bar(ui: &mut Ui, tab: &mut Inspector) {
    ui.horizontal(|ui| {
        for t in TABS {
            ui.selectable_value(tab, t, t.label());
        }
    });
    ui.separator();
}
