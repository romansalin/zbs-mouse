# ZBS Mouse user guide

[Home](../README.md) · English · [Русский](README.ru.md) · [简体中文](README.zh-CN.md)

[macOS](#macos) · [Windows](#windows) · [Linux](#linux) · [Try a mapping](#try-a-mapping)

[Test a button](#test-a-button) · [Set up Safari](#open-a-tab-in-safari) · [Grant access](#permissions) · [Troubleshooting](#troubleshooting)

[Profiles](#add-or-remove-a-profile) · [Rules](#rules) · [Rename a button](#rename-a-button) · [Custom shortcuts](#custom-shortcuts) · [Action reference](actions.md)

[Language and login](#language-and-login) · [Menu bar icon](#hide-or-restore-the-menu-bar-icon) · [Back up or edit settings](#edit-the-config-file)

[Privacy](#privacy) · [Updates](#updates) · [Uninstall](#uninstall) · [Build from source](#development)

## Setup

Choose [macOS](#macos), [Windows](#windows) or [Linux](#linux). Download the package for your processor and its checksum from the [same release](https://github.com/romansalin/zbs-mouse/releases). If the package is missing, [build from source](#development).

On Windows and Linux, use `arm64` for a 64-bit ARM processor or `x64` for a 64-bit Intel or AMD processor. The examples use x64. Replace it in both filenames for ARM64. Stop if a checksum differs.

### Windows

1. Download `zbs-mouse-windows-x64.zip` and `zbs-mouse-windows-x64.zip.sha256`.
2. Open PowerShell in the download folder. Run these commands. Continue only if the result is `True`.

```powershell
$actual = (Get-FileHash .\zbs-mouse-windows-x64.zip -Algorithm SHA256).Hash
$expected = (Get-Content .\zbs-mouse-windows-x64.zip.sha256 -Raw).Trim().Split(' ')[0]
$actual -match '^[0-9a-f]{64}$' -and $actual -eq $expected
```

3. Extract the ZIP. Run `zbs-mouse.exe` as your usual user. Leave the window open while using [your mappings](#try-a-mapping).

### Linux

1. Download `zbs-mouse-linux-x64.tar.gz` and `zbs-mouse-linux-x64.tar.gz.sha256`.
2. In the download folder, verify the checksum. If it matches, extract the archive into a new folder and run the app.

```sh
sha256sum -c zbs-mouse-linux-x64.tar.gz.sha256 &&
    mkdir zbs-mouse-app &&
    tar -xzf zbs-mouse-linux-x64.tar.gz -C zbs-mouse-app &&
    ./zbs-mouse-app/zbs-mouse
```

The download requires glibc 2.39 or later. For older versions or a different C library, [build locally](development.md#build-and-test). Check [mouse access](#linux-device-access) before you start remapping. Follow [the mapping steps](#try-a-mapping).

If Chinese characters are missing, install a system font such as Noto Sans CJK and reopen the app.

### macOS

ZBS Mouse runs on macOS 14 or later on Apple silicon and Intel Macs. GitHub releases use an ad-hoc signature and lack Apple notarization. If Gatekeeper blocks the app, you can [review the source and build it yourself](#development).

[Open at login](#language-and-login) is on by default for new installations. Upgrades keep your existing preference.

#### Install from a disk image

1. Download `zbs-mouse-universal.dmg` and `zbs-mouse-universal.dmg.sha256` from the [same release](https://github.com/romansalin/zbs-mouse/releases). If the release only has a ZIP, use the steps below.
2. In Terminal, open the folder containing both files and run `shasum -a 256 -c zbs-mouse-universal.dmg.sha256`.
3. Continue only if you see `zbs-mouse-universal.dmg: OK`. Otherwise, download both files again.
4. Open the DMG and drag **ZBS Mouse** onto **Applications** in Finder.
5. Eject the disk image and open ZBS Mouse from Applications.

#### Install from a ZIP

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

## Try a mapping

**Windows and Linux**

1. Open the settings window. On Linux, select the device. On Windows, **All Windows mice** applies to every mouse.
2. In **All apps**, set **Middle click** to **New tab**.
3. Click **Save and start**. For saved rules, click **Start**. Wait for **Active · Stop to edit mappings**.
4. In a browser, click the wheel on a blank part of a page. One tab should open.
5. Click **Stop** to edit the rules. **Save** stores your changes without activating them. Closing ZBS Mouse stops remapping.

Windows recognizes middle click, buttons 4 and 5 and discrete horizontal scrolling when reported. Linux also recognizes buttons 6–8. The [`probe` command](development.md#configuration-and-cli) helps identify each button.

**On Wayland, release all modifiers before clicking.** The selected profile applies to every window, including settings. Holding Shift can turn Ctrl+W into Ctrl+Shift+W.

Linux sends shortcuts by physical US key position. On a German QWERTZ layout, for example, **Undo** can send Ctrl+Y. Test the shortcut in a disposable document.

## Test a button

**macOS**

You can test the mouse without granting access to other apps. Quit other mouse remappers before you start.

1. Click the mouse icon in the menu bar and choose **Mouse profiles…**. If the icon is hidden, open ZBS Mouse from Spotlight.
2. Select your mouse at the top of the profiles window.
3. Move the pointer over that window. Press the wheel or an extra button, or scroll one step sideways.

The matching row lights up and the control name appears below the mouse name. This confirms ZBS Mouse detected the input. To check that an app receives a shortcut, [try it in Safari](#open-a-tab-in-safari).

ZBS Mouse shows [buttons 3–32](https://developer.apple.com/documentation/coregraphics/cgmousebutton) and discrete horizontal scrolling when the device reports them. It remembers additional controls detected in this window for the same mouse model. Some receivers report buttons the mouse lacks.

[If the button does not appear, check the device and the input.](#troubleshooting)

## Rename a button

On Windows and Linux, click **Stop** before editing. Click **Save** after renaming or resetting the button. On macOS the change saves immediately.

1. Click the pencil beside the button.
2. Enter a **Button name**.
3. Click **Apply**.

Every profile for the same mouse shows the new name and the original label. On Windows the name applies to all mice.

To restore the original name, click the pencil and choose **Reset name**. The mappings stay the same.

## Open a tab in Safari

1. Select **Safari** in the sidebar. If it's missing, click **Add app** and select Safari.
2. In the **Middle click** row, choose **Tabs → New tab**. You can use another detected button instead.
3. If the profile asks for permission, [allow access to Safari](#permissions).
4. Switch to Safari and press the button once over an empty part of a page.

One new tab should open. To [follow the common rule](#rules) again, select **Use all apps setting**. To keep the original click even if a common rule exists, select **System default**.

## Permissions

### Windows access

Run ZBS Mouse as a regular user. [Windows](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-sendinput) can block shortcuts sent to an elevated app. Try an ordinary browser window first.

### Linux device access

Use your normal account. ZBS Mouse needs read access to the selected mouse under `/dev/input` and read/write access to `/dev/uinput` for remapping. Access to uinput allows system-wide input injection. Avoid granting access to all input devices.

[Check access to one mouse](development.md#linux-device-access), then click **Refresh**. The app excludes physical tablets, touchpads and input nodes that combine a keyboard and mouse. If you unplug the mouse, the session ends. Reconnect it, refresh the list and select it again.

### Access on macOS

In **Mouse profiles…**, select the app and assign an action. The **All apps** profile sets common rules and cannot request access. You can [test a button](#test-a-button) without giving ZBS Mouse control of other apps.

#### macOS 27.3 or later

For actions inside apps, grant access only to the apps you use. If you set **New tab** in **All apps** and allow only Safari, the button opens a tab only in Safari. The profile name does not grant permissions.

1. If you see **Request access**, click it.
2. In the macOS dialog, click **Choose Apps**. Select only the apps you want ZBS Mouse to control.

**If no dialog appears**, check access manually. Choosing **Bypass System Protections** gives the app control of the entire Mac. To limit access, use **Choose Apps**.

1. In the profile’s permissions notice, click **Show in Finder** to locate the running copy of ZBS Mouse.
2. Open **System Settings… → Privacy & Security → System & App Protection Override**.
3. If ZBS Mouse is missing, click **+**, add that copy and select **Choose Apps**. Select the apps you want to control.
4. To change the selection later, click the information button (ⓘ) next to ZBS Mouse, edit the list and click **Done**.

If you previously granted control of the entire Mac, remove the entry with **−** and add it again with **+**. Choose specific apps when prompted. [Compare the permission options in Apple’s guide](https://support.apple.com/en-us/149699).

#### Earlier versions of macOS

Open **System Settings → Privacy & Security → Accessibility**. Only enable ZBS Mouse if you accept system-wide access.

#### Switch desktops on macOS

macOS handles ⌃← and ⌃→ through Mission Control. ZBS Mouse needs permission to control the whole Mac to send these two shortcuts, even from an app profile. Allowing Finder alone is insufficient. With access limited to selected apps, buttons assigned these shortcuts keep their original behavior. Other mappings in those apps still work.

1. With two or more [desktops](https://support.apple.com/guide/mac-help/work-in-multiple-spaces-mh14112/mac), check that Control + Left Arrow and Control + Right Arrow work on your keyboard.
2. If you want to grant this broader permission on macOS 27.3 or later, open **System Settings → Privacy & Security → System & App Protection Override**. Add the running copy of ZBS Mouse with **+** and choose **Bypass System Protections**. If it already has a limited entry, remove that entry with **−** before adding it again. You can [switch back to selected apps](#macos-273-or-later) at any time.
3. Select **All apps**. Use the main row of each side button to switch desktops with a click alone.
4. Choose [**Custom shortcut…**](#custom-shortcuts) for each side button. Set one to ⌃← and the other to ⌃→.
5. Click the desktop and try both buttons. Each press should move one desktop in the selected direction when one is available.

App rules still take priority. If the Safari profile assigns **Go back** and **Go forward** to those buttons, they navigate pages in Safari. Choose **Use all apps setting** for each button to switch desktops there too.

#### Check the result

Switch to the target app and try the button. If you granted access only to Safari, a warning in another profile is expected. If the warning persists in an app you allowed, quit and reopen the same copy of ZBS Mouse. Moving, rebuilding or updating the app may require fresh permission.

## Rules

**All apps** supplies the default action. Each app profile overrides only the same button and modifier. On macOS, the common rule applies to apps you allow. On Windows all mice share a set of profiles. On macOS and Linux, matching vendor and product IDs share settings.

A label like **Inherit · Copy** means the action comes from **All apps**. If the row shows **System default**, open the menu. The checkmark shows whether the button follows the common rule or always keeps its original behavior.

### Find an action

Search by name, group or keyboard shortcut. You can also use English names in any interface language. For example, **Restore tab** finds **Reopen closed tab**. Type `cmd+t` on macOS or `ctrl+t` on Windows and Linux to find **New tab**. If you find no match in the main row, click **Create custom shortcut…**. If you typed a shortcut, check the keys in the editor. Otherwise, the text becomes an editable name. Choose a key before applying.

For a browser, try **Zoom in**, **Zoom out** and **Reset zoom**. The keyboard layout and the active app determine how the shortcut works. If a shortcut has a different effect, [set your own](#custom-shortcuts).

Repeated horizontal scroll steps in the same direction trigger the action once. Pause for at least 160 ms before the next step.

### Give one button a second action

This option is available on macOS, Windows and X11. On Windows and X11, click **Stop** before editing an active profile.

The main row runs when you press the mouse button by itself. ZBS Mouse sends the entire shortcut shown beside the action. You don't have to hold any of its keys.

1. Assign **New tab** to **Middle click** in a browser profile.
2. Open the same menu and click **Add action while holding a key…**.
3. Select **Shift** and choose **Reopen closed tab**. On Windows and X11, click **Save and start**.

Middle click opens a new tab. Hold Shift and click the wheel to reopen a closed tab. To change the second action, click its row under **Middle click**. The **Mouse input** and **Sends** fields in the shortcut editor show what you press and what ZBS Mouse sends.

Each button can have one extra action per key. The menu offers only unused keys. On macOS, Windows and X11, holding two or more modifiers leaves the click unchanged. On Windows and X11, the held key stays down. For example, holding Shift while sending Ctrl+T would produce Ctrl+Shift+T. ZBS Mouse shows compatible presets and explains conflicts in search results. On Wayland, saved combinations stay visible, but only the main action runs. Release all modifiers first.

Choose **Remove extra action** to delete a combination with no common rule. In an app profile, **Use all apps setting** restores the common rule for that combination. **System default** overrides it with the original click. The main row stays unchanged.

### Copy with Option + middle click except in iTerm2

1. On macOS, open the **Middle click** menu in **All apps** and choose **Add action while holding a key…**.
2. Choose **Option**, then **Edit → Copy**.
3. Select **iTerm2** in the sidebar. Its name may appear as **iTerm**.
4. For the same combination, choose **System default**.

Select text in an allowed app and try Option + middle click. Paste to check the result. In iTerm2, the same click keeps its original behavior.

| To change one combination in an app | Choose |
| --- | --- |
| Follow the rule in **All apps** again | **Use all apps setting** |
| Keep the original mouse behavior even if a common rule exists | **System default** |
| Ignore that input entirely | **Disable button** |

### Custom shortcuts

1. Select your mouse and profile. Choose the main row to run the action with the mouse alone.
2. Open the button menu and choose **Custom shortcut…**.
3. Select a key and modifiers. To open the VS Code Command Palette, choose ⇧⌘P on macOS or Ctrl+Shift+P on Windows and Linux.
4. To reuse it, enter an **Action name (optional)**.
5. Click **Apply**. On Windows and Linux, click **Save and start**. Test the button in the target app.

To reuse a shortcut, open another button’s action list and choose it under **My actions**. Use the pencil beside its name to update every assignment in that profile. Deleting the name keeps the shortcuts on the buttons. Removing the profile deletes its saved actions and mappings.

[All controls, actions and shortcuts](actions.md)

### Add or remove a profile

On Windows and Linux, click **Add app**, enter a name and click **Apply**.

| System | Profile name | How the profile is selected |
| --- | --- | --- |
| Windows | Executable name, such as `firefox.exe` | Foreground app, case insensitive |
| Linux with X11 | Run `xprop WM_CLASS`, click the target window and copy the second quoted string exactly | Active window or X11 input focus |
| Linux with Wayland | Any name, such as `Editor` | Choose manually before clicking **Start** |

On Windows and X11, **Always use this profile** pins your selection across windows. If X11 cannot identify the app while matching app profiles, the click passes through. A pinned profile or a setup with only **All apps** works without identifying the app.

To remove an app profile, select it, click **−**, then **Remove**. This deletes its mappings and named actions. Save the changes.

**macOS**

When ZBS Mouse first detects a model, it creates profiles for installed copies of Safari, Google Chrome and iTerm2. If horizontal scrolling is available when it creates one of these profiles, scrolling left and right switches tabs.

- To add an app later, click **Add app** and select its `.app` file. Other apps start with the common rules.
- **Removing a profile deletes its custom rules.** Select the profile, click **−**, then **Remove**. Common rules apply immediately. Adding the app again restores any applicable preset.

## Language and login

On Windows and Linux, use **Settings… → General → Language**. On macOS you can also manage login and the menu bar icon.

**macOS**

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

Open **Settings… → Configuration** to see the exact path. On macOS, changes save immediately. On Windows and Linux, stop remapping and save your changes before making a backup.

| System | Default file | How to find it |
| --- | --- | --- |
| macOS | `~/.config/zbs-mouse/config.json` | **Show in Finder** |
| Windows | `%APPDATA%\zbs-mouse\config.json` | **Show config** |
| Linux | `$XDG_CONFIG_HOME/zbs-mouse/config.json`, normally `~/.config/zbs-mouse/config.json` | **Show config** |

Copy `config.json` to a backup folder. To restore your profiles, quit ZBS Mouse, replace the file with the backup and reopen the app. Windows and Linux store language and update preferences separately in `config.json.preferences.json`.

Before opening an older version, restore a compatible backup. Version 0.3.0 cannot read profiles that use the zoom presets. Version 0.2.1 cannot read saved extra buttons or custom button names. Version 0.1.0 cannot read named actions.

### Edit JSON manually

On Windows and Linux, stop remapping and save pending changes first. Avoid changing mappings in the app while you edit the file.

1. Keep the [mouse ID and profile keys](actions.md#json) from your own file. The [example](config.example.json) uses `046d:b03e` for one mouse model.
2. Keep `*` under `profiles` for common rules. Use [the identifier for your system](actions.md#json) for app-specific rules.
3. Save the file. In **Settings… → Configuration**, click **Reload config** before editing in the app.
4. Check the changed row in the profiles window.

If the editor detects a changed file, it refuses to overwrite it. Keep a copy of both versions before reloading. On macOS, a save or reload error pauses mappings. Fix the file or restore your backup. Reload the configuration, or reopen the app if startup failed.

## Troubleshooting

| Windows and Linux | What to check |
| --- | --- |
| No mouse appears on Linux | Check [access](#linux-device-access) and click **Refresh**. Reconnect the device if necessary. |
| No effect in a Windows app | Test in a window without administrator privileges. Check the executable name and the **Always use this profile** setting. |
| Wrong profile on Linux | Check the second value of `WM_CLASS` in X11. On Wayland, stop remapping, select the profile and start again. |
| Can't edit a mapping | Click **Stop** and wait until the session ends. |
| No horizontal scroll | Check [which events reach the system](development.md#configuration-and-cli). A virtual mouse may omit this axis. |

**macOS**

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

**macOS**

ZBS Mouse reads device IDs and identifies the foreground app. It handles scroll and auxiliary button events for that process, including the modifier flags on those events. It sends app shortcuts to that process. Only [⌃← and ⌃→](#switch-desktops-on-macos) go to macOS itself, and only with permission to send system events.

**Windows**

While remapping, a [low-level mouse hook](https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-msllhookstruct) handles mouse events across the desktop. The hook does not identify the source mouse. Raw Input reports device capabilities. ZBS Mouse checks the active executable when matching app profiles.

**Linux**

ZBS Mouse reads the selected device through evdev and forwards ordinary input through [uinput](https://docs.kernel.org/input/uinput.html). X11 can identify an app by window class. On Wayland, you select the profile yourself.

On Windows and X11 the app checks held modifiers when handling mouse actions. It does not install a global keyboard hook.

The app does not monitor keystrokes, read the clipboard, capture the screen, run a server or send analytics. The config contains device names and IDs, button names, learned controls, app IDs and mappings. Review it before sharing.

[Access checks](../crates/zbs-mouse/src/macos/access.rs) · [Device matching](../crates/zbs-mouse/src/macos/hardware.rs) · [Mouse events](../crates/zbs-mouse/src/macos/engine.rs) · [Update settings](../Resources/Info.plist) · [Windows](../crates/zbs-mouse/src/windows) · [Linux](../crates/zbs-mouse/src/linux)

## Updates

ZBS Mouse offers [stable releases](../updates/appcast.xml). Daily checks are off by default. To enable them, choose **Settings… → Updates → Check for updates automatically**. You still decide when to download.

**Windows and Linux**

In packages from GitHub Releases, choose **Settings… → Updates → Check for Updates…**. The system `curl` downloads the signed feed. If a newer stable version is available, click **Open release**. Download and verify the archive for your system. Quit ZBS Mouse and replace the application files. Your profiles stay in the configuration folder.

Automatic checks run at most once a day while the app is open. Builds made without `RELEASE_TAG` have no update check.

**macOS**

1. Choose **Check for Updates…** from the menu bar or under **Settings… → Updates**.
2. If Sparkle offers a newer release, choose whether to install it or postpone the update.
3. When the download finishes, follow the prompts to restart the app.

**No update option?** If **About ZBS Mouse** shows **Local build**, in-app updates are disabled. [Install a release](#setup) or [build from a clean release tag](#development).

Checks send GitHub the IP address and user agent. ZBS Mouse sends no system profile, mouse events or settings. Windows and Linux verify the feed signature. On macOS, Sparkle verifies the update before installation.

## Uninstall

**Windows and Linux**

Stop remapping, close the window and remove the extracted files. On Linux, revoke any [temporary access](development.md#linux-device-access) you granted.

**macOS**

1. Turn off **Settings… → General → Open at login**.
2. Choose **Quit ZBS Mouse** from the menu bar or **Settings…**.
3. Revoke access in [System Settings](#permissions).
4. Move the app to the Trash.

Your [config file](#edit-the-config-file) stays on disk. Delete it separately only if you no longer need your profiles.

## Development

[zbs-core](../crates/zbs-core/src) validates profiles and routes mouse events. [zbs-mouse](../crates/zbs-mouse/src) provides the CLI and [Slint editor](../crates/zbs-mouse/ui) on all three platforms. The [macOS backend](../crates/zbs-mouse/src/macos) uses AppKit, IOKit and Quartz for device discovery, permissions, menu bar controls and per-process input.

[Build, debug and test](development.md) on Windows and Linux, [cross-build on a Mac](development.md#cross-build-from-a-mac) or [use the CLI](development.md#configuration-and-cli).

### Build the macOS app

Use the macOS SDK and stable Rust with Cargo. A local build needs no Apple developer account. The [setup script](../Scripts/setup-sparkle.sh) downloads the pinned Sparkle archive on first use and verifies its SHA-256 checksum.

From the repository root, run each command after the previous one succeeds.

```sh
Scripts/test.sh
Scripts/build.sh
open ".build/ZBS Mouse.app"
```

Cargo builds the executable. The script packages it with app resources and Sparkle, checks the signature and prints `Built` with the path. Open the `.app` to [test a button](#test-a-button) under the correct app identity.

**Install the app you just built.** Opening `.build/ZBS Mouse.app` starts the app. To install it, quit ZBS Mouse, run `open -R ".build/ZBS Mouse.app"` and drag the selected app to Applications. If you replace an existing copy, open the new one from Applications and [check access](#permissions).

**Create a DMG for Apple silicon and Intel.** You need Python 3.11 or later. Quit the copy running from `.build` before rebuilding. Install both Rust targets once. The second command replaces the app and disk image in `.build` and opens the DMG.

```sh
rustup target add aarch64-apple-darwin x86_64-apple-darwin
UNIVERSAL=1 Scripts/build.sh && Scripts/dmg.sh && open .build/zbs-mouse-universal.dmg
```

Drag ZBS Mouse onto the Applications shortcut in the disk image. Eject the image before launching the installed app.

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
