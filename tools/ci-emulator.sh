#!/usr/bin/env bash
# Runs inside the CI emulator: instrumented tests, then a launch screenshot.
set -uo pipefail
cd "$(dirname "$0")/.."
mkdir -p ci-out

(cd apps/android && gradle --no-daemon --console=plain connectedDebugAndroidTest) 2>&1 |
  tee ci-out/instrumented.log
result=${PIPESTATUS[0]}

adb install -r apps/android/app/build/outputs/apk/debug/app-debug.apk
adb shell am start -W -n dev.kynx.rustoon/.MainActivity | tee ci-out/launch.log
sleep 5
adb exec-out screencap -p > ci-out/screen.png
adb shell dumpsys meminfo dev.kynx.rustoon > ci-out/meminfo.log
adb logcat -d -s AndroidRuntime:E | tail -200 > ci-out/crash.log
exit "$result"
