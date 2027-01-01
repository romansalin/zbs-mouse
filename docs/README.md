# ZBS Mouse for macOS

[Home](../README.md) · English · [Русский](README.ru.md) · [简体中文](README.zh-CN.md)

[Install](#setup) · [Test a button](#test-a-button) · [Set up Safari](#open-a-tab-in-safari) · [Grant access](#permissions) · [Troubleshooting](#troubleshooting) · [Linux and Windows](desktop-preview.md)

[Profiles](#add-or-remove-a-profile) · [Rules](#rules) · [Rename a button](#rename-a-button) · [Custom shortcuts](#custom-shortcuts) · [Action reference](actions.md)

[Language and login](#language-and-login) · [Menu bar icon](#hide-or-restore-the-menu-bar-icon) · [Back up or edit settings](#edit-the-config-file)

[Privacy](#privacy) · [Updates](#updates) · [Uninstall](#uninstall) · [Build from source](#development)

## Setup

ZBS Mouse runs on macOS 14 or later on Apple silicon and Intel Macs. GitHub releases use an ad-hoc signature and lack Apple notarization. If Gatekeeper blocks the app, you can [review the source and build it yourself](#development).

[Open at login](#language-and-login) is on by default for new installations. Upgrades keep your existing preference.

### Install from a disk image

1. Download `zbs-mouse-universal.dmg` and `zbs-mouse-universal.dmg.sha256` from the [same release](https://github.com/romansalin/zbs-mouse/releases). If the release only has a ZIP, use the steps below.
2. In Terminal, open the folder containing both files and run `shasum -a 256 -c zbs-mouse-universal.dmg.sha256`.
3. Continue only if you see `zbs-mouse-universal.dmg: OK`. Otherwise, download both files again.
4. Open the DMG and drag **ZBS Mouse** onto **Applications** in Finder.
5. Eject the disk image and open ZBS Mouse from Applications.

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

3. Extract the ZIP and move `ZBS Mouse.app` to `/Applications` or `~/Applications`.
4. Open ZBS Mouse from that folder.

### Test a button

You can test the mouse without granting access to other apps. Quit other mouse remappers before you start.

> **Planning to go back to 0.2.1?** [Back up your settings](#edit-the-config-file) before testing. That version cannot read custom button names or saved buttons 6–32. Pressing one of those buttons in the profiles window can save it even before you assign an action. Quit ZBS Mouse and restore the backup before opening 0.2.1.

1. Click the mouse icon in the menu bar and choose **Mouse profiles…**. If the icon is hidden, open ZBS Mouse from Spotlight.
2. Select your mouse at the top of the profiles window.
3. Move the pointer over that window. Press the wheel or an extra button, or scroll one step sideways.

The matching row lights up and the control name appears below the mouse name. This confirms ZBS Mouse detected the input. To check that an app receives a shortcut, [try it in Safari](#open-a-tab-in-safari).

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
4. If the profile asks for permission, [allow access to Safari](#permissions).
5. Switch to Safari and press the button once over an empty part of a page.

One new tab should open. To [follow the common rule](#rules) again, select **Use all apps setting**. To keep the original click even if a common rule exists, select **System default**.

## Permissions

In **Mouse profiles…**, select the app and assign an action. The **All apps** profile sets common rules and cannot request access. You can [test a button](#test-a-button) without giving ZBS Mouse control of other apps.

### macOS 27.3 or later

1. If you see **Request access**, click it.
2. In the macOS dialog, click **Choose Apps**. Select only the apps you want ZBS Mouse to control.

**If no dialog appears**, check access manually. Choosing **Override System Protections** gives the app control of the entire Mac. To limit access, use **Choose Apps**.

1. In the profile’s permissions notice, click **Show in Finder** to locate the running copy of ZBS Mouse.
2. Open **System Settings… → Privacy & Security → System & App Protection Override**.
3. Click **+** to add that copy if it is missing from the list.
4. Click **Choose Apps** and select the target app. [Compare the permission options in Apple’s guide](https://support.apple.com/en-us/149699).

### Earlier versions of macOS

Open **System Settings → Privacy & Security → Accessibility**. Only enable ZBS Mouse if you accept system-wide access.

### Check the result

Switch to the target app and try the button. If you granted access only to Safari, a warning in another profile is expected. If the warning persists in an app you allowed, quit and reopen the same copy of ZBS Mouse. Moving, rebuilding or updating the app may require fresh permission.

## Rules

Each mouse model has its own profiles. **All apps** supplies defaults for every app you allow. An app profile overrides only the same button and modifier.

A label like **Inherit · Copy** means the action comes from **All apps**. If the row shows **System default**, open the menu. The checkmark shows whether the button follows the common rule or always keeps its original behavior.

### Copy with Option + middle click except in iTerm2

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

**If you might return to 0.1.0**, [back up your settings](#edit-the-config-file) before saving a named action. That version cannot read named actions.

1. Select the mouse and app profile. Under **While holding**, choose **None** or one key (⌃ Control, ⌥ Option, ⇧ Shift or ⌘ Command).
2. In the button’s menu, select **Custom shortcut…**.
3. Choose the key and modifiers to send. For example, select **P**, **⇧** and **⌘** for ⇧⌘P.
4. To reuse the shortcut, enter a name in **Action name (optional)**. For a single assignment, leave it blank.
5. Click **Apply**. Test the button in the target app. Keys use physical ANSI positions, so check your keyboard layout.

Each button has five independent assignments. If you hold two or more modifiers, the click keeps its usual behavior. The shortcut sent to the app can include several modifiers.

To reuse a shortcut, open another button’s action list and choose it under **My actions**. Use the pencil beside its name to update every assignment in that profile. Deleting the name keeps the shortcuts on the buttons. Removing the profile deletes its saved actions and mappings.

[All controls, actions and shortcuts](actions.md)

### Add or remove a profile

When ZBS Mouse first detects a model, it creates profiles for installed copies of Safari, Google Chrome and iTerm2. If horizontal scrolling is available when it creates one of these profiles, scrolling left and right switches tabs.

- To add an app later, click **Add app** and select its `.app` file. Other apps start with the common rules.
- **Removing a profile deletes its custom rules.** Select the profile, click **−**, then **Remove**. Common rules apply immediately. Adding the app again restores any applicable preset.

## Language and login

Open **Settings… → General** from the sidebar or menu bar to change **Language** or **Open at login**.

On a fresh install, ZBS Mouse asks macOS to add it to your login items once, on first launch from `/Applications` or `~/Applications`. Upgrades preserve your choice if you already have a configuration.

If macOS asks for approval, turn on **Open at login** and approve the app in Login Items. If the switch is unavailable, open the installed copy from Applications. Debug builds skip automatic registration.

### Hide or restore the menu bar icon

1. Open ZBS Mouse from Spotlight or Applications.
2. Click **Settings…** in the sidebar.
3. Under **General**, turn **Show icon in menu bar** on or off.

The icon is visible by default. Mappings keep working with the icon hidden.

Reopen ZBS Mouse from Spotlight. In **Settings…**, you can pause mappings, check for updates or quit.

## Edit the config file

ZBS Mouse saves changes immediately. To back up your profiles, copy one file.

1. Under **Settings… → Configuration**, click **Show in Finder**. Finder selects `~/.config/zbs-mouse/config.json`.
2. Copy `config.json` to a backup folder. To restore it, quit ZBS Mouse, replace the original with the backup and reopen the app.

### Edit JSON manually

Avoid changing mappings in the app while you edit the file.

1. Keep the [mouse ID and profile keys](actions.md#json) from your own file. The [example](config.example.json) uses `046d:b03e` for one mouse model.
2. Edit the rules under `profiles`. Keep `*` for common rules. Use the app’s bundle ID for exceptions.
3. Save the file. In **Settings… → Configuration**, click **Reload config** before editing in the app.
4. Check the changed row in **Mouse profiles…**.

If reloading fails or ZBS Mouse detects a conflict while saving, mappings pause. Fix the file or restore your backup, then click **Reload**. If the app could not start, fix the file and reopen the app.

## Troubleshooting

| Symptom | What to check |
| --- | --- |
| No menu bar icon | Open ZBS Mouse from Spotlight and [restore the icon](#hide-or-restore-the-menu-bar-icon). |
| No button label | Check the selected mouse. Reconnect it and retry. Try a single press without modifiers. Some firmware buttons never reach macOS. |
| A label appears but the shortcut fails | Check **Enabled**, the selected modifier and the [app's permission](#permissions). If paused, click **Resume**. Try the displayed shortcut on the keyboard. If needed, [set your own](#custom-shortcuts). |
| Mouse event handler unavailable | Switch to the selected app to retry. If macOS denies access, the mouse keeps its normal behavior. |
| Horizontal scroll goes the wrong way | Click the sliders beside **Enabled** and toggle **Reverse horizontal scroll**. |
| Tabs skip or repeat | Pause other copies of ZBS Mouse. Stop any active `run` command with Ctrl+C. If the app is paused, choose **Resume**. Scroll one step sideways. If the wheel tilts, release it right away. |
| Horizontal scrolling doesn’t switch tabs | Check the app profile for **Scroll left** and **Scroll right**. Assign **Previous tab** and **Next tab** if needed. Try one step sideways. Smooth and diagonal scrolling pass through. |
| Two mice share settings | Matching vendor and product IDs share one set of profiles. |

To stop all mappings temporarily, choose **Pause mappings** in the menu bar or in **Settings…**. Find the build in **About ZBS Mouse**. **Report an issue…** opens GitHub. Include your macOS version, mouse model, target app and button test result.

## Privacy

ZBS Mouse reads device IDs and identifies the foreground app. It handles scroll and auxiliary button events for that process, including the modifier flags on those events. It sends the shortcut to the same process.

The app does not monitor keystrokes, read the clipboard, capture the screen, run a server or send analytics. The config contains device names and IDs, button names, learned controls, app IDs and mappings. Review it before sharing.

[Access checks](../crates/zbs-mouse/src/macos/access.rs) · [Device matching](../crates/zbs-mouse/src/macos/hardware.rs) · [Mouse events](../crates/zbs-mouse/src/macos/engine.rs) · [Update settings](../Resources/Info.plist)

## Updates

ZBS Mouse offers [stable releases](../updates/appcast.xml). Daily checks are off by default. To enable them, choose **Settings… → Updates → Check for updates automatically**. You still decide when to download.

1. Choose **Check for Updates…** from the menu bar or under **Settings… → Updates**.
2. If Sparkle offers a newer release, choose whether to install it or postpone the update.
3. When the download finishes, follow the prompts to restart the app.

**No update option?** If **About ZBS Mouse** shows **Local build**, in-app updates are disabled. [Install a release](#setup) or [build from a clean release tag](#development).

During a check, GitHub receives your IP address and user agent. ZBS Mouse sends no system profile, mouse events or settings. It verifies the update signature before installation.

## Uninstall

1. Turn off **Settings… → General → Open at login**.
2. Choose **Quit ZBS Mouse** from the menu bar or **Settings…**.
3. Revoke access in [System Settings](#permissions).
4. Move the app to the Trash.

Your [config file](#edit-the-config-file) stays on disk. Delete it separately only if you no longer need your profiles.

## Development

[zbs-core](../crates/zbs-core/src) validates profiles and routes mouse events. [zbs-mouse](../crates/zbs-mouse/src) provides the CLI and [Slint editor](../crates/zbs-mouse/ui) on all three platforms. The [macOS backend](../crates/zbs-mouse/src/macos) uses AppKit, IOKit and Quartz for device discovery, permissions, menu bar controls and per-process input.

Use the macOS SDK and stable Rust with Cargo. A local build needs no Apple developer account. The [setup script](../Scripts/setup-sparkle.sh) downloads the pinned Sparkle archive on first use and verifies its SHA-256 checksum.

From the repository root, run each command after the previous one succeeds.

```sh
Scripts/test.sh
Scripts/build.sh
open ".build/ZBS Mouse.app"
```

Cargo builds the executable. The script packages it with app resources and Sparkle, checks the signature and prints `Built` with the path. Open the `.app` to [test a button](#test-a-button) under the correct app identity.

For a universal build, run `rustup target add aarch64-apple-darwin x86_64-apple-darwin` once, then run `UNIVERSAL=1 Scripts/build.sh`.

For in-app updates, use a clean checkout with exactly one matching release tag on the current commit. Update builds from source archives, untagged commits or modified checkouts manually.

<details>
<summary><a name="debug-in-vs-code"></a>Debug in VS Code or Terminal</summary>

Quit the release app before testing your mouse. Debug has separate permissions, language preferences and `~/.config/zbs-mouse-debug/config.json`.

In VS Code, install rust-analyzer and LLVM LLDB DAP. Open the repository folder, select **ZBS Mouse · Debug app** under **Run and Debug**, then press F5. Alternatively, run this from the repository root.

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

[Release instructions for maintainers](../.agents/skills/zbs-mouse-release/SKILL.md#release-zbs-mouse) · [Sparkle license](Sparkle-LICENSE.txt)
