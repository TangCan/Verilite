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

class GraphPortView {
  GraphPortView({
    required this.id,
    required this.name,
    required this.direction,
    required this.width,
    required this.kind,
  });

  final int id;
  final String name;
  final String direction; // In / Out
  final int width;
  final String kind;

  factory GraphPortView.fromJson(Map<String, dynamic> json) {
    return GraphPortView(
      id: (json['id'] as num).toInt(),
      name: json['name']?.toString() ?? '',
      direction: json['direction']?.toString() ?? '',
      width: (json['width'] as num?)?.toInt() ?? 1,
      kind: json['kind']?.toString() ?? '',
    );
  }

  bool get isOut => direction == 'Out';
  bool get isIn => direction == 'In';
}

class GraphNodeView {
  GraphNodeView({
    required this.id,
    required this.kind,
    required this.name,
    required this.ports,
    this.x = 0,
    this.y = 0,
  });

  final int id;
  final String kind;
  final String name;
  final List<GraphPortView> ports;
  final double x;
  final double y;

  factory GraphNodeView.fromJson(Map<String, dynamic> json) {
    final ports = <GraphPortView>[];
    final rawPorts = json['ports'];
    if (rawPorts is List) {
      for (final p in rawPorts) {
        if (p is Map<String, dynamic>) {
          ports.add(GraphPortView.fromJson(p));
        } else if (p is Map) {
          ports.add(GraphPortView.fromJson(Map<String, dynamic>.from(p)));
        }
      }
    }
    double x = 0;
    double y = 0;
    final pos = json['position'];
    if (pos is List && pos.length >= 2) {
      x = (pos[0] as num).toDouble();
      y = (pos[1] as num).toDouble();
    }
    return GraphNodeView(
      id: (json['id'] as num).toInt(),
      kind: json['kind']?.toString() ?? '',
      name: json['name']?.toString() ?? '',
      ports: ports,
      x: x,
      y: y,
    );
  }
}

class GraphWireView {
  GraphWireView({
    required this.id,
    required this.fromNode,
    required this.fromPort,
    required this.toNode,
    required this.toPort,
    required this.width,
  });

  final int id;
  final int fromNode;
  final int fromPort;
  final int toNode;
  final int toPort;
  final int width;

  factory GraphWireView.fromJson(Map<String, dynamic> json) {
    return GraphWireView(
      id: (json['id'] as num).toInt(),
      fromNode: (json['from_node'] as num).toInt(),
      fromPort: (json['from_port'] as num).toInt(),
      toNode: (json['to_node'] as num).toInt(),
      toPort: (json['to_port'] as num).toInt(),
      width: (json['width'] as num?)?.toInt() ?? 1,
    );
  }
}

class GraphSnapshot {
  GraphSnapshot({
    required this.graphId,
    required this.revision,
    required this.nodes,
    required this.wires,
  });

  final int graphId;
  final int revision;
  final List<GraphNodeView> nodes;
  final List<GraphWireView> wires;

  factory GraphSnapshot.fromJson(Map<String, dynamic> json) {
    final nodes = <GraphNodeView>[];
    final wires = <GraphWireView>[];
    final rawNodes = json['nodes'];
    if (rawNodes is List) {
      for (final n in rawNodes) {
        if (n is Map<String, dynamic>) {
          nodes.add(GraphNodeView.fromJson(n));
        } else if (n is Map) {
          nodes.add(GraphNodeView.fromJson(Map<String, dynamic>.from(n)));
        }
      }
    }
    final rawWires = json['wires'];
    if (rawWires is List) {
      for (final w in rawWires) {
        if (w is Map<String, dynamic>) {
          wires.add(GraphWireView.fromJson(w));
        } else if (w is Map) {
          wires.add(GraphWireView.fromJson(Map<String, dynamic>.from(w)));
        }
      }
    }
    return GraphSnapshot(
      graphId: (json['graph_id'] as num).toInt(),
      revision: (json['revision'] as num).toInt(),
      nodes: nodes,
      wires: wires,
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

  int rootGraph() {
    _ensureOpen();
    final out = calloc<Uint64>();
    try {
      final rc = _bindings.rootGraph(_ptr, out);
      if (rc != 0) {
        throw StateError('root_graph failed rc=$rc');
      }
      return out.value;
    } finally {
      calloc.free(out);
    }
  }

  GraphSnapshot graphSnapshot(int graphId) {
    _ensureOpen();
    final p = _bindings.graphSnapshot(_ptr, graphId);
    try {
      final result = FfiCallResult.fromJsonString(p.toDartString());
      if (!result.ok || result.value is! Map) {
        throw StateError('graph_snapshot failed: ${result.code} ${result.message}');
      }
      return GraphSnapshot.fromJson(Map<String, dynamic>.from(result.value! as Map));
    } finally {
      _bindings.stringFree(p);
    }
  }

  int editAddNode({required int graphId, required String kind, required String name}) {
    _ensureOpen();
    final cKind = kind.toNativeUtf8();
    final cName = name.toNativeUtf8();
    final out = calloc<Uint64>();
    try {
      final rc = _bindings.editAddNode(_ptr, graphId, cKind, cName, out);
      if (rc != 0) {
        throw StateError('edit_add_node failed rc=$rc kind=$kind');
      }
      return out.value;
    } finally {
      malloc.free(cKind);
      malloc.free(cName);
      calloc.free(out);
    }
  }

  int editConnect({
    required int graphId,
    required int fromNode,
    required int fromPort,
    required int toNode,
    required int toPort,
  }) {
    _ensureOpen();
    final out = calloc<Uint64>();
    try {
      final rc = _bindings.editConnect(
        _ptr,
        graphId,
        fromNode,
        fromPort,
        toNode,
        toPort,
        out,
      );
      if (rc != 0) {
        throw StateError('edit_connect failed rc=$rc');
      }
      return out.value;
    } finally {
      calloc.free(out);
    }
  }

  void editMoveNode({
    required int graphId,
    required int nodeId,
    required double x,
    required double y,
  }) {
    _ensureOpen();
    final rc = _bindings.editMoveNode(_ptr, graphId, nodeId, x, y);
    if (rc != 0) {
      throw StateError('edit_move_node failed rc=$rc');
    }
  }

  bool undo() {
    _ensureOpen();
    return _bindings.undo(_ptr) == 0;
  }

  bool redo() {
    _ensureOpen();
    return _bindings.redo(_ptr) == 0;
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
