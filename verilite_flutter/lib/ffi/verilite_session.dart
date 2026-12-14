import 'dart:convert';
import 'dart:ffi';

import 'package:ffi/ffi.dart';

import 'verilite_bindings.dart';

class FfiCallResult {
  FfiCallResult({
    required this.ok,
    this.value,
    this.code,
    this.message,
    this.diagnostics = const [],
  });

  final bool ok;
  final Object? value;
  final String? code;
  final String? message;
  final List<Map<String, dynamic>> diagnostics;

  factory FfiCallResult.fromJsonString(String raw) {
    final map = jsonDecode(raw) as Map<String, dynamic>;
    final diags = <Map<String, dynamic>>[];
    final rawDiags = map['diagnostics'];
    if (rawDiags is List) {
      for (final d in rawDiags) {
        if (d is Map<String, dynamic>) {
          diags.add(d);
        } else if (d is Map) {
          diags.add(Map<String, dynamic>.from(d));
        }
      }
    }
    return FfiCallResult(
      ok: map['ok'] == true,
      value: map['value'],
      code: map['code'] as String?,
      message: map['message'] as String?,
      diagnostics: diags,
    );
  }
}

/// High-level session wrapper over the C ABI.
class VeriliteSession {
  VeriliteSession._(this._bindings, this._ptr);

  final VeriliteBindings _bindings;
  final Pointer<Void> _ptr;
  bool _disposed = false;

  static VeriliteSession create({VeriliteBindings? bindings}) {
    final b = bindings ?? VeriliteBindings(VeriliteBindings.openDefault());
    final ptr = b.sessionCreate();
    if (ptr == nullptr) {
      throw StateError('verilite_ffi_session_create returned null');
    }
    return VeriliteSession._(b, ptr);
  }

  String idlVersion() {
    final p = _bindings.idlVersion();
    try {
      return p.toDartString();
    } finally {
      _bindings.stringFree(p);
    }
  }

  FfiCallResult _readJson(Pointer<Utf8> Function() call) {
    _ensureOpen();
    final p = call();
    try {
      return FfiCallResult.fromJsonString(p.toDartString());
    } finally {
      _bindings.stringFree(p);
    }
  }

  FfiCallResult loadProjectJson(String json) {
    _ensureOpen();
    final cJson = json.toNativeUtf8();
    try {
      final p = _bindings.loadProjectJson(_ptr, cJson);
      try {
        return FfiCallResult.fromJsonString(p.toDartString());
      } finally {
        _bindings.stringFree(p);
      }
    } finally {
      malloc.free(cJson);
    }
  }

  FfiCallResult projectToJson() => _readJson(() => _bindings.projectToJson(_ptr));

  FfiCallResult applyAndRebuild() => _readJson(() => _bindings.applyAndRebuild(_ptr));

  FfiCallResult stepCycle() => _readJson(() => _bindings.stepCycle(_ptr));

  FfiCallResult stepDelta() => _readJson(() => _bindings.stepDelta(_ptr));

  FfiCallResult takeDiagnostics() => _readJson(() => _bindings.takeDiagnostics(_ptr));

  FfiCallResult exportVerilog({int graphId = 0}) {
    _ensureOpen();
    final p = _bindings.exportVerilog(_ptr, graphId);
    try {
      return FfiCallResult.fromJsonString(p.toDartString());
    } finally {
      _bindings.stringFree(p);
    }
  }

  bool isPending() {
    _ensureOpen();
    final v = _bindings.isPending(_ptr);
    if (v < 0) {
      throw StateError('is_pending failed');
    }
    return v == 1;
  }

  int revision() {
    _ensureOpen();
    final out = calloc<Uint64>();
    try {
      final rc = _bindings.revision(_ptr, out);
      if (rc != 0) {
        throw StateError('revision failed rc=$rc');
      }
      return out.value;
    } finally {
      calloc.free(out);
    }
  }

  void dispose() {
    if (_disposed) return;
    _disposed = true;
    _bindings.sessionDestroy(_ptr);
  }

  void _ensureOpen() {
    if (_disposed) {
      throw StateError('VeriliteSession already disposed');
    }
  }
}
