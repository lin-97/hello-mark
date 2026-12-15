<p align="center"><img src="assets/mark.png" width="64" height="64" alt=""></p>

<h1 align="center">HelloMark 2.0</h1>

<p align="center"><a href="README.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.en.md">English</a> · <strong>日本語</strong></p>

Rust と GPUI Kit で開発する、執筆に集中できるネイティブ Markdown エディターです。整形された本文や表のセル、コードブロックを直接編集できます。

**2.0 プレビュー版です。** `dev` では 2.0 のみを開発し、[`main`](https://github.com/lin-97/hello-mark/tree/main) には 1.x を残しています。[1.x 安定版をダウンロード](https://github.com/lin-97/hello-mark/releases/tag/v1.6.1)

## プレビュー版を試す

[GitHub Actions](https://github.com/lin-97/hello-mark/actions/workflows/desktop.yml?query=branch%3Adev) で成功した `dev` の実行を開き、Artifacts からお使いの環境向けのファイルをダウンロードします。展開後、付属の SHA-256 チェックサムでパッケージを検証できます。

| 環境 | パッケージ |
| --- | --- |
| Apple Silicon Mac | DMG から「アプリケーション」にドラッグ。ZIP 版も提供。アドホック署名済み、Apple の公証は未取得 |
| Windows x64 | ユーザーごとのインストーラー（EXE）またはポータブル版 ZIP |
| Linux x64 | DEB、AppImage、tar.gz。glibc 2.39 以上とグラフィカル環境が必要 |

**プレビュー版では文書のコピーでお試しください。** ⌘S（Windows と Linux では Ctrl+S）で上書き保存し、Shift を加えると別名で新規保存できます。他のアプリで変更されたファイルは自動で再読み込みします。未保存の編集がある場合は、タイトルバーから別名で保存できます。

- 未保存の変更はローカルの下書きに自動保存され、次回起動時に復元されます。閉じるときに下書きを残すか、変更を破棄するか選べます。
- スクリーンショットや画像ファイルを直接貼り付けられます。初回保存時に文書と同じ場所の `assets/` フォルダに画像を保存し、Markdown から相対パスで参照します。
- ⌘⇧F でフォルダ内を検索し、一致箇所に移動できます。⌘[ と ⌘] で文書を行き来しても、表示位置、選択範囲、取り消し履歴が保持されます。
- ファイルやフォルダーにポインターを合わせるとフルパスを確認できます。右クリックで新規作成、名前の変更、移動、パスのコピー、ゴミ箱への移動ができます。
- 設定から [1.x のバックアップ](docs/verification.md#从-1x-导入)を読み込めます。下書きだけを復元すると、現在の設定が保たれます。
- 署名付きの 2.x 更新があると設定の横に青い矢印が表示されます。確認するとバックグラウンドでダウンロードし、検証後にインストールする時期を選べます。
- 「その他」から単体の HTML ファイルを書き出したり、印刷したりできます。PDF は macOS では直接保存でき、Windows と Linux ではブラウザの印刷画面から保存できます。
- Markdown ファイルを開くか、ウィンドウにドロップします。整形表示とソース表示で編集履歴を共有します。
- 入れ子の引用内でリストを続けたり、複数の段落をまとめて太字や斜体にしたりできます。リンクの文字列を選択して新しい URL を貼り付けると、リンク先だけが変わります。
- セルを直接編集し、右クリックで行や列の追加・削除、配置の変更ができます。Tab で次のセルに移動します。
- タスクのチェックやコードブロックの言語変更ができます。集中モードを終了すると、元のサイドバー配置に戻ります。

## ビルド

最新の安定版 Rust とシステムのコンパイラを用意し、リポジトリのルートで実行します。パッケージとテストデータの作成には Python 3.10 以上が必要です。Linux の依存パッケージは[ワークフロー](.github/workflows/desktop.yml)を参照してください。Windows でパッケージを作成する場合は NSIS の `makensis` にも PATH を通してください。

```sh
cargo run --release --locked
cargo test --release --locked --features verify
python3 scripts/package.py
```

出力先は `release/` です。PR と `dev` へのプッシュで 3 環境のビルドと単体テストを実行します。Cargo のバージョンと一致する `v2.*` タグでプレリリースの下書きを作成します。[ショートカット、操作テスト、性能測定（中国語）](docs/verification.md)

[MIT](LICENSE) · [Lucide](LICENSE-LUCIDE)
