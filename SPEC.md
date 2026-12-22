# Rust Manga Reader — Technical Specification

> Project name in this repository: **Rustoon**. Implementation clarifications live in `docs/decisions/`.


  Status: Architecture locked
  Architecture: Hybrid UI · Android-first · Rust shared core
  Working project name: rust-manga-reader
  Document version: 0.1.0
  Date: 2026-12-22

1. Product overview

Build a Mihon-style, source-agnostic reading application for manga,
manhwa, manhua, and webtoons.

The application is a reader and library manager, not a content host. It
must not bundle unauthorized copies of copyrighted works or bypass
access controls. Content integrations must use official APIs, licensed
catalogs, public-domain material, user-owned files, or sources whose
terms explicitly permit the integration.

Product goals

-   Browse and search catalogs from permitted providers.
-   Read content through a consistent reader interface.
-   Maintain a local library, reading history, bookmarks, and reading
    progress.
-   Support offline reading only where the provider’s terms and content
    license allow it.
-   Keep business logic, data models, provider contracts, and
    persistence in shared Rust crates.
-   Ship Android first, then iOS, Web, and desktop without rewriting the
    core.

Non-goals for the first release

-   Hosting or redistributing third-party copyrighted content.
-   Scraping sites that prohibit automated access.
-   Circumventing subscriptions, DRM, authentication, rate limits, or
    regional restrictions.
-   User-uploaded public catalogs or arbitrary native code extensions.
-   Cloud accounts and cross-device sync in the MVP.
-   Rattle in production.

2. Locked architecture decisions

  ---------------------------------------------------------------------
  Area                               Decision
  ---------------------------------- ----------------------------------
  Shared business logic              Rust workspace

  Android UI                         Kotlin + Jetpack Compose

  Android ↔ Rust bridge              UniFFI-generated Kotlin bindings

  iOS UI                             SwiftUI

  iOS ↔ Rust bridge                  UniFFI-generated Swift bindings

  Desktop UI                         GPUI

  Web UI                             GPUI/WebAssembly feasibility
                                     spike; ship only after browser
                                     compatibility is proven

  Local database                     SQLite

  Async runtime                      Tokio in native Rust targets

  HTTP client                        Reqwest, behind a provider/network
                                     abstraction

  Serialization                      Serde

  Image pipeline                     Native platform image rendering
                                     initially; shared metadata/cache
                                     policy in Rust

  Experimental language              Rattle in an isolated research
                                     folder only

  Workspace                          Cargo monorepo
  ---------------------------------------------------------------------

Important platform constraints

-   GPUI is the desktop UI choice. Its upstream project describes native
    desktop support and browser/WebAssembly support; iOS is
    experimental. Do not assume Android is a supported GPUI target.
-   Android therefore uses Jetpack Compose. This is a deliberate native
    UI choice, not a temporary hack.
-   iOS uses SwiftUI and calls the same Rust core through UniFFI.
-   WebAssembly support must be validated in a small spike before
    committing to GPUI as the web UI. If required APIs or browser
    integration are missing, keep the Rust core portable and use a
    separate web presentation layer that calls the same core-facing API.
-   GPUI is pre-1.0 and may introduce breaking changes. Pin its version
    or Git revision and isolate it inside apps/desktop; do not let GPUI
    types leak into shared crates.
-   UniFFI is the mobile FFI boundary. Keep exported APIs coarse-grained
    and DTO-based; do not expose internal Rust implementation types.

3. High-level architecture

                             ┌───────────────────────────┐
                             │       Presentation        │
                             ├──────────┬────────┬───────┤
                             │ Android  │  iOS   │  Web  │
                             │ Compose  │SwiftUI │ GPUI* │
                             └────┬─────┴───┬────┴───┬───┘
                                  │ UniFFI  │       │ WASM/API
                        ┌─────────┴─────────┴───────┴─────────┐
                        │           Rust Application API       │
                        ├──────────────────────────────────────┤
                        │ Catalog │ Library │ Reader │ Settings│
                        ├──────────────────────────────────────┤
                        │ Provider Manager │ Sync (later)      │
                        ├──────────────────────────────────────┤
                        │ SQLite │ HTTP │ Cache │ File Storage │
                        └──────────────────────────────────────┘

                 * Web GPUI is conditional on a successful feasibility spike.

Dependency direction

1.  Platform UI depends on generated bindings or the web-facing API.
2.  The FFI/API facade depends on application services.
3.  Application services depend on domain models and ports/traits.
4.  Provider adapters and storage adapters implement those ports.
5.  Domain crates must not depend on GPUI, Kotlin, Swift, Android SDK,
    or browser APIs.

