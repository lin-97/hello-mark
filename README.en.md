<p align="center"><img src="docs/images/hellomark.png" width="72" height="72" alt=""></p>

<h1 align="center">HelloMark</h1>

<p align="center">
  <strong>A fast, minimalist Markdown editor for focused writing.</strong><br>
  Edit formatted text directly. Your work stays on your device as plain .md files.
</p>

<p align="center"><a href="README.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <strong>English</strong> · <a href="README.ja.md">日本語</a></p>

<p align="center">
  <a href="#download-and-install"><strong>Download HelloMark 2.0.4</strong></a> ·
  <a href="#hellomark-2x">What’s new in 2.x</a> ·
  <a href="#performance">Performance</a> ·
  <a href="#upgrade-from-1x">Upgrade from 1.x</a> ·
  <a href="#keyboard-shortcuts">Keyboard shortcuts</a>
</p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/editor-dark.png">
  <img src="docs/images/editor-light.png" alt="HelloMark on macOS showing a photography journal with an exposure table and highlighted Python code between the file list and the document outline.">
</picture>

## HelloMark 2.x

In 2.x, we rewrote the desktop interface and editing engine in **Rust with GPUI Kit**, moving away from Tauri and CodeMirror 6. The native window handles text input, layout and drawing. Your existing Markdown files and image folders work as they are.

Press `⌘⇧Enter` on macOS or `Ctrl+Shift+Enter` on Windows and Linux to enter **focus mode** and hide the file list, outline and status bar. Press `Esc` to bring back your layout with your selection intact. A code block shows its language menu only while it has focus.

### Changes since 1.x

| Task | 1.x (1.6.1) | 2.x (2.0.0) |
| --- | --- | --- |
| Edit a table | Focusing a cell opens a single-line input | Type directly in the cell and see inline formatting as you write |
| Find a sentence you just wrote | Folder search reads saved files on disk | Search includes unsaved edits in open files |
| Work on several drafts | The app backs up the current document | Each draft has its own backup, selection and reading position on restart |
| Export a PDF on Mac | Save as PDF from the print dialog | Export an A4 PDF directly from the editor |

## Performance

For long documents, HelloMark lays out text around the viewport, loads images on demand and searches folders in the background.

On an Apple M5 Mac (16 GiB, macOS 27.0.1), HelloMark 2.0.0 took a median of **15.4 ms** to open a **1 MB** document and **31.9 ms** for **10 MB**. Each mixed Markdown file was opened 10 times. Timing starts at the open request and ends when the CPU finishes preparing the first frame.

The table shows single-character insertion time at the 95th percentile on the same Mac.

| Insertion point | 1.6.1 · Command to synchronous browser layout | 2.0.0 · Input event to native draw commands |
| --- | ---: | ---: |
| First paragraph, 20 sections | 1.910 ms | 0.228 ms |
| First paragraph, 350 sections | 2.470 ms | 0.214 ms |
| First row, 20-row table | 2.230 ms | 0.151 ms |
| First row, 1,000-row table | 2.780 ms | 0.136 ms |

