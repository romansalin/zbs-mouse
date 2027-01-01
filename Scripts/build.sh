#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
configuration="${1:-release}"
case "$configuration" in
    debug|release) ;;
    *) echo "Usage: Scripts/build.sh [debug|release]" >&2; exit 2 ;;
esac
export MACOSX_DEPLOYMENT_TARGET=14.0
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
if [[ -z ${CARGO_HOME:-} && -d .build/cargo-home ]]; then
    export CARGO_HOME="$PWD/.build/cargo-home"
fi
sparkle=$(Scripts/setup-sparkle.sh)
cargo build --locked -p zbs-mouse --no-default-features --features packaging --example macos-assets
assets="$CARGO_TARGET_DIR/debug/examples/macos-assets"
args=(--locked -p zbs-mouse --bin zbs-mouse)
if [[ "$configuration" == release ]]; then args+=(--release); fi
if [[ "${UNIVERSAL:-0}" == 1 ]]; then
    args+=(--target aarch64-apple-darwin --target x86_64-apple-darwin)
fi
cargo build "${args[@]}"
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
ditto "$sparkle/Sparkle.framework" "$framework"
cp docs/Sparkle-LICENSE.txt "$app/Contents/Resources/"
if [[ "${SIGN_IDENTITY:--}" != "-" ]]; then
    for component in XPCServices/Downloader.xpc XPCServices/Installer.xpc Autoupdate Updater.app; do
        codesign --force --options runtime --timestamp --sign "$SIGN_IDENTITY" "$framework/Versions/B/$component"
    done
    codesign --force --options runtime --timestamp --sign "$SIGN_IDENTITY" "$framework"
fi
executable="$app/Contents/MacOS/ZBSMouse"
if [[ "${UNIVERSAL:-0}" == 1 ]]; then
    lipo -create "$CARGO_TARGET_DIR/aarch64-apple-darwin/$configuration/zbs-mouse" \
        "$CARGO_TARGET_DIR/x86_64-apple-darwin/$configuration/zbs-mouse" -output "$executable"
    for arch in arm64 x86_64; do
        lipo "$executable" -verify_arch "$arch"
    done
else
    cp "$CARGO_TARGET_DIR/$configuration/zbs-mouse" "$executable"
fi
sign_options=(--force)
if [[ "$configuration" == debug ]]; then
    plutil -replace CFBundleIdentifier -string dev.romansalin.zbs-mouse.debug "$app/Contents/Info.plist"
    plutil -replace CFBundleDisplayName -string "ZBS Mouse Debug" "$app/Contents/Info.plist"
else
    sign_options+=(--options runtime)
    if [[ "${SIGN_IDENTITY:--}" == "-" ]]; then
        sign_options+=(--entitlements Resources/AdHoc.entitlements)
    else
        sign_options+=(--timestamp)
    fi
fi
"$assets" "$work"
for suffix in '' @2x; do
    dpi=72
    if [[ "$suffix" == @2x ]]; then dpi=144; fi
    sips -s format tiff -s dpiHeight "$dpi" -s dpiWidth "$dpi" "$work/dmg-background$suffix.png" \
        --out ".build/dmg-background$suffix.tiff" >/dev/null
done
iconutil -c icns -o "$app/Contents/Resources/Mouse.icns" "$icons"
codesign "${sign_options[@]}" --sign "${SIGN_IDENTITY:--}" "$app"
codesign --verify --deep --strict --verbose=2 "$app"
# Keep the last working app until its replacement is fully signed and verified.
"$assets" "$app" "$output"
printf 'Built %s\n' "$output"
