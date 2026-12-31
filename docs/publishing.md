# Publish a ZBS Mouse update

[Guide](README.md) · English · [Русский](publishing.ru.md) · [简体中文](publishing.zh-CN.md)

[Signing](#signing-identity) · [GitHub release](#publish-the-release) · [Prepare the feed](#prepare-the-feed) · [Verify and publish](#verify-and-publish) · [Homebrew](#homebrew)

A GitHub release makes the DMG and ZIP available for download. The app offers an update only after the signed [stable feed](../updates/appcast.xml) on `main` includes it. Only increasing versions tagged `vMAJOR.MINOR.PATCH` belong in this feed.

## Signing identity

Use the maintainer's macOS account with the Sparkle Ed25519 key in the login Keychain under `dev.romansalin.zbs-mouse`. Keep only the public key in [Info.plist](../Resources/Info.plist).

Keep an encrypted backup of the private key. Never put it in Git, logs or release assets. Losing it can force users to reinstall manually. See [Sparkle's signing guide](https://sparkle-project.org/documentation/publishing/).

[CI](../.github/workflows/checks.yml) uses ad-hoc signing with Hardened Runtime and a [library validation exception](../Resources/AdHoc.entitlements) for the bundled Sparkle framework. For a Developer ID build, set `SIGN_IDENTITY` to the certificate name and notarize separately. Library validation stays on. Sparkle's update checks are independent of Gatekeeper.

## Publish the release

To test the updater before creating a tag, run `RELEASE_TAG=v1.2.3 Scripts/build.sh` with the intended version. This stamps the local app and enables Sparkle. It creates no Git tag or release. Run `Tests/Scripts/ReleaseTests.sh` after `swift test` for offline checks.

1. Test on a Mac. Check both scroll axes, modifiers, trackpad gestures, focus changes, sleep and reconnect.
2. Test pause, language selection, access limited to Safari, denied access and uninstall. Check that automatic checks default to off and manual checks work.
3. When ready to publish, push the version tag for the tested commit. This triggers a public release after CI passes.

CI tests pushes and pull requests, verifies a universal build and retains artifacts for 14 days. Version tags set both version fields. Tags ending in `-alpha.N`, `-beta.N` or `-rc.N` (positive integers) produce prereleases. Stop here for those tags.

To build the installer locally, run `UNIVERSAL=1 Scripts/build.sh && Scripts/dmg.sh` with Python 3.11 or later. Python is only needed to package the DMG. CI publishes the disk image and `zbs-mouse-universal.dmg.sha256` for manual installation. Sparkle uses the ZIP and the release script checks it against `SHA256SUMS`.

## Prepare the feed

1. Download `zbs-mouse-universal.zip` and `SHA256SUMS` from the same [release](https://github.com/romansalin/zbs-mouse/releases).
2. In the download folder, run `shasum -a 256 -c SHA256SUMS`. Stop unless it prints `zbs-mouse-universal.zip: OK`.
3. Test that exact download. If it fails, fix the issue and release a higher version. Never replace a published ZIP.
4. From the repository root, run the commands below in one shell. Replace the example tag and path with the tested release values.

```sh
TAG=v1.2.3
ABSOLUTE_PATH_TO_ZIP="$HOME/Downloads/zbs-mouse-universal.zip"
swift package resolve && Scripts/prepare-update.sh "$TAG" "$ABSOLUTE_PATH_TO_ZIP"
```

[The script](../Scripts/prepare-update.sh) finds the Sparkle tools under `.build/artifacts` and stops if more than one copy is present. It checks the published checksum, bundle signature, architectures, version, bundle ID, feed URL and public key. Before signing the update and feed, it [verifies the security and privacy settings](../Scripts/update-checks.sh), including signature checks, disabled profiling and user approval for installation.

Look for the printed path to `.build/update.XXXXXXXX/appcast.xml`. Nothing has been published to the feed yet. If a check fails, leave the live feed unchanged and resolve the mismatch before retrying.

## Verify and publish

1. Review the generated version, ZIP byte length and exact release asset URL. The URL must end in `/releases/download/$TAG/zbs-mouse-universal.zip` with the actual tag.
2. Copy the reviewed file to `updates/appcast.xml` without editing or reformatting it. Any change invalidates the signature.
3. Run `swift test` from the repository root. Stop if the embedded public key or bundle ID check fails.
4. Publish the verified feed to `main`. Users can now discover the update.
5. In an earlier installed version with Sparkle, check for updates. Postpone once and confirm the current app keeps running.
6. Check again and approve the update. Confirm the app relaunches and **About ZBS Mouse** shows the new version and build.

For earlier builds without Sparkle and for Debug or Test builds, see [manual installation](README.md#setup).

## Homebrew

After testing the published stable ZIP, [update the Homebrew cask](https://github.com/romansalin/homebrew-tap#publish-a-cask-update) in the separate tap. Publishing a GitHub release or a Sparkle feed leaves the tap unchanged.

Before announcing Homebrew support, check the first launch on a Mac with Gatekeeper enabled. Verify the installed version under **About ZBS Mouse**.
