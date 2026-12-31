# ZBS Mouse

**Your mouse. Your rules.**

English · [Русский](README.ru.md) · [简体中文](README.zh-CN.md)

[![checks](https://github.com/romansalin/zbs-mouse/actions/workflows/checks.yml/badge.svg)](https://github.com/romansalin/zbs-mouse/actions/workflows/checks.yml) · [Releases](https://github.com/romansalin/zbs-mouse/releases) · [Guide](docs/README.md) · [MIT](LICENSE)

ZBS Mouse lives in your Mac’s menu bar. Use the same buttons to switch tabs in Safari, move between panes in iTerm2 or run a shortcut in your editor.

**Your profiles stay on your Mac.** No account, tracking or cloud sync.

![Safari selected in the profile sidebar, with wheel and side button actions on the right](docs/images/profile-sidebar-en.png)

*Example Safari profile. A middle click opens a tab and horizontal scrolling switches tabs.*

## Privacy and security

- The app handles scrolling and extra mouse buttons for the active app. It doesn’t listen to keyboard input, read your clipboard or record your screen.
- You can test buttons in the profile window before granting access. To send shortcuts, macOS may require permission to control your entire Mac, even for a single profile.
- Review the [permission checks](Sources/ZBSMouse/Access.swift) and [mouse event handler](Sources/ZBSMouse/MouseEngine.swift). Optional [Sparkle](https://sparkle-project.org/) checks are off by default. You approve each update.

## Start with the mouse you have

ZBS Mouse detects the controls reported by your mouse. A basic mouse with a clickable wheel gets a middle-click row. Side buttons and horizontal scrolling appear on devices that report them. Your primary clicks and vertical scrolling keep working as usual.

| Try this | In this app | Assign |
| --- | --- | --- |
| Option + middle click | All apps | Copy |
| Back and forward buttons | Safari or Chrome | Previous and next tab |
| The same buttons | iTerm2 | Previous and next pane |
| A spare button | Your editor | A custom keyboard shortcut |

These are examples. On first detection, ZBS Mouse adds profiles for installed copies of Safari, Chrome and iTerm2. Only devices reporting a horizontal wheel get automatic tab switching. Other buttons start with their normal behavior.

## ZBS Mouse or Logi Options+?

| | ZBS Mouse | Logi Options+ |
| --- | --- | --- |
| Profiles | Local [JSON](docs/config.example.json) you can diff, back up or symlink | App profiles and optional [cloud backups](https://www.logitech.com/en-ae/legal/privacy-policy) |
| Diagnostics | No tracking. GitHub is contacted for manual or opt-in update checks | [Optional diagnostic and usage sharing](https://hub.sync.logitech.com/k620/post/how-to-change-the-share-diagnostics-and-usage-data-settings-in-the-logi-LzdJf45i8UjRCwQ) |
| Mac permissions | App-control access for remapping. No keyboard listener, screen capture or separate Input Monitoring request | [Permissions vary by feature](https://support.logi.com/hc/en-001/articles/1500005514962-Logi-Options-permissions-on-macOS) |
| Best fit | Auditable button mappings and shortcuts | [Flow, Smart Actions and device features](https://www.logitech.com/en-gb/discover/a/options-plus-guide) |

## Try it

macOS 14+, Apple silicon or Intel. The preview builds are ad-hoc signed without Apple notarization. Gatekeeper may block downloaded builds. To build from reviewed source with Swift 6 and macOS developer tools, run these commands in the checkout.

```sh
swift test
Scripts/build.sh
open ".build/ZBS Mouse.app"
```

[Setup, configuration, VS Code and removal](docs/README.md) · [Release downloads](https://github.com/romansalin/zbs-mouse/releases)

**Preview status.** Device matching uses an undocumented Quartz sender field. Unknown senders pass through. Devices with matching vendor and product IDs share a profile. Test your hardware, keyboard layout and shortcuts before relying on the mappings.
