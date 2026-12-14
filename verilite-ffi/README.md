# verilite-ffi

FFI session API for Verilite (IDL v0.1). Lets Flutter / HarmonyOS / other hosts drive
`verilite-core` + `verilite-sim` without linking `verilite-app` (egui).

## Binding stack

- **Primary:** [flutter_rust_bridge](https://github.com/fzyzcjy/flutter_rust_bridge) 2.11  
  Free functions in `api` are the intended FRB surface. Enable `--features frb` when
  generating bindings so `flutter_rust_bridge` is on the dependency graph.
- **Escape hatch:** C ABI in `c_abi` (`cdylib` / `staticlib`).

## M1 surface

- `session_load_project_json` / `project_to_json` (bytes/text, no paths)
- Edit intents: add/connect/move/remove, undo/redo
- `apply_and_rebuild`, `step_cycle` / `step_delta`, diagnostics drain
- `export_verilog` → UTF-8 text

See Project store doc `docs/ffi-session-idl.md` for the full IDL.

## Tests

```bash
cargo test -p verilite-ffi
```
