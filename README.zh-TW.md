<p align="center"><img src="assets/mark.png" width="64" height="64" alt=""></p>

<h1 align="center">HelloMark 2.0</h1>

<p align="center"><a href="README.md">简体中文</a> · <strong>繁體中文</strong> · <a href="README.en.md">English</a> · <a href="README.ja.md">日本語</a></p>

專注寫作的原生 Markdown 編輯器。以 Rust 和 GPUI Kit 開發，可直接在排版後的內文、表格和程式碼區塊中編輯。

**這是 2.0 預覽版。** `dev` 只開發 2.0，[`main`](https://github.com/lin-97/hello-mark/tree/main) 保留 1.x。[下載 1.x 正式版](https://github.com/lin-97/hello-mark/releases/tag/v1.6.1)

## 試用預覽版

在 [GitHub Actions](https://github.com/lin-97/hello-mark/actions/workflows/desktop.yml?query=branch%3Adev) 開啟成功的 `dev` 建置，從 Artifacts 下載對應平台的封存檔。解壓縮後可用隨附的 SHA-256 檔案驗證下載內容。

| 平台 | 產物 |
| --- | --- |
| Apple Silicon Mac | 開啟 DMG 後拖至「應用程式」，另提供 ZIP。應用程式由本機簽署，未經 Apple 公證 |
| Windows x64 | 目前使用者的 EXE 安裝程式或免安裝 ZIP |
| Linux x64 | DEB、AppImage 與 tar.gz，需要 glibc 2.39 以上版本和圖形環境 |

**預覽期間建議使用副本測試。** 按 ⌘S（Windows、Linux 用 Ctrl+S）儲存目前檔案，加按 Shift 可另存新檔。其他程式修改檔案後，未編輯的文件會自動更新。若有尚未儲存的變更，標題列會提示另存新檔。

- 未儲存的變更會自動備份至本機草稿，重新啟動時復原。關閉時可選擇保留草稿或捨棄變更。
- 直接貼上截圖或圖片檔。首次儲存時，圖片會存放在文件旁的 `assets/` 資料夾，Markdown 使用相對路徑。
- 按 ⌘⇧F 搜尋資料夾，直接跳到相符文字。用 ⌘[ 和 ⌘] 在文件間切換，保留閱讀位置、選取範圍和復原記錄。
- 將游標移到檔案或資料夾上可檢視完整路徑。按右鍵可新增、重新命名、移動、複製路徑或移到垃圾桶。
- 在設定中[匯入 1.x 備份](docs/verification.md#从-1x-导入)，可只還原草稿，保留目前的設定。
- 偵測到已簽署的 2.x 更新時，設定旁會顯示藍色箭頭。確認後在背景下載，驗證通過再由你決定何時安裝。
- 從「更多」匯出獨立 HTML、列印或儲存 PDF。macOS 可直接匯出 PDF，Windows 和 Linux 使用瀏覽器列印。
- 開啟或拖入 Markdown 檔案，切換排版與原始碼時保留復原記錄。
- 在多層引文中接續清單，跨段切換粗體或斜體。選取現有連結的文字後貼上新網址，就能直接更換連結位址。
- 在儲存格內直接編輯，按右鍵增刪欄列或設定對齊方式。按 Tab 移到下一格。
- 點選核取方塊完成任務，在程式碼區塊內切換語言。退出專注模式後還原側欄配置。

## 本機開發

在儲存庫根目錄使用最新穩定版 Rust 及系統編譯工具。打包和產生測試樣本需要 Python 3.10 以上版本。Linux 相依套件請參閱[建置流程](.github/workflows/desktop.yml)。Windows 打包還需將 NSIS 的 `makensis` 加入 PATH。

```sh
cargo run --release --locked
cargo test --release --locked --features verify
python3 scripts/package.py
```

預覽包與校驗檔位於 `release/`。PR 和 `dev` 推送會執行三個平台的建置及單元測試。符合 Cargo 版本的 `v2.*` 標籤會建立預發行草稿。[快捷鍵、原生互動驗證與效能記錄（簡體中文）](docs/verification.md)

[MIT](LICENSE) · [Lucide](LICENSE-LUCIDE)
