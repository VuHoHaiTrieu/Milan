#!/usr/bin/env bash
set -euo pipefail
umask 077

if [[ "${GITHUB_ACTIONS:-}" != true || "${MILAN_ANDROID_RUNNER:-}" != github-hosted ||
      "$(git rev-parse HEAD)" != "${GITHUB_SHA:-}" ]]; then
  echo "This check requires its dedicated GitHub-hosted job and exact source commit." >&2
  exit 1
fi
case "${RUNNER_OS:-}:${RUNNER_ARCH:-}" in
  Linux:X64|macOS:X64) guest_abi=x86_64 ;;
  macOS:ARM64) guest_abi=arm64-v8a ;;
  *) echo 'Unsupported emulator host and architecture.' >&2; exit 1 ;;
esac
api="${MILAN_ANDROID_API:-34}"
image_variant=${MILAN_ANDROID_IMAGE_VARIANT:-google_apis}
case "$api:$image_variant" in
  30:aosp_atd|34:aosp_atd|35:aosp_atd|34:default|35:default|34:google_apis|35:google_apis) ;;
  *) echo 'Unsupported Android fixture API.' >&2; exit 1 ;;
esac

case "$image_variant:$guest_abi" in
  default:x86_64|aosp_atd:x86_64) app_abi=x86_64; package_arch=x86_64 ;;
  google_apis:*) app_abi=arm64-v8a; package_arch=arm64 ;;
  *) echo 'Unsupported system image and guest ABI combination.' >&2; exit 1 ;;
esac

profile="${MILAN_ANDROID_GUEST_PROFILE:-standard}"
guest_memory=3072
guest_cores=2
case "$profile" in
  standard) ;;
  more-resources)
    if [[ "$RUNNER_OS:$RUNNER_ARCH" != macOS:X64 ]] ||
       [[ "$(sysctl -n hw.ncpu)" -lt 4 ]] ||
       [[ "$(sysctl -n hw.memsize)" -lt 12884901888 ]]; then
      echo 'The larger guest profile requires a standard Intel macOS runner with four CPUs and at least 12 GiB RAM.' >&2
      exit 1
    fi
    guest_memory=4096
    guest_cores=3
    ;;
  *) echo 'Unknown isolated guest resource profile.' >&2; exit 1 ;;
esac

if ! command -v timeout > /dev/null; then
  timeout() {
    python3 -c '
import subprocess
import sys
try:
    sys.exit(subprocess.run(sys.argv[2:], timeout=float(sys.argv[1].rstrip("s"))).returncode)
except subprocess.TimeoutExpired:
    sys.exit(124)
' "$@"
  }
fi

scratch=$(mktemp -d "$RUNNER_TEMP/milan-android.XXXXXXXX")
evidence="$RUNNER_TEMP/milan-emulator-evidence"
mkdir -p "$evidence"
printf 'profile=%s\napi=%s\nmemoryMiB=%s\ncores=%s\nimageVariant=%s\nappAbi=%s\n' \
  "$profile" "$api" "$guest_memory" "$guest_cores" "$image_variant" "$app_abi" > "$evidence/guest-profile.txt"
export ANDROID_AVD_HOME="$scratch/avd"
mkdir "$ANDROID_AVD_HOME"
unset ADB_SERVER_SOCKET ANDROID_SERIAL ANDROID_ADB_SERVER_PORT
sdk="${ANDROID_HOME:?Android SDK required}"
app=com.vuhohaitrieu.milan
tools="$sdk/build-tools/35.0.1"
package="${MILAN_ANDROID_TEST_PACKAGE:?Exact-source package required}"
signed="$package/milan-$package_arch-test-signed.apk"
export MILAN_ANDROID_PACKAGE_SOURCE=${MILAN_ANDROID_PACKAGE_SOURCE:-$GITHUB_SHA}
python3 - "$signed" "$package/android-package.json" "$app_abi" <<'PY'
import hashlib
import json
import os
from pathlib import Path
import sys
from zipfile import ZipFile

apk = Path(sys.argv[1])
manifest = json.loads(Path(sys.argv[2]).read_text(encoding="utf-8"))
assert manifest["sourceSha"] == os.environ["MILAN_ANDROID_PACKAGE_SOURCE"]
assert manifest["file"] == apk.name and manifest["bytes"] == apk.stat().st_size
assert manifest["sha256"] == hashlib.sha256(apk.read_bytes()).hexdigest()
assert manifest["abi"] == sys.argv[3]
with ZipFile(apk) as archive:
    native = {name.split("/")[1] for name in archive.namelist() if name.startswith("lib/") and name.endswith(".so")}
    assert native == {sys.argv[3]}
    assert f"lib/{sys.argv[3]}/libmilan_lib.so" in archive.namelist()
