# ZBS Mouse <img src="docs/logo.png" alt="" width="38" height="38" align="absmiddle">

**你的鼠标，你来定义。**

[English](README.md) · [Русский](README.ru.md) · 简体中文

[![检查](https://github.com/romansalin/zbs-mouse/actions/workflows/checks.yml/badge.svg)](https://github.com/romansalin/zbs-mouse/actions/workflows/checks.yml) · [下载](https://github.com/romansalin/zbs-mouse/releases) · [使用指南](docs/README.zh-CN.md) · [MIT](LICENSE)

ZBS Mouse 是一款原生 macOS 菜单栏工具。你可以为鼠标按键设置通用操作，再为特定应用单独调整。所有配置都保存在本地 JSON 文件中。

**无需账号，不收集使用数据，不做云同步。** 使用 Swift 6 和 Apple 系统框架开发，无第三方软件包依赖。

## 从手边的鼠标开始

ZBS Mouse 根据设备报告的功能显示按键。使用普通三键鼠标时，可以设置中键。如果设备报告了侧键或横向滚动功能，设置中也会出现对应选项。左右键和纵向滚动保持原样。

| 按键示例 | 应用 | 可分配的操作 |
| --- | --- | --- |
| Option + 中键 | 所有应用 | 拷贝 |
| 两个侧键 | Safari 或 Chrome | 切换标签页 |
| 同样的两个侧键 | iTerm2 | 切换窗格 |
| 空闲按键 | 代码编辑器 | 自定义快捷键 |

以上为配置示例。首次识别鼠标时，ZBS Mouse 会为已安装的 Safari、Chrome 和 iTerm2 添加配置。只有报告支持横向滚动的设备才会默认启用横向切换标签页。其他按键保持默认行为。

## 安装包里有什么

![本地通用版本共 2.16 MB，可执行文件比图标还小。](docs/footprint.svg)

同时支持两种架构的可执行文件比图标还小。图表按十进制单位统计本地发布版本中各文件的大小。要复现结果，请依次运行 `UNIVERSAL=1 Scripts/build.sh` 和 [Scripts/footprint.sh](Scripts/footprint.sh)。

## 如何选择 ZBS Mouse 和 Logi Options+

| | ZBS Mouse | Logi Options+ |
| --- | --- | --- |
| 配置 | 本地 [JSON](docs/config.example.json)，支持 Git 和符号链接 | 应用配置及可选的[云端备份](https://www.logitech.com/en-ae/legal/privacy-policy) |
| 诊断 | 无数据分析、网络客户端或更新检查 | 可[选择是否共享诊断和使用数据](https://hub.sync.logitech.com/k620/post/how-to-change-the-share-diagnostics-and-usage-data-settings-in-the-logi-LzdJf45i8UjRCwQ) |
| 权限 | 映射需要控制应用。无需监听键盘、录屏或单独请求输入监控权限 | [取决于使用的功能](https://support.logi.com/hc/en-001/articles/1500005514962-Logi-Options-permissions-on-macOS) |
| 适用场景 | 需要可审查源代码的鼠标按键映射 | 需要 [Flow、Smart Actions 和设备专属功能](https://www.logitech.com/en-gb/discover/a/options-plus-guide) |

**权限说明。** 即使只为一个应用设置映射，macOS 也可能要求授予控制整台 Mac 的权限。ZBS Mouse 检查权限后只对前台目标进程拦截鼠标事件。授权前可以先在设置窗口测试按键。详见[使用指南](docs/README.zh-CN.md)和[事件处理代码](Sources/ZBSMouse/MouseEngine.swift)。

## 开始使用

支持 macOS 14 及以上版本，兼容 Apple 芯片和 Intel。预览版采用临时签名，未经 Apple 公证。Gatekeeper 可能阻止下载的应用运行。安装 Swift 6 和 macOS 开发工具后，可在项目目录执行以下命令从源码构建。

```sh
swift test
Scripts/build.sh
open ".build/ZBS Mouse.app"
```

[设置、VS Code 和卸载](docs/README.zh-CN.md) · [下载版本](https://github.com/romansalin/zbs-mouse/releases)

**预览版限制。** 应用通过 Quartz 未公开的字段识别鼠标。来源不明的事件将原样传递。厂商和产品标识相同的设备共用配置。请先验证鼠标、键盘布局和快捷键是否兼容。
