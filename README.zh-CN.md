# ZBS Mouse

[English](README.md) · [Русский](README.ru.md) · 简体中文

**同一只鼠标，每个应用都能有自己的用法。**

在 Safari 里按下滚轮，新建一个标签页。切换到 iTerm2，再按一下就能把窗格一分为二。你切换应用时，ZBS Mouse 会自动切换配置。

- **继续用你喜欢的鼠标。** 不限品牌，只要 macOS 能识别，就可以设置第 3 到第 32 号按键。
- **保留原来的操作习惯。** 左右键和上下滚动照常工作。
- **由你决定授权范围。** 在 macOS 27.3 及更高版本中，可以只允许 ZBS Mouse 控制 Safari。
- **使用 Linux 或 Windows？** 可以试用 ARM64 或 x64 [预览版](docs/desktop-preview.md)。三个平台共用 Rust 核心库和配置编辑器。

**[下载 macOS 版](https://github.com/romansalin/zbs-mouse/releases/latest/download/zbs-mouse-universal.dmg)** · [安装指南](docs/README.zh-CN.md#安装) · [从源码构建](docs/README.zh-CN.md#开发)

macOS 14 或更高版本 · Apple 芯片和 Intel · [MIT 许可证](LICENSE)

以下示例和权限说明适用于 macOS。[配置示例](#两个侧键加一个滚轮能做什么) · [隐私与安全](#隐私与安全) · [设置第一个按键](#从一个按键开始)

![Safari 配置示例。按下滚轮新建标签页，横向滚动切换标签页](docs/images/profile-sidebar-zh-Hans.png)

## 两个侧键加一个滚轮，能做什么？

不妨试试下面这套配置。

| 按键 | Safari | iTerm2 | VS Code |
| --- | --- | --- | --- |
| 按键 4 | 后退 | 上一个窗格 | 返回上一个代码位置 |
| 按键 5 | 前进 | 下一个窗格 | 前进到下一个代码位置 |
| 按下滚轮 | 新建标签页 | 分割窗格 | 显示终端 |
| ⌥ + 按下滚轮 | 重新打开关闭的标签页 | 在新标签页中启动会话 | 打开命令面板 |

先为 VS Code 添加配置，再[保存自定义快捷键](docs/README.zh-CN.md#自定义快捷键)。例如，把 [⇧⌘P](https://code.visualstudio.com/shortcuts/keyboard-shortcuts-macos.pdf) 命名为“命令面板”，下次就能直接按名称选择。

也可以先设置通用规则，再[为个别应用设例外](docs/README.zh-CN.md#配置)。例如，在所有已授权的应用中按住 Option 并按下滚轮来拷贝，唯独在 iTerm2 中保留原来的操作。

如果首次设置时 ZBS Mouse 检测到鼠标支持**横向滚动**，它会将左右滚动设为在 Safari、Chrome 和 iTerm2 中切换标签页。ZBS Mouse 只为已安装的应用创建预设。其他按键的用途由你决定。

## 到底哪个是按键 5？

我们也猜不出来。毕竟，鼠标厂商很少把编号印在按键上。🙂

打开**鼠标配置…**，把指针移到窗口内，按一下鼠标上的附加按键。对应的行会高亮显示。点按铅笔图标，给它起个名字，比如“拇指键”。这款鼠标的所有配置都会沿用这个名字。

**测试按键无需授权。**

## 隐私与安全

**我只想用个“后退”键，为什么要把整台 Mac 的控制权交给鼠标？**

ZBS Mouse 就是从这个问题开始的。

在 macOS 27.3 及更高版本中，即使只是滚动页面或后退一页，[罗技也建议](https://support.logi.com/hc/en-001/articles/1500005514962-Logi-Options-permissions-on-macOS)允许 Logi Options+ 绕过系统保护。[Apple 说明](https://support.apple.com/zh-cn/guide/mac-help/mchl211c911f/27/mac/27)，获得这项权限的应用可以看到所有窗口，还能捕获每一次按键输入。

**在相同版本的 macOS 上，你可以指定 ZBS Mouse 能控制哪些应用。** 只想在 Safari 里用侧键？那就[只授权它控制 Safari](docs/README.zh-CN.md#权限)。

在更早的 macOS 版本中，发送快捷键需要系统级的“辅助功能”权限。

## 你的数据去了哪里？

[配置保存在你的 Mac 上](docs/README.zh-CN.md#隐私)。ZBS Mouse 会识别当前使用的应用，并向它发送你设定的快捷键。例如，把某个按键设为“拷贝”后，按下它，当前应用就会收到 ⌘C。ZBS Mouse 本身不会读取剪贴板。

- 无需注册账号。应用不做云同步，也不收集使用统计数据。
- ZBS Mouse 不监听键盘输入，也不录制屏幕。
- [自动检查更新](docs/README.zh-CN.md#更新)默认关闭。

可以直接查看源码，了解 ZBS Mouse [如何检查权限](crates/zbs-mouse/src/macos/access.rs)以及[处理哪些输入事件](crates/zbs-mouse/src/macos/engine.rs)。

## 从一个按键开始

1. [安装 ZBS Mouse](docs/README.zh-CN.md#安装) 并打开应用。
2. 从菜单栏选择**鼠标配置…**。
3. 在侧栏中[选择 Safari](docs/README.zh-CN.md#在-safari-中新建标签页)。把指针移到配置窗口内，按下滚轮。
4. 在高亮显示的那一行选择**标签页 → 新建标签页**。
5. [允许 ZBS Mouse 控制 Safari](docs/README.zh-CN.md#权限)。

切换到 Safari，按一下滚轮，就会打开一个新标签页。

剩下的按键，你打算怎么用？

---

[使用指南](docs/README.zh-CN.md) · [全部操作](docs/actions.md) · [故障排查](docs/README.zh-CN.md#故障排查) · [版本下载](https://github.com/romansalin/zbs-mouse/releases) · [构建检查](https://github.com/romansalin/zbs-mouse/actions/workflows/checks.yml) · [反馈问题](https://github.com/romansalin/zbs-mouse/issues)