PY
"$tools/apksigner" verify --verbose "$signed" > "$evidence/signature.txt"
grep -Fq 'Verified using v2 scheme (APK Signature Scheme v2): true' "$evidence/signature.txt"
grep -Fq 'Verified using v3 scheme (APK Signature Scheme v3): true' "$evidence/signature.txt"
"$tools/zipalign" -c -P 16 4 "$signed"
cp "$package/android-package.json" "$evidence/"

image="system-images;android-$api;$image_variant;$guest_abi"
sdkmanager emulator "$image"
printf 'no\n' | avdmanager create avd -n milan-ci -k "$image" -d pixel_5
python3 - "$ANDROID_AVD_HOME/milan-ci.avd/config.ini" <<'PY'
from pathlib import Path
import sys

# Keep software rendering load bounded while testing a 360 dp mobile viewport.
config = Path(sys.argv[1])
props = {"hw.lcd.width": "720", "hw.lcd.height": "1560", "hw.lcd.density": "320"}
original = config.read_text(encoding="utf-8").splitlines()
kept = [line for line in original if line.partition("=")[0].strip() not in props]
config.write_text("\n".join([*kept, *(f"{k}={v}" for k, v in props.items())]) + "\n", encoding="utf-8")
PY
adb_bin="$sdk/platform-tools/adb"
"$adb_bin" start-server
if [[ -n "$("$adb_bin" devices | awk 'NR>1 && NF>0 {print $1}')" ]]; then
  echo "A device was already attached before creating the fixture." >&2
  exit 1
fi
emulator="$sdk/emulator/emulator"
"$emulator" -accel-check
printf 'Android CI processor acceleration: on (%s)\n' "$RUNNER_OS"
emulator_args=(
  -avd milan-ci -port 5554 -no-window -noaudio -no-snapshot -no-boot-anim
  -camera-back none -camera-front none -memory "$guest_memory" -cores "$guest_cores" -gpu swiftshader -accel on
)
"$emulator" "${emulator_args[@]}" > "$scratch/emulator.txt" 2>&1 &
emulator_pid=$!
trap 'kill "$emulator_pid" 2>/dev/null || true' EXIT
device=("$adb_bin" -s emulator-5554)
deadline=$((SECONDS+900))
until [[ "$(timeout 20s "${device[@]}" shell getprop sys.boot_completed 2>/dev/null | tr -d '\r')" == 1 ]]; do
  if ! kill -0 "$emulator_pid" 2>/dev/null || (( SECONDS >= deadline )); then
    {
      echo "Android API $api, guest ABI $guest_abi did not finish booting."
      "$adb_bin" devices -l
      for property in sys.boot_completed dev.bootcomplete init.svc.bootanim; do
        echo "$property=$(timeout 8s "${device[@]}" shell getprop "$property" 2>/dev/null | tr -d '\r' || true)"
      done
      grep -Ei 'warning|error|full startup' "$scratch/emulator.txt" | tail -n 30 || true
    } | tee "$evidence/guest-boot.txt" >&2
    exit 1
  fi
  sleep 8
done
[[ "$(timeout 20s "${device[@]}" shell getprop ro.kernel.qemu | tr -d '\r')" == 1 ]]
[[ "$(timeout 20s "${device[@]}" shell id -u | tr -d '\r')" == 2000 ]]
[[ "$(timeout 20s "${device[@]}" shell getprop ro.build.version.sdk | tr -d '\r')" == "$api" ]]
timeout 20s "${device[@]}" shell wm size > "$evidence/guest-display.txt"
timeout 20s "${device[@]}" shell wm density >> "$evidence/guest-display.txt"
primary_abi=$(timeout 20s "${device[@]}" shell getprop ro.product.cpu.abi | tr -d '\r')
abis=$(timeout 20s "${device[@]}" shell getprop ro.product.cpu.abilist | tr -d '\r')
bridge=$(timeout 20s "${device[@]}" shell getprop ro.dalvik.vm.native.bridge | tr -d '\r')
if [[ "$primary_abi" != "$guest_abi" || ",$abis," != *,"$app_abi",* ||
      ( "$app_abi" != "$guest_abi" && ( -z "$bridge" || "$bridge" == 0 ) ) ]]; then
  printf 'Guest support for %s unavailable. Primary ABI %s, ABI list %s, native bridge %s\n' "$app_abi" "$primary_abi" "$abis" "$bridge" >&2
  exit 1
