<p align="center"><img src="assets/mark.png" width="72" height="72" alt=""></p>

<h1 align="center">HelloMark</h1>

<p align="center">執筆に集中できるネイティブ Markdown エディター。文書は手元の端末に .md ファイルとして保存されます。</p>

<p align="center"><a href="README.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.en.md">English</a> · <strong>日本語</strong></p>

<p align="center">
  <a href="#ダウンロードとインストール"><strong>2.0.0 をダウンロード</strong></a> ·
  <a href="#1x-からの移行">1.x からの移行</a> ·
  <a href="#キーボードショートカット">キーボードショートカット</a>
</p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/editor-dark.png">
  <img src="docs/images/editor-light.png" alt="macOS 版 HelloMark で撮影ノートを編集している画面。左にファイル一覧、中央に露出設定の表と Python コード、右に文書のアウトラインが表示されています。">
</picture>

## ダウンロードとインストール

**1.x をお使いの方へ**　インストール前に[下書きと設定をエクスポート](#1x-からの移行)してください。保存済みの Markdown ファイルはそのまま開けます。

| 環境 | ダウンロード | インストール方法 |
| --- | --- | --- |
| macOS · Apple Silicon | [DMG][dmg] · [ZIP][mac-zip] | DMG を開き、アプリを「アプリケーション」にドラッグします。アドホック署名済みですが、Apple の公証は受けていません。 |
| Windows · x64 | [EXE][exe] · [ZIP][win-zip] | EXE は現在のユーザー用にインストールします。ZIP は展開するだけで使えます。 |
| Linux · x64 | [DEB][deb] · [AppImage][appimage] · [tar.gz][tar] | glibc 2.39 以上とグラフィカルなデスクトップ環境が必要です。 |

[最新版と SHA-256 チェックサム][releases] · 左下の設定から手動で更新を確認できます。起動時の自動チェックも選べます。2.x の更新時には、更新マニフェストの署名とインストーラーの SHA-256 を検証します。

## 表示された文書をそのまま編集

Markdown ファイルをウィンドウにドラッグし、整形された本文をクリックすると編集を始められます。`⌘/` または `Ctrl+/` でソース表示に切り替えても、編集履歴を引き継いで操作を取り消せます。

- **表**のセルに直接入力し、`Tab` で次のセルに移動できます。表計算ソフトから複数行を貼り付けると、表が自動で広がります。**コードブロック**をクリックすると右上に言語名が表示され、言語の変更やコードのコピーができます。
- **スクリーンショット**を貼り付けると、初期設定では初回保存時に文書と同じ場所の `assets/` フォルダーに画像を保存し、相対パスで参照します。テキストを選択して URL を貼り付けるとリンクになります。
- **アウトライン**から見出しへ移動できます。集中モードを `Esc` で終了すると、元のサイドバー配置に戻ります。
- **ファイル一覧**を右クリックすると、ファイルの新規作成、名前の変更、移動ができます。フォルダー検索には、開いている文書の未保存の変更も含まれます。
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

HelloMark は Rust と GPUI Kit で開発しています。表示領域の周辺をレイアウトし、フォルダー検索はバックグラウンドで行います。安定版 Rust と各 OS のビルドツールを用意し、リポジトリのルートで次のコマンドを実行してください。

```sh
cargo run --release --locked
cargo test --release --locked --features verify
python3 scripts/package.py
```

パッケージの作成には Python 3.10 以上が必要です。出力先は `release/` です。Windows では NSIS の `makensis` に PATH を通してください。Linux の依存関係は[ビルド手順](.github/workflows/desktop.yml)、検証環境や既知の制限は[動作テストと性能測定の記録（中国語）](docs/verification.md)をご覧ください。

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
