#!/usr/bin/env bash
# Build verilite-ffi shared libraries for Flutter (host Linux + Android arm64).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

cargo build -p verilite-ffi --release

mkdir -p verilite_flutter/linux/libs
cp -f target/release/libverilite_ffi.so verilite_flutter/linux/libs/

if [[ -n "${ANDROID_NDK_HOME:-${ANDROID_NDK:-}}" ]]; then
  NDK="${ANDROID_NDK_HOME:-$ANDROID_NDK}"
elif [[ -n "${ANDROID_HOME:-}" && -d "$ANDROID_HOME/ndk" ]]; then
  NDK="$(ls -d "$ANDROID_HOME"/ndk/* | sort -V | tail -1)"
else
  NDK=""
fi

if [[ -n "$NDK" && -d "$NDK" ]]; then
  API="${ANDROID_API:-24}"
  HOST_TAG="${ANDROID_NDK_HOST_TAG:-linux-x86_64}"
  TC="$NDK/toolchains/llvm/prebuilt/$HOST_TAG/bin"
  export CC_aarch64_linux_android="$TC/aarch64-linux-android${API}-clang"
  export AR_aarch64_linux_android="$TC/llvm-ar"
  export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$TC/aarch64-linux-android${API}-clang"
  rustup target add aarch64-linux-android >/dev/null
  cargo build -p verilite-ffi --release --target aarch64-linux-android
  mkdir -p verilite_flutter/android/app/src/main/jniLibs/arm64-v8a
  cp -f target/aarch64-linux-android/release/libverilite_ffi.so \
    verilite_flutter/android/app/src/main/jniLibs/arm64-v8a/
  echo "Android arm64 lib staged under jniLibs/"
else
  echo "NDK not found; skipped Android .so (set ANDROID_NDK_HOME to enable)"
fi

echo "Host lib: verilite_flutter/linux/libs/libverilite_ffi.so"
