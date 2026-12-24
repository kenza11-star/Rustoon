# Rustoon for iOS

SwiftUI over the Rust core through UniFFI.

**Status: written but never compiled or run.** It was developed without macOS.
The Swift sources were syntax-checked only; the `ios` CI job is the first real
build.

## Build (macOS with Xcode 16 or newer)

```bash
brew install xcodegen
bash tools/build-ios.sh          # Rust libraries, Swift bindings, xcframework
cd apps/ios && xcodegen generate && open Rustoon.xcodeproj
```

Run the `RustoonTests` scheme on a simulator first: it checks the bridge, that
progress survives reopening, and the shared reader cases.

## Differences from Android

- Position is saved per page, not per offset inside a page.
- "Fit" settings are not offered; pages fit the screen.
- No backup and restore screen.
- Running on a physical device needs your own signing team in Xcode.
