# Rustoon

A source-agnostic reader for manga, manhwa, manhua and webtoons: a shared Rust
core with native user interfaces. See [SPEC.md](SPEC.md).

Rustoon hosts no content and only integrates sources that permit it.

## Layout

| Path | Contents |
| --- | --- |
| `crates/` | Shared Rust core |
| `apps/android` | Kotlin + Jetpack Compose app |
| `apps/desktop` | GPUI desktop app |
| `apps/web` | DOM web app over the shared Rust logic (WebAssembly) |
| `apps/ios` | SwiftUI app (not yet compiled) |
| `docs/` | Status, sync design, provider lifecycle, security review |
| `experiments/` | Web spike, sandboxed provider lab, Rattle lab (empty) |

## Build

```sh
bash tools/check-workspace.sh   # fmt, clippy, tests
bash tools/build-android.sh     # see apps/android/README.md
cd apps/desktop && cargo run    # Linux needs the X11/Wayland/Vulkan dev packages
bash tools/build-web.sh         # see apps/web/README.md
bash tools/build-ios.sh         # macOS only, see apps/ios/README.md
```

What has and has not been verified on each platform is in
[docs/platform-status.md](docs/platform-status.md).

CI is configured to build each target and write its logs to the `ci-logs` branch. It has not run yet.
