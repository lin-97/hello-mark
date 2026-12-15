<p align="center">
  <img src="src-tauri/icons/128x128.png" width="72" height="72" alt="">
</p>

<h1 align="center">HelloMark</h1>

<p align="center">
  <a href="README.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.en.md">English</a> ·
  <strong>日本語</strong>
</p>

<p align="center">
  ローカルの Markdown ファイルを、書式を確認しながら編集できます。<br>
  macOS、Windows、Linux に対応しています。
</p>

<p align="center">
  <a href="#ダウンロードとインストール">1.6.1 をダウンロード</a> ·
  <a href="#使い方">使い方</a> ·
  <a href="#キーボードショートカット">ショートカット</a> ·
  <a href="#開発環境">開発環境</a> ·
  <a href="LICENSE">MIT ライセンス</a>
</p>

![HelloMark で週末のサイクリング記録を編集中。左右にファイルツリーとアウトライン、中央に表やコード、タスクを表示](docs/editor.png)

## ダウンロードとインストール

お使いの環境に合った [HelloMark 1.6.1](https://github.com/lin-97/hello-mark/releases/tag/v1.6.1) のインストーラーを選んでください。アプリの表示言語は簡体字中国語です。

| 環境 | ダウンロード | インストール方法 |
| --- | --- | --- |
| Windows x64 | [EXE をダウンロード](https://github.com/lin-97/hello-mark/releases/download/v1.6.1/HelloMark_1.6.1_x64-setup.exe) | インストーラーを実行します。 |
| macOS（Apple シリコン） | [DMG をダウンロード](https://github.com/lin-97/hello-mark/releases/download/v1.6.1/HelloMark_1.6.1_aarch64.dmg) | ディスクイメージを開き、HelloMark を「アプリケーション」にドラッグします。 |
| Linux x64（Debian / Ubuntu） | [DEB をダウンロード](https://github.com/lin-97/hello-mark/releases/download/v1.6.1/HelloMark_1.6.1_amd64.deb) | パッケージマネージャーでインストールします。 |
| Linux x64 | [AppImage をダウンロード](https://github.com/lin-97/hello-mark/releases/download/v1.6.1/HelloMark_1.6.1_amd64.AppImage) | ファイルに実行権限を付与して起動します。 |

[SHA-256 チェックサム](https://github.com/lin-97/hello-mark/releases/download/v1.6.1/SHA256SUMS.txt) でダウンロードしたファイルを確認できます。このバージョンには発行元の証明書による署名がなく、macOS の公証も受けていません。Windows で WebView2 Runtime が未導入の場合、初回インストールにはインターネット接続が必要です。

**macOS**　1.1.0 が「壊れている」と表示された場合は、1.6.1 の DMG をダウンロードして「アプリケーション」内の HelloMark を置き換えてください。開発元を確認できない場合は、配布元と SHA-256 を確認し、[Apple の案内](https://support.apple.com/ja-jp/102445)をご覧ください。

**デスクトップ版の更新**　1.0.0 をお使いの場合は、1.6.1 を手動でインストールしてください。1.1.x では「更多 → 检查更新」から更新できます。ダウンロードと署名検証が終わったら文書を保存し、「安装并重启」を選びます。起動時の自動確認は「设置」で無効にできます。[リリース手順（中国語）](docs/desktop-updates.md)

## 使い方

起動時に空の文書が開きます。未保存の下書きがあれば復元します。サイドバー下部のテーマボタンまたは「设置」でライト（浅色）、ダーク（深色）、システム設定に従う（跟随系统）を選べます。設定は再起動後も保持されます。

新しいバージョンがあると「设置」の右に青い上向き矢印が表示されます。矢印にポインターを合わせるとバージョンが表示され、クリックすると「在线更新」が開きます。「更多」から手動で確認することもできます。

1. **表を編集する。** セルをクリックして値を変更します。`Tab` で次のセルに移動し、最後のセルでは新しい行を追加できます。右クリックで行や列の追加・削除や文字揃えの変更もできます。
2. **Markdown を確認する。** タスクにチェックを入れてから右下のソースボタンを押すと、対応する `- [x]` が見えます。表示を切り替えても文書と編集履歴は共通です。
3. **コードを編集する。** コードブロックをクリックすると編集でき、カーソルを外に移すと行番号が再び表示されます。開始フェンスに `ts`、`rust`、`python` などを指定すると、言語に応じてコードが色分けされます。
4. **文章を探す。** フォルダーを開き、[ワークスペース検索](docs/workspace-search.png) でキーワードを入力し、Enter で該当行に移動します。現在のフォルダーとその配下に保存された Markdown ファイルから、最大 100 行の検索結果を表示します。

### 長い文書とローカルファイル

- 右側のアウトラインでは[セクションを折りたたむ](docs/folded-outline.png)ことができます。折りたたんだ見出しも検索できます。[幅の狭いウィンドウ](docs/compact.png)では、本文の幅を変えずにアウトラインを重ねて表示します。
- 同じウィンドウで直近の保存済み文書 5 件を開き直すと、ファイルの内容に変更がなければカーソル位置、スクロール位置、編集履歴が復元されます。
- 入力が止まると復元用の下書きを端末に保存します。保存時には元の改行形式と UTF-8 BOM の有無を維持します。ほかのアプリでファイルが変更された場合は、保存前に確認を求めます。
- PNG、JPEG、GIF、WebP 画像を貼り付けられます。ブラウザー版では画像を Markdown に埋め込みます。デスクトップ版では保存済み文書の画像を同じ階層の `assets` に保存します。文書を移動する際は相対パスを維持してください。1.3.0 以降は新規文書の初回保存時にも、そのセッションで貼り付けた画像を既定で `assets` に保存します。設定で無効にできます。

**執筆とファイル管理**　Cmd/Ctrl を押しながらクリックすると、Web ページ、ワークスペース内の相対 Markdown リンク、見出しに移動できます。独立した段落の `[TOC]` は目次になります。通常モードでは Web のリストや表を、ソースモードではプレーンテキストを貼り付けられます。右クリックで段落書式と表の挿入、Cmd/Ctrl + 1–6 で見出し、0 で本文を選びます。

デスクトップ版でフォルダーを開き、ツリーを右クリックすると作成、名前変更、移動、ゴミ箱への移動ができます。画像のドロップにも対応します。別のフォルダーに「名前を付けて保存」すると相対パスの PNG、JPEG、GIF、WebP をコピーしてリンクを更新します。「移動」の対象は選択した項目だけです。

**印刷と書き出し**　メニューまたは `⌘/Ctrl + P` で全文をプレビューします。印刷画面で「PDF として保存」か PDF プリンターを選択してください。単独の HTML にスタイル、構文の色分け、読み取れるローカル画像を埋め込みます。外部画像には代替テキストを使います。右にアウトラインを表示中も、スクロールバーを隠したまま本文をスクロールできます。

## キーボードショートカット

| 操作 | macOS | Windows / Linux |
| --- | --- | --- |
| 新規作成 | ⌘ N | Ctrl + N |
| ファイルを開く / フォルダーを開く | ⌘ O / ⌘ ⇧ O | Ctrl + O / Ctrl + Shift + O |
| 保存 / 名前を付けて保存 | ⌘ S / ⌘ ⇧ S | Ctrl + S / Ctrl + Shift + S |
| ファイル名で検索して開く | ⌘ K | Ctrl + K |
| 見出しに移動 | ⌘ ⇧ K | Ctrl + Shift + K |
| ワークスペース内を全文検索 | ⌘ ⇧ F | Ctrl + Shift + F |
| 文書内の検索と置換 | ⌘ F | Ctrl + F |
| 書式表示とソース表示の切り替え | ⌘ / | Ctrl + / |
| 太字 / 斜体 | ⌘ B / ⌘ I | Ctrl + B / Ctrl + I |
| サイドバーの表示切り替え | ⌘ ⇧ L | Ctrl + Shift + L |
| テーマを切り替える | ⌘ ⇧ T | Ctrl + Shift + T |
| 集中モードを終了 | Esc | Esc |

## 開発環境

ファイルの読み書きには Tauri 2 と Rust、編集画面には React と CodeMirror 6 を使っています。エディターは表示範囲の周辺だけを描画します。Web Worker が変更された行をもとに文字数と見出しの索引を更新します。

Node.js 24、Rust の安定版、お使いの OS に必要な [Tauri のビルド環境](https://v2.tauri.app/start/prerequisites/) を用意して、次のコマンドを実行します。

```sh
git clone https://github.com/lin-97/hello-mark.git
cd hello-mark
npm ci
npm run desktop
```

画面だけを確認するには `npm run dev` を実行します。ブラウザーで保存するとファイルがダウンロードされます。元のファイルへの上書きやファイルの変更監視にはデスクトップ版を使ってください。

<details>
<summary>インストーラーのビルド</summary>

| 対象 | コマンド |
| --- | --- |
| 現在の OS | `npm run package` |
| macOS | `npm run tauri -- build --bundles dmg` |
| Windows | `npm run tauri -- build --bundles nsis` |
| Linux | `npm run tauri -- build --bundles deb` |

ネイティブビルドの出力先は `src-tauri/target/release/bundle/` です。macOS で Windows x64 向けにクロスコンパイルするには、`mingw-w64` と `makensis` をインストールし、`rustup target add x86_64-pc-windows-gnu`、`npm run package:win` の順に実行します。配布には GNU ビルドに必要な `WebView2Loader.dll` が含まれる NSIS インストーラーを使ってください。

</details>

<details>
<summary>テストとパフォーマンス測定</summary>

ブラウザーテストは既定でローカルの Chrome を使います。性能テストでは本番用のビルドを読み込むため、最初のコマンドから実行してください。

```sh
npm run build
npm test
npm run test:ui
npm run test:perf
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo clippy --manifest-path src-tauri/Cargo.toml --locked --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml --locked
```

[性能テスト](tests/performance.mjs)では 1.14 MB と 10.8 MB の長文、多数の見出し、大きな表、長いコードブロック、埋め込み画像を含むファイルを開き、各 100 回連続入力します。要素数、次のフレームまでの推定時間（P95 ≤ 32 ms）、文字数、メインスレッドの長時間タスクを検査します。IME 変換とネイティブウィンドウの実際の入力遅延は測定対象外です。

`dev` へのプッシュと `dev` 宛てのプルリクエストで[自動チェック](.github/workflows/desktop.yml)を実行します。プッシュ時と手動実行時は、チェックに合格すると 3 つの OS 向けにテスト版をビルドします。テスト版は [GitHub Actions](https://github.com/lin-97/hello-mark/actions/workflows/desktop.yml) から 14 日間ダウンロードできます。

リリース時に `dev` のマージメッセージに `[skip package]` を入れると、検査だけを行い、正式タグでパッケージを作成します。通常は Apple Silicon でビルドし、アーキテクチャと署名を検証します。ARM ランナーが不足した場合は、ジョブの終了後に Actions で同じタグを選び、Intel Mac によるクロスコンパイルを有効にできます。

</details>

## ライセンス

HelloMark は [MIT ライセンス](LICENSE) で配布しています。

