#!/usr/bin/env bash
# Build the web app into apps/web/dist. Needs the wasm32-unknown-unknown target
# and a wasm-bindgen CLI of the version recorded in Cargo.lock.
set -euo pipefail
cd "$(dirname "$0")/.."

wanted="$(grep -A1 '^name = "wasm-bindgen"$' Cargo.lock | tail -1 | cut -d'"' -f2)"
have="$(wasm-bindgen --version 2>/dev/null | cut -d' ' -f2 || true)"
if [[ "$have" != "$wanted" ]]; then
  echo "install the matching CLI: cargo install wasm-bindgen-cli --version $wanted --locked" >&2
  exit 1
fi

cargo build -p rustoon-web --release --target wasm32-unknown-unknown
rm -rf apps/web/dist
wasm-bindgen --target web --no-typescript --out-dir apps/web/dist/pkg \
  "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release/rustoon_web.wasm"
cp apps/web/www/* apps/web/dist/
echo "built apps/web/dist; serve it over http, for example: python3 -m http.server -d apps/web/dist 8080"
