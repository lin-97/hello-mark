<p align="center"><img src="assets/mark.png" width="72" height="72" alt=""></p>

<h1 align="center">HelloMark</h1>

<p align="center">專注寫作的原生 Markdown 編輯器，文件以 .md 檔案儲存在本機。</p>

<p align="center"><a href="README.md">简体中文</a> · <strong>繁體中文</strong> · <a href="README.en.md">English</a> · <a href="README.ja.md">日本語</a></p>

<p align="center">
  <a href="#下載與安裝"><strong>下載 2.0.0</strong></a> ·
  <a href="#從-1x-升級">從 1.x 升級</a> ·
  <a href="#常用快捷鍵">常用快捷鍵</a>
</p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/editor-dark.png">
  <img src="docs/images/editor-light.png" alt="在 macOS 版 HelloMark 編輯攝影筆記，左側是檔案清單，中央是曝光參數表與 Python 程式碼，右側是文件大綱。">
</picture>

## 下載與安裝

**還在使用 1.x 嗎？** 安裝前請先[匯出草稿與偏好設定](#從-1x-升級)。已儲存的 Markdown 檔案可以直接開啟。

| 平台 | 下載 | 安裝說明 |
| --- | --- | --- |
| macOS · Apple Silicon | [DMG][dmg] · [ZIP][mac-zip] | 開啟 DMG，將應用程式拖入「應用程式」資料夾。僅有臨時簽章，未經 Apple 公證。 |
| Windows · x64 | [EXE][exe] · [ZIP][win-zip] | EXE 會為目前使用者安裝，ZIP 解壓縮後即可執行。 |
| Linux · x64 | [DEB][deb] · [AppImage][appimage] · [tar.gz][tar] | 需要 glibc 2.39 以上版本及圖形桌面環境。 |

[最新版本與 SHA-256 校驗檔][releases] · 在左下角的設定中可手動檢查更新，或開啟啟動時檢查。HelloMark 會驗證 2.x 更新清單的數位簽章及安裝檔的 SHA-256。

## 在同一頁裡寫作

把 Markdown 檔案拖進視窗，直接點選排版後的內文就能編輯。按 `⌘/` 或 `Ctrl+/` 切換到原始碼，切回來後仍可復原剛才的編輯。

- 在**表格**裡直接輸入，按 `Tab` 移到下一格。從試算表貼上多列資料時，表格會自動擴展。點進**程式碼區塊**，再點右上角的語言名稱，即可切換語法醒目提示或複製程式碼。
- 直接**貼上螢幕截圖**。首次儲存新文件時，HelloMark 預設會將圖片放在文件旁的 `assets/` 資料夾，以相對路徑引用。選取文字後貼上網址即可建立連結。
- 從**文件大綱**跳到標題。按 `Esc` 結束專注模式，還原原本的側邊欄配置。
- 在**檔案清單**按右鍵即可新增、重新命名或移動檔案。搜尋整個資料夾時，結果也包含已開啟文件中尚未儲存的變更。
- 從右上角的「更多」匯出可離線閱讀的 **HTML**。macOS 可直接匯出 PDF，Windows 和 Linux 則透過瀏覽器列印成 PDF。

### 草稿與原始檔案

編輯時，HelloMark 會在本機自動備份草稿。按下 `⌘S` 或 `Ctrl+S` 才會寫回原始檔案。保留草稿後結束程式，下次啟動時會還原內文、選取範圍和閱讀位置。

如果其他程式修改了同一個檔案，尚未編輯的文件會自動重新載入。若有未儲存的變更，HelloMark 會保留目前的內容，並提示你另存副本。

## 常用快捷鍵

| 操作 | macOS | Windows / Linux |
| --- | --- | --- |
| 快速開啟 | `⌘K` | `Ctrl+K` |
| 跳至標題 | `⌘⇧K` | `Ctrl+Shift+K` |
| 搜尋資料夾 | `⌘⇧F` | `Ctrl+Shift+F` |
| 切換原始碼 | `⌘/` | `Ctrl+/` |
| 切換專注模式 | `⌘⇧Enter` | `Ctrl+Shift+Enter` |
| 切換淺色、深色與跟隨系統 | `⌘⇧T` | `Ctrl+Shift+T` |
| 插入表格 | `⌘⌥T` | `Ctrl+Alt+T` |
| 插入程式碼區塊 | `⌘⌥C` | `Ctrl+Alt+C` |
| 匯出 HTML | `⌘⇧E` | `Ctrl+Shift+E` |
| 匯出 PDF | `⌘⇧P` | `Ctrl+Shift+P` |

## 從 1.x 升級

1. 儲存編輯中的檔案並結束 1.x。下載並解壓縮適用於 [macOS][export-mac]、[Windows][export-win] 或 [Linux][export-linux] 的匯出工具。
2. 執行 **HelloMark Export**，選擇「导出 1.x 数据」，將 JSON 備份儲存在本機。備份含有明文草稿與檔案路徑，請妥善保管，並保留原來的圖片資料夾。
3. 手動安裝 2.0，開啟左下角的設定，選擇「导入 1.x 数据」。選「全部导入」可合併最近開啟的檔案與收藏，並套用備份中的設定。只想找回草稿時，選擇「仅恢复草稿副本」。

2.0 預覽版使用獨立的資料夾，請先將需要的草稿另存為檔案。

## 從原始碼建置

HelloMark 使用 Rust 和 GPUI Kit 開發，依可視範圍排版，資料夾搜尋在背景執行。請安裝穩定版 Rust 和系統編譯工具，在專案根目錄執行以下指令。

```sh
cargo run --release --locked
cargo test --release --locked --features verify
python3 scripts/package.py
```

打包需要 Python 3.10 以上版本，輸出位於 `release/`。Windows 需將 NSIS 的 `makensis` 加入 PATH。Linux 相依套件請參閱[建置流程](.github/workflows/desktop.yml)。[互動測試與效能紀錄（簡體中文）](docs/verification.md)列出測試環境、方法與已知限制。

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
