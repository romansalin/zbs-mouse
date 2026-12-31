# ZBS Mouse

**你的鼠标，你来定义。**

[English](README.md) · [Русский](README.ru.md) · 简体中文

[![检查](https://github.com/romansalin/zbs-mouse/actions/workflows/checks.yml/badge.svg)](https://github.com/romansalin/zbs-mouse/actions/workflows/checks.yml) · [下载](https://github.com/romansalin/zbs-mouse/releases) · [使用指南](docs/README.zh-CN.md) · [MIT](LICENSE)

ZBS Mouse 是一款 macOS 菜单栏工具。同一组鼠标按键可以在 Safari 中切换标签页，在 iTerm2 中切换窗格，也可以在代码编辑器中执行快捷命令。

**配置只保存在你的 Mac 上。** 无需账号，无跟踪，无云同步。

![左侧配置列表中选中了 Safari，右侧显示滚轮和侧键操作](docs/images/profile-sidebar-zh-Hans.png)

*Safari 配置示例。按下滚轮打开新标签页，横向滚动切换标签页。*

## 隐私与安全

- ZBS Mouse 处理前台应用中的滚动和鼠标附加按键事件。它不监听键盘、不读取剪贴板，也不录屏。
- 授权前就可以在配置窗口中测试按键。即使只为一个应用设置映射，macOS 也可能要求授予控制整台 Mac 的权限才能发送快捷键。
- 你可以查看[权限检查](Sources/ZBSMouse/Access.swift)和[鼠标事件处理](Sources/ZBSMouse/MouseEngine.swift)的源码。[Sparkle](https://sparkle-project.org/) 自动检查默认关闭，每次更新都需要你确认。

## 从手边的鼠标开始

ZBS Mouse 根据设备报告的功能显示按键。使用普通三键鼠标时，可以设置中键。如果设备报告了侧键或横向滚动功能，设置中也会出现对应选项。左右键和纵向滚动保持原样。

| 按键示例 | 应用 | 可分配的操作 |
| --- | --- | --- |
| Option + 中键 | 所有应用 | 拷贝 |
| 两个侧键 | Safari 或 Chrome | 切换标签页 |
| 同样的两个侧键 | iTerm2 | 切换窗格 |
| 空闲按键 | 代码编辑器 | 自定义快捷键 |

以上为配置示例。首次识别鼠标时，ZBS Mouse 会为已安装的 Safari、Chrome 和 iTerm2 添加配置。只有报告支持横向滚动的设备才会默认启用横向切换标签页。其他按键保持默认行为。

## 如何选择 ZBS Mouse 和 Logi Options+

| | ZBS Mouse | Logi Options+ |
| --- | --- | --- |
| 配置 | 本地 [JSON](docs/config.example.json)，支持 Git 和符号链接 | 应用配置及可选的[云端备份](https://www.logitech.com/en-ae/legal/privacy-policy) |
| 诊断 | 无跟踪。仅在手动检查更新或启用自动检查后访问 GitHub | 可[选择是否共享诊断和使用数据](https://hub.sync.logitech.com/k620/post/how-to-change-the-share-diagnostics-and-usage-data-settings-in-the-logi-LzdJf45i8UjRCwQ) |
| 权限 | 映射需要控制应用。无需监听键盘、录屏或单独请求输入监控权限 | [取决于使用的功能](https://support.logi.com/hc/en-001/articles/1500005514962-Logi-Options-permissions-on-macOS) |
| 适用场景 | 需要可审查源代码的鼠标按键映射 | 需要 [Flow、Smart Actions 和设备专属功能](https://www.logitech.com/en-gb/discover/a/options-plus-guide) |

## 开始使用

支持 macOS 14 及以上版本，兼容 Apple 芯片和 Intel。预览版采用临时签名，未经 Apple 公证。Gatekeeper 可能阻止下载的应用运行。安装 Swift 6 和 macOS 开发工具后，可在项目目录执行以下命令从源码构建。

```sh
swift test
Scripts/build.sh
open ".build/ZBS Mouse.app"
```

[设置、VS Code 和卸载](docs/README.zh-CN.md) · [下载版本](https://github.com/romansalin/zbs-mouse/releases)

**预览版限制。** 应用通过 Quartz 未公开的字段识别鼠标。来源不明的事件将原样传递。厂商和产品标识相同的设备共用配置。请先验证鼠标、键盘布局和快捷键是否兼容。
