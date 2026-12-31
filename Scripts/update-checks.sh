#!/bin/bash
# Shared by the local publisher and the offline checks in CI.

sparkle_tools() {
    # SwiftPM derives the root package identity from the checkout directory.
    local candidates=(.build/artifacts/*/Sparkle/bin)
    if [[ ${#candidates[@]} != 1 || ! -x "${candidates[0]}/generate_appcast" ||
          ! -x "${candidates[0]}/sign_update" ]]; then
        echo "Expected one Sparkle toolchain under .build/artifacts. Check swift package resolve." >&2
        return 1
    fi
    printf '%s\n' "${candidates[0]}"
}

require_setting() {
    local info="$1" key="$2" type="$3" expected="$4" actual
    if ! actual=$(plutil -extract "$key" raw -expect "$type" -o - "$info") ||
        [[ "$actual" != "$expected" ]]; then
        echo "Missing or unexpected $key in $info" >&2
        return 1
    fi
}

verify_update_settings() {
    local info="$1" version="$2" build="${3:-$2}" key expected
    for key in CFBundleIdentifier SUPublicEDKey SUFeedURL; do
        expected=$(plutil -extract "$key" raw -expect string -o - Resources/Info.plist) || return 1
        [[ -n "$expected" ]] || return 1
        require_setting "$info" "$key" string "$expected" || return 1
    done
    require_setting "$info" CFBundleVersion string "$build" || return 1
    require_setting "$info" CFBundleShortVersionString string "$version" || return 1
    for key in ZBSReleaseBuild SUVerifyUpdateBeforeExtraction SURequireSignedFeed SURequireFeedBundleIdentifier; do
        require_setting "$info" "$key" bool true || return 1
    done
    for key in SUEnableAutomaticChecks SUAutomaticallyUpdate SUAllowsAutomaticUpdates \
        SUEnableSystemProfiling SUAllowsPackageUpdates; do
        require_setting "$info" "$key" bool false || return 1
    done
    require_setting "$info" SUSignedFeedFailureExpirationInterval integer 0 || return 1
    require_setting "$info" SUScheduledCheckInterval integer 86400
}

# Verify the bytes users will extract. Use a fresh directory so a previous
# build cannot supply files missing from the ZIP. Run from the checkout root.
verify_update_archive() (
    local zip="$1" tag="${2:-}" extracted app info binary archs build version
    extracted=$(mktemp -d "${TMPDIR:-/tmp}/zbs-archive.XXXXXXXX") || return 1
    trap 'rm -rf "$extracted"' EXIT
    ditto -x -k "$zip" "$extracted" || return 1
    app="$extracted/ZBS Mouse.app"
    info="$app/Contents/Info.plist"
    codesign --verify --deep --strict "$app" || return 1
    for binary in MacOS/ZBSMouse Frameworks/Sparkle.framework/Versions/B/Sparkle; do
        if [[ ! -f "$app/Contents/$binary" ]]; then
            echo "Missing binary in archive: $binary" >&2
            return 1
        fi
        archs=$(lipo -archs "$app/Contents/$binary") || return 1
        if [[ " $archs " != *" arm64 "* || " $archs " != *" x86_64 "* ]]; then
            echo "Expected arm64 and x86_64 in $binary, found $archs" >&2
            return 1
        fi
    done
    require_setting "$info" CFBundleIdentifier string dev.romansalin.zbs-mouse || return 1
    [[ -n "$tag" ]] || return 0

    version="${tag#v}"
    if [[ "$version" == *-* ]]; then
        # Prereleases have a distinct CFBundleVersion, e.g. 1.2.3fc1.
        cp Resources/Info.plist "$extracted/expected.plist" || return 1
        RELEASE_TAG="$tag" Scripts/stamp-version.sh "$extracted/expected.plist" release || return 1
        build=$(plutil -extract CFBundleVersion raw -o - "$extracted/expected.plist") || return 1
        version="${version%%-*}"
    else
        build="$version"
    fi
    verify_update_settings "$info" "$version" "$build"
)
