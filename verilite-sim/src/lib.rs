//! Verilite simulation kernel: event-driven scheduling and primitive evaluation.
//!
//! 内核唯一输入是 `verilite_core::FlatNetlist`（设计 §4.6）；`run_cycles` 不在内核接口里，
//! 由 app `SimHandle` 组合 `step_cycle` / `step_delta` 实现（§6.3、FR-SIM-05）。

pub mod config;
pub mod error;
pub mod eval;
pub mod outcome;
pub mod prim;
pub mod scheduler;
pub mod simulator;
pub mod time;

pub use config::SimConfig;
pub use error::{RebuildError, SimInitError, StepError, StimulusVectorError};
pub use eval::{seed, Seed};
pub use outcome::StepOutcome;
pub use scheduler::{BucketEvent, Scheduler};
pub use simulator::{Simulator, StimulusVectorStatus};
pub use time::{TimeCursor, WaveSlice};