Use dependency inversion: the application core defines interfaces;
adapters implement them.

4. Repository structure

    rust-manga-reader/
    ├── AGENTS.md
    ├── CLAUDE.md
    ├── README.md
    ├── SPEC.md
    ├── Cargo.toml
    ├── Cargo.lock
    ├── rust-toolchain.toml
    ├── .gitignore
    ├── .editorconfig
    ├── rustfmt.toml
    ├── clippy.toml
    │
    ├── apps/
    │   ├── android/
    │   │   ├── settings.gradle.kts
    │   │   ├── build.gradle.kts
    │   │   ├── app/
    │   │   │   ├── build.gradle.kts
    │   │   │   └── src/main/
    │   │   │       ├── AndroidManifest.xml
    │   │   │       └── kotlin/.../
    │   │   │           ├── MainActivity.kt
    │   │   │           ├── navigation/
    │   │   │           ├── screens/
    │   │   │           ├── components/
    │   │   │           ├── theme/
    │   │   │           └── bridge/
    │   │   └── README.md
    │   │
    │   ├── ios/
    │   │   ├── project.yml
    │   │   ├── Sources/
    │   │   │   ├── App/
    │   │   │   ├── Screens/
    │   │   │   ├── Components/
    │   │   │   └── RustBridge/
    │   │   └── README.md
    │   │
    │   ├── desktop/
    │   │   ├── Cargo.toml
    │   │   └── src/
    │   │       ├── main.rs
    │   │       ├── app.rs
    │   │       ├── views/
    │   │       └── theme/
    │   │
    │   └── web/
    │       ├── README.md
    │       └── (created after the GPUI/WASM feasibility spike)
    │
    ├── crates/
    │   ├── domain/
    │   │   └── src/
    │   │       ├── lib.rs
    │   │       ├── content.rs
    │   │       ├── chapter.rs
    │   │       ├── page.rs
    │   │       ├── provider.rs
    │   │       ├── reading_progress.rs
    │   │       └── errors.rs
    │   │
    │   ├── application/
    │   │   └── src/
    │   │       ├── lib.rs
    │   │       ├── catalog_service.rs
    │   │       ├── library_service.rs
    │   │       ├── reader_service.rs
    │   │       └── settings_service.rs
    │   │
    │   ├── provider_api/
    │   │   └── src/
    │   │       ├── lib.rs
    │   │       ├── traits.rs
    │   │       ├── manifest.rs
    │   │       └── capabilities.rs
    │   │
    │   ├── provider_manager/
    │   │   └── src/
    │   │       ├── lib.rs
    │   │       ├── registry.rs
    │   │       └── validation.rs
    │   │
    │   ├── providers/
    │   │   ├── provider_public_domain/
    │   │   └── provider_licensed_demo/
    │   │
    │   ├── storage/
    │   │   └── src/
    │   │       ├── lib.rs
    │   │       ├── database.rs
    │   │       ├── migrations/
    │   │       └── repositories/
    │   │
    │   ├── network/
    │   │   └── src/
    │   │       ├── lib.rs
    │   │       ├── http_client.rs
    │   │       └── policy.rs
    │   │
    │   ├── cache/
    │   │   └── src/
    │   │       ├── lib.rs
    │   │       └── cache_policy.rs
    │   │
    │   ├── reader/
    │   │   └── src/
    │   │       ├── lib.rs
    │   │       ├── layout.rs
    │   │       ├── navigation.rs
    │   │       └── progress.rs
    │   │
    │   ├── ffi/
    │   │   ├── Cargo.toml
    │   │   ├── uniffi.toml
    │   │   └── src/lib.rs
    │   │
    │   └── test_support/
    │       └── src/lib.rs
    │
    ├── bindings/
    │   ├── android/
    │   └── ios/
    │
    ├── tools/
    │   ├── generate-bindings.sh
    │   ├── check-workspace.sh
    │   └── build-android.sh
    │
    ├── experiments/
    │   └── rattle-lab/
    │       └── README.md
    │
    ├── docs/
    │   ├── architecture/
    │   ├── decisions/
    │   └── provider-policy.md
    │
    └── tests/
        ├── integration/
        └── fixtures/

The initial implementation may create only the directories needed for
Phase 1. Do not create dozens of empty crates just to match the tree.

5. Rust workspace rules

