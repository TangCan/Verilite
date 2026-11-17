//! 画布级快捷键（设计 §7.7 快捷键表）。
//!
//! 判定与执行都放成自由函数：`eframe::App::ui` 需要 `&mut Frame`，无头测试构造不出来，
//! 只有纯函数才能同时被 app 和测试驱动。

use egui::{Context, Key, Modifiers};

use crate::bridge::EditorHandle;

/// §7.7：Ctrl+Z 撤销，Ctrl+Y / Ctrl+Shift+Z 重做。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shortcut {
    Undo,
    Redo,
}

impl Shortcut {
    /// 键位判定。`shift` 是 Undo/Redo 的分流位，必须参与匹配，
    /// 否则 Ctrl+Shift+Z 会同时命中两条绑定。
    fn of(key: Key, m: &Modifiers) -> Option<Self> {
        if !(m.command || m.ctrl) || m.alt {
            return None;
        }
        match key {
            Key::Z if m.shift => Some(Self::Redo),
            Key::Z => Some(Self::Undo),
            Key::Y if !m.shift => Some(Self::Redo),
            _ => None,
        }
    }

    /// 读取本次按键。文本框持有焦点时不响应：那是 `TextEdit` 自己的撤销域，
    /// 冒泡到图编辑会撤掉用户没打算动的节点。
    ///
    /// 必须逐事件读 `modifiers`，不能用 `i.modifiers` 或 `key_pressed`：两者比的是
    /// egui 累计的当前修饰键，而一个 `Event::Key` 自带的那组才是这次组合键真正按下的。
    pub fn take(ctx: &Context) -> Option<Self> {
        if ctx.memory(|m| m.focused().is_some()) {
            return None;
        }
        ctx.input(|i| {
            i.events.iter().find_map(|e| match e {
                egui::Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } => Self::of(*key, modifiers),
                _ => None,
            })
        })
    }

    fn apply(self, editor: &mut EditorHandle) {
        let mut e = editor.editor();
        match self {
            Self::Undo if e.can_undo() => {
                let _ = e.undo();
            }
            Self::Redo if e.can_redo() => {
                let _ = e.redo();
            }
            _ => {}
        }
    }
}

/// 本帧快捷键 → 内核动作。返回是否消费了一次快捷键。
pub fn handle(ctx: &Context, editor: &mut EditorHandle) -> bool {
    match Shortcut::take(ctx) {
        Some(sc) => {
            sc.apply(editor);
            true
        }
        None => false,
    }
}
