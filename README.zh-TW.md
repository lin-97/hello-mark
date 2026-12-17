<p align="center"><img src="docs/images/hellomark.png" width="72" height="72" alt=""></p>

<h1 align="center">HelloMark</h1>

<p align="center">
  <strong>為專注寫作打造的高效能 Markdown 編輯器</strong><br>
  在極簡介面中直接編輯排版後的內文，文件以 .md 檔案儲存在本機。
</p>

<p align="center"><a href="README.md">简体中文</a> · <strong>繁體中文</strong> · <a href="README.en.md">English</a> · <a href="README.ja.md">日本語</a></p>

<p align="center">
  <a href="#下載與安裝"><strong>下載 2.0.4</strong></a> ·
  <a href="#hellomark-2x">2.x 特色</a> ·
  <a href="#效能實測">效能實測</a> ·
  <a href="#從-1x-升級">從 1.x 升級</a> ·
  <a href="#常用快捷鍵">常用快捷鍵</a>
</p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/editor-dark.png">
  <img src="docs/images/editor-light.png" alt="在 macOS 版 HelloMark 編輯攝影筆記，左側是檔案清單，中央是曝光參數表與 Python 程式碼，右側是文件大綱。">
</picture>

## HelloMark 2.x

HelloMark 從 1.x 的 Tauri 和 CodeMirror 6 遷移到 **Rust 和 GPUI Kit**，重寫了桌面介面和編輯器核心。輸入、排版和繪製都在原生視窗中完成。原有的 Markdown 檔案和圖片資料夾可以繼續使用。

按 `⌘⇧Enter`（Windows 和 Linux 用 `Ctrl+Shift+Enter`）進入**專注模式**，隱藏檔案清單、大綱和狀態列。按 `Esc` 還原先前的版面，也會保留原有的選取範圍。程式碼區塊的語言選單只在編輯該區塊時出現。

### 從 1.x 到 2.x

| 寫作情境 | 1.x（1.6.1） | 2.x（2.0.0） |
| --- | --- | --- |
| 編輯表格 | 點選儲存格後切換至單行輸入框 | 直接在儲存格裡輸入，文字格式隨輸入即時更新 |
| 尋找剛寫的句子 | 資料夾搜尋讀取磁碟上已儲存的內容 | 已開啟的檔案會搜尋目前編輯的內容，儲存前也找得到 |
| 同時寫幾篇文章 | 自動備份目前文件的一份草稿 | 分別備份多篇文件，重新啟動後還原各自的選取範圍與閱讀位置 |
| 在 Mac 上匯出 PDF | 從列印對話框另存為 PDF | 從編輯器直接匯出 A4 PDF |

## 效能實測

2.x 只為可視範圍附近的內容排版，按需載入圖片，並在背景搜尋資料夾。

在 Apple M5（16 GiB，macOS 27.0.1）上，2.0.0 開啟 **1 MB** 和 **10 MB** 混合排版文件的首屏繪製時間中位數分別為 **15.4 ms** 和 **31.9 ms**。每個檔案測量 10 次，從發出開啟要求計至 CPU 產生首屏繪製指令。

下表是同一台 Mac 上插入單一字元的 P95 耗時，即 95% 的插入操作在此時間內完成。

| 輸入位置 | 1.6.1 · 指令到瀏覽器同步排版 | 2.0.0 · 輸入事件到原生繪製指令 |
| --- | ---: | ---: |
| 20 節文件首段 | 1.910 ms | 0.228 ms |
| 350 節文件首段 | 2.470 ms | 0.214 ms |
| 20 列資料表首列 | 2.230 ms | 0.151 ms |
| 1,000 列資料表首列 | 2.780 ms | 0.136 ms |

兩個版本的計時終點與表格編輯方式不同。以上數據反映各自的編輯處理時間，不含螢幕顯示時間，無法直接換算為加速倍數。[另見 2.0 候選版的 macOS 輸入與畫面呈現紀錄（簡體中文）](docs/verification.md#rc3-中的-macos-输入)

## 下載與安裝

**還在使用 1.x 嗎？** 安裝前請先[匯出草稿與偏好設定](#從-1x-升級)。已儲存的 Markdown 檔案可以直接開啟。

| 平台 | 下載 | 安裝說明 |
| --- | --- | --- |
| macOS · Apple Silicon | [DMG][dmg] · [ZIP][mac-zip] | 開啟 DMG，將應用程式拖入「應用程式」資料夾。僅有臨時簽章，未經 Apple 公證。 |
| Windows · x64 | [EXE][exe] · [ZIP][win-zip] | EXE 會為目前使用者安裝，ZIP 解壓縮後即可執行。 |
| Linux · x64 | [DEB][deb] · [AppImage][appimage] · [tar.gz][tar] | 需要 glibc 2.39 以上版本及圖形桌面環境。 |

[最新版本與 SHA-256 校驗檔][releases] · 在左下角的設定中可手動檢查更新，或開啟啟動時檢查。HelloMark 會驗證 2.x 更新清單的數位簽章及安裝檔的 SHA-256。

如果 2.0.0 至 2.0.3 持續無法檢查更新，請先儲存文件，再從上表手動安裝 2.0.4。新版直接讀取 GitHub 的簽章清單，檢查進度和結果都會顯示在「設定 → 更新」中。

## 在同一頁裡寫作

把 Markdown 檔案拖進視窗，直接點選排版後的內文就能編輯。按 `⌘/` 或 `Ctrl+/` 切換到原始碼，切回來後仍可復原剛才的編輯。

- 選取文字後，可用浮動工具列或右鍵選單調整格式、編輯連結。可在**設定 → 編輯與檔案**關閉浮動工具列。
- 內文預設為 15 px、1.6 倍行高。在**設定 → 排版**調整字型、字級、行高、段落間距與內文寬度。在**設定 → 程式碼區塊**調整程式碼字級與行高、顯示或隱藏行號。開啟「一律使用深色程式碼區塊」後，淺色內文也能搭配深色程式碼區塊。支援 Java、SQL、JavaScript、TypeScript、Python、Rust 和 JSON 語法醒目提示。
- 在**表格**裡直接輸入，按 `Tab` 移到下一格。從試算表貼上多列資料時，表格會自動擴展。點進**程式碼區塊**，即可在右下角分別複製程式碼或切換語言。
- 直接**貼上螢幕截圖**。首次儲存新文件時，HelloMark 預設會將圖片放在文件旁的 `assets/` 資料夾，以相對路徑引用。選取文字後貼上網址即可建立連結。
- 網路圖片進入可見範圍時會向圖片所在網站發出請求。可在**設定 → 編輯與檔案**中關閉「載入網路圖片」。
- 拖曳檔案欄右緣調整寬度。長文在展開**大綱**時仍顯示內文捲軸，可拖曳瀏覽。
- 從**大綱**跳到標題。在檔案清單按右鍵即可新增、重新命名或移動檔案。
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
| 切換全螢幕 | `F11` | `F11` |
| 開啟設定 | `⌘,` | `Ctrl+,` |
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

請安裝穩定版 Rust 和系統編譯工具，在專案根目錄執行以下指令。

```sh
cargo run --release --locked
cargo test --release --locked --features verify
python3 scripts/package.py
```

打包需要 Python 3.10 以上版本，輸出位於 `release/`。Windows 需將 NSIS 的 `makensis` 加入 PATH。Linux 相依套件請參閱[建置流程](.github/workflows/desktop.yml)。[互動測試與效能紀錄（簡體中文）](docs/verification.md)列出測試環境、方法與已知限制。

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
