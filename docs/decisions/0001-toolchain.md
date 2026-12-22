# 0001 — Toolchain and dependency pins (Phase 0)

| Item | Version | Where |
| --- | --- | --- |
| Rust (core, Android) | 1.97.0 | `rust-toolchain.toml` |
| Rust (desktop) | 1.100.0 | `apps/desktop/rust-toolchain.toml` |
| UniFFI | =0.33.0 | `Cargo.toml` |
| GPUI / gpui_platform | =0.3.0 | `apps/desktop/Cargo.toml` |
| Android Gradle plugin | 9.5.1 | `apps/android/build.gradle.kts` |
| Gradle | 9.6.0 | CI workflow |
| Kotlin Compose compiler | 2.4.20 | `apps/android/build.gradle.kts` |
| Compose BOM | 2026.12.00 | `apps/android/app/build.gradle.kts` |
| JDK | 17 | CI workflow |

## Layout

`apps/desktop` and `experiments/web-spike` are separate Cargo workspaces. GPUI
0.3.0 pulls in a large platform graph and needs a newer compiler than the
shared core, so it is kept out of the root lockfile.
