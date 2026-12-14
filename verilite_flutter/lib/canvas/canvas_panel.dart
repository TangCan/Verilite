import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import '../ffi/verilite_session.dart';
import 'graph_models.dart';
import 'graph_painter.dart';

/// M3 canvas: palette + CustomPainter graph over FFI snapshots.
class CanvasPanel extends StatefulWidget {
  const CanvasPanel({super.key, required this.session});

  final VeriliteSession session;

  @override
  State<CanvasPanel> createState() => _CanvasPanelState();
}

class _CanvasPanelState extends State<CanvasPanel> {
  late int _graphId;
  GraphSnapshot? _snapshot;
  String? _error;
  String? _placeKind;
  int? _selectedNodeId;
  ({int nodeId, int portId})? _draftFrom;
  Offset? _draftToWorld;
  Offset? _dragStartWorld;
  Offset? _nodeOrigin;
  int _placeSerial = 0;
  bool _draggingNode = false;
  final TransformationController _transform = TransformationController();

  @override
  void initState() {
    super.initState();
    try {
      _graphId = widget.session.rootGraph();
      _refresh();
    } catch (e) {
      _error = e.toString();
    }
  }

  @override
  void dispose() {
    _transform.dispose();
    super.dispose();
  }

  void _refresh() {
    try {
      final snap = widget.session.graphSnapshot(_graphId);
      setState(() {
        _snapshot = snap;
        _error = null;
      });
    } catch (e) {
      setState(() => _error = e.toString());
    }
  }

  void _onUndo() {
    if (widget.session.undo()) {
      _selectedNodeId = null;
      _draftFrom = null;
      _refresh();
    }
  }

  void _onRedo() {
    if (widget.session.redo()) {
      _refresh();
    }
  }

  void _placeAt(Offset world) {
    final kind = _placeKind;
    if (kind == null) return;
    _placeSerial += 1;
    final name = '${kind.toLowerCase()}_$_placeSerial';
    try {
      final id = widget.session.editAddNode(graphId: _graphId, kind: kind, name: name);
      widget.session.editMoveNode(graphId: _graphId, nodeId: id, x: world.dx, y: world.dy);
      setState(() {
        _placeKind = null;
        _selectedNodeId = id;
      });
      _refresh();
    } catch (e) {
      setState(() => _error = e.toString());
    }
  }

  void _onPointerDown(Offset world) {
    final snap = _snapshot;
    if (snap == null) return;

    if (_placeKind != null) {
      _placeAt(world);
      return;
    }

    final port = GraphPainter.hitPort(snap, world);
    if (port != null) {
      if (port.isOut) {
        setState(() {
          _draftFrom = (nodeId: port.nodeId, portId: port.portId);
          _draftToWorld = world;
          _selectedNodeId = port.nodeId;
          _draggingNode = false;
        });
      } else if (_draftFrom != null) {
        try {
          widget.session.editConnect(
            graphId: _graphId,
            fromNode: _draftFrom!.nodeId,
            fromPort: _draftFrom!.portId,
            toNode: port.nodeId,
            toPort: port.portId,
          );
          setState(() {
            _draftFrom = null;
            _draftToWorld = null;
          });
          _refresh();
        } catch (e) {
          setState(() => _error = e.toString());
        }
      }
      return;
    }

    final nodeId = GraphPainter.hitNode(snap, world);
    if (nodeId != null) {
      final node = snap.nodes.firstWhere((n) => n.id == nodeId);
      setState(() {
        _selectedNodeId = nodeId;
        _draftFrom = null;
        _draftToWorld = null;
        _dragStartWorld = world;
        _nodeOrigin = Offset(node.x, node.y);
        _draggingNode = true;
      });
      return;
    }

    setState(() {
      _selectedNodeId = null;
      _draftFrom = null;
      _draftToWorld = null;
      _dragStartWorld = null;
      _nodeOrigin = null;
      _draggingNode = false;
    });
  }

