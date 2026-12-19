#!/bin/bash
# Verify an UNSIGNED macOS release DMG: integrity, bundle structure,
# universal architectures and metadata. This is the explicit
# unsigned-mode counterpart of verify.sh (which stapler- and
# Gatekeeper-verifies signed, notarized releases). It never claims
# notarization: callers must label the artifact unsigned.
#
#   verify-unsigned.sh <dmg> [expected-version]
set -euo pipefail

dmg="$1"
expected_version="${2:-}"
temporary="$(mktemp -d)"
mount="$temporary/mount"
mkdir "$mount"
cleanup() {
    hdiutil detach "$mount" >/dev/null 2>&1 || true
    rmdir "$mount" "$temporary" 2>/dev/null || true
}
trap cleanup EXIT

hdiutil verify "$dmg"
hdiutil attach "$dmg" -readonly -nobrowse -mountpoint "$mount" >/dev/null
app="$mount/whatsappRust.app"
test -d "$app" || { echo "whatsappRust.app missing from DMG"; exit 1; }
test -x "$app/Contents/MacOS/whatsappRust" || { echo "bundled executable missing or not executable"; exit 1; }
lipo "$app/Contents/MacOS/whatsappRust" -verify_arch x86_64 arm64
codesign --verify --strict "$app"

python3 - "$app/Contents/Info.plist" "$expected_version" <<'PY'
import plistlib
import sys

with open(sys.argv[1], "rb") as source:
    info = plistlib.load(source)
expected_version = sys.argv[2]
problems = []
if info.get("CFBundleIdentifier") != "io.github.chandan0000001.whatsappRust":
    problems.append(f"CFBundleIdentifier is {info.get('CFBundleIdentifier')!r}")
if info.get("CFBundleExecutable") != "whatsappRust":
    problems.append(f"CFBundleExecutable is {info.get('CFBundleExecutable')!r}")
if expected_version and info.get("CFBundleShortVersionString") != expected_version:
    problems.append(
        f"CFBundleShortVersionString is {info.get('CFBundleShortVersionString')!r}, "
        f"expected {expected_version!r}"
    )
if not info.get("NSMicrophoneUsageDescription", "").strip():
    problems.append("missing NSMicrophoneUsageDescription")
if not info.get("NSCameraUsageDescription", "").strip():
    problems.append("missing NSCameraUsageDescription")
if problems:
    sys.exit("Unsigned bundle metadata problems: " + "; ".join(problems))
print(
    "Unsigned bundle metadata OK: "
    f"{info.get('CFBundleIdentifier')} {info.get('CFBundleShortVersionString')}"
)
PY

echo "Unsigned DMG and bundle verified structurally (NOT notarized, no ticket stapled)"
