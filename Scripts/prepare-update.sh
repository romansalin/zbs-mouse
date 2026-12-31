#!/bin/bash
# Prepare a feed locally from a reviewed, already published stable ZIP.
# This script cannot tag, upload, commit or publish anything.
set -euo pipefail
cd "$(dirname "$0")/.."
tag="${1:-}"
if [[ ! "$tag" =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ || $# != 2 || ! -f "$2" ]]; then
    echo "Usage: Scripts/prepare-update.sh vMAJOR.MINOR.PATCH /path/to/tested.zip" >&2
    exit 2
fi

tools=".build/artifacts/zbs-mouse/Sparkle/bin"
test -x "$tools/generate_appcast" || { echo 'Run swift package resolve first.' >&2; exit 1; }
work=$(mktemp -d "$PWD/.build/update.XXXXXXXX")
zip="$work/zbs-mouse-universal.zip"
cp "$2" "$zip"
base="https://github.com/romansalin/zbs-mouse/releases/download/$tag/"
curl --proto '=https' --proto-redir '=https' --fail --silent --show-error --location \
    "${base}SHA256SUMS" -o "$work/SHA256SUMS"
expected=$(awk '$2 == "zbs-mouse-universal.zip" {print $1}' "$work/SHA256SUMS")
actual=$(shasum -a 256 "$zip" | awk '{print $1}')
if [[ "$actual" != "$expected" ]]; then
    echo "Refusing to sign a ZIP different from the published release." >&2
    exit 1
fi
ditto -x -k "$zip" "$work/check"
app="$work/check/ZBS Mouse.app"
info="$app/Contents/Info.plist"
codesign --verify --deep --strict "$app"
archs=$(lipo -archs "$app/Contents/MacOS/ZBSMouse")
[[ " $archs " == *" arm64 "* && " $archs " == *" x86_64 "* ]] || exit 1
value() { plutil -extract "$1" raw -o - "$2"; }
for key in CFBundleIdentifier SUPublicEDKey SUFeedURL; do
    [[ "$(value "$key" "$info")" == "$(value "$key" Resources/Info.plist)" ]] || {
        echo "Unexpected $key" >&2
        exit 1
    }
done
for key in CFBundleVersion CFBundleShortVersionString; do
    [[ "$(value "$key" "$info")" == "${tag#v}" ]] || {
        echo "$key does not match $tag" >&2
        exit 1
    }
done
account=dev.romansalin.zbs-mouse
"$tools/generate_appcast" --account "$account" --maximum-deltas 0 \
    --download-url-prefix "$base" -o "$work/appcast.xml" "$work"
grep -qF "${base}zbs-mouse-universal.zip" "$work/appcast.xml"
grep -qF '<sparkle:bundleIdentifier>dev.romansalin.zbs-mouse</sparkle:bundleIdentifier>' "$work/appcast.xml"
"$tools/sign_update" --account "$account" --verify "$work/appcast.xml"
printf 'Review %s/appcast.xml before replacing updates/appcast.xml.\n' "$work"
