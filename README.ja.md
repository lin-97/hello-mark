<p align="center"><img src="docs/images/hellomark.png" width="72" height="72" alt=""></p>

<h1 align="center">HelloMark</h1>

<p align="center">
  <strong>執筆に集中できる、高速でシンプルな Markdown エディター。</strong><br>
  整形された本文を直接編集し、手元の端末に .md ファイルとして保存できます。
</p>

<p align="center"><a href="README.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.en.md">English</a> · <strong>日本語</strong></p>

<p align="center">
  <a href="#ダウンロードとインストール"><strong>2.0.4 をダウンロード</strong></a> ·
  <a href="#hellomark-2x">2.x の特徴</a> ·
  <a href="#性能測定">性能測定</a> ·
  <a href="#1x-からの移行">1.x からの移行</a> ·
  <a href="#キーボードショートカット">キーボードショートカット</a>
</p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/editor-dark.png">
  <img src="docs/images/editor-light.png" alt="macOS 版 HelloMark で撮影ノートを編集している画面。左にファイル一覧、中央に露出設定の表と Python コード、右に文書のアウトラインが表示されています。">
</picture>

## HelloMark 2.x

2.x では 1.x の Tauri と CodeMirror 6 から **Rust と GPUI Kit** に移行し、デスクトップの画面と編集エンジンを一新しました。文字入力、レイアウト、描画はネイティブウィンドウで処理します。これまでの Markdown ファイルや画像フォルダーはそのまま使えます。

macOS では `⌘⇧Enter`、Windows と Linux では `Ctrl+Shift+Enter` を押すと**集中モード**に切り替わり、ファイル一覧、アウトライン、ステータスバーが隠れます。`Esc` で選択範囲を保ったまま元の配置に戻れます。言語メニューは編集中のコードブロックだけに表示されます。

### 1.x からの変更点

| 操作 | 1.x（1.6.1） | 2.x（2.0.0） |
| --- | --- | --- |
| 表の編集 | セルにフォーカスすると 1 行の入力欄に切り替わる | セル内で直接入力でき、文字の装飾もその場で更新される |
| 書いたばかりの文を検索 | フォルダー検索の対象は保存済みの内容 | 開いている文書の未保存の変更も検索できる |
| 複数の下書きを並行して編集 | 現在の文書をバックアップ | 文書ごとに下書きを保存し、再起動時にそれぞれの選択範囲とスクロール位置を復元 |
| Mac で PDF を作成 | 印刷ダイアログから PDF として保存 | エディターから直接 A4 の PDF を書き出せる |

## 性能測定

表示領域の周辺をレイアウトし、画像は必要に応じて読み込みます。フォルダー検索はバックグラウンドで実行します。

Apple M5（16 GiB、macOS 27.0.1）で 2.0.0 が文書を開くのにかかった時間の中央値は、**1 MB** で **15.4 ms**、**10 MB** で **31.9 ms** でした。表やコードを含む文書を各 10 回開き、ファイルを開く要求から CPU が最初の描画命令を生成し終えるまでを計測しました。

同じ Mac で 1 文字を挿入した際の処理時間（95 パーセンタイル）を示します。

| 入力位置 | 1.6.1 · コマンドからブラウザーの同期レイアウトまで | 2.0.0 · 入力イベントからネイティブ描画命令の生成まで |
| --- | ---: | ---: |
| 20 節の文書の最初の段落 | 1.910 ms | 0.228 ms |
| 350 節の文書の最初の段落 | 2.470 ms | 0.214 ms |
| 20 行の表の先頭行 | 2.230 ms | 0.151 ms |
| 1,000 行の表の先頭行 | 2.780 ms | 0.136 ms |

