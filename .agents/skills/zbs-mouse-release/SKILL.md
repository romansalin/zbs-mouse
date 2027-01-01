---
name: zbs-mouse-release
description: Prepare, verify or publish ZBS Mouse releases for macOS, Linux and Windows. Use for release candidates, GitHub packages, the signed update feed and the Homebrew cask.
---

# Release ZBS Mouse

Identify the requested stage, version and commit. One version tag publishes packages for all three systems. The signed feed announces stable updates on all three. Only macOS uses Sparkle to install them. Homebrew uses the macOS ZIP.

For a readiness check, report the results and any untested steps. Publish a tag, feed or cask only within the user's authorization.

## Check the candidate

Match the workspace version in [Cargo.toml](../../../Cargo.toml) and both workspace entries in [Cargo.lock](../../../Cargo.lock) to the candidate version without the leading `v`. Check the package versions with `cargo metadata --locked --no-deps --format-version 1`. The tag supplies the version displayed in distributed builds.

Check [CI](../../../.github/workflows/checks.yml) for the candidate commit. Every push builds macOS. Pull requests, pushes to `main` and version tags also build [Linux and Windows](../../../.github/workflows/desktop.yml) for ARM64 and x64. A branch push alone can leave four builds untested. CI keeps artifacts for 14 days.

Record the OS, CPU and input device for each test. Distinguish a physical connection from a virtual mouse. A VM may omit wheel tilt and extra buttons.

### Linux and Windows

