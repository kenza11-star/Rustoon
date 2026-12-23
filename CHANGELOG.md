# Changelog

## Unreleased

### Phase 4 — Android MVP polish

- Home (continue reading), Library, Browse, History, Settings, Sources and
  Details screens with loading, error and empty states.
- Offline chapter downloads where the license allows them; resumable.
- Bookmarks, reading history, cache size and clearing.
- Accessibility: headings, labelled buttons and screen reader actions for the
  reader's tap zones. Light and dark theme, immersive reading.
- Not yet verified on a device: see `docs/platform-status.md`.

### Phase 3 — provider system

- Provider contract, manifest and capability declarations.
- Provider manager with validation, deadlines and failure isolation.
- Shared network policy: host allow list, HTTPS, bounded retries, size limits.
- Pepper&Carrot (CC BY 4.0) provider using its documented API.
- Offline fallback to stored details, chapters, page lists and cached pages.
- Android: search box and per-provider failure messages.

### Phase 2 — reader MVP

- Page ordering, tap navigation, prefetch window and progress rules in the
  `rustoon-reader` crate, with property tests.
- Size-bounded LRU file cache; damaged entries are evicted and rebuilt.
- Android reader: vertical and paged modes, right-to-left, fit options, zoom and
  pan, background choice, progress restoration and lazy page loading.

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
