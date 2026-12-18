#!/usr/bin/env bash
set -euo pipefail
# Explicit local output only. Does not collect logcat, screenshots, input or serial numbers.
out="${1:-device-diagnostics.txt}"
{
 adb shell getprop ro.build.version.release
 adb shell getprop ro.build.version.sdk
 adb shell pm list features
 adb shell dumpsys media.camera
} > "$out"
printf 'Saved local camera/service inventory to %s. Review before sharing.\n' "$out"
