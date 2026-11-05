# rust-vim 機能実装チェックリスト

`docs/design.md` の機能を、マイルストーン(M0〜M5)ごとに並べたものです。仕様の詳細は設計書を正とします。

- `[ ]` 未着手、`[x]` 完了
- 行頭の `rv-*` は実装先のcrateです。
- **(仮)** は実装前の仮置きの項目です。設計書の「段階ごとの機能範囲」などに反映済みで、確定したら印を外します。
- 各段階の「通過条件」を満たしてから次の段階へ進みます。

## 先に解決する設計上の確認事項

実装を始める前か、該当する段階に入るまでに決めます。

- [x] Visualは `v`, `V`、`d`, `c`, `y`, `<Esc>` とモーション。`Ctrl-V` は範囲外
- [x] `Window::topline` はM1へ前倒しする

## 横断ルール

全段階で守ります。

- [ ] テキストの変更をすべて `Buffer::apply` に通す
- [ ] `ropey` の型を `rv-core` の外に出さない
- [ ] `tokio` への依存を実行ファイルの `rust-vim` だけに限る
- [ ] crateの依存を設計書の向きに保ち、循環させない
- [ ] `Editor::handle` を同期・I/Oなしに保つ
- [ ] Vimと一致させない挙動を既知の差異リストに理由付きで記録する
- [ ] 差分テストの不一致を修正するときは、ゴールデンテストとして残す

## M0 骨格

### workspaceとCI

- [x] workspaceと各crateの雛形
- [ ] CIイメージでVim 8.2を固定
- [ ] 毎コミットの `cargo test` をCIで実行
- [x] 既知の差異リストのファイルを用意

### イベントループ

- [x] `rv-engine`: `Editor` と `handle(Event) -> Vec<Effect>`
- [ ] `rv-engine`: `Event` と `Effect` の定義
- [ ] `rust-vim`: キー入力、ワーカー完了通知、タイマーを1つのチャネルへ集約
- [x] `rust-vim`: イベントをまとめて処理し、Effectを投入し、次のイベントがなければ描画するループ
- [x] `rust-vim`: `Effect::Quit` で終了
- [x] `rust-vim`: `Effect::SetTimer` と `Event::Timer`

### 描画の最小構成

- [x] `rv-view`: `Frame` と `render(editor: &Editor, frame: &mut Frame)`
- [x] `rv-tui`: `crossterm` による端末の入出力
- [x] `rv-tui`: 前回の `Frame` との差分出力
- [x] `rust-vim`: `Event::Resize` の処理

### 差分テストのハーネス

- [ ] pty上で `vim -u NONE -N -n -i NONE` を起動して打鍵する
- [ ] `getpos()` の結果を `writefile()` で受け取る
- [ ] バッファ内容、カーソル位置、レジスタを比較する
- [ ] rust-vim側を同じ初期バッファとキー列で動かす

### 通過条件

- [x] キー入力で画面が更新される
- [ ] CI上でVimとの比較が1件通る

## M1 編集可能

### バッファ

- [ ] `rv-core`: `ropey` を `default-features = false, features = ["simd"]` で導入
- [ ] `rv-core`: LFだけを行区切りにする
- [ ] `rv-core`: `Edit`, `Transaction`, `Buffer::apply`, `ChangeNotice`
- [ ] `rv-core`: `version` の更新とマークの追従
- [ ] `rv-core`: 安価な `Snapshot`
- [ ] `rv-core`: カーソルを `(行, 行内バイトオフセット)` で持ち、書記素境界に置く
- [ ] `rv-core`: バイト、文字、書記素の位置変換
- [ ] `rv-engine`: `Buffer` と `Window` を `slotmap` で管理

### Insertモードと基本モーション

- [ ] `rv-engine`: Insertモードの文字入力、改行、削除、`<Esc>`
- [ ] `rv-engine`: 入口 `i`, `a`, `I`, `A`, `o`, `O` (仮)
- [ ] `rv-engine`: `h`, `j`, `k`, `l`, `0`, `^`, `$`, `gg`, `G`, `w`, `b`, `e` (仮)
- [ ] `rv-engine`: 文字クラスの分類 `word_class(char)` (ひらがな、漢字、カタカナを区別)
- [ ] `rv-engine`: `x` を拡張書記素クラスタ単位で削除

### ファイルI/O

