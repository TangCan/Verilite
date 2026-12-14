//! C ABI escape hatch (IDL: hand-rolled `dart:ffi` / non-Flutter hosts).
//!
//! Opaque `VeriliteSession*` plus UTF-8 JSON / integer returns. Callers free strings
//! with [`verilite_ffi_string_free`].
//!
//! These entry points are intentionally `extern "C"` (not Rust `unsafe fn`) so C and
//! Dart can call them; pointer validity is a host contract.

#![allow(clippy::not_unsafe_ptr_arg_deref)]

use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int};

use verilite_core::{GraphId, NodeId, NodeKind, PortId, PortKind, PrimitiveParams};

use crate::session::Session;
use crate::version::{ABI_MAJOR, ABI_MINOR, IDL_VERSION};

pub struct VeriliteSession(Session);

fn session_mut<'a>(ptr: *mut VeriliteSession) -> Option<&'a mut Session> {
    if ptr.is_null() {
        None
    } else {
        // Safety: host must pass a pointer from verilite_ffi_session_create.
        Some(&mut unsafe { &mut *ptr }.0)
    }
}

fn ok_string(s: String) -> *mut c_char {
    CString::new(s)
        .unwrap_or_else(|_| CString::new("interior nul").expect("static"))
        .into_raw()
}

fn err_json(code: &str, message: &str) -> *mut c_char {
    ok_string(format!(
        r#"{{"ok":false,"code":"{code}","message":{}}}"#,
        serde_json::to_string(message).unwrap_or_else(|_| "\"error\"".into())
    ))
}

fn result_json<T: serde::Serialize>(r: Result<T, crate::dto::FfiError>) -> *mut c_char {
    match r {
        Ok(v) => match serde_json::to_string(&serde_json::json!({ "ok": true, "value": v })) {
            Ok(s) => ok_string(s),
            Err(e) => err_json("Internal", &e.to_string()),
        },
        Err(e) => match serde_json::to_string(&serde_json::json!({
            "ok": false,
            "code": format!("{:?}", e.code),
            "message": e.message,
            "diagnostics": e.diagnostics,
        })) {
            Ok(s) => ok_string(s),
            Err(err) => err_json("Internal", &err.to_string()),
        },
    }
}

#[no_mangle]
pub extern "C" fn verilite_ffi_idl_version() -> *mut c_char {
    ok_string(IDL_VERSION.into())
}

#[no_mangle]
pub extern "C" fn verilite_ffi_abi_major() -> u16 {
    ABI_MAJOR
}

#[no_mangle]
pub extern "C" fn verilite_ffi_abi_minor() -> u16 {
    ABI_MINOR
}

#[no_mangle]
pub extern "C" fn verilite_ffi_string_free(s: *mut c_char) {
    if s.is_null() {
        return;
    }
    // Safety: string from ok_string / result_json.
    unsafe {
        drop(CString::from_raw(s));
    }
}

#[no_mangle]
pub extern "C" fn verilite_ffi_session_create() -> *mut VeriliteSession {
    Box::into_raw(Box::new(VeriliteSession(Session::create())))
}

#[no_mangle]
pub extern "C" fn verilite_ffi_session_destroy(ptr: *mut VeriliteSession) {
    if ptr.is_null() {
        return;
    }
    unsafe {
        drop(Box::from_raw(ptr));
    }
}

#[no_mangle]
pub extern "C" fn verilite_ffi_session_load_project_json(
    ptr: *mut VeriliteSession,
    json: *const c_char,
) -> *mut c_char {
    let Some(session) = session_mut(ptr) else {
        return err_json("Internal", "null session");
    };
    if json.is_null() {
        return err_json("LoadJson", "null json");
    }
    let json = unsafe { CStr::from_ptr(json) }.to_string_lossy();
    result_json(session.load_project_json(&json).map(|_| ()))
}

#[no_mangle]
pub extern "C" fn verilite_ffi_session_project_to_json(ptr: *mut VeriliteSession) -> *mut c_char {
    let Some(session) = session_mut(ptr) else {
        return err_json("Internal", "null session");
    };
    result_json(session.project_to_json())
}

#[no_mangle]
pub extern "C" fn verilite_ffi_session_apply_and_rebuild(ptr: *mut VeriliteSession) -> *mut c_char {
    let Some(session) = session_mut(ptr) else {
        return err_json("Internal", "null session");
    };
    result_json(session.apply_and_rebuild().map(|_| ()))
}

#[no_mangle]
pub extern "C" fn verilite_ffi_session_step_cycle(ptr: *mut VeriliteSession) -> *mut c_char {
    let Some(session) = session_mut(ptr) else {
        return err_json("Internal", "null session");
    };
    result_json(session.step_cycle())
}

#[no_mangle]
pub extern "C" fn verilite_ffi_session_step_delta(ptr: *mut VeriliteSession) -> *mut c_char {
    let Some(session) = session_mut(ptr) else {
        return err_json("Internal", "null session");
    };
    result_json(session.step_delta())
}