The root Cargo.toml should use a resolver-2 workspace. Add members as
they are implemented. Prefer workspace-managed dependency versions to
avoid drift.

Example starting point:

    [workspace]
    resolver = "2"
    members = [
      "crates/domain",
      "crates/provider_api",
      "crates/application",
      "crates/storage",
      "crates/network",
      "crates/reader",
      "crates/provider_manager",
      "crates/ffi",
    ]

    [workspace.package]
    edition = "2024"
    license = "Apache-2.0"
    version = "0.1.0"

    [workspace.dependencies]
    serde = { version = "1", features = ["derive"] }
    thiserror = "2"
    tokio = { version = "1", features = ["rt-multi-thread", "macros", "sync", "time"] }
    reqwest = { version = "0.12", default-features = false, features = ["rustls-tls", "json"] }
    sqlx = { version = "0.8", default-features = false, features = ["runtime-tokio-rustls", "sqlite", "macros", "migrate"] }
    uuid = { version = "1", features = ["v4", "serde"] }
    chrono = { version = "0.4", features = ["serde"] }

These versions are initial compatibility targets, not a promise that
every version combination is already validated. Claude Code must resolve
and test the dependency graph before implementation. Keep Cargo.lock
committed for applications.

Crate boundaries

-   domain: pure types, IDs, validation rules, domain errors. No
    network, SQL, UI, or FFI dependencies.
-   provider_api: provider contract and capability declarations. No UI
    dependency.
-   application: use cases and service interfaces. Depends on domain and
    provider abstractions.
-   provider_manager: provider registration, lifecycle, permission
    checks, and dispatch.