- [ ] `rust-vim`: `Effect::LoadFile` と `Event::FileLoaded`
- [ ] `rust-vim`: `Effect::SaveFile` と `Event::FileSaved`
- [ ] 文字コードの判定(`utf-8,cp932,euc-jp,latin1`)と `encoding_rs` による変換
- [ ] UTF-8以外の往復検査と、不一致時の警告
- [ ] `fileformat` の判定と保存時の復元
- [ ] 最終行の改行の有無を保持
- [ ] 一時ファイル、`fsync`、権限の引き継ぎ、`rename`、親ディレクトリの `fsync` の順で保存
- [ ] シンボリックリンクの実体を解決して保存
- [ ] ハードリンクがある場合と、ディレクトリに書けない場合のバックアップ付き直接書き込み
- [ ] mtimeとサイズの記録と、保存前の照合
- [ ] 仮の入口 `:w`, `:w!`, `:q` (`:w!` は仮)

### ビューと端末

- [ ] `rv-engine`: `Window::topline` によるスクロール位置

- [ ] `rv-view`: ビューポート内の論理行だけを折り返す
- [ ] `rv-view`: `unicode-width` によるセル幅の計算 (仮)
- [ ] `rv-view`: 最終列に収まらない全角文字を `>` で次の画面行へ送る (仮)
- [ ] `rv-tui`: 端末の実カーソルを論理カーソルの位置へ置く (仮)
- [ ] `rv-tui`: `ttimeoutlen` で `<Esc>` とAltキー列を区別する (仮)

### テスト

- [ ] `|` でカーソルを表すゴールデンテストのDSL (仮)
- [ ] `proptest`: バッファと `String` のモデルの一致 (仮)
- [ ] `proptest`: 位置変換の往復一致 (仮)
- [ ] `criterion`: 入力から描画までの遅延、起動時間、100 MBのファイルを開く時間
- [ ] 夜間の性能計測をCIで実行
- [ ] 障害注入ハーネス: 書き込みの各段階でプロセスを強制終了する

### 通過条件

- [ ] 障害注入テストを通過する
- [ ] 100 MBのファイルを1秒未満で開ける

## M2 Vim文法

### 入力キューとパーサ

- [ ] `rv-engine`: `QueuedKey` と単一の先行入力キュー (`Typed`, `Mapped`, `Macro`, `Script`)
- [ ] `rv-engine`: 1キーずつ受ける `Parse`, `Command` の状態機械
- [ ] `rv-engine`: `["レジスタ][カウント]オペレータ[カウント]モーション` の解析

### オペレータとテキストオブジェクト

- [ ] `rv-engine`: `MotionResult` と `MotionKind` (`Exclusive`, `Inclusive`, `Linewise`)
- [ ] `rv-engine`: オペレータ `d`, `c`, `y`, `p`, `P` と行単位の `dd`, `yy`, `cc` (仮)
- [ ] `rv-engine`: テキストオブジェクト `iw`, `aw`, `i"`, `a"`, `i(`, `a(` (仮)
- [ ] 例外規則: カウントの掛け算(`2d3w`)
- [ ] 例外規則: `cw` は単語末尾の空白を残す
- [ ] 例外規則: 行末の単語での `dw` は次の行を結合しない

### レジスタ

- [ ] 無名 `"`
- [ ] 番号 `0`, `1`〜`9`
- [ ] 小削除 `-`
- [ ] 名前付き `a`〜`z` と、大文字の追記 `A`〜`Z`
- [ ] クリップボード `+`, `*` への書き込み(`Effect::SetClipboard`)
- [ ] クリップボード `+`, `*` からの読み取り(`Effect::ReadClipboard`, `Event::ClipboardRead`) (仮)
- [ ] 読み取り専用 `.`, `:`, `%`, `#`, `/`
- [ ] ブラックホール `_`
- [ ] `Register` の `kind` (`Charwise`, `Linewise`, `Blockwise`)による貼り付け

### ドットリピートとマクロ

- [ ] `.`: Insertモード中の入力を含むキー列を保存して再投入
- [ ] `3.`: カウントを元のカウントと置き換える
- [ ] `q`: キューに入る前の打鍵を記録
- [ ] `@`: レジスタの内容を `Macro` としてキュー先頭へ戻す
- [ ] モーションの失敗でキューの残りを破棄し、再帰マクロを止める

### undo

