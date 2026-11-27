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

- [x] テキストの変更をすべて `Buffer::apply` に通す（内部Undo/Redo・準備済み行操作も集約。[受入記録](buffer-apply-plan.md)）
- [x] `ropey` の型を `rv-core` の外に出さない（基点898a3ee。全Rust sourceの使用はCore3fileのみ、全宣言contextでRope/RopeSliceのfield/補助引数が非公開・公開signature/reexport/trait漏出なしを確認。公開API変更時に再監査）
- [x] `tokio` への依存を実行ファイルの `rust-vim` だけに限る（基点898a3ee。workspace metadata/lockにTokio依存なし。M0の既存std mpsc決定を維持し、Tokio runtime実装済みとはしない。導入時に再監査）
- [x] crateの依存を設計書の向きに保ち、循環させない（基点898a3ee。metadataの製品10crate/通常・dev計21辺が設計表の下位到達方向に一致し循環0。別workspaceのfuzzもEx/Regexへの2辺だけで逆依存・循環なし。依存変更時と各段階の終わりに再監査）
- [x] `Editor::handle` を同期・I/Oなしに保つ（現組込み構成の通常19package・型/保存callback/標準乱数初期化を監査。7経路142handleと既知違反control・cold回帰で照合。[受入記録](editor-handle-io-audit.md)。source/依存/callback/toolchain変更時に再監査）
- [x] 正規表現の初回compileからCPU数照会のcgroup I/Oを除く（固定fancy-regexのpool容量を明示。Linuxの新2テストで独立したunguarded6/guarded6/禁止open・write2条件を検証し、実traceと元Native24群も成功。全handleの監査は上項に残す）
- [x] Vimと一致させない挙動を[既知の差異リスト](known-differences.md)に理由付きで記録する
- [x] 差分テストの不一致を修正するときは、ゴールデンテストとして残す

## M0 骨格

### workspaceとCI

- [x] workspaceと各crateの雛形
- [ ] CIイメージでVim 8.2を固定
- [x] 差分検証入口の参照同一性（Dockerfileの上流8.2.3995、patch範囲1-3995と4保存byte対照をpreflightで要求。Ubuntu修正版の拒否/上流版の成功と、誤ったINT_MAX制限を検出する先行red→35置換unit/全2001Rustを検証。上流版の18全状態/実保存が一致。実CI実行と基準版の全CI再検証は別項目のまま）
- [ ] 毎コミットの `cargo test` をCIで実行
- [x] 既知の差異リストのファイルを用意

### イベントループ

- [x] `rv-engine`: `Editor` と `handle(Event) -> Vec<Effect>`
- [x] `rv-engine`: `Event` と `Effect` の定義
- [x] `rust-vim`: キー入力、ワーカー完了通知、タイマーを1つのチャネルへ集約
- [x] `rust-vim`: イベントをまとめて処理し、Effectを投入し、次のイベントがなければ描画するループ
- [x] `rust-vim`: `Effect::Quit` で終了
- [x] `rust-vim`: `Effect::SetTimer` と `Event::Timer`

### 描画の最小構成

- [x] `rv-view`: `Frame` と `render(editor: &Editor, frame: &mut Frame)`
- [x] `rv-tui`: `crossterm` による端末の入出力
- [x] `rv-tui`: 前回の `Frame` との差分出力
- [x] `rust-vim`: `Event::Resize` の処理

### 差分テストのハーネス

- [x] pty上で `vim -u NONE -N -n -i NONE` を起動して打鍵する
- [x] `getpos()` の結果を `writefile()` で受け取る
- [x] バッファ内容、カーソル位置、レジスタを比較する
- [x] rust-vim側を同じ初期バッファとキー列で動かす

### 通過条件

- [x] キー入力で画面が更新される
- [ ] CI上でVimとの比較が1件通る

## M1 編集可能

### バッファ

- [x] `rv-core`: `ropey` を `default-features = false, features = ["simd"]` で導入
- [x] `rv-core`: LFだけを行区切りにする
- [x] `rv-core`: `Edit`, `Transaction`, `Buffer::apply`, `ChangeNotice`
- [x] `rv-core`: `version` の更新とマークの追従
- [x] `rv-core`: 安価な `Snapshot`
- [x] `rv-core`: カーソルを `(行, 行内バイトオフセット)` で持ち、書記素境界に置く
- [x] `rv-core`: バイト、文字、書記素の位置変換
- [x] `rv-engine`: `Buffer` と `Window` を `slotmap` で管理

### Insertモードと基本モーション

- [x] `rv-engine`: Insertモードの文字入力、改行、削除、`<Esc>`
- [x] `rv-engine`: 入口 `i`, `a`, `I`, `A`, `o`, `O`
- [x] `rv-engine`: `h`, `j`, `k`, `l`, `0`, `^`, `$`, `gg`, `G`, `w`, `b`, `e`
- [x] `rv-engine`: 文字クラスの分類 `word_class(char)` (ひらがな、漢字、カタカナを区別)
- [x] `rv-engine`: `x` を拡張書記素クラスタ単位で削除
- [x] 通常NormalモードのCtrl-C終了案内（固定Native nv_escへ合わせ、pending operator/count/register等では直前echoを保ち、通常時は全bufferの変更有無でqa/qa!を選ぶ。新Engine3/View2、実本体40対で物理/通常・silent mapping/保存macro/後続17操作/全24行/cursor/独立保存/端末復元を検証。共通の内部取消処理を保持）
- [x] Insert単独Escapeの仮表示（25ms後にINSERT表示だけを隠して物理cursorを補正し、論理mode/cursor/本文は保つ。その後も設定された全timeoutを待ち、遅着Alt端末codeで表示を復帰する。新Root3/View、明示code付きproduction app loopのNative12対で先頭/ASCII/タブ/全角/折返し/記録中を検証。名前付き矢印の実操作は別項の未完了回帰へ分離）
- [x] 物理入力packet内のCtrl-C優先（短いpacket前後破棄40対、現在mode/local/unmap/prefix/修飾5形式のmapping例外55対、ui/typebuf境界12対が一致。RootのUI rawと未decode typeaheadを分け、固定Nativeの容量265/off54・消費/termcode正規化幅・mapping/macro拡張後の容量を追跡し、転送直後にも割込を走査する。元4095/4096/8191入力を保持し、10,000文字行の既定66byte/拡張後71byteの境界9条件を追加してCI登録。新Root5/TUI2/Engine2、旧I/O・More SIGINT・mapping回帰も検証）
- [x] 名前付き矢印端末コードのEngine接続（独立Left/Right/Up/Downを通常/Visual/Operator/Insertとmapping・macroへ渡す。基本編集45Native対に加え、コマンド行のUp/Down・Ctrl-P/N履歴、prefix/cursor・取消/重複・history=0〜10000/vi reset・入力源/search区切り・設定照会/診断/wrap案内・履歴端の生成tail破棄とTyped tail保持/容量0を元1+追加35の36Native対と新Engine11/Ex3で検証しCI登録。通常OS SIGINTの所有は別項）
- [x] 通常対話時のOS SIGINT所有（Native20対と1677Rust・全8gate・旧回帰を通過。通常/Insert/Command/Visual/operator/記録中、mapping迂回、4095〜8192byte破棄、重複signal、Normal macro中断、readonly/pipe/shell ACK後の復帰、起動設定の取消を検証。基底handlerを対話全期間で保持し、More ESCと共通interrupt_inputを保つ。生成Insert/Command・準備worker等は次項）
- [x] 生成Insert/Commandおよび準備worker中のOS SIGINT（生成22対・準備8対、1686Rust/全8gate・旧回帰が一致。mapping待機・ESC/C-C mapping迂回・重複/期限・typed/生成Ex履歴/echo・Insert/Command macroのESC→C-C記録、未確定decoderの次read/期限・同slice編集のESC再描画と別packet25ms、準備checkpointの中断/子未起動と短writeの子終了後flag消費を検証。新Root3/Engine3/View3を追加しCIへ新2行を登録。他のsignal/wait・幅/resize等は引き続き残件）

### ファイルI/O

- [x] `rust-vim`: `Effect::LoadFile` と `Event::FileLoaded`
- [x] `rust-vim`: `Effect::SaveFile` と `Event::FileSaved`
- [x] 文字コードの判定(`utf-8,cp932,euc-jp,latin1`)と `encoding_rs` による変換
- [x] UTF-8以外の往復検査と、不一致時の警告
- [x] `fileformat` の判定と保存時の復元
- [x] 最終行の改行の有無を保持
- [x] 一時ファイル、`fsync`、権限の引き継ぎ、`rename`、親ディレクトリの `fsync` の順で保存
- [x] シンボリックリンクの実体を解決して保存
- [x] ハードリンクがある場合と、ディレクトリに書けない場合のバックアップ付き直接書き込み
- [x] mtimeとサイズの記録と、保存前の照合
- [x] 仮の入口 `:w`, `:w!`, `:q`

### ビューと端末

- [x] `rv-engine`: `Window::topline` によるスクロール位置

- [x] `rv-view`: ビューポート内の論理行だけを折り返す
- [x] `rv-view`: `unicode-width` によるセル幅の計算
- [x] `rv-view`: 最終列に収まらない全角文字を `>` で次の画面行へ送る
- [x] `rv-tui`: 端末の実カーソルを論理カーソルの位置へ置く
- [x] `rv-tui`: `ttimeoutlen` で `<Esc>` とAltキー列を区別する（Mainのraw byte/明示termcode/Engine期限を接続し、既定160msのfilter5件・明示Alt/20msのmapping47件・入力protocol10件を実端末で比較）

### テスト

- [x] `|` でカーソルを表すゴールデンテストのDSL
- [x] `proptest`: バッファと `String` のモデルの一致
- [x] `proptest`: 位置変換の往復一致
- [x] `criterion`: 入力から描画までの遅延、起動時間、100 MBのファイルを開く時間
- [ ] 夜間の性能計測をCIで実行
- [x] 障害注入ハーネス: 書き込みの各段階でプロセスを強制終了する

### 通過条件

- [x] 障害注入テストを通過する
- [x] 100 MBのファイルを1秒未満で開ける

## M2 Vim文法

### 入力キューとパーサ

- [x] `rv-engine`: `QueuedKey` と単一の先行入力キュー (`Typed`, `Mapped`, `Macro`, `Script`)
- [x] `rv-engine`: 1キーずつ受ける `Parse`, `Command` の状態機械
- [x] `rv-engine`: `["レジスタ][カウント]オペレータ[カウント]モーション` の解析

### オペレータとテキストオブジェクト

- [x] `rv-engine`: `MotionResult` と `MotionKind` (`Exclusive`, `Inclusive`, `Linewise`)
- [x] `rv-engine`: オペレータ `d`, `c`, `y`, `p`, `P` と行単位の `dd`, `yy`, `cc`
- [x] `rv-engine`: テキストオブジェクト `iw`, `aw`, `i"`, `a"`, `i(`, `a(`
- [x] 例外規則: カウントの掛け算(`2d3w`)
- [x] 例外規則: `cw` は単語末尾の空白を残す
- [x] 例外規則: 行末の単語での `dw` は次の行を結合しない

### レジスタ

- [x] 無名 `"`
- [x] 番号 `0`, `1`〜`9`
- [x] 小削除 `-`
- [x] 名前付き `a`〜`z` と、大文字の追記 `A`〜`Z`
- [x] クリップボード `+`, `*` への書き込み(`Effect::SetClipboard`)
- [x] クリップボード `+`, `*` からの読み取り(`Effect::ReadClipboard`, `Event::ClipboardRead`)
- [x] 読み取り専用 `.`, `:`, `%`, `#`, `/`
- [x] ブラックホール `_`
- [x] `Register` の `kind` (`Charwise`, `Linewise`, `Blockwise`)による貼り付け

### ドットリピートとマクロ

- [x] `.`: Insertモード中の入力を含むキー列を保存して再投入
- [x] `3.`: カウントを元のカウントと置き換える
- [x] `q`: マッピング解決前の原打鍵を記録
- [x] `@`: レジスタの内容を `Macro` としてキュー先頭へ戻す
- [x] モーションの失敗でキューの残りを破棄し、再帰マクロを止める
- [x] 大量・無限再生を協調的に処理し、Ctrl-Cで中断できる
- [x] 記録した特殊キーの本文貼付・再ヤンク・再生・保存でバイト由来を保つ

### undo

- [x] `rv-core`: 差分をノードに持つundoツリー
- [x] `u`, `Ctrl-R`, `g-`, `g+`
- [x] Insertモード外で `Typed` のキーを消費する時点でTransactionを閉じる
- [x] `Mapped` と `Macro` のキーでは閉じない
- [x] `proptest`: 全undoで初期状態、全redoで最終状態に戻る

### Visualとマーク

- [x] `rv-engine`: Visualモードの選択とオペレータの適用（`v`, `V`, `d`, `c`, `y`, Escapeとモーション）
- [x] `rv-view`: Visual選択のスタイル
- [x] `rv-engine`: マークの設定と移動

### 差分テスト

- [x] 手書きのケースのコーパス
- [x] 文法から生成したキー列のコーパス
- [x] 不一致の自動最小化と報告
- [x] 国旗とZWJ絵文字の `x` を既知の差異リストに記録

### 通過条件

- [x] 単一バッファの編集コーパスで差分一致（空Visual Change修正後、元手書き4120件＝4118一致＋既定grapheme差異2件と、固定seed90530550456358の元生成10000全stateが成功。case9898を含む原コーパス/全比較を維持。証跡/tmp/rust-vim-startup-interrupt-e9c0998/attempt2/regressions）

## M3 Ex・正規表現

### Exパーサ

