# verilite_flutter (M2 Android shell)

Flutter shell for Verilite: **canvas v1** (palette / place / select / wire / move / undo),
**project JSON I/O**, **control bar** (apply / step / export), and **diagnostics**.

## Native binding

Uses the **C ABI** from `verilite-ffi` via `dart:ffi` (FRB codegen can replace this later; PO binding stack remains flutter_rust_bridge).

```bash
# from repo root
./tools/build_verilite_ffi_native.sh
cd verilite_flutter
flutter pub get
flutter test
flutter run -d linux   # if Linux desktop deps are installed
```

Android `jniLibs/arm64-v8a/libverilite_ffi.so` is produced by the same script.

## APK build blocker (this environment)

`flutter build apk` fails here because Cloud Agent egress blocks:

- `services.gradle.org` / `plugins.gradle.org`
- `maven.google.com`

Symptoms: Gradle wrapper TLS handshake failures; Kotlin DSL plugin unresolved.

**Workaround:** build the APK on a machine/CI with those hosts allowed (or a mirrored Gradle/Maven cache), after running `./tools/build_verilite_ffi_native.sh`.

## Layout

| Path | Role |
|---|---|
| `lib/main.dart` | App entry + session bootstrap |
| `lib/shell/home_shell.dart` | I/O + control + diagnostics UI |
| `lib/canvas/` | CustomPainter graph canvas (M3) |
| `lib/ffi/` | Dart bindings to `verilite-ffi` C ABI |
| `android/.../jniLibs/` | Packaged `libverilite_ffi.so` |
| `linux/libs/` | Host `.so` for Linux / tests |
