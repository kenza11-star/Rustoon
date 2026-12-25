# Platform status (2026-12-24)

See also the [security review](security-review.md).

None of these is production ready. "Verified" means the command was run and
passed, locally or in CI (logs are on the `ci-logs` branch). Nothing has run on
a physical device.

## Design system and five destinations (2026-12-25)

| Item | State |
| --- | --- |
| Rust: metadata, reading status, categories, read marks, updates, discovery, home feed, migration | Tested locally (`cargo test --workspace`, 79 passed) |
| Android: brand theme, Home, Discover, My Series, Downloads, Profile, Updates, reader controls | **Written, not yet compiled or run.** Only syntax and the data layer were checked locally; `DesignTourTest` and the updated flow tests have not run |
| Trending and popularity rankings | Not available: no connected source publishes them, and the screens say so |
| Extensions | Sources are compiled in; installing extensions is not supported |
| Desktop, iOS, web | Keep their previous screens |

The Android results below are for `5f61b2d`, before this change.

## Phase 6 acceptance: a real source

Phase 6 is not complete on UI and reader behaviour with sample data alone. At
least one real, legal source must load its catalog, open title details and a
chapter, and show the pages in the reader.

| Platform | Real source (Pepper&Carrot, CC BY 4.0) |
| --- | --- |
| Android | Met on an API 34 emulator in CI: `RealSourceFlowTest`, run at `5f61b2d`, also with public-domain strips from Wikimedia Commons |
| Desktop | Source is included; this path has not been tested against the live site |
| iOS | Source is included; this path has not been tested against the live site |
| Web | Not met: sample source only |

CI also downloads every page of episode 1 in English and Indonesian, and every
catalog cover, from the live site.

## Source manager

| Item | State |
| --- | --- |
| Android screen: filters, status, health check, on/off, official links | Implemented; checks and switching tested on the emulator. Opening a link in a browser is not tested |
| Desktop, iOS, web | No source manager screen; desktop and iOS list the sources |
| Adding sources | Compiled into the app. There are no installable extensions |
| Health and last error | Kept until the app closes |
| `Licensed` and `Authorized` source kinds | Defined; no provider uses them yet |

## Build and test state

| Platform | State | Verified | Not verified |
| --- | --- | --- | --- |
| Shared Rust core | Implemented | fmt, clippy, unit and integration tests; live Pepper&Carrot test in CI | Other episodes and languages |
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