- [ ] `rv-core`: 差分をノードに持つundoツリー
- [ ] `u`, `Ctrl-R`, `g-`, `g+`
- [ ] Insertモード外で `Typed` のキーを消費する時点でTransactionを閉じる
- [ ] `Mapped` と `Macro` のキーでは閉じない
- [ ] `proptest`: 全undoで初期状態、全redoで最終状態に戻る

### Visualとマーク

- [ ] `rv-engine`: Visualモードの選択とオペレータの適用 (仮、種類と操作は確認事項を参照)
- [ ] `rv-view`: Visual選択のスタイル (仮)
- [ ] `rv-engine`: マークの設定と移動 (仮)

### 差分テスト

- [ ] 手書きのケースのコーパス
- [ ] 文法から生成したキー列のコーパス
- [ ] 不一致の自動最小化と報告
- [ ] 国旗とZWJ絵文字の `x` を既知の差異リストに記録

### 通過条件

- [ ] 単一バッファの編集コーパスで差分一致

## M3 Ex・正規表現

### Exパーサ

- [ ] `rv-ex`: `範囲 + コマンド名 + ! + 引数` への分解
- [ ] `rv-ex`: 名前と最小省略形を持つコマンド表
- [ ] `rv-ex`: `|` で分割できるかをコマンドごとに表で持つ
- [ ] `rv-engine`: `ExHandler` traitの定義と、実行ファイルからの注入
- [ ] M1の仮の入口をExパーサへ置き換える

### Exコマンド

- [ ] ファイル: `:w`, `:q`, `:wq`, `:e`, `:r`
- [ ] 編集: `:d`, `:m`, `:t`, `:y`
- [ ] 編集: `:s`
- [ ] 編集: `:g`, `:v` (2パス実行、マークの追従、全体で1回のundo)
- [ ] 編集: `:normal` (全体で1回のundo)
- [ ] 設定: `:set`, `:map` 系
- [ ] 外部: `:!` (`Effect::RunShell`, `Event::ShellDone`)
- [ ] undo: `:earlier`, `:later`, `:undolist`
- [ ] パーサのみ: `:b`, `:sp`, `:vs`, `:tabnew` (実体はM4) (仮)

### マッピング

- [ ] `rv-engine`: モード別のtrieによる解決
- [ ] `rv-engine`: 前方一致のみの場合に `timeoutlen` のタイマーを `Effect` で要求
- [ ] `rv-engine`: `noremap` 系を再展開しない(`remap: false`)

### 正規表現

- [ ] `rv-regex`: `\v`, `\m`, `\M`, `\V` を解釈して同じASTへ変換
- [ ] `rv-regex`: 内容に応じたエンジン選択(`regex-cursor` / `fancy-regex`)
- [ ] `rv-regex`: `fancy-regex` を行単位で実行し、バックトラック上限で打ち切る
- [ ] `\{-}`
- [ ] `\c`, `\C` (`ignorecase`, `smartcase` より優先)
- [ ] `\zs`, `\ze`
- [ ] `\<`, `\>` (`iskeyword` 変更時は文字クラスの先読みへ展開)
- [ ] `\%V` (先頭と末尾のみ、中間はエラー)
- [ ] 変換できない構文は近似せずエラーにする

### 検索と置換

- [ ] `/`, `?`, `n`, `N` を同期で実行 (`/`, `n` 以外は仮)
- [ ] `hlsearch`, `incsearch` の全文走査をワーカーで実行
- [ ] `rv-view`: 検索一致のスタイル
- [ ] 置換文字列 `&`, `\1`〜`\9`, `\r`, `~`
- [ ] `\=` を未対応としてエラーにする

### オプションと設定ファイル

- [ ] `rv-ex`: `OptionDef` の宣言的な表 (`Global`, `Buffer`, `Window`)
- [ ] `rv-ex`: `:set` の構文 `nu`, `nonu`, `nu!`, `sw=4`, `sw+=2`
- [ ] `ambiwidth` オプション
- [ ] `~/.config/rust-vim/init.vim` をExサブセットとして行ごとに実行
- [ ] エラーを行番号付きで報告して続行
- [ ] `if`〜`endif` と `function`〜`endfunction` をブロックごと読み飛ばして報告

### テスト

- [ ] Exコマンドの差分コーパス
- [ ] 正規表現の差分コーパス
- [ ] `cargo-fuzz`: 正規表現とExのパーサを夜間実行

