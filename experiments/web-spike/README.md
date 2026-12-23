# GPUI in the browser: feasibility spike

Question: can the desktop UI framework (GPUI 0.3.0) also be the web front end?

**Decision: no. The web app is a separate DOM front end (`apps/web`) that reuses
the portable Rust crates.** GPUI does run in a browser; the reasons against it
are accessibility and size.

## Measured (headless Chromium, 2026-12-23)

| Topic | Result |
| --- | --- |
| Layout | Works. WebGPU had no adapter in the headless browser; GPUI fell back to WebGL2. |
| Text | No system fonts in the browser. It panics unless the app supplies a font. |
| Input | Click, keyboard and mouse wheel scrolling work. |
| Images | PNG bytes decode and display. |
| Accessibility | The page exposes a single empty textbox. Screen readers see none of the content. |
| Size | 12.2 MB WASM, 3.6 MB gzipped. The DOM front end is 0.5 MB, 0.18 MB gzipped. |
| Startup | First render about 0.5 s from a local server. Says nothing about real networks. |
| Toolchain | Needs compiler features newer than the workspace's Rust 1.97. |
| Threads | Only the single-threaded platform was tried. The threaded one needs cross-origin isolation. |

Not evaluated: URL and back button integration, text selection, input methods,
other browsers and phones.

## Which shared crates compile for `wasm32-unknown-unknown`

- Compile: `domain`, `application`, `reader`, `provider-api`, `provider-demo`,
  `cache`, `storage`.
- Do not compile: `network`, `provider-manager`, `provider-peppercarrot`, `core`
  (they enable Tokio features that do not exist on WASM).

Compiling is not the same as working: persistent SQLite in a browser needs a
suitable storage backend, and remote sources are subject to CORS. Neither was
tried. The web app keeps its data in local storage and offers only the offline
sample source.

## Run it

```bash
rustup target add wasm32-unknown-unknown
cargo +nightly build --release --target wasm32-unknown-unknown
wasm-bindgen --target web --no-typescript --out-dir pkg \
  target/wasm32-unknown-unknown/release/rustoon-web-spike.wasm
cp /usr/share/fonts/truetype/dejavu/DejaVuSans.ttf font.ttf   # any TrueType font named DejaVu Sans
npm install --no-save playwright && node probe.mjs .
```

The `wasm-bindgen` CLI must match the version in `Cargo.lock`.
