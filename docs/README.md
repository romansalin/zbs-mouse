# ZBS Mouse guide

[Home](../README.md) · English · [Русский](README.ru.md) · [简体中文](README.zh-CN.md)

[Setup](#setup) · [Rules](#rules) · [Privacy](#privacy) · [Troubleshooting](#troubleshooting) · [Development](#development)

## Setup

1. Use macOS 14 or newer. Choose a [release](https://github.com/romansalin/zbs-mouse/releases) or build from source below. The ZIP contains one universal app. Download SHA256SUMS alongside it and run `shasum -a 256 -c SHA256SUMS` in the download folder. A checksum detects corruption. These builds have an ad-hoc signature without Apple notarization. If Gatekeeper blocks a download, build from reviewed source.
2. Keep a single copy in a stable location such as `~/Applications`. Choose **Mouse profiles** from the menu bar. Open **Settings** with the sidebar gear or ⌘, to change the language, login preference or configuration file. **About ZBS Mouse** shows the version, build and author. **Report an issue** opens GitHub in your browser.
3. Choose the mouse. ZBS Mouse creates a profile for each new HID mouse with a usable vendor and product ID. The name in the example is a label. The app reads the static HID descriptor to show available controls. If it misses a control, try it here to remember it for this model. Assign an action manually for a newly learned control. With the pointer over the profile editor, press a button or scroll horizontally. The device header should show the control even without accessibility access.
4. Review access below. Assign Next tab to a detected button in Safari. With three tabs open, click once, then scroll vertically. If horizontal scrolling is supported, test both directions. Repeat in Chrome and iTerm2. Verify trackpad scrolling stays normal. Quit other remappers during this check.
5. If you installed an app later, use **Add app** and select its .app. Safari, Google Chrome and iTerm2 get tab switching if a horizontal wheel is detected. Other apps inherit common settings. Removing a profile reverts to common rules. Re-adding restores the preset.

## Rules

Choose **All apps** or an app, then a modifier and a button. Each control has five independent inputs, plain or with one of Control, Option, Shift and Command. Multiple held modifiers pass through. A shortcut you send can combine several modifiers. Shortcuts use physical ANSI key positions. Verify custom layouts in the destination app.

- **Use all apps setting** removes the override. **System default** bypasses a common mapping. **Disable button** consumes the input.
- Try Option + middle click for Copy in All apps. To retain the normal click in iTerm2, override that same combination with System default.
- Each change saves immediately. **Show config** reveals `~/.config/zbs-mouse/config.json`. Review the [tested sample](config.example.json). Back up your own file before editing it. Use **Reload** after external edits. A malformed file pauses remapping. Unknown fields are rejected. Writes are atomic and preserve a file symlink. Avoid simultaneous edits.
- In JSON, a device key is a lowercase hexadecimal vendor and product pair. An application key is its bundle ID, or `*` for common rules. Slots are `tiltLeft`, `tiltRight`, `middle`, `back`, `forward`, optionally prefixed by `option+`, `shift+`, `control+` or `command+`.

[All actions and key codes](actions.md) · [Mapping implementation](../Sources/MouseCore/Mapping.swift)

## Privacy

**Remapping requires control of other apps.** In System Settings → Privacy & Security, look for Accessibility or the system and app protection controls on newer releases. Choose ZBS Mouse. Start with the narrowest available access. macOS can require broader control to intercept mouse input and send shortcuts. If that is unacceptable, leave access off. The local button check remains available. Rebuilding or moving an ad-hoc signed app may invalidate its permission.

The app reads model and registry IDs and the foreground process. It uses a process-specific Quartz tap for scroll and auxiliary mouse events. It reads modifier flags on those events. It sends key down and up to the target PID. It does not monitor keyboard events, read clipboard contents, capture screens, open a server, or send telemetry. The OS permission itself is powerful. Inspect [access checks](../Sources/ZBSMouse/Access.swift), [device matching](../Sources/ZBSMouse/Hardware.swift) and [event delivery](../Sources/ZBSMouse/MouseEngine.swift). Check the Network tab in Activity Monitor while testing. The JSON contains device names and codes, learned controls, app identifiers and mappings. The language preference is stored in UserDefaults. Review it before sharing dotfiles.

## Troubleshooting

- **No button label** — verify the selected mouse. Reconnect it and try again. Quartz field 87 is undocumented. Missing IDs, unsupported firmware buttons, continuous and diagonal scroll events pass through. Identical vendor/product pairs share settings.
- **Label works but no action** — check Enabled, Pause mappings, the selected modifier, the active app and system permission. Try the keyboard shortcut by hand. Use a custom shortcut if the app uses different bindings. After changing permissions, quit and reopen the same bundle.
- **Wrong direction or repeated tabs** — open the menu next to the mouse name and toggle Reverse horizontal scroll. Same-direction repeats within 160 ms are grouped. Holding the wheel may generate further bursts. Ensure the debug and release apps are not both remapping.
- **Remove** — disable Open at login, quit from the menu bar, revoke access and move the app to Trash. Keep or delete the config separately.

## Updates

Choose **Check for Updates…** in the menu bar. In **Settings → Updates**, switch on daily checks if you want to be notified. Automatic checks are off by default. Sparkle shows the available version and asks before downloading and installing it. You can postpone the update. Installation restarts ZBS Mouse. A new ad-hoc signature can require you to grant app access again.

Checks request a signed feed from GitHub. GitHub receives normal web request data, including the IP address and user agent. System profiling is disabled. The app never includes mouse events or profiles in the request. Sparkle verifies the signed feed, the bundle ID and the archive signature before extraction. Only stable releases added to the feed are offered. Debug and Test builds do not self-update.

The first build with Sparkle must be installed manually. Local ad-hoc builds use a library validation exception to load the embedded framework. Developer ID builds retain library validation. The Sparkle signature is separate from Apple notarization. See the [release procedure](publishing.md) and [Sparkle license](Sparkle-LICENSE.txt).

## Development

Clone the repository. From its root run `swift test` and `Scripts/build.sh` using Swift 6 with the macOS SDK. Run `UNIVERSAL=1 Scripts/build.sh` for both architectures. Verify with `codesign --verify --strict --verbose ".build/ZBS Mouse.app"`. No developer account is needed for the local build.

For VS Code, install Swift and LLVM's LLDB DAP extension. Open the repository folder, select **ZBS Mouse · Debug app** under Run and Debug, then press F5. This builds a separate bundle with localized resources. Debug uses `~/.config/zbs-mouse-debug/config.json`. Test hardware with one running copy only.

For a manual debug build, run these commands in the project directory.

```sh
Scripts/build.sh debug && open ".build/ZBS Mouse Debug.app"
```

The debug app has separate permissions and language preferences. The standalone Swift executable lacks the app’s translations and bundle identifier. In the Safari profile, use **Request access** if available. If no dialog appears on macOS 27.3 or later, use **Show in Finder** to locate this copy. In **Privacy & Security → System & App Protection Override**, click **+** and add the debug app. Select **Choose Apps** and allow only Safari. Press ⇧⌘G in the file picker to enter the hidden `.build` directory. [Apple’s guide](https://support.apple.com/en-us/149699) explains how to limit access. The following command checks both permissions without requesting access or sending input.

```sh
Scripts/check-access.sh com.apple.Safari
```

Run the script through Launch Services so macOS checks the app’s identity. Running the executable directly from Terminal can give a different answer.

- `Target access` checks permission to control the named app. A denial affects only that app.
- `Event posting` is a general system check. It takes no app identifier.
- `Mouse tap` checks whether macOS allows a mouse filter for that process. The target app must be running. No keyboard events are requested or sent during this test.

If macOS refuses the filter, the mouse keeps its normal behavior. An enabled filter alone does not confirm that the app handles the shortcut. Test with two tabs open.

[CI](../.github/workflows/checks.yml) tests pushes and pull requests, verifies the universal bundle and uploads artifacts for 14 days. Version tags publish a ZIP and SHA256SUMS. A suffix such as `-beta.1` marks a prerelease. Before tagging, test both directions, modifiers, focus changes, sleep, reconnect, pause, permission refusal and removal on real hardware.

### Universal build size

![Universal macOS build with the updater bundled.](footprint.svg)

The chart sums the files in a local universal build using decimal units. Run `UNIVERSAL=1 Scripts/build.sh` followed by [Scripts/footprint.sh](../Scripts/footprint.sh) to reproduce it.
