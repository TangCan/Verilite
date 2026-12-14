import 'dart:ffi';
import 'dart:io';

import 'package:ffi/ffi.dart';

/// Low-level bindings to `verilite-ffi` C ABI (escape hatch until FRB codegen lands).
final class VeriliteBindings {
  VeriliteBindings(this.lib);

  final DynamicLibrary lib;

  static DynamicLibrary openDefault() {
    if (Platform.isAndroid) {
      return DynamicLibrary.open('libverilite_ffi.so');
    }
    if (Platform.isLinux) {
      final env = Platform.environment['VERILITE_FFI_LIB'];
      if (env != null && env.isNotEmpty) {
        return DynamicLibrary.open(env);
      }
      final candidates = <String>[
        'linux/libs/libverilite_ffi.so',
        '../target/release/libverilite_ffi.so',
        'target/release/libverilite_ffi.so',
        'libverilite_ffi.so',
      ];
      for (final path in candidates) {
        final f = File(path);
        if (f.existsSync()) {
          return DynamicLibrary.open(f.absolute.path);
        }
      }
      return DynamicLibrary.open('libverilite_ffi.so');
    }
    throw UnsupportedError(
      'verilite_ffi native lib not wired for ${Platform.operatingSystem}',
    );
  }

  late final Pointer<Void> Function() sessionCreate = lib
      .lookup<NativeFunction<Pointer<Void> Function()>>('verilite_ffi_session_create')
      .asFunction();

  late final void Function(Pointer<Void>) sessionDestroy = lib
      .lookup<NativeFunction<Void Function(Pointer<Void>)>>('verilite_ffi_session_destroy')
      .asFunction();

  late final Pointer<Utf8> Function() idlVersion = lib
      .lookup<NativeFunction<Pointer<Utf8> Function()>>('verilite_ffi_idl_version')
      .asFunction();

  late final void Function(Pointer<Utf8>) stringFree = lib
      .lookup<NativeFunction<Void Function(Pointer<Utf8>)>>('verilite_ffi_string_free')
      .asFunction();

  late final Pointer<Utf8> Function(Pointer<Void>, Pointer<Utf8>) loadProjectJson = lib
      .lookup<NativeFunction<Pointer<Utf8> Function(Pointer<Void>, Pointer<Utf8>)>>(
        'verilite_ffi_session_load_project_json',
      )
      .asFunction();

  late final Pointer<Utf8> Function(Pointer<Void>) projectToJson = lib
      .lookup<NativeFunction<Pointer<Utf8> Function(Pointer<Void>)>>(
        'verilite_ffi_session_project_to_json',
      )
      .asFunction();

  late final Pointer<Utf8> Function(Pointer<Void>) applyAndRebuild = lib
      .lookup<NativeFunction<Pointer<Utf8> Function(Pointer<Void>)>>(
        'verilite_ffi_session_apply_and_rebuild',
      )
      .asFunction();

  late final Pointer<Utf8> Function(Pointer<Void>) stepCycle = lib
      .lookup<NativeFunction<Pointer<Utf8> Function(Pointer<Void>)>>(
        'verilite_ffi_session_step_cycle',
      )
      .asFunction();

  late final Pointer<Utf8> Function(Pointer<Void>) stepDelta = lib
      .lookup<NativeFunction<Pointer<Utf8> Function(Pointer<Void>)>>(
        'verilite_ffi_session_step_delta',
      )
      .asFunction();

  late final Pointer<Utf8> Function(Pointer<Void>) takeDiagnostics = lib
      .lookup<NativeFunction<Pointer<Utf8> Function(Pointer<Void>)>>(
        'verilite_ffi_session_take_diagnostics',
      )
      .asFunction();

  late final Pointer<Utf8> Function(Pointer<Void>, int) exportVerilog = lib
      .lookup<NativeFunction<Pointer<Utf8> Function(Pointer<Void>, Uint64)>>(
        'verilite_ffi_session_export_verilog',
      )
      .asFunction();

  late final int Function(Pointer<Void>) isPending = lib
      .lookup<NativeFunction<Int32 Function(Pointer<Void>)>>('verilite_ffi_session_is_pending')
      .asFunction();

  late final int Function(Pointer<Void>, Pointer<Uint64>) revision = lib
      .lookup<NativeFunction<Int32 Function(Pointer<Void>, Pointer<Uint64>)>>(
        'verilite_ffi_session_revision',
      )
      .asFunction();
}
