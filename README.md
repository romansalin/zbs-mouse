# ZBS Mouse

English · [Русский](README.ru.md) · [简体中文](README.zh-CN.md)

**One mouse. Different rules for every app.**

Click the wheel to open a tab in your browser. Use the same button to find text in your editor. ZBS Mouse also lets you assign actions to the side buttons and horizontal scrolling. Left click, right click and vertical scrolling work as usual.

**[Download ZBS Mouse v0.4.0](https://github.com/romansalin/zbs-mouse/releases/tag/v0.4.0)** · [Build from source](docs/README.md#development) · [MIT license](LICENSE)

| Installation | Which mice share rules? | How does ZBS Mouse select a profile? |
| --- | --- | --- |
| [macOS 14 or later](docs/README.md#macos) · Apple silicon and Intel | Each model has its own rules | Follows the active app if you allow access |
| [Windows](docs/README.md#windows) · ARM64 and x64 | All mice share rules | Follows the active app or uses the profile you choose |
| [Linux](docs/README.md#linux) · ARM64 and x64 | One device at a time | Automatic or manual on X11, manual on Wayland |

![Safari profile on macOS with middle click set to open a tab and horizontal scrolling set to switch tabs](docs/images/profile-sidebar-en.png)

## Start with one button

1. Open ZBS Mouse and choose your mouse. On Windows, you'll see **All Windows mice**.
2. Under **All apps**, set **Middle click** to **New tab**.
3. On Windows and Linux, click **Save and start**. On macOS, select your browser profile and [check access](docs/README.md#permissions). macOS saves changes immediately.
4. In your browser, click the wheel over a blank part of the page. One tab should open.

On Windows and Linux, click **Stop** before editing or renaming a button.

**Only in your browser?** On macOS, Windows and X11, [add the browser profile](docs/README.md#add-or-remove-a-profile) and assign **New tab** there. In **All apps**, reset middle click to **System default**. On Windows and X11, leave **Always use this profile** off and click **Save and start**.

On Wayland, stop remapping, choose the profile and start again. It applies to every foreground window until you stop or switch profiles.

## What else can you do?

| Button | Browser | Code editor |
| --- | --- | --- |
| Button 4 | Go back | Undo |
| Button 5 | Go forward | Redo |
| Middle click | Open a tab | Find |
| Scroll left and right | Switch tabs | Switch files with your own shortcuts |

Choose from the [action list](docs/actions.md) or [save a custom shortcut](docs/README.md#custom-shortcuts). For example, the VS Code Command Palette uses ⇧⌘P on macOS and Ctrl+Shift+P on Windows and Linux.

Want a second action on the same button? On macOS, Windows or X11, [add an action while holding a key](docs/README.md#give-one-button-a-second-action).

**Which one is button 5?** On macOS, press it over the profiles window to highlight the row. On Windows and Linux, use [`probe`](docs/development.md#configuration-and-cli) to identify it. Click the pencil to [name the button](docs/README.md#rename-a-button) “Under my thumb”. The name carries over to every profile for that mouse.

## What happens to your data?

Profiles stay on your computer. ZBS Mouse works without an account, cloud sync or analytics. The Copy action sends ⌘C or Ctrl+C. ZBS Mouse never reads your clipboard.

**On macOS 27.3 or later, you can choose which apps ZBS Mouse controls.** Some system actions require [permission to control the whole Mac](docs/README.md#access-on-macos).

ZBS Mouse doesn't record your screen or monitor what you type. Windows uses one mouse hook for all mice. On Linux you choose a device. [See how input works on each system](docs/README.md#privacy).

[Automatic update checks](docs/README.md#updates) are off by default.

---

[User guide](docs/README.md) · [All actions](docs/actions.md) · [Troubleshooting](docs/README.md#troubleshooting) · [Releases](https://github.com/romansalin/zbs-mouse/releases) · [Build checks](https://github.com/romansalin/zbs-mouse/actions/workflows/checks.yml) · [Report an issue](https://github.com/romansalin/zbs-mouse/issues)
