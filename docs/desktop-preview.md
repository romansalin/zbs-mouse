# ZBS Mouse for Linux and Windows

[Быстрый старт на русском](desktop-preview.ru.md) · [macOS guide](README.md)

This is a development preview. Start with a disposable browser tab and keep a second way to move the pointer. Opening settings leaves the mouse alone. Click **Save and start** after editing or **Start** for saved rules. In the CLI use `run` to activate remapping. **Stop** or closing the app releases the device or hook.

Download a preview archive for your CPU from a [release](https://github.com/romansalin/zbs-mouse/releases) that includes one, or [build it locally](#build-and-test). Linux uses `zbs-mouse-linux-{arm64,x64}.tar.gz`. Windows uses `zbs-mouse-windows-{arm64,x64}.zip`. Check the archive against the matching `.sha256` file before extracting it. Stop if the hashes differ.

| Session | Device scope | App profiles | Held modifiers |
| --- | --- | --- | --- |
| Windows | All mice together | Foreground executable, such as `firefox.exe` | Ctrl, Shift, Alt, Win |
| Linux X11 | One selected input device | Second string in `WM_CLASS`, case sensitive | Ctrl, Shift, Alt, Super |
| Linux Wayland or no display | One selected input device | Choose a profile manually | Unavailable |

Windows uses [the low-level mouse hook](https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-msllhookstruct) for middle click, buttons 4 and 5 and horizontal scroll. Raw Input reports capabilities. The hook carries no device ID. Windows uses one settings entry, `0000:0000`. [SendInput](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-sendinput) can fail for elevated apps. Test in an ordinary browser window.

Linux reads a mouse event node and forwards ordinary input through [uinput](https://docs.kernel.org/input/uinput.html). It recognizes middle click, side buttons 4–8 and horizontal scrolling when reported. Composite keyboards, touchpads and physical tablets are excluded. Devices with the same vendor and product ID share rules. Unplugging the selected device ends the session. Reconnect it, click **Refresh** and choose it again.

Linux sends shortcuts by physical US key position. On a German QWERTZ layout, for example, **Undo** can produce Ctrl+Y. Test your layout in a disposable document before assigning commands that edit or close files.

The app has no system keyboard hook. It queries modifier state at the time of a mouse action on Windows and X11. On Wayland, **release all modifiers before clicking**. For example, holding Shift can change Ctrl+W into Ctrl+Shift+W. This preview cannot tell which Wayland app is active. A manual rule applies to any foreground window, including settings.

## How it works

[zbs-core](../crates/zbs-core/src) validates profiles, resolves inherited shortcuts and decides which events to pass through or consume. [zbs-mouse](../crates/zbs-mouse/src) contains the CLI, the shared [Slint editor](../crates/zbs-mouse/ui) and each platform’s input code.

On [Linux](../crates/zbs-mouse/src/linux) and [Windows](../crates/zbs-mouse/src/windows), **Start** runs a worker with a copy of the current rules. **Stop** releases the mouse or hook. [macOS](../crates/zbs-mouse/src/macos) saves edits immediately and applies rules to an authorized foreground process.

## Try a mapping

1. Use the binary for your OS and CPU. For Linux, check [device access](#linux-device-access) first.
2. Launch `zbs-mouse` or `zbs-mouse.exe` without arguments.
3. Choose your mouse. On Windows, the list shows **All Windows mice**.
4. Under **All apps**, set **Middle click** to **New tab**.
5. Click **Save and start** and wait for **Active · Stop to edit mappings**.
6. Focus a browser and click the wheel. One new tab should open.
7. Click **Stop** before editing the rules. To keep edits without activating them, click **Save**.

To add an app profile, click **Add app**, enter its name and click **Apply**. On X11 run `xprop WM_CLASS` and click the target window. Use the second quoted value. On X11 and Windows, **Always use this profile** pins the selection across applications. Wayland always uses the profile you select.

With app profiles on X11, the worker checks the active window or falls back to the X11 input focus if the window manager omits `_NET_ACTIVE_WINDOW`. If it cannot identify the application, the original mouse event passes through. A pinned profile and a setup with only **All apps** work without identifying the app.

**Use all apps setting** inherits the common rule. **System default** keeps the original event even if there is a common rule. **Disable button** consumes the event. For **Custom shortcut…**, select a key and modifiers. Give it a name to reuse it in the same profile. On Windows and X11, a shortcut must include the modifier you hold. Two or more held modifiers pass through.

## Updates

In builds made with `RELEASE_TAG`, open **Settings… → Updates** and click **Check for Updates…**. The app uses the system `curl` to fetch the [signed feed](../updates/appcast.xml) from GitHub. **Open release** opens the newer stable version’s page. Download and verify the archive, stop the app and replace the old files yourself. No installer runs in the background.

Automatic checks are off by default. When enabled, the app checks at most once a day while it is open. GitHub receives the request and IP address. The app sends no profiles or input data. Language and update preferences are stored next to the config in `config.json.preferences.json` for the default filename.

## Linux device access

The preview needs read access to one mouse event node. Remapping also needs read/write access to `/dev/uinput`. A process with uinput access can inject system-wide input. Run the app as an ordinary user. Avoid granting access to all of `/dev/input` or the whole `input` group.

In a disposable VM, you can grant temporary access using `setfacl`. First identify the mouse under `/dev/input/by-id` or in `/proc/bus/input/devices`. Replace the example path below. Check `getfacl` first. If you already have a named ACL entry, preserve it instead of replacing it.

```sh
mouse=/dev/input/event4
cat "/sys/class/input/${mouse##*/}/device/name"
sudo modprobe uinput
getfacl "$mouse" /dev/uinput
```

After confirming the node belongs to the mouse, run these commands in the same terminal.

```sh
sudo setfacl -m "u:$(id -un):r" "$mouse"
sudo setfacl -m "u:$(id -un):rw" /dev/uinput
```

Click **Refresh**. When finished, close ZBS Mouse. If the mouse is still on the same node, remove the entries you added.

```sh
sudo setfacl -x "u:$(id -un)" "$mouse"
sudo setfacl -x "u:$(id -un)" /dev/uinput
```

## Configuration and CLI

Linux uses `$XDG_CONFIG_HOME/zbs-mouse/config.json`, normally `~/.config/zbs-mouse/config.json`. Windows uses `%APPDATA%\zbs-mouse\config.json`. To test separately, launch `zbs-mouse ui --config preview.json` in a writable directory.

Close the app before copying or editing the config. Keep a backup and restore it with the app closed. The editor checks for external changes before replacing a file. If it reports a conflict, preserve both versions and reopen the latest file. A `.lock` file next to the config coordinates concurrent writers.

The [version 1 example](config.example.json) uses the shared profile format. A macOS bundle ID will not match a Windows executable. `option` means Alt and `command` means Win or Super. The saved key `Delete` represents the Mac Backspace position. Choose `Backspace` in the editor. Unsupported actions pass through.

From the repository root after a native release build, run these commands on Linux. Substitute the path from `list`. Use a new file for `init`.

```sh
app=./target/release/zbs-mouse
"$app" list
mouse=/dev/input/event4
"$app" probe --device "$mouse" --seconds 10
"$app" init --device "$mouse" --config .build/preview-test.json
"$app" check --config .build/preview-test.json
"$app" run --device "$mouse" --config .build/preview-test.json --seconds 15
```

On Windows, run the equivalent commands in PowerShell.

```powershell
$app = ".\target\release\zbs-mouse.exe"
& $app list
& $app probe --seconds 10
& $app init --config .build\preview-test.json
& $app check --config .build\preview-test.json
& $app run --config .build\preview-test.json --seconds 15
```

`probe` reports button and wheel events without suppressing them. On Windows it can skip output if the terminal cannot keep up. `init` adds a middle-click rule and refuses to replace an existing profile. Keep the same device and config options when switching to `run`. Add `--profile NAME` to pin an existing profile. Without a time limit, use Ctrl+C to stop.

## Build and test

Run commands from the repository root. Use current stable Rust with Cargo, rustfmt and Clippy. Windows native builds use the MSVC toolchain with C++ build tools. On Debian or Ubuntu, install `build-essential`, `pkg-config` and `libfontconfig1-dev`. The graphical build expects desktop libraries including Fontconfig, xkbcommon and X11 or Wayland.

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo test --locked --workspace --no-default-features
cargo build --locked --release -p zbs-mouse
```

The executable is in `target/release`. Add `--no-default-features` to build only the CLI. For the [macOS app](README.md#development), use `Scripts/build.sh` to package the executable with its resources, identity and updater.

In VS Code, install CodeLLDB for **ZBS Mouse · Debug settings with test profiles** and **ZBS Mouse · Debug Rust config check**. They use `.build/desktop-debug.json` and `docs/config.example.json` respectively. The packaged macOS debug app uses LLVM LLDB DAP.

Run `cargo run --locked -p zbs-mouse -- --snapshots .build/ui-smoke` for a headless editor check. It renders a test profile at 1× and 2×, exercises the action editor and verifies the saved shortcut in a temporary directory. It never starts an input session.

### Cross-build from a Mac

Install Rust through rustup. For Linux targets, install Python 3 with pip and pkg-config. With Homebrew the pkg-config formula is `pkgconf`. The setup script adds rustup targets and prepares tools in `.build/cross`. It uses LLVM-MinGW for Windows and cargo-zigbuild, Zig and Debian Fontconfig for Linux.

Run the setup commands once per checkout. Repeat after removing `.build/cross`.

```sh
bash Scripts/setup-desktop-cross.sh linux
bash Scripts/setup-desktop-cross.sh windows
bash Scripts/build-desktop.sh linux
bash Scripts/build-desktop.sh windows
(cd .build/preview && shasum -a 256 -c ./*.sha256)
```

The VS Code task **ZBS Mouse: Cross-build all from Mac** runs both builds. In `.build/preview`, expect unsigned ARM64 and x64 binaries for both platforms. Linux binaries target glibc. Use a native build on Alpine.

### Verify Linux input

Use a disposable Linux VM with Python 3, python-evdev and uinput. Run without other remappers. The test creates virtual input devices and needs access to their new event nodes. For `--x11`, use a private display with a window manager, Xvfb, xdotool and xterm. The test changes focus and holds Shift on that display.

```sh
python3 Tests/Scripts/linux-input.py "$PWD/target/release/zbs-mouse" --x11
```

Each check prints `PASS`. The manual-profile check simulates session variables. To test a Wayland compositor, also launch the GUI under Wayland and try a pinned profile.

In UTM, look for **QEMU USB Tablet** in ordinary pointer mode and **QEMU USB Mouse** in captured mode. Select the matching device. The tablet can carry an absolute pointer and middle click. The captured mouse also reports buttons 4 and 5. Neither virtual device reported horizontal scrolling in our test. These results describe UTM's virtual devices. Direct Bluetooth and USB connections need separate hardware tests.
