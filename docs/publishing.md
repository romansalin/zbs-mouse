# Publishing updates

The app reads [the stable feed](../updates/appcast.xml) on demand or after the user enables daily checks. The initial feed is signed and empty. A GitHub release alone does not add an update to the feed.

## Signing identity

The maintainer's login Keychain stores the Sparkle Ed25519 key under the account `dev.romansalin.zbs-mouse`. Only the public key belongs in [Info.plist](../Resources/Info.plist). Keep an encrypted backup under the maintainer's control. Losing the key can require a manual reinstall. See [Sparkle's signing instructions](https://sparkle-project.org/documentation/publishing/). Never put private keys in Git, workflow logs or release assets.

The release build embeds the pinned Sparkle framework. With an Apple Developer ID, pass the certificate name as `SIGN_IDENTITY` and notarize separately. The current CI uses an ad-hoc signature. Hardened Runtime remains on, with a library validation exception in that local signing mode. Sparkle verifies updates independently of Gatekeeper.

## After manual acceptance

1. Test the app on a Mac. Check a profile allowed for Safari alone, a denied profile, ordinary scroll, language selection, a manual check and the default off state for automatic checks.
2. Use the existing version tag workflow when ready to publish. Only stable tags of the form `vMAJOR.MINOR.PATCH` belong in the update feed. The build stamps both version fields from the tag. Use increasing versions.
3. Download the exact release ZIP and SHA256SUMS. Verify them with `shasum -a 256 -c SHA256SUMS` in the download directory. Test the downloaded build. Never replace a published ZIP with a different build of the same version.
4. From the repository root run `swift package resolve`, then `Scripts/prepare-update.sh "$TAG" "$ABSOLUTE_PATH_TO_ZIP"`. The script matches the ZIP to the published SHA256SUMS, verifies the app identity, architecture, version and signing settings and uses the local Keychain to sign the ZIP and feed. It writes a candidate feed under `.build` and does not publish it.
5. Review the generated XML. Check the version, exact GitHub release asset URL and signed length. Copy the reviewed file to `updates/appcast.xml` without reformatting it. Run `swift test` to verify the feed with the embedded public key. Publishing this file to `main` makes the update visible to clients. Never edit a signed feed by hand.
6. Test from a previous installed release. Check that postponing leaves the running app untouched, and that confirming downloads, validates, installs and relaunches the new version.

Debug and Test builds cannot update themselves. The first upgrade from a build without Sparkle is manual.
