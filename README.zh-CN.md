# <img src="docs/logo.png" alt="" width="40" height="40" align="top"> ZBS Mouse

[English](README.md) · [Русский](README.ru.md) · 简体中文

**在 Mac 上为不同应用单独设置鼠标按键。** 例如，同样是按下滚轮，在 Safari 中可以新建标签页，在 iTerm2 中可以分割窗格。切换应用时，ZBS Mouse 会自动切换配置方案。

> 🐭 **鼠标用不着注册账号。** 配置只保存在你的 Mac 上，无云同步，不收集使用统计信息。ZBS Mouse 不监听键盘，不读取剪贴板，也不录屏。[那权限呢？](#隐私与安全)

**[下载 macOS 版](https://github.com/romansalin/zbs-mouse/releases)** · [安装指南](docs/README.zh-CN.md#安装) · [从源码构建](docs/README.zh-CN.md#开发)

macOS 14 及以上版本 · 支持 Apple 芯片和 Intel · 安装后约占 5 MB

![Safari 配置示例。按下滚轮新建标签页，横向滚动切换标签页](docs/images/profile-sidebar-zh-Hans.png)

## 开始使用

1. [安装 ZBS Mouse](docs/README.zh-CN.md#安装)，从菜单栏选择**鼠标配置…**。
2. 将指针移到配置窗口内，按下滚轮或其他附加按键。对应的行会高亮显示。点按铅笔图标即可为按键命名。**这一步无需授权。**
3. 选择 **Safari**，在对应按键的菜单中选择**标签页 → 新建标签页**。
4. [允许 ZBS Mouse 控制 Safari](docs/README.zh-CN.md#权限)，然后切换到 Safari。按一次该键，应该只打开一个新标签页。

## 更多设置示例

| 按键 | 用法 |
| --- | --- |
| 按键 4 和 5 | 在 Safari 中后退和前进，在 iTerm2 中切换窗格 |
| Option + 中键 | 在已授权的应用中拷贝，[在 iTerm2 中保留原来的功能](docs/README.zh-CN.md#配置) |
| 空闲按键 | 在代码编辑器中执行[自定义快捷键](docs/README.zh-CN.md#自定义快捷键) |

首次设置时，只有横向滚动有预设操作。如果鼠标报告支持横向滚动，就可以在 Safari、Chrome 和 iTerm2 中左右滚动切换标签页。其他按键在设置前保留原有功能。左右键和纵向滚动始终保持原样。

[支持的按键与操作](docs/actions.md) · [按键或快捷键无效？](docs/README.zh-CN.md#故障排查)

## 隐私与安全

**我只想要个“后退”键，怎么就得把整台 Mac 的控制权交给鼠标了？** 🤨

在 macOS 27.3 及更高版本中，哪怕只是滚动页面或后退一页，[罗技也建议](https://support.logi.com/hc/en-001/articles/1500005514962-Logi-Options-permissions-on-macOS)允许 Logi Options+ 绕过系统保护。[Apple 提醒](https://support.apple.com/zh-cn/guide/mac-help/mchl211c911f/27/mac/27)，有了这项权限，应用就能捕获你的每一次按键。

在相同的系统版本上，你可以[只允许 ZBS Mouse 控制 Safari](docs/README.zh-CN.md#权限)。家庭群里就不用再拉一只鼠标进来了。😉

[权限检查代码](Sources/ZBSMouse/Access.swift) · [应用能看到什么](docs/README.zh-CN.md#隐私) · [如何检查更新](docs/README.zh-CN.md#更新)

[![检查](https://github.com/romansalin/zbs-mouse/actions/workflows/checks.yml/badge.svg)](https://github.com/romansalin/zbs-mouse/actions/workflows/checks.yml) · [使用指南](docs/README.zh-CN.md) · [反馈问题](https://github.com/romansalin/zbs-mouse/issues) · [MIT 许可证](LICENSE)
