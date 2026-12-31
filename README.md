# <img src="docs/logo.png" alt="" width="40" height="40" align="top"> ZBS Mouse

English · [Русский](README.ru.md) · [简体中文](README.zh-CN.md)

**Remap mouse buttons for each app on your Mac.** Set a middle click to open a tab in Safari and split a pane in iTerm2. ZBS Mouse switches profiles automatically.

> 🐭 **Your mouse doesn't need an account.** Profiles stay on your Mac. No cloud sync or analytics. ZBS Mouse doesn't monitor keystrokes, read your clipboard or record your screen. [What about permissions?](#privacy-and-security)

**[Download for macOS](https://github.com/romansalin/zbs-mouse/releases)** · [Installation guide](docs/README.md#setup) · [Build from source](docs/README.md#development)

macOS 14 or later · Apple silicon and Intel · About 5 MB installed

![Example Safari profile with middle click set to New tab and horizontal scrolling set to switch tabs](docs/images/profile-sidebar-en.png)

## Try it

1. [Install ZBS Mouse](docs/README.md#setup) and choose **Mouse profiles…** from the menu bar.
2. With the pointer over the window, click the wheel or an extra button. Its row lights up. Click the pencil to give it a name. **You can test this without granting access.**
3. Select **Safari**. In the row for that button, choose **Tabs → New tab**.
4. [Allow access to Safari](docs/README.md#permissions), then try the button there. One click should open one new tab.

## More ways to use the same mouse

| Control | Example mapping |
| --- | --- |
| Buttons 4 and 5 | Go back and forward in Safari, switch panes in iTerm2 |
| Option + middle click | Copy in all allowed apps, with an [exception for iTerm2](docs/README.md#rules) |
| A spare button | Run a [custom shortcut](docs/README.md#custom-shortcuts) in your editor |

If ZBS Mouse detects horizontal scrolling during setup, it maps it to tab switching in Safari, Chrome and iTerm2. You choose the other mappings. Left click, right click and vertical scrolling stay as they are.

[Supported controls and actions](docs/actions.md) · [Mouse or shortcut not working?](docs/README.md#troubleshooting)

## Privacy and security

**I just wanted a Back button. Why does my mouse need access to my entire Mac?** 🤨

On macOS 27.3 and later, [Logitech's guide](https://support.logi.com/hc/en-001/articles/1500005514962-Logi-Options-permissions-on-macOS) recommends letting Logi Options+ bypass system protections even for scrolling and the Back button. [Apple warns](https://support.apple.com/en-us/149699) that this gives an app the power to capture every keystroke.

On the same macOS versions, you can [give ZBS Mouse access to Safari alone](docs/README.md#permissions). No need to add your mouse to the family group chat. 😉

[Permission checks](Sources/ZBSMouse/Access.swift) · [What the app sees](docs/README.md#privacy) · [How updates work](docs/README.md#updates)

[![Checks](https://github.com/romansalin/zbs-mouse/actions/workflows/checks.yml/badge.svg)](https://github.com/romansalin/zbs-mouse/actions/workflows/checks.yml) · [User guide](docs/README.md) · [Report an issue](https://github.com/romansalin/zbs-mouse/issues) · [MIT license](LICENSE)