  void _onPointerMove(Offset world) {
    if (_draftFrom != null) {
      setState(() => _draftToWorld = world);
      return;
    }
    if (!_draggingNode) return;
    final start = _dragStartWorld;
    final origin = _nodeOrigin;
    final id = _selectedNodeId;
    if (start == null || origin == null || id == null) return;
    final delta = world - start;
    try {
      widget.session.editMoveNode(
        graphId: _graphId,
        nodeId: id,
        x: origin.dx + delta.dx,
        y: origin.dy + delta.dy,
      );
      _refresh();
    } catch (e) {
      setState(() => _error = e.toString());
    }
  }

  void _onPointerUp() {
    _dragStartWorld = null;
    _nodeOrigin = null;
    _draggingNode = false;
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final snap = _snapshot;

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Text('Canvas', style: theme.textTheme.titleMedium),
        const SizedBox(height: 4),
        Text(
          'CustomPainter v1: palette → place, tap ports to wire, drag to move, undo/redo.',
          style: theme.textTheme.bodySmall,
        ),
        const SizedBox(height: 8),
        Wrap(
          spacing: 6,
          runSpacing: 6,
          children: [
            for (final kind in kPaletteKinds)
              ChoiceChip(
                label: Text(kind),
                selected: _placeKind == kind,
                onSelected: (sel) {
                  setState(() => _placeKind = sel ? kind : null);
                },
              ),
            const SizedBox(width: 8),
            OutlinedButton(onPressed: _onUndo, child: const Text('Undo')),
            OutlinedButton(onPressed: _onRedo, child: const Text('Redo')),
            if (_draftFrom != null)
              TextButton(
                onPressed: () => setState(() {
                  _draftFrom = null;
                  _draftToWorld = null;
                }),
                child: const Text('Cancel wire'),
              ),
          ],
        ),
        if (_error != null) ...[
          const SizedBox(height: 8),
          Text(_error!, style: TextStyle(color: theme.colorScheme.error)),
        ],
        const SizedBox(height: 8),
        SizedBox(
          height: 360,
          child: DecoratedBox(
            decoration: BoxDecoration(
              border: Border.all(color: theme.colorScheme.outlineVariant),
              color: theme.colorScheme.surface,
            ),
            child: snap == null
                ? const Center(child: Text('No snapshot'))
                : CallbackShortcuts(
                    bindings: {
                      const SingleActivator(LogicalKeyboardKey.escape): () {
                        setState(() {
                          _draftFrom = null;
                          _draftToWorld = null;
                          _placeKind = null;
                        });
                      },
                    },
                    child: Focus(
                      autofocus: true,
                      child: InteractiveViewer(
                        transformationController: _transform,
                        minScale: 0.4,
                        maxScale: 3,
                        // Disable pan when dragging a node or drafting a wire.
                        panEnabled: !_draggingNode && _draftFrom == null && _placeKind == null,
                        boundaryMargin: const EdgeInsets.all(800),
                        constrained: false,
                        child: SizedBox(
                          width: 2000,
                          height: 1400,
                          child: Listener(
                            behavior: HitTestBehavior.opaque,
                            onPointerDown: (e) => _onPointerDown(e.localPosition),
                            onPointerMove: (e) => _onPointerMove(e.localPosition),
                            onPointerUp: (_) => _onPointerUp(),
                            onPointerCancel: (_) => _onPointerUp(),
                            child: CustomPaint(
                              painter: GraphPainter(
                                snapshot: snap,
                                selectedNodeId: _selectedNodeId,
                                draftFrom: _draftFrom,
                                draftToWorld: _draftToWorld,
                                theme: theme.colorScheme,
                              ),
                              size: const Size(2000, 1400),
                            ),
                          ),
                        ),
                      ),
                    ),
                  ),
          ),
        ),
        if (snap != null)
          Padding(
            padding: const EdgeInsets.only(top: 6),
            child: Text(
              'graph ${snap.graphId} · rev ${snap.revision} · '
              '${snap.nodes.length} nodes · ${snap.wires.length} wires'
              '${widget.session.isPending() ? " · pending" : ""}',
              style: theme.textTheme.bodySmall,
            ),
          ),
      ],
    );
  }
}
