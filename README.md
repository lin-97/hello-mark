<p align="center"><img src="assets/mark.png" width="64" height="64" alt=""></p>

<h1 align="center">HelloMark 2.0</h1>

<p align="center"><strong>简体中文</strong> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.en.md">English</a> · <a href="README.ja.md">日本語</a></p>

专注写作的原生 Markdown 编辑器。基于 Rust 和 GPUI Kit，直接在排版后的正文、表格和代码块里编辑。

**这是 2.0 预览版。** `dev` 只开发 2.0，[`main`](https://github.com/lin-97/hello-mark/tree/main) 保留 1.x。[下载 1.x 正式版](https://github.com/lin-97/hello-mark/releases/tag/v1.6.1)

## 体验预览版

在 [GitHub Actions](https://github.com/lin-97/hello-mark/actions/workflows/desktop.yml?query=branch%3Adev) 打开成功的 `dev` 构建，从 Artifacts 下载对应平台的压缩包。解压后可用附带的 SHA-256 文件核对应用包。

| 平台 | 产物 |
| --- | --- |
| Apple Silicon Mac | DMG 可拖入「应用程序」，另提供 ZIP。应用为本地签名，未经 Apple 公证 |
| Windows x64 | 当前用户安装程序 EXE，也可下载便携版 ZIP |
| Linux x64 | DEB、AppImage 和 tar.gz，需要 glibc 2.39+ 和图形环境 |

**预览阶段建议用副本试写。** ⌘S（Windows 和 Linux 用 Ctrl+S）保存当前文件，加 Shift 另存为新文件。其他应用修改文件后，未编辑的文档会自动刷新。有本地改动时，标题栏会提示另存为副本。

- 未保存的改动自动写入本地草稿，重启时恢复。关闭时可选择保留草稿或放弃更改。
- 直接粘贴截图或图片文件。首次保存时图片随文档写入同目录的 `assets/`，Markdown 使用相对路径。
- 按 ⌘⇧F 搜索文件夹，直接定位到匹配文字。用 ⌘[ 和 ⌘] 在文档之间往返，保留阅读位置、选区和撤销记录。
- 在文件树中悬停查看完整路径，右键可新建、重命名、移动、复制路径或移到废纸篓。
- 在设置里[导入 1.x 备份](docs/verification.md#从-1x-导入)，可只恢复草稿，保留当前设置。
- 发现已签名的 2.x 更新时，设置旁会出现蓝色箭头。确认后在后台下载，校验通过再由你决定何时安装。
- 从「更多」导出独立 HTML、打印或保存 PDF。macOS 可直接导出 PDF，Windows 和 Linux 通过浏览器打印。
- 打开 Markdown 文件或拖入窗口，在正文和源码之间切换，共用撤销记录。
- 在多层引用中续写列表，跨段切换加粗或斜体。选中现有链接的文字后粘贴新网址，可直接更换链接地址。
- 在表格中原位编辑，右键增删行列或设置对齐。用 Tab 移到下一格。
- 点击任务框勾选，聚焦代码块后切换语言。专注模式保留退出前的侧栏布局。

## 本地开发

在仓库根目录使用最新稳定版 Rust 和系统编译工具。打包及生成测试样本需要 Python 3.10 或更高版本。Linux 系统依赖见[构建流程](.github/workflows/desktop.yml)。Windows 打包还需将 NSIS 的 `makensis` 加入 PATH。

```sh
cargo run --release --locked
cargo test --release --locked --features verify
python3 scripts/package.py
```

预览包和校验文件位于 `release/`。PR 与 `dev` 推送执行三端构建和单元测试。与 Cargo 版本匹配的 `v2.*` 标签生成预发布草稿。详见[快捷键、原生交互验证与性能记录](docs/verification.md)。

[MIT](LICENSE) · [Lucide](LICENSE-LUCIDE)
