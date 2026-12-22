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
| `experiments/web-spike` | GPUI in the browser, feasibility only |

## Build

```sh
bash tools/check-workspace.sh   # fmt, clippy, tests
bash tools/build-android.sh     # see apps/android/README.md
cd apps/desktop && cargo run    # Linux needs the X11/Wayland/Vulkan dev packages
```

CI is configured to build each target and write its logs to the `ci-logs` branch. It has not run yet.
