import 'dart:ffi';
import 'dart:io';

import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:verilite_flutter/ffi/verilite_bindings.dart';
import 'package:verilite_flutter/ffi/verilite_session.dart';

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  final liberate = File('../target/release/libverilite_ffi.so');
  final local = File('linux/libs/libverilite_ffi.so');
  final libPath = liberate.existsSync()
      ? liberate.absolute.path
      : (local.existsSync() ? local.absolute.path : null);

  test(
    'native session load/apply/diagnostics smoke',
    () async {
      final path = libPath!;
      final bindings = VeriliteBindings(DynamicLibrary.open(path));
      final session = VeriliteSession.create(bindings: bindings);
      addTearDown(session.dispose);

      expect(session.idlVersion(), '0.1.0');
      expect(session.isPending(), isFalse);

      final seed = await rootBundle.loadString('assets/seed_project.json');
      final load = session.loadProjectJson(seed);
      expect(load.ok, isTrue, reason: '${load.code} ${load.message}');

      // Empty root has no nodes; apply should surface SimInit, not crash.
      final apply = session.applyAndRebuild();
      expect(apply.ok, isFalse);
      expect(apply.message, contains('no nodes'));

      final diags = session.takeDiagnostics();
      expect(diags.ok, isTrue);

      final exported = session.projectToJson();
      expect(exported.ok, isTrue);
      expect(exported.value, isA<String>());
    },
    skip: libPath == null
        ? 'native lib not built; run tools/build_verilite_ffi_native.sh'
        : false,
  );
}
