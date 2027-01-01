#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ -z ${CARGO_HOME:-} && -d .build/cargo-home ]]; then
    export CARGO_HOME="$PWD/.build/cargo-home"
fi
if [[ $(uname -s) == Darwin ]]; then
    export MACOSX_DEPLOYMENT_TARGET=14.0
    ZBS_TEST_SPARKLE=$(Scripts/setup-sparkle.sh)
    export ZBS_TEST_SPARKLE
fi
cargo test --locked --workspace "$@"
