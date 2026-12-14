import 'package:flutter/material.dart';

import 'ffi/verilite_session.dart';
import 'shell/home_shell.dart';

void main() {
  runApp(const VeriliteFlutterApp());
}

class VeriliteFlutterApp extends StatelessWidget {
  const VeriliteFlutterApp({super.key});

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: 'Verilite',
      theme: ThemeData(
        colorScheme: ColorScheme.fromSeed(
          seedColor: const Color(0xFF1F4E5F),
          brightness: Brightness.light,
        ),
        useMaterial3: true,
      ),
      home: const _SessionBootstrap(),
    );
  }
}

class _SessionBootstrap extends StatefulWidget {
  const _SessionBootstrap();

  @override
  State<_SessionBootstrap> createState() => _SessionBootstrapState();
}

class _SessionBootstrapState extends State<_SessionBootstrap> {
  VeriliteSession? _session;
  Object? _error;

  @override
  void initState() {
    super.initState();
    try {
      _session = VeriliteSession.create();
    } catch (e) {
      _error = e;
    }
  }

  @override
  void dispose() {
    _session?.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final err = _error;
    if (err != null) {
      return Scaffold(
        appBar: AppBar(title: const Text('Verilite')),
        body: Padding(
          padding: const EdgeInsets.all(24),
          child: Text(
            'Failed to load native verilite-ffi:\n$err\n\n'
            'Build with: cargo build -p verilite-ffi --release\n'
            'See verilite_flutter/README.md',
          ),
        ),
      );
    }
    return HomeShell(session: _session!);
  }
}
