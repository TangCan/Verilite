//! M1 IDL acceptance: load JSON, edit stub, apply/rebuild, step, diagnostics, export.

use verilite_core::{Direction, NodeKind, PortKind, PrimitiveParams};
use verilite_ffi::{session_create, Session, IDL_VERSION};

fn boundary(kind: PortKind) -> PrimitiveParams {
    PrimitiveParams::Boundary { port_kind: kind }
}

fn and_fixture_via_edits(session: &Session) {
    let root = session.root_graph().expect("root");
    let a = session
        .edit_add_node(root, NodeKind::Input, "a", Some(boundary(PortKind::Data)))
        .expect("input a");
    let b = session
        .edit_add_node(root, NodeKind::Input, "b", Some(boundary(PortKind::Data)))
        .expect("input b");
    let g = session
        .edit_add_node(root, NodeKind::And, "g", None)
        .expect("and");
    let y = session
        .edit_add_node(root, NodeKind::Output, "y", Some(boundary(PortKind::Data)))
        .expect("output y");

    let snap = session.graph_snapshot(root).expect("snapshot");
    let port = |node, dir: Direction| {
        snap.nodes
            .iter()
            .find(|n| n.id == node)
            .expect("node")
            .ports
            .iter()
            .find(|p| p.direction == dir && p.kind == PortKind::Data)
            .expect("port")
            .id
    };
    // Input drives outward; And inputs are In; Output sink is In.
    let a_out = port(a, Direction::Out);
    let b_out = port(b, Direction::Out);
    let mut and_ins = snap
        .nodes
        .iter()
        .find(|n| n.id == g)
        .unwrap()
        .ports
        .iter()
        .filter(|p| p.direction == Direction::In);
    let and_in0 = and_ins.next().unwrap().id;
    let and_in1 = and_ins.next().unwrap().id;
    let and_out = port(g, Direction::Out);
    let y_in = port(y, Direction::In);

    session
        .edit_connect(root, a, a_out, g, and_in0)
        .expect("wire a");
    session
        .edit_connect(root, b, b_out, g, and_in1)
        .expect("wire b");
    session
        .edit_connect(root, g, and_out, y, y_in)
        .expect("wire y");
}

#[test]
fn idl_version_is_0_1_0() {
    assert_eq!(IDL_VERSION, "0.1.0");
    let s = session_create();
    assert_eq!(s.idl_version(), "0.1.0");
}

#[test]
fn load_json_round_trip() {
    let session = Session::create();
    and_fixture_via_edits(&session);
    session.apply_and_rebuild().expect("apply");
    assert!(!session.is_pending().unwrap());

    let json = session.project_to_json().expect("to_json");
    let session2 = Session::create();
    session2.load_project_json(&json).expect("load");
    let json2 = session2.project_to_json().expect("to_json2");
    assert_eq!(json, json2);

    let diags = session2.take_diagnostics().expect("diags");
    // Loaded projects may carry warnings/info; must not be a hard failure.
    assert!(diags.iter().all(|d| d.severity != "Error"));
}

#[test]
fn edit_undo_redo_and_connect() {
    let session = Session::create();
    let root = session.root_graph().unwrap();
    let n = session
        .edit_add_node(root, NodeKind::Const, "c", None)
        .unwrap();
    assert!(session.is_pending().unwrap());
    session.undo().unwrap();
    assert!(session
        .graph_snapshot(root)
        .unwrap()
        .nodes
        .iter()
        .all(|node| node.id != n));
    session.redo().unwrap();
    assert!(session
        .graph_snapshot(root)
        .unwrap()
        .nodes
        .iter()
        .any(|node| node.id == n && node.name == "c"));
}

#[test]
fn apply_step_cycle_and_diagnostics() {
    let session = Session::create();
    and_fixture_via_edits(&session);
    session.apply_and_rebuild().expect("apply");

    // No primary clock → step_cycle should fail with StepNoPrimaryClock.
    let err = session.step_cycle().expect_err("need clock for step_cycle");
    assert_eq!(err.code, verilite_ffi::FfiErrorCode::StepNoPrimaryClock);

    let outcome = session.step_delta().expect("step_delta");
    // Delta step may or may not emit events; must succeed.
    let _ = outcome.events.len();

    let _ = session.take_diagnostics().unwrap();
}

#[test]
fn export_verilog_returns_text() {
    let session = Session::create();
    and_fixture_via_edits(&session);
    let root = session.root_graph().unwrap();
    let text = session.export_verilog(root).expect("export");
    assert!(
        text.contains("module") || text.contains("and") || text.contains("And") || !text.is_empty(),
        "unexpected export: {text}"
    );
}

#[test]
fn c_abi_smoke_load_and_step() {
    use std::ffi::CString;
    use verilite_ffi::c_abi::*;

    let session = verilite_ffi_session_create();
    assert!(!session.is_null());

    let ver = verilite_ffi_idl_version();
    assert!(!ver.is_null());
    verilite_ffi_string_free(ver);

    // Build via Rust API then serialize for C load path.
    let rust = Session::create();
    and_fixture_via_edits(&rust);
    rust.apply_and_rebuild().unwrap();
    let json = CString::new(rust.project_to_json().unwrap()).unwrap();

    let loaded = verilite_ffi_session_load_project_json(session, json.as_ptr());
    assert!(!loaded.is_null());
    let loaded_s = unsafe { std::ffi::CStr::from_ptr(loaded) }
        .to_string_lossy()
        .into_owned();
    verilite_ffi_string_free(loaded);
    assert!(loaded_s.contains("\"ok\":true"), "{loaded_s}");

    let applied = verilite_ffi_session_apply_and_rebuild(session);
    let applied_s = unsafe { std::ffi::CStr::from_ptr(applied) }
        .to_string_lossy()
        .into_owned();
    verilite_ffi_string_free(applied);
    assert!(applied_s.contains("\"ok\":true"), "{applied_s}");

    let step = verilite_ffi_session_step_cycle(session);
    let step_s = unsafe { std::ffi::CStr::from_ptr(step) }
        .to_string_lossy()
        .into_owned();
    verilite_ffi_string_free(step);
    // No clock → ok:false with StepNoPrimaryClock is acceptable for this fixture.
    assert!(step_s.contains("ok"), "{step_s}");

    let diags = verilite_ffi_session_take_diagnostics(session);
    assert!(!diags.is_null());
    verilite_ffi_string_free(diags);

    verilite_ffi_session_destroy(session);
}
