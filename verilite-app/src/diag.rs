//! 诊断汇聚（设计 §6.8 / §9.3，需求 NFR-12）。

use std::collections::VecDeque;

use verilite_core::Diagnostic;

/// NFR-12：默认上限 10000 条。
pub const DEFAULT_CAPACITY: usize = 10_000;

pub struct DiagnosticSink {
    capacity: usize,
    items: VecDeque<Diagnostic>,
    dropped: u64,
}

impl DiagnosticSink {
    pub fn new() -> Self {
        Self::with_capacity(DEFAULT_CAPACITY)
    }

    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            capacity: capacity.max(1),
            items: VecDeque::new(),
            dropped: 0,
        }
    }

    pub fn push(&mut self, d: Diagnostic) {
        if self.items.len() == self.capacity {
            self.items.pop_front();
            self.dropped += 1;
        }
        self.items.push_back(d);
    }

    pub fn push_many(&mut self, ds: impl IntoIterator<Item = Diagnostic>) {
        for d in ds {
            self.push(d);
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = &Diagnostic> {
        self.items.iter()
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn dropped_count(&self) -> u64 {
        self.dropped
    }

    pub fn clear(&mut self) {
        self.items.clear();
        self.dropped = 0;
    }
}

impl Default for DiagnosticSink {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use verilite_core::{DiagCode, Severity};

    fn d(n: u32) -> Diagnostic {
        Diagnostic::info(DiagCode::Other, n.to_string())
    }

    #[test]
    fn default_capacity_is_ten_thousand() {
        let s = DiagnosticSink::new();
        assert_eq!(s.capacity, DEFAULT_CAPACITY);
        assert_eq!(DEFAULT_CAPACITY, 10_000);
        assert!(s.is_empty());
        assert_eq!(s.dropped_count(), 0);
    }

    #[test]
    fn push_preserves_order() {
        let mut s = DiagnosticSink::new();
        s.push(d(1));
        s.push(d(2));
        s.push_many([d(3), d(4)]);
        let msgs: Vec<&str> = s.iter().map(|x| x.message.as_str()).collect();
        assert_eq!(msgs, ["1", "2", "3", "4"]);
        assert_eq!(s.len(), 4);
        assert_eq!(s.dropped_count(), 0);
    }

    #[test]
    fn overflow_drops_oldest_and_counts() {
        let mut s = DiagnosticSink::with_capacity(3);
        s.push_many((0..5).map(d));
        let msgs: Vec<&str> = s.iter().map(|x| x.message.as_str()).collect();
        assert_eq!(msgs, ["2", "3", "4"]);
        assert_eq!(s.len(), 3);
        assert_eq!(s.dropped_count(), 2);
    }

    #[test]
    fn ten_thousand_and_one_keeps_latest_ten_thousand() {
        let mut s = DiagnosticSink::new();
        s.push_many((0..10_001).map(d));
        assert_eq!(s.len(), 10_000);
        assert_eq!(s.dropped_count(), 1);
        assert_eq!(s.iter().next().unwrap().message, "1");
        assert_eq!(s.iter().last().unwrap().message, "10000");
    }

    #[test]
    fn dropped_count_is_cumulative_across_batches() {
        let mut s = DiagnosticSink::with_capacity(2);
        s.push_many((0..4).map(d));
        s.push_many((4..8).map(d));
        assert_eq!(s.dropped_count(), 6);
        let msgs: Vec<&str> = s.iter().map(|x| x.message.as_str()).collect();
        assert_eq!(msgs, ["6", "7"]);
    }

    #[test]
    fn clear_empties_buffer_and_counter() {
        let mut s = DiagnosticSink::with_capacity(2);
        s.push_many((0..5).map(d));
        s.clear();
        assert!(s.is_empty());
        assert_eq!(s.dropped_count(), 0);
        s.push(d(9));
        assert_eq!(s.len(), 1);
        assert_eq!(s.dropped_count(), 0);
    }

    #[test]
    fn all_severities_are_retained() {
        let mut s = DiagnosticSink::new();
        s.push_many([
            Diagnostic::error(DiagCode::WidthMismatch, "e"),
            Diagnostic::warning(DiagCode::MultiDriver, "w"),
            Diagnostic::info(DiagCode::StimulusKeyOrphaned, "i"),
        ]);
        let sev: Vec<Severity> = s.iter().map(|x| x.severity).collect();
        assert_eq!(sev, [Severity::Error, Severity::Warning, Severity::Info]);
    }

    #[test]
    fn zero_capacity_is_clamped_to_one() {
        let mut s = DiagnosticSink::with_capacity(0);
        s.push_many((0..3).map(d));
        assert_eq!(s.len(), 1);
        assert_eq!(s.iter().next().unwrap().message, "2");
        assert_eq!(s.dropped_count(), 2);
    }
}
