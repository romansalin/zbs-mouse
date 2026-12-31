#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
configuration="${1:-release}"
case "$configuration" in
    debug|release) ;;
    *) echo "Usage: Scripts/build.sh [debug|release]" >&2; exit 2 ;;
esac
args=(-c "$configuration")
if [[ "${UNIVERSAL:-0}" == 1 ]]; then
    args+=(--arch arm64 --arch x86_64)
fi
swift build "${args[@]}" --product ZBSMouse
bin="$(swift build "${args[@]}" --show-bin-path)"
app="$PWD/.build/ZBS Mouse.app"
if [[ "$configuration" == debug ]]; then
    app="$PWD/.build/ZBS Mouse Debug.app"
fi
icons="$PWD/.build/icons-$configuration/Mouse.iconset"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" "$icons"
plutil -lint Resources/Info.plist
for loc in Resources/*.lproj; do
    plutil -lint "$loc/Localizable.strings"
    ditto "$loc" "$app/Contents/Resources/$(basename "$loc")"
done
cp Resources/Info.plist "$app/Contents/"
cp "$bin/ZBSMouse" "$app/Contents/MacOS/"
if [[ "${UNIVERSAL:-0}" == 1 ]]; then
    archs="$(lipo -archs "$app/Contents/MacOS/ZBSMouse")"
    [[ " $archs " == *" arm64 "* && " $archs " == *" x86_64 "* ]] || exit 1
fi
sign_options=(--force)
if [[ "$configuration" == debug ]]; then
    plutil -replace CFBundleIdentifier -string dev.romansalin.zbs-mouse.debug "$app/Contents/Info.plist"
    plutil -replace CFBundleDisplayName -string "ZBS Mouse Debug" "$app/Contents/Info.plist"
else
    strip -x "$app/Contents/MacOS/ZBSMouse"
    sign_options+=(--options runtime)
fi
swift Scripts/Icon.swift "$icons"
iconutil -c icns -o "$app/Contents/Resources/Mouse.icns" "$icons"
codesign "${sign_options[@]}" --sign "${SIGN_IDENTITY:--}" "$app"
codesign --verify --strict --verbose=2 "$app"
printf 'Built %s\n' "$app"
