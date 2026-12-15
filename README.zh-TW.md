<p align="center">
  <img src="src-tauri/icons/128x128.png" width="72" height="72" alt="">
</p>

<h1 align="center">HelloMark</h1>

<p align="center">
  <a href="README.md">简体中文</a> ·
  <strong>繁體中文</strong> ·
  <a href="README.en.md">English</a> ·
  <a href="README.ja.md">日本語</a>
</p>

<p align="center">
  在本機撰寫 Markdown，邊寫邊看排版。<br>
  支援 macOS、Windows 和 Linux。
</p>

<p align="center">
  <a href="#下載與安裝">下載 1.6.0</a> ·
  <a href="#試寫一篇筆記">開始試寫</a> ·
  <a href="#快速鍵">快速鍵</a> ·
  <a href="#本機開發">本機開發</a> ·
  <a href="LICENSE">MIT 授權</a>
</p>

![HelloMark 的週末騎行日誌，左側是檔案樹，內文包含表格、程式碼與待辦事項，右側是文件大綱](docs/editor.png)

## 下載與安裝

請依作業系統選擇 [HelloMark 1.6.0](https://github.com/lin-97/hello-mark/releases/tag/v1.6.0) 安裝檔。應用程式介面使用簡體中文。

| 系統 | 下載 | 安裝方法 |
| --- | --- | --- |
| Windows x64 | [下載 EXE](https://github.com/lin-97/hello-mark/releases/download/v1.6.0/HelloMark_1.6.0_x64-setup.exe) | 執行安裝程式 |
| macOS Apple Silicon | [下載 DMG](https://github.com/lin-97/hello-mark/releases/download/v1.6.0/HelloMark_1.6.0_aarch64.dmg) | 開啟磁碟映像檔，將 HelloMark 拖到「應用程式」 |
| Linux x64（Debian / Ubuntu） | [下載 DEB](https://github.com/lin-97/hello-mark/releases/download/v1.6.0/HelloMark_1.6.0_amd64.deb) | 使用系統的套件管理工具安裝 |
| Linux x64 | [下載 AppImage](https://github.com/lin-97/hello-mark/releases/download/v1.6.0/HelloMark_1.6.0_amd64.AppImage) | 授予檔案執行權限後開啟 |

可使用 [SHA-256 校驗碼](https://github.com/lin-97/hello-mark/releases/download/v1.6.0/SHA256SUMS.txt) 核對下載的檔案。本版未使用發行者憑證簽署，也未經 macOS 公證。若 Windows 缺少 WebView2 Runtime，首次安裝時需要連網。

**macOS**　若 1.1.0 顯示「已損毀」，請下載 1.6.0 的 DMG，替換「應用程式」內的 HelloMark。若系統仍無法驗證開發者，請核對下載來源和 SHA-256，參閱 [Apple 的說明](https://support.apple.com/zh-tw/102445)。

**桌面版更新**　1.0.0 使用者請手動安裝 1.6.0。使用 1.1.x 時，可從「更多 → 检查更新」升級。下載並通過簽章驗證後，儲存文件再選擇「安装并重启」。可在「设置」關閉啟動時自動檢查。[發行維護說明](docs/desktop-updates.md)

## 試寫一篇筆記

HelloMark 預設開啟空白文件，有未儲存的草稿時會自動復原。使用側欄底部的主題按鈕或前往「设置」，即可選擇淺色、深色或跟隨系統。重新啟動後會保留選擇。

偵測到新版本時，「设置」右側會顯示藍色向上箭頭。將游標移到箭頭上即可查看版本號，點選可開啟「在线更新」。也可從「更多」手動檢查更新。

1. **編輯表格。** 點選儲存格即可修改，按 `Tab` 移到下一格。在最後一格按 `Tab` 可新增一列。按滑鼠右鍵可插入或刪除列與欄，也能調整對齊方式。
2. **查看 Markdown 原始碼。** 勾選一項待辦事項，再點選右下角的原始碼按鈕，查看對應的 `- [x]` 標記。兩種模式共用同一份文件和復原記錄。
3. **編輯程式碼。** 點選程式碼區塊開始編輯，離開區塊後會再次顯示行號。在開頭的圍欄標記後加上 `ts`、`rust` 或 `python` 等語言名稱，即可顯示對應的語法上色。
4. **找回一段文字。** 開啟資料夾後，在[工作區全文搜尋](docs/workspace-search.png)中輸入關鍵字，按 Enter 跳到符合的段落。搜尋範圍涵蓋目前資料夾與子資料夾中已儲存的 Markdown 檔案，最多顯示 100 行結果。

### 長篇文件與本機檔案

- 右側大綱可[依章節收合](docs/folded-outline.png)。搜尋標題時，也能找到收合的子標題。[窄視窗](docs/compact.png)使用浮動大綱，內文寬度維持不變。
- 在同一個視窗重新開啟最近 5 份已儲存的文件時，若檔案內容未變，可還原游標、捲動位置和復原記錄。
- 暫停輸入後，HelloMark 會在本機保留目前文件的復原草稿。儲存時保留原有的 UTF-8 BOM 與換行格式。若其他程式修改了檔案，儲存前會顯示提示。
- 可直接貼上 PNG、JPEG、GIF 或 WebP 圖片。網頁版會將圖片嵌入 Markdown。桌面版已儲存文件的新圖片會寫入同一目錄的 `assets`，移動文件時請保留相對路徑。從 1.3.0 起，新文件首次儲存時預設將這次貼上的圖片存入 `assets`，可在設定中關閉。

**寫作與檔案管理**　按住 `⌘` 或 `Ctrl` 點擊連結即可開啟網頁、工作區內的相對 Markdown 檔案及標題錨點。單獨一段輸入 `[TOC]` 可產生目錄。即時排版可貼上網頁清單和表格，原始碼模式保留純文字。右鍵選單提供段落格式和插入表格，`⌘/Ctrl + 1–6` 設定標題，`0` 還原段落。

桌面版開啟資料夾後，右鍵點擊檔案樹即可新增、重新命名、移動或移至垃圾桶。支援拖入圖片。跨資料夾「另存新檔」會複製相對路徑的 PNG、JPEG、GIF、WebP 並更新連結。「移動」只移動所選項目。

**列印與匯出**　點選「更多」或按 `⌘/Ctrl + P` 預覽全文。在系統列印視窗選擇「儲存為 PDF」或 PDF 印表機。獨立 HTML 內嵌樣式、語法醒目提示和可讀取的本機圖片，遠端圖片顯示替代文字。展開右側大綱時隱藏正文捲軸，正文仍可捲動。

## 快速鍵

| 操作 | macOS | Windows / Linux |
| --- | --- | --- |
| 新增文件 | ⌘ N | Ctrl + N |
| 開啟檔案 / 資料夾 | ⌘ O / ⌘ ⇧ O | Ctrl + O / Ctrl + Shift + O |
| 儲存 / 另存新檔 | ⌘ S / ⌘ ⇧ S | Ctrl + S / Ctrl + Shift + S |
| 依檔名快速開啟 | ⌘ K | Ctrl + K |
| 跳到標題 | ⌘ ⇧ K | Ctrl + Shift + K |
| 搜尋整個工作區 | ⌘ ⇧ F | Ctrl + Shift + F |
| 在目前文件中尋找與取代 | ⌘ F | Ctrl + F |
| 切換即時排版與原始碼 | ⌘ / | Ctrl + / |
| 粗體 / 斜體 | ⌘ B / ⌘ I | Ctrl + B / Ctrl + I |
| 顯示或隱藏側邊欄 | ⌘ ⇧ L | Ctrl + Shift + L |
| 循環切換主題 | ⌘ ⇧ T | Ctrl + Shift + T |
| 離開專注模式 | Esc | Esc |

## 本機開發

HelloMark 使用 Tauri 2 和 Rust 讀寫本機檔案，介面以 React 和 CodeMirror 6 建構。編輯器只繪製可視範圍附近的內容，由 Web Worker 依修改的行更新字數與標題索引。

安裝 Node.js 24、Rust 穩定版與對應平台的 [Tauri 建置相依套件](https://v2.tauri.app/start/prerequisites/)，再執行以下指令。

```sh
git clone https://github.com/lin-97/hello-mark.git
cd hello-mark
npm ci
npm run desktop
```

執行 `npm run dev` 可在瀏覽器預覽介面。瀏覽器會以下載檔案的方式儲存。直接寫回原檔和監看檔案變更 需要使用桌面版。

<details>
<summary>建置安裝檔</summary>

| 目標 | 指令 |
| --- | --- |
| 目前平台 | `npm run package` |
| macOS | `npm run tauri -- build --bundles dmg` |
| Windows | `npm run tauri -- build --bundles nsis` |
| Linux | `npm run tauri -- build --bundles deb` |

原生建置的安裝檔位於 `src-tauri/target/release/bundle/`。若要在 macOS 上交叉編譯 Windows x64 版本，請安裝 `mingw-w64` 與 `makensis`，執行 `rustup target add x86_64-pc-windows-gnu`，再執行 `npm run package:win`。請分發 NSIS 安裝檔，其中包含 GNU 版本需要的 `WebView2Loader.dll`。

</details>

<details>
<summary>測試與效能量測</summary>

瀏覽器測試預設使用本機 Chrome。效能測試會讀取正式建置的檔案，請先執行第一個指令。

```sh
npm run build
npm test
npm run test:ui
npm run test:perf
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo clippy --manifest-path src-tauri/Cargo.toml --locked --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml --locked
```

[效能測試](tests/performance.mjs)開啟 1.14 MB 和 10.8 MB 長文、多標題文件、大表格、長程式碼區塊及內嵌圖片，每種樣本連續輸入 100 次。檢查編輯區元素數、輸入至下一幀的估計時間（P95 ≤ 32 ms）、字數及主執行緒長任務。不含輸入法組字或原生視窗的端到端延遲。

推送至 `dev` 或提交以 `dev` 為目標的 PR 時，會執行[自動檢查](.github/workflows/desktop.yml)。推送或手動執行工作流程時，通過檢查後還會產生三個平台的測試版，可從 [GitHub Actions](https://github.com/lin-97/hello-mark/actions/workflows/desktop.yml) 下載，保留 14 天。

發版合入 `dev` 時，在提交訊息加入 `[skip package]` 可只執行檢查，由正式標籤統一打包。macOS 預設原生建置 Apple Silicon 應用程式，並檢查架構和簽章。若 ARM 執行器容量不足，等原任務結束後，可在 Actions 選擇同一標籤並勾選 Intel Mac 交叉編譯。

</details>

## 授權條款

HelloMark 採用 [MIT 授權條款](LICENSE)。

