# ZBS Mouse <img src="docs/logo.png" alt="" width="38" height="38" align="absmiddle">

**Your mouse. Your rules.**

English · [Русский](README.ru.md) · [简体中文](README.zh-CN.md)

[![checks](https://github.com/romansalin/zbs-mouse/actions/workflows/checks.yml/badge.svg)](https://github.com/romansalin/zbs-mouse/actions/workflows/checks.yml) · [Releases](https://github.com/romansalin/zbs-mouse/releases) · [Guide](docs/README.md) · [MIT](LICENSE)

A native macOS menu bar app that lets each app use your mouse differently. Set up a button once, add exceptions where you need them and keep your profiles in a local JSON file.

**No account. No analytics. No cloud sync.** Swift 6, Apple frameworks and zero third-party packages.

## Start with the mouse you have

ZBS Mouse detects the controls reported by your mouse. A basic mouse with a clickable wheel gets a middle-click row. Side buttons and horizontal scrolling appear on devices that report them. Your primary clicks and vertical scrolling keep working as usual.

| Try this | In this app | Assign |
| --- | --- | --- |
| Option + middle click | All apps | Copy |
| Back and forward buttons | Safari or Chrome | Previous and next tab |
| The same buttons | iTerm2 | Previous and next pane |
| A spare button | Your editor | A custom keyboard shortcut |

These are examples. On first detection, ZBS Mouse adds profiles for installed copies of Safari, Chrome and iTerm2. Only devices reporting a horizontal wheel get automatic tab switching. Other buttons start with their normal behavior.

## What you install

![Local universal build, 2.16 MB. The executable is smaller than the icon.](docs/footprint.svg)

The executable for both architectures fits in less space than its icon. The chart sums file sizes in a local release build, in decimal units. It measures disk contents only. Reproduce it with `UNIVERSAL=1 Scripts/build.sh` followed by [Scripts/footprint.sh](Scripts/footprint.sh).

## ZBS Mouse or Logi Options+?

| | ZBS Mouse | Logi Options+ |
| --- | --- | --- |
| Profiles | Local [JSON](docs/config.example.json) you can diff, back up or symlink | App profiles and optional [cloud backups](https://www.logitech.com/en-ae/legal/privacy-policy) |
| Diagnostics | No analytics, update checks or network client in the app | [Optional diagnostic and usage sharing](https://hub.sync.logitech.com/k620/post/how-to-change-the-share-diagnostics-and-usage-data-settings-in-the-logi-LzdJf45i8UjRCwQ) |
| Mac permissions | App-control access for remapping. No keyboard listener, screen capture or separate Input Monitoring request | [Permissions vary by feature](https://support.logi.com/hc/en-001/articles/1500005514962-Logi-Options-permissions-on-macOS) |
| Best fit | Auditable button mappings and shortcuts | [Flow, Smart Actions and device features](https://www.logitech.com/en-gb/discover/a/options-plus-guide) |

**Access matters.** macOS may require broad control of your Mac even for a single profile. The app checks permissions and attaches a mouse-only event tap to the active target process. Try the local button indicator before granting access. See [privacy and troubleshooting](docs/README.md) and the [event handler](Sources/ZBSMouse/MouseEngine.swift).

## Try it

macOS 14+, Apple silicon or Intel. The preview builds are ad-hoc signed without Apple notarization. Gatekeeper may block downloaded builds. To build from reviewed source with Swift 6 and macOS developer tools, run these commands in the checkout.

```sh
swift test
Scripts/build.sh
open ".build/ZBS Mouse.app"
```

[Setup, configuration, VS Code and removal](docs/README.md) · [Release downloads](https://github.com/romansalin/zbs-mouse/releases)

**Preview status.** Device matching uses an undocumented Quartz sender field. Unknown senders pass through. Devices with matching vendor and product IDs share a profile. Test your hardware, keyboard layout and shortcuts before relying on the mappings.
