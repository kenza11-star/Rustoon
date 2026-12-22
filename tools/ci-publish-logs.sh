#!/usr/bin/env bash
# Commit the files in ci-out/ to the `ci-logs` branch so build results can be read with git.
# Usage (inside GitHub Actions): tools/ci-publish-logs.sh <job-name> <job-status>
set -euo pipefail

job="$1"
status="$2"
work="$(mktemp -d)"
mkdir -p ci-out
printf 'job=%s\nstatus=%s\ncommit=%s\nrun=%s\n' "$job" "$status" "$GITHUB_SHA" "$GITHUB_RUN_ID" \
  > ci-out/STATUS
# Keep the branch small: only the tail of very long logs.
for log in ci-out/*.log; do
  [ -f "$log" ] || continue
  tail -c 200000 "$log" > "$log.tail" && mv "$log.tail" "$log"
done

git init -q "$work"
git -C "$work" config user.name "github-actions[bot]"
git -C "$work" config user.email "41898282+github-actions[bot]@users.noreply.github.com"
git -C "$work" remote add origin \
  "https://x-access-token:${GH_TOKEN}@github.com/${GITHUB_REPOSITORY}.git"

for attempt in 1 2 3 4 5 6; do
  if git -C "$work" fetch -q --depth 1 origin ci-logs; then
    git -C "$work" checkout -q -B ci-logs FETCH_HEAD
  else
    git -C "$work" checkout -q --orphan ci-logs
  fi
  dest="$work/runs/${GITHUB_RUN_ID}-${GITHUB_RUN_ATTEMPT}/$job"
  mkdir -p "$dest"
  cp -r ci-out/. "$dest/"
  git -C "$work" add -A
  git -C "$work" commit -qm "ci: $job $status for ${GITHUB_SHA::7}"
  if git -C "$work" push -q origin ci-logs; then exit 0; fi
  git -C "$work" reset -q --hard
  sleep $((attempt * 3))
done
echo "could not publish logs" >&2
exit 1
