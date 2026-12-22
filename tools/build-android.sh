#!/usr/bin/env bash
# Build the Rust core for Android and generate Kotlin bindings.
# Needs: ANDROID_NDK_HOME, cargo-ndk, and the Android Rust targets.
# Usage: tools/build-android.sh [abi ...]   (default: arm64-v8a armeabi-v7a x86_64)
set -euo pipefail
cd "$(dirname "$0")/.."

abis=("$@")
if [ ${#abis[@]} -eq 0 ]; then abis=(arm64-v8a armeabi-v7a x86_64); fi
targets=()
for abi in "${abis[@]}"; do targets+=(-t "$abi"); done

jni="apps/android/app/src/main/jniLibs"
rm -rf "$jni" apps/android/app/src/main/java
cargo ndk "${targets[@]}" --platform 26 -o "$jni" build --release -p rustoon-ffi
bash tools/generate-bindings.sh kotlin
