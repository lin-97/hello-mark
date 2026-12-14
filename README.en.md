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
  <a href="#download-and-install">Download 1.1.1</a> ·
  <a href="#try-the-sample-note">Quick start</a> ·
  <a href="#keyboard-shortcuts">Shortcuts</a> ·
  <a href="#development">Development</a> ·
  <a href="LICENSE">MIT License</a>
</p>

![HelloMark showing a cycling journal with an editable table, highlighted code and tasks between the file tree and the outline](docs/editor.png)

## Download and install

Choose the [HelloMark 1.1.1](https://github.com/lin-97/hello-mark/releases/tag/v1.1.1) installer for your system. The app interface and bundled examples are in Simplified Chinese.

| Platform | Download | Installation |
| --- | --- | --- |
| Windows x64 | [Download EXE](https://github.com/lin-97/hello-mark/releases/download/v1.1.1/HelloMark_1.1.1_x64-setup.exe) | Run the installer. |
| macOS on Apple silicon | [Download DMG](https://github.com/lin-97/hello-mark/releases/download/v1.1.1/HelloMark_1.1.1_aarch64.dmg) | Open the disk image and drag HelloMark into Applications. |
| Linux x64 (Debian / Ubuntu) | [Download DEB](https://github.com/lin-97/hello-mark/releases/download/v1.1.1/HelloMark_1.1.1_amd64.deb) | Install the package with your system package manager. |
| Linux x64 | [Download AppImage](https://github.com/lin-97/hello-mark/releases/download/v1.1.1/HelloMark_1.1.1_amd64.AppImage) | Make the file executable and run it. |

Check your download against the [SHA-256 checksums](https://github.com/lin-97/hello-mark/releases/download/v1.1.1/SHA256SUMS.txt). This release has no publisher signature or macOS notarization. On Windows, setup needs an internet connection if it has to install the WebView2 Runtime.

**macOS**　If macOS reports that 1.1.0 is damaged, download the 1.1.1 DMG and replace HelloMark in Applications. This version fixes the app bundle signature. If macOS cannot verify the developer, check the download source and SHA-256, then see [Apple’s guidance](https://support.apple.com/en-us/102445).

**Desktop updates** — If you use 1.0.0, install 1.1.1 manually. From 1.1.0 onward, you can check GitHub for stable releases in Settings (设置). After the download passes signature verification, save your document and choose Install and restart (安装并重启). You can turn off startup checks. [Release guide in Chinese](docs/desktop-updates.md)

## Try the sample note

In the sidebar, expand **写作示例** (Writing examples) and open [周末骑行日志.md](src/guide/写作示例/周末骑行日志.md) (Weekend cycling journal). Your first save prompts you for a local path and leaves the original example intact.

1. **Edit the route.** Click `9 km` in the table and type a new distance. Press `Tab` to advance one cell or add a row from the last cell. Right-click to insert or delete rows and columns, or change alignment.
2. **Inspect the Markdown.** Check a task at the bottom of the note, then click the source button in the lower right to see `- [x]`. Both views share a document and undo history.
3. **Edit code.** Click inside a code block to edit it. Line numbers return when you move outside the block. Add a language such as `ts`, `rust` or `python` to the opening fence for syntax highlighting.
4. **Find a passage.** Open [workspace search](docs/workspace-search.png), type `码头` (pier) and press Enter to jump to a match. Search returns up to 100 matching lines from saved Markdown files in the current folder and its subfolders.

### Long documents and local files

- [Collapse sections](docs/folded-outline.png) in the outline on the right. Heading search still finds nested headings inside collapsed sections. In [narrow windows](docs/compact.png), the outline floats over the editor so the text keeps its width.
- Reopen any of your five most recently saved documents in the same window to restore the cursor, scroll position and undo history, provided the file contents are unchanged.
- When you pause typing, HelloMark keeps a local recovery draft. Saving preserves the original line endings and UTF-8 BOM, if present. If another app has changed the file, HelloMark prompts you before saving.
- Save the note before pasting PNG, JPEG, GIF or WebP images. HelloMark puts them in an adjacent `assets` folder. When moving an HTML export from the **更多** (More) menu, keep the images at the same relative paths.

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

Use `npm run dev` to preview the interface in a browser. Saving there downloads a file. Use the desktop app to save in place, watch for external changes, paste images or export HTML.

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

The [large document test](tests/performance.mjs) opens 1.14 MB and 10.8 MB documents and inserts text five times per document at 950 ms intervals. `statsMs` measures the delay from input to the character count update, including the debounce interval. `tasks` records long tasks on the main thread. The test excludes IME composition and end-to-end input latency in native windows.

Pushes to `dev` and pull requests targeting `dev` trigger [automated checks](.github/workflows/desktop.yml). Pushes and manual runs also build installers for all three platforms after checks pass. The test builds are available in [GitHub Actions](https://github.com/lin-97/hello-mark/actions/workflows/desktop.yml) for 14 days.

</details>

## License

HelloMark is available under the [MIT License](LICENSE).
