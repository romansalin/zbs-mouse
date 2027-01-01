# Build and test ZBS Mouse

[User guide](README.md) · [All actions](actions.md) · [Release procedure](../.agents/skills/zbs-mouse-release/SKILL.md)

The workspace has two crates. [zbs-core](../crates/zbs-core/src) validates and saves profiles, resolves inherited rules and decides whether to forward a mouse event, suppress it or send a shortcut. [zbs-mouse](../crates/zbs-mouse/src) contains the CLI, the [Slint editor](../crates/zbs-mouse/ui) and the platform code.

| Platform | Input source | Profile selection and delivery |
| --- | --- | --- |
| [macOS](../crates/zbs-mouse/src/macos) | IOKit device metadata and a Quartz event tap scoped to the foreground process | AppKit identifies the app. Quartz sends app shortcuts to that process. Only [Control + Left/Right Arrow](README.md#switch-desktops-on-macos) use the system event stream, subject to posting permission. Device matching uses an undocumented event field. |
| [Windows](../crates/zbs-mouse/src/windows) | Raw Input capabilities and a [low-level mouse hook](https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-msllhookstruct) shared by all mice | The foreground executable identifies the profile. [SendInput](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-sendinput) sends the shortcut. |
| [Linux](../crates/zbs-mouse/src/linux) | An evdev event node for the selected device | X11 uses the active window or input focus. Wayland uses a fixed profile. [uinput](https://docs.kernel.org/input/uinput.html) forwards pointer events and emits shortcuts. |

On macOS, the app updates rules as you edit. On Windows and Linux, **Start** creates a worker with a copy of the rules. **Stop** releases the hook or device and enables editing again.

## Build and test

Run commands from the repository root. Use current stable Rust with Cargo, rustfmt and Clippy. Windows native builds use the MSVC toolchain with C++ build tools. On a Mac, install the macOS SDK. On Debian or Ubuntu, install `build-essential`, `pkg-config` and `libfontconfig1-dev`. The graphical build expects desktop libraries including Fontconfig, xkbcommon and X11 or Wayland.

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo test --locked --workspace --no-default-features
cargo build --locked --release -p zbs-mouse
```

The executable is in `target/release`. The application version in published packages comes from the release tag. On Windows and Linux, the [build script](../crates/zbs-mouse/build.rs) reads `RELEASE_TAG` during compilation to enable update checks. Add `--no-default-features` to build only the CLI. For the [macOS app](README.md#development), use `Scripts/build.sh` to package the executable with its resources, identity and updater.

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
(cd .build/desktop && shasum -a 256 -c ./*.sha256)
```

The VS Code task **ZBS Mouse: Cross-build all from Mac** runs both builds. In `.build/desktop`, expect unsigned ARM64 and x64 binaries for both platforms. Linux binaries built by this script target glibc 2.28. The Linux packages on GitHub Releases require glibc 2.39 or later. On Alpine, build with its native toolchain.

## Linux device access

ZBS Mouse needs read access to one mouse event node. Remapping also needs read/write access to `/dev/uinput`. A process with uinput access can inject system-wide input. Run the app as an ordinary user. Avoid granting access to all of `/dev/input` or the whole `input` group.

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

Click **Refresh**. When finished, close ZBS Mouse. Remove only the entries you added. Revoke your temporary `/dev/uinput` access even if you disconnected the mouse.

```sh
sudo setfacl -x "u:$(id -un)" /dev/uinput
```

If the mouse stayed connected, confirm that the node still belongs to it. Skip this step if the node disappeared or another device took its place.

```sh
sudo setfacl -x "u:$(id -un)" "$mouse"
```

## Configuration and CLI

Linux uses `$XDG_CONFIG_HOME/zbs-mouse/config.json`, normally `~/.config/zbs-mouse/config.json`. Windows uses `%APPDATA%\zbs-mouse\config.json`. For an isolated test, extract the archive into a writable directory. From that directory, run `./zbs-mouse ui --config test-profile.json` on Linux or `.\zbs-mouse.exe ui --config test-profile.json` in PowerShell.

Back up the config before editing it. On Windows and Linux, stop remapping and save pending changes first. After [editing the file](README.md#edit-json-manually), reload it in the app. Quit the app before restoring a backup. The editor checks for external changes before replacing a file. If it reports a conflict, preserve both versions and reopen the latest file. A `.lock` file next to the config coordinates concurrent writers.

The [version 1 example](config.example.json) uses the shared profile format. A macOS bundle ID will not match a Windows executable. `option` means Alt and `command` means Win or Super. The saved key `Delete` represents the Mac Backspace position. Choose `Backspace` in the editor. Unsupported actions pass through.

In an extracted archive, run `./zbs-mouse list` on Linux or `.\zbs-mouse.exe list` in PowerShell. Use `probe` with the same executable to identify controls.

After a native release build, run these commands on Linux from the repository root. Substitute the path from `list`. Use a new file for `init`.

```sh
app=./target/release/zbs-mouse
"$app" list
mouse=/dev/input/event4
"$app" probe --device "$mouse" --seconds 10
"$app" init --device "$mouse" --config .build/input-test.json
"$app" check --config .build/input-test.json
"$app" run --device "$mouse" --config .build/input-test.json --seconds 15
```

On Windows, run the equivalent commands in PowerShell.

```powershell
$app = ".\target\release\zbs-mouse.exe"
& $app list
& $app probe --seconds 10
& $app init --config .build\input-test.json
& $app check --config .build\input-test.json
& $app run --config .build\input-test.json --seconds 15
```

`probe` reports input without suppressing it. On macOS, it needs access to the foreground app and reports button presses and discrete horizontal scrolling. On Windows and macOS it can skip diagnostic output if the terminal cannot keep up.

`init` adds a middle-click rule and refuses to replace an existing profile. Keep the same device and config options when switching to `run`. Add `--profile NAME` to pin an existing profile. Without a time limit, use Ctrl+C to stop.

On macOS, run these commands from the repository root after `Scripts/build.sh debug`. `list` discovers devices and `check` validates the JSON. Neither command checks app permissions.

```sh
app=".build/ZBS Mouse Debug.app/Contents/MacOS/ZBSMouse"
"$app" list
"$app" check --config docs/config.example.json
```

Use [the Launch Services check](README.md#check-debug-permissions) to test access to a specific application. Running the executable from a shell may use Terminal's permissions.

## Verify the desktop builds

[CI](../.github/workflows/checks.yml) builds a universal macOS app. For pull requests, pushes to `main` and release tags it also [tests and packages](../.github/workflows/desktop.yml) Windows and Linux on ARM64 and x64. Tests with a virtual device run separately.

- On Windows, [map middle click to New tab](README.md#try-a-mapping). In File Explorer on Windows 11, click an empty area with the middle button. Expect one new tab. Stop remapping and repeat. The tab count should stay unchanged.
- On macOS, [check for a highlighted control](README.md#test-a-button), then [verify delivery in Safari](README.md#open-a-tab-in-safari). These are separate tests.
- On each system, test a physical mouse with the connection you plan to support. Compare `probe` output with the controls that reach the application. Check vertical, smooth and diagonal scrolling directly in a scrollable window.

## Verify Linux input

Use a disposable Linux VM with Python 3, python-evdev and uinput. Run without other remappers. The test creates virtual input devices and needs access to their new event nodes. For `--x11`, use a private display with a window manager, Xvfb, xdotool and xterm. The test changes focus and holds Shift on that display.

```sh
python3 Tests/Scripts/linux-input.py "$PWD/target/release/zbs-mouse" --x11
```

Each check prints `PASS`. The manual-profile check simulates session variables. To test a Wayland compositor, also launch the GUI under Wayland and try a pinned profile.

In UTM, look for **QEMU USB Tablet** in ordinary pointer mode and **QEMU USB Mouse** in captured mode. Select the matching device. The tablet can carry an absolute pointer and middle click. The captured mouse also reports buttons 4 and 5. Neither virtual device reported horizontal scrolling in our test. These results describe UTM's virtual devices. Direct Bluetooth and USB connections need separate hardware tests.