- [x] `rv-ex`: `範囲 + コマンド名 + ! + 引数` への分解
- [x] `rv-ex`: 名前と最小省略形を持つコマンド表
- [x] `rv-ex`: `|` で分割できるかをコマンドごとに表で持つ
- [x] `rv-engine`: `ExHandler` traitの定義と、実行ファイルからの注入
- [x] M1の仮の入口をExパーサへ置き換える
- [x] 長いExコマンド行の折返し（元の80×24 `:set `+80空白+`report=2`は両者cursor13/23で一致。79/80/81/93/159/160cell、編集/履歴、全角/結合文字、画面超過とLeft、silent、成功/取消、短長E518/E492/print/read、20/40/120列/実SIGWINCH/高さ変更をMain/Native37対の全画面/cursor/保存/元file/端末復元で検証。Engine9/Ex3/View9、1707Rust/全8gateと旧15群が同一の固定本体で成功。任意の長い出力とread/filter混在・幅/resize全組合せは下記のファイルMVP等で引き続き未完了）

- [x] Ex出力ページャーのEnter待ち中の表示済み画面のresize（新View2/TUI1、長いquery/E518・ASCII/全角/結合文字・奇/偶幅・高さ縮小/拡大/連続変更のMain/Native13対。表示済みcellのclipと拡大領域の空cell、cursor、新出力の同文置換・Enter復帰を検証。切れた全角の半セルは端末に保持させ、解除時は全描画へ戻す。1710Rust/全8gate、前回37対と旧15群も固定本体で成功。More/readonly/shell待機のresize、任意read/filter出力混在は引き続き未完了）

- [x] 通常の範囲printとMoreへの移行（新Ex8、Main/Native21対。:%pの全行、単一行の本文cursor、字下げ/前位置、満杯行後の空行、全角の右端marker、E749、barのq取消/SPACE継続を検証。1718Rust/全8gate、新21を含む全19群を782file/実entry binary41本固定で成功。Moreのresize・任意global集約/ストリーム出力は引き続き未完了）
- [x] 通常・範囲・globalのprintで元バイトから論理出力と表示を生成（対Vim 50状態・実PTY17対、Rust 2554テスト。単独高位byte、C1と結合文字、Tab、undoと保存不変を検証。barの混在出力とC1の端末右端は残る）
- [x] bar連結内のprint・設定照会・置換出力を順に保持（連結を含む80論理状態、実PTY14対、統合15検査・Rust 2557件。More後の追加と取消、独立した範囲printの置換を検証。任意producer連結とC1列端は残る）
- [x] printのC1列端で論理列・可視セル・確認待ちを保持（単行、範囲、barの恒久実PTY89対、別の40列/global/More resize19対、統合15検査とRust 2558件。保存、端末復元、表示が一致）
- [x] 同じEx入力の先行出力をglobal print・検索不一致へ継承（実PTY13対、print連結全27対、Rust 2561件と統合17検査。Moreからの追加・取消、最初のreadによるfooterの上書きを検証。global本体の任意出力集約は残る）
- [x] 通常readの後続print/設定照会にファイル報告と挿入前画面を継承（新実PTY10対、連結の全37対とraw print 89対、全Rust 2562件・統合17検査。raw名の既存背景保持も検証。長いreadの確認後viewportと連続readは残る）
- [x] undolistの前後へ同一Ex入力の出力を保持（空履歴、相対時刻、More継続・取消を含む52条件/250画面、論理191条件・時刻33条件。Rust 2564件、統合10検査。任意I/O混在の履歴は引き続き検証）
- [x] global本体の設定照会と行数報告を同じEx入力の出力に接続（新実PTY19対、連結全56対、Rust 2567件、統合17検査。無出力の通常操作と行削除、Moreからの継続・取消、通常read後のglobalに渡す挿入前画面を検証）
- [x] 通常read後の範囲printページから挿入前の画面下端を使って復帰（resizeなし、最小scrollと中央寄せ、q/SPACE/Enter、折返し、nomore。新実PTY8対、既存の範囲・連結77対、Rust 2568件、統合17検査）
- [x] number有効時と行番号指定時のprint報告に行番号を付与（単行・範囲・global・置換、999行と1000行の幅境界、Tab、read後のページ表示を検証。既存を含む実PTY86対、Rust 2569件、統合17検査）
- [x] 先行printページ内でread報告を最後の出力行へ上書き（SPACE後の通常read、末尾read、後続printと設定照会、qによる取消。追加実PTY5対、既存を含む91対、Rust 2570件、統合17検査）
- [x] 通常 `:read` の連続挿入・折返し入力・単独報告と確認後の画面（挿入前の表示と出力の所有を同じEx入力で引き継ぎ、端末内スクロールの判定に実際の折返し行数を使う。新しいRust回帰に加え、範囲・連結・単独報告111、画面cache25、globalの端末49、ファイルI/O177の実PTYが一致。Rust 2575件・統合19検査が成功。ファイル操作全体は下の残件）
- [x] More中のresizeと出力継続（元23+同寸法WINCH1+高さclip2の静的26対、global read/printの元8+幅/readonly/連続resize7の15対。Engine raw位置/所有行のjournal、View物理画面/window fraction/print開始cursor、TUI clip/実scroll/pending-wrap、file報告の省略とRoot SIGWINCHを検証。kernel通知と明示通知の二重送信を除き同寸法条件は保持。1736Rust/全8gate、788file/実binary41本固定で新41・旧19群の全21群成功。ほかの待機・任意read/filter混在は別の未完了項目に保持）
- [x] 範囲だけを入力したExの移動（通常17+境界12と、元9+追加21のsigned文脈/検索30、計59Main/Native対。負semicolon例外後の現在行を安全なCore Posと別に保持し、j/k・横/取消/空Insert、絶対移動・Normal uとEx undo・load/enew・検索の復帰を検証。正semicolonの最終文字clampと従来quiet/公開strict APIを保持し、bare検索の正/負起点のwrap報告を追加。新Rust13を含む1763Rust/全8gate、802file/実entry41本固定で旧23群+新30の全24群成功。正常editのfile報告2は下記の独立した15条件へ拡張して検証し、file MVP/M3全体は閉じない）
- [x] 大きい折返し行へ通常jで移動した後のfooter消去（完了済みEx入力を、同bufferの本文viewportが変わる再描画で消し、後続描画でも復活させない。1600/1760字の非scroll保持、1840/1841/4000字のscroll、遠方G、長い先頭行からの移動を新View2・Main/Native7対で検証。b019f24へ表示修正だけを入れた独立sourceで1738Rust/全8gateと新7対成功。Ex移動と統合後の全回帰は別の検証として保持）

### Exコマンド

- [x] 上流3995の確認終了後の仮想行末とCtrl-C診断（既存2unitの入力を保ち、終了直後cursor/undo前位置の元24差を修正。元480全状態、新Main4の終了直後/後続query全24行・cursor・独立保存・TTY、旧確認145保存/質問到達/TTYとW10 30の元phase比較が一致。最終標準8gate/2002Rust成功。Ubuntu修正版への誤った終了位置補正を撤回し、全:s/M3は未完了のまま） 2026-11-14追補: 通常の初期質問の原4文面/全frame/cursorもNativeへ一致させ、元480状態と145保存/readonly30/報告180、2274Rust/標準8gate・監査41219を確認。初期4を全回収後に恒久assertし、全M3親は閉じない。

- [x] 置換の引用区切りと式slotの選択（:s\/・\?・\&、r、検索/置換履歴とbarを新465件で検証。旧963/126/480/global969を含む3003状態、実Main8・global More3・既存read15の26条件が一致。global printの先頭非空白/蓄積、:normal非scroll、確認終了時Normal cursorとACK後echoも検証。標準8gate/2000Rust成功。任意出力・端末サイズ変更・出力の混在を含むM3の通過条件は別項に記録）

- [x] 置換末尾件数のNative long境界と診断/報告の固定範囲（固定Big8.2.3995の元112全状態・112実PTY全8field/独立保存/元file/exit0/TTYが一致。巨大数字をlong上限へ飽和し、訪問行なしでは検索/置換履歴を更新してreadonly/確認/undoを訪問しない。E939/E488/E146/E486、count-only単複/print位置、成功報告＋後続errorのACK/colonを恒久testへ固定。2273Rust/標準8gate・実8runtime、旧3003状態・既存14群413状態636端末・open99端末・関連370端末、最終監査89492/errors=[]。新112のstate/PTYをCI接続。入力由来/任意出力混在等と:s/M3全体は閉じない）

