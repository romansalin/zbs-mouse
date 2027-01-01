# ZBS Mouse

[English](README.md) · [Русский](README.ru.md) · 简体中文

**同一只鼠标，每个应用都能有自己的用法。**

在浏览器里按下滚轮，新建一个标签页。切换到编辑器，同一个按键就能用来查找文字。你还可以为侧键和横向滚动指定操作。左右键和上下滚动照常工作。

**[下载 ZBS Mouse v0.4.0](https://github.com/romansalin/zbs-mouse/releases/tag/v0.4.0)** · [从源码构建](docs/README.zh-CN.md#开发) · [MIT 许可证](LICENSE)

| 安装 | 规则适用范围 | 如何选择配置 |
| --- | --- | --- |
| [macOS 14 及更高版本](docs/README.zh-CN.md#macos) · Apple 芯片和 Intel | 每种型号单独设置 | 跟随已授权的前台应用 |
| [Windows](docs/README.zh-CN.md#windows) · ARM64 和 x64 | 所有鼠标共用规则 | 跟随前台应用或手动选择 |
| [Linux](docs/README.zh-CN.md#linux) · ARM64 和 x64 | 每次选择一个设备 | X11 可自动或手动切换，Wayland 需手动选择 |

![macOS 上的 Safari 配置。按下滚轮新建标签页，横向滚动切换标签页](docs/images/profile-sidebar-zh-Hans.png)

## 从一个按键开始

1. 打开 ZBS Mouse，选择鼠标。Windows 上会显示**所有 Windows 鼠标**。
2. 在**所有应用**中找到**按下滚轮**，选择**新建标签页**。
3. 在 Windows 和 Linux 上，单击**保存并启动**。在 macOS 上，选择浏览器配置并[检查权限](docs/README.zh-CN.md#权限)。macOS 会立即保存更改。
4. 在浏览器页面的空白处按下滚轮，应该会打开一个新标签页。

在 Windows 和 Linux 上，修改规则或重命名按键前，请先单击**停止**。

**只想在浏览器中打开标签页？** 在 macOS、Windows 和 X11 上，[添加浏览器配置](docs/README.zh-CN.md#添加或移除配置方案)，在其中指定**新建标签页**。在**所有应用**中把按下滚轮的操作改回**系统默认**。在 Windows 和 X11 上，保持**始终使用此配置**未选中，然后单击**保存并启动**。

在 Wayland 上，先停止映射，选择所需配置，再启动映射。当前配置会应用于所有前台窗口，直到你停止映射或切换配置。

## 还能怎么设置？

| 按键 | 浏览器 | 代码编辑器 |
| --- | --- | --- |
| 按键 4 | 后退 | 撤销 |
| 按键 5 | 前进 | 重做 |
| 按下滚轮 | 新建标签页 | 查找 |
| 向左或向右滚动 | 切换标签页 | 用自定义快捷键切换文件 |

你可以从[操作列表](docs/actions.md)中选择，也可以[保存自定义快捷键](docs/README.zh-CN.md#自定义快捷键)。例如，打开 VS Code 命令面板在 macOS 上用 ⇧⌘P，在 Windows 和 Linux 上用 Ctrl+Shift+P。

在 macOS、Windows 或 X11 上，可以[为同一按键添加第二个操作](docs/README.zh-CN.md#为同一按键添加第二个操作)，按住指定的键时触发。

**哪个是按键 5？** 在 macOS 上，把指针移到配置窗口内，按下侧键，对应的行就会高亮显示。在 Windows 和 Linux 上，可以用 [`probe`](docs/development.md#configuration-and-cli) 确认按键。单击铅笔图标，给按键[起个名字](docs/README.zh-CN.md#重命名按键)，比如“拇指下方”。这只鼠标的所有配置都会显示这个名称。

## 数据存放在哪里？

配置保存在本机。无需注册账号。应用不做云同步，也不收集使用统计数据。选择“拷贝”时，ZBS Mouse 会发送 ⌘C 或 Ctrl+C，不读取剪贴板。

**在 macOS 27.3 及更高版本中，你可以只允许 ZBS Mouse 控制指定的应用。** 某些系统操作需要[控制整台 Mac 的权限](docs/README.zh-CN.md#macos-权限)。

ZBS Mouse 不录制屏幕，也不监听你输入的内容。Windows 的鼠标钩子会处理所有鼠标，Linux 只处理你选定的设备。[了解各系统如何处理输入](docs/README.zh-CN.md#隐私)。

[自动检查更新](docs/README.zh-CN.md#更新)默认关闭。

---

[使用指南](docs/README.zh-CN.md) · [全部操作](docs/actions.md) · [故障排查](docs/README.zh-CN.md#故障排查) · [版本下载](https://github.com/romansalin/zbs-mouse/releases) · [构建检查](https://github.com/romansalin/zbs-mouse/actions/workflows/checks.yml) · [反馈问题](https://github.com/romansalin/zbs-mouse/issues)
