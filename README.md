<p align="center"><img src="docs/images/hellomark.png" width="72" height="72" alt=""></p>

<h1 align="center">HelloMark</h1>

<p align="center">
  <strong>为专注写作打造的高性能 Markdown 编辑器</strong><br>
  在极简界面中直接编辑排版后的正文，文档以 .md 文件保存在本地。
</p>

<p align="center"><strong>简体中文</strong> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.en.md">English</a> · <a href="README.ja.md">日本語</a></p>

<p align="center">
  <a href="#下载与安装"><strong>下载 2.0.4</strong></a> ·
  <a href="#hellomark-2x">2.x 特点</a> ·
  <a href="#性能实测">性能实测</a> ·
  <a href="#从-1x-升级">从 1.x 升级</a> ·
  <a href="#常用快捷键">常用快捷键</a>
</p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/editor-dark.png">
  <img src="docs/images/editor-light.png" alt="HelloMark 在 macOS 中编辑摄影笔记，左侧是文件列表，中间是曝光参数表和 Python 代码，右侧是文档大纲。">
</picture>

## HelloMark 2.x

HelloMark 从 1.x 的 Tauri 和 CodeMirror 6 迁移到 **Rust 和 GPUI Kit**，重写了桌面界面和编辑器内核。输入、排版和绘制都在原生窗口里完成。你可以继续使用原来的 Markdown 文件和图片目录。

按 `⌘⇧Enter`（Windows 和 Linux 用 `Ctrl+Shift+Enter`）进入**专注模式**，隐藏文件栏、大纲和状态栏。按 `Esc` 恢复原来的布局，文字选区也会保留。代码块的语言菜单只在编辑该代码块时出现。

### 从 1.x 到 2.x

| 写作场景 | 1.x（1.6.1） | 2.x（2.0.0） |
| --- | --- | --- |
| 编辑表格 | 聚焦后切换到单行输入框 | 直接在单元格里写，行内格式随输入更新 |
| 查找刚写的句子 | 文件夹搜索读取磁盘上已保存的内容 | 已打开的文件按当前编辑内容搜索，保存前也能定位 |
| 同时写几篇文章 | 自动备份当前文档的一份草稿 | 分别备份多篇文档，重启后恢复各自的选区和阅读位置 |
| 在 Mac 上导出 PDF | 在打印对话框中另存为 PDF | 从编辑器直接导出 A4 PDF |

## 性能实测

写长文时，HelloMark 只对屏幕上可见的内容及附近段落排版，滚动时再加载后面的图片。文件夹搜索在后台运行。

在 Apple M5（16 GiB，macOS 27.0.1）上，2.0.0 打开 **1 MB** 和 **10 MB** 混合排版文档的首屏绘制耗时中位数分别为 **15.4 ms** 和 **31.9 ms**。每个文件测量 10 次，从发起打开到 CPU 生成首屏绘制指令。

下表是同一台 Mac 上单字符插入的 P95 耗时，即 95% 的插入操作在这个时间内完成。

| 输入位置 | 1.6.1 · 命令到浏览器同步布局 | 2.0.0 · 输入事件到原生绘制指令 |
| --- | ---: | ---: |
| 20 节文档首段 | 1.910 ms | 0.228 ms |
| 350 节文档首段 | 2.470 ms | 0.214 ms |
| 20 行表格首行 | 2.230 ms | 0.151 ms |
| 1,000 行表格首行 | 2.780 ms | 0.136 ms |

