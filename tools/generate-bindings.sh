#!/usr/bin/env bash
# Generate UniFFI bindings. Usage: tools/generate-bindings.sh [kotlin|swift|python] [out-dir]
set -euo pipefail
cd "$(dirname "$0")/.."

language="${1:-kotlin}"
case "$language" in
  kotlin) default_out="apps/android/app/src/main/java" ;;
  swift) default_out="apps/ios/Sources/Generated" ;;
  *) default_out="target/bindings/$language" ;;
esac
out="${2:-$default_out}"

case "$(uname -s)" in
  Darwin) lib="target/debug/librustoon_ffi.dylib" ;;
  *) lib="target/debug/librustoon_ffi.so" ;;
esac

cargo build -p rustoon-ffi
cargo run -p rustoon-ffi --features bindgen-cli --bin uniffi-bindgen -- \
  generate --library "$lib" --language "$language" --out-dir "$out" --no-format
