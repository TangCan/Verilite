//! Verilite frontend: Verilog 导入（`parse` → `elaborate` → `check_all`）。
//!
//! P0 对外只有 `import`（设计 §6.4）：`parse` / `elaborate` / `instance_paths` 与五个内部模块
//! 自 T2-07 起收口为 crate 内可见，判据测试随之内移为 `#[cfg(test)]` 模块。

mod ast;
mod elaborate;
mod import;
mod lex;
mod parse;
mod span;

pub use import::{import, ImportError};
pub use verilite_core::LoadedProject;
