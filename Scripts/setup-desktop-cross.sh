#!/bin/bash
# Optional developer setup. Only rustup targets live outside .build.
set -euo pipefail
cd "$(dirname "$0")/.."

cross=$PWD/.build/cross
export PATH="$cross/tools/bin:$cross/zig-python/ziglang:$PATH"
export CARGO_HOME="${CARGO_HOME:-$PWD/.build/cargo-home}"
mkdir -p "$cross" "$CARGO_HOME"

fetch_checked() {
    local url=$1 target=$2 sha=$3
    if [[ ! -f "$target" ]]; then
        curl --proto '=https' --proto-redir '=https' --retry 3 -fsSL "$url" -o "$target.part"
        mv "$target.part" "$target"
    fi
    printf '%s  %s\n' "$sha" "$target" | shasum -a 256 -c -
}

add_target() {
    if ! rustup target list --installed | grep -Fx "$1" >/dev/null; then
        rustup target add "$1"
    fi
}

install_fontconfig() {
    local arch=$1 dir="$cross/sysroot/$1"
    mkdir -p "$dir"
    (
        cd "$dir"
        fetch_checked "https://deb.debian.org/debian/pool/main/f/fontconfig/libfontconfig1_2.14.1-4_${arch}.deb" fontconfig.deb "$2"
        /usr/bin/tar -xOf fontconfig.deb 'data.tar.*' | /usr/bin/tar -xf -
        ln -sfn usr/lib/*-linux-gnu/libfontconfig.so.1 libfontconfig.so
        cat >fontconfig.pc <<'EOF'
Name: fontconfig
Description: Debian fontconfig
Version: 2.14.1
Libs: -L${pcfiledir} -lfontconfig
EOF
    )
}

case "${1:-}" in
    windows)
        add_target aarch64-pc-windows-gnullvm
        add_target x86_64-pc-windows-gnullvm
        version=20261215
        folder="llvm-mingw-$version-ucrt-macos-universal"
        if [[ ! -x "$cross/$folder/bin/aarch64-w64-mingw32-clang" ]]; then
            fetch_checked "https://github.com/mstorsjo/llvm-mingw/releases/download/$version/$folder.tar.xz" \
                "$cross/$folder.tar.xz" b4351e7d29b9b0a706802a29e9006b0c617e06608d8d781d521d463c783bf46c
            /usr/bin/tar -xf "$cross/$folder.tar.xz" -C "$cross"
        fi
        ;;
    linux)
        if ! command -v pkg-config >/dev/null; then
            echo "Install pkg-config first. On macOS use brew install pkgconf." >&2
            exit 1
        fi
        add_target aarch64-unknown-linux-gnu
        add_target x86_64-unknown-linux-gnu
        if ! command -v cargo-zigbuild >/dev/null; then
            cargo install --locked --version 0.25.1 --root "$cross/tools" cargo-zigbuild
        fi
        if ! command -v zig >/dev/null; then
            python3 -m pip install --target "$cross/zig-python" ziglang==0.14.1
        fi
        install_fontconfig arm64 4836d9deca824883f0de33d4f8f3718ba776c6e7c80cd7c418b5a0f86c009b9e
        install_fontconfig amd64 16ee38d374e064f534116dc442b086ef26f9831f1c0af7e5fb4fe4512e700649
        ;;
    *)
        echo "Usage: bash Scripts/setup-desktop-cross.sh linux|windows" >&2
        exit 2
        ;;
esac