-   providers/*: individual, explicitly permitted provider adapters.
-   storage: SQLite migrations and repository implementations.
-   network: shared HTTP policy and client construction.
-   cache: cache keys, quotas, eviction policy, and metadata.
    Platform-specific file access stays behind an adapter.
-   reader: reading modes, page ordering, navigation, and progress
    calculations. It does not decode or draw platform images.
-   ffi: stable UniFFI-facing API and DTO conversion. It is the only
    crate that exposes the mobile API.
-   apps/desktop: GPUI only. No GPUI dependency in shared crates.

6. Domain model

Use stable IDs rather than titles as identifiers. Titles are not unique
and may change.

Suggested conceptual entities:

-   ProviderId
-   ContentId
-   ChapterId
-   LibraryEntry
-   ReadingProgress
-   ReadingMode
-   ProviderManifest
-   ProviderCapability

A content record should include its provider identity and
provider-scoped source ID. Do not assume a source ID is globally unique.

Example:

    #[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
    pub struct Content {
        pub id: String,
        pub provider_id: String,
        pub provider_content_id: String,
        pub title: String,
        pub description: Option<String>,
        pub cover_url: Option<String>,
        pub language: Option<String>,
    }

    #[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
    pub struct ReadingProgress {
        pub content_id: String,
        pub chapter_id: String,
        pub page_index: u32,
        pub updated_at_unix_ms: i64,
    }

The actual implementation should use validated newtypes for IDs where
useful. Keep DTOs crossing FFI simple and predictable.

7. Provider architecture

Provider contract

A provider exposes a constrained set of operations:

-   Metadata and version.
-   Search catalog.
-   Fetch content details.
-   List chapters.
-   Resolve a chapter into ordered page references.
-   Declare supported languages and capabilities.
-   Declare attribution and licensing/permission information.

The provider API must not expose arbitrary filesystem access,
unrestricted database handles, or access to application secrets.

Provider policy

-   Only integrate sources with documented permission or a compatible
    official API.
-   Respect provider terms, rate limits, authentication requirements,
    and attribution rules.
-   Do not bypass DRM, paywalls, access controls, or anti-abuse
    mechanisms.
-   Do not disguise automated traffic or rotate identities to evade
    restrictions.
-   Do not bundle copyrighted content in tests or sample data unless
    permission is documented.
-   Start with a fixture-based demo provider and a public-domain or
    explicitly licensed provider.
-   A provider must be disableable independently without corrupting a
    user’s library.

Extensibility strategy

MVP: compile a small set of reviewed provider adapters into the app.

Later: consider a declarative manifest or sandboxed WASM provider
runtime. Do not load arbitrary native dynamic libraries in the MVP. Any
future third-party provider system must have explicit permissions,
resource limits, origin restrictions, and a review/update mechanism.

8. Database and offline model

Use SQLite as the local source of truth.

Initial tables:

-   providers
-   contents
-   chapters
-   library_entries
-   reading_progress
-   bookmarks
-   settings
-   cached_assets (metadata only)
-   download_jobs (only for permitted offline assets)

Requirements:

-   Versioned SQL migrations.
-   Foreign keys enabled.
-   Transactions for multi-record updates.
-   Indices on provider IDs, content IDs, chapter IDs, and update
    timestamps.
-   Database schema must not store raw authentication secrets.
-   Use platform secure storage for credentials if a provider
    legitimately requires them.
-   Cache files must be stored in app-private storage and evicted by a
    documented quota policy.
-   Offline availability must follow the source’s license and terms.

9. Network and image handling

-   Centralize HTTP client creation and request policy.
-   Set connection and total request timeouts.
-   Apply bounded retries only to safe, idempotent requests.
-   Respect Retry-After and provider rate limits.
-   Validate URL schemes; allow HTTPS by default.
-   Avoid logging authorization headers, cookies, signed URLs, or
    private content URLs.
-   Limit response sizes and image dimensions to reduce memory pressure.
-   Stream large image responses to app-private cache files rather than
    buffering all images in RAM.
-   Use platform-native image rendering for the first Android release;
    keep page metadata and ordering in Rust.
-   Avoid preloading an unbounded number of pages. Use a small
    configurable window around the current page.
-   Cancel network work when the reader closes or the user changes
    chapter.

10. Mobile FFI design

UniFFI is the boundary between Rust and Kotlin/Swift.

Guidelines:

-   Export use-case methods, not internal repository objects.
-   Use explicit DTOs and typed error enums.
-   Keep the API stable and version it.
-   Do not pass GPUI, Tokio, SQLx, or platform-specific types over FFI.
-   Do not block the Android main thread.
-   Use UniFFI async support where appropriate; verify generated
    bindings for the pinned UniFFI version.
-   If event streams are awkward across FFI, begin with request/response
    calls plus explicit refresh/state queries. Add callbacks or streams
    only when needed.
-   Keep image bytes out of FFI when possible. Return a cache key or
    app-private file reference through a platform-safe abstraction, not
    arbitrary external file paths.

Example public facade (illustrative; validate exact UniFFI syntax
against the chosen version):

    #[derive(uniffi::Record)]
    pub struct ContentSummary {
        pub id: String,
        pub title: String,
        pub cover_url: Option<String>,
    }

    #[derive(uniffi::Error, thiserror::Error, Debug)]
    pub enum ApiError {
        #[error("Not found")]
        NotFound,
        #[error("Provider unavailable")]
        ProviderUnavailable,
        #[error("Network error")]
        Network,
        #[error("Storage error")]
        Storage,
    }

11. Android application

Android is the first delivery target.

UI stack

-   Kotlin.
-   Jetpack Compose.
-   Material 3 components as a baseline; customize the visual system.
-   Navigation Compose or a small explicit navigation layer.
-   UniFFI-generated Kotlin bindings to the Rust library.
-   Android lifecycle-aware coroutines for calling async Rust APIs.

Initial screens

1.  Home / Continue Reading.
2.  Browse / Catalog.
3.  Search.
4.  Content Details.
5.  Chapter List.
6.  Reader.
7.  Library.
8.  History.
9.  Provider Manager.
10. Settings.

Android requirements

-   Support portrait and landscape.
-   Respect system bars, display cutouts, and edge-to-edge layout.
-   Handle process recreation and configuration changes.
-   Persist reading progress after meaningful page changes and on exit.
-   Keep UI responsive while catalog/network operations run.
-   Use app-private storage for cache.
-   Use Android’s supported document picker for user-owned local files
    in a later phase.
-   Test low-memory behavior and large image chapters on physical
    devices.

Reader requirements

-   Vertical continuous scrolling.
-   Horizontal page-by-page mode.
-   Left-to-right and right-to-left navigation.
-   Fit width, fit height, and fit screen options.
-   Zoom and pan.
-   Configurable background and reader controls.
-   Restore last page and scroll position.
-   Avoid loading the entire chapter into memory.

12. GPUI desktop and WebAssembly

GPUI is isolated to apps/desktop.

Desktop MVP:

-   Browse and search.
-   Library.
-   Details and chapter list.
-   Reader with keyboard and mouse navigation.
-   Settings.

Web feasibility spike must answer:

-   Does the current upstream GPUI browser target support the required
    layout, input, image, and navigation features?
-   Are required dependencies compatible with the selected WASM target?
-   What is the bundle size and startup performance?
-   Are browser storage and network constraints handled?
-   Is a separate web shell necessary?

Do not make GPUI a dependency of the domain or application crates. If
GPUI WebAssembly is not viable, build a separate web UI and reuse the
portable Rust domain/application logic where the target permits.

13. iOS plan

iOS is a later milestone.

-   SwiftUI presentation.
-   UniFFI-generated Swift bindings.
-   Rust core compiled for supported Apple targets.
-   Native document and file APIs through a narrow platform adapter.
-   Test backgrounding, memory pressure, and image rendering on physical
    devices.

Do not promise GPUI iOS support for the initial product.

14. Rattle policy

Rattle is an experimental research language and is not part of the
production dependency graph.

-   Keep all Rattle work under experiments/rattle-lab/.
-   Do not make production crates depend on Rattle artifacts.
-   Do not use Rattle to build Android, iOS, Web, or desktop release
    binaries.
-   Use it only for isolated experiments if its current
    compiler/toolchain supports the host environment.
-   Any useful algorithm or invariant discovered in an experiment must
    be independently implemented and tested in stable Rust.
-   Production correctness must rely on Rust tests, property tests,
    fuzzing where appropriate, and code review—not on an unverified
    Rattle integration.

15. Testing strategy

Rust

-   Unit tests for domain rules and reader navigation.
-   Repository integration tests against temporary SQLite databases.
-   Provider contract tests using fixtures.
-   Network policy tests with a local mock server.
-   Property tests for page ordering and progress calculations.
-   Run cargo fmt --check,
    cargo clippy --workspace --all-targets -- -D warnings, and
    cargo test --workspace.

Android

-   Kotlin unit tests for UI state and navigation.
-   Compose UI tests for primary flows.
-   Instrumentation tests for FFI and database integration.
-   Manual checks on at least one lower-memory Android device.

Desktop/Web/iOS

-   Desktop smoke test for GPUI startup and reader navigation.
-   Web feasibility test before product commitment.
-   iOS bridge smoke test before starting full UI implementation.

16. Performance and reliability targets

Treat these as goals to measure, not guaranteed outcomes:

-   Cold start should be measured on a defined reference device.
-   No network or database work on the UI thread.
-   Keep image memory bounded with streaming, cache quotas, and limited
    prefetch.
-   Scrolling should remain responsive on long chapters.
-   Reading progress should survive app process termination.
-   Provider failure must not crash the application.
-   A corrupt cache entry must be recoverable by eviction and re-fetch
    when permitted.
-   Every async task should have cancellation behavior and bounded
    resource use.

Do not claim a fixed FPS or RAM reduction until measured on target
devices.

17. Implementation phases and acceptance criteria

Phase 0 — Workspace and technical spikes

-   Create Cargo workspace and Android project shell.
-   Build a minimal Rust library for Android.
-   Generate and call UniFFI bindings from Kotlin.
-   Render one Compose screen that calls a Rust health-check method.
-   Verify GPUI desktop hello-world in a separate app.
-   Run a small GPUI/WASM feasibility spike.
-   Document exact toolchain versions and build commands.

Done when: Android calls Rust successfully on a physical or emulator
device; desktop GPUI runs independently; Web feasibility is documented.

Phase 1 — Local-first foundation

-   Domain models.
-   SQLite migrations.
-   Library repository.
-   Reading progress repository.
-   Settings repository.
-   Demo fixture data.

Done when: app can display fixture content, add/remove library items,
and persist reading progress after restart.

Phase 2 — Reader MVP

-   Page model and ordering.
-   Vertical and horizontal modes.
-   Direction settings.
-   Progress restoration.
-   Bounded image loading and cache.

Done when: a licensed/public-domain test chapter can be read without
loading all pages into memory.

Phase 3 — Provider system

-   Provider contract.
-   Provider registry.
-   Permission/capability validation.
-   One permitted demo provider.
-   Search, details, chapter listing.

Done when: provider failures are isolated and the UI can browse a
permitted source.

Phase 4 — Android MVP polish

-   Home, browse, details, reader, library, history, settings.
-   Accessibility labels.
-   Error and empty states.
-   Offline handling where allowed.
-   Device testing and performance profiling.

Done when: primary user flows work reliably on supported Android
versions.

Phase 5 — Desktop, Web, and iOS

-   GPUI desktop app.
-   Web UI based on feasibility results.
-   SwiftUI + UniFFI iOS app.
-   Shared behavior tests across platforms.

Done when: each platform uses the shared domain/application behavior and
passes its platform smoke tests.

Phase 6 — Optional sync and extensibility

-   Account and cloud sync design.
-   Backup/restore.
-   Provider update mechanism.
-   Sandboxed provider experiments.
-   Security and privacy review.

Done when: sync conflicts and provider lifecycle are documented and
tested.

18. Claude Code execution rules

Claude Code must:

1.  Read SPEC.md and AGENTS.md before editing.
2.  Work in small, verifiable phases. Do not generate the entire
    application in one pass.
3.  Start with Phase 0 and stop after its acceptance criteria are met.
4.  Ask before changing any locked architecture decision.
5.  Never silently replace GPUI, UniFFI, SQLite, or the Android Compose
    UI.
6.  Keep GPUI dependencies inside apps/desktop.
7.  Keep Android/iOS platform APIs outside shared domain crates.
8.  Avoid speculative abstractions and empty placeholder crates.
9.  Run formatting, clippy, tests, and relevant platform builds after
    each phase.
10. Report exact commands, results, failures, and unimplemented items.
11. Never claim a build or test passed unless the command was actually
    run and its output checked.
12. Use permitted demo content only. Do not implement unauthorized
    scraping, DRM bypass, or access-control circumvention.
13. Pin dependency versions and document breaking upgrades, especially
    for GPUI.
14. Do not introduce Rattle into production builds.

19. Initial definition of done

The first milestone is intentionally small:

-   ☐ Workspace builds on the development host.
-   ☐ Android app launches.
-   ☐ Android calls Rust through generated UniFFI bindings.
-   ☐ Rust returns a typed health-check response.
-   ☐ SQLite initializes and applies its first migration.
-   ☐ A Compose screen displays fixture catalog data returned by Rust.
-   ☐ Reading progress can be stored and loaded.
-   ☐ GPUI desktop hello-world builds separately.
-   ☐ Web feasibility spike has a written result.
-   ☐ cargo fmt, clippy, and workspace tests pass.

Do not begin full provider integrations or visual polish until this
milestone passes.

------------------------------------------------------------------------

Appendix A — Suggested AGENTS.md

Place this file at the repository root:

    # Agent Instructions

    - Read SPEC.md before making changes.
    - Follow the locked hybrid architecture and Android-first roadmap.
    - Shared business logic belongs in Rust crates under `crates/`.
    - Android UI belongs in Kotlin + Jetpack Compose under `apps/android/`.
    - iOS UI belongs in SwiftUI under `apps/ios/`.
    - GPUI belongs only in `apps/desktop/` (and a separately approved Web experiment).
    - Do not add GPUI dependencies to shared crates.
    - UniFFI is the mobile boundary; keep exported DTOs stable and simple.
    - Keep domain code independent of UI, database, network, and platform APIs.
    - Use SQLite migrations for schema changes.
    - Integrate only content sources with documented permission or compatible official APIs.
    - Never bypass DRM, paywalls, authentication, rate limits, or access controls.
    - Keep Rattle under experiments/rattle-lab; never add it to production builds.
    - Make small changes, run relevant tests, and report actual results.
    - Do not claim tests/builds passed unless they were executed.
    - Ask before changing locked architecture decisions.

Appendix B — First prompt for Claude Code

    Read SPEC.md and AGENTS.md completely.

    Implement Phase 0 only. Do not start Phase 1 or build the full product.

    Tasks:
    1. Inspect the available development environment and report missing prerequisites.
    2. Create the minimal Cargo workspace and only the crates needed for Phase 0.
    3. Create the Android Kotlin + Jetpack Compose shell.
    4. Add a minimal Rust library exposed through UniFFI.
    5. Generate Kotlin bindings and call a typed Rust health-check method from one Compose screen.
    6. Create a separate minimal GPUI desktop app and verify it builds.
    7. Run a small GPUI/WebAssembly feasibility spike; do not treat it as a production web app.
    8. Document exact versions, commands, target requirements, and results.
    9. Run formatting, clippy, tests, and available platform builds.

    Constraints:
    - Do not put GPUI in shared crates.
    - Do not add Rattle to production dependencies.
    - Do not add content providers or scraping.
    - Do not invent successful test results.
    - Do not change the locked architecture without asking.

    At the end, provide:
    - Files created/changed.
    - Commands executed and their real results.
    - Build/test failures and blockers.
    - Acceptance criteria checklist.
    - The smallest next step for Phase 1.

    Stop after Phase 0.

