#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
configuration="${1:-release}"
case "$configuration" in
    debug|release) ;;
    *) echo "Usage: Scripts/build.sh [debug|release]" >&2; exit 2 ;;
esac
args=(-c "$configuration")
Scripts/build-core.sh
if [[ "${UNIVERSAL:-0}" == 1 ]]; then
    args+=(--arch arm64 --arch x86_64)
fi
swift build "${args[@]}" --product ZBSMouse
bin="$(swift build "${args[@]}" --show-bin-path)"
name="ZBS Mouse.app"
if [[ "$configuration" == debug ]]; then
    name="ZBS Mouse Debug.app"
fi
output="$PWD/.build/$name"
work=$(mktemp -d "$PWD/.build/bundle.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
app="$work/$name"
icons="$work/Mouse.iconset"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" "$icons"
plutil -lint Resources/Info.plist
for loc in Resources/*.lproj; do
    plutil -lint "$loc/Localizable.strings"
    ditto "$loc" "$app/Contents/Resources/$(basename "$loc")"
done
cp Resources/Info.plist "$app/Contents/"
cp Resources/MouseMenuTemplate.svg "$app/Contents/Resources/"
Scripts/stamp-version.sh "$app/Contents/Info.plist" "$configuration"
mkdir -p "$app/Contents/Frameworks"
framework="$app/Contents/Frameworks/Sparkle.framework"
ditto "$bin/Sparkle.framework" "$framework"
cp docs/Sparkle-LICENSE.txt "$app/Contents/Resources/"
if [[ "${SIGN_IDENTITY:--}" != "-" ]]; then
    for component in XPCServices/Downloader.xpc XPCServices/Installer.xpc Autoupdate Updater.app; do
        codesign --force --options runtime --timestamp --sign "$SIGN_IDENTITY" "$framework/Versions/B/$component"
    done
    codesign --force --options runtime --timestamp --sign "$SIGN_IDENTITY" "$framework"
fi
cp "$bin/ZBSMouse" "$app/Contents/MacOS/"
if [[ "${UNIVERSAL:-0}" == 1 ]]; then
    archs="$(lipo -archs "$app/Contents/MacOS/ZBSMouse")"
    [[ " $archs " == *" arm64 "* && " $archs " == *" x86_64 "* ]] || exit 1
fi
# Bind directly to the embedded copy, even if the Swift toolchain supplied
# additional runpaths for local builds. Re-sign after editing the load command.
install_name_tool -change @rpath/Sparkle.framework/Versions/B/Sparkle \
    @executable_path/../Frameworks/Sparkle.framework/Versions/B/Sparkle "$app/Contents/MacOS/ZBSMouse"
sign_options=(--force)
if [[ "$configuration" == debug ]]; then
    plutil -replace CFBundleIdentifier -string dev.romansalin.zbs-mouse.debug "$app/Contents/Info.plist"
    plutil -replace CFBundleDisplayName -string "ZBS Mouse Debug" "$app/Contents/Info.plist"
else
    strip -x "$app/Contents/MacOS/ZBSMouse"
    sign_options+=(--options runtime)
    if [[ "${SIGN_IDENTITY:--}" == "-" ]]; then
        sign_options+=(--entitlements Resources/AdHoc.entitlements)
    else
        sign_options+=(--timestamp)
    fi
fi
swift Scripts/Icon.swift "$icons"
iconutil -c icns -o "$app/Contents/Resources/Mouse.icns" "$icons"
codesign "${sign_options[@]}" --sign "${SIGN_IDENTITY:--}" "$app"
codesign --verify --deep --strict --verbose=2 "$app"
# Keep the last working app until its replacement is fully signed and verified.
swift - "$app" "$output" <<'SWIFT'
import Foundation
let source = URL(filePath: CommandLine.arguments[1])
let destination = URL(filePath: CommandLine.arguments[2])
let files = FileManager.default
if files.fileExists(atPath: destination.path) {
    _ = try files.replaceItemAt(destination, withItemAt: source, options: .usingNewMetadataOnly)
} else {
    try files.moveItem(at: source, to: destination)
}
SWIFT
printf 'Built %s\n' "$output"
