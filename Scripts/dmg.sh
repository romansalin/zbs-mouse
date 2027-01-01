#!/bin/bash
# Package the verified app. Finder needs no automation permissions.
set -euo pipefail
cd "$(dirname "$0")/.."
app=".build/ZBS Mouse.app"
codesign --verify --deep --strict "$app"
archs=$(lipo -archs "$app/Contents/MacOS/ZBSMouse")
[[ " $archs " == *" arm64 "* && " $archs " == *" x86_64 "* ]] || {
    echo 'Build the universal app with UNIVERSAL=1 Scripts/build.sh first.' >&2
    exit 1
}

work=$(mktemp -d "$PWD/.build/image.XXXXXXXX")
mounted=0
cleanup() {
    if [[ "$mounted" == 1 ]]; then
        hdiutil detach "$work/mounted" || return 1
    fi
    rm -rf "$work"
}
trap cleanup EXIT
python3 -m venv "$work/tools"
tools="$work/tools/bin"
"$tools/python" -m pip install --disable-pip-version-check --require-hashes --only-binary=:all: \
    -r Scripts/dmg/requirements.txt
test -s .build/dmg-background.tiff && test -s .build/dmg-background@2x.tiff
image="$work/zbs-mouse-universal.dmg"
"$tools/dmgbuild" -s Scripts/dmg/layout.json "ZBS Mouse" "$image"
hdiutil verify "$image"
mkdir "$work/mounted"
hdiutil attach -readonly -nobrowse -noautoopen -mountpoint "$work/mounted" "$image"
mounted=1
codesign --verify --deep --strict "$work/mounted/ZBS Mouse.app"
test "$(readlink "$work/mounted/Applications")" = /Applications
test -s "$work/mounted/.DS_Store"
cmp "$app/Contents/MacOS/ZBSMouse" "$work/mounted/ZBS Mouse.app/Contents/MacOS/ZBSMouse"
hdiutil detach "$work/mounted"
mounted=0
mv -f "$image" .build/zbs-mouse-universal.dmg
echo 'Built .build/zbs-mouse-universal.dmg'
