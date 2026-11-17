//! 时间游标与波形切片（设计 §6.3）。

use verilite_core::{LogicVec, Phase};

/// `cycle` 在无主时钟时恒为 `None`（需求 §4.6.7）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimeCursor {
    pub tick: u64,
    pub cycle: Option<u64>,
    pub phase: Phase,
    pub delta: u32,
}

impl Default for TimeCursor {
    fn default() -> Self {
        // `cycle` 由 `Simulator::new` 按有无主时钟改写：无主时钟图必须保持 `None`（需求 §4.6.7）。
        Self {
            tick: 0,
            cycle: None,
            phase: Phase::Rising,
            delta: 0,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct WaveSlice<'a> {
    pub changes: &'a [(u64, LogicVec)],
}
