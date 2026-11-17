//! 仿真配置（设计 §6.3）。

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SimConfig {
    /// delta cycle 上限；达到即 `StepError::DeltaLimitExceeded`。
    pub delta_limit: u32,
    /// 每信号波形历史的容量。
    pub history_capacity: usize,
}

impl Default for SimConfig {
    fn default() -> Self {
        Self {
            delta_limit: 1000,
            history_capacity: 10000,
        }
    }
}
