import 'dart:ffi';
import 'dart:io';

import 'package:flutter_test/flutter_test.dart';
import 'package:verilite_flutter/ffi/verilite_bindings.dart';
import 'package:verilite_flutter/ffi/verilite_session.dart';

void main() {
  final liberate = File('../target/release/libverilite_ffi.so');
  final local = File('linux/libs/libverilite_ffi.so');
  final libPath = liberate.existsSync()
      ? liberate.absolute.path
      : (local.existsSync() ? local.absolute.path : null);

  test(
    'canvas edits: add / move / connect / undo over FFI',
    () {
      final bindings = VeriliteBindings(DynamicLibrary.open(libPath!));
      final session = VeriliteSession.create(bindings: bindings);
      addTearDown(session.dispose);

      final graph = session.rootGraph();
      final a = session.editAddNode(graphId: graph, kind: 'Input', name: 'a');
      session.editMoveNode(graphId: graph, nodeId: a, x: 40, y: 80);
      final b = session.editAddNode(graphId: graph, kind: 'Input', name: 'b');
      session.editMoveNode(graphId: graph, nodeId: b, x: 40, y: 180);
      final g = session.editAddNode(graphId: graph, kind: 'And', name: 'g0');
      session.editMoveNode(graphId: graph, nodeId: g, x: 220, y: 120);
      final y = session.editAddNode(graphId: graph, kind: 'Output', name: 'y');
      session.editMoveNode(graphId: graph, nodeId: y, x: 400, y: 120);

      var snap = session.graphSnapshot(graph);
      expect(snap.nodes.length, 4);

      GraphPortView outOf(int nodeId) => snap.nodes
          .firstWhere((n) => n.id == nodeId)
          .ports
          .firstWhere((p) => p.isOut);
      GraphPortView inOf(int nodeId, {int index = 0}) {
        final ins = snap.nodes
            .firstWhere((n) => n.id == nodeId)
            .ports
            .where((p) => p.isIn)
            .toList();
        return ins[index];
      }

      session.editConnect(
        graphId: graph,
        fromNode: a,
        fromPort: outOf(a).id,
        toNode: g,
        toPort: inOf(g, index: 0).id,
      );
      session.editConnect(
        graphId: graph,
        fromNode: b,
        fromPort: outOf(b).id,
        toNode: g,
        toPort: inOf(g, index: 1).id,
      );
      // refresh ports after connect? ports unchanged; wire And->Output
      snap = session.graphSnapshot(graph);
      session.editConnect(
        graphId: graph,
        fromNode: g,
        fromPort: outOf(g).id,
        toNode: y,
        toPort: inOf(y).id,
      );

      snap = session.graphSnapshot(graph);
      expect(snap.wires.length, 3);
      expect(session.isPending(), isTrue);

      expect(session.undo(), isTrue);
      snap = session.graphSnapshot(graph);
      expect(snap.wires.length, 2);
      expect(session.redo(), isTrue);
      snap = session.graphSnapshot(graph);
      expect(snap.wires.length, 3);
    },
    skip: libPath == null
        ? 'native lib not built; run tools/build_verilite_ffi_native.sh'
        : false,
  );
}
