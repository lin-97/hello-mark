<p align="center"><img src="assets/mark.png" width="64" height="64" alt=""></p>

<h1 align="center">HelloMark 2.0</h1>

<p align="center"><a href="README.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <strong>English</strong> · <a href="README.ja.md">日本語</a></p>

A native Markdown editor built with Rust and GPUI Kit. Write directly in formatted paragraphs, table cells and highlighted code blocks.

**This is the 2.0 preview.** Development on `dev` is dedicated to 2.0. The [`main` branch](https://github.com/lin-97/hello-mark/tree/main) retains 1.x. [Download the stable 1.x release](https://github.com/lin-97/hello-mark/releases/tag/v1.6.1).

## Try the preview

Open a successful `dev` run in [GitHub Actions](https://github.com/lin-97/hello-mark/actions/workflows/desktop.yml?query=branch%3Adev) and download your platform's artifact. Extract it and verify the package with the included SHA-256 checksum.

| Platform | Package |
| --- | --- |
| Apple Silicon Mac | Drag the app from the DMG to Applications, or use the ZIP. Both are ad hoc signed and lack Apple notarization |
| Windows x64 | Per-user EXE installer or portable ZIP |
| Linux x64 | DEB, AppImage or tar.gz. Requires glibc 2.39+ and a graphical desktop |

**Use copies while testing the preview.** Press ⌘S (Ctrl+S on Windows and Linux) to save, or add Shift to save as a new file. When another app changes a file, HelloMark reloads it if you have no unsaved edits. Otherwise, the title bar offers to save your work as a copy.

- Unsaved changes are backed up locally and restored on startup. When closing, you can keep the draft or discard your changes.
- Paste screenshots or image files directly. On first save, HelloMark places the images in an adjacent `assets/` folder and uses relative paths in Markdown.
- Use ⌘⇧F to search a folder and jump to a match. Navigate back and forward with ⌘[ and ⌘] without losing your scroll position, selection or undo history.
- Hover over any file or folder to see its full path. Right-click to create, rename, move, copy a path or send an item to the trash.
- Import a [1.x backup](docs/verification.md#从-1x-导入) from Settings. Restore just the draft to keep your current preferences.
- A blue arrow next to Settings indicates a signed 2.x update. Confirm the background download, then choose when to install the verified package.
- Use the More menu to export standalone HTML, print or save a PDF. macOS supports direct PDF export. Windows and Linux use the browser print dialog.
- Open or drop a Markdown file. Formatted and source views share an undo history.
- Continue lists inside nested quotes, toggle bold or italics across paragraphs, or paste a new URL over a selected link label to update its destination.
- Edit cells directly, use the context menu to adjust rows, columns or alignment, and press Tab to move to the next cell.
- Click task checkboxes and change the language of the focused code block. Leaving focus mode restores the previous sidebar layout.

## Build from source

Run these commands at the repository root with the latest stable Rust toolchain and your system compiler. Packaging and fixture generation require Python 3.10 or later. See the [workflow](.github/workflows/desktop.yml) for Linux dependencies. Windows packaging also requires NSIS with `makensis` on PATH.

```sh
cargo run --release --locked
cargo test --release --locked --features verify
python3 scripts/package.py
```

Find packages and checksums in `release/`. Pull requests and pushes to `dev` build and test all three platforms. A `v2.*` tag matching the Cargo version creates a draft prerelease. See [shortcuts, interaction tests and measurements (Chinese)](docs/verification.md).

[MIT](LICENSE) · [Lucide](LICENSE-LUCIDE)
