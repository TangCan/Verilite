//! Verilite FFI session API (IDL v0.1).
//!
//! - Rust / FRB hosts: [`api`] free functions and [`session::Session`].
//! - C ABI escape hatch: [`c_abi`].
//!
//! Does **not** depend on `verilite-app` / egui so Android and other mobile
//! targets stay free of the desktop GUI stack.

#![deny(clippy::unwrap_used)]

pub mod api;
pub mod c_abi;
pub mod diag_sink;
pub mod dto;
pub mod editor;
pub mod session;
pub mod sim;
pub mod version;

pub use api::*;
pub use dto::{FfiError, FfiErrorCode, FfiResult};
pub use session::Session;
pub use version::{AbiVersion, ABI_MAJOR, ABI_MINOR, IDL_VERSION};