fi
printf 'Android guest is ready. API %s, primary ABI %s, ABI list %s, native bridge %s\n' "$api" "$primary_abi" "$abis" "$bridge"
capture_screen() {
  if timeout 35s "${device[@]}" exec-out screencap -p > "$scratch/screen.png" &&
     [[ -s "$scratch/screen.png" ]]; then
    mv "$scratch/screen.png" "$evidence/$1.png"
  fi
}
wait_for_package_service() {
  local limit=$((SECONDS+120))
  local stable=0
  while (( SECONDS < limit )); do
    if timeout 20s "${device[@]}" shell cmd package path android 2>/dev/null | grep -q '^package:/'; then
      stable=$((stable+1))
      if (( stable == 2 )); then return 0; fi
    else
      stable=0
    fi
    sleep 6
  done
  echo 'The isolated guest package service did not answer two consecutive checks.' >&2
  return 1
}
wait_for_webview_service() {
  local limit=$((SECONDS+150))
  local stable=0
  while (( SECONDS < limit )); do
    if timeout 20s "${device[@]}" shell dumpsys webviewupdate > "$scratch/webview.txt" &&
       grep -Eiq 'Current WebView package \(name, version\): \([[:alnum:].]+,' "$scratch/webview.txt" &&
       grep -Eiq 'Any WebView package installed: true' "$scratch/webview.txt"; then
      stable=$((stable+1))
      if (( stable == 2 )); then return 0; fi
    else
      stable=0
    fi
    sleep 6
  done
  echo 'The isolated guest WebView provider did not answer two consecutive checks.' >&2
  return 1
}
install_milan() {
  timeout 240s "${device[@]}" install --no-incremental --no-streaming "$signed" 2>&1 |
    tee "$scratch/install.txt" &&
    grep -Fxq 'Success' <(tr -d '\r' < "$scratch/install.txt")
}
top_resumed_activity() {
  local deadline=$1 pattern='topResumedActivity='
  # Android 11 prints the top resumed activity in a summary with a different key.
  if [[ "$api" == 30 ]]; then
    pattern='^[[:space:]]*ResumedActivity:[[:space:]]+ActivityRecord\{'
  fi
  timeout "$deadline" "${device[@]}" shell dumpsys activity activities |
    grep -E "$pattern" | tail -n 1 | tr -d '\r'
}
wait_for_aosp_home() {
  local limit=$((SECONDS+240)) stable=0 previous_faults='' state activity focus home faults
  while (( SECONDS < limit )); do
    state=$(timeout 20s "${device[@]}" shell am get-started-user-state 0 | tr -d '\r' || true)
    home=$(timeout 20s "${device[@]}" shell cmd package resolve-activity --brief --user 0 \
      -a android.intent.action.MAIN -c android.intent.category.HOME | tail -n 1 | tr -d '\r' || true)
    activity=$(top_resumed_activity 20s || true)
    focus=$(timeout 20s "${device[@]}" shell dumpsys window | grep 'mCurrentFocus=' | tail -n 1 || true)
    if timeout 20s "${device[@]}" logcat -d -b events -t 500 > "$scratch/boot-events.txt"; then
      faults=$(grep -E 'am_(anr|crash)' "$scratch/boot-events.txt" || true)
      if [[ "$state" == RUNNING_UNLOCKED && "$home" =~ ^[[:alnum:]_.]+/ &&
            "$home" != android/* && "$home" != com.android.settings/* &&
            "$activity" == *"$home"* && "$focus" == *"${home%/*}/"* && "$faults" == "$previous_faults" ]]; then
        stable=$((stable+1))
      else
        stable=0
      fi
      previous_faults="$faults"
    else
      stable=0
    fi
    printf 'elapsed=%s stable=%s state=%s home=%s activity=%s focus=%s\n' \
      "$SECONDS" "$stable" "$state" "$home" "$activity" "$focus" >> "$evidence/guest-readiness.txt"
    if (( stable == 3 )); then return 0; fi
    sleep 10
  done
  printf '%s\n' "$previous_faults" > "$evidence/guest-readiness-faults.txt"
  echo 'The isolated AOSP guest did not reach an unlocked and stable Home screen before installation.' >&2
  return 1
}
if ! wait_for_package_service; then capture_screen guest-package-service; exit 1; fi
if ! wait_for_webview_service; then
  cp "$scratch/webview.txt" "$evidence/guest-webview.txt"
  capture_screen guest-webview
  exit 1
fi
cp "$scratch/webview.txt" "$evidence/guest-webview.txt"
if [[ "$image_variant" == default || "$image_variant" == aosp_atd ]]; then
  timeout 30s "${device[@]}" shell input keyevent KEYCODE_WAKEUP
  timeout 30s "${device[@]}" shell wm dismiss-keyguard
  if ! wait_for_aosp_home; then capture_screen guest-home-not-ready; exit 1; fi
fi
# Capture guest health before the APK is present. This separates startup
# or system-service failures from problems first seen after Milan starts.
capture_screen guest-before-install
if timeout 20s "${device[@]}" logcat -d -b events -t 250 > "$scratch/before-install-events.txt" 2>&1; then
  grep -E 'am_(anr|crash)|wm_(on_resume_called|resume_activity)' "$scratch/before-install-events.txt" \
    > "$evidence/guest-before-install-events.txt" || true
else
  printf '%s\n' 'Guest events could not be read before installation.' > "$evidence/guest-before-install-events.txt"
fi
if ! install_milan; then
  if ! grep -Fq 'Failure calling service package: Broken pipe' "$scratch/install.txt" ||
     ! wait_for_package_service; then
    capture_screen guest-install-failed
    exit 1
  fi
  if timeout 20s "${device[@]}" shell cmd package path "$app" 2>/dev/null | grep -q '^package:/'; then
    echo 'The guest has a package after the interrupted install. Exact install remains unverified.' >&2
    capture_screen guest-install-unverified
    exit 1
  fi
  echo 'Retrying the same install after recovery of the isolated guest package service.'
  if ! install_milan; then capture_screen guest-install-retry; exit 1; fi
fi
timeout 30s "${device[@]}" shell input keyevent KEYCODE_WAKEUP
timeout 30s "${device[@]}" shell wm dismiss-keyguard

launch_milan() {
  timeout 90s "${device[@]}" shell am start -n "$app/.MainActivity" | tee "$scratch/launch.txt"
  grep -Fq "cmp=$app/.MainActivity" "$scratch/launch.txt"
  if grep -Eqi '(^Error|Exception)' "$scratch/launch.txt"; then return 1; fi
}
launch_milan

app_pid=''
save_app_log() {
  if [[ "$app_pid" =~ ^[0-9]+$ ]]; then
    timeout 20s "${device[@]}" logcat --pid="$app_pid" -d -b main -b crash -t 500 \
      > "$evidence/milan-process-log.txt" 2>&1 || true
  fi
}

dump_milan_window() {
  timeout 35s "${device[@]}" shell uiautomator dump /sdcard/milan-ci-window.xml > /dev/null 2>&1 &&
    timeout 15s "${device[@]}" exec-out cat /sdcard/milan-ci-window.xml > "$scratch/window.xml"
}

diagnostic_report_visible() {
  python3 - "$scratch/window.xml" "$app" <<'PY'
import sys
from xml.etree import ElementTree

try:
    nodes = ElementTree.parse(sys.argv[1]).iter("node")
except (OSError, ElementTree.ParseError):
    sys.exit(1)
words = " ".join(node.get("text", "") + " " + node.get("content-desc", "")
                 for node in nodes if node.get("package") == sys.argv[2])
sys.exit(0 if any(text in words for text in (
    "Dữ liệu chẩn đoán hiện tại", "Dữ liệu chẩn đoán đã cũ",
    "Current diagnostic data", "Diagnostic data is stale",
)) else 1)
PY
}

deadline=$((SECONDS+180))
retried=0
last_activity=''
captured_foreground=0
while (( SECONDS < deadline )); do
  activity=$(top_resumed_activity 25s || true)
  if [[ "$activity" != "$last_activity" ]]; then
    printf 'Guest foreground: %s\n' "$activity"
    last_activity=$activity
  fi
  if [[ "$activity" == *'com.google.android.gms/.setupservices.CoverSheetWelcomeActivity'* && "$retried" == 0 ]]; then
    capture_screen guest-welcome
    retried=1
    timeout 30s "${device[@]}" shell input keyevent KEYCODE_BACK
    launch_milan
    continue
  fi
  if [[ "$activity" != *"$app/.MainActivity"* ]]; then
    sleep 4
    continue
  fi
  if [[ "$captured_foreground" == 0 ]]; then
    app_pid=$(timeout 12s "${device[@]}" shell pidof -s "$app" | tr -d '\r' || true)
    capture_screen guest-first-milan-foreground
    captured_foreground=1
  fi
  if dump_milan_window &&
     python3 - "$scratch/window.xml" "$app" <<'PY'
import re
import sys
from xml.etree import ElementTree

try:
    root = ElementTree.parse(sys.argv[1])
except (OSError, ElementTree.ParseError):
    sys.exit(1)
nodes = [node for node in root.iter("node") if node.get("package") == sys.argv[2]]
words = " ".join(
    value for node in nodes
    for value in dict.fromkeys((node.get("text", "").strip(), node.get("content-desc", "").strip()))
    if value
)
loaded = ("Tổng quan thiết bị" in words or "Device overview" in words) and (
    "Dữ liệu hiện tại" in words or "Current data" in words
) and (
    re.search(r"\bCPU\s+(?:Không khả dụng|Unavailable)\b", words)
    and re.search(r"\bRAM\s+\d+(?:[.,]\d+)?\s*%", words)
    and re.search(r"(?:Lưu trữ|Storage)\s+>?\d+(?:[.,]\d+)?\s*%\s+(?:(?:Lưu trữ|Storage)\s+)?(?:Bộ nhớ trong|Internal storage)", words)
    and "/vendor" not in words
)
sys.exit(0 if loaded else 1)
PY
  then
    capture_screen overview
    test -s "$evidence/overview.png"
    cp "$scratch/window.xml" "$evidence/overview.xml"
    if ! diagnostic_report_visible; then
      # Swipe only at fixture coordinates, while Milan owns the foreground.
      display=$(timeout 12s "${device[@]}" shell wm size | tr -d '\r' || true)
      case "$display" in
        'Physical size: 720x1560') swipe=(360 1170 360 450) ;;
        'Physical size: 1080x2340') swipe=(540 1770 540 680) ;;
        *) swipe=() ;;
      esac
      if [[ -n "${swipe[0]:-}" ]]; then
        for attempt in 1 2; do
          if [[ "$(top_resumed_activity 12s || true)" != *"$app/.MainActivity"* ]]; then break; fi
          timeout 15s "${device[@]}" shell input swipe "${swipe[@]}" 450
          sleep 2
          if dump_milan_window && diagnostic_report_visible; then break; fi
        done
      fi
    fi
    if ! diagnostic_report_visible; then
      echo 'Overview rendered metrics, but the Activity-backed diagnostic report did not become observable.' >&2
      capture_screen guest-diagnostic-unverified
      save_app_log
      timeout 20s "${device[@]}" logcat -d -b crash -t 50 || true
      exit 1
    fi
    cp "$scratch/window.xml" "$evidence/diagnostic.xml"
    save_app_log
    python3 - "$signed" "$evidence/overview.png" "$abis" "$bridge" "$api" "$primary_abi" "$app_abi" "$image_variant" <<'PY' | tee "$evidence/runtime.json"
import hashlib
import json
import os
from pathlib import Path
import sys

def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()

print(json.dumps({
    "sourceSha": os.environ["MILAN_ANDROID_PACKAGE_SOURCE"],
    "harnessSha": os.environ["GITHUB_SHA"],
    "apkSha256": sha(sys.argv[1]),
    "screenshotSha256": sha(sys.argv[2]),
    "api": int(sys.argv[5]),
    "appAbi": sys.argv[7],
    "imageVariant": sys.argv[8],
    "primaryAbi": sys.argv[6],
    "emulatorAbis": sys.argv[3],
    "nativeBridge": sys.argv[4],
    "hostOs": os.environ["RUNNER_OS"],
    "hardwareAcceleration": True,
    "apkInstalled": True,
    "overviewReportedMetrics": True,
    "systemCpuUnavailableObserved": True,
    "memoryAndInternalStorageObserved": True,
    "activityDiagnosticReportObserved": True,
}))
PY
    exit 0
  fi
  if [[ ! -s "$evidence/guest-while-milan-is-foreground.png" ]]; then
    capture_screen guest-while-milan-is-foreground
  fi
  sleep 4
done
echo "The native Android WebView did not expose all required Overview metric states." >&2
capture_screen guest-final
save_app_log
timeout 20s "${device[@]}" shell dumpsys activity activities |
  grep -E 'topResumedActivity|ResumedActivity:|com\.vuhohaitrieu\.milan' | tail -n 14 || true
timeout 20s "${device[@]}" logcat -d -b crash -t 50 || true
timeout 25s "${device[@]}" logcat -d -b events -t 500 |
  grep -E 'am_(anr|crash|proc_start|proc_died|activity_launch_time)|wm_(on_resume_called|resume_activity)' |
  tail -n 80 > "$evidence/guest-events.txt" || true
exit 1
