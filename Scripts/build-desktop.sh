#!/bin/bash
# Cross-build the Rust preview from a Mac. See docs/desktop-preview.md for setup.
set -euo pipefail
cd "$(dirname "$0")/.."

cross=$PWD/.build/cross
out=$PWD/.build/preview
mkdir -p "$out"
export PATH="$cross/tools/bin:$cross/zig-python/ziglang:$PATH"
export CARGO_TARGET_DIR="$PWD/target"
if [[ -z ${CARGO_HOME:-} && -d .build/cargo-home ]]; then
    export CARGO_HOME="$PWD/.build/cargo-home"
fi

require_tool() {
    if ! command -v "$1" >/dev/null; then
        echo "Missing $1. See docs/desktop-preview.md for cross-build setup." >&2
        exit 1
    fi
}

package_binary() {
    local file=$1 name=$2
    cp "$file" "$out/$name"
    (cd "$out" && shasum -a 256 "$name" > "$name.sha256")
    file "$out/$name"
}

case "${1:-}" in
    linux)
        for tool in cargo cargo-zigbuild zig pkg-config; do require_tool "$tool"; done
        export ZIG_GLOBAL_CACHE_DIR="$PWD/.build/zig-cache"
        export ZIG_LOCAL_CACHE_DIR="$PWD/.build/zig-local"
        export CARGO_ZIGBUILD_CACHE_DIR="$PWD/.build/zigbuild"
        export XDG_CACHE_HOME="$PWD/.build/tools-cache"
        export PKG_CONFIG_ALLOW_CROSS=1
        export PKG_CONFIG_LIBDIR_aarch64_unknown_linux_gnu="$cross/sysroot/arm64"
        export PKG_CONFIG_LIBDIR_x86_64_unknown_linux_gnu="$cross/sysroot/amd64"
        for arch in arm64 amd64; do
            if [[ ! -f "$cross/sysroot/$arch/fontconfig.pc" ]]; then
                echo "Missing Linux $arch fontconfig. See docs/desktop-preview.md." >&2
                exit 1
            fi
        done
        cargo zigbuild --locked --release -p zbs-mouse \
            --target aarch64-unknown-linux-gnu.2.28 --target x86_64-unknown-linux-gnu.2.28
        package_binary target/aarch64-unknown-linux-gnu/release/zbs-mouse zbs-mouse-linux-arm64
        package_binary target/x86_64-unknown-linux-gnu/release/zbs-mouse zbs-mouse-linux-x64
        ;;
    windows)
        for toolchain in "$cross"/llvm-mingw-*-macos-universal; do
            if [[ -d "$toolchain/bin" ]]; then export PATH="$toolchain/bin:$PATH"; fi
        done
        for tool in cargo aarch64-w64-mingw32-clang x86_64-w64-mingw32-clang; do require_tool "$tool"; done
        export CARGO_TARGET_AARCH64_PC_WINDOWS_GNULLVM_LINKER=aarch64-w64-mingw32-clang
        export CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER=x86_64-w64-mingw32-clang
        cargo build --locked --release -p zbs-mouse \
            --target aarch64-pc-windows-gnullvm --target x86_64-pc-windows-gnullvm
        package_binary target/aarch64-pc-windows-gnullvm/release/zbs-mouse.exe zbs-mouse-windows-arm64.exe
        package_binary target/x86_64-pc-windows-gnullvm/release/zbs-mouse.exe zbs-mouse-windows-x64.exe
        ;;
    *)
        echo "Usage: bash Scripts/build-desktop.sh linux|windows" >&2
        exit 2
        ;;
esac
