#!/usr/bin/env bash
# macOS only: build the Rust core for device and simulator, generate the Swift
# bindings and package everything where apps/ios/project.yml expects it.
set -euo pipefail
cd "$(dirname "$0")/.."

[[ "$(uname -s)" == Darwin ]] || { echo "needs macOS with Xcode" >&2; exit 1; }
export IPHONEOS_DEPLOYMENT_TARGET=17.0
targets=(aarch64-apple-ios aarch64-apple-ios-sim)
rustup target add "${targets[@]}"
for target in "${targets[@]}"; do
  cargo build -p rustoon-ffi --release --target "$target"
done

bash tools/generate-bindings.sh swift apps/ios/Sources/Generated

headers="target/ios-headers"
rm -rf "$headers" apps/ios/Frameworks/RustoonCoreFFI.xcframework
mkdir -p "$headers" apps/ios/Frameworks
mv apps/ios/Sources/Generated/RustoonCoreFFI.h "$headers/"
mv apps/ios/Sources/Generated/RustoonCoreFFI.modulemap "$headers/module.modulemap"

args=()
for target in "${targets[@]}"; do
  args+=(-library "target/$target/release/librustoon_ffi.a" -headers "$headers")
done
xcodebuild -create-xcframework "${args[@]}" \
  -output apps/ios/Frameworks/RustoonCoreFFI.xcframework