### 通過条件

- [ ] MVPのExコマンドが差分一致する(`:b`, `:sp`, `:vs`, `:tabnew` の実体を除く) (仮)
- [ ] パーサのファジングでクラッシュがない
- [ ] 検索と置換を含めて日常の編集に使える

## M4 ウィンドウ

### ウィンドウとバッファ

- [ ] `rv-engine`: タブごとの `Layout` (N分木)
- [ ] `rv-engine`: 分割(`:sp`, `:vs`)
- [ ] `rv-engine`: タブ(`:tabnew`)
- [ ] `rv-engine`: 複数バッファ(`:b`)
- [ ] `rv-engine`: `Window` のジャンプリスト、ローカルオプション (仮)
- [ ] 同じバッファの複数ウィンドウで、カーソルは独立し、マークは共有する

### クラッシュ復旧

- [ ] `ChangeNotice` を `Effect::AppendJournal` で追記専用のジャーナルへ書き出す (仮)
- [ ] 起動時に残ったジャーナルから復元を提案する

### 描画と端末

- [ ] `rv-view`: カーソル行のスタイルと、構文、カーソル行、検索、Visual選択の順の合成 (仮)
- [ ] `rv-view`: 異常時の全描画コマンド (仮)
- [ ] `rv-tui`: Synchronized output (仮)
- [ ] `rv-tui`: Bracketed paste と `Event::Paste` (仮)
- [ ] `rv-tui`: Kitty keyboard protocol (仮)
- [ ] `rv-tui`: Focus reporting と `Event::FocusGained` (仮)
- [ ] 外部変更をフォーカス復帰時に照合する(`Effect::StatFile`, `Event::FileStat`) (仮)

### テスト

- [ ] `insta`: `Frame` のスナップショット
- [ ] `vt100`: 差分のエスケープ列と全描画の画面が一致する(全角文字の上書きを含む)
- [ ] 主要端末で文字幅を手動確認する

### 通過条件

- [ ] `:b`, `:sp`, `:vs`, `:tabnew` が差分一致する (仮)
- [ ] 描画テストを通過する
- [ ] 入力から描画までの遅延が100 MBのファイルでp99 16 ms未満

## M5 拡張

### 構文ハイライト

- [ ] `rv-syntax`: tree-sitterのインクリメンタル解析をワーカーで実行
- [ ] `Transaction` のバイト範囲を構文木の編集情報へ変換
- [ ] `Effect::ParseSyntax` と `Event::SyntaxReady`
- [ ] ビューポートの範囲だけをハイライトへ変換し、古い `version` を捨てる
- [ ] 文法がない言語はハイライトなしで表示する
- [ ] `rv-view`: 構文のスタイル

### LSP

- [ ] `rv-lsp`: 入出力を持たない状態機械
- [ ] `rv-core`: 中立な型 `Highlights`, `LspMessage`, `LspRequest`
- [ ] `rv-lsp`: `lsp-types` との変換
- [ ] `rust-vim`: サーバプロセスとの通信
- [ ] 初期化でUTF-8を優先して交渉し、合意できなければUTF-16へ変換する
- [ ] 要求時の `version` を記録し、古い応答を捨てる

### Luaプラグイン

- [ ] `rv-script`: `mlua` の組み込み
- [ ] `rv-engine`: `ScriptHook` traitの定義と、実行ファイルからの注入
- [ ] メインスレッドで同期実行し、変更は `Transaction` を通す
- [ ] 無限ループを命令フックで検出して打ち切る
- [ ] フック地点 `BufRead`, `BufWrite`, `ModeChanged`, `TextChanged`

### 通過条件

- [ ] 拡張を無効にしてもビルドできる
- [ ] 拡張を有効にしても遅延目標を満たす

## リリース前の確認

設計書の成功基準です。

- [ ] 差分テストのコーパスで100%一致する(既知の差異リストを除く)
- [ ] 入力から描画までの遅延が100 MBのファイルでp99 16 ms未満
- [ ] 設定なしの起動時間が30 ms未満
- [ ] 100 MBのファイルを1秒未満で開ける
- [ ] 書き込み中の強制終了で元ファイルが壊れない

決定済みの既定値は `docs/design.md` を参照。Linuxのみ検証、Lua 5.4 vendored、基準Vim 8.2。
