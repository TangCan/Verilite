//! Verilite emit: `CircuitGraph` to structural Verilog.

pub mod emit;
pub mod naming;

pub use emit::{emit, EmitError};
