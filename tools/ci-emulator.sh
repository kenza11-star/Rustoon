#!/usr/bin/env bash
# Runs inside the CI emulator: instrumented tests, then a launch screenshot.
set -uo pipefail
cd "$(dirname "$0")/.."
mkdir -p ci-out

# Keep the system's one-time full screen hint out of the screenshots.
adb shell settings put secure immersive_mode_confirmations confirmed

(cd apps/android && gradle --no-daemon --console=plain connectedDebugAndroidTest) 2>&1 |
  tee ci-out/instrumented.log
result=${PIPESTATUS[0]}

# Evidence from the real-source test, and the per-test results.
for shot in $(adb shell 'ls /data/local/tmp/rustoon-*.png 2>/dev/null' | tr -d '\r'); do
  adb pull "$shot" ci-out/
done
find apps/android/app/build/outputs/androidTest-results -name '*.xml' \
  -exec cat {} + > ci-out/instrumented-results.log 2>/dev/null || true

adb install -r apps/android/app/build/outputs/apk/debug/app-debug.apk
adb shell am start -W -n dev.kynx.rustoon/.MainActivity | tee ci-out/launch.log
sleep 5
adb exec-out screencap -p > ci-out/screen.png
adb shell dumpsys meminfo dev.kynx.rustoon > ci-out/meminfo.log
adb logcat -d -s AndroidRuntime:E | tail -200 > ci-out/crash.log
exit "$result"
