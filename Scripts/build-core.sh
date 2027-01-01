#!/bin/bash
# Build only the shared engine and C adapter. macOS has its own UI and input tap.
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ -z ${CARGO_HOME:-} && -d .build/cargo-home ]]; then
    export CARGO_HOME="$PWD/.build/cargo-home"
fi
export CARGO_TARGET_DIR="$PWD/target"
export MACOSX_DEPLOYMENT_TARGET=14.0
if [[ "${UNIVERSAL:-0}" == 1 ]]; then
    targets=(aarch64-apple-darwin x86_64-apple-darwin)
else
    case "$(uname -m)" in
        arm64) targets=(aarch64-apple-darwin) ;;
        x86_64) targets=(x86_64-apple-darwin) ;;
        *) echo "Use a Mac to build the macOS app." >&2; exit 1 ;;
    esac
fi
args=()
libs=()
for target in "${targets[@]}"; do
    args+=(--target "$target")
    libs+=("$CARGO_TARGET_DIR/$target/release/libzbs_core_ffi.a")
done
cargo build --locked --release -p zbs-core-ffi "${args[@]}"
out=.build/macos-core
mkdir -p "$out"
work=$(mktemp -d "$out/stage.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
lipo -create "${libs[@]}" -output "$work/libzbs_core_ffi.a"
if ! cmp -s "$work/libzbs_core_ffi.a" "$out/libzbs_core_ffi.a"; then
    mv "$work/libzbs_core_ffi.a" "$out/"
fi
