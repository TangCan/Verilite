import 'package:flutter_test/flutter_test.dart';
import 'package:verilite_flutter/main.dart';

void main() {
  testWidgets('app boots (native load may fail in pure widget test)', (tester) async {
    await tester.pumpWidget(const VeriliteFlutterApp());
    await tester.pump();
    // Either the shell or the native-load error scaffold shows Verilite branding.
    expect(find.textContaining('Verilite'), findsWidgets);
  });
}
