# Changelog

## Unreleased

### Phase 1 — local-first foundation

- Domain model with validated, provider-scoped identifiers.
- SQLite storage with versioned migrations and repositories for library,
  progress, settings and bookmarks.
- Original CC0 fixture titles.
- Android: browse, library and details screens, plus a placeholder chapter
  screen that saves progress.
- JVM test that runs the generated Kotlin bindings against the real core.

### Phase 0 — workspace and technical spikes

- Cargo workspace with a UniFFI facade exposing a typed health check.
- Android Compose shell that calls it, with an instrumented test.
- GPUI desktop hello-world and a GPUI/WebAssembly feasibility spike.
- CI for Rust, Android (APK and emulator), desktop and web.