#[no_mangle]
pub extern "C" fn verilite_ffi_session_is_pending(ptr: *mut VeriliteSession) -> c_int {
    let Some(session) = session_mut(ptr) else {
        return -1;
    };
    match session.is_pending() {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "C" fn verilite_ffi_session_revision(ptr: *mut VeriliteSession, out: *mut u64) -> c_int {
    let Some(session) = session_mut(ptr) else {
        return -1;
    };
    if out.is_null() {
        return -2;
    }
    match session.revision() {
        Ok(v) => {
            unsafe {
                *out = v;
            }
            0
        }
        Err(_) => -4,
    }
}

#[no_mangle]
pub extern "C" fn verilite_ffi_session_take_diagnostics(ptr: *mut VeriliteSession) -> *mut c_char {
    let Some(session) = session_mut(ptr) else {
        return err_json("Internal", "null session");
    };
    result_json(session.take_diagnostics())
}

#[no_mangle]
pub extern "C" fn verilite_ffi_session_export_verilog(
    ptr: *mut VeriliteSession,
    graph: u64,
) -> *mut c_char {
    let Some(session) = session_mut(ptr) else {
        return err_json("Internal", "null session");
    };
    result_json(session.export_verilog(graph as GraphId))
}

/// `kind` is the `NodeKind` discriminant as `Debug` name, e.g. `"And"`, `"Not"`, `"Input"`.
#[no_mangle]
pub extern "C" fn verilite_ffi_session_edit_add_node(
    ptr: *mut VeriliteSession,
    graph: u64,
    kind: *const c_char,
    name: *const c_char,
    out_node: *mut u64,
) -> c_int {
    let Some(session) = session_mut(ptr) else {
        return -1;
    };
    if kind.is_null() || name.is_null() || out_node.is_null() {
        return -2;
    }
    let kind_s = unsafe { CStr::from_ptr(kind) }.to_string_lossy();
    let name_s = unsafe { CStr::from_ptr(name) }.to_string_lossy();
    let Ok(kind) = parse_node_kind(&kind_s) else {
        return -3;
    };
    let params = default_params_for(kind);
    match session.edit_add_node(graph as GraphId, kind, &name_s, params) {
        Ok(id) => {
            unsafe {
                *out_node = id;
            }
            0
        }
        Err(_) => -4,
    }
}

#[no_mangle]
pub extern "C" fn verilite_ffi_session_edit_move_node(
    ptr: *mut VeriliteSession,
    graph: u64,
    node: u64,
    x: f32,
    y: f32,
) -> c_int {
    let Some(session) = session_mut(ptr) else {
        return -1;
    };
    if session
        .edit_move_node(graph as GraphId, node as NodeId, [x, y])
        .is_ok()
    {
        0
    } else {
        -4
    }
}

#[no_mangle]
pub extern "C" fn verilite_ffi_session_graph_snapshot(
    ptr: *mut VeriliteSession,
    graph: u64,
) -> *mut c_char {
    let Some(session) = session_mut(ptr) else {
        return err_json("Internal", "null session");
    };
    result_json(session.graph_snapshot(graph as GraphId))
}

#[no_mangle]
pub extern "C" fn verilite_ffi_session_root_graph(
    ptr: *mut VeriliteSession,
    out_graph: *mut u64,
) -> c_int {
    let Some(session) = session_mut(ptr) else {
        return -1;
    };
    if out_graph.is_null() {
        return -2;
    }
    match session.root_graph() {
        Ok(id) => {
            unsafe {
                *out_graph = id;
            }
            0
        }
        Err(_) => -4,
    }
}

#[no_mangle]
pub extern "C" fn verilite_ffi_session_edit_connect(
    ptr: *mut VeriliteSession,
    graph: u64,
    from_node: u64,
    from_port: u64,
    to_node: u64,
    to_port: u64,
    out_wire: *mut u64,
) -> c_int {
    let Some(session) = session_mut(ptr) else {
        return -1;
    };
    if out_wire.is_null() {
        return -2;
    }
    match session.edit_connect(
        graph as GraphId,
        from_node as NodeId,
        from_port as PortId,
        to_node as NodeId,
        to_port as PortId,
    ) {
        Ok(id) => {
            unsafe {
                *out_wire = id;
            }
            0
        }
        Err(_) => -4,
    }
}

#[no_mangle]
pub extern "C" fn verilite_ffi_session_undo(ptr: *mut VeriliteSession) -> c_int {
    let Some(session) = session_mut(ptr) else {
        return -1;
    };
    if session.undo().is_ok() {
        0
    } else {
        -4
    }
}

#[no_mangle]
pub extern "C" fn verilite_ffi_session_redo(ptr: *mut VeriliteSession) -> c_int {
    let Some(session) = session_mut(ptr) else {
        return -1;
    };
    if session.redo().is_ok() {
        0
    } else {
        -4
    }
}

fn parse_node_kind(s: &str) -> Result<NodeKind, ()> {
    // M3 palette P0 subset (+ a few extras used by shell).
    Ok(match s {
        "Input" => NodeKind::Input,
        "Output" => NodeKind::Output,
        "Const" => NodeKind::Const,
        "Clock" => NodeKind::Clock,
        "Reset" => NodeKind::Reset,
        "Enable" => NodeKind::Enable,
        "And" => NodeKind::And,
        "Or" => NodeKind::Or,
        "Xor" => NodeKind::Xor,
        "Not" => NodeKind::Not,
        "LogicNot" => NodeKind::LogicNot,
        "Add" => NodeKind::Add,
        "Sub" => NodeKind::Sub,
        "Mux" => NodeKind::Mux,
        "Dff" => NodeKind::Dff,
        "Lut" => NodeKind::Lut,
        "Slice" => NodeKind::Slice,
        "Concat" => NodeKind::Concat,
        "Resize" => NodeKind::Resize,
        _ => return Err(()),
    })
}

fn default_params_for(kind: NodeKind) -> Option<PrimitiveParams> {
    match kind {
        NodeKind::Input | NodeKind::Output => {
            Some(PrimitiveParams::Boundary {
                port_kind: PortKind::Data,
            })
        }
        _ => None,
    }
}
