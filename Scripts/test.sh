#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
Scripts/build-core.sh
swift test "$@"
