import 'dart:math' as math;

import 'package:flutter/material.dart';

import '../ffi/verilite_session.dart';
import 'graph_models.dart';

class GraphPainter extends CustomPainter {
  GraphPainter({
    required this.snapshot,
    required this.selectedNodeId,
    required this.draftFrom,
    required this.draftToWorld,
    required this.theme,
  });

  final GraphSnapshot snapshot;
  final int? selectedNodeId;
  final ({int nodeId, int portId})? draftFrom;
  final Offset? draftToWorld;
  final ColorScheme theme;

  @override
  void paint(Canvas canvas, Size size) {
    final nodeById = {for (final n in snapshot.nodes) n.id: n};

    final wirePaint = Paint()
      ..color = theme.outline
      ..strokeWidth = 2
      ..style = PaintingStyle.stroke;

    for (final w in snapshot.wires) {
      final from = nodeById[w.fromNode];
      final to = nodeById[w.toNode];
      if (from == null || to == null) continue;
      final a = portAnchor(from, w.fromPort, out: true);
      final b = portAnchor(to, w.toPort, out: false);
      if (a == null || b == null) continue;
      final path = Path()
        ..moveTo(a.dx, a.dy)
        ..cubicTo(a.dx + 40, a.dy, b.dx - 40, b.dy, b.dx, b.dy);
      canvas.drawPath(path, wirePaint);
    }

    if (draftFrom != null && draftToWorld != null) {
      final from = nodeById[draftFrom!.nodeId];
      if (from != null) {
        final a = portAnchor(from, draftFrom!.portId, out: true);
        if (a != null) {
          final draftPaint = Paint()
            ..color = theme.primary
            ..strokeWidth = 2
            ..style = PaintingStyle.stroke;
          canvas.drawLine(a, draftToWorld!, draftPaint);
        }
      }
    }

    for (final node in snapshot.nodes) {
      final rect = nodeRect(node);
      final selected = node.id == selectedNodeId;
      final fill = Paint()
        ..color = selected ? theme.primaryContainer : theme.surfaceContainerHighest;
      final border = Paint()
        ..color = selected ? theme.primary : theme.outlineVariant
        ..strokeWidth = selected ? 2.5 : 1.2
        ..style = PaintingStyle.stroke;
      final rrect = RRect.fromRectAndRadius(rect, const Radius.circular(8));
      canvas.drawRRect(rrect, fill);
      canvas.drawRRect(rrect, border);

      final tp = TextPainter(
        text: TextSpan(
          text: '${node.kind}\n${node.name}',
          style: TextStyle(
            color: theme.onSurface,
            fontSize: 11,
            height: 1.2,
          ),
        ),
        textAlign: TextAlign.center,
        textDirection: TextDirection.ltr,
        maxLines: 2,
      )..layout(maxWidth: kNodeWidth - 12);
      tp.paint(
        canvas,
        Offset(
          rect.left + (rect.width - tp.width) / 2,
          rect.top + (rect.height - tp.height) / 2,
        ),
      );

      for (final port in node.ports) {
        final out = port.isOut;
        final anchor = portAnchor(node, port.id, out: out);
        if (anchor == null) continue;
        final portPaint = Paint()
          ..color = out ? theme.tertiary : theme.secondary;
        canvas.drawCircle(anchor, kPortRadius, portPaint);
        canvas.drawCircle(
          anchor,
          kPortRadius,
          Paint()
            ..color = theme.onSurface.withValues(alpha: 0.35)
            ..style = PaintingStyle.stroke
            ..strokeWidth = 1,
        );
      }
    }
  }

  static Rect nodeRect(GraphNodeView node) {
    return Rect.fromLTWH(node.x, node.y, kNodeWidth, kNodeHeight);
  }

  static Offset? portAnchor(GraphNodeView node, int portId, {required bool out}) {
    final ports = node.ports.where((p) => out ? p.isOut : p.isIn).toList();
    final idx = ports.indexWhere((p) => p.id == portId);
    if (idx < 0) return null;
    final rect = nodeRect(node);
    final n = math.max(ports.length, 1);
    final t = (idx + 1) / (n + 1);
    final y = rect.top + rect.height * t;
    final x = out ? rect.right : rect.left;
    return Offset(x, y);
  }

  static int? hitNode(GraphSnapshot snapshot, Offset world) {
    for (final node in snapshot.nodes.reversed) {
      if (nodeRect(node).contains(world)) return node.id;
    }
    return null;
  }

  static ({int nodeId, int portId, bool isOut})? hitPort(
    GraphSnapshot snapshot,
    Offset world, {
    double slop = 14,
  }) {
    for (final node in snapshot.nodes) {
      for (final port in node.ports) {
        final out = port.isOut;
        final a = portAnchor(node, port.id, out: out);
        if (a == null) continue;
        if ((a - world).distance <= slop) {
          return (nodeId: node.id, portId: port.id, isOut: out);
        }
      }
    }
    return null;
  }

  @override
  bool shouldRepaint(covariant GraphPainter oldDelegate) {
    return oldDelegate.snapshot.revision != snapshot.revision ||
        oldDelegate.selectedNodeId != selectedNodeId ||
        oldDelegate.draftFrom != draftFrom ||
        oldDelegate.draftToWorld != draftToWorld;
  }
}
