# Platform status (2026-12-24)

See also the [security review](security-review.md).

None of these is production ready. "Verified" means the command was run and
passed; nothing has run on a physical device, and CI has not run.

| Platform | State | Verified | Not verified |
| --- | --- | --- | --- |
| Shared Rust core | Implemented | fmt, clippy, unit and integration tests | The live Pepper&Carrot API from this code |
| Android | Implemented | Data layer and Kotlin bindings run on a desktop JVM; Kotlin syntax; XML | Compose compile, APK, unit and instrumented tests, lint, any device |
| Desktop | Implemented, Linux | Build (with the workaround below), clippy, unit tests, scripted run on a virtual X display | The pinned Rust 1.100 toolchain, Wayland, macOS, Windows, a real GPU |
| Web | Implemented, sample source only | Build, parity and unit tests, smoke test in headless Chromium at desktop and Pixel 7 sizes | Other browsers, real phones, deployment |
| iOS | Written only | Swift syntax parse; Swift bindings generate | Compilation, tests, simulator, device |

## Desktop toolchain workaround

`apps/desktop` pins Rust 1.100 because GPUI 0.3.0 uses features newer than the
workspace's 1.97. That toolchain could not be downloaded in the development
environment, so desktop checks ran on 1.97 with:

```bash
RUSTC_BOOTSTRAP=1 RUSTFLAGS="-Zcrate-attr=feature(trim_prefix_suffix,drop_guard)"
```

## Feature differences

| Feature | Android | Desktop | Web | iOS |
| --- | --- | --- | --- | --- |
| Remote sources (Pepper&Carrot) | yes | yes | no | yes |
| Offline chapter downloads | yes | no | no | yes |
| Bookmarks | yes | no | yes | yes |
| Backup and restore | yes | no | yes | no |
| Turning sources on and off | yes | yes | no | yes |
| Position within a page | yes | yes | yes | page only |
| Page fit options | yes | yes | yes | no |
