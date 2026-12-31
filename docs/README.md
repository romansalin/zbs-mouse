# ZBS Mouse guide

[Home](../README.md) · English · [Русский](README.ru.md) · [简体中文](README.zh-CN.md)

[Install](#setup) · [Test a button](#test-a-button) · [Set up Safari](#open-a-tab-in-safari) · [Grant access](#permissions) · [Fix a problem](#troubleshooting)

[Profiles](#rules) · [Actions](actions.md) · [Language and login](#language-and-login) · [Edit JSON](#edit-the-config-file)

[Rename a button](#rename-a-button) · [Hide or restore the menu bar icon](#hide-or-restore-the-menu-bar-icon)

[Privacy](#privacy) · [Updates](#updates) · [Uninstall](#uninstall) · [Build from source](#development)

## Setup

Use macOS 14 or later on Apple silicon or Intel. The builds on GitHub use an ad-hoc signature and lack Apple notarization. If Gatekeeper blocks the download, [build from reviewed source](#development).

### Install from a disk image

1. Download `zbs-mouse-universal.dmg` and `zbs-mouse-universal.dmg.sha256` from the [same release](https://github.com/romansalin/zbs-mouse/releases). If the release only has a ZIP, use the steps below.
2. In the download folder, run `shasum -a 256 -c zbs-mouse-universal.dmg.sha256`. Stop if verification fails.
3. Open the DMG. Drag **ZBS Mouse** onto **Applications** in the Finder window, then eject the disk image.
4. Launch ZBS Mouse from Applications. **Open at login** defaults to on for an installed copy. You can turn it off under **Settings… → General**.

### Install from a ZIP

1. Download `zbs-mouse-universal.zip` and `SHA256SUMS` from the [same GitHub release](https://github.com/romansalin/zbs-mouse/releases) into one folder.
2. Verify the ZIP before extracting it. If verification fails, stop and download both files again.

   <details>
   <summary>How to verify the ZIP in Terminal (SHA-256)</summary>

   Open the folder containing both files in Terminal and run this command.

   ```sh
   shasum -a 256 -c SHA256SUMS
   ```

   Look for `zbs-mouse-universal.zip: OK`. The checksum detects a damaged or mismatched download. It cannot verify who published the app.

   </details>

3. Extract the ZIP and move `ZBS Mouse.app` to a permanent location such as `~/Applications`.
4. Open the app. Look for the mouse with a **Z** in the menu bar.

### Test a button

You can test the mouse without granting access to other apps. Quit other mouse remappers before you start.

**If you might return to 0.2.1, [back up your configuration](#edit-the-config-file) before testing.** That version cannot load the file after you rename a button or assign an action to buttons 6–32. ZBS Mouse can also save one of these buttons automatically when you press it in the profiles window. To go back, quit ZBS Mouse and restore your backup before launching 0.2.1.

1. In the menu bar, choose **ZBS Mouse → Mouse profiles…**. If the icon is hidden, open ZBS Mouse from Spotlight.
2. Select the mouse at the top of the window.
3. Move the pointer inside the window.
4. Press the wheel or an extra button, or scroll horizontally.

The window scrolls to the matching row. The row lights up briefly. The control name appears below the mouse name.

ZBS Mouse shows [buttons 3–32](https://developer.apple.com/documentation/coregraphics/cgmousebutton) and discrete horizontal scrolling when the device reports them. It remembers additional controls detected in this window for the same mouse model. Some receivers report buttons the mouse lacks.

[If the button does not appear, check the device and the input.](#troubleshooting)

### Rename a button

1. Click the pencil beside the button.
2. Enter a **Button name**.
3. Click **Apply**.

The original label appears below the new name in every profile for this mouse model.

To restore the original name, click the pencil and choose **Reset name**. The mappings stay the same.

### Open a tab in Safari

1. Select **Safari** in the sidebar. If it's missing, click **Add app** and select Safari.
2. Set **While holding** to **None**.
3. In the **Middle click** row, choose **Tabs → New tab**. You can use another detected button instead.
4. If you see **Mappings unavailable**, [check access for Safari](#permissions).
5. Switch to Safari and press the button once over an empty part of a page.

One new tab should open. To undo this change, choose **Use all apps setting** in the same row.

## Permissions

**Review the scope before granting access.** A profile controls which shortcut runs. The macOS permission can allow control of the entire Mac. If that scope is too broad, leave access off. The [button test](#test-a-button) still works.

Select the app's profile after assigning an action. **All apps** cannot request access on behalf of other apps.

- **macOS 27.3 or later** — Click **Request access** if available. When prompted, click **Choose Apps** and select only the app you want to control.
- **If no prompt appears on macOS 27.3 or later** — Click **Show in Finder** to identify the running copy. Open **System Settings… → Privacy & Security → System & App Protection Override**. Use **+** to add that copy of ZBS Mouse. Click **Choose Apps** and select the target app. [Apple explains the options](https://support.apple.com/en-us/149699).
- **Earlier versions** — In **System Settings → Privacy & Security → Accessibility**, review and enable access for ZBS Mouse if you accept the scope.

Switch to the target app and test the button again. If the warning persists, quit and reopen the same copy of ZBS Mouse. Moving, rebuilding or updating the app may require fresh permission.

## Rules

Each mouse model has its own profiles. **All apps** supplies defaults for every app you allow. A rule in an app profile overrides only the same button and modifier.

**Example — copy with Option + middle click, except in iTerm2**

1. Under **All apps**, set **While holding** to **⌥** (Option).
2. For **Middle click**, choose **Edit → Copy**.
3. Select **iTerm2** in the sidebar. Its name may appear as **iTerm**.
4. For the same combination, choose **System default**.

Select text in an allowed app and try Option + middle click. Paste to check the result. In iTerm2, the same click keeps its original behavior.

| To change one combination in an app | Choose |
| --- | --- |
| Follow the rule in **All apps** again | **Use all apps setting** |
| Keep the original mouse behavior even if a common rule exists | **System default** |
| Ignore that input entirely | **Disable button** |

### Custom shortcuts

Each control has five independent mappings. Choose **None** or one modifier under **While holding** — ⌃ Control, ⌥ Option, ⇧ Shift or ⌘ Command. Holding two or more together leaves the mouse input unchanged.

To send a shortcut, choose **Custom shortcut…** in the button's row. Select a key and any combination of modifiers, then click **Apply**. Keys use physical ANSI positions. Test the shortcut with your keyboard layout in the target app.

To reuse a shortcut, give it an **Action name** such as **Show terminal** before you click **Apply**. Choose it under **My actions** on another button or modifier in the same mouse and app profile. Leave the name blank for a one-off shortcut.

Select **Edit** under **My actions** to change the name or keys for every button using it. Deleting the action keeps the shortcuts on those buttons. Deleting the profile also removes its saved actions.

If you plan to return to 0.1.0, back up your configuration before saving named actions. That version cannot read profiles with named actions.

[All controls, actions and shortcuts](actions.md)

### Add or remove a profile

When ZBS Mouse first detects a model, it creates profiles for installed copies of Safari, Google Chrome and iTerm2. If horizontal scrolling is available when it creates one of these profiles, scrolling left and right switches tabs.

- To add an app later, click **Add app** and select its `.app` file. Other apps start with the common rules.
- **Removing a profile deletes its custom rules.** Select the profile, click **−**, then **Remove**. Common rules apply immediately. Adding the app again restores any applicable preset.

## Language and login

Open **Settings… → General** in the ZBS Mouse menu to change **Language** or **Open at login**. In the profile window, press `⌘,` to open settings.

For new installations, ZBS Mouse requests login registration once when you first launch it from `/Applications` or `~/Applications`. If you already have a configuration, upgrading preserves your login setting. If macOS requires approval, choose **Allow in Login Items…**. Debug builds skip automatic registration. Launch the installed app to change the setting.

### Hide or restore the menu bar icon

1. Open ZBS Mouse from Spotlight or Applications.
2. Click **Settings…** in the sidebar.
3. Under **General**, turn **Show icon in menu bar** on or off.

The icon is visible by default. When you hide it, mappings keep working. The **…** menu appears next to **Settings…** in the sidebar.

If you close the window, reopen ZBS Mouse from Spotlight. Use **…** to pause mappings, check for updates or quit.

## Edit the config file

ZBS Mouse saves changes in the profile window immediately. Editing the JSON file is optional.

1. Choose **Settings… → Show config** to reveal `~/.config/zbs-mouse/config.json`.
2. Back up the file. Avoid changing mappings in the app while editing it.
3. Edit your rules using the [example](config.example.json). Keep your mouse ID and the `*` profile for common rules.
4. Save the file, then choose **Settings… → Reload**.
5. Check the changed row in the profile window.

The mouse ID combines the vendor and product IDs, for example `046d:b03e`. Use the app’s bundle ID for app-specific rules. See [JSON keys and actions](actions.md).

If the file changes on disk, reload it before editing in the app. Invalid JSON or unknown fields pause remapping. Fix the file or restore your backup, then click **Reload config**.

## Troubleshooting

| Symptom | What to check |
| --- | --- |
| No menu bar icon | Open ZBS Mouse from Spotlight and [restore the icon](#hide-or-restore-the-menu-bar-icon). |
| No button label | Check the selected mouse. Reconnect it and retry. Try a single press without modifiers. Some firmware buttons never reach macOS. |
| A label appears but the shortcut fails | Check **Enabled**, the selected modifier and the [app's permission](#permissions). If paused, click **Resume**. Try the displayed shortcut on the keyboard. If needed, [set your own](#custom-shortcuts). |
| Mouse event handler unavailable | Switch to the selected app to retry. If macOS denies access, the mouse keeps its normal behavior. |
| Horizontal scroll goes the wrong way | Open the menu next to the mouse name and toggle **Reverse horizontal scroll**. |
| Tabs skip or repeat | Run only one copy of ZBS Mouse. Tilt the wheel briefly and release it. |
| Horizontal scrolling doesn’t switch tabs | Try one step directly to the side. ZBS Mouse leaves smooth and diagonal scrolling unchanged. |
| Two mice share settings | Matching vendor and product IDs share one set of profiles. |

To stop all mappings temporarily, choose **Pause mappings** in the ZBS Mouse menu. To report a problem, use **About ZBS Mouse** to find the version and build. **Report an issue…** opens GitHub. Include your macOS version, mouse model, target app and button test result.

## Privacy

ZBS Mouse reads device IDs and identifies the foreground app. It handles scroll and auxiliary button events for that process, including the modifier flags on those events. It sends the shortcut to the same process.

The app does not monitor keystrokes, read the clipboard, capture the screen, run a server or send analytics. The config contains device names and IDs, button names, learned controls, app IDs and mappings. Review it before sharing.

[Access checks](../Sources/ZBSMouse/Access.swift) · [Device matching](../Sources/ZBSMouse/Hardware.swift) · [Mouse events](../Sources/ZBSMouse/MouseEngine.swift) · [Update settings](../Resources/Info.plist)

## Updates

Choose **Check for Updates…** or **Update available** in the ZBS Mouse menu. The app offers only [stable releases](../updates/appcast.xml). You can postpone the update or approve the download and installation. ZBS Mouse restarts after installation.

Daily checks are off by default. To enable them, choose **Settings… → Updates → Check for updates automatically**.

**No update option?** If **About ZBS Mouse** shows **Local build**, in-app updates are disabled. [Rebuild from source](#development) or [install a release manually](#setup).

During a check, GitHub receives your IP address and user agent. ZBS Mouse sends no system profile, mouse events or settings. It verifies the update signature before installation.

## Uninstall

1. Turn off **Settings… → General → Open at login**.
2. Choose **Quit ZBS Mouse**. If the icon is hidden, use the [sidebar menu](#hide-or-restore-the-menu-bar-icon).
3. Revoke access in [System Settings](#permissions).
4. Move the app to the Trash.

Your [config file](#edit-the-config-file) stays on disk. Delete it separately only if you no longer need your profiles.

## Development

Use Swift 6 and the macOS SDK. A local build needs no Apple developer account. Swift Package Manager downloads the pinned [Sparkle framework](../Package.swift) on first build.

From the repository root, run each command after the previous one succeeds.

```sh
swift test
Scripts/build.sh
open ".build/ZBS Mouse.app"
```

The script verifies the signature and prints `Built` followed by the app path. Open the bundle to load the translations and app identity. Continue with the [button test](#test-a-button).

For in-app updates, build from a clean checkout of a release tag. Update builds from source archives, untagged commits or modified checkouts manually.

<details>
<summary><a name="debug-in-vs-code"></a>Debug in VS Code or Terminal</summary>

Quit the release app before testing your mouse. Debug has separate permissions, language preferences and `~/.config/zbs-mouse-debug/config.json`.

In VS Code, install the Swift and LLVM LLDB DAP extensions. Open the repository folder, select **ZBS Mouse · Debug app** under **Run and Debug**, then press F5. Alternatively, run this from the repository root.

```sh
Scripts/build.sh debug && open ".build/ZBS Mouse Debug.app"
```

To [grant access](#permissions) to the debug app, press ⇧⌘G in the file picker and enter the full path to the hidden `.build` folder.

</details>

<details>
<summary><a name="check-debug-permissions"></a>Check debug permissions</summary>

With the debug bundle built and Safari running, run this from the repository root.

```sh
Scripts/check-access.sh com.apple.Safari
```

The script uses Launch Services to check the debug app's identity without requesting permission or sending input. Running the executable directly can report Terminal's permissions instead.

- `Target access: true` means the app can control Safari.
- `Event posting` is a general check. A `false` result can coexist with per-app access.
- `Mouse tap: enabled` means macOS allowed a mouse filter for the running process. Verify delivery separately with the [Safari test](#open-a-tab-in-safari).

</details>

[Release instructions for maintainers](../.agents/skills/macos-release/SKILL.md#release-zbs-mouse-for-macos) · [Sparkle license](Sparkle-LICENSE.txt)
