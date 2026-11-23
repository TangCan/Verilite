//! 层次导航（需求 SC-05 / FR-GUI-12，设计 §7.7）：双击进入子图、面包屑返回。
//!
//! 导航链只是**视图状态**，不进 `CommandHistory`：进入/返回改的是「现在看哪张图」，
//! 撤销一个「返回」会把用户从正在编辑的子图里踢出去。

use egui::Ui;
use verilite_core::{GraphId, Project};

/// 从 root 走到当前图的图 ID 链，末位即当前图。
///
/// 只存 ID 不存名：图名可改，面包屑每次绘制现取，省掉一份会过期的缓存。
#[derive(Debug, Default)]
pub struct Nav {
    stack: Vec<GraphId>,
}

impl Nav {
    pub fn new() -> Self {
        Self::default()
    }

    /// 当前导航链（root → … → 当前图）。
    pub fn path(&self) -> &[GraphId] {
        &self.stack
    }

    /// 换图渠道不止一条（画布双击、子图面板点图名、诊断定位、换工程），只有前两条
    /// 经 `enter` / `back_to`。凡链尾与当前图对不上，就是别的渠道跳切过来的：链说的
    /// 是「怎么走到这里的」，跳切之后旧来路不再成立，故重置成单点。
    pub fn sync(&mut self, current: GraphId) {
        if self.stack.last() != Some(&current) {
            self.stack.clear();
            self.stack.push(current);
        }
    }

    /// 双击进入子图。调用方负责同帧把 `current` 切到该图。
    pub fn enter(&mut self, child: GraphId) {
        self.stack.push(child);
    }

    /// 面包屑点第 `idx` 级（0 = 链首）：截断到该级并返回应切到的图。
    /// 点末级（当前图）返回 `None`，不做无谓的重建。
    pub fn back_to(&mut self, idx: usize) -> Option<GraphId> {
        if idx + 1 >= self.stack.len() {
            return None;
        }
        self.stack.truncate(idx + 1);
        self.stack.last().copied()
    }

    /// 画一条 `top ▸ sub ▸ sub_sub`：末级是当前图（只是标题），其余每级可点回。
    pub fn bar(&mut self, ui: &mut Ui, project: &Project) -> Option<usize> {
        let last = self.stack.len().saturating_sub(1);
        let mut clicked = None;
        for (idx, id) in self.stack.iter().copied().enumerate() {
            if idx > 0 {
                ui.label("▸");
            }
            let name = graph_name(project, id);
            if idx == last {
                ui.strong(name);
            } else if ui.button(name).clicked() {
                clicked = Some(idx);
            }
        }
        clicked
    }
}

fn graph_name(project: &Project, id: GraphId) -> String {
    // 子图被删而链未及重置时仍要画得出：面包屑是找回 root 的唯一入口。
    project
        .graphs
        .get(&id)
        .map(|g| g.name.clone())
        .unwrap_or_else(|| format!("<{id} 已删除>"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enter_appends_to_the_back_of_the_chain() {
        let mut nav = Nav::new();
        nav.sync(0);
        nav.enter(7);
        nav.enter(9);
        assert_eq!(nav.path(), [0, 7, 9], "链必须是 root → … → 当前图的正序");
    }

    #[test]
    fn back_to_truncates_and_returns_the_graph_to_switch_to() {
        let mut nav = Nav::new();
        nav.sync(0);
        nav.enter(7);
        nav.enter(9);
        assert_eq!(nav.back_to(1), Some(7), "点中间级要停在它，而不是它的子图");
        assert_eq!(nav.path(), [0, 7], "截断之后走深的来路要丢掉");
        assert_eq!(nav.back_to(0), Some(0), "点链首要回到 root");
        assert_eq!(nav.path(), [0]);
    }

    #[test]
    fn clicking_the_current_level_changes_nothing() {
        let mut nav = Nav::new();
        nav.sync(0);
        nav.enter(7);
        assert_eq!(nav.back_to(1), None, "末级是当前图，不该当成返回");
        assert_eq!(nav.path(), [0, 7], "无谓的返回不得改动链");
        assert_eq!(nav.back_to(9), None, "越界下标同样判不出返回");
        assert_eq!(nav.path(), [0, 7]);
    }

    #[test]
    fn sync_rebuilds_the_chain_only_after_a_jump() {
        let mut nav = Nav::new();
        nav.sync(0);
        nav.enter(7);
        nav.sync(7);
        assert_eq!(nav.path(), [0, 7], "链尾与当前图相符：画布双击的来路要留着");
        nav.sync(3);
        assert_eq!(
            nav.path(),
            [3],
            "链尾对不上就是子图面板一类的跳切，旧来路不再成立"
        );
    }

    #[test]
    fn a_fresh_nav_has_no_chain_at_all() {
        let mut nav = Nav::new();
        assert!(nav.path().is_empty(), "新链不该自带 root");
        assert_eq!(nav.back_to(0), None, "空链上没有可点的级");
        nav.sync(4);
        assert_eq!(nav.path(), [4], "首帧由调用方把当前图交进来");
    }
}
