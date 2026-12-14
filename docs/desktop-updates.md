# 桌面版在线更新

HelloMark 默认在每次启动时通过 [Tauri Updater](https://v2.tauri.app/plugin/updater/) 在后台检查一次 GitHub Releases 的[稳定版清单](https://github.com/lin-97/hello-mark/releases/latest/download/latest.json)。可在「设置」关闭自动检查，随时从「更多 → 检查更新」手动操作。浏览器预览不启用该功能。

检测到新版本后，侧栏底部「设置」右侧会出现蓝色向上箭头。悬停可查看版本号，点击打开「在线更新」，选择「下载更新」。下载期间可以继续编辑。当前文档有未保存内容时，请先返回编辑器保存，再打开「在线更新」选择「安装并重启」。更新包签名和签名绑定的版本号都必须通过校验。Windows 由安装程序接管重启，macOS 和 Linux 安装后由应用发起重启。DEB 安装时系统可能要求管理员授权。

## 发布稳定版

1. 保持仓库根目录的 `package.json`、`package-lock.json` 和 `src-tauri/` 下的 `tauri.conf.json`、`Cargo.toml`、`Cargo.lock` 版本同步。先在 `dev` 验证，再将发布提交合并到 `main`。
2. 在发布提交上推送与版本号一致的正式标签，格式为 `v主版本.次版本.修订号`。普通分支的测试包不使用签名密钥。
3. [桌面流水线](../.github/workflows/desktop.yml) 构建安装包，签署更新文件，合并各平台清单并用客户端公钥复核签名。全部成功后创建 GitHub Release 草稿。
4. 核对附件及版本，填写发布说明。确认后发布为最新正式版。草稿和预发布版不进入稳定更新通道。公开发布后，在旧版客户端检查并完成一次真实升级。

| 安装环境 | 清单键 | 更新文件 |
| --- | --- | --- |
| macOS Apple Silicon | `darwin-aarch64` | `HelloMark.app.tar.gz` |
| Windows x64 | `windows-x86_64` | `*-setup.exe` |
| Debian / Ubuntu x64 | `linux-x86_64-deb` | `*.deb` |
| Linux AppImage x64 | `linux-x86_64-appimage` | `*.AppImage` |

DMG 用于首次安装。每个更新文件都有对应的 `.sig`，清单包含签名内容和固定版本的下载链接。构建后可在附件目录运行 `shasum -a 256 -c SHA256SUMS.txt` 校验完整性。

## 签名与兼容性

- [Actions Secrets](https://docs.github.com/en/actions/how-tos/write-workflows/choose-what-workflows-do/use-secrets) 中保存 `TAURI_SIGNING_PRIVATE_KEY` 和 `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`。公钥在 `src-tauri/tauri.conf.json`。保管好密钥备份，避免将私钥、口令写入仓库或发布附件。更换公钥后旧客户端将无法验证新签名。
- Tauri 更新签名校验下载内容和版本。macOS 另通过 `tauri.macos.conf.json` 对完整应用执行 ad hoc 签名。发布前，从 DMG 和更新压缩包分别取出应用，执行 `codesign --verify --deep --strict --verbose=2 HelloMark.app`，并比对主程序。任何一项失败都应停止发布。
- ad hoc 签名仅用于应用完整性检查。要让 macOS 验证发布者，还需配置 [Developer ID Application 签名和 Apple 公证](https://v2.tauri.app/distribute/sign/macos/)。Windows 发布者证书也需单独配置。
- v1.0.0 没有更新功能。该版本和无法启动 v1.1.0 的 Mac 用户需手动安装 v1.1.1 或更新版本。
