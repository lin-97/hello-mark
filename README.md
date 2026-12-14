<p align="center">
  <img src="src-tauri/icons/128x128.png" width="72" height="72" alt="">
</p>

<h1 align="center">HelloMark</h1>

<p align="center">
  在本地写 Markdown，边写边看排版。<br>
  适用于 macOS、Windows 和 Linux。
</p>

<p align="center">
  <a href="#下载测试版">下载测试版</a> ·
  <a href="#试写一篇笔记">上手试写</a> ·
  <a href="#快捷键">快捷键</a> ·
  <a href="#本地开发">本地开发</a> ·
  <a href="LICENSE">MIT 许可</a>
</p>

![HelloMark 中的周末骑行日志，左侧是文件树，正文包含表格、代码和任务，右侧是文档大纲](docs/editor.png)

## 下载测试版

登录 GitHub，打开 [HelloMark 桌面构建](https://github.com/lin-97/hello-mark/actions/workflows/desktop.yml)，选择 `dev` 分支最近一次成功的推送记录。在页面底部的 **Artifacts** 下载对应压缩包，解压后安装。

| 系统 | 下载项 | 安装文件 |
| --- | --- | --- |
| Windows x64 | `HelloMark-Windows-x64` | `.exe` |
| macOS Apple Silicon | `HelloMark-macOS-arm64` | `.dmg` |
| Linux x64（Debian / Ubuntu） | `HelloMark-Linux-x64` | `.deb` |

测试包保留 14 天，未配置发布签名或 macOS 公证。Windows 首次安装时，若缺少 WebView2 Runtime，需要联网安装该组件。

## 试写一篇笔记

在左侧「写作示例」里打开 [周末骑行日志.md](src/guide/写作示例/周末骑行日志.md)，就能试用截图里的功能。首次保存时选择本地路径，内置示例会保留原样。

1. **改一段路程。** 单击表格里的 `9 km` 直接修改，按 `Tab` 移到下一格。在最后一格按 `Tab` 可追加一行，右键可插入或删除行列、设置对齐方式。
2. **查看 Markdown 源码。** 勾选一项出发前的任务，再点击右下角的源码按钮，查看对应的 `- [x]`。两种模式共用同一份文档和撤销历史。
3. **编辑代码。** 单击代码块进入编辑，移出后恢复行号。代码围栏上标明 `ts`、`rust`、`python` 等语言即可使用对应的语法高亮。
4. **找回一段文字。** 打开[工作区全文搜索](docs/workspace-search.png)，输入「码头」，按回车跳到匹配行。搜索范围是当前文件夹中已保存的 Markdown 文件，最多显示 100 条匹配行。

### 长文与本地文件

- 右侧大纲支持[按章节折叠](docs/folded-outline.png)。定位标题时也能找到折叠的子标题。[窄窗口](docs/compact.png)使用浮动大纲，正文宽度保持不变。
- 同一窗口内重新打开最近 5 篇已保存的文档时，若文件内容未变，可恢复光标、滚动位置和撤销历史。
- 编辑停顿后，当前文档的恢复草稿保存在本机。保存时保留 UTF-8 BOM 和原有换行格式，检测到磁盘文件已被修改时会提示处理。
- 先保存文档，再粘贴 PNG、JPEG、GIF 或 WebP 图片。图片放在文档旁的 `assets` 目录。通过右上角「更多」导出 HTML 后，请将图片目录一起移动，保留相对路径。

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

只调试界面时可运行 `npm run dev`。浏览器预览会将文件下载到本地。原位保存、文件监听、粘贴图片和导出 HTML 需要桌面版。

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

[长文测试](tests/performance.mjs) 分别打开 1.14 MB 和 10.8 MB 的文档，每篇输入 5 次，间隔 950 毫秒。`statsMs` 是从输入到字数更新的耗时，包含等待停笔的时间。`tasks` 记录主线程长任务。测试范围不含系统输入法组词和原生窗口的端到端输入延迟。

向 `dev` 推送代码或提交以 `dev` 为目标的 PR 会触发[自动检查](.github/workflows/desktop.yml)。推送和手动运行在检查通过后会继续生成三平台测试包。

</details>

## 许可证

HelloMark 采用 [MIT 许可证](LICENSE)。
