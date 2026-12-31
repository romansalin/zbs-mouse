# 发布 ZBS Mouse 更新

[使用指南](README.zh-CN.md) · [English](publishing.md) · [Русский](publishing.ru.md) · 简体中文

[签名](#签名) · [在 GitHub 发布版本](#在-github-发布版本) · [准备更新列表](#准备更新列表) · [验证并发布](#验证并发布) · [Homebrew](#homebrew)

在 GitHub 发布版本后，用户即可下载 DMG 和 ZIP。只有当版本加入 `main` 分支的[签名更新列表](../updates/appcast.xml)后，应用才会提示更新。列表只收录标签格式为 `vMAJOR.MINOR.PATCH` 的稳定版本。每次发布都要递增版本号。

## 签名

使用维护者的 macOS 账户。“登录”钥匙串中应保存账户名为 `dev.romansalin.zbs-mouse` 的 Sparkle Ed25519 密钥。[Info.plist](../Resources/Info.plist) 中只能存放公钥。

加密备份私钥。切勿将私钥放入 Git、工作流日志或发布文件。丢失密钥可能导致用户需要手动重新安装。参阅 [Sparkle 签名指南](https://sparkle-project.org/documentation/publishing/)。

[CI](../.github/workflows/checks.yml) 使用临时签名并启用 Hardened Runtime。为载入内嵌的 Sparkle 框架，构建时使用了[库验证例外](../Resources/AdHoc.entitlements)。使用 Developer ID 构建时，将 `SIGN_IDENTITY` 设为证书名称，并单独完成 Apple 公证。此时库验证保持开启。Sparkle 和 Gatekeeper 各自独立验证。

## 在 GitHub 发布版本

如需在创建标签前测试更新，请将示例版本号替换为计划发布的版本，然后运行 `RELEASE_TAG=v1.2.3 Scripts/build.sh`。该命令会写入版本号并启用 Sparkle，不会创建 Git 标签或发布版本。运行 `swift test` 后，可执行 `Tests/Scripts/ReleaseTests.sh` 进行离线检查。

1. 在 Mac 上测试横向和纵向滚动、修饰键、触控板手势、焦点切换、睡眠唤醒和重新连接。
2. 测试暂停、切换语言、仅允许控制 Safari、拒绝授权和卸载。确认自动检查更新默认关闭，手动检查正常。
3. 准备公开发布后，推送指向已测试提交的版本标签。CI 检查通过后会自动发布版本。

CI 在推送和拉取请求时运行测试，验证通用版并保留构建产物 14 天。版本标签决定两个版本字段的值。以 `-alpha.N`、`-beta.N` 或 `-rc.N` 结尾的标签会生成预发布版本，其中 N 为正整数。这些版本到此为止。

在本地运行 `UNIVERSAL=1 Scripts/build.sh && Scripts/dmg.sh` 即可构建安装镜像。仅打包 DMG 时需要 Python 3.11 或更高版本。CI 会发布磁盘镜像和 `zbs-mouse-universal.dmg.sha256`，供用户手动安装。Sparkle 使用 ZIP，更新准备脚本会根据 `SHA256SUMS` 验证该文件。

## 准备更新列表

1. 从[同一发布版本](https://github.com/romansalin/zbs-mouse/releases)下载 `zbs-mouse-universal.zip` 和 `SHA256SUMS`。
2. 在下载文件夹中运行 `shasum -a 256 -c SHA256SUMS`。只有输出 `zbs-mouse-universal.zip: OK` 才能继续。
3. 测试刚下载的版本。若有问题，请修复后发布更高版本。切勿替换已经发布的 ZIP。
4. 在仓库根目录的同一个终端会话中运行以下命令。将示例标签和路径替换为已测试的版本标签和 ZIP 的绝对路径。

```sh
TAG=v1.2.3
ABSOLUTE_PATH_TO_ZIP="$HOME/Downloads/zbs-mouse-universal.zip"
swift package resolve && Scripts/prepare-update.sh "$TAG" "$ABSOLUTE_PATH_TO_ZIP"
```

[脚本](../Scripts/prepare-update.sh)在 `.build/artifacts` 中查找 Sparkle 工具，发现多个副本时会停止。它会核对已发布的校验和、应用签名、两种架构、版本、应用标识、更新列表地址和公钥。为压缩包和更新列表签名前，脚本还会[检查安全和隐私设置](../Scripts/update-checks.sh)，确保启用签名验证、关闭系统信息收集，并要求用户确认后才安装更新。

脚本会输出 `.build/update.XXXXXXXX/appcast.xml` 的实际路径。此时更新列表尚未发布。如果检查失败，请保留线上列表，解决问题后再试。

## 验证并发布

1. 检查生成的版本号、ZIP 的字节数和发布文件的完整地址。地址应以 `/releases/download/$TAG/zbs-mouse-universal.zip` 结尾，其中 `$TAG` 为实际标签。
2. 将检查过的文件原样复制到 `updates/appcast.xml`。任何编辑或重新格式化都会导致签名失效。
3. 在仓库根目录运行 `swift test`。如果内嵌公钥验签失败或应用标识不匹配，请停止发布。
4. 将验证过的更新列表发布到 `main` 分支。用户现在可以检查到更新。
5. 在已安装且集成 Sparkle 的旧版本中检查更新。推迟安装，确认当前应用仍正常运行。
6. 再次检查并确认更新。验证应用重新启动后，**关于 ZBS Mouse** 显示新的版本和构建号。

没有集成 Sparkle 的旧版本以及 Debug、Test 构建请参阅[手动安装](README.zh-CN.md#安装)。

## Homebrew

测试已发布的稳定版 ZIP 后，在[单独的 Homebrew 仓库中更新 cask](https://github.com/romansalin/homebrew-tap#publish-a-cask-update)。发布 GitHub 版本或 Sparkle 更新列表不会自动更新 tap。

公布 Homebrew 安装方式前，请在启用了 Gatekeeper 的 Mac 上测试首次启动。在**关于 ZBS Mouse** 中核对安装的版本。
