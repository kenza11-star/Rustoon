#!/usr/bin/env bash
# Commit a lockfile that CI resolved, when the repository does not track it yet.
# Usage (inside GitHub Actions): bash tools/ci-commit-lockfile.sh <path/to/Cargo.lock>
set -euo pipefail

lockfile="$1"
if [ -n "$(git ls-files "$lockfile")" ]; then exit 0; fi

git config user.name "github-actions[bot]"
git config user.email "41898282+github-actions[bot]@users.noreply.github.com"
git add "$lockfile"
git commit -qm "chore: lock dependencies for $(dirname "$lockfile")"
for attempt in 1 2 3 4 5; do
  if git pull -q --rebase --autostash origin main && git push -q origin HEAD:main; then exit 0; fi
  sleep $((attempt * 3))
done
exit 1
