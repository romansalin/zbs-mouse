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
    local info="$1" version="$2" key expected
    for key in CFBundleIdentifier SUPublicEDKey SUFeedURL; do
        expected=$(plutil -extract "$key" raw -expect string -o - Resources/Info.plist) || return 1
        [[ -n "$expected" ]] || return 1
        require_setting "$info" "$key" string "$expected" || return 1
    done
    for key in CFBundleVersion CFBundleShortVersionString; do
        require_setting "$info" "$key" string "$version" || return 1
    done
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
