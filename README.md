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
| 定位标题 | ⌘ ⇧ K | Ctrl Shift K |
| 工作区全文搜索 | ⌘ ⇧ F | Ctrl Shift F |
| 查找替换 | ⌘ F | Ctrl F |
| 即时排版 / 源码 | ⌘ / | Ctrl / |
| 加粗 / 斜体 | ⌘ B / ⌘ I | Ctrl B / Ctrl I |
| 退出专注模式 | Esc | Esc |

- 单击代码内容进入编辑，移动到块外恢复带行号的显示。围栏第一行建议写明语言，例如 `rust`、`js`、`python` 或 `go`。高亮不会写回 Markdown。
- 单击表格单元格直接修改，Tab 和 Shift+Tab 在单元格间跳转。最后一格按 Tab 追加一行，⌘ / Ctrl + Enter 在下方插入一行，加 Shift 改为上方。右键菜单可增删行列、调整对齐。拖动表头右边缘调整当前显示宽度，列宽不写入 Markdown。点击复选框会修改对应的任务标记。
- 桌面版支持粘贴 PNG、JPEG、GIF 和 WebP 图片，资源写入已保存文档旁的 `assets` 目录。导出 HTML 时保留图片相对路径，移动导出文件时请同时移动图片。
- UTF-8 文档保存时保留 BOM 和原换行格式。对已有文件按内容指纹检查外部修改，同目录临时文件写完后再替换原件。编辑停顿后在本机保留当前文档的恢复草稿。
- 快速打开按文件名与路径过滤已加载的文件和最近记录。[全文搜索](docs/workspace-search.png)在打开的目录中递归查找已保存的 Markdown 正文，最多显示 100 条匹配行。点击结果或按回车跳到对应行并选中首处匹配。
- 右侧大纲可[折叠章节](docs/folded-outline.png)。定位标题时也能搜索已折叠的子标题。窄窗口点击右上角的大纲按钮打开浮动目录。
- 窗口内保留最近 5 篇已保存文档的光标、滚动位置和撤销历史，重新打开时核对内容。放弃更改或关闭窗口后不恢复这部分编辑记录。
- CodeMirror 在视口附近维护排版，按修改前后的 Markdown 区块更新。打开文档时 Web Worker 建立标题和代码围栏索引，后续编辑合并改动行，更新字数和大纲。长大纲只渲染可见区域附近的标题。桌面端图片进入视野后读取，保留最近的尺寸用于再次排版。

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

## 自动构建与测试包

向 `dev` 推送代码或提交以 `dev` 为目标的 PR 时，[GitHub Actions](https://github.com/lin-97/hello-mark/actions/workflows/desktop.yml) 会并行运行前端构建、单元测试、Chrome 回归、长文性能测试和 Rust 检查。

推送到 `dev` 或在 Actions 页面点击 **Run workflow** 后，检查通过即在三个系统上分别打包。打开对应运行记录，在 **Artifacts** 下载 Windows x64（`.exe`）、macOS Apple Silicon（`.dmg`）或 Linux x64（`.deb`）测试包。产物保留 14 天，未配置发布证书或自动发布 Release。

## 验证

```sh
npm run build
npm test
npm run test:ui
npm run test:perf
cargo test --manifest-path src-tauri/Cargo.toml --locked
```

浏览器回归默认使用本机 Chrome，覆盖灰阶布局、表格、任务、模式切换、草稿恢复、文件保真、长文编辑和代码高亮。另见 [窄窗口截图](docs/compact.png)。

运行 `npm run build` 后执行 `npm run test:perf`。脚本用生产构建分别打开 1.14 MB 和 10.8 MB 样本，各输入 5 次，间隔 950 ms。`statsMs` 记录从输入到字数更新的时间，包含等待停笔的时间。`tasks` 记录主线程长任务的起始时间（相对输入）和持续时间，单位均为毫秒。这些用例没有测量系统输入法组词或原生端到端输入延迟。
