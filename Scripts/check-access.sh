#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."

# LaunchServices checks the app's own identity. Starting the executable
# directly can instead report the calling terminal's permissions.
app=".build/ZBS Mouse Debug.app"
if [[ "${1:-}" == "--test" ]]; then
    app=".build/ZBS Mouse Test.app"
    shift
fi
if [[ ! -d "$app" ]]; then
    echo "Build $app before checking its permissions." >&2
    exit 1
fi
if [[ $# == 0 ]]; then
    set -- com.apple.Safari
fi
result=$(mktemp "${TMPDIR:-/tmp}/zbs-mouse-check.XXXXXXXX")
trap 'rm -f "$result"' EXIT
for bundle in "$@"; do
    printf '%s\n' "$bundle"
    : > "$result"
    open -n -g --stdout "$result" "$app" --args --check-access "$bundle"
    for ((i=0; i<80; i++)); do
        if grep -q '^Mouse tap:' "$result"; then break; fi
        sleep 0.1
    done
    cat "$result"
    if ! grep -q '^Mouse tap:' "$result"; then
        echo "No tap result. Check the debug build version." >&2
        exit 1
    fi
done
