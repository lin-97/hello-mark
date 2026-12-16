<p align="center"><img src="assets/mark.png" width="72" height="72" alt=""></p>

<h1 align="center">HelloMark</h1>

<p align="center">A native Markdown editor for focused writing. Your work stays on your device as plain .md files.</p>

<p align="center"><a href="README.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <strong>English</strong> · <a href="README.ja.md">日本語</a></p>

<p align="center">
  <a href="#download-and-install"><strong>Download HelloMark 2.0.0</strong></a> ·
  <a href="#upgrade-from-1x">Upgrade from 1.x</a> ·
  <a href="#keyboard-shortcuts">Keyboard shortcuts</a>
</p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/editor-dark.png">
  <img src="docs/images/editor-light.png" alt="HelloMark on macOS showing a photography journal with an exposure table and highlighted Python code between the file list and the document outline.">
</picture>

## Download and install

**Using 1.x?** [Export your drafts and preferences](#upgrade-from-1x) before installing. You can open saved Markdown files directly.

| Platform | Download | Installation |
| --- | --- | --- |
| macOS · Apple Silicon | [DMG][dmg] · [ZIP][mac-zip] | Open the DMG and drag HelloMark to Applications. Both builds are ad hoc signed and have not been notarized by Apple. |
| Windows · x64 | [EXE][exe] · [ZIP][win-zip] | The EXE installs for the current user. For a portable copy, extract the ZIP. |
| Linux · x64 | [DEB][deb] · [AppImage][appimage] · [tar.gz][tar] | Requires glibc 2.39 or later and a graphical desktop. |

[Latest release and SHA-256 checksums][releases] · Open Settings in the lower left to check for updates manually or enable checks at startup. HelloMark verifies the signature on the 2.x update manifest and the SHA-256 digest of the installer.

## Write in the document

Drag a Markdown file into the window and click anywhere in the formatted text to edit it. Press `⌘/` or `Ctrl+/` to check the source. Both views share the same undo history.

- Type directly in a **table** and move between cells with `Tab`. Paste rows from a spreadsheet to expand the table. Click inside a **code block** to reveal the language menu, where you can change syntax highlighting or copy the code.
- **Paste a screenshot** into a new document. On first save, HelloMark puts images in an adjacent `assets/` folder by default and links them with relative paths. To create a link, select text and paste a URL.
- Jump to a heading in the **outline**. Press `Esc` to leave focus mode and restore your sidebar layout.
- Right-click in the **file tree** to create, rename or move files. Folder searches include unsaved edits in open documents.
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

HelloMark uses Rust and GPUI Kit. It lays out text around the visible area and runs folder searches in the background. Install stable Rust and your platform’s build tools, then run these commands from the repository root.

```sh
cargo run --release --locked
cargo test --release --locked --features verify
python3 scripts/package.py
```

Packaging requires Python 3.10+ and writes to `release/`. On Windows, add NSIS’s `makensis` to PATH. See the [build workflow](.github/workflows/desktop.yml) for Linux dependencies and the [test and performance notes (Chinese)](docs/verification.md) for methods, environments and known limitations.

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
