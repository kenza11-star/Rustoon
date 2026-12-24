# Platform status (2026-12-24)

See also the [security review](security-review.md).

None of these is production ready. "Verified" means the command was run and
passed, locally or in CI (logs are on the `ci-logs` branch). Nothing has run on
a physical device.

| Platform | State | Verified | Not verified |
| --- | --- | --- | --- |
| Shared Rust core | Implemented | fmt, clippy, unit and integration tests; one live Pepper&Carrot API test in CI | Other live API calls |
| Android | Implemented | Debug APK build, unit tests, instrumented tests and app launch on an API 34 emulator, lint with no errors (CI) | Any physical device, Android 8 to 13, release build |
| Desktop | Implemented, Linux | Pinned Rust 1.100 build, fmt, clippy, unit tests, scripted run on a virtual X display (CI) | Wayland, macOS, Windows, a real GPU |
| Web | Implemented, sample source only | Build, parity and unit tests, smoke test in headless Chromium at desktop and Pixel 7 sizes | Other browsers, real phones, deployment |
| iOS | Implemented | Build and 3 unit tests on the iOS simulator (CI) | UI behaviour, any physical device, signing |

## Desktop toolchain

`apps/desktop` pins Rust 1.100 because GPUI 0.3.0 uses features newer than the
workspace's 1.97. CI builds with that toolchain. Where it cannot be downloaded,
1.97 works with:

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
