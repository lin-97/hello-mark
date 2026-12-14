# HelloMD

本地 Markdown 桌面编辑器，采用 Tauri 2、Rust、React 和 CodeMirror 6。界面使用中性灰，代码块按声明的语言加载本地语法解析器。

![HelloMD 桌面布局与代码高亮](docs/editor.png)

## 快速试写

启动后可以直接改写示例。示例首次保存时选择本地文件，内置原稿保留。左上角 HelloMD 菜单可打开已有 Markdown 或整个目录。

| 操作 | macOS | Windows / Linux |
| --- | --- | --- |
| 新建 | ⌘ N | Ctrl N |
| 打开文档 / 文件夹 | ⌘ O / ⌘ ⇧ O | Ctrl O / Ctrl Shift O |
| 保存 / 另存为 | ⌘ S / ⌘ ⇧ S | Ctrl S / Ctrl Shift S |
| 快速打开 | ⌘ K | Ctrl K |
| 查找替换 | ⌘ F | Ctrl F |
| 即时排版 / 源码 | ⌘ / | Ctrl / |
| 加粗 / 斜体 | ⌘ B / ⌘ I | Ctrl B / Ctrl I |
| 退出专注模式 | Esc | Esc |

- 单击代码内容进入编辑，移动到块外恢复带行号的显示。围栏第一行建议写明语言，例如 `rust`、`js`、`python` 或 `go`。高亮不会写回 Markdown。
- 单击表格单元格直接修改，Tab 和 Shift+Tab 在单元格间跳转。点击复选框会修改对应的任务标记。
- 桌面版支持粘贴 PNG、JPEG、GIF 和 WebP 图片，资源写入已保存文档旁的 `assets` 目录。导出 HTML 时保留图片相对路径，移动导出文件时请同时移动图片。
- UTF-8 文档保存时保留 BOM 和原换行格式。对已有文件按内容指纹检查外部修改，同目录临时文件写完后再替换原件。编辑停顿后在本机保留当前文档的恢复草稿。
- 快速打开按文件名与路径过滤已加载的文件和最近记录。目录按需展开。当前版本每个窗口编辑一个文档。

## 开发与构建

准备 Node.js 24、Rust stable 和目标系统的 [Tauri 2 构建依赖](https://v2.tauri.app/start/prerequisites/)。使用 rustup 且未修改 shell 配置时，先运行 `source "$HOME/.cargo/env"`。

```sh
npm ci
npm run desktop
```

`npm run dev` 仅启动浏览器预览，保存行为为下载文件。文件监听、磁盘原位保存、图片资源和 HTML 导出需要桌面版。

| 构建目标 | 命令 |
| --- | --- |
| 本机桌面应用 | `npm run package` |
| macOS 应用 | `npm run tauri -- build --bundles app` |
| Windows 原生环境 | `npm run tauri -- build --bundles nsis` |
| macOS 上交叉构建 Windows x64 | 安装 `mingw-w64`、`makensis`，执行 `rustup target add x86_64-pc-windows-gnu`，再执行 `npm run package:win` |

Windows 测试请分发 `bundle/nsis` 下的安装包。GNU 构建的应用还依赖同目录的 `WebView2Loader.dll`。缺少 Microsoft Edge WebView2 Runtime 的电脑需联网完成运行时安装。

## 验证

```sh
npm run build
npm test
npm run test:ui
cargo test --manifest-path src-tauri/Cargo.toml --locked
```

浏览器回归默认使用本机 Chrome，覆盖灰阶布局、表格、任务、模式切换、草稿恢复、文件保真、长文编辑和代码高亮。另见 [窄窗口截图](docs/compact.png)。这些用例没有测量系统输入法组词或原生端到端输入延迟。
