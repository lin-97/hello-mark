<p align="center">
  <img src="src-tauri/icons/128x128.png" width="72" height="72" alt="">
</p>

<h1 align="center">HelloMark</h1>

<p align="center">
  <a href="README.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <strong>English</strong> ·
  <a href="README.ja.md">日本語</a>
</p>

<p align="center">
  Write Markdown in local files and see the formatting as you type.<br>
  Available for macOS, Windows and Linux.
</p>

<p align="center">
  <a href="#download-and-install">Download 1.6.1</a> ·
  <a href="#quick-start">Quick start</a> ·
  <a href="#keyboard-shortcuts">Shortcuts</a> ·
  <a href="#development">Development</a> ·
  <a href="LICENSE">MIT License</a>
</p>

![HelloMark showing a cycling journal with an editable table, highlighted code and tasks between the file tree and the outline](docs/editor.png)

## Download and install

Choose the [HelloMark 1.6.1](https://github.com/lin-97/hello-mark/releases/tag/v1.6.1) installer for your system. The app interface is in Simplified Chinese.

| Platform | Download | Installation |
| --- | --- | --- |
| Windows x64 | [Download EXE](https://github.com/lin-97/hello-mark/releases/download/v1.6.1/HelloMark_1.6.1_x64-setup.exe) | Run the installer. |
| macOS on Apple silicon | [Download DMG](https://github.com/lin-97/hello-mark/releases/download/v1.6.1/HelloMark_1.6.1_aarch64.dmg) | Open the disk image and drag HelloMark into Applications. |
| Linux x64 (Debian / Ubuntu) | [Download DEB](https://github.com/lin-97/hello-mark/releases/download/v1.6.1/HelloMark_1.6.1_amd64.deb) | Install the package with your system package manager. |
| Linux x64 | [Download AppImage](https://github.com/lin-97/hello-mark/releases/download/v1.6.1/HelloMark_1.6.1_amd64.AppImage) | Make the file executable and run it. |

Check your download against the [SHA-256 checksums](https://github.com/lin-97/hello-mark/releases/download/v1.6.1/SHA256SUMS.txt). This release has no publisher signature or macOS notarization. On Windows, setup needs an internet connection if it has to install the WebView2 Runtime.

**macOS**　If macOS reports that 1.1.0 is damaged, download the 1.6.1 DMG and replace HelloMark in Applications. If macOS cannot verify the developer, check the download source and SHA-256, then see [Apple’s guidance](https://support.apple.com/en-us/102445).

**Desktop updates** — Install 1.6.1 manually if you use 1.0.0. In 1.1.x, choose More → Check for updates (更多 → 检查更新). Once the download passes signature verification, save your document and choose Install and restart (安装并重启). To disable startup checks, open Settings (设置). [Release guide in Chinese](docs/desktop-updates.md)

## Quick start

HelloMark starts with a blank note or recovers your unsaved draft. Use the theme button at the bottom of the sidebar or Settings (设置) to choose Light (浅色), Dark (深色) or System (跟随系统). HelloMark remembers your choice.

A blue up arrow appears next to Settings when a new version is available. Hover to see the version number or click to open Update (在线更新). You can also check manually from More (更多).

1. **Edit a table.** Click a cell and type a new value. Press `Tab` to advance one cell or add a row from the last cell. Right-click to insert or delete rows and columns, or change alignment.
2. **Inspect the Markdown.** Check a task, then click the source button in the lower right to see `- [x]`. Both views share a document and undo history.
3. **Edit code.** Click inside a code block to edit it. Line numbers return when you move outside the block. Add a language such as `ts`, `rust` or `python` to the opening fence for syntax highlighting.
4. **Find a passage.** Open a folder, enter a keyword in [workspace search](docs/workspace-search.png) and press Enter to jump to a match. Search returns up to 100 matching lines from saved Markdown files in the current folder and its subfolders.

### Long documents and local files

- [Collapse sections](docs/folded-outline.png) in the outline on the right. Heading search still finds nested headings inside collapsed sections. In [narrow windows](docs/compact.png), the outline floats over the editor so the text keeps its width.
- Reopen any of your five most recently saved documents in the same window to restore the cursor, scroll position and undo history, provided the file contents are unchanged.
- When you pause typing, HelloMark keeps a local recovery draft. Saving preserves the original line endings and UTF-8 BOM, if present. If another app has changed the file, HelloMark prompts you before saving.
- Paste PNG, JPEG, GIF or WebP images directly. The browser embeds images in Markdown. Saved desktop notes use an adjacent `assets` folder. Keep relative paths intact when moving notes. Starting with 1.3.0, the first desktop save also moves images pasted in this session to `assets` by default. Disable this in Settings to keep them embedded.

**Writing and files**　Cmd/Ctrl-click a link to open a website, a relative Markdown file in the workspace or a heading. Put `[TOC]` in its own paragraph for a clickable outline. Paste formatted web content in live mode or plain text in source mode. Right-click for block formats and tables. Cmd/Ctrl + 1–6 sets heading levels, and 0 restores a paragraph.

Open a folder on desktop and right-click a tree item to create, rename, move or send it to the system trash. Drag in images. Use Save As across folders to copy relative PNG, JPEG, GIF and WebP images and rewrite their links. Move only moves the selected item.

**Print and export**　Use More or `⌘/Ctrl + P` to preview the full document. Select Save as PDF or a PDF printer in the system print dialog. Standalone HTML includes styles, syntax highlighting and readable local images. Remote images use alt text. A docked outline hides the editor scrollbar while keeping scrolling active.

## Keyboard shortcuts

| Action | macOS | Windows / Linux |
| --- | --- | --- |
| New document | ⌘ N | Ctrl + N |
| Open file / folder | ⌘ O / ⌘ ⇧ O | Ctrl + O / Ctrl + Shift + O |
| Save / Save as | ⌘ S / ⌘ ⇧ S | Ctrl + S / Ctrl + Shift + S |
| Quick open by file name | ⌘ K | Ctrl + K |
| Jump to heading | ⌘ ⇧ K | Ctrl + Shift + K |
| Search the workspace | ⌘ ⇧ F | Ctrl + Shift + F |
| Find and replace in the current document | ⌘ F | Ctrl + F |
| Switch between live formatting and source | ⌘ / | Ctrl + / |
| Bold / Italic | ⌘ B / ⌘ I | Ctrl + B / Ctrl + I |
| Toggle sidebar | ⌘ ⇧ L | Ctrl + Shift + L |
| Cycle themes | ⌘ ⇧ T | Ctrl + Shift + T |
| Exit focus mode | Esc | Esc |

## Development

HelloMark uses Rust and Tauri 2 for local file access, with React and CodeMirror 6 for the editor. It renders the area around the viewport. A Web Worker updates the character count and heading index from changed lines.

Install Node.js 24, stable Rust and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your platform, then run the following commands.

```sh
git clone https://github.com/lin-97/hello-mark.git
cd hello-mark
npm ci
npm run desktop
```

Use `npm run dev` to preview the interface in a browser. Saving there downloads a file. Use the desktop app to save in place or watch for external changes.

<details>
<summary>Build installers</summary>

| Target | Command |
| --- | --- |
| Current platform | `npm run package` |
| macOS | `npm run tauri -- build --bundles dmg` |
| Windows | `npm run tauri -- build --bundles nsis` |
| Linux | `npm run tauri -- build --bundles deb` |

Native builds go to `src-tauri/target/release/bundle/`. To cross-compile for Windows x64 on macOS, install `mingw-w64` and `makensis`, run `rustup target add x86_64-pc-windows-gnu`, then `npm run package:win`. Distribute the NSIS installer so the GNU build includes its required `WebView2Loader.dll`.

</details>

<details>
<summary>Tests and performance measurements</summary>

Browser tests use the locally installed Chrome by default. The performance test needs the production build from the first command.

```sh
npm run build
npm test
npm run test:ui
npm run test:perf
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo clippy --manifest-path src-tauri/Cargo.toml --locked --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml --locked
```

The [performance test](tests/performance.mjs) opens 1.14 MB and 10.8 MB documents and files with many headings, a large table, a long code block or embedded images. Each case checks 100 consecutive text insertions, editor element count, estimated input-to-frame time (P95 ≤ 32 ms), character counts and main-thread long tasks. It does not measure system IME composition or native end-to-end latency.

Pushes to `dev` and pull requests targeting `dev` trigger [automated checks](.github/workflows/desktop.yml). Pushes and manual runs also build installers for all three platforms after checks pass. The test builds are available in [GitHub Actions](https://github.com/lin-97/hello-mark/actions/workflows/desktop.yml) for 14 days.

Add `[skip package]` to a release merge on `dev` to run checks and leave packaging to the release tag. macOS builds run natively on Apple Silicon by default and verify the architecture and signature. If ARM runners are unavailable, let the original job finish, then select the same tag in Actions and enable the Intel Mac option.

</details>

## License

HelloMark is available under the [MIT License](LICENSE).

