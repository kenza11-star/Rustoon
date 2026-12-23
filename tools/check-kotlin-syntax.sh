#!/usr/bin/env bash
# Parse every Android Kotlin file without the Android SDK. Unresolved references
# are expected and ignored; only syntax errors fail. This is not a compile check.
set -euo pipefail
cd "$(dirname "$0")/.."
gradle_lib="${GRADLE_LIB:-$(dirname "$(dirname "$(readlink -f "$(command -v gradle)")")")/lib}"
compiler="$(find "$gradle_lib" -maxdepth 1 \( -name 'kotlin-*.jar' -o -name 'trove4j*.jar' \
  -o -name 'annotations-*.jar' -o -name 'kotlinx-coroutines-core-jvm-*.jar' \) | paste -sd:)"
out="$(mktemp -d)"
files="$(find apps/android/app/src -name '*.kt' -path '*dev/kynx*' ! -path '*/src/main/java/*')"
log="$(java -cp "$compiler" org.jetbrains.kotlin.cli.jvm.K2JVMCompiler -no-stdlib -no-reflect \
  -d "$out" $files 2>&1 || true)"
rm -rf "$out"
if grep -E 'error: (syntax error|expecting)' <<<"${log,,}" >/dev/null; then
  grep -iE 'error: (syntax error|expecting)' <<<"$log"
  exit 1
fi
echo "no syntax errors in $(wc -w <<<"$files") files"
