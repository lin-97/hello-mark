<p align="center">
  <img src="src-tauri/icons/128x128.png" width="72" height="72" alt="">
</p>

<h1 align="center">HelloMark</h1>

<p align="center">
  <strong>简体中文</strong> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.en.md">English</a> ·
  <a href="README.ja.md">日本語</a>
</p>

<p align="center">
  在本地写 Markdown，边写边看排版。<br>
  适用于 macOS、Windows 和 Linux。
</p>

<p align="center">
  <a href="#下载与安装">下载 1.6.0</a> ·
  <a href="#试写一篇笔记">上手试写</a> ·
  <a href="#快捷键">快捷键</a> ·
  <a href="#本地开发">本地开发</a> ·
  <a href="LICENSE">MIT 许可</a>
</p>

![HelloMark 中的周末骑行日志，左侧是文件树，正文包含表格、代码和任务，右侧是文档大纲](docs/editor.png)

## 下载与安装

选择适合你电脑的 [HelloMark 1.6.0](https://github.com/lin-97/hello-mark/releases/tag/v1.6.0) 安装包。应用界面使用简体中文。

| 系统 | 下载 | 安装方法 |
| --- | --- | --- |
| Windows x64 | [下载 EXE](https://github.com/lin-97/hello-mark/releases/download/v1.6.0/HelloMark_1.6.0_x64-setup.exe) | 运行安装程序 |
| macOS Apple Silicon | [下载 DMG](https://github.com/lin-97/hello-mark/releases/download/v1.6.0/HelloMark_1.6.0_aarch64.dmg) | 打开磁盘映像，将 HelloMark 拖到「应用程序」 |
| Linux x64（Debian / Ubuntu） | [下载 DEB](https://github.com/lin-97/hello-mark/releases/download/v1.6.0/HelloMark_1.6.0_amd64.deb) | 用系统的软件包管理器安装 |
| Linux x64 | [下载 AppImage](https://github.com/lin-97/hello-mark/releases/download/v1.6.0/HelloMark_1.6.0_amd64.AppImage) | 赋予文件执行权限后运行 |

可用 [SHA-256 校验文件](https://github.com/lin-97/hello-mark/releases/download/v1.6.0/SHA256SUMS.txt) 核对下载内容。本版未使用发布者证书签名，也未通过 macOS 公证。Windows 若缺少 WebView2 Runtime，首次安装需要联网。

**macOS**　如果 1.1.0 显示“已损坏”，请下载 1.6.0 的 DMG，替换「应用程序」里的 HelloMark。若系统仍提示无法验证开发者，请核对下载来源和 SHA-256，参阅 [Apple 的打开说明](https://support.apple.com/zh-cn/102445)。

**桌面更新**　1.0.0 用户请手动安装 1.6.0。使用 1.1.x 时，可从「更多 → 检查更新」升级。下载并通过签名校验后，保存文档再选择「安装并重启」。可在「设置」关闭启动时自动检查。[发布维护说明](docs/desktop-updates.md)

## 试写一篇笔记

HelloMark 默认打开空白文档，有未保存的草稿时自动恢复。点击侧栏底部的主题按钮或进入「设置」，可选择浅色、深色或跟随系统，重启后保留选择。

检测到新版本时，「设置」右侧会出现蓝色向上箭头。悬停可查看版本号，点击即可打开「在线更新」。也可从「更多」手动检查更新。

1. **编辑表格。** 单击单元格即可修改，按 `Tab` 移到下一格。在最后一格按 `Tab` 可追加一行，右键可插入或删除行列、设置对齐方式。
2. **查看 Markdown 源码。** 勾选一项任务，再点击右下角的源码按钮，查看对应的 `- [x]`。两种模式共用同一份文档和撤销历史。
3. **编辑代码。** 单击代码块进入编辑，移出后恢复行号。代码围栏上标明 `ts`、`rust`、`python` 等语言即可使用对应的语法高亮。
4. **找回一段文字。** 打开文件夹后，在[工作区全文搜索](docs/workspace-search.png)中输入关键词，按回车跳到匹配行。搜索范围是当前文件夹中已保存的 Markdown 文件，最多显示 100 条匹配行。

### 长文与本地文件

- 右侧大纲支持[按章节折叠](docs/folded-outline.png)。定位标题时也能找到折叠的子标题。[窄窗口](docs/compact.png)使用浮动大纲，正文宽度保持不变。
- 同一窗口内重新打开最近 5 篇已保存的文档时，若文件内容未变，可恢复光标、滚动位置和撤销历史。
- 编辑停顿后，当前文档的恢复草稿保存在本机。保存时保留 UTF-8 BOM 和原有换行格式，检测到磁盘文件已被修改时会提示处理。
- 可直接粘贴 PNG、JPEG、GIF 或 WebP 图片。网页版将图片嵌入 Markdown。桌面端已保存文档的新图片会写入同目录的 `assets`，移动文档时请保留相对路径。从 1.3.0 起，新文档首次保存时默认将本次粘贴的图片存入 `assets`，可在设置中关闭。

**写作与文件管理**　按住 `⌘` 或 `Ctrl` 单击链接，可打开网页、工作区内的相对 Markdown 文件和标题锚点。单独一段输入 `[TOC]` 可生成可点击的目录。即时排版支持粘贴网页列表和表格，源码模式粘贴纯文本。右键单击正文可选标题、引用、列表、代码块和插表。按 `⌘/Ctrl + 1–6` 设置标题，`0` 恢复正文。

在桌面版打开文件夹后，右键单击文件树中的条目即可新建、重命名、移动或移到系统废纸篓。图片可以直接拖入。跨目录交付含图文档时请用「另存为」，它会复制相对路径引用的 PNG、JPEG、GIF、WebP 图片并更新链接。文件树的「移动」只移动所选项目。

**打印与导出**　点击「更多」或按 `⌘/Ctrl + P` 预览全文。导出 PDF 时在系统打印窗口选择「存储为 PDF」或 PDF 打印机。独立 HTML 内嵌样式、语法高亮与可读取的本地图片，外部图片以替代文字显示。展开右侧大纲时隐藏正文滚动条，正文仍可滚动。

## 快捷键

| 操作 | macOS | Windows / Linux |
| --- | --- | --- |
| 新建文档 | ⌘ N | Ctrl + N |
| 打开文件 / 文件夹 | ⌘ O / ⌘ ⇧ O | Ctrl + O / Ctrl + Shift + O |
| 保存 / 另存为 | ⌘ S / ⌘ ⇧ S | Ctrl + S / Ctrl + Shift + S |
| 按文件名快速打开 | ⌘ K | Ctrl + K |
| 定位标题 | ⌘ ⇧ K | Ctrl + Shift + K |
| 工作区全文搜索 | ⌘ ⇧ F | Ctrl + Shift + F |
| 文内查找和替换 | ⌘ F | Ctrl + F |
| 切换即时排版与源码 | ⌘ / | Ctrl + / |
| 加粗 / 斜体 | ⌘ B / ⌘ I | Ctrl + B / Ctrl + I |
| 显示或隐藏侧栏 | ⌘ ⇧ L | Ctrl + Shift + L |
| 循环切换主题 | ⌘ ⇧ T | Ctrl + Shift + T |
| 退出专注模式 | Esc | Esc |

## 本地开发

HelloMark 使用 Tauri 2 和 Rust 读写本地文件，界面由 React 和 CodeMirror 6 构建。编辑器只渲染视口附近的内容，Web Worker 按修改行更新字数和标题索引。

准备 Node.js 24、Rust stable 和对应平台的 [Tauri 构建依赖](https://v2.tauri.app/start/prerequisites/)，然后运行以下命令。

```sh
git clone https://github.com/lin-97/hello-mark.git
cd hello-mark
npm ci
npm run desktop
```

只调试界面时可运行 `npm run dev`。浏览器预览会将文件下载到本地。原位保存和文件监听 需要桌面版。

<details>
<summary>构建安装包</summary>

| 目标 | 命令 |
| --- | --- |
| 当前平台 | `npm run package` |
| macOS | `npm run tauri -- build --bundles dmg` |
| Windows | `npm run tauri -- build --bundles nsis` |
| Linux | `npm run tauri -- build --bundles deb` |

原生构建产物位于 `src-tauri/target/release/bundle/`。在 macOS 上交叉构建 Windows x64 时，先安装 `mingw-w64` 和 `makensis`，执行 `rustup target add x86_64-pc-windows-gnu`，再运行 `npm run package:win`。分发时请使用 NSIS 安装包，其中包含 GNU 构建所需的 `WebView2Loader.dll`。

</details>

<details>
<summary>测试与性能测量</summary>

浏览器测试默认使用本机 Chrome。性能测试读取生产构建，请先完成第一步。

```sh
npm run build
npm test
npm run test:ui
npm run test:perf
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo clippy --manifest-path src-tauri/Cargo.toml --locked --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml --locked
```

[性能测试](tests/performance.mjs)用真实文件打开 1.14 MB 和 10.8 MB 长文、密集标题、大表格、长代码块和内嵌图片，每种样本连续输入 100 次。检查编辑区元素数量、输入到下一帧的估算耗时（P95 ≤ 32 ms）、字数和主线程长任务。测试不含系统输入法组词和原生窗口的端到端延迟。

向 `dev` 推送代码或提交以 `dev` 为目标的 PR 会触发[自动检查](.github/workflows/desktop.yml)。推送和手动运行在检查通过后会继续生成三平台测试包，可从 [GitHub Actions](https://github.com/lin-97/hello-mark/actions/workflows/desktop.yml) 下载，保留 14 天。

发版合入 `dev` 时，提交信息加 `[skip package]` 可只做检查，由正式标签统一打包。macOS 默认原生构建 Apple Silicon 应用，校验架构和签名。若 ARM 运行器容量不足，等待原任务结束后，可在 Actions 中选择同一标签并勾选 Intel Mac 交叉构建。

</details>

## 许可证

HelloMark 采用 [MIT 许可证](LICENSE)。