両バージョンで計測の終了点と表の編集方法が異なります。画面に表示されるまでの時間は含まないため、体感速度が何倍になったかは算出できません。[2.0 リリース候補版の macOS 入力と画面表示の記録（中国語）](docs/verification.md#rc3-中的-macos-输入)

## ダウンロードとインストール

**1.x をお使いの方へ**　インストール前に[下書きと設定をエクスポート](#1x-からの移行)してください。保存済みの Markdown ファイルはそのまま開けます。

| 環境 | ダウンロード | インストール方法 |
| --- | --- | --- |
| macOS · Apple Silicon | [DMG][dmg] · [ZIP][mac-zip] | DMG を開き、アプリを「アプリケーション」にドラッグします。アドホック署名済みですが、Apple の公証は受けていません。 |
| Windows · x64 | [EXE][exe] · [ZIP][win-zip] | EXE は現在のユーザー用にインストールします。ZIP は展開するだけで使えます。 |
| Linux · x64 | [DEB][deb] · [AppImage][appimage] · [tar.gz][tar] | glibc 2.39 以上とグラフィカルなデスクトップ環境が必要です。 |

[最新版と SHA-256 チェックサム][releases] · 左下の設定から手動で更新を確認できます。起動時の自動チェックも選べます。2.x の更新時には、更新マニフェストの署名とインストーラーの SHA-256 を検証します。

2.0.0～2.0.3 で更新の確認に失敗し続ける場合は、文書を保存し、上の表から 2.0.4 を手動でインストールしてください。新版では GitHub から署名付きマニフェストを直接取得し、「設定 → 更新」に進捗と結果を表示します。

## 表示された文書をそのまま編集

Markdown ファイルをウィンドウにドラッグし、整形された本文をクリックすると編集を始められます。`⌘/` または `Ctrl+/` でソース表示に切り替えても、編集履歴を引き継いで操作を取り消せます。

- 文字を選択し、フローティングツールバーや右クリックメニューから書式やリンクを編集できます。**設定 → 編集とファイル** でツールバーを非表示にできます。
- 本文の初期設定は 15 px、行の高さは文字サイズの 1.6 倍です。**設定 → 組版** でフォント、文字サイズ、行の高さ、段落間隔、本文の幅を変更できます。**コードブロック** では文字サイズ、行の高さ、行番号の表示を変更できます。ライトテーマのままコードブロックだけをダーク表示にすることもできます。Java、SQL、JavaScript、TypeScript、Python、Rust、JSON の構文を色分けします。
- **表**のセルに直接入力し、`Tab` で次のセルに移動できます。表計算ソフトから複数行を貼り付けると、表が自動で広がります。**コードブロック**をクリックすると、右下にコピーと言語切り替えのボタンが表示されます。
- **スクリーンショット**を貼り付けると、初期設定では初回保存時に文書と同じ場所の `assets/` フォルダーに画像を保存し、相対パスで参照します。テキストを選択して URL を貼り付けるとリンクになります。
- 外部画像は表示範囲に入ると配信元から取得します。**設定 → 編集とファイル** で外部画像の読み込みをオフにできます。
- ファイル一覧の右端をドラッグして幅を変更できます。長い文書は**アウトライン**を開いたままでもスクロールバーを表示します。
- **アウトライン**から見出しへ移動できます。ファイル一覧を右クリックすると、ファイルの新規作成、名前の変更、移動ができます。
- 右上のメニューから、オフラインで読める単一の **HTML** ファイルを書き出せます。PDF は macOS では直接書き出し、Windows と Linux ではブラウザーの印刷画面から保存します。

### 下書きと元のファイル

編集中の下書きは端末に自動でバックアップされます。元のファイルへの書き込みは `⌘S` または `Ctrl+S` で保存したときに行われます。下書きを残して終了すると、次回の起動時に本文、選択範囲、スクロール位置が復元されます。

別のアプリがファイルを変更したとき、未保存の編集がなければ自動で読み込み直します。未保存の編集があれば内容を保持し、別名での保存を案内します。

## キーボードショートカット

| 操作 | macOS | Windows / Linux |
| --- | --- | --- |
| クイックオープン | `⌘K` | `Ctrl+K` |
| 見出しへ移動 | `⌘⇧K` | `Ctrl+Shift+K` |
| フォルダー内を検索 | `⌘⇧F` | `Ctrl+Shift+F` |
| ソース表示の切り替え | `⌘/` | `Ctrl+/` |
| 集中モードの切り替え | `⌘⇧Enter` | `Ctrl+Shift+Enter` |
| フルスクリーンの切り替え | `F11` | `F11` |
| 設定を開く | `⌘,` | `Ctrl+,` |
| ライト・ダーク・システム設定の切り替え | `⌘⇧T` | `Ctrl+Shift+T` |
| 表を挿入 | `⌘⌥T` | `Ctrl+Alt+T` |
| コードブロックを挿入 | `⌘⌥C` | `Ctrl+Alt+C` |
| HTML を書き出す | `⌘⇧E` | `Ctrl+Shift+E` |
| PDF を書き出す | `⌘⇧P` | `Ctrl+Shift+P` |

## 1.x からの移行

1. 作業中のファイルを保存して 1.x を終了します。[macOS][export-mac]、[Windows][export-win]、[Linux][export-linux] 用のエクスポートツールから該当するものをダウンロードして展開します。
2. **HelloMark Export** を起動して「导出 1.x 数据」を選び、JSON バックアップを端末に保存します。下書きとファイルパスが平文で含まれるため、安全な場所に保管してください。元の画像フォルダーも残しておきます。
3. 2.0 を手動でインストールし、左下の設定から「导入 1.x 数据」を選びます。「全部导入」では最近開いたファイルとお気に入りを統合し、バックアップの設定を適用します。下書きのコピーだけを復元するには「仅恢复草稿副本」を選んでください。

2.0 プレビュー版は別のデータフォルダーを使います。必要な下書きはあらかじめファイルに保存してください。

## ソースからビルド

安定版 Rust と各 OS のビルドツールを用意し、リポジトリのルートで次のコマンドを実行してください。

```sh
cargo run --release --locked
cargo test --release --locked --features verify
python3 scripts/package.py
```

パッケージの作成には Python 3.10 以上が必要です。出力先は `release/` です。Windows では NSIS の `makensis` に PATH を通してください。Linux の依存関係は[ビルド手順](.github/workflows/desktop.yml)、検証環境や既知の制限は[動作テストと性能測定の記録（中国語）](docs/verification.md)をご覧ください。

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
