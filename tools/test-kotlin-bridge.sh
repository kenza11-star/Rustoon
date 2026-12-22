#!/usr/bin/env bash
# Compile the generated Kotlin bindings plus the app's data layer and run them on a JVM.
# Uses the Kotlin compiler bundled with a Gradle installation and a JNA jar.
#   GRADLE_LIB=/opt/gradle/lib JNA_JAR=/usr/share/java/jna.jar bash tools/test-kotlin-bridge.sh
set -euo pipefail
cd "$(dirname "$0")/.."

gradle_lib="${GRADLE_LIB:-$(dirname "$(dirname "$(readlink -f "$(command -v gradle)")")")/lib}"
jna="${JNA_JAR:-/usr/share/java/jna.jar}"
out="target/kotlin-bridge"
rm -rf "$out" && mkdir -p "$out/classes"

bash tools/generate-bindings.sh kotlin "$out/bindings"

compiler="$(find "$gradle_lib" -maxdepth 1 \( -name 'kotlin-*.jar' -o -name 'trove4j*.jar' \
  -o -name 'annotations-*.jar' -o -name 'kotlinx-coroutines-core-jvm-*.jar' \) | paste -sd:)"
coroutines="$(find "$gradle_lib" -maxdepth 1 -name 'kotlinx-coroutines-core-jvm-*.jar' | head -1)"
stdlib="$(find "$gradle_lib" -maxdepth 1 -name 'kotlin-stdlib-[0-9]*.jar' | head -1)"

java -cp "$compiler" org.jetbrains.kotlin.cli.jvm.K2JVMCompiler -no-stdlib -no-reflect \
  -classpath "$jna:$coroutines:$stdlib" -d "$out/classes" \
  "$out/bindings" \
  apps/android/app/src/main/kotlin/dev/kynx/rustoon/data \
  tests/kotlin-bridge/BridgeSmoke.kt
java -cp "$out/classes:$jna:$coroutines:$stdlib" -Djna.library.path="$PWD/target/debug" \
  BridgeSmokeKt
