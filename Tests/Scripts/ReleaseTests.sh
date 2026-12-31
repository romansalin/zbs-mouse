#!/bin/bash
# Offline tests. Use disposable plists and a repository without a remote.
set -euo pipefail
cd "$(dirname "$0")/../.."
root=$PWD
source Scripts/update-checks.sh
sparkle_tools
work=$(mktemp -d "${TMPDIR:-/tmp}/zbs-release.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
info="$work/Info.plist"

stamp() {
    cp "$root/Resources/Info.plist" "$info"
    "$root/Scripts/stamp-version.sh" "$info" "$1"
}

reject() {
    if verify_update_settings "$info" 1.2.3 2>"$work/diagnostic"; then
        echo "Unexpectedly accepted $1" >&2
        exit 1
    fi
    grep -qF "$1" "$work/diagnostic"
}

unset RELEASE_TAG
(
    unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE
    export GIT_CONFIG_GLOBAL=/dev/null
    mkdir "$work/Checkout With Spaces"
    cd "$work/Checkout With Spaces"
    stamp release
    require_setting "$info" ZBSReleaseBuild bool false
    git init -q
    git -c user.name=Test -c user.email=test@example.invalid commit -q --allow-empty -m Fixture
    stamp release
    require_setting "$info" ZBSReleaseBuild bool false
    require_setting "$info" ZBSBuildRevision string "$(git rev-parse --short HEAD)"
    git tag v1.2.3-dev.1
    stamp release
    require_setting "$info" ZBSReleaseBuild bool false
    git tag v1.2.3
    stamp debug
    require_setting "$info" ZBSReleaseBuild bool false
    touch changed
    stamp release
    require_setting "$info" ZBSReleaseBuild bool false
    mv changed "$work/"
    stamp release
    require_setting "$info" ZBSReleaseBuild bool true
    git tag v1.2.4
    stamp release
    require_setting "$info" ZBSReleaseBuild bool false
)
if RELEASE_TAG=v1.2.3-dev.1 stamp release 2>"$work/diagnostic"; then
    echo "Accepted an unsupported explicit release tag" >&2
    exit 1
fi
RELEASE_TAG=v1.2.3 stamp release
verify_update_settings "$info" 1.2.3
cp "$info" "$work/stable.plist"
for key in SURequireSignedFeed SUVerifyUpdateBeforeExtraction SURequireFeedBundleIdentifier ZBSReleaseBuild; do
    cp "$work/stable.plist" "$info"
    plutil -replace "$key" -bool NO "$info"
    reject "$key"
done
for key in SUEnableAutomaticChecks SUAutomaticallyUpdate SUAllowsAutomaticUpdates SUEnableSystemProfiling SUAllowsPackageUpdates; do
    cp "$work/stable.plist" "$info"
    plutil -replace "$key" -bool YES "$info"
    reject "$key"
done
cp "$work/stable.plist" "$info"
plutil -replace SURequireSignedFeed -string true "$info"
reject SURequireSignedFeed
cp "$work/stable.plist" "$info"
plutil -remove SUSignedFeedFailureExpirationInterval "$info"
reject SUSignedFeedFailureExpirationInterval
RELEASE_TAG=v2.0.0-beta.4 stamp release
require_setting "$info" CFBundleVersion string 2.0.0b4
require_setting "$info" ZBSReleaseBuild bool true
printf 'Release checks passed.\n'
