#!/bin/bash
# Run from the checkout root. Only versioned releases may follow the public feed.
set -euo pipefail
info="${1:?Expected the staged Info.plist}"
configuration="${2:?Expected debug or release}"
tag="${RELEASE_TAG:-}"
version_pattern='^v([0-9]+[.][0-9]+[.][0-9]+)(-(alpha|beta|rc)[.]([1-9][0-9]*))?$'
revision=""
if [[ -z "$tag" && -e .git ]] && revision=$(git rev-parse --short HEAD 2>/dev/null); then
    changes=$(git status --porcelain)
    if [[ -n "$changes" ]]; then
        revision+="-dirty"
    else
        # Unrelated tags must not prevent a local build. Require an unambiguous release.
        tags=$(git tag --points-at HEAD --list 'v*')
        while IFS= read -r candidate; do
            [[ "$candidate" =~ $version_pattern ]] || continue
            if [[ -n "$tag" ]]; then
                tag=""
                break
            fi
            tag="$candidate"
        done <<< "$tags"
    fi
fi

if [[ -z "$tag" ]]; then
    if [[ -n "$revision" ]]; then
        count=$(git rev-list --count HEAD)
        plutil -replace CFBundleVersion -string "$count" "$info"
        plutil -insert ZBSBuildRevision -string "$revision" "$info"
    fi
    exit 0
fi

if [[ ! "$tag" =~ $version_pattern ]]; then
    echo "Expected vMAJOR.MINOR.PATCH with optional -alpha.N, -beta.N or -rc.N." >&2
    exit 1
fi
version="${BASH_REMATCH[1]}"
stage="${BASH_REMATCH[3]:-}"
sequence="${BASH_REMATCH[4]:-}"
case "$stage" in
    alpha) build="${version}a$sequence" ;;
    beta) build="${version}b$sequence" ;;
    rc) build="${version}fc$sequence" ;;
    *) build="$version" ;;
esac
plutil -replace CFBundleShortVersionString -string "$version" "$info"
plutil -replace CFBundleVersion -string "$build" "$info"
if [[ "$configuration" == release ]]; then
    plutil -replace ZBSReleaseBuild -bool YES "$info"
fi
