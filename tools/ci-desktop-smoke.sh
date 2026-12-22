#!/usr/bin/env bash
# Start the desktop app on a virtual X display, screenshot it and check it stays alive.
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p ci-out
xvfb-run -a -s "-screen 0 1100x760x24" bash -c '
  apps/desktop/target/debug/rustoon-desktop > ci-out/desktop-run.log 2>&1 &
  app=$!
  sleep 10
  import -window root ci-out/desktop.png
  kill -0 $app && echo "desktop app still running after 10 s"
  status=$?
  kill $app 2>/dev/null || true
  exit $status
'
