#!/usr/bin/env bash
# Drive the desktop app on a virtual X display and check what it wrote to disk:
# open a sample title, add it to the library, read a chapter with the keyboard,
# restart, and confirm the library and reading position are still there.
# Needs xvfb, xdotool, imagemagick, python3 and a Vulkan driver (mesa).
# Click positions assume the default 1000x720 window centred on 1100x760.
set -euo pipefail
cd "$(dirname "$0")/.."

if [[ -z "${RUSTOON_SMOKE_INNER:-}" ]]; then
  export RUSTOON_SMOKE_INNER=1
  exec xvfb-run -a -s "-screen 0 1100x760x24" bash tools/ci-desktop-smoke.sh
fi

out=ci-out
mkdir -p "$out"
data="$(mktemp -d)"
app=""
trap '[[ -n "$app" ]] && kill "$app" 2>/dev/null; rm -rf "$data"' EXIT

start() {
  RUSTOON_DATA_DIR="$data" apps/desktop/target/debug/rustoon-desktop >>"$out/desktop-run.log" 2>&1 &
  app=$!
  sleep 8
}
stop() {
  kill "$app"
  wait "$app" 2>/dev/null || true
  app=""
}
click() {
  xdotool mousemove "$1" "$2" sleep 0.3 click 1
  sleep "${3:-2}"
}
shot() { import -window root "$out/desktop-$1.png"; }
progress() {
  python3 -I - "$data/data/rustoon.db" <<'PY'
import sqlite3, sys
db = sqlite3.connect(sys.argv[1])
library = db.execute("SELECT content_id FROM library_entries").fetchall()
page = db.execute(
    "SELECT page_index FROM reading_progress "
    "WHERE content_id='paper-lighthouse' AND chapter_id='ch1'"
).fetchone()
assert library == [("paper-lighthouse",)], f"library: {library}"
assert page and page[0] >= 1, f"progress: {page}"
print(page[0])
PY
}

: >"$out/desktop-run.log"
start
shot browse
click 400 175        # first title
click 370 53 1       # add to library
click 290 208 4      # chapter 1
shot reader
xdotool key --delay 400 Page_Down Page_Down Page_Down
sleep 3
shot scrolled
xdotool key Escape
sleep 1
before="$(progress)"
stop

start
click 90 143         # library
click 400 140        # the saved title
click 290 208 4      # chapter 1 again
shot resumed
xdotool key Escape
sleep 1
after="$(progress)"
kill -0 "$app"
stop

[[ "$before" == "$after" ]] || { echo "position moved on reopen: $before -> $after"; exit 1; }
echo "desktop smoke test passed: library and page index $after survived a restart"