The two versions use different timing endpoints and table editors. These measurements exclude display time, so they cannot establish a speedup ratio for keystrokes reaching the screen. [macOS input and display measurements for the 2.0 release candidate (Chinese)](docs/verification.md#rc3-中的-macos-输入)

## Download and install

**Using 1.x?** [Export your drafts and preferences](#upgrade-from-1x) before installing. You can open saved Markdown files directly.

| Platform | Download | Installation |
| --- | --- | --- |
| macOS · Apple Silicon | [DMG][dmg] · [ZIP][mac-zip] | Open the DMG and drag HelloMark to Applications. Both builds are ad hoc signed and have not been notarized by Apple. |
| Windows · x64 | [EXE][exe] · [ZIP][win-zip] | The EXE installs for the current user. For a portable copy, extract the ZIP. |
| Linux · x64 | [DEB][deb] · [AppImage][appimage] · [tar.gz][tar] | Requires glibc 2.39 or later and a graphical desktop. |

[Latest release and SHA-256 checksums][releases] · Open Settings in the lower left to check for updates manually or enable checks at startup. HelloMark verifies the signature on the 2.x update manifest and the SHA-256 digest of the installer.

If update checks keep failing in 2.0.0 through 2.0.3, save your documents and install 2.0.4 manually from the table above. HelloMark now reads the signed manifest directly from GitHub and shows progress and results in Settings → Updates.

## Write in the document

Drag a Markdown file into the window and click anywhere in the formatted text to edit it. Press `⌘/` or `Ctrl+/` to check the source. Both views share the same undo history.

- Select text and use the floating toolbar or right-click menu to format it or edit a link. To hide the toolbar, go to **Settings → Editing and Files**.
- Body text defaults to 15 px with 1.6 line spacing. Set the font, size, line height, paragraph spacing and width in **Settings → Typography**. Under **Code Blocks**, adjust font size and line height, show or hide line numbers, or keep code blocks dark even when the editor is light. Syntax highlighting supports Java, SQL, JavaScript, TypeScript, Python, Rust and JSON.
- Type directly in a **table** and move between cells with `Tab`. Paste rows from a spreadsheet to expand the table. Click inside a **code block** to show separate copy and language controls in its lower right corner.
- **Paste a screenshot** into a new document. On first save, HelloMark puts images in an adjacent `assets/` folder by default and links them with relative paths. To create a link, select text and paste a URL.
- HelloMark requests remote images from their hosts as you scroll. To disable this, turn off **Load remote images** in **Settings → Editing & Files**.
- Drag the right edge of the file sidebar to resize it. Long documents keep a scrollbar even when the **outline** is open.
- Jump to a heading from the **outline**. Right-click in the file tree to create, rename or move files.
- Open the top-right **More** menu to export a standalone HTML file for offline reading. Export a PDF directly on macOS, or print to PDF from your browser on Windows and Linux.

### Drafts and saved files

HelloMark backs up drafts locally as you type. The original file changes when you save with `⌘S` or `Ctrl+S`. Keep a draft when you quit to restore its text, selection and scroll position on the next launch.

If another app changes a file, HelloMark reloads it when you have no unsaved edits. If you do, it keeps your work in the editor and prompts you to save a copy.

## Keyboard shortcuts

| Action | macOS | Windows / Linux |
| --- | --- | --- |
| Quick open | `⌘K` | `Ctrl+K` |
| Jump to a heading | `⌘⇧K` | `Ctrl+Shift+K` |
| Search a folder | `⌘⇧F` | `Ctrl+Shift+F` |
| Toggle source view | `⌘/` | `Ctrl+/` |
| Toggle focus mode | `⌘⇧Enter` | `Ctrl+Shift+Enter` |
| Toggle full screen | `F11` | `F11` |
| Open settings | `⌘,` | `Ctrl+,` |
| Cycle through light, dark and system themes | `⌘⇧T` | `Ctrl+Shift+T` |
| Insert a table | `⌘⌥T` | `Ctrl+Alt+T` |
| Insert a code block | `⌘⌥C` | `Ctrl+Alt+C` |
| Export HTML | `⌘⇧E` | `Ctrl+Shift+E` |
| Export PDF | `⌘⇧P` | `Ctrl+Shift+P` |

## Upgrade from 1.x

1. Save your documents and quit 1.x. Download and extract the export utility for [macOS][export-mac], [Windows][export-win] or [Linux][export-linux].
2. Run **HelloMark Export**, choose “导出 1.x 数据” (Export 1.x data) and save the JSON backup locally. It contains plaintext drafts and file paths. Keep it private and retain the original image folders.
3. Install 2.0 manually. Open Settings in the lower left and select “导入 1.x 数据” (Import 1.x data). Choose “全部导入” to merge recent files and favorites and apply your backed-up preferences. Choose “仅恢复草稿副本” to restore just a copy of the draft.

If you used a 2.0 preview, save any drafts you want to keep as files first. Preview builds use a separate data directory.

## Build from source

Install stable Rust and your platform’s build tools, then run these commands from the repository root.

```sh
cargo run --release --locked
cargo test --release --locked --features verify
python3 scripts/package.py
```

Packaging requires Python 3.10+ and writes to `release/`. On Windows, add NSIS’s `makensis` to PATH. See the [build workflow](.github/workflows/desktop.yml) for Linux dependencies and the [test and performance notes (Chinese)](docs/verification.md) for methods, environments and known limitations.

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
