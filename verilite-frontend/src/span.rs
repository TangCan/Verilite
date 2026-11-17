//! 源码位置与诊断定位（需求 FR-VF-05 保留源码位置、FR-VF-07 文件 / 行 / 列）。
//!
//! 解析器的错误只记**字节偏移**，行列一律由 [`Source::locate`] 现算：偏移是解析期唯一可靠的量，
//! 而行列表在构造 `Source` 时一次算好，避免每条诊断重新扫全文。

use verilite_core::SourceLoc;

/// 一段源码的字节区间：`start` 含，`end` 不含。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

impl Span {
    pub fn new(start: usize, end: usize) -> Self {
        Self { start, end }
    }

    /// 覆盖两端的最小区间（`a[3:0]` 这类由多个 token 拼成的构造用它）。
    pub fn join(self, other: Span) -> Self {
        Self {
            start: self.start.min(other.start),
            end: self.end.max(other.end),
        }
    }
}

/// 一个输入文件：名字、全文、行首偏移表。
#[derive(Debug, Clone)]
pub struct Source {
    pub file: String,
    pub text: String,
    line_starts: Vec<usize>,
}

impl Source {
    pub fn new(file: impl Into<String>, text: impl Into<String>) -> Self {
        let text = text.into();
        let mut line_starts = vec![0usize];
        for (i, ch) in text.char_indices() {
            if ch == '\n' {
                line_starts.push(i + 1);
            }
        }
        Self {
            file: file.into(),
            text,
            line_starts,
        }
    }

    /// 字节偏移 → 1 基的行 / 列。越界偏移钳到文末，定位永不失败。
    pub fn locate(&self, offset: usize) -> SourceLoc {
        let offset = offset.min(self.text.len());
        let line_i = match self.line_starts.binary_search(&offset) {
            Ok(i) => i,
            Err(i) => i - 1,
        };
        let start = self.line_starts[line_i];
        let column = self.text[start..offset].chars().count() + 1;
        SourceLoc {
            file: self.file.clone(),
            line: (line_i + 1) as u32,
            column: column as u32,
        }
    }

    /// 该偏移所在行的原文（去行尾空白），用于诊断里的上下文片段。
    pub fn snippet(&self, offset: usize) -> &str {
        let offset = offset.min(self.text.len());
        let line_i = match self.line_starts.binary_search(&offset) {
            Ok(i) => i,
            Err(i) => i - 1,
        };
        let start = self.line_starts[line_i];
        let rest = &self.text[start..];
        let end = rest.find('\n').unwrap_or(rest.len());
        rest[..end].trim_end_matches(['\r', ' ', '\t'])
    }
}
