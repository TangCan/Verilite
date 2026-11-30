//! Verilite app: GUI、交互、诊断汇聚。

pub mod app;
pub mod bridge;
pub mod diag;
pub mod error;
pub mod fonts;
pub mod performance;
pub mod startup;
pub mod ui;
pub mod waveform_export;

pub use app::VeriliteApp;
pub use bridge::{
    load_project, step_error_diagnostic, EditorHandle, SimHandle, DEFAULT_FRAME_BUDGET,
    DEFAULT_RUN_CYCLES_MAX,
};
pub use diag::{DiagnosticSink, DEFAULT_CAPACITY};
pub use error::ApplyError;
pub use startup::mark_startup;
