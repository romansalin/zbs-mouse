# ZBS Mouse 使用指南

[主页](../README.zh-CN.md) · [English](README.md) · [Русский](README.ru.md) · 简体中文

[macOS](#macos) · [Windows](#windows) · [Linux](#linux) · [设置按键](#在-windows-和-linux-上设置按键)

[测试按键](#测试按键) · [设置 Safari](#在-safari-中新建标签页) · [权限](#权限) · [故障排查](#故障排查)

[配置方案](#添加或移除配置方案) · [映射规则](#配置) · [重命名按键](#重命名按键) · [自定义快捷键](#自定义快捷键) · [操作列表](actions.md)

[语言与登录设置](#语言与登录设置) · [菜单栏图标](#隐藏或恢复菜单栏图标) · [备份或编辑配置](#编辑配置文件)

[隐私](#隐私) · [更新](#更新) · [卸载](#卸载) · [从源码构建](#开发)

## 安装

选择 [macOS](#macos)、[Windows](#windows) 或 [Linux](#linux)。从[同一个版本的发布页](https://github.com/romansalin/zbs-mouse/releases)下载适合你电脑的软件包和校验文件。如果没有对应的文件，可以[从源码构建](#开发)。

在 Windows 和 Linux 上，64 位 ARM 处理器选 `arm64`，64 位 Intel 或 AMD 处理器选 `x64`。下文以 x64 为例。使用 ARM64 时，请将两个文件名中的 `x64` 都改成 `arm64`。如果校验值不一致，请停止安装。

### Windows

1. 下载 `zbs-mouse-windows-x64.zip` 和 `zbs-mouse-windows-x64.zip.sha256`。
2. 在下载目录中打开 PowerShell。运行以下命令。仅当结果为 `True` 时才继续。

```powershell
$actual = (Get-FileHash .\zbs-mouse-windows-x64.zip -Algorithm SHA256).Hash
$expected = (Get-Content .\zbs-mouse-windows-x64.zip.sha256 -Raw).Trim().Split(' ')[0]
$actual -match '^[0-9a-f]{64}$' -and $actual -eq $expected
```

3. 解压 ZIP，用普通用户身份运行 `zbs-mouse.exe`。使用[按键映射](#在-windows-和-linux-上设置按键)时，请保持窗口打开。

### Linux

1. 下载 `zbs-mouse-linux-x64.tar.gz` 和 `zbs-mouse-linux-x64.tar.gz.sha256`。
2. 在下载目录中运行以下命令。校验通过后，命令会将文件解压到新目录并启动应用。

```sh
sha256sum -c zbs-mouse-linux-x64.tar.gz.sha256 &&
    mkdir zbs-mouse-app &&
    tar -xzf zbs-mouse-linux-x64.tar.gz -C zbs-mouse-app &&
    ./zbs-mouse-app/zbs-mouse
```

发布包需要 glibc 2.39 或更高版本。如果 glibc 版本较旧或系统使用其他 C 库，请[在本机构建](development.md#build-and-test)。先检查 [Linux 鼠标权限](#linux-鼠标权限)，再[设置按键](#在-windows-和-linux-上设置按键)。

### macOS

ZBS Mouse 支持搭载 Apple 芯片或 Intel 处理器、运行 macOS 14 或更高版本的 Mac。GitHub 发布版采用临时签名，未经 Apple 公证。如果 Gatekeeper 阻止启动，可以[检查源码后在本机构建](#开发)。

全新安装时默认启用[登录时打开](#语言与登录设置)。升级会保留原来的设置。

#### 使用磁盘映像安装

1. 从 [GitHub 发布页](https://github.com/romansalin/zbs-mouse/releases)下载同一版本的 `zbs-mouse-universal.dmg` 和 `zbs-mouse-universal.dmg.sha256`。如果该版本只有 ZIP，请按下方步骤安装。
2. 在“终端”中进入保存这两个文件的文件夹，运行 `shasum -a 256 -c zbs-mouse-universal.dmg.sha256`。
3. 只有看到 `zbs-mouse-universal.dmg: OK` 才能继续。否则，请重新下载这两个文件。
4. 打开 DMG，在访达中将 **ZBS Mouse** 拖到**应用程序**文件夹。
5. 推出磁盘映像，从“应用程序”打开 ZBS Mouse。

#### 使用 ZIP 安装

1. 从 [GitHub 发布页](https://github.com/romansalin/zbs-mouse/releases)下载同一版本的 `zbs-mouse-universal.zip` 和 `SHA256SUMS`，放在同一文件夹中。
2. 解压前请先校验 ZIP 文件。如果校验失败，请停止安装，重新下载这两个文件。

   <details>
   <summary>如何在“终端”中校验 ZIP 文件（SHA-256）</summary>

   在“终端”中进入保存这两个文件的文件夹，运行以下命令。

   ```sh
   shasum -a 256 -c SHA256SUMS
   ```

   确认输出为 `zbs-mouse-universal.zip: OK`。校验和可以帮助发现文件损坏或版本不匹配，无法验证发布者的身份。

   </details>

3. 解压 ZIP，将 `ZBS Mouse.app` 移到 `/Applications` 或 `~/Applications`。
4. 从该文件夹打开 ZBS Mouse。

## 在 Windows 和 Linux 上设置按键

1. 打开 ZBS Mouse。在 Linux 上选择设备。在 Windows 上，**所有 Windows 鼠标**中的设置对每只鼠标都生效。
2. 在**所有应用**中找到**按下滚轮**，选择**新建标签页**。
3. 单击**保存并启动**。如果规则已保存，单击**启动**。等待窗口显示**运行中 · 停止后可编辑**。
4. 切换到浏览器，在页面空白处按下滚轮。应该会打开一个新标签页。
5. 编辑规则前先单击**停止**。单击**保存**只会保存更改。关闭窗口会停止映射。

Windows 支持中键、按键 4 和 5，以及设备报告的分步横向滚动。Linux 还支持按键 6 到 8。用 [`probe` 命令](development.md#configuration-and-cli)可以确认按键编号。

**在 Wayland 上，单击之前请松开所有修饰键。** 当前配置对所有窗口生效，包括设置窗口。按住 Shift 可能使 Ctrl+W 变成 Ctrl+Shift+W，导致整个窗口关闭。

Linux 按美式键盘的物理键位发送快捷键。例如，在德语 QWERTZ 布局中，**撤销**可能会发送 Ctrl+Y。请先在临时文档中测试。

## 测试按键

**macOS**

无需授权即可测试鼠标。测试前请退出其他鼠标映射工具。

1. 点按菜单栏中的鼠标图标，选择**鼠标配置…**。如果图标已隐藏，请通过聚焦搜索打开 ZBS Mouse。
2. 在配置窗口顶部选择鼠标。
3. 将指针移到该窗口内。按下鼠标滚轮或附加按键，或者横向滚动一格。

对应的行会短暂高亮显示，鼠标名称下方会出现按键名称或滚动方向。这表示 ZBS Mouse 已识别输入。要确认应用能收到快捷键，请[试着在 Safari 中新建标签页](#在-safari-中新建标签页)。

ZBS Mouse 会显示设备报告的[按键 3 至 32](https://developer.apple.com/documentation/coregraphics/cgmousebutton) 及分步横向滚动。应用还会为此型号记住在配置窗口中识别到的附加按键。部分接收器可能会报告鼠标上没有的按键。

[没有显示按键名称？](#故障排查)

## 重命名按键

在 Windows 和 Linux 上，修改前请单击**停止**，重命名或还原名称后单击**保存**。macOS 会立即保存更改。

1. 点按按键旁的铅笔图标。
2. 输入**按键名称**。
3. 点按**应用**。

这只鼠标的所有配置都会同时显示新名称和原标签。在 Windows 上，名称适用于所有鼠标。

如需还原，请点按铅笔图标，然后选择**恢复默认名称**。映射会保留。

## 在 Safari 中新建标签页

1. 在侧栏中选择 **Safari**。如果列表中没有 Safari，点按**添加应用**并选择 Safari。
2. 将**同时按住**设为**无**。
3. 在**按下滚轮**一行选择**标签页 → 新建标签页**。也可以使用其他已识别的按键。
4. 如果配置中显示权限提示，请[允许控制 Safari](#权限)。
5. 切换到 Safari，将指针移到网页空白处，按一次该键。

此时应该只打开一个新标签页。要[恢复通用规则](#配置)，请选择**沿用所有应用的设置**。如需保留按键原有功能，即使有通用规则也不执行，请选择**系统默认**。

## 权限

### Windows 权限

请用普通用户身份运行 ZBS Mouse。[Windows](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-sendinput) 可能阻止向以管理员身份运行的应用发送快捷键。先在普通浏览器窗口中测试。

### Linux 鼠标权限

请用普通用户身份运行 ZBS Mouse。应用需要读取 `/dev/input` 下选定的鼠标。映射时还需要读写 `/dev/uinput`。uinput 允许进程向整个系统发送输入事件。请避免授予所有输入设备的访问权限。

[检查单个鼠标的权限](development.md#linux-device-access)，然后单击**刷新**。应用会排除实体数位板、触控板和键盘鼠标共用的输入节点。断开鼠标连接后映射会停止。重新连接、刷新列表，然后再次选择鼠标。

### macOS 权限

打开**鼠标配置…**，选择目标应用并分配操作。**所有应用**用于设置通用规则，无法在这里请求权限。即使不授权，也可以[测试按键](#测试按键)。

#### macOS 27.3 及更高版本

对于应用内的操作，只需授权你要控制的应用。如果在**所有应用**中设置了**新建标签页**，但只授权了 Safari，按键就只会在 Safari 中打开新标签页。选择配置不会授予权限。

1. 如果看到**请求访问权限**，请点按它。
2. 在 macOS 对话框中点按**选取 App**。只选取需要 ZBS Mouse 控制的应用。

**如果没有弹出对话框**，请手动检查权限。绕过系统保护会授予应用控制整台 Mac 的权限。要限制范围，请使用**选取 App**。

1. 在权限提示中点按**在访达中显示**，找到正在运行的 ZBS Mouse 副本。
2. 打开**系统设置… → 隐私与安全性 → 系统与 App 保护覆盖**。
3. 如果列表中没有这个副本，请点按 **+** 添加它。点按**选取 App**，选择目标应用。
4. 如需更改已选的应用，请点按 ZBS Mouse 旁边的信息按钮 (ⓘ)，修改列表后点按**完成**。

如果之前已允许 ZBS Mouse 控制整台 Mac，请点按 **−** 移除该条目，再点按 **+** 重新添加。收到提示时只选取需要控制的应用。[查看 Apple 的权限说明](https://support.apple.com/zh-cn/149699)。

#### 更早的 macOS 版本

打开**系统设置 → 隐私与安全性 → 辅助功能**。只有在接受系统级控制权限的情况下，才为 ZBS Mouse 启用访问权限。

#### 在 macOS 中切换桌面

macOS 通过调度中心处理 ⌃← 和 ⌃→。即使在特定应用的配置中设置这两个快捷键，ZBS Mouse 也需要控制整台 Mac 的权限才能发送它们。只授权访达无法切换桌面。如果仅授权了指定应用，映射到这两个快捷键的按键会保留原有功能。已授权应用中的其他映射仍然有效。

1. 确认至少有两个[桌面](https://support.apple.com/zh-cn/guide/mac-help/-mh14112/mac)，并且能用键盘上的 Control + ← 和 Control + → 切换。
2. 如果愿意授予更大的权限，在 macOS 27.3 及更高版本中打开**系统设置 → 隐私与安全性 → 系统与 App 保护覆盖**。点按 **+** 添加正在运行的 ZBS Mouse 副本，然后选取**绕过系统保护**。如果列表中已有仅限指定应用的条目，先点按 **−** 移除。你可以随时[改回只授权指定应用](#macos-273-及更高版本)。
3. 在**所有应用**中，将**同时按住**设为**无**。
4. 在每个侧键的菜单中选择[**自定义快捷键…**](#自定义快捷键)，再分别设置为 ⌃← 和 ⌃→。
5. 点按桌面，再试用这两个按键。如果相应方向有相邻桌面，macOS 就会切换到该桌面。

应用配置仍然优先。如果在 Safari 配置中为这两个按键设置了**后退**和**前进**，它们在 Safari 中仍会切换网页。若要在 Safari 中也切换桌面，请为两个按键分别选择**沿用所有应用的设置**。

#### 检查授权结果

切换到目标应用，按一下鼠标按键。如果只授权控制 Safari，其他应用的配置中仍可能显示警告，这是正常的。如果已授权的应用仍有警告，请退出并重新打开同一个 ZBS Mouse 副本。移动、重新构建或更新应用后，可能需要重新授权。

## 配置

**所有应用**提供默认操作。应用配置只会覆盖相同按键和修饰键的规则。在 macOS 上，通用规则只对已授权的应用生效。Windows 上所有鼠标共用配置。在 macOS 和 Linux 上，厂商标识和产品标识都相同的鼠标共用设置。

**沿用 · 拷贝**表示该操作来自**所有应用**。如果这一行显示**系统默认**，打开菜单查看勾选项，即可确认该按键是沿用通用规则，还是始终保留原有功能。

### 按住 Option 并按下滚轮拷贝，iTerm2 除外

1. 选择**所有应用**，将**同时按住**设为 **⌥**（Option）。
2. 在**按下滚轮**一行选择**编辑 → 拷贝**。
3. 在侧栏中选择 **iTerm2**。它也可能显示为 **iTerm**。
4. 为同一组合选择**系统默认**。

在已授权的应用中选中文字，按住 Option 并按下滚轮。粘贴文字以验证结果。在 iTerm2 中，同一组合仍执行原来的操作。

| 要在单个应用中实现的效果 | 选择 |
| --- | --- |
| 重新使用**所有应用**中的规则 | **沿用所有应用的设置** |
| 即使有通用规则也保留原有功能 | **系统默认** |
| 忽略该输入 | **禁用按键** |

### 自定义快捷键

1. 选择鼠标和应用配置。如果看得到修饰键选项，选择**无**或一个修饰键。
2. 在按键菜单中选择**自定义快捷键…**。
3. 选择按键和修饰键。要打开 VS Code 的命令面板，macOS 用 ⇧⌘P，Windows 和 Linux 用 Ctrl+Shift+P。
4. 若要重复使用快捷键，请填写**操作名称（可选）**。
5. 单击**应用**。在 Windows 和 Linux 上再单击**保存并启动**。切换到目标应用测试按键。

在 macOS、Windows 和 X11 上，每个按键有一个默认操作，每个修饰键还可以分别指定一个操作。同时按住两个或更多修饰键时，按键保持原有行为。在 Windows 和 X11 上，发送的快捷键必须包含按住的修饰键。在 Wayland 上仅使用默认操作。

打开另一个按键的操作列表，在**我的操作**下选择已保存的快捷键。点按名称旁的铅笔图标，可更新此配置中使用该操作的所有按键。删除操作后，按键仍保留原来的快捷键。移除配置方案会同时删除其中的操作和映射。

[所有按键、操作和快捷键](actions.md)

### 添加或移除配置方案

在 Windows 和 Linux 上，单击**添加应用**，输入名称，然后单击**应用**。

| 系统 | 输入内容 | 配置的选择方式 |
| --- | --- | --- |
| Windows | 可执行文件名，例如 `firefox.exe` | 根据前台应用选择，不区分大小写 |
| Linux 和 X11 | 运行 `xprop WM_CLASS`，单击目标窗口，复制第二个引号内的字符串，保留大小写 | 根据活动窗口或 X11 输入焦点选择 |
| Linux 和 Wayland | 任何名称，例如 `编辑器` | 单击**启动**前手动选择 |

在 Windows 和 X11 上，勾选**始终使用此配置**即可让所选配置对所有窗口生效。如果设置了应用配置，但 X11 无法识别应用，按键会保留原有行为。固定配置或仅使用**所有应用**时无需识别应用。

要移除应用配置，请选中它，单击 **−**，然后选择**移除**。这会删除其中的映射和命名操作。最后保存更改。

**macOS**

首次识别某一型号的鼠标时，ZBS Mouse 会为已安装的 Safari、Google Chrome 和 iTerm2 创建配置方案。如果创建时已识别出横向滚动功能，左右滚动就可以在这些应用中切换标签页。

- 要添加后来安装的应用，请点按**添加应用**并选择对应的 `.app` 文件。其他应用默认沿用通用规则。
- **移除配置方案会删除其中的自定义规则。** 选中配置方案，点按 **−**，然后选择**移除**。通用规则立即生效。重新添加时只会恢复适用的预设。

## 语言与登录设置

在 Windows 和 Linux 上，打开**设置… → 通用 → 语言**即可更改语言。macOS 还提供登录和菜单栏图标设置。

**macOS**

从侧栏或菜单栏打开**设置… → 通用**，即可更改**语言**或**登录时打开**选项。

全新安装后，首次从 `/Applications` 或 `~/Applications` 启动时，ZBS Mouse 会向 macOS 申请添加登录项，只申请一次。如果已有配置文件，升级会保留原来的登录设置。

如果 macOS 要求批准，请打开**登录时打开**，然后在登录项中允许此应用。如果开关不可用，请从“应用程序”文件夹打开已安装的副本。调试版不会自动注册登录项。

### 隐藏或恢复菜单栏图标

1. 通过聚焦搜索或“应用程序”打开 ZBS Mouse。
2. 在侧栏中点按**设置…**。
3. 在**通用**中打开或关闭**在菜单栏中显示图标**。

默认显示图标。隐藏图标后，映射仍然有效。

通过聚焦搜索重新打开 ZBS Mouse。在 **设置…** 中可以暂停映射、检查更新或退出。

## 编辑配置文件

打开**设置… → 配置文件**查看实际路径。在 macOS 上，更改会立即保存。在 Windows 和 Linux 上，备份前先停止映射并保存更改。

| 系统 | 默认文件 | 如何查找 |
| --- | --- | --- |
| macOS | `~/.config/zbs-mouse/config.json` | **在访达中显示** |
| Windows | `%APPDATA%\zbs-mouse\config.json` | **显示配置文件** |
| Linux | `$XDG_CONFIG_HOME/zbs-mouse/config.json`，通常为 `~/.config/zbs-mouse/config.json` | **显示配置文件** |

把 `config.json` 复制到备份目录。要恢复配置，请退出 ZBS Mouse，用备份替换当前文件，然后重新打开应用。在 Windows 和 Linux 上，语言和更新偏好另存为同一目录中的 `config.json.preferences.json`。

运行旧版本前，请恢复兼容的备份。0.2.1 无法读取已保存的附加按键和自定义按键名称，0.1.0 无法读取命名操作。

### 手动编辑 JSON

在 Windows 和 Linux 上，先停止映射并保存更改。编辑文件时，请勿同时在应用内更改映射。

1. 保留自己文件中的[鼠标标识和配置键名](actions.md#json)。[示例](config.example.json)中的 `046d:b03e` 仅代表一种鼠标型号。
2. 在 `profiles` 下保留 `*` 作为通用配置。为应用设置例外时，使用[对应系统的标识符](actions.md#json)。
3. 保存文件。继续在应用内编辑之前，在**设置… → 配置文件**中点按**重新加载配置**。
4. 在鼠标配置窗口检查修改过的那一行。

如果磁盘上的文件已改变，编辑器会拒绝覆盖。重新载入前请保留两个版本。在 macOS 上，保存或重新载入失败会暂停映射。修复文件或恢复备份，然后重新载入。如果应用无法启动，请修复文件后再次打开应用。

## 故障排查

| Windows 和 Linux | 检查方法 |
| --- | --- |
| Linux 未列出鼠标 | 检查[权限](#linux-鼠标权限)，然后单击**刷新**。必要时重新连接设备。 |
| 在 Windows 应用中无效 | 在未使用管理员权限的窗口中测试。核对可执行文件名和**始终使用此配置**选项。 |
| Linux 选错配置 | 在 X11 上检查 `WM_CLASS` 的第二个值。在 Wayland 上，停止映射，选择配置并重新启动映射。 |
| 无法编辑按键 | 单击**停止**，等待映射结束。 |
| 无法横向滚动 | [检查系统收到的事件](development.md#configuration-and-cli)。虚拟鼠标可能无法传递滚轮倾斜事件。 |

**macOS**

| 现象 | 检查方法 |
| --- | --- |
| 菜单栏中没有图标 | 通过聚焦搜索打开 ZBS Mouse，然后[恢复图标](#隐藏或恢复菜单栏图标)。 |
| 没有显示按键名称 | 确认选中了正确的鼠标。重新连接后，松开所有修饰键再按一下。部分厂商专属按键不会向 macOS 发送事件。 |
| 已识别按键，但操作无效 | 检查**已启用**、修饰键和[应用权限](#权限)。如果已暂停，请点按**恢复**。用键盘测试界面显示的快捷键，必要时[自定义快捷键](#自定义快捷键)。 |
| 无法启用鼠标事件处理 | 切换到所选应用重试。如果 macOS 拒绝访问，鼠标保留原有行为。 |
| 横向滚动方向相反 | 点按**已启用**旁的滑块图标，切换**反转横向滚动方向**。 |
| 一次跳过多个标签页 | 暂停其他 ZBS Mouse 实例。如果终端正在执行 `run`，请按 Ctrl+C 停止。如果当前应用已暂停，请点按**恢复**。横向滚动一格。如果使用可倾斜的滚轮，向一侧拨一下就松开。 |
| 横向滚动无法切换标签页 | 检查应用配置中的**向左滚动**和**向右滚动**，必要时分别设为**上一个标签页**和**下一个标签页**。试着只沿水平方向滚动一格。平滑滚动和斜向滚动保留原有功能。 |
| 两只鼠标共用配置 | 厂商和产品标识相同的鼠标共用一组配置方案。 |

在菜单栏或 **设置…** 中选择**暂停映射**可临时停用所有映射。**关于 ZBS Mouse** 显示构建版本。点按 **反馈问题…** 可打开 GitHub。请注明 macOS 版本、鼠标型号、目标应用和按键测试结果。

## 隐私

**macOS**

ZBS Mouse 读取设备标识并识别前台应用。它只处理该进程的滚动和鼠标附加按键事件，从事件中读取修饰键状态，并将应用内的快捷键发送给同一进程。只有 [⌃← 和 ⌃→](#在-macos-中切换桌面) 会在获得系统事件发送权限后直接发送给 macOS。

**Windows**

启用映射时，[底层鼠标钩子](https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-msllhookstruct)接收整个桌面的鼠标事件。事件中没有来源鼠标的标识符。应用通过 Raw Input 查询可用按键，匹配配置时会检查前台应用的可执行文件名。

**Linux**

ZBS Mouse 通过 evdev 读取指定设备，通过 [uinput](https://docs.kernel.org/input/uinput.html) 转发常规输入。在 X11 上，应用可以根据窗口类识别前台程序。在 Wayland 上，你需要自己选择配置。

在 Windows 和 X11 上，应用在处理鼠标操作时检查修饰键状态，不安装全局键盘钩子。

应用不监听键盘，不读取剪贴板，不录屏，不启动服务器，也不发送使用统计信息。配置文件包含设备名称和标识、额外识别的按键、自定义按键名称、应用标识和映射。分享前请检查这些信息。

[权限检查](../crates/zbs-mouse/src/macos/access.rs) · [设备识别](../crates/zbs-mouse/src/macos/hardware.rs) · [鼠标事件处理](../crates/zbs-mouse/src/macos/engine.rs) · [更新设置](../Resources/Info.plist) · [Windows](../crates/zbs-mouse/src/windows) · [Linux](../crates/zbs-mouse/src/linux)

## 更新

ZBS Mouse 只提供[稳定版更新](../updates/appcast.xml)。每日自动检查默认关闭。如需开启，请选择**设置… → 更新 → 自动检查更新**。即使开启自动检查，下载前仍需你确认。

**Windows 和 Linux**

在发布版中打开**设置… → 更新**，单击**检查更新…**。系统的 `curl` 会下载带签名的版本列表。如果有更新的稳定版本，单击**打开发布页面**。下载并校验适合系统的压缩包，退出 ZBS Mouse，然后替换应用文件。配置保留在原目录。

应用打开时，每天最多自动检查一次。构建时未设置 `RELEASE_TAG` 的版本无法检查更新。

**macOS**

1. 在菜单栏或**设置… → 更新**中选择**检查更新…**。
2. 如果 Sparkle 提供新版本，请选择立即安装或稍后再更新。
3. 下载完成后，请按照提示重新启动应用。

**菜单里没有更新选项？** 如果**关于 ZBS Mouse**中显示**本地构建**，则应用内更新已停用。请[安装发布版](#安装)或[从发布标签构建](#开发)。

检查更新时，GitHub 会收到 IP 地址和用户代理信息。ZBS Mouse 不发送系统概况、鼠标事件或设置。Windows 和 Linux 版会验证版本列表的签名。macOS 上的 Sparkle 会在安装前验证更新签名。

## 卸载

**Windows 和 Linux**

停止映射，关闭窗口并删除解压的文件。在 Linux 上，请撤销为测试授予的[临时权限](development.md#linux-device-access)。

**macOS**

1. 关闭**设置… → 通用 → 登录时打开**。
2. 在菜单栏或 **设置…** 中选择**退出 ZBS Mouse**。
3. 在[系统设置](#权限)中撤销授权。
4. 将应用移到废纸篓。

[配置文件](#编辑配置文件)会保留在磁盘上。确定不再需要配置方案后，可以单独删除该文件。

## 开发

[zbs-core](../crates/zbs-core/src) 负责验证配置并为鼠标事件选择操作。[zbs-mouse](../crates/zbs-mouse/src) 为三个平台提供命令行工具和 [Slint 编辑器](../crates/zbs-mouse/ui)。[macOS 模块](../crates/zbs-mouse/src/macos) 使用 AppKit、IOKit 和 Quartz 识别设备、检查权限、管理菜单栏和处理指定进程的鼠标事件。

[在 Windows 和 Linux 上构建和测试](development.md#build-and-test) · [在 Mac 上交叉构建](development.md#cross-build-from-a-mac) · [命令行](development.md#configuration-and-cli)

### 构建 macOS 应用

构建需要 macOS SDK 和包含 Cargo 的稳定版 Rust。本机构建无需 Apple 开发者账号。[安装脚本](../Scripts/setup-sparkle.sh) 首次运行时会下载指定版本的 Sparkle，并验证 SHA-256 校验和。

在仓库根目录逐条运行以下命令。每条命令成功后再继续。

```sh
Scripts/test.sh
Scripts/build.sh
open ".build/ZBS Mouse.app"
```

Cargo 会编译可执行文件。脚本将它与资源和 Sparkle 一起打包，验证签名并输出 `Built` 和应用路径。请打开 `.app` 包，以应用自身的身份[测试按键](#测试按键)。

要构建通用版本，请先执行一次 `rustup target add aarch64-apple-darwin x86_64-apple-darwin`，然后运行 `UNIVERSAL=1 Scripts/build.sh`。

如需在应用内检查更新，请确保工作区没有本地更改，并且当前提交恰好对应一个符合要求的发布标签。从源码压缩包、未打标签的提交或有本地更改的仓库构建的版本需要手动更新。

<details>
<summary><a name="在-vs-code-中调试"></a>在 VS Code 或“终端”中调试</summary>

测试鼠标前请退出正式版。调试版有独立的权限、语言偏好和配置文件 `~/.config/zbs-mouse-debug/config.json`。

在 VS Code 中安装 rust-analyzer 和 LLVM LLDB DAP。打开仓库文件夹，在**运行和调试**中选择 **ZBS Mouse · Debug app**，然后按 F5。也可以在仓库根目录运行以下命令。

```sh
Scripts/build.sh debug && open ".build/ZBS Mouse Debug.app"
```

要为调试版[授予权限](#权限)，在文件选择窗口按 ⇧⌘G，输入隐藏文件夹 `.build` 的完整路径。

</details>

<details>
<summary><a name="检查调试版权限"></a>检查调试版权限</summary>

构建调试版并打开 Safari，然后在仓库根目录运行以下命令。

```sh
Scripts/check-access.sh com.apple.Safari
```

脚本通过 Launch Services 以调试版的身份检查权限，无需请求授权，也不会发送输入事件。直接运行可执行文件可能显示“终端”的权限。

- `Target access: true` 表示允许控制 Safari。
- `Event posting` 是通用检查。即使结果为 `false`，单个应用的权限仍可能生效。
- `Mouse tap: enabled` 表示 macOS 允许为该进程启用鼠标事件处理。请另外[在 Safari 中验证操作](#在-safari-中新建标签页)。

</details>

[供维护者参考的发布指南（英文）](../.agents/skills/zbs-mouse-release/SKILL.md#release-zbs-mouse) · [Sparkle 许可证](Sparkle-LICENSE.txt)
