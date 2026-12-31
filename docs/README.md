# ZBS Mouse guide

[Home](../README.md) · English · [Русский](README.ru.md) · [简体中文](README.zh-CN.md)

[Install](#setup) · [Test a button](#test-a-button) · [Set up Safari](#open-a-tab-in-safari) · [Grant access](#permissions) · [Fix a problem](#troubleshooting)

[Profiles](#rules) · [Actions](actions.md) · [Edit JSON](#edit-the-config-file) · [Privacy](#privacy) · [Updates](#updates) · [Uninstall](#uninstall) · [Build from source](#development)

## Setup

Use macOS 14 or later on Apple silicon or Intel. The builds on GitHub use an ad-hoc signature and lack Apple notarization. If Gatekeeper blocks the download, [build from reviewed source](#development).

1. From one [GitHub release](https://github.com/romansalin/zbs-mouse/releases), download `zbs-mouse-universal.zip` and `SHA256SUMS` into the same folder.
2. In Terminal, run this command in that folder.

   ```sh
   shasum -a 256 -c SHA256SUMS
   ```

3. Look for `zbs-mouse-universal.zip: OK`. If the check fails, stop and download both files again.

   The checksum detects a damaged or mismatched download. It cannot verify who published the app.

4. Extract the ZIP and move `ZBS Mouse.app` to a permanent location such as `~/Applications`.
5. Open the app. Look for the mouse icon in the menu bar.

### Test a button

You can check compatibility before giving ZBS Mouse control of other apps. Quit other mouse remappers for this test.

1. Click the mouse icon in the menu bar and choose **Mouse profiles…**.
2. Select your mouse from the menu at the top of the window.
3. With the pointer inside the window, click the wheel, press a side button or scroll horizontally.

The name under the mouse should change to **Middle click**, **Button 4**, **Button 5**, **Scroll left** or **Scroll right**. If a control was missing, ZBS Mouse remembers it for this model. Assign its action manually.

[No label under the mouse?](#troubleshooting)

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

[All controls, actions and shortcuts](actions.md)

### Add or remove a profile

When ZBS Mouse first detects a model, it creates profiles for installed copies of Safari, Google Chrome and iTerm2. If horizontal scrolling is available when it creates one of these profiles, scrolling left and right switches tabs.

- To add an app later, click **Add app** and select its `.app` file. Other apps start with the common rules.
- **Removing a profile deletes its custom rules.** Select the profile, click **−**, then **Remove**. Common rules apply immediately. Adding the app again restores any applicable preset.

## Edit the config file

Changes in the app save immediately. To change the language or login behavior, open **Settings…** from the sidebar gear or press `⌘,` in the profile window.

1. Choose **Settings… → Show config** to reveal `~/.config/zbs-mouse/config.json`.
2. Back up the file. Avoid changing mappings in the app while editing it.
3. Use the [tested example](config.example.json) as a reference. Keep the device ID from your own file.
4. Save the file, then choose **Settings… → Reload**.
5. Check the changed row in the profile window.

Each device key contains two lowercase hexadecimal IDs, such as `046d:b03e` (vendor and product). The name is a label. Keep the required `*` profile for common rules. Use the app's bundle ID for exceptions. See the [JSON keys and actions](actions.md).

Writes are atomic and preserve a symlink at `config.json`. If the file changed on disk, reload it before editing in the app. Invalid data or unknown fields pause remapping. Correct the file or restore the backup, then click **Reload config**.

## Troubleshooting

| Symptom | What to check |
| --- | --- |
| No button label | Check the selected mouse. Reconnect it and retry. Try a single press without modifiers. Some firmware buttons never reach macOS. |
| A label appears but the shortcut fails | Check **Enabled**, the selected modifier and the [app's permission](#permissions). If paused, click **Resume**. Try the displayed shortcut on the keyboard. If needed, [set your own](#custom-shortcuts). |
| Mouse event handler unavailable | Switch to the selected app to retry. If macOS denies access, the mouse keeps its normal behavior. |
| Horizontal scroll goes the wrong way | Open the menu next to the mouse name and toggle **Reverse horizontal scroll**. |
| Tabs skip or repeat | Run only one copy of ZBS Mouse. Same-direction repeats less than 160 ms apart are grouped. Holding the wheel can trigger another group. |
| Two mice share settings | Matching vendor and product IDs share one set of profiles. |

ZBS Mouse identifies the sender through undocumented Quartz field 87. Unknown senders, continuous or diagonal scrolling and gestures with scroll phases pass through unchanged.

To stop all mappings temporarily, choose **Pause mappings** in the menu bar. To report a problem, use **About ZBS Mouse** to find the version and build. **Report an issue…** opens GitHub. Include your macOS version, mouse model, target app and button test result.

## Privacy

ZBS Mouse reads device IDs and identifies the foreground app. It handles scroll and auxiliary button events for that process, including the modifier flags on those events. It sends the shortcut to the same process.

The app does not monitor keystrokes, read the clipboard, capture the screen, run a server or send analytics. The config contains device names and IDs, learned controls, app IDs and mappings. Review it before sharing. The language preference lives in UserDefaults.

[Access checks](../Sources/ZBSMouse/Access.swift) · [Device matching](../Sources/ZBSMouse/Hardware.swift) · [Mouse events](../Sources/ZBSMouse/MouseEngine.swift) · [Update settings](../Resources/Info.plist)

## Updates

Choose **Check for Updates…** in the menu bar. To check daily, enable **Settings… → Updates → Check for updates automatically**. It is off by default. You can postpone each update. Download and installation require your approval. Installation restarts ZBS Mouse.

Only stable versions added to the [signed feed](../updates/appcast.xml) appear here. If **About ZBS Mouse** says **Local build**, update from source or [install a release manually](#setup). This also applies to Debug, Test and older builds without Sparkle.

Checks contact GitHub, which receives your IP address and user agent. System profiling is off. Requests exclude mouse events and profiles. [Sparkle](https://sparkle-project.org/documentation/customization/) checks the feed signature and bundle ID, then verifies the archive signature before extraction. Apple notarization is separate.

## Uninstall

1. Turn off **Settings… → Open at login**.
2. Choose **Quit ZBS Mouse** from the menu bar.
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

For in-app updates, build from a clean checkout of a release tag. A build from an untagged commit, a modified checkout or a source archive stays local. This keeps a public release from replacing your changes.

### Debug in VS Code

Install the Swift and LLVM LLDB DAP extensions. Open the repository folder, select **ZBS Mouse · Debug app** under **Run and Debug**, then press F5. Alternatively, run this from the repository root.

```sh
Scripts/build.sh debug && open ".build/ZBS Mouse Debug.app"
```

Debug has separate permissions, language preferences and `~/.config/zbs-mouse-debug/config.json`. Quit the release app before testing hardware. To [grant access](#permissions) to this copy, press ⇧⌘G in the file picker and enter the full path to the hidden `.build` folder.

### Check debug permissions

With the debug bundle built and Safari running, run this from the repository root.

```sh
Scripts/check-access.sh com.apple.Safari
```

The script uses Launch Services to check the debug app's identity without requesting permission or sending input. Running the executable directly can report Terminal's permissions instead.

- `Target access: true` means the app can control Safari.
- `Event posting` is a general check. A `false` result can coexist with per-app access.
- `Mouse tap: enabled` means macOS allowed a mouse filter for the running process. Verify delivery separately with the [Safari test](#open-a-tab-in-safari).

### Universal build size

![Local universal build showing sizes of the icon, executable, Sparkle and other resources](footprint.svg)

The chart sums file sizes in decimal units. Regenerating it overwrites `docs/footprint.svg`. To update the chart, run `UNIVERSAL=1 Scripts/build.sh` and then [`Scripts/footprint.sh`](../Scripts/footprint.sh) from the repository root.

[CI and publishing updates](publishing.md) · [Sparkle license](Sparkle-LICENSE.txt)
