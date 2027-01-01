# ZBS Mouse

English · [Русский](README.ru.md) · [简体中文](README.zh-CN.md)

**One mouse. Different rules for every app.**

Set a middle click to open a new tab in Safari and split a pane in iTerm2. ZBS Mouse switches profiles as you switch apps.

- **Keep your favorite mouse.** Remap buttons 3 through 32 when macOS recognizes them, regardless of brand.
- **Keep scrolling.** Left click, right click and vertical scrolling work as usual.
- **Choose which apps to control.** On macOS 27.3 or later, you can grant access to Safari alone.
- **Linux or Windows?** Try the [desktop preview](docs/desktop-preview.md) for ARM64 or x64. All three apps share a Rust core and the same profile editor.

**[Download for macOS](https://github.com/romansalin/zbs-mouse/releases/latest/download/zbs-mouse-universal.dmg)** · [Installation guide](docs/README.md#setup) · [Build from source](docs/README.md#development)

macOS 14 or later · Apple silicon and Intel · [MIT license](LICENSE)

The examples and permissions below apply to macOS. [Examples](#what-can-you-do-with-two-side-buttons-and-a-wheel) · [Privacy and security](#privacy-and-security) · [Your first mapping](#start-with-one-button)

![Safari profile with middle click set to open a new tab and horizontal scrolling set to switch tabs](docs/images/profile-sidebar-en.png)

## What can you do with two side buttons and a wheel?

Here's one way to set them up.

| Button | Safari | iTerm2 | VS Code |
| --- | --- | --- | --- |
| Button 4 | Go back | Previous pane | Go back in code |
| Button 5 | Go forward | Next pane | Go forward in code |
| Middle click | Open a tab | Split a pane | Show the terminal |
| ⌥ + middle click | Reopen a closed tab | Start a session in a new tab | Show the Command Palette |

For VS Code, add a profile and [save your own shortcuts](docs/README.md#custom-shortcuts). For example, name [⇧⌘P](https://code.visualstudio.com/shortcuts/keyboard-shortcuts-macos.pdf) “Command Palette” so you can pick it by name next time.

You can also set a rule once and [make exceptions](docs/README.md#rules). Try mapping Option + middle click to Copy in every allowed app except iTerm2.

If ZBS Mouse detects **horizontal scrolling** during setup, it maps left and right scrolling to tab switching in Safari, Chrome and iTerm2. You only get profiles for the apps you have installed. You choose the rest of the mappings.

## Which one is button 5?

We couldn't tell you either. Mouse makers rarely label them. 🙂

Open **Mouse profiles…**, move the pointer over the window and press an extra button. Its row lights up. Click the pencil to give it a name like “Under my thumb”. That name carries over to every profile for this mouse model.

**You can test the buttons before granting any permissions.**

## Privacy and security

**I just wanted a Back button. Why does my mouse need access to my entire Mac?**

That's the question that started ZBS Mouse.

On macOS 27.3 and later, [Logitech recommends](https://support.logi.com/hc/en-001/articles/1500005514962-Logi-Options-permissions-on-macOS) letting Logi Options+ bypass system protections even for scrolling and the Back button. [Apple explains](https://support.apple.com/en-us/149699) that this permission lets an app see every window and capture every keystroke.

**With ZBS Mouse on those same versions of macOS, you choose which apps it can control.** Only need your extra buttons in Safari? [Give it access to Safari alone](docs/README.md#permissions).

On earlier versions of macOS, sending shortcuts requires system-wide Accessibility access.

## What happens to your data?

[Your profiles stay on your Mac](docs/README.md#privacy). ZBS Mouse checks which app is active and sends it the shortcut you chose. Map a button to Copy, for example, and the app gets ⌘C. ZBS Mouse never reads your clipboard.

- ZBS Mouse works without an account, cloud sync or analytics.
- ZBS Mouse doesn't monitor keystrokes or record your screen.
- [Automatic update checks](docs/README.md#updates) are off by default.

See the source for [how permissions work](crates/zbs-mouse/src/macos/access.rs) and [which events ZBS Mouse handles](crates/zbs-mouse/src/macos/engine.rs).

## Start with one button

1. [Install ZBS Mouse](docs/README.md#setup) and open it.
2. Choose **Mouse profiles…** from the menu bar.
3. [Select Safari](docs/README.md#open-a-tab-in-safari) in the sidebar. Move the pointer over the profiles window and click the wheel.
4. In the highlighted row, choose **Tabs → New tab**.
5. [Allow ZBS Mouse to control Safari](docs/README.md#permissions).

Switch to Safari and click the wheel. A new tab should open.

Now, what will you do with the other buttons?

---

[User guide](docs/README.md) · [All actions](docs/actions.md) · [Troubleshooting](docs/README.md#troubleshooting) · [Releases](https://github.com/romansalin/zbs-mouse/releases) · [Build checks](https://github.com/romansalin/zbs-mouse/actions/workflows/checks.yml) · [Report an issue](https://github.com/romansalin/zbs-mouse/issues)
