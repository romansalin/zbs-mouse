#!/bin/bash
# Fetch a pinned, universal Sparkle distribution. Keep the toolchain outside the app.
set -euo pipefail
cd "$(dirname "$0")/.."
version=2.11.2
hash=5bf1bedbee125ed4de7fa2499969976ba5bd8e2a5bd0c2e3a6ad8757178ac528
mkdir -p .build
archive=".build/Sparkle-$version.tar.xz"
work=$(mktemp -d "$PWD/.build/sparkle.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
if [[ ! -f "$archive" ]]; then
    curl --proto '=https' --proto-redir '=https' --location --fail --silent --show-error --retry 3 \
        "https://github.com/sparkle-project/Sparkle/releases/download/$version/Sparkle-$version.tar.xz" \
        -o "$work/download"
    printf '%s  %s\n' "$hash" "$work/download" | shasum -a 256 -c - >&2
    mv "$work/download" "$archive"
fi
printf '%s  %s\n' "$hash" "$archive" | shasum -a 256 -c - >&2
root=".build/Sparkle-$version"
mkdir "$work/package"
tar -xf "$archive" -C "$work/package" ./Sparkle.framework ./bin ./LICENSE
if [[ -d "$root" ]]; then
    # Compare symlinks without following the framework's Versions/Current aliases.
    diff --no-dereference -qr "$work/package" "$root" >&2 || {
        echo "Cached Sparkle files differ from the verified archive. Move $root aside and retry." >&2
        exit 1
    }
else
    mv "$work/package" "$root"
fi
codesign --verify --deep --strict "$root/Sparkle.framework"
test -x "$root/bin/generate_appcast"
test -x "$root/bin/sign_update"
printf '%s\n' "$root"