- [x] MVPの禁止bangと先行番地評価（Native EX_BANG/EX_RANGEと全宣言CommandDefが一致。元380+mark51/前後検索4の435 Typed入力で全出力byte・43register/71mark/options/cursor/text/元file一致。NoRangeのE481、undo領域のE16、行領域のE20/E486、数値境界より前のE477・semicolon・先行set照会とwrap投影を新Ex3で検証。元48+新6のMain54と旧88の142PTY、2047Rust/標準8gate、旧7412とmapping591を含む8438比較、audit12913/source/8runtime成功。bangなしrange/file option順序・一般silent!/長出力/属性/resizeとMVP親は未完了）
- [x] bangなしNoRangeと++失敗の番地優先（元435を先頭に保つ1198 Typed入力で全出力byte・43register/71mark/options/cursor/text/元file一致。NoRange 50形・E481/E16/E20/E486/E474の順序、複合番地の全評価/semicolon、先行queryとpartial ++bin未適用を新Ex4で検証。元54+新8のMain62と旧88の150PTY、2051Rust/標準8gate、旧群を含む9201比較、audit16916/source/8runtime成功。有効file option/通常file I/Oの複合番地・その他の診断/長出力/resizeとMVP親は未完了）
- [x] 通常file/filterの番地評価と非同期範囲保持（元1198を保つ1510の全state/診断byte/元fileが一致。有効++と通常read/write/wq・shell/filter失敗の先行lookupを検証し、新Ex3で非同期read挿入先/filter範囲の再検索防止を検証。標準8gate/2054Rust、旧群を含む9513比較/旧150PTY、audit21493が成功。追加成功PTY3のうちread/filter2は保存/cursor一致・footer表示差が変更前binaryでも再現するため、成功比較へ加えず残件として保持。逆順range対話・file MVP親/M3は未完了）
- [x] 通常readの末尾追加後の報告保持（新Engine2で末尾保持/途中非保持、新Main5の現在/先頭/末尾/複合番地/有効++の全7field/独立保存byteが一致。旧read87状態、旧Main62/edit15/range21/resize26/globalread15を含む144PTY、標準8gate/2056Rust、audit6976が成功。初案timeoutと途中挿入3差・未修正filter1差は保持。任意の形式/幅/空buffer/警告混在とfile MVP親/M3は未完了）
- [x] 末尾filterの行数変化後のfooter保持（filter範囲の後ろに既存行が残るかを保持し、途中の行数変化だけでfooterを消す。新View1/元1、恒久Main7の全7field/独立保存byteで元4差を解消。前回元3/read5/旧filter80/Main62/edit15/range21/resize26/global15を含む234PTY、標準8gate/2057Rust、audit5342が成功。任意幅/長出力/resize・readonly全混在とfile/shell MVP親/M3は未完了）
- [x] 逆順行rangeの基本対話とread/write完了報告（y/n/Esc/Ctrl-C/Y、拒否時のbar停止、検索/semicolonの一度の評価、承認後の境界/++検証、質問履歴/折返し/Enter確認、read成功時の質問置換と基本Unix write報告を検証。Ex23/View3/Root保存9を含む2087Rust・標準8gate成功。元1510を保持した1573状態/診断byteと225PTY、監査16644が成功。恒久63状態比較も全field/元file/独立書込先が一致してCIへ追加、AST/bash構文と追加監査1952を確認。CI全体の最新clone実行は未実施。任意の属性/幅/codec・wq/bar/readonly混在/取消/古い通知/normal/macro/sourceの全由来は未完了、詳細docs/reversed-range-plan.md。file MVP親/M3全体は閉じない）
- [x] 逆順rangeのwrite後bar継続と確認背景（set更新/照会、1行/複数行print、error、readをy/n/Yyで検証。kept write再表示を継続完了へ延期し、ACK中のnumberとread部分画面を保持。長い保存先・折返しcommandのmessage領域/次read開始列も元fixture81で検証。新Core7/View2を含む2096Rust・全8gate、最新全8実行物で恒久81状態/全診断byte/独立fileとUI20が一致、監査20398成功。元1510/旧176PTYは幅修正前候補で成功。物理Tab補完とCtrl-V Tab履歴、wq/取消/古い通知/任意形式・幅・属性/全入力由来は未完了。file MVP親/M3は閉じない）
- [x] 逆順wqの基本終了と別名保存後の未保存拒否（全文wq・変更済み部分wq!・変更済み別名wqとbar後続にy/n/Yy/Esc/Ctrl-Cを適用。別名保存後に元bufferがmodifiedなら成功write報告を保持してE37/E162を表示し、後続barを止める。新Core1/関連36、2097Rust/全8gate、最新全8実行物で元15+別fixture15の全画面/独立保存byte/終了/TTYと元range81が一致、監査6946成功。恒久PTYをCIへ追加。実I/O失敗・取消/古い通知・任意形式/幅/属性/全入力由来は未完了で、wq全体/file MVP親/M3は閉じない）
- [x] 逆順rangeのCore取消と遅延通知の分離（write/wq×y/Yy×Typed Ctrl-C/Event::Interruptの8条件で、取消済み質問への完了報告追記/ACK復活/Quit/bar再開を防ぎ、発行済みsaveの完了と保存版反映を保持。旧readが新質問へ届く場合と重複saveが新read/Typed queueへ届く場合も新3testで検証。関連Ex34/保存21、2100Rust/全8gateと元81状態/wq30PTY、監査5540成功。PTY helperの正常終了poll競合も元exit0/TTY・決定的race・再実走で修正。実OS I/O中のNative取消、任意通知順/全入力由来・実I/O失敗等は未完了で、取消全体/file MVP親/M3は閉じない）
- [x] 逆順wqのcopy/directory/open失敗と確認履歴（既存copyのE13、dirのE17/強制E502、親不存在/0500のE212、不可codecとの優先順位、bar失敗の元colonを元24+通常Ex/global2+追加3で比較。Root Ex preflightと低レベルE213優先を分離し、開始名は失敗履歴に保持・成功時は完了報告へ置換。新Root1/既存codec7・Core40、2102Rust/全8gate、最新全8実行物で元29+別29+旧81の139状態/全診断byte・UI27+旧wq30の57PTY・保存marker7、監査9049が成功。恒久29をCIへ追加。UID0 helper実走・CI/container/全CI、他保存段階/実OS取消/任意形式・幅・属性/全入力由来は未完了。file MVP親/M3は閉じない）
- [x] 通常file保存の変換報告と長いrange質問（SavedMetaの表示byte数/変換結果を実meta.lenと分離。不可codec E213/force fallback、Latin1/CP932、UTF16 BOM/DOSの通常18×元/別fixture=36状態と実PTY18が一致。表現不可12×2はNative差を全保持して独立target保護を検証。新Root1/Ex1/View1を含む2105Rust/全8gate、旧139状態/57PTY/marker7・追加旧20PTY、監査10288成功。wq採取は元10秒内の完了待ちと600ms遅延の元全15失敗/修正全15成功で検証。その他codec/幅/属性・実OS取消・全入力由来とfile MVP親/M3全体は未完了）
- [x] command行のCtrl-V引用Tabと引用Ctrl-C（引用待ちをCoreへ所有し1キーのmapping回避/現在位置挿入、colonと履歴保持、割込時解除、表示用^のsuffix/右端空行を検証。新Core5/関連31、2110Rust/全8gate、元15+別fixture15の全状態/診断/独立保存とMain/Native8全phase/保存/TTYが一致。旧175状態/保護24/95PTY/marker7も最新8runtimeで回帰成功、監査8200。通常Tab補完・数値指定引用/特殊キー・検索/全入力由来、file MVP親/M3全体は未完了）
- [x] 既定Ex command/option名の補完と候補巡回（CIと同じBig8.2.3995のcommand589/option359・短縮名/bool121を保持。純粋Ex contextとCore置換/cursor/元prefixを含む巡回、初回ShiftTab/逆巡回/CtrlN/P、一意候補後の履歴、ic/scs、literal contextを新Ex10で検証。write後shellのecho/status所有・確認済みfooter抑制/取消と重複を新4で検証。2124Rust/全8gate、Big参照262観測状態・151frame対+実TTY/save17=168端末条件・独立保護24/marker7、監査16049成功。元物理Tab15/直接shell9/Normal・Bigの元UI12/非zero UI4差を保持。Normalのoption333/107をBigへ読み替えず、元typed test5入力も残し引用5を追加。ファイル名/option値/動的候補/一般wildmode・検索/全入力由来、実OS取消とfile MVP親/M3-M5/最新clone全CIは未完了）
- [x] 既存型付きoptionのraw現在値補完とNative command描画cache（ByteText候補/編集/実行/履歴、SHELL初期値、非正規byte/結合文字/部分描画/一時候補を検証。新Ex4/View3/Root1を含む2164Rust・全8gate、元42を保持した56PTY条件（unique55）と既存照会9、合計364状態/329端末条件・保護24/marker7、監査27130が成功。Native-only byte API TTY62と参照10は比較対へ加算しない。全入力/表示交差と親項目は未完了）
- [x] input termcode現在値補完とsetのEx引用解除（既存端末キー表の値/空値、5演算子/3scope、裸t_xy/bracket/Up、非空literal Tabと原byte実行を接続。bar/quote/newline/CtrlVのEx引用と通常optionの引用解除を分離し、継続は元位置から再解析。新Ex6を含む2170Rust/全8gate、新15全状態/36PTYと旧364状態/329PTY、保護24/marker7、既存照会1122、監査24254成功。Native-only70の値byte/成否をfixtureへ固定し、再実走38を追加unique条件へ数えない。output termcap/wildchar/pastetoggle/動的な名前/別profile・全入力由来は未完了）
- [x] 出力termcapの値とt_clの全描画（固定xterm-256colorの初期値84件、照会と演算・scope・復元31件、実端末17対と既存41対、入力コードの回帰2424条件、Rust 2591件を確認。t_Coの配色13実端末対と増分検索の既定配色、t_ce・t_vi・t_veの11実端末対、t_md・t_meの5実端末対、t_cmの明示書式6実端末対と設定5操作、前景／背景と代替コードの14実端末対、t_mrの6実端末対が一致。残る出力機能の実端末適用は継続中。）
- [x] 端末コード名補完（固定termcap84名→現在の非空入力名→bracketキー144名。profile/空値/順序/scope/Bool prefix/大小文字/cursor後尾を新4unitのred→greenと19実PTYで検証。既存値補完36・標準8gate/2296Rust・I/O8経路167handleも成功。output termcap値と補完親/M3親は別の残件）
- [x] wildchar/wildcharmの値・補完起動と数値引用の固定条件（global数値wc9/wcm0、Native775値/照会/候補byteと全775候補実行・Native失敗279を保持。Typed/生成入力、F1/ShiftTab/Esc、mapping右辺literal、decimal/hex/octal/u/U、raw NULとdecoded0、signed再配送、normal終了境界と端末消費/マクロ記録を接続。新24を含む2194Rust/標準8gate・全command exit0、新34+旧379=413全状態、新60+旧365=425端末条件（408frame対+実childTTY/save17）、保護24/marker7/照会1122、監査29196/errors=[]。新60はunique59、旧Raw56のunique55も保持。Native-only値/候補/引用51/記録3をPTYへ加算しない。mapping LHS候補/そのno-match fallback、protocol modifier/alias/全入力交差・検索、別profile/output termcap/pastetoggleとoption補完親/M3-M5/最新clone全CIは未完了）
- [x] 既定設定のmapping LHS候補とno-match literal/regex診断（Engineでsimplified aliasも取得し、6mode候補とunmapのmode制限、global/buffer分離、隣接attribute、byte表記/sort/dedup、Native159候補byteを検証。E944の診断付きliteralと表示所有を追加し、静的/実Rendererのscroll・Esc後保持も固定。新7を含む2201Rust/全8gate、既存413状態と新38+旧425=463端末条件・保護24/marker7/照会1122/追加9、監査61991/errors=[]。並列旧18でfollowing2差が出た原記録は保持し、同18を入力/250ms/10秒期限/全field不変の直列で一致、未実行位置/変換も回収した。原6worker全成功や原因確定とはしない。38はunique38、Native-only159をPTY/全状態へ加算しない。cpoptions/magic設定機能・長い/raw prefix/反復診断/resize/pager/全入力由来と補完親/M3-M5/最新clone全CIは未完了）
- [x] ファイル名補完の非同期候補・引用・診断の固定範囲（write/wq/edit/readと環境展開option値、元ByteText・要求時snapshot・取消/遅着/queued input、wildignore/wildignorecase/suffixesとlist演算、現在/代替/番号/カーソル変数・修飾子/HOMEを接続。Native参照は候補176×2、option260/list576/式196/HOME14/ignore594（例外112を保持）/regex25/raw glob14/引用34。query例外と対話時の診断付き候補を分離し、33Main/Native全7field一致・unique33をCIへ追加。2236Rust/標準8gate、413状態/496端末（479frame対+実childTTY/save17）、保護24/marker7/query1122/追加9、監査34703/errors=[]。初回cwd setup23差・診断2差・旧raw56中11表示回帰を原記録へ保持し、全56を入力/Native期待不変で再一致。active source/argument-list/oldfiles、追加非scalar/control regexp、isfname/残る+command/backtick/quote/pending入力交差・一般wildmodeと補完親/M3-M5/最新clone全CIは未完了）
- [x] isfname設定とfilename補完のdelimiter/++option語頭（Global isfname/isfのNative既定値・文字/range/@/除外/comma文法・不正更新rollback、set/setlocal/setglobalとlist演算を設定364条件で検証。元61値の1..255全文字分類＋追加7文字、set303を恒久fixtureへ固定。元ByteTextのNative単位でisfname/wildcard skip・backtick内語頭を選び、要求後の設定変更でもspanを保持。++optionの末尾補完と9..13/space境界を532候補条件・Main/Native18全7fieldで一致、18はunique18。VT4差のredと元520/12/全508成功を保持して修正後全回帰。2241Rust/標準8gate、413状態/514端末（497frame対+実childTTY/save17）・保護24/marker7/query1122/追加9、監査36274/errors=[]、CI接続済み。raw/non-scalar設定文法、+command内の別補完/残るquote/全入力交差と補完親/M3-M5/最新clone全CIは未達）
- [x] editの+command内補完とliteral Tabからfile候補への移行の固定範囲（元ByteText/offsetで既存Exループを再開、+wordをbar/commentより先に走査。Native inner45の候補byte/置換位置とMain/Native14全7fieldが一致、unique14。全2243Rust/標準8gate・413状態528端末（511frame対+実childTTY/save17）/保護24/marker7/query1122/追加9、監査36728/errors=[]、CI接続済み。outer/inner API108組を全Main一致へ読み替えない。shell PATH等のproducer、さらに入れ子/残るquote/全入力交差と補完親/M3-M5/最新clone全CIは未達）
- [x] shell command補完のPATH候補・引数文脈・shell引用/診断の固定範囲（ShellFiles/型付きkindを既存非同期pendingへ接続。PATH順と各directory内sort/ignore/suffix、X_OK/dir・明示.と空要素、prefix除去/最初のbasename保持、shell用escapeを実装。Native408×2の816候補/診断結果・診断6を保持し、原20+診断4のMain/Native24全7fieldが一致、unique24。 `:read! !`・`:!!`・シェル語頭の追加9件を含む実端末33件と既存ファイル名補完38件が固定Vimと一致。2246Rust/標準8gate、413状態552端末（535frame対+実childTTY/save17）/保護24/marker7/query1122/追加9、監査37203/errors=[]、CI接続済み。追加PATH長/permission race/未知environment/raw/control/quote/全入力交差・他producer/文脈/一般wildmodeと補完親/M3-M5/最新clone全CIは未達）
- [x] 環境変数名補完の既定識別byte・候補・文脈の固定範囲（EnvironmentNamesとEnvironment kindを既存pendingへ接続し、$を残す置換span・名前だけのRoot列挙・99byte切詰めと重複保持・forced case/escape/sortを実装。原324と追加25候補byte、元20+未完brace4+µ入力2の全26Main/Native全7fieldが一致・unique26。µのLatin1 setup失敗2差を保持し双方UTF8で原24Native全fieldも不変。2250Rust/標準8gate、413状態/578端末（561画面対+実childTTY/save17）・保護24/marker7/query1122/追加9、全12回帰群成功、監査38057/errors=[]、新26をCI接続済み。isident設定/追加raw/control/99byte UTF8境界・全入力交差/他producer/一般wildmodeと補完親/M3-M5/最新clone全CI/性能/fuzzは未達）
- [x] global isident設定・文字分類と環境名補完の固定範囲（isident/isi既定値、既存isfnameと文法共有・初期表/256以上分類の分離、set/local/global/list演算・不正更新保持、要求後設定変更でも元span保持を接続。Native368設定を62直接値の全分類＋set306へ固定、480候補byteと14Main/Native全7fieldが一致・unique14。2256Rust/標準8gate、413状態/592端末（575画面対+実childTTY/save17）・保護24/marker7/query1122/追加9、全13回帰群成功、監査39718/errors=[]、新14をCI接続済み。初回testの未依存JSON/直接let成否判定/裸$のchild環境48差は原記録へ保持。正規表現クラス・環境値展開・eval等への設定伝播、raw/control文法とUTF8切詰め/全入力交差・他producer/一般wildmode、補完親/M3-M5/最新clone全CI/性能/fuzzは未達）
- [x] isident設定を所有するoption/file環境値展開の固定範囲（ExpandOption/ExpandFilename/補完contextの発行時表をRoot共通byte走査へ接続。Native12設定×18入力の216set/216実editがpath/body/error/errmsg一致し、実Main/Native44対は全7field・独立保存・終了/TTYが一致。ENOTDIRのreadonly/診断とE77後本文cursorも回帰化。2261Rust/標準8gate、全14回帰群413状態/636端末（619画面対+実childTTY/save17）・保護24/marker7/query1122/追加9、監査40862/errors=[]、新44をCI接続。69set差・観測補正後32edit差・実端末6表示差は原logを保存して修正。direct216/expand216はNative-only参照のまま。raw/control/limit/UTF8全交差・起動時VIM namespace・一般permission/W10全入力所有・他producer/一般wildmodeと補完親/M3-M5/最新clone全CI/性能/fuzzは未達）
- [x] option値補完全体（数値/文字列・空値・5演算子・scope/短縮名/HOME/escape、command行/履歴/colon/実装済みoption引数と継続のByteText、raw現在値候補を検証済み。出力termcapの現在値補完と、pastetoggleの5演算子・3スコープ・特殊キーを含む現在値補完の個別条件も検証済み。入力termcode名の元2バイトを使う現在値補完は、括弧の有無、不正UTF-8、コマンド継続を検証。E436の直後に実行が失敗した場合は、先行表示を保持したEnter待ちを実端末で検証。shellのファイル名候補で波括弧内の変数名をリテラルに扱う分岐と、通常の環境変数展開を実端末で検証。ファイル名補完の `<cexpr>` と接尾辞を追加の実端末2対で検証。通常ファイル名補完の `<cfile>` と接尾辞、過長UTF-8と非スカラー値の候補を確定して開く経路を追加の実端末4対で検証。`isfname`・`isident` の原バイト設定と診断・後続を固定Vimとの54対で検証し、文字表の所属と12対の実端末補完・再確定も照合。Ctrl-Lから最初に横長メニューを開くときと、一時的なステータス行を解除するときの本文スクロールを幅12・13・17・20列の恒久4対で検証。明示の `laststatus=2` で旧メニューの行を保持する編集・再補完・リサイズ・診断を幅17・18列の恒久8対で検証。折り返し後のCtrl-D、一覧からのTab、Backspace、編集後の一覧と繰り返し一覧を幅16〜19列の恒久10対で検証。候補自体が折り返す場合と長い直接入力の一覧見出しを恒久の実端末16対で検証。幅・高さ変更時の通常入力・ページ送り・一覧再表示を恒久18対で検証。候補名の途中・候補間・行末でのqと、一覧だけを閉じるCtrl-Cを実端末の恒久12対で検証。幅16・20・21列で一覧の行戻り・行送り・中断を恒久6対で検証。先行するファイル読込報告・入力・単行と複数行のEx出力に戻る操作を恒久14対で検証。幅8・10・11・12列で `wildmode=list,full` の一覧、候補巡回、取消と保存をコマンド名・ファイル名、横長メニューあり・なしの16対で検証。同じ幅で候補選択後にCtrl-Dで再表示し、再びTab、取消、保存へ進む画面を横長メニューあり・なしの16対で検証。幅8・12列、高さ8・12行で、候補一覧の初回表示、行・ページ送り、末尾移動、操作案内、q・Ctrl-Cでの中断、保存を40対で検証。幅8・10・11・12列で `list:full`、`longest,list,full`、`longest,list:full` の仮表示・一覧・巡回・取消・保存を64対で検証。同じ幅で `list:longest` と `full,list:longest` の折り返し、同じ入力での再補完、横長メニューの開閉と保存を48対で検証。幅8・12・16列で一覧を開いた後の幅・高さ変更、連続リサイズ、ページ送りと中断を46対で検証。幅8・10・12列で候補の行・ページ戻りと前進・中断、幅11列へのリサイズを恒久24対で検証。最初のページから起動時のファイル読込報告まで戻る経路とその後のリサイズを恒久12対で検証。幅8・10・12列の対話的な読込報告、本文差し替え、一覧からの戻りとリサイズを恒久12対で検証。読込コマンドと次の入力を同じ端末入力で送り、報告を描画してから次の入力に進む経路も恒久12対で検証。物理端末からのサロゲートとUnicode範囲外の入力は、`:set sh=` と `:edit` の4対で補完・確定・保存を検証。宣言済み数値・文字列36種は既定と設定後を各1,065件、シェル・viminfofileのファイル名値360件、wildcharmの数値527件で検証。固定端末表の値と設定済みキー、原バイト、ファイル名展開、候補表示・継続を含む恒久12群も通過。[検証記録](ex-coverage.md)）
- [x] wildmode/wimの4段階の補完と候補一覧表示（full/longest/list、最長一致と元入力への復帰、設定演算子、非同期ファイル候補を検証。新33対と既存93対、Rust 2580件、統合7検査が成功。初回の単独longestを進める条件、横長メニューの表示開始位置、ファイル名の引用表示を追加の実端末試験で検証。候補一覧や初回Shift-Tabからの候補巡回と、同じ段階に複数指定があるときの表示順も実端末で比較。通常補完とCtrl-Dの明示一覧からの親子移動、縦一覧の追記、末尾名の表示を検証。12〜18列で補完中の折り返しによる本文・一覧・入力の表示位置を比較。lastusedの複数バッファ順と固定Vimの内部下限12列を下回る物理端末での描画差は残件。）
- [x] 長い補完候補一覧のページ送りとコマンド行への復帰（more/nomore、上下移動、qでの中断、ちょうど端末高に達した一覧を検証。新しい実端末比較10対と既存の33対、通常出力のページ操作2群、Rust 2581件を含む統合7検査が成功。）
- [x] wildmenu/wmnuの横メニューと候補移動（full/longest/listの組合せ、狭い画面と選択強調、左右の巡回、ディレクトリの上下、単独候補を検証。新18対と既存104対、Rust 2583件を含む統合8検査が成功。）
- [x] 明示Ctrl-Dの候補一覧（入力とカーソルの保持、一覧の追記とページ送り、ファイル・global本文、検索と補完対象外のリテラル入力を検証。新45対と既存122対、Rust 2584件を含む統合9検査が成功。）
- [x] ファイルopen失敗のreadonly/診断とread失敗のEnter待ち（11対象×3設定×edit!/read/read ++editの99状態と99実PTYが固定Big8.2に全field一致。EACCES/ENOTDIR/ELOOP・directoryの空buffer、単行cursorと警告/報告の順序・ACK後本文/追加入力/独立保存/TTYを検証。親を列挙できなくても別rootの回復候補を調べ、破損backupは拒否する。厳格なload APIのエラー契約も保持。2267Rust/標準8gate、全14回帰群を含む512状態/735端末（718画面対+実childTTY/save17）、保護24/marker7/query1122/追加9、監査44020/errors=[]。原108差・実端末48差・観測予測missを保持し、新99PTYをCI接続。起動argument/一般W10の入力由来・signal/resize全交差とfile MVP親/M3-M5/最新clone全CI/性能/fuzzは未達）
- [x] ファイル: `:w`, `:q`, `:wq`, `:e`, `:r`（固定Vim 8.2.3995のファイル試験16群、保存55状態、実端末のEx119条件、全Rust 2,863件で確認。 入力の折り返しとルーラーによる報告の省略、Enter確認、ワイルドカード展開を実端末24対で検証。 Enter確認後のEx入力・取消・確定とCtrl-Cの継続を幅18・20・21列の追加8対で検証。 Enter待ちから直接開くEx・検索の取消、確定、再確認は幅18・21列の追加13対で検証。 Enter確認後に開く検索欄の位置・折り返し・診断・再確認を幅18・20・21列の追加12対で検証。 先頭と中央を順に省く報告と、Enter待ちにならない報告後のCtrl-Cを幅22〜40列の追加7対で検証。通常ファイル名の原byteを既存PathBuf要求へ接続。原byte文字コード名のC/C.UTF-8での読込/通常・明示・force保存/新規fileは検証済み。shellのUnicode短縮756条件・変換診断28・Main4は検証済み。起動引数 `##` の環境変数・チルダ・明示グロブとの組み合わせ、VimInfoの `#<N` による名前参照と空履歴の診断、`%` と `#<N` の展開値の環境変数と、明示グロブにおける文字クラス・ブレースを検証済み。グロブの選択・繰り返し・捕捉・逆参照・クラス・大小文字・引用を検証済み。直接指定のチルダパスと後続グロブ、引用済み・未解決のユーザー名を検証済み。`:w >>` の通常追記、範囲・書式、強制作成、リンクと復元を検証済み。所有者の書き込み専用ファイルと強制作成時のumaskを検証済み。所有者以外で読込不可の宛先は固定Vimの追記成功と現行のEPERMを再現済み。所有者の追記準備での権限変更中断と、0444の強制追記後の復元を検証済み。未認識の修飾子の接尾辞と符号付きバッファ番号はファイル操作33条件で検証。空の一時ファイル形式指定の解除は元84件を含む101条件と保存PTY5件で検証。通常ファイル操作の実LF・bar・コメントとCtrl-V、名前展開の続行を135状態と終了時の実端末4件で検証。`:edit` と `:read` の `<cexpr>`、引用、修飾子表記の接尾辞、式がない場合の停止を実端末6対で検証。非正規UTF-8の名前を `<cfile>` で参照する `:edit` と、修飾子を伴う `:read` を実端末2対で検証。代替名の更新を制御する `cpoptions` の `a`・`A` は、明示の読込・範囲保存・追記・失敗と、読み取り専用の成功・中断で検証。再読込位置に対する `cpoptions` の `g`、明示ファイル名、`+command`、後続Ex、undo・redoを恒久の39対で検証。`:edit` を未保存の変更や自動保存失敗で拒否した場合の代替ファイルと後続Exの履歴を検証。無名バッファからの保存で `cpoptions` の `A`・`F`・`P`、範囲、事前拒否、失敗時の名前と操作マークを照合。無名バッファの読込で `cpoptions` の `f`、読込失敗、シェル入力、読み取り専用警告、続く保存を照合。読込・保存で旧ファイル名を再利用したあと、旧ファイルマークの座標とジャンプ・演算子・Ex番地の診断を照合。再読込後の前位置マークと後続Ex・通常移動を照合）
- [x] 単一windowのquit番号/count（先頭0/1/current/last/offsetと後置正countを本文cursorから分離。quit31と既存126を保持した157PTYで未保存拒否/force/引数/range/後続write停止/undo後終了・byte・全termiosを検証。逆順の対話確認、E493、範囲とcount・余分な引数の診断順を固定Vimの300状態と追加の実端末8対で検証。複数window選択はM4、ファイルMVP全体は未完了）
- [x] 正常editのfile報告（元の通常/負semicolon復帰2を前置に保ち、形式・空/BOM・noeol・readonly解除/access・未作成fileの追加10、幅40/20/同80のresize3、計15Main/Native対。filename/flag/行数/元byte数・本文cursor・省略/消去と保存/元file/端末復元を比較。新Engine10を含む1773Rust/全8gate、803file/実entry41本固定の24群成功と、実時刻だけ固定した旧UI群の成功を照合。初回UIの経過秒数0対1のredを保存し、旧44条件/全画面/400ms遅延assertを保持。`silent[!]` の報告、名前解決、自動保存、`+command` と外側の継続を追加の実端末37対で検証。設定で本文/名前を作る起動経路や他の待機/resizeとfile MVP/M3全体は未完了）
- [x] 初期file loadの成功報告（新Engine11/View2、元の形式・HOME/cwd・幅/同寸法WINCH15に記録終了2を追加した17Main/Native対。buffer名/実pathと報告の引数元表記を分離し、低水準openの無表示・診断優先・件数/本文cursor・保存/元file/復元を検証。記録終了の再描画世代でbatch中の古い報告復活を修正。1786Rust/全8gate、807hash/実entry41本固定で25群成功と、完了prompt待ちを追加したread15成功を照合。旧本体baseline15/最初のmacro赤1・採取競合赤1・保存通知Timeout2回も原記録へ保持。設定で本文/名前を作る起動経路・Esc直後の既存表示差・file MVP/M3全体は未完了）
- [x] 起動設定内の保存を通常の保存ワーカーで完了させ、終了と診断を表示（未読込E749・readonly E45・範囲E140、強制／通常／別名／新規保存、wqと後続q!を検証。新しい実PTY18対と既存の起動57対、Rust 2577件・統合6検査が成功。保存エラー・後続出力の残りはファイル操作全体の項目）
- [x] 起動引数を最初のInsertで遅延読込した際の読み取り専用警告（設定行付きW10、80列の折返しと長いパスの中略、続くE45と広幅の強制保存を確認。追加4対を含む起動PTY22対と既存57対、Rust 2577件、統合6検査が成功。狭幅の強制保存とInsert以外の遅延編集は残る）
- [x] 起動設定内の保存失敗を設定行の診断へ接続（既存宛先E13・親なしE212、非強制と強制、通常writeとwqが失敗したときの画面・元と別名の保存byteを検証。追加5対を含む起動PTY27対、既存57対、Rust 2577件、統合6検査。）
- [x] 起動設定の連続保存・途中への読込・折返した読み取り専用警告の保存後画面（固定Vimと起動PTY46対、追加の幅別15対、既存起動57対とread画面25対が一致。Rust 2577件、統合7検査。明示editと保存の連続報告は別途検証。）
- [x] 起動設定の明示edit・normal・writeの連続報告（固定Vimと読込・保存の一行、カーソル、設定内保存と後続マッピング後の2ファイルを照合。全Rust 2577件、統合7検査、設定PTY114件成功。）
- [x] 初期open後のi+Esc直後のモード表示（Rootの単独ESC+readyキーの期限判断を先行キー処理後へ遅らせる。新Root4/旧含むlib74、既定CLIの150ms red/green、元12を完全な前置に保った同一packet14追加の計26Main/Native対で表示/cursor・遅着codeによるInsert復帰/確定・本文/保存/元file/復元を検証。部分CSI/本文変更sliceの既存規則とold assertを保持。1790Rust/全8gate、807hash/実entry41本固定で全26群成功。最初の追加fixtureの誤った1.1秒待機とNative即確定の説明をvoid/訂正として保持し、file MVP/M3全体は閉じない）
- [x] 設定で本文を作成した後の既存起動fileの読込（Insert/名前参照/readに続き通常行置換の遅延Loadを検証。Ex14/Core追加1、通常PTY10/既存40、1865Rust/全8gateが成功。822hash/実entry41固定の28群は27成功/Native観測1失敗を保存し、期待warning明示後の影響read群全体が成功。確認付き・複数行regexの読込継続はNative44/新Ex16/1901Rust・全8gate/通常PTY35で検証済み。確認なし置換のreadonly/W10・後続E45・silent[!]を追加の実PTY7対で検証。 起動readのW10では、端末幅に応じた上書き・0番地・続く設定行のE45・silent[!]を追加実PTY6対で検証。 同じ設定行の `:read | write` がE45で止まる場合は80/160列の追加2対で、診断の順序と1回のEnter待ちを検証。 起動readの報告名では引数なし・%・親パス修飾子・++enc・明示パスを追加実PTY8対で検証。 設定でreadonlyを先に指定したreadでは40/80/160列、空・不在ファイル、続く保存拒否、SIGINT、silentを追加実PTY9対で検証。 起動置換のp/l/#、直接print・範囲print・silent・起動中のq!の確認画面と終了時の標準出力を追加実PTY10対で検証。標準出力バッファを超える場合の起動中/終了時の原バイト、端末スクロール、UTF-8途中の分割、複数行と早期終了を追加9実PTY対で検証。起動時の置換確認の後に印字する場合は、短い置換、1,024バイト超の置換、次の設定行、同じ設定行、取消を追加5実PTY対で検証。最初の置換確認より先に印字する場合は、1,024バイト境界、40・80列、複数ブロックと複数のprint、同じ設定行のbar、引数なしの短い本文を実PTYで検証。印字の前後に置換確認を置き、改行せずVEOFで受諾する場合は、短い出力と1,025バイトの出力の4実PTY対でEnter待ちと端末復元を検証。設定で生成した長い本文を先に印字し、既定のxterm表示で最初の確認に進む場合は、Vimの描画バッファの書き出し順を反映した。端末幅と1,024バイト境界、空白・全角・結合文字を含む21対を実端末で検証。長い本文で最初の質問中に端末を縮小したとき、右端を保持する。連続確認でSIGINTの診断を受諾した後のx・Ex入力を含む追加8対を検証した。質問間に印字する場合は次の質問の前に書き出す。短い本文、前回からの蓄積で1,024バイトを超える場合、複数ブロックとSIGINT後の入力を実端末で検証した。横幅と高さを同時に変える確認でも、折り返し部分、短い移動で書く空白、右端の消去位置を実端末で検証。全角を45列へ狭める1条件は通常の観測器が異常終了したため、同じ実端末操作をlibvtermで別途比較した。読込報告と印字が先行する場合の描画バッファを40・80・160列で検証。明示的なeditの後、印字を伴う長い折り返し行から確認対象へ移る場合に二度の描画を検証した。既定のxterm-256colorでは、印字を伴わない経路を明示的なedit後の12対と、起動引数なしの9対で検証。標準の8色xtermも本文長・端末幅の21対で一致し、バッファ書き出し4対では質問待ちまでの原バイトも照合。t_Coを明示する6通りを設定で生成した本文とedit後で各24対検証し、引数なし5対と標準xterm5対では回答待ちまでの原バイトも一致。起動時のt_cd/t_ceの既定・空・標準ANSIの明示指定と単色を恒久7対と追加64対で検証。最初の質問でt_vi/t_veの標準値・空値と点滅の指定を恒久6対と追加60対で検証。最初の質問でt_cmの標準・桁埋め付きのANSI位置指定とt_me/t_md/t_mrを恒久10対と追加40対で検証。最初の質問でt_AF/t_ABとt_Sf/t_Sbの代替・空値・行番号色を恒久7対と追加44対で検証。hlsearch付きの確認で現在一致とその他の検索色を恒久4対・追加16対で検証。明示読込後の最初の画面外確認は、通常とsilentの読込、端末高・折り返し・検索色を恒久10対と追加32対で検証。先行印字と読込時に画面に収まる本文も各追加5対で検証。二つ目の質問で画面外へ移る場合は、上下移動・折り返し・`:silent edit`・同じ置換内の連続確認・質問間の印字・端末寸法の変更を実端末で検証。質問間に別ファイルを開く場合と同じファイルを読み直す場合は、通常とsilent・長短の本文・読込報告の順序を恒久8対で検証。対象ファイルの読込を停止し、先行するファイル名とsilentでの抑制を同じ8対で検証。最初の質問より前の明示読込でも、停止中のファイル名、読込報告、質問の順序を恒久4対で検証。固定Vim 8.2.3995との起動15群で、初回の確認画面・canonical入力、回答とEOF・端末サイズの変更、読み取り専用警告と中断、暗黙名での保存を再検証した。未読込globalは下項で検証済み。nonbinary EOFの起動7条件は既存設計の保持規定と照合し、Native既定値の補完との差を別保存した。file MVP/M3全体を閉じない）
- [x] 起動矩形putの遅延Loadと読込前undo範囲（BlockPutPlanへregister/count/方向/幅/columns/ambiwidthを所有し、先頭行は元空行・後続はLoaded本文へ挿入。新Ex9/Native43状態、Native setregとRoot Register APIによる実file差分13で本文/cursor/marks/modified/options/保存byte、空/Tab/巨大count/幅変更/取消/失敗/遅着/回復を検証。初回undo mark1差を原本保存し、読込前の行保存と再開時の重複保存回避へ修正。1883Rust/全8gate成功、827hash/実entry41固定の29群すべて成功、統合監査errors=[]。全codec組合せ/他の起動操作/file MVPは未完了）
- [x] 起動文字/行単位putの遅延Loadと全buffer undo（PutPlanをLoad要求へ所有し、LoadedのSaveとputのContinueを連結。新Ex6で基本7条件/空・欠損register/取消/失敗/遅着/重複/待機中register変更/cursor・marks/options・meta・readonly・往復警告、通常PTYの元14＋put9の23で全画面/ACK/独立保存byte/元file/終了/復元を検証。1874Rust/全8gate成功、825hash/実entry41固定の初回28群は27成功/Native途中採取1失敗を保存し、保存完了待ち修正後の影響paging群/全42遅延対照が成功。統合監査errors=[]。矩形put/回復/codec全組合せと設定全体/file MVPは未完了）
- [x] 未読込起動argumentのglobal第一pass（論理0行としてg/vの本文を実行せず、後置file報告を維持。Ex新2/Root新1、Native13状態、通常PTYの元10を前置にした14条件の全画面/cursor/全ACK/独立保存byte/元file/終了/復元を検証。読込済み空bufferは従来どおり実行し、通常globalの走査/報告は維持。1868Rust/全8gate成功、823hash/実entry41固定の全28群が成功。統合監査の対象外となる他の起動操作や全goalの成功へは広げない。設定全体/file MVPは未完了）
- [x] 起動通常行置換の準備済み操作とundo再開（元の空行へのplanned ByteTextをLoad要求へ所有し、plainとsplit/prefixのNative保存範囲を区別、元Ex barへ戻す。警告優先・取消/失敗/重複応答・cursor/marks・複数prefixをEx14、Coreのprefix/tail保存を新1で検証。元10は全画面/ACK/保存/元file/終了/復元が一致し、入力/assert不変でCIへ登録。最終1865Rust/全8gate、初回28群と観測競合修正後の影響read成功、統合監査errors=[]。別置換経路等は上の残件）
- [x] 起動readの準備済みappendとundo再開（元read要求/Loaded/保存済み行範囲を第二Loadへ所有し、argument読込後にCoreへ物理Load/appendを適用して元Ex継続へ戻す。空/失敗read、二段の取消/遅着、argument meta/codec/readonlyとread ++edit、警告優先、変更/操作終端mark、Rootのsource位置付き未作成診断とACK後file報告を新Engine10/Root3・Native mark2状態・通常PTY40で検証。1850Rust/全8gate、元27群の観測競合を診断した修正後の影響群まで通過。置換/未読込global/保存時fixendofline/permission等は上の残件）
- [x] 未読込の起動argument名の参照APIと明示edit（予約中/Insert読込待機中のbuffer番号・%/#特殊register・名前lookupを既存の所有付きpathから取得し、本文/version/metaを変えずdisarm/cancelの寿命を維持。Root新1/Engine新3の有効redからgreen、元25を前置にedit %/#1/%:p/省略を追加した29対で全画面/ACK/独立byte/元file/終了/復元が一致。旧1bd3824 CLIでは元25一致/追加4のinitialだけ赤、1824Rust/全8gate/全27群成功。暗黙read/writeやExの物理行操作全体の対応は上の残件）
- [x] readonly権限の読込結果への所有とbuffer-local設定（109読込/52保存/8MainPTY、新10Rust。E45/コピー/強制解除・失敗/古い要求・物理save guardを検証。W10の全編集境界はファイル全体の残件）
- [x] Normal基本経路のW10編集前停止（x/Insert開始/u/Ctrl-R/g-。新14Engine+1View、13Main/Native PTY対・6画面対・4typeahead観測。1002ms待機、SIGINT中断/SIGQUIT再開、警告済み/reset・入力源・表示/cursorを検証。空履歴のu/Ctrl-R/g-を検証し、保存済みg-/g+のSIGINTは下の状態適用項目で検証し、u/redoの履歴情報footerは残件。他のNormal/Ex/read/filter等とファイルMVP全体は未完了）
- [x] Ex置換のW10保存前停止（通常/複数行/結合/確認付き、bar/global/mapping、既定reportと80×24のACK表示。新23Rust・60全状態・30Main/Native PTY対、元置換963/確認480/global969/Normal1288/mapping591、拡張UTF8置換2890/原byte3920を検証。print/可変report/長い出力/resizeとW10全体は未完了）
- [x] 通常readonly置換の可変report（新Rust2/通常72+中断72条件、Main/Native180対。短い通常置換の閾値・手入力/mapping/global/mapped-global・単複数形、global無報告時のW10/外側command/ACK、SIGINTで本文未適用の先頭行件数、通常/INT/QUIT・保存/元file/端末復元を検証。確認付き/改行置換/join/print/bar/他の生成入力の可変report、readonlyでない置換、global行数増減/shell read・長い出力/resizeとファイルMVP全体は未完了）
- [x] 保存済みNormal u/Ctrl-RのW10中断後の状態適用（新2Rust、回数/保存位置を変えたNative60全状態、実SIGINTの9u/9Ctrl-Rで2Main対。本文・履歴・mark・保存byteと継続cancelを検証。履歴情報footerとW10全体は未完了）
- [x] g-/g+とEx undo/数値履歴のW10状態適用（新9Rust、Normal132/Ex206全状態、4Main/Native実SIGINT対。移動先の解決、分岐/再読込の欠番とredo予約、最初のundoだけを中断後も適用する規則、bar/globalの継続cancelとcolon保持を検証。Ex cursorはACK後を比較。履歴情報footer/ACK描画、他編集境界とファイルMVP全体は未完了）
- [x] 保存回数指定のearlier/laterのW10状態適用（新4Rust・Native140全状態/警告回数/元file・既存数値/保存単位490・4Main/Native実SIGINT対。1f/0f/9f、欠番/再読込、bar/global、警告不要時のonce保持を検証。Main cursorはACK後。履歴情報footer/ACK描画、他W10とファイルMVP全体は未完了）
- [x] 時間指定のearlier/laterのW10状態適用（新4Rust・Native176全状態/警告回数/5履歴値/元file・既存時刻410・4Main/Native実SIGINT対。s/m/h/d、0秒、同時刻/欠番/再読込、bar/globalを検証。Nativeの警告前/後clockを注入し、採取の非変更もNative14対で独立検証。Main cursorはACK後。履歴情報footer/ACK描画、他W10とファイルMVP全体は未完了）
- [x] 履歴情報footerとW10後の基本ACK表示（80×24。Nativeのentry件数/header/相対秒・Root日時、Normal最新/Ex連続/global境界、背景保持とACK復帰を新18Rust・44Main/Native対で検証。:undo番号は248全状態/4履歴値/元fileで完全一致・原点・不在・分岐/再読込を検証し、既存の履歴/Normal/mapping/global/置換/readonly corpusも固定binaryで再検証。長いreadonly出力/ページング/resize・任意Ex出力混在、他W10とファイルMVP全体は未完了）
- [x] Normal編集のW10保存境界（範囲/行d・c、s/C/S、r、文字/行Put、J/gJ、gu/gU/g~/~。新33Rust・184全状態/警告回数/4履歴値/元file・72Main/Native実端末対・通常J84/大小文字108が成功。register/markの警告前記録、SIGINT後の空header/Put分岐/dot、SIGQUIT後のraw typeahead、Insert/W10 footerを検証。特殊「.」Put・ブロック全条件、他Ex/read/filter、長い出力/resize、W10全体とファイルMVPは未完了）
- [x] Ex行d/m/tのW10基本保存境界（新9Rust・148全状態/警告回数/4履歴値/元file・48Main/Native実端末対。解決済み範囲/register/print flags/後続を保持し、SIGINTのdelete停止・copy完了・move複写後停止、barのcolon保持、未報告本文/空headerの保存前後undo/redo、未描画背景・Ctrl-Lとp/l/#のACKを検証。警告から通常どおり再開する場合の先行出力と後続表示の背景も実端末で検証。割り込み後の一部の背景、長い出力/scroll・表示option全組合せ、他W10/read/filterとファイルMVP全体は未完了）
- [x] read/filterのW10基本保存境界（新6Rust・102全状態/警告回数/4履歴値/元file・24Main/Native実端末対。通常fileは中断停止、shell出力は中断後も適用しundoを一度だけ予約する。読込option/後続の所有、暗黙/明示名のalternate、filename診断のbar取消、非同期path解決後のcolon、global/既定短filterの報告/ACKを検証。診断を含むMain表示/ACK・SIGQUIT観測、tempfile準備失敗順序・長い出力/codec報告/可変report/resize、W10全体とファイルMVPは未完了）
- [x] readonly global file readの可変reportとACK後画面（新Ex1/96条件・元15条件/全phase・削除を含む正味15対。Coreの変更行通知をEngine/Viewへ接続し、Nativeのmessage後の上端再描画・未更新セル・近似下端位置を保持する。本文/保存/undoは維持し、Ctrl-L/resizeで表示状態を破棄する。新View4・元15実端末対で検証し、scripts/pty-global-read-report.pyをCIへ登録。後続操作/長い出力/resizeの全組合せとglobal read全体は未完了）
- [x] read後の後続操作と最下行のmessage保持（80×24。元8対/全キーを保ち、J/dd/連続移動/折返し/number/Ctrl-L後移動とnoroを加えた25Main/Native対の全phase・全24行・cursor・保存/元file/端末復元を一致させ、CIへ登録。readなし通常undo2対もCI登録した。旧View4を保った新8件で、変更下端の表示行対応・近似bottomと再スクロール・2回prepareの冪等性・セルと位置の別世代・実scroll時のfooter消去・80桁挿入を検証。通常履歴の本文は論理描画を維持する。任意の長い出力/ページング・幅/resizeの全組合せ・他の混在コマンドとファイルMVP全体は未完了）
- [x] 既定shortmessでの連続global file read報告（ro/noro×1/2/30回×report0/2/100の新Ex18条件・Main/Native18対。連続したfile報告を1行へ上書きし、noroでも正味件数>reportならfilenameと件数のACKを出す。全24行/cursor・ACK後/Ctrl-L/一度のundo後・保存/元file/端末復元を検証。一般のMore中断・任意幅/resize・混在出力/shortmess変更とglobal read全体は未完了）
- [x] 短いglobal read/printの協調ページング（80×24、新Ex2/16条件・View1・34Main/Native対。ro/noroで23/22回read後のMore、q/Ctrl-Cの残りglobal取消、SPACEの再開、print後のdelete保留、適用済み本文の保存と一度のundo、中断後の遠距離cursor/EOFの表示を検証。元24条件を保ちdelete4/undo6を追加しCIへ登録。実SIGINT/QUIT・幅/resize・長い行・その他混在とglobal read全体は未完了）
- [x] More待機中のOS SIGINTの所有と次の入力での中断（80×24、新Root2・28Main/Native対。More待機のsigaction経路で、信号直後のMore保持、次のpacket破棄/ESCでglobal/Ex continuation取消、重複SIGINT・q/SPACE/Enter/戻り/無効キー/複数byte、部分保存/undo、完了後のMoreとundolist・後続W10/read中断を検証。元handlerの復元は隔離processで確認。通常入力1byteと既存readonly/shell所有を保つ。他signal文脈/幅/resize/長い行/その他混在は未完了）
- [x] filename診断付きreadonly readのE53/E54表示と追加待機（新6Rust・36Main/Native実端末対。元messageを保持してcapture/noncapture・通常/very-magicのNative情報を所有し、診断/W10/filename報告とACK、globalの行数増減/Interrupted・一度のACK、stale buffer解除を検証。通常約2秒/QUIT約1秒/INT即時の待機境界を検証し、既存102/enew36/read87/global969・旧描画/filename/regex corpusを再確認。その他の診断/長い表示/codec報告/可変report/resize、tempfile準備失敗の警告順序とファイルMVP全体は未完了）
- [x] filterの入力準備失敗と資源所有（新18Rust、実input write-open EACCESの20全状態/警告回数/4履歴値/元file・8Main/Native対、一時dir作成EACCESの14全状態/元file・8Main対。全temporary Read/Replace/WriteはPrepareへ進み、Rootがdir確保→入力符号化/作成を行い、結果のinput_attemptedに従って操作mark、成功後だけW10/undoへ進む。私有dir/input/Commandを一度だけ消費し、重複/順序逆/古い要求・Ctrl-C/古い警告の取消を検証。E212/E482とE483の表示、globalの一度のACK、Writeの警告/undoなしを確認。<silent> mappingは14全状態/21Main対、準備中noroへ変えた空Readのundoも検証。他の入力write/符号化失敗・長いI/O取消、他W10とファイルMVP全体は未完了）
- [x] filter inputのwrite/sync/close失敗とread印の消費（新Ex1、元ENOSPC12を先頭にした64全状態/4履歴値/元file/子非起動/私有dir cleanup/実I/O順序、44Main全frame/cursor/一度のACK/保存/termios。write失敗後もsync/closeを完了し、後段のE512 > E667 > E514を優先して4行診断/E482を表示する。改行なしread後の失敗は印を消費して後続範囲保存へLFを戻し、tempdir失敗では保持することを実保存8対と単体で検証。長いI/O中の取消・他の符号化失敗/診断/codec/resize、ファイルMVP全体は未完了）
- [x] 短い置換filterの可変report（新Engine1/Ex1/View1、設定35条件、元縮小40を先頭に保った80Main/Native実端末対。global整数/既定2/負値fallback1、完了時の元範囲件数、readonly背景/ACK、tempfile/pipe、再描画で消える一時footerと保存/端末復元を検証。折返し・長い出力/resize、global集計/shell read/置換など他のreport経路とファイルMVP全体は未完了）
- [x] 匿名read準備用のenew/ene（新6Rust・36全状態/readonly local/global/4履歴値/元file。未保存拒否/force・引数と範囲拒否・空bufferの繰返しとnamed alternate保持・新規local readonly解除・代替へ戻る操作を検証。M4のbuffer/window管理全体は未完了）
- [x] 利用不能codec fallbackと任意名の要求所有（全単位723712・設定28032・名前757・missing48・保存1008・shell1520・128全状態・112MainPTY。Unicode/変換可否/名前/EOF/BOM/binary/bad・通常/強制保存・既存設計の保護を検証）
- [x] Named SJIS/MS932/Windows-31J（全単位197376・名前/option8640・符号化81952・保存2160・shell1080・64全状態・32実PTYでJIS Roman/JIS0208、vendor差、prefix名、one-way alias、undo/保護を検証）
- [x] 4既存codecのcanonical alias（101表記、read/edit2020・一時write3030・shell3636・236全状態・80実PTYで設定所有と保存byteを検証。SJIS/MS932/windows-31jと利用不能codec fallbackは別の残件）
- [x] 既存bomb有効bufferへのfile/shell/filter読込でBOMを本文へ保持し、++edit/editは再検出する（独立228条件、BOMのundo/redo12状態と追加16実PTYを含む236状態/80PTY）
- [x] 非binary DOS EOFの独立Ctrl-Z行（元144を先頭に保持した3168比較・144全状態・32実PTY、raw/BOM/logical-empty/Unix/Mac/binary/overlong controlsと元codec/改行/保存を検証）
- [x] shellの表現不可codec入力（Latin1の0xBF/原byte/UTF8未完・8192byte境界を実Ex960/境界864/元4marker/64全状態/64実PTYで検証。通常fileのstrict保護・CP932/EUC-JP失敗・pipeを維持）
- [x] binaryのfile/shell要求と空fenc（読込1152/保存576/shell192/空enc288/EOF144/失敗192+7/missing20/reload24/scoped84/構文50/shell起動失敗8/288全状態/48実PTY。++bin/++nobin、設定所有、一時write、BOM/明示ff、no-EOL記録を検証。関連tw/wm/et/mlとファイルMVP全体は別の残件）
- [x] `:read ++edit` の設定所有（全1280 decode/保存、undo後1280、388全状態、32失敗条件、24実PTY。無名buffer、元fileの名前/stat保持、tempfile/pipe、EOF/BOM、要求ID付き初期化/遅い応答を検証。通常モードの比較442対で空ファイル・BOMだけの読込後の変更状態とundoを再検証。追加codec/contextはファイル全体の残件）
- [x] 一時 `++bad=keep/drop/ASCII1byte`（Native16,750復号/保存・構文104・225全状態・36保存保護・36実PTY。CP932私用1880の復号/再符号化と既定codecコーパスも検証。追加codec/contextはファイル全体の残件）
- [x] 編集: `:d`, `:m`, `:t`, `:y`（`silent[!]` 付きの実行、警告抑制、後続コマンド、通常の削除・複製・移動後の範囲表示と確認後の再描画を実端末で検証）
- [x] 編集: `:s`（レジスタから原バイトで挿入した末尾のE488と、その後の置換履歴を検証済み。 変換済みCtrl-Vと区切りの扱いを元151件を含む199条件、実端末10件で検証。 閉区切り後のLF、置換欄内のNUL化、制御文字の区切りを累計237条件と実端末13件で検証。確認付き置換の件数、`p`・`#`・`l` の完了表示、Ctrl-Cと後続Ex、折り返した入力からの回答待ちを実端末で検証。`silent[!]` 付き置換の報告、確認待ち、中断、後続Exも実端末比較の対象に追加。`n` の行末を越える一致、元のカーソル行の表示、`:global` の件数報告は120状態と追加実端末13対で検証。固定Vim 8.2.3995で通常987、確認付き480、引用区切り465、原バイト区切り237、履歴126、件数112の状態と、確認答え・件数・画面・保存の実端末比較を再検証。[検証記録](ex-coverage.md#置換コマンドの再検証)）
- [x] 編集: `:g`, `:v` (2パス実行、一時行印の追従、全体で1回のundo。確認付き置換のTyped回答による行ごとの同期はNativeの例外。再帰/Normal/I/O待ち/割込を969全状態で検証し、126ptyと原byte小文字化128実保存も通過。 `silent[!]` の各行への継承、先行出力、診断時の継続と停止を追加の実端末45対で検証)
- [x] 編集: `:normal` (全体で1回のundo。範囲/回数付きInsert/マクロ/I/O待ち/割込を入力キューで処理し、1,288全状態と115ptyで検証。remap属性のマッピング接続はマッピング項目で検証。符号化された矢印・Backspace・修飾子・引用バイト、Shift/Ctrl左右、B/dBを、元の14対を含む32対で保存バイト・カーソル・挿入レジスターと照合。`silent[!]` 付きの初回変更警告と、undo後の再編集を実端末で検証)
- [x] 設定: `:set`, `:map` 系（固定Vim 8.2.3995の設定・マッピング16群で設計範囲を確認。設定出力138対、端末コードの定義84件・操作36件、マッピングの実端末56件を含む。比較と入力の証跡は[コマンド別監査](ex-coverage.md#設定とマッピング)。 `shortmess` の設定・省略フラグによる起動時読込・編集・読込・保存・追記の報告を実端末17対で検証。対話的なファイル報告の表示幅と確認は `t`・`T` の追加12対で検証。 `s` の検索警告と `q` の記録表示を9対、ファイル報告に続く検索の警告抑止を2対で検証。 `F` による起動時と `:edit` の成功報告の抑止、明示読込・保存・診断の継続を13対、起動設定での遅延読込の確認画面を追加5対で検証。 `S` を外したときの検索件数と `W`、99件を超える場合、オフセット、ルーラーと狭い画面を実端末17対で検証。入力が右端に達する対話検索の確認画面を幅24・40列の11対で検証。検索失敗の診断、`n`・`N` とEnter確認を幅24・31・40・80列の追加12対で検証。折り返した検索モーションで `c` が挿入モードへ直接入り、先頭の空白を保存する経路を追加8対で検証。折り返した検索モーションでの削除件数と確認後の部分描画を幅12・24・40列で追加9対検証。通常・Visual・検索モーションのヤンク件数と `report`、`T`、レジスター、マッピングの違いを追加22対で検証。Exのヤンク件数、範囲・末尾件数、`:set`・`:print` とつないだ出力順を追加22対で検証。変更後の部分描画と先行出力を引き継ぐ残る組み合わせは引き続き対象とする。 `numberwidth` のLocal/Global設定・継承・範囲診断・本文とExの番号欄を固定Vimと照合。 `showmode` の切り替えと無効時のフッター、マクロ記録、警告を実端末19対で検証。 `ruler` の既定形式と予約列に達する印字・設定照会を実端末30対で照合。登録済み設定の変更値一覧、全項目一覧、`!` の1列表示と範囲別一覧を検証済み。固定xterm-256colorの `:set termcap` は出力コード・有効な入力キーの全ページを比較済み。見出し・制御文字の色と色数設定、メッセージの折り返し、前後のページ移動、1画面行と複数画面行の入力に対する初回表示と先頭ページの再表示、端末幅を変更して戻ったときの既出行の折り返しを検証済み。`map` 系の `silent[!]` と短い照会の上書きを216状態・追加実端末25対で検証。設定名と演算子の間の空白・タブ、端末コード、診断バイトと展開後の続行は設定117件・端末コード1,140件で検証。入力termcode名の元2バイトでの設定・照会、空白を挟んだ演算子、続行、リセット失敗後の保持を追加検証。入力端末コードの代入・復元後の全画面再描画で確定済みコマンド行を消し、単行の照会を出力してから消す。複数行の確認待ちとともに追加の実端末比較で検証。未登録入力端末コードの復元は、対話時のE436・E522・Enter待ち、source時のE522、silent!、既存値の保持、bar後の実行停止を検証。E436の名前は2バイトに限る。実行失敗後のEnter待ちから `:` で進むExでは、先行表示に後続のエラー・照会・printを追加し、出力なしの成功と取消後の再描画を実端末で検証。同じEnter待ちから `/`・`?` で検索を始める経路は、成功時の再確認、未一致・構文エラー、取消、incsearchの再描画を実端末で検証。過長表現のNUL後はtypeaheadを保留して1キーを直接読み、元の設定名の物理入力12対と直接読取25対が一致。直接読取側の特殊バイト、過長NULとwildcharm、Unicode範囲外の文字も比較。E436後の同期Ex成功時の再描画待ち、通常キーの保留、Ctrl-C中断、後続照会のEnter待ちを固定Vimと実端末で検証。負のshiftwidthの診断、グローバル値の継承、ローカル補正、一括リセットは設定診断127件とスコープ58件で検証。map系のbarと実LF、cpoptionsのb/B・Ctrl-V、mapclearのコメントを新旧248状態と実端末で検証）
- [x] `fileencoding`/`fenc`・`fileformat`/`ff`の宣言済みgetter/setter（global/local/default/canonical/空値、本文履歴を進めない変更済み判定、保存snapshotとread++edit/undo、原byte名を新442/実Main4・元757/284/1280/388/16/Main11で検証。nomodifiedは下項で受入済み。nomodifiableは下項で受入済み。set/map親は別の残件。fencsは次項）
- [x] `fileencodings`/`fencs`の候補列と読込要求（global値の表記/順序/重複とlist演算、候補ごとのcanonical化、空リストのbuffer/global継承と空要素のInternal選択、BOM/未知codec/不正byte/末尾partial、file/tempfile/filterと発行済み要求の所有を検証。先頭`./`の同file reload、BOM-only/dropで0行になるreadのeol、実追記/通常保存拒否/force/端末復元も回帰化。標準10command/2446Rustと新1550/Main5・旧設定442/Main4/read-edit1280/force16/Main11の計3308条件/対がRootで成功。set/map/file MVP/M3親は未完了（ffsは別項で受入））
- [x] `fileformats`/`ffs`の候補列と読込要求（global値の表記/順序/重複・末尾カンマとlist演算、空リストのbuffer/global ff継承、新規bufferの先頭候補、binaryの物理形式とmetadataの分離、明示++ff優先、初期変換範囲とBOM候補後の引継ぎ/変換失敗後の再試行を実装。新Engine6/Ex3/Root4を含む標準10command/2464Rustと、新Main8/5642/eol108・元fencMain5/fenc1550/fileformat84/EOF6/read-edit1280/Main9の全9群8692条件がRootで成功。追加list演算25対も隔離受入sourceで一致し、Root全source/runtime/helperの監査・保存を完了。nomodifiedは下項で受入済み。nomodifiableは下項で受入済み。set/map/file MVP/M3親は未完了）
- [x] `endofline`/`eol`の設定と保存メタデータ（local/global/alias/toggle/reset、新規true・読込採用、本文履歴を進めない変更済み判定、保存snapshotと待機中の設定保持を実装。新Engine4/Ex1を含む2451Rust・標準10commandが成功。Native108/Main6と元fenc1550/read-edit1280/EOF6/Main9/fencMain5の計2964条件がRootで全一致し、source/runtime/helperの監査と全保存を完了。末尾保持という設計とNative nofixeol対照を維持。set/map/file MVP/M3親は未完了（ffsは別項で受入））
- [x] `modified`/`mod`の明示設定と動的照会（local/global/alias/toggle/default/<、本文版・undo/save番号不変、undo/redoのflag、形式の解除基準、要求後の明示指定を保存応答で保持、回復情報/保存guardとflagの分離、all resetの基準保持を実装。新Core10/Engine12/Ex3を含む標準10command/2489Rust、新392状態/実PTY7対と既存全15群が成功。source1281/runtime40/helper2の不変監査・保存・再読込を完了。modifiable/maは下項で受入済み。set/map/file MVP/M3親は未完了）
- [x] `modifiable`/`ma`の設定と編集制御（スコープ、通常の編集と読込の拒否、許可される履歴移動、公開API、拒否時の診断とレジスタ・操作マークを検証。標準10検査・2524 Rustテスト、固定Vimとの差分28群が成功。恒久比較はma825条件、undo番地134条件、実PTY12対。）
- [x] `expandtab`/`et`の通常Tab・引用Tab・数値引用・繰り返しとbinary連動（固定Vimとの177設定・編集状態、追加51設定状態、実PTY5対、標準10検査・2533 Rustテスト。可変tabstopと特殊キー表記は別の対応範囲。）
- [x] pasteによる既存の挿入設定の退避と復元（expandtab、textwidth、wrapmargin、新規バッファ、挿入とコマンド行のマッピング抑制、W10の表示を検証。新11対と既存167対、Rust 2586件を含む統合10検査が成功。未実装の編集オプションとの連動は残件。）
- [x] pastetoggle/ptの特殊キー値と切替（保存・照会34条件と設定演算子、前方一致待機、マッピング優先、<SID>とE81の継続を検証。新実端末20対と既存89対、起動設定11件、Rust 2590件を含む統合10検査が成功。）
- [x] Insertの特殊キー引用（通常の物理キーは元の端末バイト、マッピングからの特殊キーは名前を挿入。CSI uとmodifyOtherKeysの既読入力をCtrl-Vで復号し、Ctrl-Shift-Vでは保持する。繰り返し、挿入レジスタ、undo、折り返しも検証。名前22状態、組み合わせ72状態、物理・拡張入力の実PTY32対、コマンドライン引用の既存32対、Rust 2550テストが成功。拡張入力の全受信境界は継続検証。）
- [x] `textwidth`/`tw`・`wrapmargin`/`wm`の通常挿入時の折り返しとbinary連動（幅優先順位、行番号、既定コメント継続、元byte、マーク、undo/redo、負の値、ローカル・グローバル・退避値継承を検証。固定Vimの690状態、実PTY8対、Rust 2540テスト。構成可能なコメント・書式設定との組み合わせは別の残件。）
- [x] `modeline`/`ml`・`modelines`/`mls`のファイル読込とbinary連動（先頭と末尾の検索、版条件、原byte、局所設定、設定エラーと継続、起動ファイルの遅延読込。Vim 288状態と文字コード初期値を揃えた56状態、実PTY11対、Rust 2547テストを検証。設定の許可リスト更新後の320状態、設定名67件と起動・再読込の端末6対を照合した。バッファ・ウィンドウ切替時の適用はM4に残す。）
- [x] 宣言済みoptionの`<`による現在Global値への復元（set/setlocal/setglobalの更新先、Bool no/invと他型の拒否、後続文字E488・値保持を新Ex3/通常Native72の8組Local/Global値・照会/診断byteで検証。元42+追加6のMain48と旧86/補足2の136PTY、2044Rust/標準8gate、旧7340を含む7412比較、audit9595/source/8runtimeが成功。元Ex-mode72の24追加LF差は別観測として保持。未宣言option・複数buffer/window管理・一般silent!/global/resize混在とset/map親は未完了）
- [x] set失敗前の照会・診断所有（元14を先頭に保つ63条件で観測6設定値/照会/全診断byteが一致。問題引数と区切りwhite、同set/bar/環境展開の停止と改行投影を新Ex5で検証。元37+追加5のMain42、bar後続2、旧86を含む130PTYの全field/独立保存/TTYが一致。2041Rust/標準8gate、旧7277を含む7340比較、audit9491/source/8runtimeが成功。silent!実行と通常/try実行のbar停止差は別観測で保持。一般silent!/global混在・長い診断/属性色/resizeとset/map親は未完了）
- [x] 文字列option照会のbyte・表示投影と継続所有（元18を保つ5523の設定値byte/成否/照会全文、元25+追加7のMain32、実SHELL元byteのRaw9が一致。C0/DEL/C1・Mac CR・非表示Unicode/composing・不正/overlong/範囲外UTF8を検証し、MessageLineでbyte/UTF8投影/表示を所有。環境展開・More後30行・同一投影の別エラーも回帰化。新Rust8を含む2034件/標準8gate・旧1646比較/旧77PTYを合わせ7169比較/118PTY・audit30305/8runtimeが成功。任意長/ambiwidth/resize/他TERM・属性色・全raw入力decode・他Ex混在とset/map親は未完了）
- [x] 展開対象option照会のHOME短縮（元10の7差を修正し、実HOME/symlink/末尾slash/相対/空/未設定/不存在/root・space/comma/tab境界の108値byte/成否/全文が一致。Rootの実HOME metadataでExのI/Oを避け、stored値と非展開optionを保持。元32+追加5のMain37と新Ex2、最新2036Rust/標準8gate・旧7169比較を含む7277比較/123PTY・audit8736/8runtimeが成功。HOME先頭~や実行中の環境変更・任意長/他TERMとset親は未完了）
- [x] bar連続set照会の出力所有（原6反例を保つ追加9と元16の計25Main条件が一致。照会の累積/同じ行の更新、More取消とG後の全30行・後続設定を新Ex2、初回/継続の行変換共有を新Engine1で検証。2026Rust/標準8gate、旧90/typed322/shell70/scoped42/termcode1122の1646状態・102PTY・audit3155/8runtime成功。他Ex混在・任意制御文字/Unicode/resize/silent/global/I/O交差・set/map親は未完了）
- [x] set照会の複数行・幅境界と確認中の背景保持（元7を保つMain16の全phase/cursor/保存/TTYが一致。79/80/81桁・全角境界・C1・nomore、同一set更新保持/bar取消と完了再開、number変更前の可視body保持を新Ex3/View1で検証。2023Rust/標準8gate、旧90/typed322/scoped42/termcode1122とMain15/range21/resize26/read15、audit3080/8runtime成功。連続bar照会集約・任意Unicode/resize/silent/global/I/O混在・set全体は未完了）
- [x] mapping照会の欄幅・所属/定義順・ページングとC1表示（元88差を保つ90全文字列、元4/80桁/C1反例を保つMain15、bar取消/再開・nomore・79/80/81桁・raw/翻訳済みC1が一致。新Rust7を含む2019件/標準8gate、旧Select36/mapping591/termcode1122・PTY47/range21/resize26、audit3565/8runtimeが成功。任意のUnicode長出力/resize・silent/global/I/O混在・属性色、set/map全体は未完了）
- [x] Select所属データのsmap/snoremap/sunmap/smapclear（最小省略smap/snor/sunm/smapc、Visual所属を保持する設定/削除/clear、buffer/global優先・unique/force・remap/scriptを新36 Nativeデータ状態と新Rust3で検証。旧mapping591全状態/元byte・PTY47保存/復元、2012Rust/標準8gate・audit1960が成功。Select編集UIは設計どおり追加せず、map照会表示・set/map全体は未完了）
- [x] More/末尾ACKの矢印・Pageキー（pending/完了のUp/Down/PageUp/PageDown新8条件の全画面差を修正。Core先行red2から2009Rust/標準8gate、readonly長nomore read5を追加し元15を保った20、旧resize26/range21/global print3/read paging34の計112実端末条件・audit1886が成功。任意のreadonly混在/全resize・外部scrollbackと:set/:!全体は未完了）
- [x] more/nomoreのglobal設定と出力・ACK（新Rust5を含む2007件/標準8gate、新ACK18とnomore出力15の全phase/保存/TTY、旧ACK16/read15/global print3/range21/resize26、typed322/scoped42/global969が成功。&viはfalse、&/&vimはtrue。通常操作の前に既存ContinueInput境界でviewportを準備する。長いreadonly混在・全resize・外部scrollback・compatible全体と:set/:!全体は未完了）
- [x] 完成termcode候補と短いraw mappingの再比較（長い不一致prefixとの比較をCore先行redから修正。1960Rust/全8gate、short/長短prefix/local/global/nowait/Unicodeの新10実Main対と旧raw7/文字12/幅4、mapping591が成功。部分到着時のraw優先・Pending候補と生成termcodeは未完了）
- [x] 生成文字modifierの挿入幅と非再マップ右辺（Control/Altの残prefix幅、固定3995のstar表記、Shift-Spaceのword/WORD、Insert Ctrl-LのFFを4先行redから修正。1959Rust/全8gate、新872＋旧591/raw336/特殊2628の4427状態、新幅4・旧境界12・Main raw7/文字12が成功。部分raw到着と生成termcode、set/map全体は未完了）
- [x] 固定xtermのtermcode初期値照会とreset（Rootから初期67/reset188の別所有表をStartup前に注入。明示空値で初期値を無効化し、&/&vi/&vimで復元、未知E522は値を保持。新Engine2/Ex3/Root1、1922Rust/全8gate、実PTY1302と元1122/625/322、Main5対の全grid/cursor/起動設定reset/物理Up/保存/全TTY復元が成功。modifier表示75変換とalias15表記も補完。他TERM・動的term変更・追加キー表記とset全体は未完了）
- [x] 設定済み入力termcodeの照会（bare/?と通常optionとの順序、canonical名/17 byte欄・制御/不可視文字・空/未設定E846、C-Space/Char-0の拒否とC-@/Nulの受理。先行Ex2 redから1916Rust/全8gate、1122照会/成否/byte状態、元設定625と通常option322、Main/Native3対の全frame/cursor/編集保存/全TTY復元が成功。TERM既定値の照会・resetとset全体は未完了）
- [x] 外部: `:!` (`Effect::RunShell`, `Event::ShellDone`)（shell literal引数の原byteを:!/filter/read/writeの既存要求へ接続。名前修飾子で既知ユーザーと未解決表記の保持、dashとzshのシェル展開、:writeでの単独:p、:Sのfish・csh系・pwsh向け引用を検証済み。実LFの引用・後続Ex・子プロセス完了後の続行は固定Vimとの54条件と実端末2件で検証。E436の後の `:silent[!] !` では外部コマンド終了直後の空画面、再描画待ち、Ctrl-C、保留キーを実端末で検証。通常の `:!` のEnter確認、先読みしたキーと子の端末入力の分離、画面を切り替える `t_te`・`t_ti` の空値・独自値・リセットも比較。子の実行中とEnter待ち中の端末寸法変更、`t_cl` の空値と独自値、終了診断の後の画面消去と画面開始コードが空の場合の最下行表示を実端末17対で検証。`<cword>`・`<cWORD>`・`<cexpr>` の識別子、空白、メンバー参照・添字、合成文字、原バイト、接尾辞と引用を固定Vimとの663対で検証。`<cfile>` の元バイト・URL・末尾の句読点・`isfname` の除外と診断を含め、カーソル参照4種類の986対が固定Vimと一致。番地付きフィルタの `cpoptions` の `R` と `:keepmarks` は、一時ファイルとパイプ、出力行数の変化、名前展開、コマンドの入れ子と継続、undoと履歴の再適用を恒久の39対で検証 統合の外部コマンド29群を固定Vim 8.2.3995で照合。空シェルと自動保存の観測は完了を同じ制限内で待ち、通常・遅延の各入力で全画面、保存、端末復元を検証。[比較の内訳](ex-coverage.md)）
- [x] 外部shellの長出力ACK（元短18を保った短/seq60行36条件でmore/nomore×typed/map/noremap×b/k/Upの全frame・独立保存/TTYが一致。旧ACK16/shell17とargv17・参照4保存対照、2009Rust/標準8gate・audit2173が成功。子出力の行数を内部履歴へ捕捉する仕様はNativeで支持されず追加不要と訂正。任意の外部コマンド/入力源/terminal全体と:!親項目は未完了）
- [x] undo: `:earlier`, `:later`, `:undolist`（数値/保存単位490・時刻410・一覧191の全状態/元file、3timezoneの時刻書式33、54実保存・42入力208全画面で再検証）
- [x] パーサのみ: `:b`, `:sp`, `:vs`, `:tabnew`（コマンド表の最小省略形と正式名を既存17 parser test/1401全Rustで検証。実体はM4）

### マッピング

- [x] `rv-engine`: モード別のtrieによる解決（global/localの5モードと属性の基本実行を576全状態・47ptyで検証。照会/特殊キー/silent再描画等と`:map`系全体は設定コマンド行で継続）
- [x] `rv-engine`: 前方一致のみの場合に `timeoutlen` のタイマーを `Effect` で要求（最長一致/古いTimerId/終端/割込/notimeoutを単体と18ptyで検証）
- [x] `rv-engine`: `noremap` 系を再展開しない(`remap: false`)（モード別の定義と`:normal!`/マクロの境界を350全状態で検証）

### 正規表現

- [x] `rv-regex`: `\v`, `\m`, `\M`, `\V` を解釈して同じASTへ変換
- [x] `rv-regex`: 内容に応じたエンジン選択(`regex-cursor` / `fancy-regex`)
- [x] `rv-regex`: `fancy-regex` を行単位で実行し、バックトラック上限で打ち切る
- [x] `\{-}`
- [x] `\c`, `\C` (`ignorecase`, `smartcase` より優先。固定Unicode fold/大文字判定、ASCII組み込みクラス、literal高速経路のbyte終端も比較)
- [x] `\zs`, `\ze`
- [x] `\<`, `\>`（CompileOptionsの`iskeyword`文字表と前後の文字種・結合文字を評価。変更した単一行は前後アサーション、改行消費はロープNFA。ローカル設定の所有/UIはM4）
- [x] `\%V` (先頭と末尾のみ、中間はエラー)
- [x] 変換できない構文は近似せずエラーにする（固定Nativeの認識分岐を監査、380件の明示拒否。[対応表](regex-coverage.md)）

### 検索と置換

- [x] `/`, `?`, `n`, `N` を同期で実行（数値引用の確定表示・カーソル・元バイトの保存を固定Vimと実端末13対で検証）
- [x] `hlsearch`, `incsearch` の全文走査をワーカーで実行（固定Vimの行末/byte途中プレビュー、確定/取消と表示位置の復元も検証）
- [x] `rv-view`: 検索一致のスタイル
- [x] 置換文字列 `&`, `\1`〜`\9`, `\r`, `~`（全捕捉を各6条件含む126状態と保存byte、異常な一致終端の境界保証12条件を検証。[既知の差異](known-differences.md)）
- [x] literal CRと引用/捕捉CRの区別（bufferのordinary CRだけを行分割し、履歴source/引用CR/捕捉CR/filename string modeは保持。先行Ex unit＋対照/undo/redo、元60履歴と各capture6件を保った新126全状態・保存6、旧963/確認480/filename179/PTY145/Main2で検証。1912Rust/全8gate成功。単一行の異常終端は上項で検証）
- [x] `\=` を未対応としてエラーにする（本文/式を実行しない先行単体で検証）

### オプションと設定ファイル

- [x] `rv-engine`: `OptionDef` の宣言的な表 (`Global`, `Buffer`, `Window`)、`rv-ex` から参照（number Window/shiftwidth BufferとGlobal群。所有者別の値・新規用既定値・初回/再読込を42全状態と単体で検証）
- [x] `rv-ex`: `:set` の構文 `nu`, `nonu`, `nu!`, `sw=4`, `sw+=2`（既存共通Bool/Int処理。負swの8復元、行番号の14全本文画面/4実端末保存も検証）
- [x] `ambiwidth` オプション（single/doubleの型付きGlobal設定。固定Native179区間、移動/Visual/矩形貼付/本文/コマンド行/ページャー/長行Index/確認scroll。128全状態・追加8矩形補完・12全本文画面・2実端末保存で検証）
- [x] `~/.config/rust-vim/init.vim` をExサブセットとして行ごとに実行（非同期I/O/normal/確認応答の完了待ちと起動ファイル順序を14単体・11実ptyで検証）
- [x] 起動確認の初期端末・canonical回答/診断ACKの所有（全画面開始前に既存Load worker/生成入力へ接続。Native比較24条件で質問/Enter前/ACK前後/保存byte/終了/復元、Unicode書記素と中央省略を検証。初期empty bufferのFIFO open取消/遅着無視は隔離2＋Native PTY1で確認。1904Rust/全8gate成功。resize/EOF/他Effect/部分読込/既読込buffer/worker自体の停止等は未完了）
- [x] 起動読込報告と確認質問の表示合成（既存View本文layoutを重ね、番号欄/Tab/空白とNative初期blank cache・移動cost7を共有。元24＋新12の36 Native比較、旧runtimeの3差とcost境界の独立対照を保存。1904Rust/全8gate成功。制御文字/長い本文の全組合せ・resize/EOF等は未完了）
- [x] 起動確認後の端末サイズ再取得（待機中は切取られた表示を保持し、回答後の通常画面を新寸法で初期化。empty/edit後×縮小/拡大/縮小→拡大/元サイズの8 Native比較で各resize直後/Enter前/ACK前後/保存/復元を検証。1904Rust/全8gate成功。後続質問・ACK/割込みとの交差・EOF等は未検証）
- [x] 起動確認の一時的canonical VEOFと改行なし応答（空read上限100、record単位の受諾/skipとraw ACK。Existing/New報告・同期missing完了の所有を16 Native比較で確認し、隔離2で永続readの有限終了と成功/エラー/panic後のTTY復元を検証。1906Rust/全8gate、既存36/resize8/FIFO1と前golden不変。永続EOFのNative診断/回復、余剰byte・単独非Enter ACK・後続Source/resize/signal等は未完了）
- [x] EOF受諾後の単独キーACKと通常入力への引継ぎ（完成InputStateを所有し、未完UTF8・x/Space/Esc/:/k/Ctrl-Cとburst/Ctrl-Dの11 Native比較。Normal Ctrl-Dのcount継続/末尾/折返し・番号/Tab/Unicode/制御文字8比較、Engine2/View1回帰。1909Rust/全8gate、最終87 Native対と設定11保存/復元成功。SIGINT側ACK・後続Source/余剰canonical byte・resize/search等の全交差と全goalは未完了）
- [x] 確認回答recordの残byteと後続設定の継続（元8を前置した新15 Native比較で余剰x/改行/分割UTF8、同record/別recordの次回答、後続normal/read報告、missingとquitを検証。Viewの論理cacheと実frame、途中report scroll、通常Readと確認Newの区別を保持。1910Rust/全8gate、gate後Native87＋設定11と前16/36/8/11 golden不変。signal/resize/他Effect・複数Load/部分読込と設定全体は未完了）
- [x] 複数起動確認のEOF/resize/SIGINT（元12＋単独x/command ACK4の16 Native比較で質問前の縮小/拡大と2回目のSIGINTを検証。実frame左上/論理cache下端、NonText空白属性、物理消去開始位置、echo/file prefix保持、raw診断ACKと明示CR/LFを共有。View回帰1/1911Rust/全8gate、最終Native103＋設定11と旧5群/元12 Native不変。ACK待機中resize・長い名前/本文・複数Load/codec/警告の全交差、初期I/O割込みと設定全体は未完了）
- [x] エラーを行番号付きで報告して続行（設定パス/行番号と多ページ診断を保持。不正UTF-8/読込エラーも実ptyで検証）
- [x] `if`〜`endif` と `function`〜`endfunction` をブロックごと読み飛ばして報告（reader11単体と起動時の実ptyで検証）

### テスト

- [x] Exコマンドの差分コーパス（[コマンド別監査](ex-coverage.md#m3対象19コマンドの統合比較)。Vim 8.2.3995とM3対象19コマンドを17群で比較。各5件以上の下限と全体100件以上の検証結果を再確認し、保存55状態・実端末119条件と追加の文字コード・継続コマンド試験も通過した。）
- [x] MVP Ex19コマンドの基本コーパス下限（各5件以上を[コマンド別監査](ex-coverage.md)へ対応付け、合計100件以上は重複なし170fixtureで確認。undolist191/set42状態と322値袋/外部argv17と実PTY17、置換963・file/line514の再検証が成功。map系32形各5、q/wqと前段3338のsource/runtime同一も直接照合。全MVP/既存診断コーパス/最新全CIの完了とは区別する）
- [x] 正規表現の差分コーパス（対応表・4 magic・参照/アサーションの正常解析120件、各構文5件以上/合計100件以上を自動検査。全33,391件を比較）
- [ ] `cargo-fuzz`: 正規表現とExのパーサを夜間実行（固定 `920f13e` のローカル検証は各1,801秒。Ex 18,680,013回、正規表現2,087,417回、クラッシュと失敗artifactは0。夜間CI実行は[人の確認待ち](human-verification.md#m3-夜間パーサファジング)）

### 通過条件

- [x] MVPのExコマンドが差分一致する（`:b`, `:sp`, `:vs`, `:tabnew` の実体を除く。固定Vim 8.2.3995との対象19コマンド17群、保存修正後の実端末119条件と追加試験、Rust 2,863件が成功。[コマンド別監査](ex-coverage.md#m3対象19コマンドの統合比較)）
- [x] パーサのファジングでクラッシュがない（固定 `0f98e37` の隔離環境でASan付きのExと正規表現を各1,801秒実行。クラッシュ、失敗artifact、初期入力の欠落・変更は0。ソースとロックファイルも一致した。）
- [x] 検索と置換を含めて日常の編集に使える（正逆検索・n/Nからの編集、Unicode捕捉、範囲置換とundo/redo、確認回答、検索不一致後の再実行、複数行と検索番地を実端末9対で検証。画面・カーソル・独立保存バイト・端末復元が一致）

## M4 ウィンドウ

### ウィンドウとバッファ

- [x] `rv-engine`: タブごとの `Layout` (N分木)（通常起動の単一葉と、横・縦の入れ子、子順序と重みを2試験で検証。全Rust 2,865件が成功。）
- [x] `rv-engine`: 分割(`:sp`, `:vs`)（重み付き矩形18条件、ファイル・入れ子・終了のRust試験、実端末の4条件、単一ウィンドウの終了300状態、全Rust 2,881件を検証。）
- [x] `rv-engine`: タブ(`:tabnew`)（Rust 7試験、固定Vimとの実端末5条件、全Rust 2,888件が成功。）
- [x] `rv-engine`: 複数バッファ(`:b`)（切り替え13試験・補完4試験、固定Vimとの実端末11条件、全Rust 2,905件が成功。）
- [x] `rv-engine`: `Window` のジャンプリスト、ローカルオプション（新規11試験、固定Vimとのジャンプ4条件とタブ・バッファの端末回帰、全Rust 2,916件が成功。）
- [x] 同じバッファの複数ウィンドウで、カーソルは独立し、マークは共有する

### クラッシュ復旧

- [x] `ChangeNotice` を `Effect::AppendJournal` で追記専用のジャーナルへ書き出す
- [x] 起動時に残ったジャーナルから復元を提案する

### 描画と端末

- [x] `rv-view`: カーソル行のスタイルと、構文、カーソル行、検索、Visual選択の順の合成
- [x] `rv-view`: 異常時の全描画コマンド
- [x] `rv-tui`: Synchronized output
- [x] `rv-tui`: Bracketed paste と `Event::Paste`
- [x] `rv-tui`: Kitty keyboard protocol
- [x] `rv-tui`: Focus reporting と `Event::FocusGained`
- [x] 外部変更をフォーカス復帰時に照合する(`Effect::StatFile`, `Event::FileStat`)

### テスト

- [x] `insta`: `Frame` のスナップショット（文字幅、スタイル、分割・タブ、コマンド行の4試験）
- [x] `vt100`: 差分のエスケープ列と全描画の画面が一致する（全角文字の上書きを含む12試験）
- [ ] 主要端末で文字幅を手動確認する（[人の確認待ち](human-verification.md#m4-端末文字幅)）

### 通過条件

- [x] `:b`, `:sp`, `:vs`, `:tabnew` が差分一致する（固定Vim 8.2.3995との実端末21条件で一致）
- [x] 描画テストを通過する（フレーム4件、端末差分12件と固定Vimの画面比較）
- [x] 入力から描画までの遅延が100 MBのファイルでp99 16 ms未満（入力6条件の最大p99 2.405 ms）

## M5 拡張

### 構文ハイライト

- [x] `rv-syntax`: tree-sitterのインクリメンタル解析をワーカーで実行
- [x] `Transaction` のバイト範囲を構文木の編集情報へ変換（UTF-8と複数行の順次編集を検証）
- [x] `Effect::ParseSyntax` と `Event::SyntaxReady`
- [x] ビューポートの範囲だけをハイライトへ変換し、古い `version` を捨てる
- [x] 文法がない言語はハイライトなしで表示する
- [x] `rv-view`: 構文のスタイル

### LSP

- [x] `rv-lsp`: 入出力を持たない状態機械
- [x] `rv-core`: 中立な型 `Highlights`, `LspMessage`, `LspRequest`
- [x] `rv-lsp`: `lsp-types` との変換
- [x] `rust-vim`: サーバプロセスとの通信
- [x] 初期化でUTF-8を優先して交渉し、合意できなければUTF-16へ変換する
- [x] 要求時の `version` を記録し、古い応答を捨てる

### Luaプラグイン

- [x] `rv-script`: `mlua` の組み込み
- [x] `rv-engine`: `ScriptHook` traitの定義と、実行ファイルからの注入
- [x] メインスレッドで同期実行し、変更は `Transaction` を通す
- [x] 無限ループを命令フックで検出して打ち切る
- [x] フック地点 `BufRead`, `BufWrite`, `ModeChanged`, `TextChanged`

### 通過条件

- [x] 拡張を無効にしてもビルドできる（新規クローン `0de10b5` で有効・無効の両ビルドが成功）
- [x] 拡張を有効にしても遅延目標を満たす（同クローンの全featureで入力は最大p99 1.639 ms）

## リリース前の確認

設計書の成功基準です。

- [x] 差分テストのコーパスで100%一致する（[既知の差異](known-differences.md)を除く）。`a88eaf5` の新規クローンで全CIが成功し、手書き編集4,118件と固定シードの生成編集10,000件が一致した。
- [x] 入力から描画までの遅延が100 MBのファイルでp99 16 ms未満（入力6条件の最大p99 2.484 ms）
- [x] 設定なしの起動時間が30 ms未満（100回の最大4.023 ms）
- [x] 100 MBのファイルを1秒未満で開ける（3条件の最大524.295 ms）
- [x] 書き込み中の強制終了で元ファイルが壊れない（通常保存、直接書き込み、追記と復元の障害注入が成功）

決定済みの既定値は `docs/design.md` を参照。Linuxのみ検証、Lua 5.4 vendored、基準Vim 8.2。
