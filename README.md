<p align="center"><img src="assets/mark.png" width="72" height="72" alt=""></p>

<h1 align="center">HelloMark</h1>

<p align="center">专注写作的原生 Markdown 编辑器，文档以 .md 文件保存在本地。</p>

<p align="center"><strong>简体中文</strong> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.en.md">English</a> · <a href="README.ja.md">日本語</a></p>

<p align="center">
  <a href="#下载与安装"><strong>下载 2.0.0</strong></a> ·
  <a href="#从-1x-升级">从 1.x 升级</a> ·
  <a href="#常用快捷键">常用快捷键</a>
</p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/editor-dark.png">
  <img src="docs/images/editor-light.png" alt="HelloMark 在 macOS 中编辑摄影笔记，左侧是文件列表，中间是曝光参数表和 Python 代码，右侧是文档大纲。">
</picture>

## 下载与安装

**正在使用 1.x？** 安装前请先[导出草稿和偏好设置](#从-1x-升级)。已保存的 Markdown 文件可以直接打开。

| 平台 | 下载 | 安装说明 |
| --- | --- | --- |
| macOS · Apple Silicon | [DMG][dmg] · [ZIP][mac-zip] | 打开 DMG，将应用拖入「应用程序」。仅有临时签名，未经 Apple 公证。 |
| Windows · x64 | [EXE][exe] · [ZIP][win-zip] | EXE 为当前用户安装，ZIP 解压后即可运行。 |
| Linux · x64 | [DEB][deb] · [AppImage][appimage] · [tar.gz][tar] | 需要 glibc 2.39 或更高版本及图形桌面。 |

[最新版本与 SHA-256 校验文件][releases] · 在左下角的设置中可手动检查更新，或开启「启动时检查更新」。HelloMark 会验证 2.x 更新清单的签名和安装包的 SHA-256。

## 在同一页里写作

把 Markdown 文件拖进窗口，直接在排版后的正文里编辑。按 `⌘/` 或 `Ctrl+/` 切换到源码，两种视图共用撤销历史。

- 在**表格**里直接输入，按 `Tab` 换格。从电子表格粘贴多行数据时，表格会自动扩展。点进**代码块**，再点右上角的语言名称，可切换高亮语言或复制代码。
- 直接**粘贴截图**。首次保存新文档时，HelloMark 默认将图片放在文档旁的 `assets/` 目录，用相对路径引用。选中文字后粘贴网址即可创建链接。
- 从**文档大纲**跳到标题。进入专注模式后，按 `Esc` 即可恢复原来的侧栏布局。
- 在**文件栏**右键新建、重命名或移动文件。搜索整个文件夹时，结果也包含已打开文档中未保存的修改。
- 从右上角的「更多」导出可离线阅读的 **HTML**。macOS 可直接导出 PDF，Windows 和 Linux 使用浏览器打印为 PDF。

### 草稿和原文件

编辑时，HelloMark 在本地自动备份草稿。按 `⌘S` 或 `Ctrl+S` 才会写回原文件。保留草稿再退出，下次启动会恢复正文、选区和阅读位置。

其他程序修改了同一个文件时，如果你没有改动，文档会自动刷新。如果你还有未保存的修改，HelloMark 会保留当前内容，并提示你另存为副本。

## 常用快捷键

| 操作 | macOS | Windows / Linux |
| --- | --- | --- |
| 快速打开 | `⌘K` | `Ctrl+K` |
| 跳转到标题 | `⌘⇧K` | `Ctrl+Shift+K` |
| 搜索文件夹 | `⌘⇧F` | `Ctrl+Shift+F` |
| 切换源码 | `⌘/` | `Ctrl+/` |
| 进入或退出专注模式 | `⌘⇧Enter` | `Ctrl+Shift+Enter` |
| 切换浅色、深色和跟随系统 | `⌘⇧T` | `Ctrl+Shift+T` |
| 插入表格 | `⌘⌥T` | `Ctrl+Alt+T` |
| 插入代码块 | `⌘⌥C` | `Ctrl+Alt+C` |
| 导出 HTML | `⌘⇧E` | `Ctrl+Shift+E` |
| 导出 PDF | `⌘⇧P` | `Ctrl+Shift+P` |

## 从 1.x 升级

1. 保存正在编辑的文件，退出 1.x。下载并解压适用于 [macOS][export-mac]、[Windows][export-win] 或 [Linux][export-linux] 的导出助手。
2. 运行 **HelloMark Export**，选择「导出 1.x 数据」，将 JSON 备份保存在本机。备份含明文草稿和文件路径，请妥善保管，并保留原图片目录。
3. 手动安装 2.0，打开左下角的「设置 → 导入 1.x 数据」。选择「全部导入」可合并最近文件和收藏，并采用备份中的设置。只想找回草稿时，选择「仅恢复草稿副本」。

2.0 预览版使用独立的数据目录，请先把需要的草稿另存为文件。

## 从源码构建

HelloMark 使用 Rust 和 GPUI Kit 构建，按可见区域排版，文件夹搜索在后台运行。开发时请安装稳定版 Rust 和系统编译工具，在仓库根目录执行以下命令。

```sh
cargo run --release --locked
cargo test --release --locked --features verify
python3 scripts/package.py
```

打包需要 Python 3.10+，输出在 `release/`。Windows 需将 NSIS 的 `makensis` 加入 PATH。Linux 依赖见[构建流程](.github/workflows/desktop.yml)。[交互测试与性能记录](docs/verification.md)涵盖测试环境、方法和已知限制。

[MIT](LICENSE) · [Lucide](LICENSE-LUCIDE)

[releases]: https://github.com/lin-97/hello-mark/releases/latest
[dmg]: https://github.com/lin-97/hello-mark/releases/download/v2.0.0/HelloMark-2.0.0-macos-arm64.dmg
[mac-zip]: https://github.com/lin-97/hello-mark/releases/download/v2.0.0/HelloMark-2.0.0-macos-arm64.zip
[exe]: https://github.com/lin-97/hello-mark/releases/download/v2.0.0/HelloMark-2.0.0-windows-x64.exe
[win-zip]: https://github.com/lin-97/hello-mark/releases/download/v2.0.0/HelloMark-2.0.0-windows-x64.zip
[deb]: https://github.com/lin-97/hello-mark/releases/download/v2.0.0/HelloMark-2.0.0-linux-x64.deb
[appimage]: https://github.com/lin-97/hello-mark/releases/download/v2.0.0/HelloMark-2.0.0-linux-x64.AppImage
[tar]: https://github.com/lin-97/hello-mark/releases/download/v2.0.0/HelloMark-2.0.0-linux-x64.tar.gz
[export-mac]: https://github.com/lin-97/hello-mark/releases/download/v2.0.0/HelloMark-Export-1x-macos-arm64.zip
[export-win]: https://github.com/lin-97/hello-mark/releases/download/v2.0.0/HelloMark-Export-1x-windows-x64.zip
[export-linux]: https://github.com/lin-97/hello-mark/releases/download/v2.0.0/HelloMark-Export-1x-linux-x64.tar.gz
