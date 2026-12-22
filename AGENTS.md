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
