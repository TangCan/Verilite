//! Bounded diagnostic sink (mirrors verilite-app::diag without egui).

use std::collections::VecDeque;

use verilite_core::Diagnostic;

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

    pub fn take_all(&mut self) -> Vec<Diagnostic> {
        self.items.drain(..).collect()
    }

    pub fn clear(&mut self) {
        self.items.clear();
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
}

impl Default for DiagnosticSink {
    fn default() -> Self {
        Self::new()
    }
}