Use the [native builds](../../../docs/development.md#build-and-test) or unpack the matching CI artifacts. For each archive, compare its SHA-256 with the adjacent checksum, then confirm it contains the executable, `LICENSE` and `Lucide-LICENSE.txt`. Stop on a mismatch.

- Run `list` and `check --config docs/config.example.json` with each executable from the repository root. Use a disposable profile to [test a mapping](../../../docs/README.md#try-a-mapping). Check that **Stop** restores ordinary middle click.
- On Windows, check that two mice use the same rule. Switch between two ordinary apps and verify that the foreground executable selects the profile.
- On Linux, [test virtual input](../../../docs/development.md#verify-linux-input) in a disposable VM. Verify that X11 follows focus. In a Wayland session, select a profile manually and release modifiers before clicking. Unplug the selected mouse and check that remapping stops.
- In tagged builds, check [update notifications](../../../docs/README.md#updates). A newer stable release opens in the browser for manual installation.

### macOS

Use a Mac with the macOS SDK and stable Rust with Cargo. For universal builds, install both Rust targets with `rustup target add aarch64-apple-darwin x86_64-apple-darwin`. Packaging the DMG also requires Python 3.11 or later. From the repository root, run each command after the previous one succeeds. Replace the example tag with the candidate version.

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
Scripts/test.sh
cargo run --locked -p zbs-mouse -- --snapshots .build/ui-smoke
cargo test --locked --workspace --no-default-features
Tests/Scripts/ReleaseTests.sh
RELEASE_TAG=v1.2.3 UNIVERSAL=1 Scripts/build.sh
Scripts/dmg.sh
```

The [build script](../../../Scripts/build.sh) replaces `.build/ZBS Mouse.app`. Setting `RELEASE_TAG` [stamps the release build](../../../Scripts/stamp-version.sh) and enables Sparkle locally. It creates no Git tag. The [packaging script](../../../Scripts/dmg.sh) verifies the disk image, app signature and Applications link.

CI uses ad-hoc signing with Hardened Runtime and a [library validation exception](../../../Resources/AdHoc.entitlements) for Sparkle. Gatekeeper can block these downloads. For a Developer ID build, set `SIGN_IDENTITY` to the certificate name and notarize separately. Library validation stays enabled.

Use a test account for installation and removal.

- Test both scroll axes, extra buttons, modifiers, trackpad gestures, focus changes, sleep and reconnection.
- Test pause, language selection, reopening with the menu bar icon hidden, login and uninstall.
- Test [Safari](../../../docs/README.md#open-a-tab-in-safari) with access granted and denied. Where supported, grant access only to Safari and verify that other apps keep their normal input.
- On a fresh installation, verify that automatic checks are off. Run a manual check.

## Publish the GitHub release

1. Verify that the chosen commit passed [CI](../../../.github/workflows/checks.yml) and matches the tested source. Check existing remote tags and [releases](https://github.com/romansalin/zbs-mouse/releases) before pushing or retrying.
2. Use `vMAJOR.MINOR.PATCH` for a stable release. For a prerelease, append `-alpha.N`, `-beta.N` or `-rc.N` with a positive integer.
3. When authorized to release, push only the intended tag for that commit. **A tag push triggers public distribution after CI passes.**
4. Check the workflow for that tag and verify the six packages and their six checksum files below. If CI fails, inspect its logs and any existing release before retrying. Never move a published tag or replace a published ZIP.

| Purpose | Asset | Checksum file |
| --- | --- | --- |
| Manual installation | `zbs-mouse-universal.dmg` | `zbs-mouse-universal.dmg.sha256` |
| Sparkle and Homebrew | `zbs-mouse-universal.zip` | `SHA256SUMS` |
| Linux | `zbs-mouse-linux-arm64.tar.gz`, `zbs-mouse-linux-x64.tar.gz` | Each archive name plus `.sha256` |
| Windows | `zbs-mouse-windows-arm64.zip`, `zbs-mouse-windows-x64.zip` | Each archive name plus `.sha256` |

Verify the published Windows and Linux archives on the corresponding platforms before announcing them. Test both Windows ZIPs on a clean system without the Visual C++ Redistributable. Confirm the published release page shows the [official Slint badge](https://github.com/slint-ui/slint/blob/v1.19.1/LICENSES/LicenseRef-Slint-Royalty-free-2.0.md#2-license-conditions---attribution). Keep it visible when editing release notes.

**Stop here for prereleases.** To promote `v1.2.3-rc.1`, test and publish `v1.2.3` as a separate stable release. Use its ZIP for Sparkle and Homebrew. The release candidate embeds build `1.2.3fc1`, which fails the stable version check.

## Verify the stable macOS download

1. Download the archive and its checksum file from the same published release.
2. In the download folder, run `shasum -a 256 -c SHA256SUMS` for the ZIP or `shasum -a 256 -c zbs-mouse-universal.dmg.sha256` for the DMG.
3. Require `OK` for the intended filename. If verification fails, stop and check the release assets.
4. Test the exact published ZIP before distributing it through Sparkle or Homebrew. If the app fails, fix the problem in a higher version.

## Prepare the signed update feed

Read [the live feed on main](https://raw.githubusercontent.com/romansalin/zbs-mouse/main/updates/appcast.xml) at `SUFeedURL` from [Info.plist](../../../Resources/Info.plist). A checkout of a tag can contain an older feed. Proceed only if the stable version is newer than the live version.

Use the maintainer's login Keychain with the Sparkle Ed25519 key for `dev.romansalin.zbs-mouse`. Only the public key belongs in `Info.plist`. Keep an encrypted backup of the private key. Never expose it in Git, logs or assets. See [Sparkle's signing guide](https://sparkle-project.org/documentation/publishing/).

From the repository root, set the actual tag and absolute path of the verified ZIP in the same shell.

```sh
TAG=v1.2.3
ZIP="$HOME/Downloads/zbs-mouse-universal.zip"
Scripts/prepare-update.sh "$TAG" "$ZIP"
```

[The script](../../../Scripts/prepare-update.sh) uses [the pinned Sparkle tools](../../../Scripts/setup-sparkle.sh) under `.build/Sparkle-2.11.2`. It checks the published checksum, signature, architectures, versions, bundle ID, feed URL, public key and [update policy](../../../Scripts/update-checks.sh). It signs locally and prints a path under `.build/update.XXXXXXXX/`. If any check fails, leave the live feed unchanged and resolve the mismatch.

## Publish and verify the feed

1. Review the generated `appcast.xml`. Check the version, ZIP byte length and URL against the published asset. The URL must end in `/releases/download/$TAG/zbs-mouse-universal.zip` with the actual tag.
2. Copy the reviewed file to `updates/appcast.xml` byte for byte. Editing or reformatting invalidates the signature.
3. Run `Scripts/test.sh` from the repository root. The [feed test](../../../crates/zbs-mouse/src/feed.rs) verifies the signature and bundle ID. Stop on failure.
4. Recheck the live version at `SUFeedURL`. If it changed, stop and compare versions again. When authorized, publish the verified feed to `main`.
5. In an earlier installed release with Sparkle, check for updates. Postpone once and verify that the current app keeps running.
6. Check again and approve installation. After relaunch, verify the build under **About ZBS Mouse**.

Linux and Windows use the same signed feed for [release notifications](../../../docs/README.md#updates). Verify that the release page offers both architectures for each system before publishing the feed.

For Mac builds without Sparkle updates, use [manual installation](../../../docs/README.md#setup).

## Update Homebrew on macOS

The tap has its own repository. When the cask update is in scope, follow [the ZBS Mouse cask instructions](https://github.com/romansalin/homebrew-tap/blob/main/docs/zbs-mouse.md#publish-a-cask-update) for the tested stable ZIP. Check the version, URL and SHA-256 before publishing. Test first launch with Gatekeeper enabled and verify the installed version.

Report the tested commit, checks and any published URLs. Distinguish completed distribution steps from pending ones.