两个版本的计时终点和表格编辑方式不同。以上数据反映各自的编辑处理开销，不含屏幕显示时间，无法直接换算为提速倍数。[另见 2.0 候选版的 macOS 输入与画面呈现记录](docs/verification.md#rc3-中的-macos-输入)

## 下载与安装

**正在使用 1.x？** 安装前请先[导出草稿和偏好设置](#从-1x-升级)。已保存的 Markdown 文件可以直接打开。

| 平台 | 下载 | 安装说明 |
| --- | --- | --- |
| macOS · Apple Silicon | [DMG][dmg] · [ZIP][mac-zip] | 打开 DMG，将应用拖入「应用程序」。仅有临时签名，未经 Apple 公证。 |
| Windows · x64 | [EXE][exe] · [ZIP][win-zip] | EXE 为当前用户安装，ZIP 解压后即可运行。 |
| Linux · x64 | [DEB][deb] · [AppImage][appimage] · [tar.gz][tar] | 需要 glibc 2.39 或更高版本及图形桌面。 |

[最新版本与 SHA-256 校验文件][releases] · 在左下角的设置中可手动检查更新，或开启「启动时检查更新」。HelloMark 会验证 2.x 更新清单的签名和安装包的 SHA-256。

如果 2.0.0 至 2.0.3 一直检查失败，请先保存文档，再从上表手动安装 2.0.4。新版直接读取 GitHub 的签名清单，检查进度和结果都显示在「设置 → 更新」中。

## 在同一页里写作

把 Markdown 文件拖进窗口，直接在排版后的正文里编辑。按 `⌘/` 或 `Ctrl+/` 切换到源码，两种视图共用撤销历史。

- 选中文字后，可用浮动工具栏或右键菜单调整格式、编辑链接。在**设置 → 编辑与文件**里可关闭浮动工具栏。
- 默认正文为 15 px、1.6 倍行高。在**设置 → 排版**调整字体、字号、行高、段间距和正文宽度。在**设置 → 代码块**调整代码字号和行高、显示或隐藏行号。开启「始终使用深色代码块」后，浅色正文也可搭配深色代码块。支持 Java、SQL、JavaScript、TypeScript、Python、Rust 和 JSON 高亮。
- 在**表格**里直接输入，按 `Tab` 换格。从电子表格粘贴多行数据时，表格会自动扩展。点进**代码块**，右下角可分别复制代码和切换高亮语言。
- 直接**粘贴截图**。首次保存新文档时，HelloMark 默认将图片放在文档旁的 `assets/` 目录，用相对路径引用。选中文字后粘贴网址即可创建链接。
- 网络图片进入视口时会向图片所在网站发起请求。可在**设置 → 编辑与文件**中关闭「加载网络图片」。
- 拖动文件栏右边缘调整宽度。长文在展开**大纲**时仍显示正文滚动条，可拖动浏览。
- 用**大纲**跳转到标题。在文件栏右键可新建、重命名或移动文件。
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
| 切换全屏 | `F11` | `F11` |
| 打开设置 | `⌘,` | `Ctrl+,` |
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

开发时请安装稳定版 Rust 和系统编译工具，在仓库根目录执行以下命令。

```sh
cargo run --release --locked
cargo test --release --locked --features verify
python3 scripts/package.py
```

打包需要 Python 3.10+，输出在 `release/`。Windows 需将 NSIS 的 `makensis` 加入 PATH。Linux 依赖见[构建流程](.github/workflows/desktop.yml)。[交互测试与性能记录](docs/verification.md)涵盖测试环境、方法和已知限制。

[MIT](LICENSE) · [Lucide](LICENSE-LUCIDE)

[releases]: https://github.com/lin-97/hello-mark/releases/latest
[dmg]: https://github.com/lin-97/hello-mark/releases/download/v2.0.4/HelloMark-2.0.4-macos-arm64.dmg
[mac-zip]: https://github.com/lin-97/hello-mark/releases/download/v2.0.4/HelloMark-2.0.4-macos-arm64.zip
[exe]: https://github.com/lin-97/hello-mark/releases/download/v2.0.4/HelloMark-2.0.4-windows-x64.exe
[win-zip]: https://github.com/lin-97/hello-mark/releases/download/v2.0.4/HelloMark-2.0.4-windows-x64.zip
[deb]: https://github.com/lin-97/hello-mark/releases/download/v2.0.4/HelloMark-2.0.4-linux-x64.deb
[appimage]: https://github.com/lin-97/hello-mark/releases/download/v2.0.4/HelloMark-2.0.4-linux-x64.AppImage
[tar]: https://github.com/lin-97/hello-mark/releases/download/v2.0.4/HelloMark-2.0.4-linux-x64.tar.gz
[export-mac]: https://github.com/lin-97/hello-mark/releases/download/v2.0.4/HelloMark-Export-1x-macos-arm64.zip
[export-win]: https://github.com/lin-97/hello-mark/releases/download/v2.0.4/HelloMark-Export-1x-windows-x64.zip
[export-linux]: https://github.com/lin-97/hello-mark/releases/download/v2.0.4/HelloMark-Export-1x-linux-x64.tar.gz
