import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import '../canvas/canvas_panel.dart';
import '../ffi/verilite_session.dart';

/// Shell: canvas (M3) + project I/O, control bar, diagnostics (M2).
class HomeShell extends StatefulWidget {
  const HomeShell({super.key, required this.session});

  final VeriliteSession session;

  @override
  State<HomeShell> createState() => _HomeShellState();
}

class _HomeShellState extends State<HomeShell> {
  late final TextEditingController _jsonController;
  late final TextEditingController _statusController;
  final List<Map<String, dynamic>> _diagnostics = [];
  String _idl = '';
  String _meta = '';
  String? _lastError;
  bool _ready = false;

  @override
  void initState() {
    super.initState();
    _jsonController = TextEditingController();
    _statusController = TextEditingController();
    _idl = widget.session.idlVersion();
    _refreshMeta();
    _loadSeed();
  }

  Future<void> _loadSeed() async {
    final seed = await rootBundle.loadString('assets/seed_project.json');
    if (!mounted) return;
    setState(() {
      _jsonController.text = seed;
      _ready = true;
    });
  }

  @override
  void dispose() {
    _jsonController.dispose();
    _statusController.dispose();
    super.dispose();
  }

  void _refreshMeta() {
    try {
      final pending = widget.session.isPending();
      final rev = widget.session.revision();
      setState(() {
        _meta = 'IDL $_idl · revision $rev · pending=$pending';
      });
    } catch (e) {
      setState(() {
        _meta = 'IDL $_idl · meta unavailable: $e';
      });
    }
  }

  void _appendStatus(String line) {
    final prev = _statusController.text;
    _statusController.text = prev.isEmpty ? line : '$prev\n$line';
  }

  void _mergeDiagnostics(FfiCallResult result) {
    if (result.diagnostics.isEmpty) return;
    setState(() {
      _diagnostics.insertAll(0, result.diagnostics);
    });
  }

  void _run(String label, FfiCallResult Function() action) {
    setState(() => _lastError = null);
    try {
      final result = action();
      _mergeDiagnostics(result);
      if (!result.ok) {
        setState(() {
          _lastError = '${result.code ?? "Error"}: ${result.message ?? "failed"}';
        });
        _appendStatus('$label FAIL: $_lastError');
      } else {
        _appendStatus('$label OK');
      }
      _refreshMeta();
    } catch (e) {
      setState(() => _lastError = e.toString());
      _appendStatus('$label FAIL: $e');
    }
  }

  void _onLoad() {
    _run('Load JSON', () => widget.session.loadProjectJson(_jsonController.text));
  }

  void _onSave() {
    _run('Save JSON', () {
      final result = widget.session.projectToJson();
      if (result.ok && result.value is String) {
        _jsonController.text = result.value! as String;
      }
      return result;
    });
  }

  void _onDrainDiagnostics() {
    _run('Take diagnostics', () {
      final result = widget.session.takeDiagnostics();
      if (result.ok && result.value is List) {
        final list = <Map<String, dynamic>>[];
        for (final item in result.value! as List) {
          if (item is Map<String, dynamic>) {
            list.add(item);
          } else if (item is Map) {
            list.add(Map<String, dynamic>.from(item));
          }
        }
        setState(() {
          _diagnostics
            ..clear()
            ..addAll(list);
        });
      }
      return result;
    });
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    if (!_ready) {
      return const Scaffold(body: Center(child: CircularProgressIndicator()));
    }
    return Scaffold(
      appBar: AppBar(title: const Text('Verilite')),
      body: SafeArea(
        child: ListView(
          padding: const EdgeInsets.fromLTRB(16, 12, 16, 24),
          children: [
            Text(_meta, style: theme.textTheme.bodySmall),
            const SizedBox(height: 16),
            CanvasPanel(session: widget.session),
            const SizedBox(height: 20),
            Text('Project I/O', style: theme.textTheme.titleMedium),
            const SizedBox(height: 4),
            Text(
              'Paste or edit project JSON (bytes/text; host owns files).',
              style: theme.textTheme.bodySmall,
            ),
            const SizedBox(height: 8),
            TextField(
              controller: _jsonController,
              maxLines: 12,
              minLines: 8,
              decoration: const InputDecoration(
                border: OutlineInputBorder(),
                hintText: 'project JSON',
              ),
              style: const TextStyle(fontFamily: 'monospace', fontSize: 12),
            ),
            const SizedBox(height: 8),
            Wrap(
              spacing: 8,
              runSpacing: 8,
              children: [
                FilledButton(onPressed: _onLoad, child: const Text('Load into session')),
                OutlinedButton(onPressed: _onSave, child: const Text('Export JSON')),
                OutlinedButton(
                  onPressed: () {
                    Clipboard.setData(ClipboardData(text: _jsonController.text));
                    _appendStatus('Copied JSON to clipboard');
                  },
                  child: const Text('Copy'),
                ),
              ],
            ),
            const SizedBox(height: 20),
            Text('Control', style: theme.textTheme.titleMedium),
            const SizedBox(height: 8),
            Wrap(
              spacing: 8,
              runSpacing: 8,
              children: [
                FilledButton.tonal(
                  onPressed: () => _run('Apply', widget.session.applyAndRebuild),
                  child: const Text('Apply / rebuild'),
                ),
                OutlinedButton(
                  onPressed: () => _run('Step delta', widget.session.stepDelta),
                  child: const Text('Step delta'),
                ),
                OutlinedButton(
                  onPressed: () => _run('Step cycle', widget.session.stepCycle),
                  child: const Text('Step cycle'),
                ),
                OutlinedButton(
                  onPressed: () =>
                      _run('Export Verilog', () => widget.session.exportVerilog()),
                  child: const Text('Export Verilog'),
                ),
                OutlinedButton(
                  onPressed: _onDrainDiagnostics,
                  child: const Text('Drain diagnostics'),
                ),
              ],
            ),
            if (_lastError != null) ...[
              const SizedBox(height: 12),
              Text(_lastError!, style: TextStyle(color: theme.colorScheme.error)),
            ],
            const SizedBox(height: 20),
            Text('Diagnostics', style: theme.textTheme.titleMedium),
            const SizedBox(height: 8),
            if (_diagnostics.isEmpty)
              Text('No diagnostics yet.', style: theme.textTheme.bodySmall)
            else
              ..._diagnostics.take(40).map((d) {
                final sev = d['severity']?.toString() ?? '';
                final code = d['code']?.toString() ?? '';
                final msg = d['message']?.toString() ?? d.toString();
                return ListTile(
                  dense: true,
                  contentPadding: EdgeInsets.zero,
                  title: Text('$sev $code', style: theme.textTheme.labelLarge),
                  subtitle: Text(msg),
                );
              }),
            const SizedBox(height: 20),
            Text('Status log', style: theme.textTheme.titleMedium),
            const SizedBox(height: 8),
            TextField(
              controller: _statusController,
              maxLines: 6,
              readOnly: true,
              decoration: const InputDecoration(border: OutlineInputBorder()),
              style: const TextStyle(fontFamily: 'monospace', fontSize: 12),
            ),
          ],
        ),
      ),
    );
  }
}
