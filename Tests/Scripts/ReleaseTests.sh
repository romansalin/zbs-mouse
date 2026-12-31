#!/bin/bash
# Offline tests. Use disposable plists and a repository without a remote.
set -euo pipefail
cd "$(dirname "$0")/../.."
root=$PWD
source Scripts/update-checks.sh
tools=$(sparkle_tools)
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

# Exercise the same ZIP checks as CI without building or signing a real update.
fixture="$work/ZBS Mouse.app"
mkdir -p "$fixture/Contents/MacOS"
printf 'int main(void) { return 0; }\n' > "$work/main.c"
xcrun clang -arch arm64 -arch x86_64 "$work/main.c" -o "$fixture/Contents/MacOS/ZBSMouse"
package_fixture() {
    cp "$1" "$fixture/Contents/Info.plist"
    codesign --force --sign - "$fixture"
    ditto -c -k --keepParent "$fixture" "$2"
}
package_fixture "$work/stable.plist" "$work/missing-framework.zip"
if verify_update_archive "$work/missing-framework.zip" v1.2.3 2>"$work/diagnostic"; then
    echo "Accepted an app without Sparkle" >&2
    exit 1
fi
grep -qF Sparkle.framework "$work/diagnostic"
framework="$fixture/Contents/Frameworks/Sparkle.framework"
ditto "${tools%/bin}/Sparkle.xcframework/macos-arm64_x86_64/Sparkle.framework" "$framework"
package_fixture "$work/stable.plist" "$work/stable.zip"
verify_update_archive "$work/stable.zip" v1.2.3
if verify_update_archive "$work/stable.zip" v1.2.4 2>"$work/diagnostic"; then
    echo "Accepted a signed app with the wrong release version" >&2
    exit 1
fi
grep -qF CFBundleVersion "$work/diagnostic"
package_fixture "$info" "$work/beta.zip"
verify_update_archive "$work/beta.zip" v2.0.0-beta.4
lipo "$framework/Versions/B/Sparkle" -thin arm64 -output "$work/Sparkle"
mv "$work/Sparkle" "$framework/Versions/B/Sparkle"
codesign --force --sign - "$framework"
package_fixture "$work/stable.plist" "$work/thin.zip"
if verify_update_archive "$work/thin.zip" v1.2.3 2>"$work/diagnostic"; then
    echo "Accepted an app with a single-architecture Sparkle" >&2
    exit 1
fi
grep -qF "Expected arm64 and x86_64 in Frameworks/Sparkle.framework" "$work/diagnostic"
ditto -c -k --keepParent "$info" "$work/incomplete.zip"
if verify_update_archive "$work/incomplete.zip" 2>"$work/diagnostic"; then
    echo "Accepted a ZIP without the application" >&2
    exit 1
fi
printf 'Release checks passed.\n'
