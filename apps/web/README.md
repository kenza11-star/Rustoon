# Rustoon for the web

A plain DOM front end over the same Rust domain, application and reader crates
as the other platforms (`core/`, compiled to WebAssembly). Why not GPUI: see
[`experiments/web-spike`](../../experiments/web-spike/README.md).

## Build and run

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version <version of wasm-bindgen in Cargo.lock> --locked
bash tools/build-web.sh
python3 -m http.server -d apps/web/dist 8080
```

## Test

```bash
cargo test -p rustoon-web          # includes parity with the SQLite store
npm install --no-save playwright && npx playwright install chromium
node apps/web/smoke.mjs            # after build-web.sh
```

## Limits

- Only the offline CC0 sample source. The other adapters need the native network stack.
- A backup from a native app may contain titles from other sources. They are
  kept, but cannot be opened here.
- Data lives in this browser's local storage. Clearing site data removes it.
- No service worker: the app is not installable and needs its server to load.
- Tested in Chromium only, at a desktop size and at an emulated Pixel 7.
