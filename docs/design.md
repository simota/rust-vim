# Rust製Vim 設計書

Nov 5, 2026 · @shingo imota

## 概要

`rust-vim` は、Vimの編集操作をRustで再実装する端末エディタです。設計の核は、I/Oを持たない同期の編集エンジンです。これによりキー入力の結果をVim本体と機械的に比較でき、互換性を検証可能な性質として扱えます。

要件の指定がなかったため、次の前提を置きました。いずれも変更可能です。

- 位置づけ: Neovim代替ではなく、Vimの操作体系を持つ個人利用の端末エディタ
- 対象OS: Linuxのみを検証。macOSとWindowsは1.0の検証対象外
- 実行ファイル名: `rust-vim`。`rvim` はVimの制限モードの起動名と衝突するため使わない

### ゴール

- Normal / Insert / Visual / Ex の日常操作がVimと同じ結果になる
- マルチバイト、特に日本語の編集と表示が正しく動く
- 大きなファイルでも入力遅延が目立たない
- 保存とクラッシュ復旧でデータを失わない

### 非ゴール

- Vim scriptの実行と既存Vimプラグインの互換
- GUI、`:terminal`、Vi互換モード(`compatible`)
- メモリに載らないサイズのファイルの編集

### 成功基準

数値は設計時点の目標で、計測値ではありません。

| 指標 | 目標 | 検証方法 |
| --- | --- | --- |
| Vimとの結果一致 | 差分テストのコーパスで100%(既知の差異リストを除く) | CIの差分テスト |
| 入力から描画までの遅延 | 100 MBのファイルでp99 16 ms未満 | ベンチマーク |
| 起動時間 | 設定なしで30 ms未満 | ベンチマーク |
| 100 MBのファイルを開く時間 | 1秒未満 | ベンチマーク |
| データ保全 | 書き込み中のプロセス強制終了で元ファイルが壊れない | 障害注入テスト |

## 全体アーキテクチャ

編集状態はメインスレッドの `Editor` が単独で所有し、外界とは `Event` と `Effect` だけでやり取りします。`Arc<Mutex<_>>` で状態を共有しないため、同じ入力列から常に同じ結果が得られます。

&#91;embedded content: crateの依存関係。rust-vim はすべてのcrateに依存し、ここでは各列の入口だけを示す\]

編集状態を持つのは強調した `rv-engine` です。端末は上の層、テキストの実体は下の層に閉じます。

```rust
impl Editor {
    /// 同期・I/Oなし。ファイルや端末には触れず、必要な処理を Effect として返す
    pub fn handle(&mut self, event: Event) -> Vec<Effect>;
}

/// rv-view の関数。現在の状態から描画内容を作る。端末には依存しない
pub fn render(editor: &Editor, frame: &mut Frame);

pub enum Event {
    Key(Key),
    TerminalInput { raw: Vec<Key>, key: Key },
    TerminalFragment { id: u64, raw: Vec<Key>, candidate: TerminalCandidate },
    ReparseTerminalInput { id: u64, pieces: Vec<TerminalInputPiece> },
    ContinueInput,
    Resize { cols: u16, rows: u16 },
    Paste(String),
    FileLoaded { request: RequestId, result: Result<Loaded, IoError> },
    FileSaved { request: RequestId, result: Result<SavedMeta, IoError> },
    SyntaxReady { buffer: BufferId, version: u64, highlights: Highlights },
    Lsp(LspMessage),
    Timer(TimerId),
    ShellDone { request: RequestId, status: ExitStatus },
    ClipboardRead { request: RequestId, result: Result<String, IoError> },
    FocusGained,
    FileStat { request: RequestId, result: Result<FileMeta, IoError> },
}

pub enum Effect {
    ContinueInput,
    LoadFile { request: RequestId, path: PathBuf },
    SaveFile { request: RequestId, path: PathBuf, snapshot: Snapshot, options: WriteOptions },
    ParseSyntax { buffer: BufferId, version: u64, snapshot: Snapshot, edits: Vec<Edit> },
    SetTimer { id: TimerId, after: Duration },
    SetClipboard(String),
    RunShell { request: RequestId, command: OsString },
    ReadClipboard { request: RequestId },
    StatFile { request: RequestId, path: PathBuf },
    AppendJournal { buffer: BufferId, notice: ChangeNotice },
    Lsp(LspRequest),
    Quit,
}
```

実行時ループは実行ファイルcrateにだけ置きます。キー入力、ワーカーの完了通知、タイマーを1つのチャネルに集約し、次の順で処理します。

1. チャネルから1件受け取り、溜まっている他のイベントもまとめて `Editor::handle` に渡す
2. 返った `Effect` をワーカーへ投入する
3. 次のイベントがない場合、再生継続イベントを処理した場合、または64イベントを処理した場合は `render` して差分を端末へ出力する

連続入力の描画はまとめますが、再生の継続だけでチャネルが埋まっても描画と物理入力へ処理を返します。`Effect::ContinueInput` はワーカーを起動せず同じチャネルへ `Event::ContinueInput` を送ります。

バッファはロープを包む安価なスナップショットを渡してワーカーで処理し、結果は `version` を照合して古ければ捨てます。`Buffer`、`Window` は `slotmap` のアリーナに置き、IDで参照します。`Rc<RefCell<_>>` の相互参照を作らないためです。

外部crateは次のものを使います。crates.ioで存在を確認済みです(2026-11-05)。

| 用途 | crate | 確認時の最新 |
| --- | --- | --- |
| テキスト保持 | `ropey` | 1.6.1(安定版)、2.0.0-beta.1 |
| ロープ上の正規表現 | `regex-cursor` | 0.1.5 |
| 後方参照・先読み | `fancy-regex` | 0.20.0 |
| 端末制御 | `crossterm` | 0.29.0 |
| 文字幅・書記素境界 | `unicode-width`, `unicode-segmentation` | 0.2.3, 1.13.3 |
| 文字コード変換 | `encoding_rs` | 0.8.44 |
| 履歴時刻のlocal time変換（実行ファイルだけ） | `libc` | 0.2.191（既存lock版） |
| 展開プロセスのグループ停止 | `rustix` | 1.1.6（既存lock版、process feature） |
| Linux X11クリップボード | `x11rb` | 0.13.2（採用版、ローカルソースでAPI確認） |
| アリーナ | `slotmap` | 1.1.1 |
| 構文解析 | `tree-sitter` | 0.27.1 |
| LSPの型 | `lsp-types` | 0.97.0 |
| Lua埋め込み | `mlua` | 0.12.2 |

## テキストバッファ

テキスト保持には `ropey` 1.6系を採用します。変更はすべて `Buffer::apply` の1か所を通し、マーク、構文解析、LSP、スワップへの通知漏れを構造的に防ぎます。

### データ構造の選定

| 候補 | 大きなファイルの遠隔編集 | スナップショット | 行番号の解決 | 判定 |
| --- | --- | --- | --- | --- |
| Rope(`ropey`) | O(log n) | cloneが安価 | O(log n) | 採用 |
| Piece table | 履歴が伸びると低下 | 不変構造にすれば可能 | 追加の索引が必要 | 自作コストが大きい |
| Gap buffer | ギャップ移動がO(n) | 全体コピー | 追加の索引が必要 | ワーカーへ渡せない |

`fancy-regex` 0.20.0は配布archiveのchecksumを保った原典記録付きで`vendor/fancy-regex`へ保持し、delegateのpool容量を明示的に1へ設定するlocal patchを使う。既定のCPU数照会はLinuxのcgroupファイルを読み、`Editor::handle`内の冷却時compileでI/Oを起こすためである。Rootでのglobal warm-upへ依存せず、元の照合規則と設定済みbacktrack上限を保つ。変更箇所と原典は[vendorの記録](../vendor/fancy-regex/RUST_VIM_PATCH.md)へ残す。

`ropey` 2.0は確認時点でbetaで、`regex-cursor` 0.1.5の依存指定が `ropey ^1.6.1` であるため、1.6系を選びます。将来の移行に備え、`ropey` の型は `rv-core` の外に出しません。 所有文字列が必要な `line()` と別に、`line_content()` はLFを除いた借用 `Line` を返します。`Line` は長さ・チャンク・文字・書記素の読み取りと前後の境界移動を提供し、位置補正、Insert・x・水平移動、描画の行読み取りで使い、行全体のString化を避けます。書記素はチャンクをまたぐ場合もUnicode規則の必要な文脈を使って判定します。

改行はLFだけを行区切りにします。`ropey` 1.xはdefault featureで `unicode_lines` が有効です。そのままだとVimと行数がずれるため、次の指定にします。

```toml
ropey = { version = "1.6", default-features = false, features = ["simd"] }
```

### 位置の表現

カーソルは `(行, 行内バイトオフセット)` で持ち、通常のUnicode入力では書記素クラスタの境界に置きます。不正な原byteと合成文字が隣接すると、固定Vimの前後移動はUTF-8途中のbyteを報告し、そこから1byteだけ編集する場合があります。この経路ではNativePosの原byte列とPosの格納byteを区別し、前進単位とhead位置補正を別に扱います。Coreのadapterは編集範囲の両端をscalar境界へ広げ、削除しない断片だけを原byteとして残す合法なEditを作ります。Buffer.applyのUTF-8境界検査は維持します。入力途中検索のプレビューも固定Vimの報告byte位置を保持するため、行末やUTF-8途中になる場合があります。表示時は書記素へ写します。不正byteに接するNativeの補正で書記素群の内部位置が保持された場合は、その群の直後の画面位置へ写します。Enter/Escape/Ctrl-Cでは保存した編集位置へ戻してから検索の確定/取消を処理します。通常のUTF-8ではVimの `col()` と同じバイト単位で比較できます。未復号バイトを含む場合は、観測境界で `native_byte_column` により元のバイト座標へ戻します。

| 利用先 | 単位 | 変換の置き場 |
| --- | --- | --- |
| カーソル、マーク | 行と内部UTF-8バイト | 原バイトを含む場合の観測座標は `rv-core` が変換 |
| tree-sitter | バイト | `rv-syntax` |
| LSP | ネゴシエートした単位(既定はUTF-16) | `rv-lsp` |
| 画面 | 表示セル幅 | `rv-view` |

### 変更とundo

```rust
pub struct Edit { pub range: Range<usize>, pub text: ByteText }   // バイト範囲の置換
pub struct Transaction { edits: Vec<Edit>, cursor_before: Pos, cursor_after: Pos, mark_policy: MarkPolicy, undo_save: UndoSave }

impl Buffer {
    /// 通常の変更入口。version を進め、逆操作を undo ツリーへ記録し、
    /// マークを追従させ、変更通知を発行する
    pub fn apply(&mut self, tx: Transaction) -> ChangeNotice;

    pub fn prepare_line_undo(&mut self, range: Range<usize>, new_end: Option<usize>, cursor: Pos) -> PreparedLineUndo;
    pub fn apply_with_line_undo(&mut self, saved: PreparedLineUndo, txs: Vec<Transaction>) -> Vec<ChangeNotice>;
}
```

内部のundo/redo再生と準備済み行操作も、具体的な`Transaction`を取る同じ`Buffer::apply`へ通します。検証kernelはCoreの非公開子module内に置き、兄弟moduleから直接呼べないprivate methodにします。既存の`UndoSave::Save/Continue/Reset`の意味は保持し、内部だけで生成できるopaqueトークン付きの`Unrecorded`を追加します。内部指定では通常の履歴準備と新規recordを省略し、本文/marks/原byte/版/通知の検証と公開は同じkernelが行います。トークンに公開constructorやDefaultは設けず、Bufferに一時的な記録停止flagを持たせません。公開enumへのvariant追加は既存3値だけの網羅matchに影響するため、全外部clientとのソース互換を意味しません。

起動設定中の最初の物理行操作では、読込前に保存した行範囲と、読込後の物理編集を分けます。`prepare_line_undo`は0始まりの行内容・保存時line_count・版/Snapshot/headerを保持し、空headerを作ります。`new_end=Some`は固定の終端、`None`は保存時の末尾ならEOF、それ以外は物理編集後の行数差で終端を確定します。`apply_with_line_undo`は`UndoSave::Continue`のTransaction群を共有Ropeの作業bufferへ適用し、全編集と終端を検証してから、保存範囲だけをundo/redoへ結んで公開します。物理ChangeNoticeは加工せず返し、通常applyとundo replayは保持します。保存済みentryに先行byte編集がないことを要求し、古い予約や不正な後続編集でも本文・marks・版を変更しません。予約を破棄しても空headerは残します。I/Oとcodec・名前の取得はRoot/Engineの要求所有で扱い、Coreへ追加しません。

`ByteText` は有効なUTF-8本文と、未復号の原バイトの位置を保持する値型です。原バイトは同じ符号位置のU+0080〜U+00FFを代理としてropeへ置き、位置集合でリテラルUnicodeと区別します。`as_str()` は代理文字を含む格納表現、`to_bytes()`/`into_bytes()` は元のバイト列を返します。切出し・連結・反復・置換も由来を保ち、暗黙にstrの操作へ落ちる `Deref<str>` は持ちません。`Buffer`/`Snapshot` はropeと共有した位置集合を保持し、逆Editに削除範囲の由来を含めるため、undo/redoも元のバイトを復元します。通常の `text()` はUTF-8の観測表現で、保存は `Snapshot::byte_text()` を使います。 読込通知の`Loaded::text`も`ByteText`とし、新規Bufferの初期化、再読込、`:read`の改行連結で由来を保持します。再読込の変更行判定は代理文字だけでなく由来も比較します。公開`encode`は文字列と`ByteText`を受け取り、後者を通常の文字列へ落とさず符号化します。

Rootの`Decoded::text`も`ByteText`とし、Native形式の完全な2〜6byte列をUTF-8候補で受理して元byteを保持します。CRLFの判定と正規化は構造上のCR/LFだけを対象とし、非正規CR/LFは行内に残します。本文観測用の`buffer_text()`はこの組を文字値へ投影し、非正規LFはCoreの行内NUL表現へ移しますが、保存には使用しません。UTF-8を棄却した場合はBOMを含む全入力から次の候補を試します。不完全な末尾は有効な接頭部またはBOMがある場合にbyte数だけ`?`へ置換し、roundtrip警告を設定します。純粋な`decode`は末尾改行の有無を返し、`load_file`は空ファイルとBOMだけのファイルの既定`endofline`をtrueとします。後者も空バッファなので無編集の保存はヘッダだけを残し、入力後は既定の改行を付けます。`:read`でBOMだけのファイルを読む場合は行を追加しません。

原バイトの`c0/c1`と`80〜bf`の連続は、文字境界では一つの非正規ASCII文字として扱います。`Line::chars/char_indices`は復号値と元の内部位置を返し、書記素の文字列は元の代理文字の範囲を保ちます。Bufferは該当行の境界用Ropeと疎な位置変換を遅延構築し、編集・undo/redoの確定時に破棄します。制御文字相当の列も後続の結合文字を伴うため、境界用の投影では通常文字として区切ります。単独の不正byteは後続markを伴う単位にせず、制御文字相当の投影で分けます。完全な原UTF8値と単独不正byteを区別し、前者の結合規則を保持します。この投影を保存や正規表現へ渡すことはしません。読込時の文字コード候補の受理、画面表示、正規表現の非正規列への対応は別々に検証します。

正規表現のNFAは、非正規ASCIIの文字値と元の4byteの格納範囲を別々に扱います。原byteがあるSnapshotではproxy文字を読む通常のprefilterを使わず、文字値を評価するNFAへ渡します。非正規NULはその行の終端として扱い、改行を消費する状態は実際の次行へ進みます。先頭文字をbyteで探すNativeのhintは、非正規ASCIIを新規候補として飛ばし、NULの後ろも探せます。既に動いている状態からの候補生成とは区別します。後方参照/先読みの行Snapshotもtext_rangeで原byteを保持します。大文字小文字を無視するリテラル高速経路も、先頭byteの候補選択は保ち、後続の非正規ASCIIを一つの文字値と元の消費幅で比較します。検索結果の範囲とcaptureは格納範囲を保持し、置換の捕捉をcanonical byteへ再符号化する処理とは分けて検証します。置換の出力はNative相当の中間文字列を作り、最後に引用と改行を処理します。通常のCRとバックスラッシュを引用で保護し、構造上のLFはCAR、行内NULはNLで表します。捕捉した非正規ASCIIは大小文字変換後の値を直接出力するため、非正規CRは改行、非正規LFは行内NUL、非正規バックスラッシュは後続の出力を引用します。非正規NULを捕捉した場合は中間文字列の終端として扱います。検索本文や未一致部分の元byteは変更しません。 pipe由来の単独不正byteも、捕捉として出力するときはcase指定の有無によらずその文字値をcanonical UTF-8へ戻します。不正byte直後の合成文字はdotの消費へ含めず、Nativeの一致終端判定の後に別の開始候補として扱います。

マークの列は、Vimに合わせて文字の途中や行末より先に残る場合があります。編集前に元バイト列の列へ変換してMarkPolicyを適用し、編集後の内部座標へ戻します。undo/redoでは現在のマークと保存マークの座標が属する本文を分けて変換します。`native_byte_column` はこれらのマークを観測できますが、カーソルやTransactionのUTF-8境界検証は従来どおりです。`Line::raw_byte_at` は描画と希望桁計算へ原バイトを通知し、生FE/FFは4セルの `<fe>`/`<ff>`、リテラルþ/ÿは通常の1セルで扱います。C1制御文字もVimの4セル表示へ合わせます。

非正規ASCIIの制御文字は、Nativeの実画面では`<xx>`の4セルで描く一方、NUL以外は希望桁とカーソルの計算で2セルになる。`rv-engine::text_cells`で文字幅と折返し端の追加セルを共有し、描画は実際の表示セル、カーソル・希望桁・スクロールの計測はNativeのセル数を使う。表示索引のPointにも両方を保持する。引用したASCII表記は行末で分割し、通常の2セル文字には先行セルを加える。タブのカーソルはNormal/前向きVisualでは末尾、Insert/後ろ向きVisualでは先頭に置く。

表示位置の再利用には `Snapshot::shares_text` と、直前の版につながる `Buffer::changed_from` を使います。Bufferはこの照合用に直前1版だけを共有し、undo履歴とは分けます。`rv-view::Renderer` が1024バイト程度ごとの行内表示位置を保持し、実行ループで再利用します。変更開始より前の索引だけを残し、文書や幅が変わる場合、版を追えない場合は無効化します。Frameには索引を含めず、端末の前フレーム複製を小さく保ちます。従来の走査関数も同じ表示結果を返す入口として残します。

BufferとSnapshotは、文字列が同じ空でも「0バイトの空バッファ」と「既存の空行」を区別する `is_empty_buffer` を持ちます。初期化には `with_empty_buffer` で状態を明示でき、文字編集は既存行、全行を削除するLinewise編集は空バッファにします。履歴ノードはこの状態の前後も記録します。読み込みでは内容・末尾改行・元のメタデータから初期状態を決め、保存時はSnapshotが空バッファの場合だけ末尾LFを抑制します。FileOptionsの元のendofline設定は保持し、その後に文字を入力した場合は元の設定で保存します。

名前付きマークの更新方針はTransactionの `MarkPolicy` で指定します。文字編集の `Text` は同じ行の列を保持し、複数行削除では中間行のマークを無効化し、末尾行のマークを先頭行へ移して開始列を足します。`Join` は隣接する2行を結合するEditに使い、挿入した区切りと削除したインデントを列へ反映します。3行以上の結合は隣接行のEditを順に並べます。`Linewise { at, deleted, inserted }` は変更前の行単位の範囲と挿入行数を明示し、Transaction全体に1回適用します。削除した行のマークは無効にし、後続行は行数差に追従させます。空行への `o` と `O`、末尾の空行削除は同じバイト範囲から区別できないため、推定はしません。更新と行数の整合検査は `Buffer::apply` 内でまとめて行います。

TransactionのEditは記載順に適用し、各バイト範囲は先行Editを適用した後の座標とします。逆操作は逆順に適用します。不正な範囲やUTF-8境界は内部バグとしてpanicしますが、バッファは途中状態にしません。

undoの行保存範囲は、マーク追従とは別の `UndoSave::Save/Continue` で指定します。Saveは新しい範囲を保存し、Continueは直前の保存範囲内での編集に応じてその範囲を広げます。範囲外なら独立して保存し、Editと逆Edit自体は全て残します。Insertの先頭と継続入力、o/Oの行追加と文字入力を区別し、カウント再生でも同じInsert中の保存範囲を使います。空bufferの元の空行を含める行単位put、矩形の次の1行を含めるput、複数行cの削除後に先頭行を切り詰める保存は、それぞれengineが `save_undo_lines` へ明示します。空bufferへの行追加全体からputの保存範囲を推定しません。

同じバッファの再読込はBufferを作り直さず、全バイト範囲を一つのEditで置き換える `MarkPolicy::Reload { empty }` を使います。この方針は名前付き・Visual・変更位置・Window前位置のnative列を保ち、新しい原バイト表現の内部列へ変換します。emptyは読込結果の空ファイル/空行を明示し、UndoSaveや履歴グループの境界とは分けます。部分範囲や複数EditをReloadとして適用することは内部バグとして原子的に拒否します。呼び出し側が前後のグループを閉じ、カーソルと読込操作マークを設定することで、変更のない再読込も独立してundoできます。 別ファイルへ移ってから既存バッファを読み直す場合は、`UndoSave::Reset` で本文の版を進めて履歴を破棄し、最後に割り当てた変更番号と直前の現在番号を別々に保持します。次の編集は割当済み番号の続きとなり、そのundo先の起点は0です。欠番を経由する `g-`/`g+` は実在する履歴へ移動します。

undoは差分をノードに持つツリーで実装し、`u`、`Ctrl-R`、`g-`、`g+`、`:earlier`、`:later`、`:undolist` に対応します。スナップショットではなく差分にするのは、マークとtree-sitterがどのみち差分を必要とするからです。

`silent[!]` 付きの `:undo`、`:earlier`、`:later` は履歴を通常の経路で移動し、編集件数、時刻、履歴の先頭・末尾の通知を表示しません。`:undolist` にも出力と時刻の整形を省く同じ修飾を適用します。`silent!` は存在しない履歴番号や不正な引数の診断を抑えて後続コマンドへ進みます。範囲の検証で拒否した場合は後続を止めます。

coreの履歴は差分ノードの木で、各ノードに親・選択された子・順方向/逆方向のEdit・変更行範囲・カーソル・交換用マークを保持します。`Buffer::apply` は開いているグループへ追記し、`close_undo_group` の後の最初の成功した変更で新しいノードを作ります。失敗したTransactionは履歴も変更しません。`undo` は親へ、`redo` は選択された子へ、`move_to_undo_sequence` は共通祖先を経由して指定した変更番号へ移動します。新しい分岐でも古いノードは残します。存在しない変更番号は無変更で拒否します。 `step_to_undo_sequence` は同じ経路を一段だけ進み、engineが各段で前位置とカーソルを更新できます。移動しない履歴コマンドは前位置を更新しません。

履歴の再生も同じ編集検証と変更通知を通し、通知のversionは常に増えます。`state_version` は現在の内容を作った編集時のversionを表し、保存状態の判定へ接続するために分離します。履歴ノードへRopeや全文スナップショットは保存しません。undo/redoは行数が変わる置換で対象行のマークを無効化・後続行を移動し、保存されていた非ゼロのマーク値を交換します。行数が変わらない置換では、新しく設定されたマークを無効化しません。全行を削除した空バッファも物理的には1行として扱います。

undo/redoと変更番号移動の各結果は `HistoryChange` で、通常のChangeNoticeに加え、再生方向・グループ開始時のカーソル・変更行範囲から選んだ復元候補行を返します。エンジンは保存行が残る場合はその列へ、別の行へ補正する場合は最初の非空白へ移り、Normalの行末制限を適用します。オペレータの履歴開始位置は正規化した操作開始点です。複数行の変更は後続行の削除前の位置、o/Oは開く前の位置を保存し、上下モーションはWindowの希望表示桁を引き継ぎます。

エンジンは `u`, `Ctrl-R`, `g-`, `g+` とカウントを処理します。`g-` が古い枝へ移る途中で最後はredoする場合もあるため、カーソルの復元を変更番号の大小だけでは決めません。開いたグループの途中でScript等からuを実行する場合は、Vimに合わせてグループを閉じてカウントを1へ制限します。保存要求には描画用versionと内容のstate_versionを両方保持し、I/O完了の照合と未変更判定を分けます。初期の空状態へのundoは、空ファイルの保存と無名バッファの再利用でも初期状態として扱います。Ctrl-Rは端末境界で制御キーとして配送します。`Y` は `yy` と同じ行ヤンクへ解析し、カウントとレジスタを共用します。

undoの区切りは入力の出所で決めます。Insertモード外で「ユーザーが打鍵したキー」を消費する時点で、開いているTransactionを閉じます。マッピングやマクロから来たキーでは閉じません。Vim 8.2の実機で次の動作を確認したうえでの規則です。

| 初期テキスト | 入力 | 送り方 | 結果 | 読み取れること |
| --- | --- | --- | --- | --- |
| `one` | `xxu` | ptyで打鍵 | `ne` | 打鍵では `x` ごとに区切られる |
| `one` | `xxu` | 待ち時間なしでptyへ送信 | `ne` | 区切りは入力速度に依存しない |
| `one` | `xxu` | `vim -s` | `one` | スクリプト入力では区切られない |
| `one` | `xxu` | `:normal` | `one` | `:normal` 全体で1回のundo |
| `abcdef` | `qqxxq@qu` | ptyで打鍵 | `cdef` | `@q` 全体で1回のundo |

### ファイルI/O

ファイルの読み書きはワーカーで実行し、保存で元ファイルを壊さないことを最優先します。

- **文字コード**: 内部は常にUTF-8です。`fileencodings` の既定は `utf-8,cp932,euc-jp,latin1` で、最初に変換できたものを使います。`latin1` は全バイトを変換できるため、バイナリも開けます。
- **読込候補の設定**: `fileencodings`/`fencs`はglobalなリストです。格納時は表記・順序・重複を保ち、読込要求を作るときに候補ごとに文字コード名を正規化して所有します。`+=`/`^=`は重複を許し、`-=`は最初の一致を除きます。空文字列のリストは対象bufferの`fileencoding`を候補とし、別fileを開くときはglobal値を使います。同じfileの`./`を伴う再読込は既存bufferを引き継ぎます。comma内の空要素は内部UTF-8形式を直ちに選びます。利用できないcodecや変換失敗では元入力から次候補を試し、全候補が失敗したら論理fencを空にして既存の不正byte処理を適用します。`ucs-bom`は入力BOMから形式を選び、通常readでBOMを保持する場合もそのBOMを除去します。明示`++enc`とbinaryの優先は維持し、fileとtempfile shell/filterの要求に同じ設定を渡します。pipe出力は従来どおり原byteの経路を使います。`&`/`&vi`/`&vim`は本設計の既定4候補へ戻します。
- **往復の検査**: UTF-8以外で読んだら再エンコードして元のバイト列と比較します。一致しなければ警告し、上書きには `:w!` を要求します。
- 有効なUTF-8の接頭部に続く不完全な末尾列は、固定Vimの既定どおり各残留バイトを`?`へ置換します。この場合も元のバイト列へ戻らないことを警告し、上書きには`:w!`を要求します。CP932候補はU+0080への復号を受理せず、EUC-JP候補へ進みます。EUC-JPはSS2/SS3を除くC1の30値をその符号位置へ復号し、標準の`¢`/`£`とWindows拡張を区別します。 標準EUC-JPの6記号とJIS X0212は固定Vimと同じUnicode値・符号化先を使い、Windows拡張へ置き換えません。
- **改行**: 読み込み時に `fileformat` を判定して内部をLFに揃え、保存時に戻します。最終行の改行の有無も保持します。空file・BOM-only・不正byteの除去などで0行になる読込は`endofline`の既定trueを保ちます。空bufferの保存では別の空判定で末尾改行を抑制し、後の追記には既定の改行を使います。
- **改行候補の設定**: `fileformats`/`ffs`はglobalなリストで、既定は`unix,dos`です。表記・順序・明示した重複と末尾カンマを保持し、`+=`/`^=`では重複を追加しません。空リストでは対象bufferの`fileformat`を使い、別fileと新規空bufferではglobal値を使います。`&vi`は空、`&vim`と`&`は`unix,dos`へ戻します。読込要求に最初の候補と許可集合を所有させ、最初の読込範囲でUnix/Dos/Macを判定します。Dos候補の後の不揃いなLFではUnixを再試行し、そこでMacへ戻しません。範囲は変換器とBOM候補の読込状態に従います。binaryでは本文をUnix形式で読み、形式メタデータは候補先頭または継承値を保ちます。明示`++ff`はbinaryより優先します。fileとtempfile shell/filterで同じ設定を使い、新規空bufferも最初の候補を採用します。
- **変更済みの明示設定**: `modified`/`mod`はbuffer localなBoolで、照会は本文の保存状態と形式差を合成した現在値を返します。明示設定は本文version・undo sequence・保存回数を進めず、現在のundo nodeのflagを変えます。`nomodified`は現在のfenc/ff/eolも未変更の基準にし、undo/redoは各nodeのflagを復元します。global値と現在値を分け、新規bufferへglobalのmodified=trueは継承しません。`all&`はflagを戻しても形式の比較基準を更新しません。保存要求は本文state versionと手動設定の世代を所有し、応答が後の明示指定を消さないようにします。回復情報と同名通常保存の保護はflagから分離し、明示解除後も保持します。
- **編集可否の設定**: `modifiable`/`ma`は既定trueのbuffer localな真偽値です。新規bufferはglobal値を継承します。falseでは本文を変更する操作とlocalのff/fenc変更をE21で拒否します。通常のundo/redoは拒否し、絶対履歴番号やearlier/laterによる履歴移動は許可します。通常モードの空bufferへのreadは元の空行を保持します。拒否や通常のreadに関するカーソル、操作マーク、診断の順序は基準Vimの実測に従います。
- **保存形式の設定**: `fileencoding`/`fenc` と `fileformat`/`ff` はbuffer localです。`set` はlocal/global、`setlocal` はlocal、`setglobal` はglobalを更新します。文字コード名は一時 `++enc` と同じ規則でcanonical化し、未知の名前も元byteを保持して受け入れます。`ff` は空・unix・dos・macだけを受け入れ、空値はdosと区別して保持しつつDOS形式で保存します。形式だけの変更は本文versionやundoを進めず、最後に保存した設定との差をmodified判定へ加えます。明示setterによる変更の保存基準は通常の同名全体保存で更新し、別名コピーや失敗では更新しません。成功したread ++editで自動採用した設定はその読込の基準とし、undoで設定値を保ったまま本文の保存状態へ戻せます。空bufferへの空file readは本文を変えずに変更済み状態とundoを記録します。非空本文への空file readと空shell出力のreadは変更済みにしません。未読込起動argumentがあるときは専用の読込予約を保ちます。保存応答を待つ間に変更した現在設定は巻き戻しません。既定の未命名bufferは論理fencが空でも既存I/O APIのUTF-8形式を維持します。
- **末尾改行の設定**: `endofline`/`eol`は既定trueのbuffer localな真偽値で、読込結果の末尾改行有無を表示します。`set`/`setlocal`は現在の保存メタデータを更新し、本文versionやundoは進めません。保存時の値との差をmodified判定へ含め、元へ戻せば設定による変更状態も解除します。`setglobal`は現在のfile情報を変えず、新たな読込では実際の入力、新規の空bufferではtrueを採用します。保存応答は要求時の設定を保存基準にし、待機中に明示変更した現在値は巻き戻しません。末尾改行を自動補完しない既存の設計は維持します。
- **保存**: 同じディレクトリの一時ファイルへ書き、`fsync`、権限の引き継ぎ、`rename`、親ディレクトリの `fsync` の順に実行します。シンボリックリンクは実体を解決してから処理します。ハードリンクがある場合やディレクトリに書けない場合は、バックアップを作って直接書き込みます。 バックアップは0700の専用ディレクトリへ旧内容と復元先の生パスを記録し、両ファイル・専用ディレクトリ・その親を同期してから保存先を変更します。同じ親へ作れない場合はシステムの一時ディレクトリを使います。通常の書き込みエラーは旧内容へ戻し、復元できなければバックアップの場所を報告します。強制終了時のバックアップは残します。安全な保存に必要な検出と復元はM1で実装し、起動時に完全な保存前データをバッファへ読み、`:recover` で同じinodeへ戻します。復元が済むまで通常の上書きは拒否します。同期済み記録、所有者・inode・長さ・チェック値、外部変更を検証し、復元中の再強制終了でも元データを保持します。詳細は `docs/recovery.md` に記載します。
- **外部変更の検出**: 読み込み時のmtimeとサイズを記録し、保存前とフォーカス復帰時に照合します。フォーカス復帰は `Event::FocusGained` で受け、`Effect::StatFile` の結果を `Event::FileStat` で受け取って比べます。
直接書き込みのデータ保全は、全段階で保存前の全バイト列を同期済みバックアップに保持し、強制終了後も同じinodeへ完全に復元できることで検証します。通常の原子的保存では従来どおり保存先パスに完全な旧内容または新内容が残ることを検証します。両経路の検証は省略しません。

- **クラッシュ復旧**: `ChangeNotice` を `Effect::AppendJournal` で追記専用のジャーナルへ書き出し、起動時に残ったジャーナルから復元を提案します。形式は独自で、Vimの `.swp` とは互換性がありません。

保存はByteTextの由来を保ったまま改行形式とEOFを反映します。UTF-8は未復号バイトもそのまま、Latin1は対応する1バイトへ書きます。CP932はU+E000〜U+E757の1880私用文字もF040〜F9FCの元byteへ符号化します。CP932/EUC-JPで未復号バイトを変換できない場合は元ファイルを変更する前に拒否します。Linuxの基準Vimに合わせ、CP932ではUnicode U+0080も拒否し、EUC-JPではUnicode C1のうちSS2/SS3に当たるU+008E/U+008Fを拒否し、他30値を対応する1バイトへ変換します。`:w!` でも文字コードによる表現不可は上書きしません。 この拒否はUCS-2の上限を超える値にも適用します。Latin1への変換では、完全なNative UTF8列はその文字値が0〜255の場合だけ対応する1byteへ写し、未復号の単独byteはその1byteへ写します。通常fileの変換で、未完列のために直前のASCII文字を別byteへ変えたり、入力にないNULを加えたりはしません。shell tempfileのLatin1には別途定めたNativeの2pass/in-place変換を適用します。

## モーダル編集エンジン

キーは単一の先行入力キューからマッピング解決、コマンド解析、実行の順に流れます。マクロ、マッピング、`.`、`:normal` はすべてこのキューへの投入として実装し、実行経路を1本に保ちます。

&#91;embedded content: キー処理の経路(上)とモードの主な遷移(下)\]

実行の結果でモードが変わると、次のキーを解決するtrieと解析の規則が切り替わります。入力元が何であっても、経路は同じです。

### 入力キュー

```rust
pub struct QueuedKey {
    pub key: Key,
    pub source: KeySource,   // Typed | Mapped | Macro | Script
    pub remap: bool,         // noremap 由来なら false
}
```

`Event::TerminalInput` は完成したtermcodeのraw列と候補Keyを一緒に保持します。raw mappingが不成立なら候補へ変換して再mapします。長いmappingの不一致prefixが短い完全一致以上なら、その完全一致より先に候補を確認します。rawの一部が消費された場合は候補を破棄します。timeoutしたその回は変換しません。文字の残modifierは `Key::Modified` に保持し、Ex定義の簡約と物理受信後の簡約を分けます。物理文字はmap不成立後にCtrl/Metaを折り込み、記録とtypeahead幅を選択された表現へ合わせます。完成前prefixと生成termcodeの全境界は実装継続中です。Coreはtoken付きTerminalFragmentで追加rawとPending/Complete/Literal候補を受け、消費通知を返す準備経路を持ちます。未消費rawの連結とidを検証して複数pieceへ再構成でき、部分消費後は再解析までmapping探索も保留します。TUIの実消費byte長を用いてRootが元byte列を保持し、TerminalBridgeからPendingを早期投入します。消費通知をtokenごとに集約し、残った連続tokenと追加rawをReparseTerminalSpanで再構成します。間の非terminal segmentは置換のbarrierです。mapping待ち中はtermcode timerを停止し、Coreへ渡したraw幅をRootの未配送幅から除きます。シェルACK直前は未消費terminal入力をCoreから回収し、typeahead offsetを進めずRootへ戻して同じ元byteを再decodeします。外部ACKは先にCoreの生成入力を確認します。再実行する応答は元segmentに保持してsource/remap/silentを変えず、消費する応答だけConsume通知を出します。Core生成とRoot物理/standalone readerはConsume/Ignore/Replayの共通判定を使い、改行・space・Ctrl-Cを消費し、既定のscroll応答を読み飛ばし、Escapeなどを再実行します。生成入力との全交差、不正byteのmapping互換性、More/割込の全PTY検証は継続中です。

`Event::Key` はTypedとして末尾へ投入し、`Event::Input` は出所付きのキー列を末尾へ投入します。`prepend_keys` は再生列の順序を保って先頭へ追加し、次のイベントまたは読み込み完了で同じキューを処理します。読み込み中は配送を止め、Quitが出たら末尾を破棄します。`input_context` は直近に消費したQueuedKeyを返します。

内部はキー列・現在位置・残反復回数を持つsegmentの単一dequeです。マクロの同じ本文をカウント分複製せず、再生開始時のキー列を保持します。反復準備も再生前に行い、準備1stepで最大1,024コピーの仮想範囲を予約します。準備と打鍵の合計256stepごとに処理を返し、残りがあれば継続Effectを要求します。準備中のCtrl-Cは編集前に停止します。消費し終えたsegmentは最後のキーを実行する前に外し、自己参照だけの再帰で継続フレームを増やしません。失敗時は残反復を走査せず次のTypedまで捨てます。yieldはundoの境界を作りません。

物理TypedのCtrl-Cは生成入力の後ろで待たず中断します。一括入力内のCtrl-Cも継続時に検出します。キュー・未確定Escape・保留したクリップボード読込を破棄し、古いI/O完了/タイマーを無視します。Insertの反復を止めてNormalへ戻りますが、ドットには元のカウントを保持します。保存されたキー列内のCtrl-Cは物理中断を起こさず、Normalでは後続を続け、Insertでは通常の挿入終了としてカウントを実行します。Vimの中断消去経路に合わせ、記録中の物理Ctrl-CはNormal/Insertで2つ、コマンド入力中は1つを保存します。

`source` は先述のundo区切りの判定に使い、`remap` は `noremap` 系のマッピング展開を再展開しないために使います。マッピングはモード別のtrieで解決し、前方一致だけの場合は `timeoutlen` のタイマーを `Effect` で要求して待ちます。

Normal/Visual/Operator/Insert/Command別に定義を保持し、完全一致と長いprefixが両方あればtimeoutまで最長一致を保留します。vmapとgeneric mapはNativeのSelect所属もデータとして保持し、xmapでVisualだけを書き換えた場合に古い共有entryの探索順を再利用しません。Selectの編集UIへは遷移しません。照会では同じentryの所属modeをまとめ、v/x/s/空mode/!を区別します。古いTimerId、完了した定義、割込後のtimerは再実行しません。NormalEnd等の完了アクションをまたいでprefixを探さず、その終端では待機をせず確定した最長一致またはliteralへ戻します。確認回答、register/mark/replace/text-object等の引数はno_mappingとして解析します。Typedの左辺だけを原打鍵として記録し、右辺のMappedキーではundoを同期しません。

左辺はNative内部の特殊バイトescape後に50byte以下とし、UTF8の文字数では判定しません。定義・照会・削除でこの上限を検査し、超過はE474を返します。引数が不正なunmapとmapclearもE474、削除対象が見つからなければE31を表示します。Control/Metaの簡約aliasと主定義を分け、RHSはNativeと同じ簡約を行います。Ctrl-SpaceとWによるWORD前進は通常wordの非空白分類を統合して実行します。Ctrl-Spaceのoperatorをドット反復するとmodifierが失われ通常空白のmotionになるNativeの挙動を保ち、文字Wの反復とは区別します。buffer-localのtrieをBufferIdごとに保持し、同じ長さならlocalを優先します。localの短い完全一致もglobalの長いprefixを待ちます。`<nowait>`はNativeの定義探索順に従い、最初の部分一致に遭遇する前に見つかった完全一致に付いている場合だけ待機を省きます。同じmode集合の再定義は探索順を再利用し、一部modeの切り分けでは新しい順を割り当てます。`<unique>`はlocal定義時にglobalを先に検査し、同じ左辺のglobal定義にはE225、定義先のスコープ内の競合にはE227を表示します。左辺はVimの内部キー列を診断用に表示し、メッセージが端末幅に達するとEnterを待ちます。`<special>`は既定のキー表記解析を使います。

`<silent>`はキューsegmentの属性として保持し、論理コマンド本文と表示済みセルを分けます。silentの追加/削除は本文を変更しても画面へ書かず、後続の通常入力は保存した表示位置へ追加します。通常のBackspaceで全行を描き直します。既存のsilent tailがあるマクロ挿入はその属性を継承し、tailが空なら通常のマクロ入力になります。silent検索入力ではincsearchを実行せず、既存previewを終了して原点へ戻します。`<script>`は通常キーを再マップしない属性として扱い、照会では`&`を表示します。VimLの式評価やscript-local識別子の実行は実装しません。成功したEx行の表示セルは入力完了後も残し、NormalのEscape/移動/編集でも保持します。silent開始時はそのセルを引き継ぎ、コマンド行取消し/Ctrl-L/resize/messageやモード表示の更新で無効化します。完了表示は既存のmessage/Visual/recording表示より後のfallbackとし、hardware cursorを本文へ残します。silent入力直後に端末サイズを通知されたときは、コマンド行の表示を消し、カーソルを本文の再描画が終わった位置へ置きます。最終描画が右端に達したときは自動折り返し待ちを保ちます。次の通常入力は退避していたコマンド行の位置へ追加します。

### コマンド行履歴

Exと検索の履歴をEditorが全buffer共通で所有します。`history`（`hi`）の既定は50、範囲は0〜10,000で、範囲外はclampして診断します。`&vi`は0、`&vim`は50へ戻します。容量変更は次にコマンド行へ入るときに両方の履歴へ反映し、新しい項目を残します。0では履歴を保存しません。

非空のEx入力はコマンド行がTypedを受け取った場合だけ、検索入力は生成入力も記録します。取消した入力も記録しますが、`:`レジスタを更新する既存の実行規則とは分けます。重複は最新へ移し、検索の重複判定には入力時の区切り文字も含めます。同じmappingで追加された検索は最後の新規項目だけを残し、既存項目を移動した場合は上書き対象にしません。

Up/Downは初回のcursor以前のprefixで履歴を選び、末尾へ戻るとそのprefixを復帰します。Left/Rightはそのprefixを保ち、他の編集はprefixを作り直します。Ctrl-P/Ctrl-Nはprefixで絞りません。履歴端や不一致で移動できなければ残りの生成入力を捨て、Typedの後続は保ちます。容量0ではその中断を行いません。選択後のcursorは末尾へ置き、`/`と`?`の履歴をまたぐときは未escapeの区切り文字を変換します。設定照会・範囲診断・検索wrapの案内は本文cursorを保ち、表示済みfooterは通常移動中も保持し、コマンド行の再描画で破棄します。

### コマンドの解析と実行

Normalモードの文法は `["レジスタ][カウント]オペレータ[カウント]モーション` です。パーサは1キーずつ受け取る状態機械で、結果をデータとして返します。

```rust
pub enum Parse { NeedMore, Invalid, Done(Command) }

pub enum Command {
    Move { motion: Motion, count: Option<u32> },
    Operate { op: Operator, target: Target, register: Option<RegisterName>, count: Option<u32> },
    EnterInsert { entry: InsertEntry, count: Option<u32> },
    Repeat { count: Option<u32> },
    // 以下省略
}

pub enum Target { Motion(Motion), TextObject(TextObject), Line /* dd, yy */ }

pub struct MotionResult {
    pub range: Range<Pos>,
    pub kind: MotionKind,   // Exclusive | Inclusive | Linewise
}
```

カウントの省略は `None`、明示した値は `Some` として保持し、オペレータ前後のカウントは掛け合わせます。Vim 8.2.3995に合わせ、各カウントと積の上限は999,999,999です。完了・不正入力・Escapeでパーサ状態をリセットします。Insertへの入口にもカウントを保持します。

実装のMotionResultは始点・終点を位置順に並べます。Exclusiveは終端を含まず、行末のbyte=lenも表します。Inclusiveは終端の書記素を含み、Linewiseは終端行まで含みます。`resolve_operator_motion` はBufferと開始位置を読み、モーション・カウント・オペレータの組み合わせからこのデータだけを返します。境界で失敗する動作はNoneです。`b` の失敗ではオペレータを取り消しても途中までのカーソル移動を反映します。Normalの `X` は左への削除として同じオペレータ経路へ通します。

モーションとテキストオブジェクトはバッファを読むだけの純粋関数で、範囲を返します。オペレータはその範囲から `Transaction` を作ります。この分離により、次の例外規則をオペレータとモーションの組み合わせ層に集約できます。

| 規則 | 例 | Vim 8.2での実測 |
| --- | --- | --- |
| カウントは掛け算する | `a b c d e f g h` で `2d3w` | `g h` |
| `cw` は単語末尾の空白を残す | `foo bar` で `cwX<Esc>` | `X bar` |
| 行末の単語での `dw` は次の行を結合しない | `foo bar` / `baz` で `wdw` | `foo ` / `baz`（末尾に空白1つ） |
| `.` は直前の変更を再実行する | `a a a a a` で `dw.` | `a a a` |

この表は規則の一部です。残りはコードからではなく差分テストのコーパスで管理します。

### テキストオブジェクト

`resolve_text_object` は `iw/aw`、`i"/a"`、`i(/a(` の範囲をBufferから決め、同じMotionResultとして返します。実行はモーションと共通のTransaction・レジスタ処理を使います。Wordオブジェクトは既定の文字クラスで単語と空白の境界を決め、内側のカウントは空白も1つの対象として扱います。Around Wordは後続空白を優先し、なければ前側の空白を取り込みます。単語から選び始める場合、前側にある行頭インデントは追加しません。空白上から始めればその空白も対象です。

引用符は1行内で選びます。Around Quoteは後側の空白を優先し、なければ前側を取り込みます。Inner Quoteのカウントが2以上なら引用符も含めます。括弧の内側からのカウントは外側の括弧へ広げ、開始括弧が前になければ前方探索を繰り返します。内側の選択では閉じ括弧の行のインデントを除外し、本文が空行だけでも選択に含めます。開始括弧を探す際は引用符内も調べますが、閉じ括弧の対応を調べる際はVim既定の文字列・文字リテラル・行継続の規則を使います。

引用符内側の始点は、Vimに合わせて開始引用符の次のUTF-8文字境界です。引用符に結合文字が続く場合も内容として選択し、実際の表示カーソルは書記素境界へ補正します。単語の対象が足りず失敗した場合には途中までの移動を反映し、引用符・括弧が見つからない場合は開始位置を保ちます。Visualでの選択の拡張はVisualの実装時に接続します。

### 単語とマルチバイト

`w` の単語境界は `iskeyword` だけでは決まりません。実測では `これは漢字カタカナです` に `dw` を実行すると `漢字カタカナです` になり、ひらがな、漢字、カタカナが別の単語として扱われます。`word_class(char)` を同じ分類で実装し、差分テストで分類表を検証します。

### レジスタ

| 種類 | 名前 | 挙動 |
| --- | --- | --- |
| 無名 | `"` | 直前の削除・ヤンクを指す |
| 番号 | `0`, `1`〜`9` | `0` は直前のヤンク、`1`〜`9` は行以上の削除の履歴 |
| 小削除 | `-` | 1行未満の削除 |
| 名前付き | `a`〜`z`, `A`〜`Z` | 大文字は追記 |
| クリップボード | `+`, `*` | `Effect::SetClipboard` で書き込み、`Effect::ReadClipboard` と `Event::ClipboardRead` で読み取る |
| 読み取り専用 | `.`, `:`, `%`, `#`, `/` | 各状態から導出 |
| ブラックホール | `_` | 保存しない |

値は `Register { text: ByteText, kind: Charwise | Linewise | Blockwise }` で持ち、貼り付け方法は `kind` で決まります。`+`, `*` から読むコマンドは `Event::ClipboardRead` が届いてから実行し、それまで次のキーの処理を保留します。`handle` を止めないためです。

Normalの `p`・`P` で末尾に行を追加したときは、完了済みのコマンド表示を保持します。通常表示で既存行を下へ移す貼り付けでは、その表示を消去します。追加行数が `report` を超え、保持中の別の報告がなければ、件数を表示してカーソルを貼り付け先の本文に保ちます。`<silent>` マッピングでも追加行数を報告します。


実装の `RegisterKind::Blockwise { width }` は矩形のセル幅も保持します。未設定と空のCharwiseは区別し、通常レジスタの未設定の観測形式は空の内容と空の種類、設定済みの空のCharwiseは空の内容と `v` です。Linewiseのtextには最後の改行を含めます。無名は直近の格納先への参照として保持し、番号履歴や名前付き値と別に複製しません。`register` は `Cow<Register>` を返し、通常値は借用、状態から導出する特殊値は所有値とします。差分ハーネス用の `registers` はVimの内容・種類の文字列形式を返します。`set_register` はVimの `setreg` と同様、名前付き値の事前設定では無名の参照先を切り替えません。

文字単位Visualの空範囲に対するChangeは、無名・小削除・明示した書込先の値と種類を更新せずInsertへ入ります。通常モードの空のInclusive Changeは、空ファイルでない場合に空Charwiseを記録します。この違いを操作の由来として保持し、Visualのreadonly警告と継続処理も通常どおり実行します。

特殊レジスタは常にCharwiseで、未設定でも観測上の種類は `v` です。`.` は最後に完了したInsertの生キー列から導出し、p/Pではそのキー列をInsertへ再投入します。Backspaceの履歴や改行を解決済みテキストへ置き換えず、空の挿入も履歴を更新します。`:` はコマンド入力中にTypedが1つでもあれば、Enterで確定した非空の原入力を空白・エラーも含めて保持します。生成入力だけの実行は履歴を置き換えません。`/` は検索状態（M3の検索UIへ接続するAPI）から導出します。`: / % #` の貼り付けでは値中のLFを行内NULとして扱います。

`%` はBufferIdに結びついた名前、`#` はWindowが保持する代替BufferIdの名前です。名前とバッファ番号は保存済みのI/Oメタデータから分け、同じ名前の再読込はIDと最初の表記を保ちます。同じバッファの再読込では代替IDを更新しません。無名への初回 `:w path` はI/Oが失敗しても名前を設定し、名前付きバッファの `:w other` は代替名を設定します。オペレータの書込先 `. : / %` は拒否しますが、`#` はVimと同じく0の別名として格納します。事前設定APIの `/` は検索値を、`#` は登録済み番号または完全な名前による代替IDを更新します。名前のパターンによる選択やスクリプト関数の入口は後続の正規表現・バッファ管理・拡張へ接続します。

非同期の境界では、`Clipboard::Clipboard` と `Clipboard::Primary` を `+` と `*` へ対応させます。`Effect::ReadClipboard { request, clipboard }` の結果は `Event::ClipboardRead { request, result }` で型付きRegisterとして受け取り、その後に保留したp/Pを実行します。明示した+/*への貼り付けだけが読み取りを要求し、無名がクリップボードを指す場合はキャッシュを使います。`Event::ClipboardLost { request, clipboard }` は最後の格納IDと一致する場合だけその値を消し、古い喪失通知では新しい値を消しません。読み取り待ちの間はキーだけをキューへ残し、ResizeやI/O完了は処理します。要求IDの違う通知は無視し、新しいファイルを開く場合は古い読み取りを取消します。失敗した場合はそのキャッシュを消して古い値を貼らず、後続キーを再開します。

UTF8_STRINGとVimのUTF-8形式の値は、Vimと同様に未復号バイトもByteTextへ保持します。不正な形式ヘッダや未知のencodingは拒否し、Latin1/CP932などの型付きencodingはその文字コードから復号します。貼り付けは原バイトを保ち、マクロ実行では原80/k/bをBackspaceへ戻します。リテラルUTF-8のU+0080/k/bはその文字列を実行します。原FE/FFを実行時に挿入する場合は、Vimと同じくUnicode文字へ変換されます。

編集/ヤンクでクリップボードへ格納すると、`Effect::SetClipboard { request, clipboard, value }` を操作順に返します。完了は `Event::ClipboardWritten` で受け、失敗してもバッファの編集を取り消しません。`set_register` はI/Oを行わない事前設定APIで、クリップボードの値もローカルに保持するだけです。LinuxのX11選択所有・転送は実行ファイル側のClipboardServiceが専用ワーカーで処理し、要求を順序どおりに実行します。最初の操作まで接続せず、自己所有の間は型と矩形幅を保持します。外部へはUTF8_STRING/STRING/TEXTとVimの_VIMENC_TEXT/_VIM_TEXTを公開し、型付き形式を優先して読みます。大きな値はINCRで分割し、読取タイムアウトは3秒です。要求ごとのウィンドウを終了時に破棄して古い通知を隔離し、読み手の終了ではその転送だけを取消します。X11が利用できない場合はエラーを通知します。

Blockwiseのtextは行をLFで区切り、末尾LFは最後の空の行を表します。差分ハーネスではVimの `setreg` に行の配列を渡して、この空行を保持します。p/Pは現在行の表示桁を基準に各行へ挿入し、短い行や新しい行は空白で補います。Tabの途中ではTabを空白へ分割し、全角文字の途中では必要な空白を前置して元の文字を後ろへ残します。全角文字が画面の折り返し端に掛かる場合は、Vimの継続表示用セルも数えます。幅の補完は固定Vimのdo_putのUTF-8バイト単位の規則に合わせ、最後のコピーが行末に来る場合は末尾の補完を省きます。各行の置換と末尾の行追加を逆順のEditで1 Transactionへまとめます。カウントによる計算上の結果が符号付き32 bitの上限を超えた行は、確保する前に中止します。

大文字追記は入力元を区別します。オペレータで追記する場合、元の種類とBlockwise幅を保ち、追記内容がLinewiseならLinewiseへ変えます。結果がCharwiseなら最後と最初の行を連結し、それ以外は別の行として追加します。事前設定の `set_register` は新しい種類と幅へ切り替え、元がCharwiseで新しい値がBlockwiseでなければ行を連結します。

### ドットリピートとマクロ

- **マクロ**: `q` はマッピング解決前の原打鍵を記録します。`@` はレジスタの内容を `Macro` としてキュー先頭へ戻します。モーションが失敗したらキューの残りを破棄し、再帰マクロを止めます。
- **ドットリピート**: 変更コマンドの解決済みキー列を、Insertモード中の入力も含めて保存して再投入します。`3.` のようにカウントを与えたら元のカウントを置き換えます。

エンジンは正規化した変更CommandとInsertの生キー列を保存します。ドットは元の対象を現在位置で解決し直すため、本文の差分を貼る方式にはしません。再投入はScript/remap=falseで、打鍵したドットの開始時だけundoの区切りを作ります。`2d3w` の積は一つのカウントとして置き換え、明示レジスタ1〜8は反復ごとに次番号へ進めます。yankと対象解決の失敗は前の変更を保持し、空のInsertも新しい変更として保存します。xや読取専用レジスタによる拒否は、以前の挿入を代わりに再生しません。

カウント付きInsertは最初のEscapeで1回分の入力を固定し、残りを1回ずつ先頭へ戻します。o/Oは追加の繰返しごとに先に改行を入れます。最後のEscapeでだけNormalへ戻り、カーソルを左へ移します。`.` レジスタは拡張前の1回分を保持します。一方、`".2p` は2回分を新しいInsertとして記録し、その後の通常ドットは拡張済み入力を1回再生します。

変更対象の解決失敗や読取専用レジスタの拒否は、先頭の生成入力を破棄し、後続のTyped入力を残します。失敗したChangeの挿入テープをNormalのキーとして解釈しません。読取専用レジスタのオペレータも範囲の開始点を解決してから拒否し、Changeの場合は削除できなくてもInsertへ入ります。行ヤンクの拒否では元の列を保ちます。Yank以外の空のExclusive範囲はレジスタの検証を通らず、生成した挿入キーも破棄しません。クリップボードのPutは読込要求前に変更を記録し、ドットごとに新しい読込要求を発行します。

qの記録はTypedをキューから取得した時点で、マッピングや生成キーの実行より先に行います。Event::Inputの一括配送やI/O待機中も、qaの開始と停止を実行順に適用します。到着時にまとめて記録すると、同じバッチ内の記録開始より後のキーを失うためです。Insert/コマンド入力中のqは通常の入力で、停止qを保存から除きます。生成されたキーは記録せず、レジスタ実行中のqも記録状態を切り替えません。記録中はrecording @aを表示し、カーソルは編集位置へ保ちます。

記録先は番号・名前・無名レジスタです。停止時の保存は無名の参照先を変えず、大文字は既存の種類とBlockwise幅を保って最後の行へ追記します。キーとして記録したBackspaceと、リテラルUTF-8のU+0080/k/bはVimの内部バイト列が異なるため、本文とは別に記録由来の特殊キー位置とKey値を保持します。AltやChar制御文字と専用Keyの違いも保ち、再生時に別のキーへ変えません。Ctrl-Jは行内NUL、NULキーはK_ZEROとして区別して記録します。上書きで消し、追記では保持し、番号レジスタの移動では本文と共に移します。特殊`.`の文字列表示も、文字中のK_SPECIALバイトのエスケープを保ちます。名前付き特殊キーもNativeの3 byte/修飾付き6 byteのコードと記録位置を保持します。記録したキーコード内のLFは記録/再生用の生バイトでは維持し、本文へ貼るときだけ行内NULへ変換します。通常の構造LFと混ぜず、register()とregister_for_buffer()を分けます。UTF-8固定の内部バッファでも、記録由来の生バイトとリテラル文字は、本文への貼付、再ヤンク、undo、保存で区別を保つ必要があります。

@はレジスタ本文をMacro/remap=trueで展開し、明示カウントは同じ内容をその回数だけ投入します。@@は最後に実行を試みた有効なレジスタを使います。+/*は既存の非同期読込を待ち、後続のTyped入力より先に再生します。特殊:はコマンド入力、.は最後の挿入キーを実行し、/はVimのget_yank_registerと同様に0を実行します。%/#は実行を拒否し、_は何も投入しません。

レジスタ内のLFはNormalで希望桁を保つ下移動、CR/Enterは次行の非空白先頭への移動です。Insertではどちらも改行で、コマンド入力中はどちらも確定キーです。生成入力のExがエラーになった場合も、残りの生成入力を破棄します。左右移動は一部でも動ければ成功し、gg/G/0/^は同位置でも成功します。単語移動は行末のNULを含めてカウントと失敗を評価してからNormalの位置へ丸めます。失敗した移動、欠損した貼り付け元、未定義のNormalキーは生成入力を破棄し、後続のTypedを残します。空のxやブラックホール貼り付けはVimで成功するため、一律に停止しません。sはclと同じChangeの別名として扱います。大量・無限再生はメインループへ定期的に処理を返し、Ctrl-Cで中断できることもM2の通過条件とします。

### Visualモードとマーク

Visualモードでは、範囲の選択、選択範囲へのオペレータの適用、選択のスタイルを実装します。選択は文字単位 `v` と行単位 `V`、操作は `d`, `c`, `y`, `<Esc>` とモーションによる範囲拡張です（決定済みの既定値）。

`Mode::Visual` は開始位置と選択の種類を保持し、現在位置は従来のWindowカーソルを使います。文字選択の両端はinclusiveで、EOLは実際の改行を選択できます。ファイル末尾の仮想改行はレジスタ本文へ加えません。`iw`/`aw`は既存選択を単語・空白単位で広げ、引用符と括弧も既存範囲・方向・カウントを使って選び直します。途中で対象が不足した場合は、それまでのanchorとcursorを保持して生成入力を停止します。VisualのコマンドをNormalの別の操作へ誤配送しないよう、パーサの受付をモードで分けます。

dotは選択の表示セル幅・行数・行末指定とInsert入力を保存します。元のモーション文字列を再生すると短い行で失敗するため、新しいカーソルから同じ大きさの選択を準備し、オペレータとInsertキーは共通キューへ再投入します。Visualのdotではカウントで範囲を拡大しません。カウント付きの `v`/`V` は直前に操作した選択の種類と大きさを使い、指定したキーの種類より前の選択の種類を優先します。Escapeだけではこの再選択用の記憶を更新しません。MAXCOLと列の計算は、基準Vimで観測した32 bitの折返しと、Tab上のカーソルセルを含めて合わせます。

`<`/`>` は編集後も無効化せず、削除された範囲の先頭へ追従します。行選択の開始列0と終端MAXCOLはgetterで導出し、実際の保存位置とVisualの種類をundoノードへ保持します。`[`/`]` はundoで触れた行範囲から再計算し、行削除では元の行番号が新EOFの先に残る場合があります。これらの観測位置と、カーソル/編集のUTF-8境界検証は分けます。

選択スタイルは表示する書記素と範囲が交差するセルへ適用し、結合文字だけを対象にした場合もその表示セルを強調します。Tabの全セル、全角文字の継続セル、折り返し、選択した改行1セルを含めます。行選択は行末の残りのセルも強調します。端末では `NO_COLOR` でも見える反転属性を使い、非選択セルへの切替・描画の末尾・端末復元で解除します。

マークは `m` による小文字・大文字・数字と `[]<>"`/前位置の設定、backtickによる正確な列への移動、apostropheによる先頭の非空白への移動を実装します。小文字の位置はBufferに保存し、大文字・数字はEditorで名前からBufferIdを引き、位置の追従はそのBufferへ委ねます。別バッファへの通常移動は読み込み済みのBufferを選び、未保存の変更がある現在バッファからは移りません。オペレータは別バッファのマークを範囲にしません。Visual中に別ファイルへ移る場合は、移動前に選択を保存して終了します。

`[`/`]` は操作範囲、`.` は最後の変更、`^` はInsert終了時の位置、`"` はそのバッファを離れた位置を持ちます。既定の `"` は初期位置を維持します。`''`/二重backtickの前位置はWindowに持たせ、編集/undo中だけcoreの追従処理へ接続して取り出します。undoの保存対象は小文字とVisualの位置に限り、大文字・数字や前位置を過去の保存値へ戻しません。移動しなかったジャンプや削除された前位置は、コマンド終了時の検査で以前の値へ戻します。ジャンプリストはM4でWindowへ追加します。

Vimが本文の編集前に予約する空のundo範囲も、本文/version/変更済み状態を変えずに履歴へ記録できます。貼り付けの事前予約、空行の削除試行、空バッファの元の空行を含めた保存範囲を区別し、undoの `[]` と最後に処理した変更位置 `.` を計算します。Normalの `r` は同じTransaction経路で文字を置き換え、カウント・改行・ドット・マクロとつながり、削除レジスタを書き換えません。

## ビューと描画

描画は `Editor` の状態からセルグリッドを毎回組み立て、前回との差分だけを端末へ送ります。`render` は端末に触れないため、画面の内容をテストで直接検証できます。

対話用 `Renderer` はmessageによるscrollからの復帰時にNativeの部分再描画を再現します。global file readでは、変更範囲と元画面の行番号・行高・有効性から上端と変更行を描き、未更新セルと近似的な下端位置を保持します。変更下端に対応する表示行があれば行高差だけscrollし、なければ下側を再描画します。本文・保存内容は変えません。表示位置の移動でも残ったセルを再利用し、Nativeと同じく近似下端と更新後の下端の差で再スクロールを決めます。

Ctrl-Lは本文セルを再作成しても確定した表示位置の有効性を保ち、resize・文字幅の変更は位置も無効にします。入力中と描画前に表示位置の準備を繰り返しても確定済み位置を動かしません。通常の履歴操作では行対応をmessage消去の判定だけに使い、本文は論理描画を維持します。表示済みの履歴messageは通常の移動や文字編集でも最下行に残り、実際の行scroll・別の表示・モードや表示位置の変更で消えます。状態を持たない `render` は引き続き論理本文の全表示です。対話用Rendererでは、Enter待ちで表示済みの画面をresize時に再描画せず、端末が切り取ったセルとcursorを保持します。拡大した領域は空セルのままで、切れた全角文字も再出力しません。新しい出力やEnter待ち解除で通常の描画へ戻します。行末ちょうどの挿入カーソルは次の画面行へ進めますが、カーソルのために後続の本文行を押し下げません。

### ウィンドウとレイアウト

レイアウトはタブごとに持つN分木で、葉がウィンドウです。

```rust
pub enum Layout {
    Leaf(WindowId),
    HSplit(Vec<(Layout, Weight)>),
    VSplit(Vec<(Layout, Weight)>),
}
```

`Window` はバッファID、カーソル、`topline`、ジャンプリスト、ウィンドウローカルのオプションを持ちます。Exの例外後にVimが残す0/負の現在行は補助的なsigned contextに保持し、本文用のカーソルPosをbuffer外へ出しません。マークはバッファ側に置きます。同じバッファを複数のウィンドウで開いても、カーソルは独立し、マークは共有されます。

単一ウィンドウでは、グローバル整数の `laststatus`（`ls`、既定値1）が2のとき、本文から1行を割り当ててコマンド行の上に既定のステータス行を表示します。ファイル名と変更済み・読み取り専用の印を描き、幅が足りない場合は先頭を `<` で省略します。カーソル表示と半ページ移動は本文に割り当てた高さを使います。

### 描画パイプライン

描画前に `rv-view::ensure_cursor_visible(&mut Editor)` がWindowの `topline` と `top_screen_row`（先頭論理行内で省略する画面行数）を更新します。これにより画面より長い論理行にも対応します。幅の計算と折り返しは描画と共有し、`render(&Editor, ...)` 自体は状態を変更しません。

1. **行の折り返し計算**: ビューポートに入る論理行だけを画面行へ変換します。ファイル全体は走査しません。
2. **スタイルの合成**: 構文、カーソル行、検索、Visual選択の順に重ね、後のものを優先します。
3. **`Frame` への書き込み**: 各セルに書記素、表示幅、スタイルを入れます。
4. **差分の出力**: 前回の `Frame` と比べ、変わったセルだけを `crossterm` で出力します。

`ratatui` は使いません。Vimの画面は全面がエディタ固有の描画で、ウィジェット層の利点が小さく、全角文字のセルを自分で管理する必要があるためです。

### 文字幅と端末

画面崩れの主因は、エディタと端末で文字幅の判断が食い違うことです。次の方針で抑えます。

- **幅の計算**: `unicode-width` を基本に、`ambiwidth`（省略形`ambw`、既定`single`）で曖昧幅の文字を1セルか2セルか選びます。`double`の対象は固定Vim 8.2.3995の179区間表から生成します。`unicode-width::width_cjk`はLetterを除外するため、そのままではGreek/アクセント文字のNative幅と一致しません。結合文字の幅は加算せず、既存の通常幅を保ちます。
- **行末の全角文字**: 最終列に収まらない場合は、その列に `>` を表示して次の画面行へ送ります。幅1セルの端末では全角文字自体を `>` に置き換えて進め、バッファ内容は保持します。
- **実カーソルの位置**: 端末の実カーソルを常に論理カーソルの位置へ置きます。IMEの変換窓はこの位置に出るためです。

### 端末機能

| 機能 | 用途 | 未対応の端末では |
| --- | --- | --- |
| Synchronized output | 差分出力中のちらつきを防ぐ | 無視されるので影響なし |
| Bracketed paste | 貼り付けをマッピングやインデントから分離する | 通常の打鍵として扱う |
| Kitty keyboard protocol | `<C-i>` と `<Tab>` などを区別する | 従来のキー表現で動く |
| Focus reporting | 外部変更を照合する契機を受け取る | 保存前の照合だけが働く |

`<Esc>` とAltキー列の区別には `ttimeoutlen` を使います。待ち時間はタイマーの `Effect` で要求し、`handle` を止めません。Mainの未確定raw prefixはRootのInputStateが保持し、Engineの一意なIDでタイマーを要求します。確定済みの `Event::Key` は待機しません。従来caller向けの `Event::TerminalKey` と単体テストも保持します。`ttimeoutlen` 未指定（Vimの-1相当）では `timeoutlen`（既定1000ms）へ従います。

従来のRootはcrosstermの分類済みEscape/Altも`Event::TerminalKey`へ渡していました。別々に届くESC+文字をttimeoutlen内でAltへまとめる既存の経路は、既定Escape→160ms→コロンもAltにしてしまいます。一方、crosstermのread境界を確定境界と見なして全キーを`Event::Key`へ渡すだけでは、既存の10ms間隔Alt入力が壊れます。Engineの未確定入力APIと期限の単体検証は維持し、現在のRootは以下の単一readerで生バイト受信・termcode判定・期限を接続します。Nativeの既定termcodeと明示したAltコードを区別します。

rv-tuiのInputDecoderは、後続の接続に使う純粋なストリーム解析器です。pushはread境界を越えてbyteを保持し、登録済みtermcodeのprefixだけがneeds_timeoutを立てます。expireは期限切れの候補を解決し、残りbyteを再解析します。UTF-8の途中入力はtermcode期限と分け、確定した不正byteはInvalidByteとして保持します。finishは終端の未完了列も欠落なく返します。時計・FD・EngineのTimerIdを所有せず、呼出側が期限を調停します。通常のdefaultは不正byteを保持し、実入力ではnative_utf8を選びます。後者はNative vgetcと同じ先頭byteの宣言長を待ち、検証に失敗した列もその長さを消費して先頭byteの文字を返します。Unicode scalarを越える値の最終入力表現は残件です。

既定表は固定Vim 8.2/Linux xterm-256colorの実観測に合わせます。未知のESC+文字は別キーとして返し、Altコードはbindで明示します。候補が重なる場合は表の優先順で最初の完全一致または部分一致を採用します。部分一致の期限切れでは先頭byteを通常入力へ戻し、下位候補へフォールバックしません。Nativeのtermcode名による順序を決めてbindへ渡す責務は呼出側へ残します。KeyEventState::KEYPADで通常Home/Endとテンキー由来を区別します。Rootの現在の既定表は固定Nativeから採取した名前付き67コード（表示名52/非表示alias等15）です。Exの明示値と空値の削除指定を名前順で反映します。名前付き特殊キーはEngineのKey::Specialで2 byte識別子とNativeのmodifier mask（Shift=2、Control=4、Alt=8、Meta/T=16）を保持し、Rootはx aliasの正規化後に75変換を適用して渡します。既存の矢印表現は維持し、同じ識別子をmapの左右辺・マクロ記録/再生へ渡します。Home/End群はmap解決後に各モードで処理します。Normal/OperatorのCtrl-Homeはgg、Ctrl-Endは番号を行として解釈するinclusiveなファイル末尾移動です。Insertは専用Ctrlコードだけファイル先頭/末尾とし、Home/Endは無移動でも入力記録とundoを区切ります。CommandはCtrl-B/Eと同じ先頭/末尾移動です。他TERM/terminfo、mouseイベント、g-Home/Endやkeymodel等、他の未マップ特殊キーの標準動作や文字キーの追加modifier正規化は残件です。

入力コードの明示設定はEngineのグローバルなBTreeMapで保持します。名前はNativeと同じ2 byte、値はVec<u8>とし、コード名のunsigned順で列挙します。値の最初のNULで切り、空値も既定コードを無効にする設定として保持します。Exの`:set t_xx=...`/`<t_xx>=...`と固定Nativeのキー名・別名とShift/Control/Alt等の修飾表記・Char番号表記から設定できます。特殊キーはmodifier_keys_tableの順で一つの修飾を専用コードへ畳み込み、通常文字はShift英字・Control・Altの順に変換します。残った修飾は設定名として拒否します。修飾付きt_xxは基底コードをtermcapから必要に応じて読み込むため、最終的な修飾を拒否してもその読み込みは残ります。termcodeの`+=`/`^=`/`-=`はNativeどおり値を置換し、通常の文字列オプションの演算にしません。元の右辺を参照し、backslash/空白/Tab/Unicode/環境変数表記のbyteを勝手に変えません。

InputDecoderのset_named_codesは、既定値に続けてEngineの明示設定を渡せる名前付きテーブル入口です。同じ名前は後の値で置換し、空値は削除し、同じバイト列を持つ異なる名前は保持したまま名前順へ並べます。設定変更時の途中入力を捨てず、新しい表で再評価した結果を返します。名前付きコードの認識結果はTermcode（2 byte名と修飾子）として返し、未知のキー名も保持します。既知キーのalias/修飾子の正規化とEngineのKeyへの変換は呼出側へ残します。

裸の `t_xx` と `<t_xx>` の設定名は、`t_` に続く元の2バイトで識別する。不正UTF-8のバイトも名前と照会結果に保持し、UTF-8の文字が名前の途中で切れる場合は残りのバイトを接尾辞として検証する。括弧付きの設定では2バイトの直後に `>` を要求する。現在値の補完ではVimと同じく、2バイトで照会した上で最初の `>` を値の境界に使う。

Exで入力端末コードを代入または復元すると、全画面の再描画を要求して確定済みのコマンド行を消す。同じコマンドや後続の `|` が出した単行のオプション照会は、端末へ書き出してから全画面の再描画で消す。複数行の出力待ちとエラーは表示し、端末を持たないEditorは照会結果を呼出側へ返す。

パターン末尾の`;*X`/`*X`と`@;*X`はNativeのtermcode_star/check_termcodeに従い、修飾子がない形・数値付きの形を認識します。完全なliteral列を先に照合し、その後にパターンを照合します。数値はShift/Alt/Control/Metaへ分解し、途中の数字列は期限まで保持します。K+数字のテンキー名に対して同じliteral列の後続コードがある場合はNativeと同じ後続コードを優先します。この表はRootのOS readerへ接続します。既定以外のTERMやmouse、入力全体の対応完了へは拡大しません。

この入力コード表はRootのInputStateからInputDecoderへ接続済みです。設定済みコードはbare名または`?`で照会し、固定Vimのcanonicalキー名と17 byteの見出し欄、制御/不可視文字の表示を通常option照会の順序へ集約します。空値と未設定値はE846で拒否します。`<C-Space>`/`<Char-0>`は設定名として拒否し、`<C-@>`/`<Nul>`は受理します。固定Linux xterm-256colorの初期67コードとreset用188コードはRootからEditorへ所有して渡します。初期値は実行時の入力表、reset値は組み込みtermcap優先とローカルtermcap fallbackから得た別表で、明示overrideを初期値より優先し、空overrideは初期値を無効にします。`&`/`&vi`/`&vim`はreset表の値を明示設定し、見つからない場合はE522で既存値を保持します。既定表は設定読込前に渡し、resetは既存のInputState更新経路へ流します。Plain Editorはcallerがprofileを渡すまで両表を持ちません。追加のキー表記と他TERMのprofileは後続です。Nativeで通常の端末出力オプションとなる84個の`t_xx`は入力コードとして登録しません。既存OptionDefと入力コードを混同せず、M1のチェックを開いたまま接続を進めます。

## Ex・検索・設定

Exコマンドは宣言的な表から解決し、検索はVimパターンを自前のASTへ変換してから実行エンジンへ振り分けます。設定ファイルはExのサブセットを実行するだけで、VimLは実装しません。

### Exコマンド

1行を `範囲 + コマンド名 + ! + 引数` に分解します。コマンド表は名前と最小省略形を持ち、`:s` と `:substitute` を同じエントリへ解決します。`|` は単純に分割しません。`:g` や `:normal` は `|` を引数の一部として扱うため、分割の可否をコマンドごとに表で持ちます。

CommandDefはNativeのbang/range可否を持ち、実行handlerより前に禁止bangをE477で拒否します。禁止bangの検査では番地の数値/semicolonを先に評価し、最終境界のエラーを後にします。この検査の行以外の領域では検索/markを実行せず、範囲なしのcommandはE481、undoのOTHER領域はE16を返します。行領域の検索失敗/未設定markはE486/E20を優先し、先行照会とwrapの記録byteを保持します。端末でwrapがエラーに上書きされる場合は表示投影だけを最終行にし、記録byteを削除しません。

NoRangeのE481はbangなしでもfile option/handlerより前に報告します。read/write/wqと範囲filterは、file option解析やファイル名・shell展開より前に番地全体を評価し、境界/検索/markエラーを優先します。途中の範囲外数値で後続lookupを打ち切らず、全番地を読んだ後に境界を検査します。番地が有効で`++`の解析に失敗した場合はE474を報告し、I/O要求や途中の一時設定の適用は行いません。

`rv-ex` の構文解析はEditorやI/Oを呼ばず、数値/現在行/最終行/mark/検索とoffset、comma/semicolonを未解決のアドレスとして返します。行位置への解決と、コマンド固有のrange/bang/引数の検証は実行側の責務です。`parse_next` は一つずつ解析でき、先に成功したコマンドの後で後続の構文エラーを報告できます。`parse_line` は純粋な行全体の解析用です。 実行ファイルは `rv_ex::Executor` をEditorへ注入し、実行層が `parse_next` の一つずつの解析とengineの操作APIを接続します。保存/復元を発行した場合は残りをEx継続へ渡し、Quitでは残りを実行しません。単体で作る未注入EditorはM1の小さなファイル入口へ委ねますが、実行ファイルのコマンド入口はExパーサを使います。省略形は基準Vimのコマンド解決へ合わせ、未対応の別コマンドへ割り当てられている短縮形を流用しません。substituteのpattern/replacement、escape/Ctrl-V、mapの引用符、normalの末尾空白、readのシェル形式を保って区切りを判定します。

`:normal[!]`はキー列を`Script`由来の入力として既存キューへ渡します。`!`の有無は`remap`属性へ保持します。キューの完了アクションをキー列の後ろへ置き、途中で呼んだマクロや非同期I/Oの後に実行を終えます。未完のInsert/コマンドライン/演算子は終了させ、完了したVisualは維持します。Visual中の`u`は小文字化として処理し、通常モードのundoへ流しません。Insertを閉じると回数分の入力が生成されるため、その再入力を処理してから次の行へ進みます。範囲を指定した場合だけ各反復でその行の先頭へ移動し、行削除後も元の行番号の回数だけ続けます。範囲の全変更は一つのundoへまとめます。入力量子で制御を返し、実際のCtrl-Cでは保留キーと完了アクションをともに破棄します。マッピングのtrieとの接続はマッピング項目で検証します。

Exの `silent[!]`（最短 `sil`）は番地の前に置きます。`:silent normal!` では実行中のNormalフレームが表示設定を保持し、貼り付けの追加行数を表示せずに編集を実行します。空レジスタのE353は `silent` で表示し、`silent!` で抑えて残りのNormalキーを実行します。`:silent print` はカーソルを対象行へ移動し、出力を省きます。後続コマンドは自身の表示設定を使います。

`:silent[!] normal` から生成されたコマンド行は入力欄の表示済みセルを保持します。`silent` の単独エラーは内側の入力の最後の画面行における終了桁から描き、診断本文は元のバイトで保持します。先に `print` が実行された場合は先頭桁から診断を描きます。外側の入力が折り返した場合は、最初の入力行と入力時のスクロール量を保持し、診断と Enter 確認を表示します。診断と確認が複数行を占める場合は、その高さも画面の配置に反映します。

`silent[!]` 付きのNormalフレームから読み取り専用のバッファを編集すると、初回の変更警告を記録して編集を進め、W10の表示と待機を省きます。undoで未変更に戻してもこの記録は残り、`set readonly` を改めて適用すると次の変更で再び警告します。移動だけの操作では初回警告が保留されます。Insertの開始は、文字を入力せずに終了した場合も警告を記録します。

Normalの行結合が最終行まで達した場合は、結合前に表示したコマンド行やW10を保持します。結合対象の後ろに行がある場合は、行数の変化に伴い表示を消去します。

`silent[!]` を付けた `set`・`setlocal`・`setglobal` は設定の変更と検証を実行し、設定値や端末コードの照会・一覧は表示しません。環境変数の展開を待つ場合も、そのコマンドの残りの設定語だけに表示設定を引き継ぎます。`silent!` で設定語が失敗した場合は、それまでに適用した値を保持して次のExコマンドへ進みます。番地の使用を許さないコマンドに番地を書いた場合は、実行前にコマンド列を止めます。

ファイルを挿入する `:silent[!] read` は、ファイル名の解決後も表示設定を読込要求へ保持します。挿入、カーソル、ファイル設定、undoを通常の読込と同じ経路で更新し、ファイル報告と読み取り専用の変更警告を抑えます。`silent` は読込失敗のE484を表示して後続を止め、`silent!` はそれを抑えて後続へ進みます。無効な番地やファイルオプション、変更不可のバッファで実行前に拒否した場合、`silent!` もそこでコマンド列を止めます。逆順の番地は質問を挟まず並べ替えます。末尾への挿入と空ファイルの読込では、1行の入力表示を保持します。先行と後続に出力がある場合は、ファイル名解決や読込を挟んでも同じ出力履歴に表示します。

`:silent[!] edit` はファイル名解決、`autowriteall`、読込、`+command` に表示設定を引き継ぎます。開いたファイルの報告を抑え、先行出力と通常の再読込を保ちます。`silent` でファイルを開けなかったときは診断を表示して後続を止め、`silent!` では診断を抑えて後続へ進みます。読込に成功してから実行する `+command` には修飾子が及び、外側の `|` に続くコマンドには元の表示設定を使います。折り返した入力から `+read` が失敗したときは、読込前の画面に診断を表示して確認を待ちます。

シェル出力を挿入する `:silent[!] read !` と `:silent[!] read!` は、ファイル名展開、フィルタ準備、シェル実行、結果の適用まで表示設定を保持します。終了コードが非ゼロでも取得できた出力を通常経路で挿入します。一時ファイルには `shellredir` が指定するストリームを取り込み、パイプには標準出力を取り込みます。終了報告と読み取り専用の変更警告を抑え、取り込まれない子プロセスの標準エラーは端末へ渡します。一時出力を読めない場合に `silent` はE485と確認を表示し、先行のprintと生成元のコマンド表示を保ちます。`silent!` は診断を抑え、生成元に残った入力を進めます。

ファイルへの `:silent[!] write`、追記、`:silent[!] wq` は、ファイル名展開から保存結果まで表示設定を引き継ぎます。保存済み状態、undo、別名、強制保存の更新を通常の保存経路で行い、保存報告を抑えます。保存の拒否や失敗は `silent` で表示して後続を止め、`silent!` で抑えて後続へ進みます。番地やオプションの検証で拒否した場合は後続を止めます。逆順の番地は質問を挟まず並べ替えます。変更済みの元バッファを別名保存した `wq` が終了を拒否した場合、保存先の内容を保持して元バッファを開いた状態にします。

シェルへ書き出す `:silent[!] write !` は、番地で選んだ本文を既存の一時ファイルまたはパイプから渡し、終了報告と通常のEnter確認を抑えます。一時ファイル方式では子の標準出力と標準エラーを端末へ渡し、パイプ方式では標準エラーを渡します。シェルを起動できない場合は終了ステータスとして扱います。入力準備に失敗した場合は `silent` で診断を表示し、`silent!` では抑えます。

単独の `:silent[!] !` は子の標準出力と標準エラーを端末へ渡し、通常は変更済み警告、終了報告、Enter確認を抑えます。`autowrite` は保存後の実行にも修飾子を引き継ぎます。自動保存に失敗した場合は `silent` で診断を表示し、子の実行後に確認を待ちます。番地付きフィルタは編集画面を使い続け、子が非ゼロで終了しても取得できた出力で本文を置き換えます。捕捉されない標準エラーは端末に流れます。非ゼロ終了時や `shellredir` が `>` のときは再描画し、それ以外の成功時はコマンド入力行を保持します。シェル履歴がない場合や一時出力を読めない場合の診断は `silent!` で抑えます。

`:silent[!] global` と `vglobal` は、対象行の選択とundoのまとまりを保ち、各行のコマンドにも表示設定を引き継ぎます。暗黙のprint、検索不一致、編集件数、読み取り専用の変更警告を省き、先行出力を保持します。内側のglobalだけに付けた修飾子は、その行の実行中に適用します。`silent` で診断が出ると残りの対象行と生成入力を打ち切り、診断前までの編集を残します。`silent!` では診断を抑え、次の対象行へ進みます。

`silent[!]` 付きの `map` 系では定義、削除、スコープの消去を実行し、照会結果の表示を省きます。`silent!` はマッピング操作の診断を抑え、後続のExへ進みます。コマンド自体が受け付けない `!` は事前検査でコマンド列を止めます。通常の診断は先に出た行とともに表示します。定義時の `<silent>` 属性はマッピングの右辺を実行するときに適用します。通常の照会で一致が1行に収まる場合は、表示済みの1行の入力表示へ上書きし、右側のセルを保持します。

`silent[!]` を付けた置換は、件数、置換後の行、読み取り専用の初回変更警告を表示せず、編集とカーソル移動を実行します。確認付き置換は質問文の表示を省き、カーソルを最下段の先頭に置いて回答を待ちます。既に出た短い出力は後続の表示で上書きでき、折り返したコマンド行の表示には最初の物理行を使います。表示設定は呼び出しごとに適用し、繰り返し用の置換フラグには含めません。`silent!` は不一致などの実行時診断を抑えて後続Exへ進みます。番地、件数、引数の構文で失敗した場合はコマンド列を止めます。

`silent[!]` 付きの削除・ヤンク・複製・移動は、通常どおりに本文やレジスタを更新し、初回変更警告と関連する出力を省きます。末尾まで削除した場合は以前のコマンド表示を保ち、途中の削除では同じEx入力内の短い出力を再描画で消します。複数行の出力は確認待ちを維持します。`silent!` で移動先やレジスタなどの実行時エラーを抑えた場合は後続へ進みます。対象範囲のエラーや `nomodifiable` の事前検査で失敗した場合はコマンド列を止めます。

同じ対話Ex入力で行を削除・複製・移動してから範囲を表示すると、確認待ちの背景には編集前の本文を使います。表示する行は編集後の範囲から読みます。通常の編集で件数が `report` を超えれば件数を先に表示し、複製・移動の表示フラグで出た行も後続の出力へ渡します。確認後はメッセージでスクロールした物理行と変更範囲から再描画する位置を求めます。画面先頭へ行を挿入した場合は本文を再描画します。残った背景セルは通常のスクロールや `Ctrl-L` による再描画で更新します。読み取り専用警告から通常どおり再開する場合は、警告より前の出力、警告行、編集件数と表示フラグの出力を順に後続へ渡し、確認待ちの背景には警告中の本文を使います。

`:put[!]` は範囲の終点に対して既存のレジスタを行単位で挿入します。番地0と `!` は前方挿入です。通常の貼り付けと同じ編集とundoの処理を使い、最後の挿入行の最初の非空白へ移動します。空バッファでは既存の空行も保持します。黒穴と空文字のレジスタは空行を挿入し、未設定の通常レジスタはE353を返します。`.` は最後の挿入キーを後続のExコマンドの実行後に再生します。読み取り専用警告中のCtrl-Cは貼り付けを実行し、後続のExコマンドを取り消します。

Exの検索アドレスはengineの検索状態を使い、前方・後方、空パターンによる再利用、`wrapscan`、`ignorecase`/`smartcase`を反映します。`wrapscan`/`ws`はglobal Boolで既定値はtrueです。成功/失敗にかかわらず、新しいパターンと方向を保持します。アドレス検索自体ではカーソルを移さず、semicolonによる現在行と実際の編集/保存/読込の移動を分けます。検索の最初の隣接オフセットは先頭/末尾へ切り詰め、その後のオフセットには通常の範囲検証を行います。`Address.search_offset`はこの最初の値を、`offset`は合計値を保持します。

検索式の区切り走査は集合と引用を保ちます。後方検索の集合外の `\?` は `?` に戻して検索レジスタへ保存します。基準Vimには集合を見ないコマンド名の事前走査もあり、集合内の未引用の区切りにより検索後にコマンドエラーとなる場合があります。この事前走査と実際のアドレス解析を分け、コマンドエラーでもそれ以前の検索状態やsemicolonの効果を残します。

通常の `:read` はファイル名・行数・元バイト数を報告します。末尾への追加では報告をフッターに保持します。途中へ挿入した場合は、挿入前後で表示範囲が同じときに、行番号と実際の折返し行数から端末内スクロールの有無を判定します。端末内スクロールで消える報告以外はフッターに残します。同じEx入力の後続出力は、最初の読込前の画面を背景に使います。既存ページに戻る読込はページ末尾を報告で置き換え、確認直後は描画済みのセルを再利用します。折り返した入力に後続コマンドがある場合は、その出力が報告を引き継ぎます。

ファイル操作と範囲filterの番地は、ファイル名・shell展開より先に一度解決します。非同期の継続文字列には、解決済み範囲だけを数値の範囲として再構成して渡します。元のコマンド履歴と別に保持し、返ってきたファイル名を文字列へ埋め戻さず、再開時に検索をやり直しません。

| 分類 | MVPで実装するコマンド |
| --- | --- |
| ファイル | `:w`, `:q`, `:wq`, `:e`, `:r` |
| 編集 | `:s`, `:g`, `:v`, `:d`, `:m`, `:t`, `:y`, `:normal` |
| バッファとウィンドウ | `:b`, `:sp`, `:vs`, `:tabnew`(M3はパーサのみ、実体はM4) |
| undo | `:earlier`, `:later`, `:undolist` |
| 設定 | `:set`, `:map` 系 |
| 外部 | `:!` |

`:q`のアドレスはウィンドウ番号である。M3の単一ウィンドウでは現在/最終番号を1として、0/1とそれらになるoffsetを受理する。`;`で本文カーソルやウィンドウは移動しない。逆順の数値範囲は対話時に交換を確認し、スクリプトではE493を返す。`silent[!]`では確認を省いて交換する。範囲の`%`・mark・検索と0/1を外れる値はE16で拒否し、後置countより先に検証する。後置の正の10進countはウィンドウ数を超えても最後のウィンドウを選ぶ。0countにはE939、余分な文字にはE488を返す。範囲の失敗は後続Exを止める。`silent!`で抑止した引数エラーや未保存による終了拒否では後続Exを続ける。正常終了と強制破棄は既存のQuit経路へ渡し、後続Exを実行しない。複数ウィンドウの番号解決と選択はM4で扱う。

`:d`/`:y` は解決した半開行範囲をengineの`execute_line_operator`へ渡し、既存の行単位オペレータ、レジスタ記録、Transactionとundo範囲を使います。deleteは変更前のコンテキストを保ち、対象先頭行の非空白位置をundo用カーソルにします。yankは現在カーソルを保持します。操作マーク・変更位置はExの規則を適用し、ドット反復を新しいNormal操作で上書きしません。

引数は省略可能な書込先レジスタと正の件数です。件数は範囲の末尾行から数え直してEOFで切り詰めます。0のアドレスは先頭行として扱い、0件・強制指定・余分な引数・読取専用レジスタは拒否します。`;`による現在行の変更は後続の検証が失敗しても保持し、短い行ではカーソルを文字位置へ補正します。行数の加算はオーバーフローを検査します。クリップボードへの書込通知は後続のファイル操作/終了より先に返し、非同期Exの継続でも取りこぼしません。

範囲の `:print` は省略可能な正の件数を取り、指定時は範囲の末尾番地を開始行として数え直し、EOFで切り詰めます。`:list`、`:number`、`:#` は同じ行出力を使います。接尾の `l` と `#` は一覧表記と行番号を組み合わせます。引数や範囲の検証で失敗した場合は本文を保持して後続コマンドを止めます。

`:m` と `:t`/`:copy` は、元の行範囲と単一の移動先アドレスを解決して `transfer_lines` へ渡します。移動先は指定行の後、0はバッファの先頭です。移動先が元範囲の内部なら移動を拒否し、直前・直後なら本文と履歴を変えずにカーソルだけを移します。複写先は元範囲の内部でもよく、元テキストを先に取得して一度だけ複写します。レジスタの内容は保ち、終了時は移動/複写した最終行の非空白位置へ移ります。

移動は対象行だけを挿入・削除する一つのTransactionで扱い、間にある本文をコピーし直しません。`MarkPolicy::Move` は移動した行と間の行に付くマーク/前位置を新しい行配置へ写し、履歴には挿入・削除の行変更情報を渡します。複写は既存のLinewise挿入規則を使います。どちらもraw bytesを維持してundo/redoを行い、操作マークと変更位置をExの規則で更新します。移動先に続く`p`/`l`/`#`は現在行を表示し、その他の末尾文字は基準Vimと同様に読み捨てます。

readonlyの初回警告では、削除はregister/操作markの記録後・行保存前、移動/複写は検証後・移動先の0行保存前で待つ。解決済み範囲と後続Exを保留し、入力文字列から対象を解決し直さない。SIGINTは後続を取り消すが、複写は実行を完了する。移動だけは複写後の元行保存に失敗し、複写と移動済みmarkを残して元行を削除しない。この例外は`MoveInsert`と未報告の変更記録でundo/redoを保ち、保存前は未変更として扱う。保存すると本文の状態番号を使い、それ以前の状態へundoすれば変更済みになる。中断直後の未描画本文は、Ctrl-Lや本文編集・表示位置変更による再描画まで表示用の背景へ保持する。

`:g` は2パスで実行します。先に一致した行をマークし、次にマークされた行でコマンドを実行します。マークはバッファのマークと同じく編集に追従するので、`:g/x/d` のように行数が変わっても対象がずれません。`:g` 全体を1回のundoとしてまとめます。ただし確認付き置換でユーザーの回答を待つ場合は、Typed入力によるundo同期を行うため、確定した行ごとのundoになります。一時行印は名前付きマークやundoの保存対象とは分離し、コピー先へは複製せず、移動元の印はNativeの挿入・削除に合わせて消します。名前付きマークの移動追従とは区別します。全行削除後の空行には最後の行の未処理印が残る場合があります。入力キューの継続がNormal/マクロ/I/Oの完了を待ってから次の印を取り出します。再帰globalは全範囲指定だけを許し、現在行だけで条件を判定します。Ex実行エラーで残りを止め、実Ctrl-CやQuitでは印を破棄します。

通常のファイル操作では、引用されていない実LFと `|` から後続Exを読み、二重引用符からコメントを読み飛ばします。ファイル名の前処理では、これらの文字の直前にあるバックスラッシュを一つ除いてからパスの引用を解除します。コマンド行に実バイトとして残るCtrl-Vは直後を区切りにせず、ファイル名の一部として保持します。末尾の単独バックスラッシュも名前に含めます。`:edit +コマンド` では、空でないコマンドを終える空白を一つ消費してからファイル名と区切りを解析します。名前の解決を待つ場合も、元の後続Exと区切りを保持します。

ファイル名の絶対化は `Effect::ResolveFilename` と `Event::FilenameResolved` の要求IDで非同期に処理します。engineは元の継続文字列と入力の出所を保持してキーを待機させ、一致した応答を `ExHandler::resume_filename` へPathBufのまま渡します。パスをEx文字列として再解析しません。失敗は生成入力の残りを破棄してTyped入力を再開し、物理Ctrl-Cは保留を取り消します。I/O側は要求発行時のcwdを取得してワーカーで絶対化します。`:p` はこの経路を使い、続く文字列修飾子とファイル操作を再開します。複数展開の解決済みPathBufは元のコマンドから分離して保持します。 I/O側のExpansionRegistryは要求IDと取消tokenを管理し、ExpansionLeaseの破棄で同じtokenの登録だけを除去します。取消後に同じIDを再利用しても古い完了で新登録を消しません。管理側の破棄は全tokenを取り消します。物理Ctrl-Cは保留中のファイル名要求に対してEffect::CancelFilenameを返し、実行ループが対応するtokenへ通知します。ExpandFilenameワーカーはleaseの制御をシェル実行まで渡し、遅い応答はengineで引き続き破棄します。通常globはディレクトリ列挙と名前照合の途中にも取消と期限を確認し、エラー時は候補を部分返却しません。環境前処理からglob/シェル/出力解釈へ残り時間を渡し、後段で期限をリセットしません。ファイルシステム呼出し自体は協調的な確認の間で実行します。

ファイル名の `%` / `#` と `#番号` を展開します。番号はVim 8.2のLinux版と同じく符号付き64ビットに飽和させてから、符号付き32ビットのバッファ番号に変換します。0は代替名を参照します。番号の解析では空白と符号を認識し、入力から消費する範囲は直後のマイナス記号とその後の連続する数字で決めます。展開後、`:h`（親部分、反復可能）、`:t`（末尾部分）、`:r` / `:e`（拡張子除去・抽出、反復可能）の順で修飾子を消費します。`:e:e` は元の名前から前の拡張子まで広げます。名前先頭のドットを拡張子の区切りにはしません。一連の修飾子の最終結果が名前のない既存バッファは、`:p`と`:h`を有効に消費した場合に作業ディレクトリを展開します。名前なしのままならE499、代替バッファや指定番号が存在しなければE194を表示します。修飾子の処理結果が空なら、後続の接尾辞があっても拒否します。順序外や未認識の修飾子は後続のファイル名として残し、エスケープされた `%` / `#` は展開しません。`:p` はI/O側で絶対化し、元の表示名を保持したままBufferIdへ絶対名を関連付けます。保存の未変更判定・metadata照合・再読込はこの関連付けを参照します。`:./:~` は修飾子列をI/O側へ渡し、相対値も同一バッファの別名へ関連付けます。最終結果のホーム相対表記はファイル操作前に展開します。起動時にはcwd配下の名前をVimと同じ相対表示へ短縮します。

通常のファイル操作は `<cfile>`、`<cword>`、`<cWORD>` も展開します。`<cfile>` の切り出しはシェルと補完で共用し、`isfname`、URL、引用された空白、末尾の句読点を考慮します。`<cfile>` は既存のファイル名修飾子と、直後の `<` による拡張子の除去を使えます。語の直後の文字列はファイル名に連結します。展開で得た元バイトはそのまま保持し、変数やワイルドカードとして再走査しません。名前や語が見つからない場合はE446またはE348、名前修飾子の結果が空の場合はE500を表示し、実行を止めます。

通常のファイル名globは`**`で再帰します。`**/`の後に名前が続く場合は0階層も試し、`s**`のような要素は最初の名前を照合してから配下を再帰します。深さはVim 8.2と同じ100回の再帰呼出しで制限し、シンボリックリンクをたどります。隠し名は明示した要素だけで照合し、候補はバイト順に並べます。複数の再帰経路で生じた重複は保ち、単一ファイル選択時の候補数へ含めます。

Exのファイル名は、環境値を代入した後にglob/シェル展開の経路を再判定します。環境値に含まれる空白とタブはこの段階でエスケープし、元のコマンドの区切りとして再解析しません。環境値から現れたbrace・引用符・バッククォートも通常の展開経路で扱い、出力と候補数からファイル名を選択します。

`autowrite`（`aw`）と`autowriteall`（`awa`）は既定で無効なグローバル設定です。通常の`:!`はどちらかが有効なら現在の変更済みファイルを保存してからシェルへ進みます。`awa`は通常の`:quit`、`:edit`、`:enew`でも保存を要求します。強制`!`付きの終了と編集はその保存を省略します。行フィルタおよび`:read !`・`:write !`は自動保存の対象外です。保存要求は編集先の解決済みパスと読込指定を保持し、保存完了後に読込先へ移ります。無名またはreadonlyの変更済みバッファを終了・編集しようとするとE37を返します。割込みは後続操作を取り消し、すでに開始した保存結果は要求IDで照合します。

自動保存の書き込みが失敗した場合、`:quit`、`:edit`、`:enew`は書き込みの診断とE37を別の行に表示し、元のバッファでEnter確認を待ちます。通常の`:!`は書き込みの診断をコマンド行の表示に先立って出し、その後で子プロセスを起動します。変更済みバッファが残っていれば、既定で有効な`warn`が子の起動前に警告を表示します。`nowarn`は未保存警告を抑制します。書き込みの診断は引き続き表示します。

`:silent[!] enew` と `:silent[!] quit` は自動保存の成功報告を抑えます。`silent` で変更済みのバッファを離れられない場合は、診断を表示して後続コマンドを止めます。先行する `print` の出力は、自動保存の診断より先に表示します。`silent!` で保存が失敗した場合は、元のバッファと未保存の変更を保ち、診断を抑えて後続コマンドへ進みます。`enew` が成功し、後続の `print` が空バッファのE749を返す場合は、先行する出力と診断を切り替え前の本文に重ね、Enter確認後に新しい本文を表示します。

範囲付きの `:w` / `:wq` は `FileCommand::WriteRange` に解決済みの半開行範囲を渡します。保存snapshotは元の版と原バイトを保ち、元Bufferを変更しません。最終行を含まない範囲には末尾LFを付け、最終行を含む場合は元のendoflineを使います。現在ファイルへの部分上書きは `!` を要求し、成功時も未変更状態にはしません。全文指定だけが保存版を更新します。保存先名がなければE32、読み取り専用の現在ファイルへの非強制保存はE45、現在ファイルの非強制部分上書きはE140を返します。読み取り専用の検査を部分保存の検査より先に行い、対話時は本文カーソルを保ちます。部分保存でも現在ファイルのmetadataを更新し、次の外部変更検査に使います。保存対象の先頭・末尾行で操作マークを更新します。`:wq` は一致する版の保存成功後に終了判定を行い、未保存変更が残る場合は `!` を必要とします。`:w | q` のqは通常の未保存判定を行います。 別名への`:wq`で元bufferの変更が残る場合、書込自体の成功報告は保持し、その後にE37と元buffer名を含むE162を表示して終了と同じ行の後続コマンドを拒否します。逆順rangeの確認履歴にも成功報告と両診断をこの順で残します。

`:w >>` は現在ファイルへ、`:w >> {file}` は指定したファイルへ、通常の保存形式で範囲のバイトを追記します。既存の末尾に改行を補わず、既存ファイルにBOMを重ねません。存在しない宛先の作成には `!` が必要です。作成モードは宛先ディレクトリで適用される `umask` を反映します。所有者が書き込み専用の通常ファイルへ追記するときも、元のモードに戻してからバックアップと追記を行います。現在ファイルへの追記では外部変更の保護とmetadataの更新を適用し、本文の保存版とundoの保存番号を進めません。別名への追記は代替名を設定し、無名バッファにも現在名を付けません。失敗時は同じ行の後続を取り消します。`:wq` の引数に現れる `>>` はファイル名の一部です。

書き込み・終了・復元はengineの `FileCommand` と `Editor::execute_file_command` へ渡します。受け取ったPathBufは再度trimや構文解析をせず、既存のpending save/recover状態機械と原形式/外部変更/往復警告の保護へ委譲します。操作の拒否は `Result` のエラーで返し、Ex実行層がメッセージから成否を推測する必要をなくします。M1の仮入口も同じ操作APIを使います。 保存/復元のEffectを発行したExは、`defer_ex_after_save` で要求IDへ後続を結び付けます。保存完了までキーキューを止め、同じIDかつ成功した保存版だけで後続Exと入力を順に再開します。古い応答は待機を解かず、失敗/版不一致は後続Exと生成入力を破棄し、Typedは保持します。Quitは後続を実行せず、Typed Ctrl-CはEx継続と保存後のQuitを取り消します。発行済みの保存はそのまま完了通知まで管理します。 取消したEx要求へ結び付く逆順rangeの出力所有と保存背景は取消時に解放し、遅い正当な保存完了を取消済みの質問履歴へ追記しません。保存結果自体のmetadata/保存版反映は通常どおり行います。 `:e` は同じ操作APIの `FileCommand::Edit` へ渡し、`defer_ex_after_load` で読込要求へ後続を結び付けます。dirtyな通常読込は拒否し、強制指定で破棄します。成功時は本文・形式・未変更判定・マークを確定した後に後続Exを実行します。失敗は元のバッファを保って後続を破棄し、Ctrl-Cは読込待ちを外して遅い応答による本文の置換を防ぎます。現在ファイルの再読込は現在行の先頭非空白へ移り、別ファイルから戻る場合は保存した最終カーソル行を使います。既存の空ファイルは開始マークだけ、新規ファイルは読込操作マークなしとなります。

`:r` は解決した末尾アドレスの後へ行単位で挿入し、0は先頭への挿入とします。読込前にundo範囲を予約し、完了時のTransactionを同じ履歴へ追加します。空/失敗でも予約は残り、本文不変なら変更済み状態は立てません。無名バッファでファイル名を省略するとE32を返します。初回の読み取り専用警告が出た場合は、W10とE32を別の行に表示してEnter確認を待ちます。現在バッファの名前と形式を保持し、読込先は代替名へ設定します。読込成功後に先頭挿入行へ移動し、操作マークと変更位置を更新してから後続Exを再開します。

### 正規表現

実行エンジンはパターンの内容で選びます。

| パターン | エンジン | 対象と保証 |
| --- | --- | --- |
| 後方参照・前後のアサーション・`\%V`がない | `regex-cursor`と公開Thompson NFA | ロープを結合せず、候補探索とVimの位置条件の検証を行う。線形時間 |
| `\1`, `\@=`, `\@!`, `\@<=`, `\@<!`, `\%V` を含む | `fancy-regex`、捕捉・報告位置・結合列を含む行は共有NFAで実行を調整 | 行単位で切り出した文字列。後方参照の照合はfancy、調整役と入れ子の実行も上限を共有して打ち切り |

パーサは `\v`, `\m`, `\M`, `\V` のマジックモードを解釈し、同じASTへ変換します。 新しい検索式の初期モードは `magic` が決め、保存した式を再利用するときは保存時のモードを使います。増分検索要求は入力中のモードと前回検索のモードを保持します。置換文字列の `&` と `~` の引用は現在の `magic` に従います。次の構文は単純に写像できないため、個別に扱います。

| 構文 | 実現方法 |
| --- | --- |
| `\{-}` | 最短一致の繰り返し |
| `\c`, `\C` | `ignorecase` と `smartcase` に優先させて大文字小文字の扱いを決める |
| `\zs`, `\ze` | 全体をキャプチャし、報告する範囲だけをずらす |
| `\<`, `\>` | `iskeyword` の文字表とVimの文字種の切り替わりを保つ。変更した単一行パターンは文字クラスの前後アサーションへ展開して `fancy-regex` を使う。改行消費を含む場合はThompson NFAの位置条件を使う。既定値でもRust標準の単語境界への単純な写像では日本語や絵文字の境界を保てない |
| `\%V` | パターンの先頭と末尾だけ対応し、その位置が選択範囲内かを行内の位置アサーションで判定する。中間にあればエラーにする |

`rv-regex` の公開位置はスナップショット内のUTF-8バイト位置です。`Match` は消費した範囲と `\zs`/`\ze` による報告範囲、Vim番号のキャプチャを区別します。ロープ走査には `Snapshot::chunk_at_byte` を使い、`ropey` の型を渡しません。`regex-cursor` の既定のropey連携featureは無効にします。文字クラス内の数値指定（`\d65`、`\x41`等）、等価クラス・照合要素、改行を端点にする文字範囲は、通常の文字へ置き換えず明示的に拒否します。文字クラス内で意味を持たない引用は、Vimの既定値どおりバックスラッシュ自体も所属させます。`[\n]`は行境界、`[^\n]`は行境界を含まない文字です。パターン中の生のLFとNULはバッファ内NULを表し、エスケープした`\n`は行境界を表します。ただし`[0-9]`等の範囲表記がNativeの組み込みクラスへ認識される場合は、そのクラス内の生LF/NULも行境界へ昇格します。一般の文字クラスにはこの昇格を行いません。文字範囲はVimの内部表現（NULをコード10に置く）で順序と所属を決めてからSnapshotのNULへ戻します。POSIXの`[:space:]`も同じ内部コード規則に従ってバッファ内NULを含み、通常の`\s`は空白とtabのままにします。`[:lower:]`と`[:upper:]`は固定Vimの単純なUnicode大小文字変換による所属、`[:print:]`は既定UTF-8の印刷可能表を使います。RustのASCII POSIXや新しいUnicode属性へ置き換えず、Namedの所属はignorecase等で変えません。通常文字と一般の文字範囲のcase比較には固定VimのfoldCase同値類を使い、認識された組み込みクラスはASCIIの範囲を保ちます。smartcaseの大文字判定も固定Vimの単純な大小変換に合わせます。改行だけの文字クラスもASTのClassとして保持し、後続の`^`や先行の`$`の文脈を変えません。バックトラック上限は既定1,000,000、パーサはグループ入れ子64段・AST深さ128段を上限とし、超過はエラーにします。後方参照・アサーションと改行消費の組合せは、行単位という契約を保つためコンパイル時に拒否します。

`\%V` の選択範囲は文字の先頭バイト位置を両端含みで渡します。先頭だけに置くと、一致の末尾が選択外へ延びる場合も許します。生成した位置の後読みを実際の探索に含め、同じ開始位置の別の選択肢へバックトラックできるようにします。単なる一致後のフィルタではありません。`\<`/`\>` はCompileOptionsのKeywordSetと共有の文字種を使う。線形経路はregex-automataの公開Thompson NFAをロープ上で実行し、WordStart/WordEndと結合列の位置条件をVimの文字種で評価する。入力長に対して線形で、本文を結合しない。変更した文字表の単一行パターン、または明示的な後方参照等を伴うパターンでは、文字種ごとの前後アサーションへ展開する。単語の位置条件は現在文字とNativeの後方byte走査が返す前文字の文字種で判定する。一致全体の終端は合成文字の直前で確定しないが、文字を消費するパターンは合成文字から始められる。不正byteの後方走査では先頭の宣言長と実byte距離を検査し、不成立なら末尾byteの文字種を使う。非正規LFは文字照合用のNUL投影と分け、単語の文字表へ元の値10を渡す。ローカルオプションのUIと所有の接続はM4に残る。rawの先頭*がliteralになる場合も、ソース上で直に続く構成文字を同じ原子へまとめる。引用した演算子の*は区別し、明示的な反復は対象がなければ拒否する。再解釈したliteralの後にあるdotの原子や引用した構成文字は取り込まない。結合文字を伴うliteralと単独の結合文字は構成原子にまとめ、順序によらず先頭6個の構成文字への所属を検査する。dot・文字クラス・構成原子・物理的な行境界は、各状態が見たclenで条件と捕捉offsetを決め、最終の共有clenで入力を進める。通常は結合列全体を消費し、通常文字は途中で全体一致を終えない。原子の内部をmetaの広い候補用の式として残し、NFA実行では対応する終端へ遅延して渡す。範囲付き反復で複製された同一slotは状態ごとに終端を求め、反復0回で除去されたguardは登録しない。既定Arabic表示でのLAM＋ALEFの結合も含める。Vim NFAで通常文字が一致したときの共有ステップは、線形経路と結合列を含む非線形の行で競合する状態へ反映する。単語境界を含まない場合はmetaエンジンで広い候補を探し、その候補からNFAで検証する。構成原子や空反復を含まず、消費した候補と終端がASCIIの条件を満たす場合は、metaの範囲とcaptureをそのまま返す。本文をStringへ正規化しない。大小無視でASCIIとUnicodeが同値になる先頭文字には、固定Vimの先頭候補条件も適用する。状態が空ならbyte比較、同じ行から進行中の状態があればfold比較を許す。前の行の状態を新しい行の候補許可には使わない。Scalar/後方参照/アサーションの先行検査で状態を消す場合も、Nativeで評価前にキューへ入る状態の生存情報を保持する。この条件がある場合は完全一致候補から再開せず、元の開始位置からNFAを走査する。case無視のbare literalは固定Vimの高速経路も再現し、先頭のパターンbyte幅によるscalar途中/行外の報告終端を保持する。捕捉はMatch::captureでByteTextへ取り出し、実在する行末で打ち切る。継続検索はMatch::next_startでUTF-8境界/次行へ進める。BufferとEditのUTF-8境界契約は保つ。捕捉・\zs/\ze・結合列のいずれかを含む非線形の行は同じNFAを調整役とし、後方参照は捕捉の範囲をfancyの実キャプチャへ再現して照合する。case無視の候補は固定Native foldでも検査し、Vim/fancyが持つ同byte長の比較条件を維持する。成功した参照の状態を評価する位置と、捕捉へ書くbyte offsetを区別し、後順位の通常文字によるステップ短縮も保つ。前後アサーションは同じ行の子NFAを使い、固定Vimの失敗確率と後続の空一致判定に従って即時/遅延評価する。後読みはNativeのsplit深さ4の上限で最大byte幅を求める。結合要件を正規化する前のソース幅と、元のクラス表記を認識した幅をASTへ保持する。未知/0なら行頭から、正ならその幅だけ戻してからUTF-8境界と結合列の基底へ戻して子を探索する。不可視終端と報告位置の失敗確率50、隣接splitの1は、公開NFAへの変換で構造が変わる場合もメタデータで保持する。子は全体MATCHの終端制約を持たず、正のアサーションは番号付き捕捉をコピーし、即時評価では\zeもコピーする。遅延評価では\zeをコピーせず、\zsはいずれでもコピーしない。遅延評価の捕捉コピー順も保持する。捕捉・報告位置・結合列のいずれもない行は既存fancy経路を保つ。これらの比較成功だけで、未対応構文の拒否や正規表現全体を完了とは扱わない。

文字種の基礎はcoreの `word_class` と32 byteの `KeywordSet` で共有します。`KeywordSet::parse` は1～255の文字・10進数・範囲、`^`による除外、`@`による大小文字のあるLatin1文字、カンマ自体を解釈して順に適用します。256以上の文字を設定値へ列挙することはVimと同じく拒否し、それらの文字種は固定Vimの分類表に従います。単語文字への所属と文字種は別に扱い、空白を文字表へ含めてもその文字種は空白のままです。engineの既定単語移動もcoreの同じ分類関数を使います。この基礎APIだけで正規表現の変換やローカルオプションを実装済みとは扱いません。ローカルオプションの所有はM4に残します。

通常モードとVisualの `/`・`?` は既存の入力欄を使い、Enterで同期検索し、Escape/Ctrl-Cで取り消します。プロンプトは方向を表示し、検索入力は `:` レジスタを変更しません。`n`/`N`は保存した方向/逆方向を使い、保存方向そのものは変えません。カウント、オペレータ、Visual選択の拡張にも対応します。検索によるオペレータは番号付きレジスタを使い、通常はexclusive、`e`オフセットはinclusive、行オフセットはlinewiseです。ドット反復には、CopyなCommandとは別に入力文字列を保持して再生します。

検索入力には `s`/`b`/`e`と符号付き文字オフセット、符号付き行オフセットを使えます。文字オフセットは既定のカーソルと同じ書記素単位で構成文字全体をまたぎます。オフセットは再検索でも保持し、Exの検索アドレスで設定された最初の行オフセットも共有します。`;/次の式`や`;?次の式`は順に検索しますが、カーソルは全て成功してから移し、保存方向は最初の式、保存パターンは最後の式とします。既定のcpoptionsの検索規則に合わせ、一致を飛ばす際は一致末尾から再開します。

同期検索は一致の全配列を作らず、方向と現在位置に必要な候補だけを走査で選びます。同じ行の位置変換には行のバイト境界を再利用し、全一致ごとの行取得を避けます。線形matcherのCursorも要求された開始位置のチャンクから初期化し、開始位置より前の文脈はbacktrackで読めるようにします。`\%V`は検索時点のVisual範囲を優先し、通常モードでは保存済み範囲を使います。行単位範囲の末端は行内NUL位置まで正規化して渡します。

`hlsearch` と `incsearch` の全文走査はスナップショットを渡してワーカーで実行します。`/`, `?`, `n`, `N` と `:s` は結果が次のコマンドの前提になるので同期で実行します。

全文走査の基礎APIは `Regex::highlights` とし、本文のUTF-8バイト位置とEOFの仮想1文字を `HighlightMap` のビット集合へ記録します。100 MBの本文に約12.5 MBの固定比率で、一致ごとの配列は作りません。graphemeの一部が一致したかは `intersects` で調べます。Vimの空一致は次の1文字を塗り、行末は仮想スペースを塗ります。描画用走査ではカーソルに仮想の最終LFを追加し、実在しない次行の一致は捨てます。本文を結合・複製せず、通常の `find` の範囲契約も変えません。

このAPIは取消predicateを各検索の前後に検査し、取消では `Ok(None)`、走査エラーでは `Err` を返して途中の描画領域を公開しません。単一の `find` の途中は中断しないため、線形探索の残りの本文長と行単位matcherのバックトラック上限による待ち時間は残ります。

`hlsearch`/`hls`はglobal Bool、既定falseです。engineはイベント処理後に必要な `SearchHighlights` Effectを発行し、実行ファイルが所有する1本の `SearchService` へ渡します。実行中の要求と最新の待機要求だけを保持し、新しい要求や取消・終了で走査の取消predicateを更新します。終了時はワーカーをjoinします。スレッドをキーごとに増やしません。

応答は要求IDと、window/buffer・snapshotの版と本文共有・パターン・大小文字設定・必要なVisual範囲を照合して適用します。同じ版番号でも読込等で本文が異なれば再走査します。変更があれば以前の描画領域をすぐ隠し、古い応答・重複応答を適用しません。走査/compileエラーはコマンドのメッセージを置き換えず、その要求の強調を解除します。通常のカーソル移動だけでは再走査しません。

viewは描画中の各graphemeと行末に検索スタイルを適用します。Unicodeの継続セル、タブの全表示セル、折り返し、空一致の行末スペースを含み、Visual選択を優先します。端末では全文の一致を黒文字/黄色背景、入力中の選択した一致を白文字/赤背景で描き、次のセルと差分描画時に色をリセットします。色出力は既存crosstermのNO_COLOR設定に従います。

`incsearch`/`is`はglobal Bool、既定falseです。通常/Visualの検索入力の開始時にcursor、topline、top_screen_row、desired_columnを保存します。入力の変更は同じワーカーへ集約し、保存した位置からcount/方向/offset/連結検索を評価します。ワーカー内では `Buffer::from_snapshot` で本文と原バイトを共有する版0・独立履歴のバッファを作り、同期検索の順位付けを再利用します。全文文字列へ結合しません。同期検索の失敗は型で見つからない場合と実行エラーを区別し、診断文字列で成否を推測しません。

検索入力中のCtrl-Lは、増分検索が有効なときに最後に受理した一致の終端から次の文字と結合文字を取り込む。入力が続けて届いた場合は、ワーカーの新しい結果を待たずにその終端を使う。初回の走査で一致しなければ本文先頭を基準にし、終端が行末なら文字を追加しない。検索方向の区切りとmagicに応じた特殊文字を引用し、ignorecaseとsmartcaseが有効で検索式に大文字がない場合は小文字へ変換する。増分検索が無効な場合はCtrl-Lを検索式の入力として保持する。

プレビューは文字offsetの事前補正とeによる比較を行い、最後のoffsetの適用はEnterまで待ちます。eの前方順位比較では構成文字を含む開始文字全体のUTF-8 byte幅を使います。プレビューの開始と終端はNormal用の位置へ丸めず、行外のliteral終端だけ行末までに制限します。描画する捕捉範囲は実在するbyteまでとし、行末の仮想空白を誤って加えません。ワーカーは選択した領域と末尾位置、全文の強調ビットを返し、検索レジスタや前位置マークは更新しません。Visualでは入力前の範囲で検索し、描画時点の選択範囲で `\%V` の全文強調を再評価します。Enterでは保存した位置へ戻して同期検索し、Escape/Ctrl-C/入力欄の取消では位置と表示状態を復元して古い応答を捨てます。`hlsearch`を無効にしても入力中の選択した一致は描きます。

空のプロンプトを開いただけなら以前の全文強調を保ち、一度プレビューを始めてからパターンを全削除した場合は隠します。末尾の空選択肢やmagic指定だけの入力での全文強調抑制は、Vimのempty_pattern/skip_regexp_exの規則に従います。カウントを満たせない場合も有効な入力パターンの全文強調は保ち、選択中の一致だけを外します。プレビューの空領域は行頭では塗らず、行末ではその仮想空白を塗ります。UTF-8途中のプレビューcursorの画面位置とスクロール計測は、そのbyteを含む書記素の位置を使います。

Frameは論理的なVisual範囲と、カーソル位置の反転前のスタイルを分けて保持します。端末の `display_style` ではハードウェアカーソル直下に反転前のスタイルを描き、command lineへcursorが移った間はバッファ全体のVisualを保ちます。差分描画はcursorの移動によって旧位置と新位置の出力スタイルが変わる場合も再描画します。

`:&`は前回の置換式と置換文字列、`:~`は直近に使った検索式と前回の置換文字列を使います。flags省略時は既定へ戻し、先頭の`&` flagがある場合は前回flagsへ続けます。

`:s\/replacement/`と`:s\?replacement?`は実検索slotの式、`:s\&replacement&`は置換slotの式を再利用します。これらには新しいpattern fieldがなく、引用した区切りの直後からreplacementが始まります。閉区切りまではliteral barや引用符を後続Ex/コメントへ分けません。`r` flagはその呼出しの選択を直近の使用式へ上書きします。Editorは実検索slotと直近の使用値（`@/`）を別に保持し、新規置換で直近値を変えても実検索slotを上書きしません。検索のset/空検索/n/N/address、globalと検索registerへの代入では実検索slotを更新します。呼出時のslot選択は保存flagsへ持ち越しません。

`:s?pattern?replacement?` のパターンでは、文字クラスの外の `\?` から区切り用の引用を外してから正規表現を解釈し、検索履歴にも引用解除後の式を保存します。

再利用するパターンがない場合、選択した履歴が置換専用ならE33、実検索や直近の使用履歴ならE35を報告します。`:s\` の直後が `/`、`?`、`&` のいずれでもなければE10を報告し、置換履歴を維持します。

端末から実行した置換でパターンの取得やVimと共通の正規表現構文の検証に失敗した場合は、一次診断にE476を続けて表示し、Enterを待ちます。`e` フラグ付きの場合は一次診断を表示し、E476による確認を省きます。すでに出た置換件数の報告も順に保持します。

置換の区切りは1バイトです。複数バイト文字から始まる場合は先頭バイトを区切りとして消費し、続くバイトをパターン、置換文字列、または末尾の診断に含めます。次の区切りは文字の先頭で探します。原バイトの区切りを閉じた後に有効なフラグや後続Exがあれば通常どおり解釈します。

入力処理で引用が解決された後のCtrl-V（0x16）はパターンや置換欄のデータとして扱う。直後の区切りは通常どおり欄を閉じ、Ctrl-Vそのものを区切りに指定することもできる。置換欄のバックスラッシュによる引用は欄の境界を探す処理と実際の置換で共有する。

閉じた置換欄の後ろのLFは後続Exの区切りになる。置換欄に入ったLFは、バックスラッシュで引用された場合も、行内のNULとして保存する。保存する置換履歴には入力時のLFを保持する。`:s` の引数先頭にはLF、CR、VT、FFを区切りとして指定できる。`:&` と `:~` ではLFで後続Exを始める。

確認付き置換の`c`はy/n/a/q/lとEscape/実Ctrl-Cを扱います。受理した同一行のprefixは表示用Snapshotへ重ね、次の候補は元行で検索します。改行replacementの完成したprefix行だけはその場で挿入し、元行の名前付きmarkは最初の挿入行に残し、後続行のmarkとglobal一時行印は行数へ追従させます。Typed回答の前にundoを同期し、aは残る候補を同じgroupで処理します。q/Escapeは後続Exへ進み、実Ctrl-Cは保留継続と元行の未確定prefixを取り消します。実Ctrl-Cで行保存に失敗するNativeの空undo headerも保持し、挿入済みprefixや確定済み行とは分けます。Scriptの`:normal`が入力終端へ達した場合は暗黙Escapeで確認を終え、物理入力を待ちません。Ctrl-E/Ctrl-Yはpreview Snapshotと要求IDをEffectへ渡し、viewで折り返し行全体が画面内に残る範囲のtoplineを計算して返します。応答待ちの回答はキューへ保持し、古い要求IDの応答は破棄します。

入力した置換コマンドが折り返した場合も、質問は確認付き置換の回答待ちとして表示し、次の入力をその回答へ渡します。置換の終了時は `report` のしきい値、最後の回答の入力由来、変更行数に従って件数を表示します。`p`・`#`・`l` の行を表示するときは件数を先に出し、複数行の出力は共通の確認画面に載せます。Ctrl-Cでは後続コマンドを破棄し、件数を表示する条件では `(Interrupted)` を付けます。割り込みで行の印字が止まった場合も、件数または `Interrupted` の後に印字用の空行を置いて確認を待ちます。

グローバルのgdefault/gdは、置換のgフラグの初期値を有効にします。明示gは初期値を反転します。edcompatible/edが有効な場合は直前のg/cだけを引き継ぎ、gdefaultの初期値に優先します。明示&は保存されたフラグ全体を再利用し、カウント専用のnは確認を解除します。両設定の既定値はfalseです。

`n` は一致と一致行を集計し、本文の置換やundoの記録を行いません。固定Vimの大小無視のリテラル高速経路で報告された終端が行末を越える場合でも、一致した行で数え、置換文字列を生成しません。行の表示を指定した場合は件数の後に元のカーソル行を表示します。`:global` の各行で数えた件数は、外側の `report` に従って集計します。

単一行の置換は対象行の末尾を編集範囲の上限にします。大小無視の一致で報告された範囲が行末を越えるかUTF-8文字の途中で終わり、置換文字列が一致全体を参照する場合はE43を返します。確認付き置換では受理した時点で捕捉を検証し、エラーの前に受理した有効な置換を反映します。

`:sc` や `:sgn` は、固定Vimのコマンド名の判定に従い、`:s` にフラグを続けた繰り返し置換として扱います。`$` を使って行末を保持する状態で置換を繰り返すと、最後に置換した行の末尾へ移動します。明示的に置換欄を指定した場合は、最初の非空白文字へ移動します。確認中は一致位置を維持し、`a` で残りの確認を省いた場合は通常の繰り返し置換と同じ位置に移動します。

Normalの `&` は現在行または指定カウントの範囲を付けた `:s` として実行します。物理入力のときは実行したコマンドを履歴と `@:` に記録し、マッピングなどの生成入力では既存の履歴を保持します。`g&` は `:%s//~/&` を実行して、最後に使った検索パターンと置換フラグを使います。`~` は現在のmagicに従って評価します。

演算子に続く `g&` は、置換の開始前と終了後のカーソル位置を演算子の範囲に使います。範囲の種類と終端文字を含むかどうかは直前の移動に従い、演算子の `v`・`V` 指定も適用します。置換の確認や読み取り専用警告が終わってから、保留中の演算子を実行します。置換エラーや確認の中断も演算子へ制御を戻します。

置換文字列は `&`, `\1`〜`\9`, `\r`, `~` に対応します。 cpoptionsに/がある場合は%だけの置換欄に直前の置換文字列を使います。履歴がなければE33を返します。保存した捕捉や&は現在の一致に対して評価し、直前の文字列が空なら改行削除の行結合にも同じ規則を適用します。`\=` はVimLの式を評価する機能なので実装しません。 置換式の後ろに未消費の文字があれば、その元バイトを含むE488を報告し、直前のパターンを保ったまま置換文字列とフラグを更新します。置換履歴なしで繰り返しを指定するとE33を報告します。

### オプション

オプションは名前、省略形、スコープ、既定値を持つ宣言的な表で定義します。

`scroll`（`scr`）はウィンドウごとの整数で、NormalのCtrl-DとCtrl-Uが使います。同じウィンドウでバッファを変えても値を保持します。既定のローカル値は本文の高さの半分（最低1行）で、ローカル値に0を設定した場合や本文の高さが変わった場合に再計算します。移動キーのカウントは本文の高さまでに制限され、そのウィンドウの値だけを更新します。ローカル値に負数または本文の高さを超える値を指定すると、既定値に戻してE49を報告します。グローバル値の既定は0で、`:setglobal` は指定値を保持します。`:set` でローカル値を更新した場合は、補正後の値をグローバルにも保存します。

端末寸法を変更すると、通常の1画面行に収まる設定照会の表示を消します。`:set all&` の実行後は入力したコマンド行の表示を消します。

登録済みのオプションは、引数なしの `:set` で既定値と異なるものを、`:set all` で全項目を表示します。`:setlocal` と `:setglobal` の一覧は、バッファまたはウィンドウに値を持つ項目を対象とし、それぞれ現在値と新規用の既定値を表示します。短い項目は端末幅に応じて20桁間隔の列へ縦順に並べ、長い項目はその後に表示します。`!` を付けると同じ項目を名前順の1列で表示します。書式だけを変更した場合、個別の `modified?` と全項目表示には変更済みの状態を表示し、変更された項目だけの一覧では本文の状態を基準にします。環境変数展開後に同じコマンドを続けるときも列指定を保持します。

`:set termcap` は現在の端末出力コードと有効な入力キーのコードを2つの見出しの下に表示します。`:setlocal termcap` と `:setglobal termcap` は出力コード欄の見出しと共有の入力キー表を表示します。出力コードの短い項目は20桁間隔、入力キーは表示幅に応じて27桁間隔・40桁間隔・1列の順に並べます。`!` を付けると各表を1列で表示します。リセットと空値による入力コードの削除を反映し、共通のページャーで続行と中断を処理します。固定xterm-256colorプロファイルの `<Mouse>` はマウス報告の先頭列として一覧・照会に使います。見出しと制御文字の表示には、表示テキストのバイト範囲に属性を持たせます。出力の列結合、端末幅での折り返し、ページの前後移動に合わせて属性を引き継ぎます。固定xterm-256colorの色数に応じて、Vimと同様に見出しと制御文字の色または太字を選びます。

1画面行に収まる設定一覧のコマンド入力は、初回表示に入力行全体を残します。ページャーで先頭へ戻るときは、入力確定前に最後に描いた部分だけを当時の列へ表示します。カーソル移動はその部分を変えません。削除、補完、レジスタ入力の合図を消すときの全体再描画では、入力本文を保存します。

入力が折り返した場合は、初回の一覧をコマンド入力の画面に上書きします。見出しや項目が上書きしたセルより右には、既に描いた入力のセルが残ります。入力で画面最下行まで進んだ場合、先頭の入力行は初回の一覧で画面外に出ます。先頭ページを再表示するときは最後に描いた断片の最終行を元の列に置き、一覧の各行を保存したメッセージから描き直します。右下のセルに達して入力文字を描けなくなったときは、最後に描けた断片を保持します。幅いっぱいの出力に続く物理的な空行は、保存されたメッセージからの再表示では省きます。

一覧を表示した後に端末を縮めてページを戻す場合、保存済みの各行を現在の幅で折り返して描きます。次の保存行は元の行位置から上書きし、折り返した行の右側に残ったセルは属性を含めて保持します。全角文字の一部を上書きする場合は、その文字の残りのセルも消去します。

```rust
pub struct OptionDef {
    pub name: &'static str,
    pub short: Option<&'static str>,
    pub scope: OptionScope,   // Global | Buffer | Window
    pub expands_environment: bool, // 環境展開・ファイル名補完の属性
    pub minimum: Option<i64>, // Intの下限。下回る値は補正してエラーを返す
    pub below_minimum: BelowMinimum, // Clampは下限、Defaultは宣言した既定値へ戻す
    pub default: OptionValue, // Bool | Int | Str
}
```

`:set` の構文(`nu`, `nonu`, `nu!`, `sw=4`, `sw+=2`)はこの表から共通の処理で扱います。オプションを足すときにパーサを変更する必要はありません。

`:set`、`:setlocal`、`:setglobal` では、設定名と演算子の間に空白やタブを入れられます。代入値は演算子の直後から読みます。`:set sw = 4` は数値の代入に失敗し、診断に入力時の空白を含めます。環境変数展開後の続行にも元の入力位置を使います。

Boolは名前だけで有効化、no接頭辞で無効化、inv接頭辞または!で反転、?で照会します。Intは代入・:代入・+=・^=・-=を扱い、^=は乗算です。負号、16進/2進、全桁が0〜7の先頭0付き8進数を受理し、それ以外の先頭0付き数値は10進として解釈します。入力の範囲外はi64端へ飽和し、演算はLinux 64bit基準の折り返しを再現します。設定済みの単語は、後の単語が失敗しても戻しません。minimumを下回ったIntはbelow_minimumの方針に従って下限または宣言した既定値へ補正し、エラーにして後続を止めます。

現在のグローバル定義にはignorecase/ic、smartcase/scs、timeout/to、ttimeout（Bool）とtimeoutlen/tm、ttimeoutlen/ttm（Int）を含みます。timeoutは既定true、他のBoolはfalse、timeoutlenは1000/下限0、ttimeoutlenは-1/下限制限なしです。検索やマッピングでこれらの値を使う機能は、それぞれのM3実装へ接続します。number/nuはWindowのBool（既定false）、shiftwidth/swはBufferのIntで既定値は8です。グローバルの値は負数も設定でき、新規Bufferの初期値に引き継がれます。数値オプションを設定した後の現在のBufferでshiftwidthが負なら、通常のタブ幅8に戻してE487を報告します。`:set` でshiftwidthを指定した場合は補正後の値をグローバルにも保存します。`:set all&` 系の一括リセットは対象スコープの既定値を設定します。その他のローカルオプションはM4へ残します。ambiwidth/ambwはGlobalの文字列でsingle/doubleだけを受け付け、不正な値は以前の値を保持してエラーにします。

通常のshell展開が起動失敗または非ゼロ終了し、新規名を許す場合は元の名前へ戻します。バッククォートの同じ失敗は現在のファイル操作を省略し、`Event::FilenameExpansionSkipped`を要求ID付きで返して後続Exを再開します。取消・期限切れ・pipe等のI/O失敗はこの省略と区別し、従来どおり後続を中断します。照合済みの省略通知も一度だけ消費し、Ctrl-C後や古い要求の通知では再開しません。

現在の定義表にはグローバル文字列`shell`（省略形`sh`）を登録します。値はOsStringで保持し、I/Oを持たないEditorの既定値は`/bin/sh`です。実行ファイルは起動時の`$SHELL`を既定値として注入し、未定義時は`/bin/sh`を使います。`:set shell=...`、`:...`、`+=`、`^=`、`-=`、照会と`&`によるリセットを扱い、空白を含む値はbackslashで引用します。起動時に注入した値はリセット先にもなります。ExpandFilenameは発行時のshellを所有値として持ち、ワーカーはその値で実行します。shellcmdflag（省略形shcf、既定値-c）も同じ表で保持し、要求時の値を渡します。Unixでは空白・タブだけで引数へ分割し、引用符は文字として保ちます。先頭空白は空の第1引数、空文字は引数なしとして扱います。コマンドラインでは環境展開属性のない文字列オプションでbackslash引用されたタブを値へ渡します。shell等のファイル名補完対象ではタブをリテラルとして挿入しません。ファイル名補完は後述の独立要求経路で実装中です。shellquote/shq、shellxquote/sxq、shellxescape/sxeもグローバル文字列で、Linuxの既定値は空です。ファイル名展開ではsxqがスクリプトとリダイレクトを囲み、先頭が(なら閉じ側は)、先頭が"(なら閉じ側は)"、その他は同じ文字列を使います。sxeはsxqが(で始まる場合だけ、指定した単バイト文字の前へ^を加えます。shqはファイル名展開へ適用しません。引用時は所有する一時ディレクトリの出力ファイルを読み、成功・失敗・取消時に後始末します。その他のオプション、Buffer/Windowの値と設定ファイル読込は後続で実装します。

環境展開属性を持つ文字列オプションの通常代入は、Nativeの前処理と同様に先頭の空白・タブを除きます。現在登録している文字列オプションでは、追加・前置・除去にこの前処理を適用しません。通常代入の値が4096バイト以下の場合は環境変数とホームを一度だけ展開し、空/未定義の変数は元表記を保ちます。末尾と重複する/は一つにし、環境値に含まれる空白やraw bytesを保持します。展開結果は残りの入力を含む長さが制限に収まる場合だけ挿入し、4096バイトを超える元値は展開しません。ちょうど4096バイトの入力は最大4095バイトに制限します。

OS環境やユーザー情報を要する代入は`ExpandOption`/`OptionExpanded`で実行ファイルのワーカーへ渡し、要求IDで照合してから値を適用します。同じset内の残りの代入と照会メッセージ、後続Ex、Typed入力を順に再開します。取消や失敗では展開対象の旧値を保ち、後続Exと生成入力を破棄します。既存の展開registry/期限/プロセスグループ取消を共用します。ホームのリンクはグローバルcwdを変えずに解決し、名前付きユーザーの取得にはLinuxのgetentを使います。ライブラリはengine/rv-exからOS環境を直接読みません。

Unixのshell値は空白・タブでargvへ分解し、二重引用符を取り除き、backslashで次のバイトを引用します。単一引用符は通常の文字で、閉じていない二重引用符も末尾まで一つの引数として扱います。空の引用引数とraw bytesを保持し、shellの追加引数、shellcmdflag、scriptの順で結合して先頭を実行ファイルにします。空のshell値は起動前にエラーにします。バッククォートでは操作と後続を中断し、通常展開では警告付きの元名をファイル操作へ渡します。非空の空白だけの値はargvを生成せず、結合後のargvから実行ファイルを選びます。

Ex用の名前解決はResolved/Skipped/Warnedを区別し、警告付きのパスは`Event::FilenameExpansionWarned`で要求IDとともに渡します。現在のファイル操作は通常どおり実行し、write/readでは後続Exを止め、editでは後続を許します。wqの保存後の終了は現在の操作として保ち、警告を確認するキーを受け取ってから終了します。警告時はマクロ・Mappedの残りを破棄し、Typed入力は保持します。警告をpending I/Oへ引き継ぎ、成功時は警告を保ち、後段の失敗時はそのエラーを優先します。

警告のある行の完了時には確認待ちを設け、Enter・空白・Ctrl-Cは確認だけに使います。他の通常キーは確認後の入力として処理し、生成入力の古い末尾は使いません。editから継続したI/Oにも警告を引き継ぎます。メッセージ本文は診断だけを保持し、viewがContinue/Quitに応じた案内を加えます。editでエラー状態を解消してから後続Exが終了する場合は、以前の警告だけを理由に終了を待たせません。

警告で末尾のExを破棄した場合は、`:`レジスタの前の履歴を保ちます。要求開始時の履歴をPendingExで保持して後続のI/Oへ引き継ぐため、同じ行で先行する保存が完了していても、未実行の末尾を新しい履歴として確定しません。古いID、二重通知、Ctrl-C後の警告は操作や履歴を再開しません。従来の診断を返せないI/O APIは警告をErrで返す契約を保ち、実行ファイルは診断付きAPIを使います。

RootのEx保存入口は`preflight_file_write`で既存copyのE13とディレクトリのE17を変換より前に判定します。低レベル`save_file`/`save_file_with_hook`は既存の変換不可E213優先を保ち、その後のcopy検査とmetadata・耐久保存の保護を行います。強制directoryのE502と親不存在/書込権不足のE212は書込開始後の診断として扱います。Root内の型付き診断を`IoError`へ表示し、文字列内容からstageを推測してCoreへI/O判断を持ち込みません。既存の`FileWriteInitialized`で質問に結び付く開始名を一度だけ記録し、失敗時はその行を診断の前に残し、成功時は完了報告へ置換します。質問開始時の以前の`:`値を非同期要求へ引き継ぎ、最後のbarコマンドへ到達せずI/O失敗で停止した場合はその値を保持します。

### 設定ファイル

起動時に `~/.config/rust-vim/init.vim` を読み、Exサブセットとして論理行ごとに実行します。入力はUTF-8（先頭BOM可）とし、LF/CRLFを受け付けます。不正UTF-8はその行の診断にして後続行を続け、置換文字でコマンドを書き換えません。エラーは行番号付きで報告し、続行します。`if`〜`endif` と `function`〜`endfunction` はブロック全体を読み飛ばして報告します。条件を評価できないまま中身の行を実行すると、意図しない設定が適用されるからです。

Rootの起動controllerはEx行をScript入力として実行し、読込・保存・名前/オプション展開・normal/global・確認応答の完了を待って次行へ進みます。実行中の通常打鍵は保持し、確認付き置換や出力ページャーにはTyped応答を渡します。Ctrl-Cで残りの設定を取り消します。診断とコマンド出力は設定パス/行番号付きで集約し、起動ファイルの処理後に既存ページャーへ表示します。制御文字は可視化し、多行出力と長い行も保持します。

起動設定のファイル名と行番号は、RootがScript入力とともにEditorへ渡し、同じEx行の非同期継続が終わるまで保持します。`<sfile>` は元バイトを保った絶対パス、`<slnum>` と `<sflnum>` は設定の行番号、`<SID>` はスクリプトID、`<stack>` はパスと行番号を返します。設定パスは親ディレクトリのリンクを解決し、末尾の名前を保持します。通常のファイル操作、シェル引数とファイル名補完が同じ展開処理を使います。実行コンテキストを必要とする変数をコンテキスト外で使った場合は、変数に対応するVimの診断を表示します。

起動設定は実行直前に次の論理行を組み立てます。`cpoptions` に `C` がないときは、空白を除いた先頭がバックスラッシュの行を直前の行につなぎ、継続専用のコメント行を読み飛ばします。名前展開と診断には論理行の先頭の物理行番号を使います。後続の論理行の扱いには、その時点で有効な `cpoptions` を使います。

起動設定を実行した後に、Rootが `~/.viminfo` のファイル別マーク見出しを読みます。`-i path` で読み込むファイルを選び、`-i NONE` で読み込みを無効にします。見出しの並び順と元バイトを保ち、Ctrl-Vで引用した改行・Ctrl-Vと長い名前の継続行を復元します。取得した名前をEngineへ渡し、`#<N` で使います。VimInfoへの書き戻しや他のVimInfo項目の復元は後続です。

設定ファイルがなければ読み飛ばし、HOME未定義時も既定設定を読みません。`-u path`は指定設定を使い、`-u NONE`は設定読込を無効にします。`--`以降の先頭引数はファイル名です。設定後に先頭の起動ファイルを開きますが、設定内ですでにファイルを開いていればそのバッファを保持します。設定内の最初の行置換・行追加が未読込の起動引数を要求した場合は、読込前の空bufferから準備済みの行操作を保持し、Rootの非同期読込が完了してからLoadedの本文へその行操作を適用します。文字をLoadedの先頭へ単に挿入するのではなく、準備済み先頭行で置き換えて後続行を残し、o/Oの行追加では元の先頭行も残します。同じnormalと次の設定コマンドは読込済みの本文で再開し、undoは読込前の空bufferへ戻します。設定終了後に後続行だけを合成したり、名前とmetadataだけを結び付けたりしません。編集を伴わない場合は設定後の通常読込を行います。Core/Engineへfilesystem I/Oを入れず、metadata・codec・回復候補確認はRootが行います。 最初のInsertで読み取り専用ファイルを変更する場合は、読込報告に設定ファイルの位置とW10を続けます。直後に保存が拒否された場合は診断を追加します。

起動設定内の確認付き置換は、通常入力readerと全画面端末を開始する前にcanonical/echoの入力行を所有します。Linux canonicalの入力recordを取得し、改行または入力済み文字のVEOFで完結した回答を置換へ渡します。確認の改行を通常操作へ漏らしません。空のVEOFは即時の閉鎖とせず、Nativeと同じ連続100回の空readを上限に継続します。質問は英語の回答候補を表示し、結合文字を含む書記素を保持します。長い質問はNative既定値と同じく端末列数から1を引いた幅へ中央省略し、幅判定にはambiwidthを使います。termcap開始前のNativeは質問カーソルをUTF-8のbyte数で数えるため、表示セル幅とは別に扱います。読込報告と質問を端末幅で折り返してから、既存Viewの本文レイアウトを重ねます。初期Nativeの画面cacheは空白で、生の報告を認識しないため、本文の空白や行末側には先行表示が残ります。カーソル移動のcostが7未満ならcache上の空白を再出力し、7以上なら移動だけにします。番号欄は属性付きのセルを出力し、~の行は全体を消去します。割込みの診断とACKもこの初期経路が所有し、ACKの非空commandは既存decoderと起動入力queueを通して読込後へ引き継ぎます。改行なしの受諾では通常画面開始前にACKを所有し、画面を切り替えずraw入力だけを有効にします。確認に伴う読込報告はEngineからExisting/Newの所有値で取得します。Existingは報告を残してscrollし、Newは報告を消去してから空行をscrollします。n/q後の通常起動引数の報告は、このACKへ混ぜません。同期missing完了に備え、改行属性とACK状態はEngineへ回答を渡す前に準備します。raw入力scopeは成功/エラー/panicの終了時に元の端末属性へ戻します。確認待機中のresizeでは表示済みセルを再描画せず、実端末が切り取った表示を保持します。初期入力の処理後、通常画面へ入る前に端末サイズを再取得し、変化があればEditorと最初のFrameへ反映します。

設定中に出たfile読込報告は、初期bufferを描画する前の空画面の先頭でEnter確認し、確認後に本文を描画します。後続editは前のfile報告を置き換え、undo等の保持する結果は同じ行へ続け、確認後も本文cursorのfooterへ残します。設定の診断に付けるパス/行番号とfile報告の所有を区別します。設定内の保存は通常の保存ワーカーの完了を待ってから設定を続けます。未読込の起動引数を保存する要求はE749で拒否し、同じ読み取り専用ファイルの非強制保存ではE45を優先します。書き込み失敗は設定行の診断に戻します。保存先を開けなかった場合は、通常の保存と保存して終了する操作のそれぞれの表示位置に保存先とE212を出します。保存結果は確認後のフッターにも残します。`:wq` は保存報告を出してから終了し、後続の `:q!` は終了画面の保存報告を消します。壁時計に依存するPTY比較では両子processのtime/CLOCK_REALTIMEだけを同じ値へ固定し、入力待機・I/O期限の単調時計は進めます。NativeのNOTDONEとなるディレクトリ読込は診断と準備済み編集の継続を返し、実際の失敗と区別します。失敗・取消・readonly警告等の所有は、成功と独立に検証します。

## 拡張性

拡張機能はすべてコアの外側のcrateに置きます。ワーカーで動く構文解析とLSPは `Effect` とイベントで、同期で呼ぶExとLuaは `rv-engine` が定義する trait でコアとつながります。構文ハイライトもLSPもプラグインも、無効にしたままエディタをビルドして動かせます。

### crate構成

| crate | 責務 | 主な依存 |
| --- | --- | --- |
| `rv-core` | バッファ、編集、undo、スナップショット | `ropey`, `unicode-segmentation` |
| `rv-regex` | Vimパターンの解析と実行 | `rv-core`, `regex-cursor`, `fancy-regex` |
| `rv-engine` | `Editor`、ウィンドウとレイアウト、モード、キー解析、モーション | `rv-core`, `rv-regex` |
| `rv-ex` | Exコマンドとオプション | `rv-engine` |
| `rv-view` | `Frame` の構築と行の折り返し | `rv-engine`, `unicode-width` |
| `rv-tui` | 端末入出力と差分出力 | `rv-view`, `crossterm` |
| `rv-syntax` | tree-sitterによる構文解析 | `rv-core`, `tree-sitter` |
| `rv-lsp` | LSPのプロトコル状態 | `rv-core`, `lsp-types` |
| `rv-script` | Luaプラグイン | `rv-engine`, `mlua` |
| `rust-vim` | 実行ファイル。イベントループとワーカー | 上記すべて、`tokio` |

`tokio` は実行ファイルだけが依存します。ライブラリ側を同期のまま保てば、非同期処理なしでテストできます。

依存は上の表の向きだけで、循環させません。`rv-engine` は `rv-ex` や `rv-script` を知らないため、`ExHandler` と `ScriptHook` の trait だけを定義し、実行ファイルが実装を `Editor` の生成時に渡します。 `Editor::with_ex_handler` は `Rc<dyn ExHandler>` を受け取り、呼び出す前に所有権を複製します。ハンドラーを一時的に取り外したり可変に借りたりしないため、同期コールバックから同じEx入口へ再入できます。失敗は `Result` で返し、engineがメッセージ表示と生成入力の破棄を行います。描画は `rv-view` の関数が `&Editor` を読むだけです。`Highlights`、`LspMessage`、`LspRequest` は `rv-core` の中立な型とし、`lsp-types` との変換は `rv-lsp` の境界で行います。

### 構文ハイライト

tree-sitterでワーカー上のインクリメンタル解析を行います。`Transaction` が持つバイト範囲の変更をそのまま構文木の編集情報へ変換できます。結果はビューポートの範囲だけをハイライトへ変換し、`version` が古ければ捨てます。文法がない言語はハイライトなしで表示します。VimのsyntaxファイルはVimLに依存するため対応しません。

### LSP

`rv-lsp` は入出力を持たず、メッセージを受けて次のメッセージを返す状態機械です。サーバプロセスとの通信は実行ファイル側が担います。注意点は2つです。

- **位置のエンコード**: LSPの既定はUTF-16コードユニットです。初期化でUTF-8を優先して交渉し、合意できなければ `rv-lsp` の境界で変換します。
- **古い応答**: 要求時の `version` を記録し、応答時にバッファが進んでいれば捨てます。

### プラグイン

プラグイン言語はLuaを採用します。同期呼び出しが単純で、組み込みが容易なためです。導入はコアのイベントとAPIが安定した後のM5です。

| 案 | 利点 | 欠点 | 判断 |
| --- | --- | --- | --- |
| Lua (`mlua`) | 組み込みが容易。命令フックで打ち切れる | 静的型がない | 採用 |
| WASM | 強い隔離。言語を選ばない | API境界のシリアライズと作成の手間 | 見送り |
| VimL | 既存プラグインが使える可能性 | 処理系が大きく、細部までの互換が必要 | 不採用 |

Luaはメインスレッドで同期実行し、バッファの変更は通常と同じ `Transaction` を通します。これによりundoとドットリピートの経路が分かれません。無限ループは `mlua` の命令フックで検出して打ち切ります。フック地点は自動コマンド相当の少数に限ります(`BufRead`, `BufWrite`, `ModeChanged`, `TextChanged`)。

Neovim向けLuaプラグインとの互換は目標にしません。APIが大きく、追従がこのプロジェクトの主目的を圧迫するからです。

## Vim互換性方針

基準はCIで固定したVim 8.2.3995（追加ディストリビューションパッチなし、big機能セット）です。Arabic結合を使うため、参照には+arabicを必須とします。「互換」とは、同じ初期バッファとキー列から、この基準と同じバッファ内容とカーソル位置になることを指します。一致させない挙動は、下の表と既知の差異リストに必ず記録します。

### 互換レベル

| レベル | 対象 | 検証方法 |
| --- | --- | --- |
| 完全一致を目指す | Normal、Visual、Insertの編集、レジスタ、マクロ、undo、マーク | 差分テスト |
| 主要部分が一致 | Exコマンド、Vim正規表現、マッピング | 差分テストと単体テスト |
| 用途が同じで実装は別 | 画面表示、メッセージ文、クラッシュ復旧 | スナップショットテスト |
| 対応しない | VimL、Vimプラグイン、syntaxファイル、`:terminal`、`compatible` モード | 対象外 |

### 意図的な差異

| 項目 | Vim 8.2 | rust-vim | 理由 |
| --- | --- | --- | --- |
| 内部エンコーディング | `encoding` で変更可能 | UTF-8固定。他の文字コードは入出力時に変換 | 内部処理を単純に保つ |
| クラッシュ復旧 | スワップファイル | 独自のジャーナル | 編集単位で記録できる |
| プラグイン | VimL | Lua | 前節の通り |
| `\=` による置換 | 対応 | 対応しない | VimLを持たない |

### 書記素クラスタ

カーソル移動と `x` はUAX #29の拡張書記素クラスタを単位にします。結合文字ではVimと一致し、絵文字の一部では意図的に異なります。

| 入力 | 内容 | Vim 8.2で先頭に `x`(実測) | rust-vim |
| --- | --- | --- | --- |
| `é` | `e` + 結合アクセント | 全体を削除 | 全体を削除 |
| `が` | `か` + 結合濁点 | 全体を削除 | 全体を削除 |
| `🇯🇵` | 地域表示記号2つ | 前半だけ削除 | 全体を削除 |
| `👨‍👩` | 絵文字 + ZWJ + 絵文字 | 先頭の絵文字だけ削除 | 全体を削除 |

後の2行は既知の差異リストに入れます。Vimの挙動では、壊れた絵文字がバッファに残ります。

### 基準バージョンの扱い

差分テストの期待値は基準のVimに依存するため、バージョンをCIイメージで固定します。更新するときは差分を全件実行し、変化したケースを確認してから上げます。

## テスト戦略

互換性の最終判定は、本物のVimとの差分テストです。人が期待値を書くと、書いた人の思い込みがテストに入るからです。その他の層は、この判定を速く、壊れにくくするためにあります。

| 層 | 対象 | 道具 | 実行タイミング |
| --- | --- | --- | --- |
| 単体 | モーション、パーサ、単語分類 | `cargo test` | 毎コミット |
| ゴールデン | キー列と編集結果 | 専用DSL | 毎コミット |
| プロパティ | バッファとundoの不変条件 | `proptest` | 毎コミット |
| 差分 | Vimとの結果一致 | ptyハーネス | 毎コミット(全件は夜間) |
| 描画 | 差分出力の正しさ | `insta`, `vt100` | 毎コミット |
| ファジング | 正規表現とExのパーサ | `cargo-fuzz` | 夜間 |
| 性能 | 成功基準の数値 | `criterion` | 夜間 |
| 障害注入 | 保存時のデータ保全 | 専用ハーネス | 夜間 |

パーサのファジングは通常ビルドと分けた `fuzz/` のworkspaceで行います。nightly-2026-11-06とcargo-fuzz0.13.2を使い、`scripts/fuzz.py`が正規表現ASTとExの各targetを1800秒以上実行します。ASanとcargo-fuzz既定のdebug assertion/overflow checkを使い、構文エラーは正常な返却、panic/sanitizerエラー/深さやcapture数等の不変条件違反を失敗とします。APIが受け付けるUTF-8文字列を対象にし、最大入力16 KiB、各入力10秒、RSS上限1024 MiBを記録します。正規表現targetは同じ入力をbuffer/stringの両parserへ渡し、両方でcapture9/AST深さ128の不変条件を検証します。

初期seedは追跡して保持し、実行器ではcorpusの削除/縮小を行いません。libFuzzerが更新した実行時corpusと失敗artifactも結果と共に保存します。実行器はJSONへsource/target/lockのhash、ツール版、条件、終了コード、libFuzzer自身の実行秒数と回数を残し、短い固定入力の再現を30分の実行と混同しません。nightly jobは2targetを別jobで実行してcorpus/log/resultをartifactへ保存します。ローカル30分の成功と外部での夜間実行の確認は分けます。

### ゴールデンテスト

カーソル位置を `|` で表す小さなDSLで、編集の前後を書きます。

```rust
case("hello |world again", "dw", "hello |again");
```

このテストは `Editor` を直接動かすので、端末もVimも要りません。差分テストで見つかった不一致は、修正時にこの形式へ落として残します。

### プロパティテスト

- **バッファ**: ランダムな編集列をバッファと `String` のモデルに適用し、内容が常に一致することを確認します。
- **undo**: ランダムな編集列の後にすべてundoすると初期状態に戻り、redoすると最終状態に戻ることを確認します。
- **位置変換**: バイト、文字、書記素、表示列の変換が往復で一致することを確認します。

### Vimとの差分テスト

同じ初期バッファとキー列をrust-vimとVimに与え、バッファ内容、カーソル位置、レジスタを比較します。Vimはpty上で `vim -u NONE -N -n -i NONE` として起動し、実際に打鍵します。位置は `getpos()` の結果を `writefile()` で出力して受け取ります。

`:normal` や `vim -s` を使えば高速ですが、基準にはできません。undoの粒度が打鍵と異なるからです。実測結果は次の通りです。

| 実行方法 | `one` で `xxu` |
| --- | --- |
| ptyでの打鍵 | `ne` |
| `:normal` | `one` |
| `vim -s` | `one` |

コーパスは手書きのケースと、文法から生成したキー列の2種類です。不一致は自動で最小化して報告します。差異を許容できるのは、既知の差異リストに理由とともに載せた場合だけです。

### 描画テスト

`Frame` の内容は `insta` のスナップショットで固定します。差分出力は別に検証します。差分のエスケープ列を `vt100` に与えた画面と、全描画した画面が一致することを確認します。この比較は全角文字の上書きも含めて行います。

### 性能とデータ保全

`criterion` で成功基準の3つの数値(入力から描画までの遅延、起動時間、100 MBのファイルを開く時間)を追跡します。保存のテストは、書き込み中の各段階でプロセスを強制終了し、元ファイルが完全な状態で残ることを確認します。

## ロードマップとリスク

開発は6段階で進め、各段階の通過条件を満たしてから次へ進みます。工数の見積もりはこの文書の範囲外なので、日付は入れていません。最大のリスクはVimの細かい挙動の網羅で、最初の段階から差分テストを入れることで備えます。

&#91;embedded content: 段階と通過条件。菱形が各段階の出口で、条件の全文は下の表にある\]

### マイルストーン

| 段階 | 内容 | 通過条件 |
| --- | --- | --- |
| M0 骨格 | workspace、`Editor` のイベントループ、差分テストのハーネス | キー入力で画面が更新され、CI上でVimとの比較が1件通る |
| M1 編集可能 | バッファ、Insertモード、基本モーション、安全な保存(`:w`, `:w!`, `:q` だけの仮の入口)、文字幅の表示 | 障害注入テストを通過し、100 MBのファイルを目標内で開ける |
| M2 Vim文法 | オペレータ、テキストオブジェクト、レジスタ、`.`、マクロ、undoツリー、Visualモード、マーク | 単一バッファの編集コーパスで差分一致 |
| M3 Ex・正規表現 | Exパーサ、`rv-regex`、`:s`、`:g`、検索、マッピング、オプション、設定ファイル | MVPのExコマンドが差分一致し(`:b`, `:sp`, `:vs`, `:tabnew` の実体を除く)、パーサのファジングでクラッシュなし |
| M4 ウィンドウ | 分割、タブ、複数バッファ、ジャンプリスト、クラッシュ復旧、端末機能 | `:b`, `:sp`, `:vs`, `:tabnew` が差分一致し、描画テストを通過し、成功基準の遅延目標を満たす |
| M5 拡張 | tree-sitter、LSP、Lua | 拡張を無効にしてもビルドでき、有効でも遅延目標を満たす |

M3が終わると、検索と置換を含めて日常の編集に使える最初の版になります。M1の仮の入口はM3でExパーサに置き換えます。

### 段階ごとの機能範囲

各段階の機能は次のように割り当てます。この割り当ては実装前の仮置きで、実装の中で見直します。

| 段階 | 項目 | 内容 |
| --- | --- | --- |
| M1 | Insertの入口 | `i`, `a`, `I`, `A`, `o`, `O` |
| M1 | 基本モーション | `h`, `j`, `k`, `l`, `0`, `^`, `$`, `gg`, `G`, `w`, `b`, `e` |
| M1 | 仮のExの入口 | `:w`, `:w!`, `:q` |
| M1 | 外部変更の検出 | 保存前の照合 |
| M1 | 表示と端末 | `unicode-width` のセル幅計算、最終列の全角文字の `>`、実カーソルの位置、`ttimeoutlen` による `<Esc>` とAltキー列の区別 |
| M1 | テスト | ゴールデンテストのDSL、`proptest` によるバッファのモデル一致と位置変換の往復 |
| M2 | オペレータ | `d`, `c`, `y`, `p`, `P` と `dd`, `yy`, `cc` |
| M2 | テキストオブジェクト | `iw`, `aw`, `i"`, `a"`, `i(`, `a(` |
| M2 | undo | undoツリーと `u`, `Ctrl-R`, `g-`, `g+` |
| M2 | クリップボード | `+`, `*` の書き込みと読み取り |
| M2 | Visualとマーク | 文字単位 `v` と行単位 `V`、`d` / `c` / `y` / `<Esc>`、モーションによる範囲拡張、選択のスタイル、マークの設定と移動 |
| M3 | 検索 | `/`, `?`, `n`, `N` |
| M3 | マッピング | モード別のtrie、`timeoutlen`、`noremap` |
| M3 | undoのEx | `:earlier`, `:later`, `:undolist` |
| M3 | バッファとウィンドウのEx | `:b`, `:sp`, `:vs`, `:tabnew` のパーサ |
| M4 | バッファとウィンドウ | `:b`, `:sp`, `:vs`, `:tabnew` の実体 |
| M1 | `Window` | `topline` |
| M4 | `Window` | ジャンプリスト、ローカルオプション |
| M4 | クラッシュ復旧 | ジャーナルの書き込みと復元の提案 |
| M4 | 外部変更の検出 | フォーカス復帰時の照合 |
| M4 | 描画 | カーソル行のスタイル、構文、カーソル行、検索、Visual選択の順の合成、異常時の全描画コマンド |
| M4 | 端末機能 | Synchronized output、Bracketed pasteと `Event::Paste`、Kitty keyboard protocol、Focus reporting |

### 主なリスク

| リスク | 影響 | 対策 | 検知方法 |
| --- | --- | --- | --- |
| Vimの挙動を網羅しきれない | 例外規則が終わらず、1.0に到達しない | コーパスで範囲を定義し、外は既知の差異リストへ回す | 段階ごとの差分一致率 |
| 端末と文字幅の判断が食い違う | 画面崩れ | `ambiwidth`、異常時の全描画コマンド | 主要端末での手動確認 |
| Vim正規表現を写像しきれない | 同じパターンで一致範囲が変わる | 変換できない構文は黙って近似せずエラーにする | 正規表現の差分コーパス |
| `ropey` 2.0への移行 | API変更が波及する。`regex-cursor` は `ropey` 1.6系に依存 | `ropey` の型を `rv-core` の外へ出さない | 依存更新の定期確認 |
| 同期処理が遅延目標を超える | 入力の引っかかり | 重い処理をワーカーへ出し、ベンチマークを夜間実行 | `criterion` の推移 |

### 決定済みの既定値

- 対象OSはLinuxのみを検証する。
- Lua 5.4を `mlua` の `vendored` で組み込む。
- 基準Vimは8.2に固定する。
- Visualは文字単位 `v` と行単位 `V`。`d`, `c`, `y`, `<Esc>` とモーションによる範囲拡張に対応する。
- 矩形選択 `Ctrl-V` は1.0の範囲外。ただしBlockwiseの貼り付けは実装・検証する。
- `Window::topline` はM1。ジャンプリストとローカルオプションはM4。

### クリップボードの検証環境

`scripts/ci.sh` はXvfbとxclipを使って実デスクトップから隔離したX11試験も行います。通常の編集差分のVimは従来の `vim`、クリップボード差分は `RV_CLIPBOARD_VIM`（省略時は `vim`）を使い、Vim 8.2の+clipboard/+X11を必須とします。Dockerfileは同じ固定ソースをbig機能セット/X11有効でビルドします。非線形正規表現比較はRV_REGEX_VIM（省略時はvim）で参照を指定でき、version/pathをartifactへ残します。ホストの既定Vimが機能を持たない場合は、補助ビルドのパスをこの変数へ渡します。


### M2の生成差分と最小化

固定seed `0x5256494D2026` から、空/ASCII/Unicode/Tab/quote/parenの初期状態と事前registerを組み合わせた10,000入力を生成します。入力キュー、Normal/Visual/Insert、count、register、undo、repeat、macro、r、text object、markを10 familyへ各1,000入力ずつ含めます。本文・カーソル・従来全registerと.:/・全小文字/大文字/数字/特殊/PC markを比較します。4つの独立したptyで実行し、入力の順序で最初の失敗を報告します。seedとcanonical入力SHAも出力します。

失敗時は元入力と両実装の全状態を保存し、生成時のatomを削除して同じ不一致fieldを保つ最小入力を自動報告します。文法を壊す文字単位の削除へ暗黙に切り替えず、予算切れ・観測不能・固定suffix付き1-minimalかを報告します。元の10,000入力や比較fieldを縮小しません。nativeのEscapeには端末の無視可能なCPR応答を続け、後続O/QがSS3へ結合することと、短いtimeoutが録画macroへNopを追加することを避けます。


### ambiwidthの表示と移動への接続

EditorはAmbiwidthと端末列数をTextMetricsとして供給し、通常/Visual移動、Visualの繰返し幅、矩形貼付、:print相当のタブ展開とViewの本文描画で共有します。既存text_cells APIはsingleの互換入口です。行末に置けない2セル文字の前の`>`と折返しも同じ計算を使います。長い行のIndexは列数とambiwidthをキャッシュキーに含めます。幅変更では古い折返し内のskipを取り消して表示位置を再計算し、コマンド行のechoと診断ページャーの折返しも更新します。確認付き置換のスクロールEffectは発行時のambiwidthを所有値でRootへ渡します。


### 外部シェルの境界（通常実行を接続、残構文は後続）

`:!`の実行引数はRootの`prepare_shell_command`で組み立てます。既存ExpansionShellのshell/shcf/sxq/sxeを使い、外部コマンド用のshellquote/shqでまずcommandを囲み、その結果をsxq/sxeで囲みます。Unixのshellオプションの単語分解とshcfの分割は、ファイル名展開と同じ関数を使います。scriptと各オプションはOsStrで受け、raw bytesを失いません。この関数は実行せずCommandを返し、stdin/stdout/stderrの所有は呼出側へ残します。ファイル名展開の呼出側は従来どおりstdinを閉じます。

shellxescapeの検索対象は、Native vim_strchrと同様に正規の文字とASCIIです。不正UTF-8のescape byteは検索対象から除きますが、例えば正規UTF-8のÿは不正なcommand byte 0xffに対してエスケープを挿入できます。UTF-8の複数byteのcommand文字はエスケープ挿入の対象にしません。

rv-tuiの`Terminal::with_cooked_mode`は一時的に起動前の端末へ戻してcallbackを実行し、成功・処理失敗・panicの後にraw mode/alternate screenを再開します。子が変更したtermiosを次のraw modeの復元元へ混ぜないよう、callback前の属性を保存して戻します。stdinが端末でなければ/dev/ttyで属性を保存します。呼出側はcallback中に別の端末readerが動かないよう調停します。Rustixは既存採用版1.1.6のtermios機能をrv-tuiへ追加し、安全なAPIで属性を扱います。

通常の範囲なし`:!`ではEngineがRunShellを発行し、commandとshell関連設定を所有値で渡します。ShellDoneは要求IDが一致したときだけ一度消費し、それまで通常入力と`:normal`の生成入力を保留します。空のcommandと未引用の`!`は前回のcommandへ展開し、`\!`はリテラルへ戻します。履歴がないときは実行前にエラーにします。

`:!` と外部コマンドを使うfilter・read・writeでは、直前にバックスラッシュがあるLFをシェルに渡す。そのバックスラッシュはファイル名や履歴を展開する前に一つ除く。引用されていないLFの後ろはExの継続として、シェルまたはfilterの要求に保持する。一致する完了通知で実行を再開し、filterでは子の出力を反映してから後続Exへ進む。子の非ゼロ終了後も後続Exを実行する。

RootのMainは入力を同一スレッドのRawInputから読み、cooked callbackの間は通常の読み取りを行いません。Enter待ちも同じRawInput/InputStateを使います。従来のTerminalInputGate APIは既存caller向けに残します。子はstdin/stdout/stderrを継承します。親のSIGINT/SIGQUITは実行スコープ内だけ無視し、子のpre_execでは既定の動作へ戻します。終了後は端末を直接rawにして物理応答を待ち、Enter/Escape/Spaceを消費し、他のキーはShellDone後の編集へ渡します。端末復帰後は全画面を描き直します。headless差分driverは同じargvを実行し、出力を捕捉して終了状態を通知します。

外部コマンドのfilename前処理はrv-exで行います。`%`、`#`/`#0`とバッファ番号、既定の`<cfile>`/`<cword>`/`<cWORD>`を展開します。引用符の中でも展開し、直前にbackslashがある認識済みの記号はそのbackslashを一つ除いてliteralへ戻します。挿入したファイル名は再走査せず、含まれる`!`だけを後段の履歴展開から保護します。展開後のコマンドと履歴はOsStringで持ち、元のファイル名のraw bytesを失いません。

先頭`:p`と`:./:~/:8`は既存ModifyFilename/要求ID/継続PathBufでRootへ渡し、各応答後に再開します。先頭にチルダを含む名前は、要求時の `isfname` と `isident` を使ってホームと環境変数を展開します。ユーザー照会で名前を解決できないときは、要求時のシェル設定と作業ディレクトリを使い、既存のシェルglobにチルダ付きのユーザー名を渡します。実在する単一候補があればディレクトリ区切りも含めて採用します。制御文字・バックスラッシュ・バッククォートを含むユーザー名はこのシェル展開の対象外です。候補を得られなければ `:p` でもチルダを保持し、明示した `/.` や `/..` があれば既存ディレクトリに対して解決を試みます。名前修飾子と補完のユーザー照会・シェル展開は、既存の要求IDで取消と共通の期限を扱います。`:h/:t/:r/:e`は文字列の既存修飾子と同じbyte実装で扱います。`:S`は名前を一重引用符で囲み、設定されたシェル名の末尾部分に応じて内部の引用を調整します。fishではバックスラッシュを重ね、csh系では改行と!の前にバックスラッシュを付け、pwshでは内部の一重引用符を重ねます。シェルコマンドへの展開とファイル名補完は同じ引用処理を使います。不明な修飾子はコマンドのliteralとして残します。`<cword>`/`<cWORD>`の後の修飾子表記はNativeと同じliteralで、`<cfile>`だけは名前修飾子を消費します。既定文字クラスの語境界とfallback、filenameのURL・backslash空白・末尾の句読点を区別します。

filenameの`:s区切りpattern区切りreplacement区切り`と`:gs`は共通の修飾子pipelineで処理し、置換後は`:p/:./:~/:8/:h/:t/:r/:e`の順から修飾子を再開します。通常の名前付き`:edit`も同じpipelineを使います。区切りは先頭byteの文字値をNative UTF8文字単位で検索し、一致した区切りを1byteだけ消費します。不正な単独の高位byteを閉じ区切りとはしません。閉じ区切りが不足すればliteralとして残します。文字列置換はignorecaseだけを参照し、smartcase・検索/置換履歴・本文を変更しません。Regexの文字列モードではdot/文字集合がLFを消費でき、行頭は文字列の先頭に対して判定し、末尾は文字列末尾またはdecoded NULに対して判定します。過長NULで現在の一致の走査を止め、buffer用の次行遷移を行いません。globalの空一致の進行は元の文字境界を使うため、その後方の文字列も別の検索開始位置から扱えます。replacementのtildeはliteral、\r/\nはCR/LFを保ち、buffer用の引用/改行分割を適用しません。未一致部分のraw bytesを保持し、捕捉はNativeの文字列置換と同じ符号化を使います。Regexのparse errorはInvalid/Unsupported/Limitを型で区別します。filename置換ではInvalidだけを未置換の値と診断へ変え、後続修飾子と現在の操作を続けます。未対応構文と資源上限は拒否し、通常のbuffer検索・置換のstrictなAPIは維持します。診断は非同期filename I/O後にも再計算して保持し、Shell/filter成功・非ゼロ終了後も失いません。生成入力は破棄し、globalの次行を止め、Typed入力は保ちます。通常editはbar後続へ進み、read/writeの通常実行ではbar後続を止めます。診断付きwqは保存後にEnterで終了します。式置換\=は設計どおり明示拒否します。区切りのfirst byteをUnicode文字として探すNativeと同じ認識を行い、非ASCII区切りに対応する文字がなければ未消費literalへ残します。UTF8途中の区切りも元byteで消費し、末尾の未消費continuation byteを値へ戻して既存consumerの文字境界を保ちます。置換literalのraw80と後続の非NUL2byteは内部キー表現としてそのまま複写し、大小変換の単発状態も消費しません。captureと引用値には通常の正規化を適用し、buffer置換は従来の改行/引用処理で仕上げます。残る名前環境/構文の対応全体は未完了です。

filename前処理後にbang履歴を展開し、その実行済み文字列を保存します。別ファイルへ移動した後の`!!`でも前回挿入済みの名前を使います。空の`:!`も空のコマンドを実行して履歴に保存します。未引用の`!`で再実行できる履歴がなければE34を返します。無名の現buffer/番号bufferは、:pと:hを有効な順序で消費した場合に実cwdから展開します。名前なしと存在しないbufferを区別します。legacyの%<と#<はbasenameの最終dot（先頭dotを含む）から切り、後続の通常修飾子はliteralにします。Linuxの:8を:h群の後にも一回消費します。起動時の全ファイル引数を順に保持し、`##` で展開します。引数内の空白・バックスラッシュ・バッククォートを引用し、空白でつなぎます。通常のファイル操作とシェルでは、名前修飾子を適用した後の置換値に含まれる環境変数とチルダをRootで解決し、元のExコマンドを再開します。入力がワイルドカード展開を要求するとき、ファイル操作では名前変数から挿入した文字クラス、`*`、`?`、ブレースも展開し、引数一覧の引用を保ちます。名前変数だけの入力は元のファイル名として扱います。グロブ対象の成分に引用された正規表現構文があれば、Vimのファイルパターン変換を使います。選択、繰り返し、捕捉、逆参照、数字・空白クラス、大小文字の指定を既存の正規表現エンジンで照合します。変換時のブレース不整合はE219またはE220を返します。ファイル名変数から挿入した縦棒も、その成分でグロブを実行するときは選択として処理します。通常は前方のリテラルディレクトリ名を保ちます。`wildignorecase` によってその成分も列挙する場合は選択を評価し、`fileignorecase` が有効な場合はリテラルの成分を保ちます。入力で引用した縦棒はリテラルとして照合します。単一名として処理する場合は引数内の引用を外し、シェルには引用を保った値を渡します。補完は引用したパターンを既存の候補列挙へ渡します。`##<` は拡張子を除き、`:t` などはリテラルとして残します。引数がなければE500を表示します。ファイル履歴の `#<N` は通常のファイル操作、シェル、補完で名前を返します。添字は1から始まります。負の添字は添字から1を引いて末尾を基準にするため、`#<-1` は末尾の1つ前を指します。範囲外の参照はE684を表示し、補完では元のパターンへ戻します。残る名前環境、起動後の引数リスト管理、追加の修飾子などは後続です。

ファイル操作で入力した `~ユーザー名` は、`isfname` が許す名前を使ってLinuxのユーザー情報から解決します。ホームと後続の環境変数を展開したパスは、通常のファイル名の照合に渡します。解決できない名前は既存のシェル展開経路へ渡します。

終了診断はEngineの純粋なshell_status_messageをRootと共有します。0では診断せず、通常の非ゼロではshell returnedと数値、シグナル終了ではCommand terminatedを表示します。Unixの122はNativeと同じexec失敗の予約値として、要求時のshell名をCannot execute shellへ付けます。Rootで実際にexecが失敗した場合も同じ名前付きのエラーを通知します。完了前の設定変更が診断へ混ざらないようpending状態でもshell名を保持します。

先読み済みの入力を子へ引き渡す境界、待機画面の全表示とresize/特殊キー、filenameの残構文は未完了です。範囲filterは以下の既定tempfile経路を接続していますが、端末入力と追加の符号化境界が残ります。`:!`全体の実行が完了したとは扱いません。

### 範囲filterとシェルread/writeの既定tempfile経路

Rootのprepare_filter_commandはUnixの既定tempfile filterを組み立てます。まずcommandを括弧（fish名ではbegin/end）で囲み、` < input>output 2>&1`を付け、その結果へ既存のshq/sxq/sxeを適用します。入出力名は呼出側が用意する絶対かつshell-safeなパスです。設定付き経路は所有したshellredir/shelltempを参照し、従来APIは既定のwrapperとして維持します。%sがあればその位置へ出力名を入れ、%%はliteralの%へ変えます。%sがなければ空白・設定文字列・空白・出力名を付けます。pipeではgroupingとファイルredirectを付けません。

run_filter_commandはLinuxの/tmpに専用の0700ディレクトリを作り、受け取ったbyte列をinputへ書きます。子には通常のstdioを継承させ、script内のリダイレクトで子のstdin/stdout/stderrが通常ファイルになるようにします。stdout/stderrは同じ出力ファイルへ集めます。非ゼロ終了でも出力byteとExitStatusを返し、出力ファイルが存在しない場合は読み取りエラーとして返します。成功・失敗・読み取り後に一時ディレクトリを破棄します。

範囲付き`:!`はExで行範囲を解決し、EngineがRunFilterへsnapshot/範囲/FileOptionsと所有したcommand/設定を渡します。filenameとbang履歴は通常実行と同じ順序で展開します。空に展開されたfilter commandは実行しません。FilterDoneは要求IDとfilter種別に加え、発行時のbuffer/window/versionも照合します。完了まで通常入力と生成入力を保留し、重複・古い応答を適用しません。

Rootのrun_filter_snapshotは選択行を既定fixeol相当の末尾LF付きで符号化し、tempfileの空bufferだけは0 byteを渡します。出力は既存のfileencodings判定で復号します。0 byteの出力（ゼロ行）とLF一つ（空の1行）を区別し、bufferの元のFileOptionsは保持します。raw入力のFFが出力の再判定ではLatin1のÿになる境界もNativeで確認しました。追加のBOM/codec境界は後続です。

Engineは非ゼロ終了でも出力を範囲へ適用し、I/O失敗なら本文を保持します。CoreのMarkPolicy::Filterは対応する出力行がある元markの行・列を残し、削除分を無効化し、後続行を移動します。本文は一つのEditで更新し、undoの行記録はNativeの出力挿入→元範囲削除を表す二段階にします。同一本文でもundo nodeを作り、全削除のempty状態とglobalの元行印も更新します。操作markと変更markを設定し、cursorを出力先頭の非空白へ置きます。

mainのrun_filter_interactiveは既存の端末reader排他/cooked mode/親signal無視と子signal復元を使います。成功時は物理応答を待たず復帰し、非ゼロ終了とI/O失敗時は通常`:!`と共有のEnter待ちを行います。単一raw readerへの接続で、既定Escape→160ms後のコロンも別キーとして解決します。元の入力と保存期待を保持し、範囲filterと`:!`全体は他の残件のため開いたままにします。追加のcodec/++/UI/先読み入力境界は後続です。

### M3の代表的なローカル設定

M3の`:set nu/nonu/nu!`と`sw=4/sw+=2`を実行するため、numberとshiftwidthの所有・継承を実装します。M4のジャンプリスト、Window分割やローカルオプション全体の接続は後段のままです。OptionDefを参照するExの共通パーサは変更せず、型とscopeに従って値を更新します。

EditorのOptionsはGlobal値と新しい所有者へ渡す既定値、リセット先を持ちます。BufferIdごとの値はEngineが所有し、WindowはBufferIdごとにWindow-local値を保持します。`:set`は現在のLocal値とGlobalの新規用既定値を更新します。EngineのOptionTarget Local/Global/Both APIは更新先を分け、`global_option`は新規用既定値を返します。ファイルMVPで追加した`:setlocal`/`:setglobal`の入口も、宣言済みoptionに対してこの更新先を使います。`option<`はリセット先ではなく現在のGlobal値をコピーし、setlocalはLocal、setglobalはGlobal、setは両方を対象にします。boolのno/inv接頭辞はこの復元では無視し、他の型の接頭辞は拒否します。未宣言optionと本格的なbuffer/window管理はM4以降に残します。

設定後の最初の起動ファイルは初期バッファのLocal値を保持します。手動`:edit`が未使用の初期バッファを使う場合はGlobal値を継承します。すでに読んだバッファを再び開くとLocal値を復元します。名前だけ作った未読込バッファは初回読込時にGlobal値を継承し、初期markもそこで作ります。ファイルマークによる移動も対象バッファのWindow-local値を選びます。

number有効時は少なくとも4セル（行番号の桁数+1が大きければその幅）を番号欄へ割り当て、本文幅から差し引きます。折返しの継続行は番号欄を空白にし、先頭が隠れたtoplineの最初の表示行は番号の前の空白を`-`に置き換えます。Indexの列数、通常/Visual移動、矩形貼付、確認scrollも本文幅を使い、コマンド行と出力ページャーは端末全幅を使います。number/ambiwidth設定後は数値の希望桁を再計算し、行末指定（MAXCOL）は保持します。


### Rootのraw入力descriptor

RootのRawInputはttyのstdinをCLOEXEC付きで複製し、stdinがttyでなければ/dev/ttyを開きます。stdioの置換や端末属性の変更は行いません。read_packetはpollの待機後に指定上限で一回だけreadし、Timeout/EOF/Bytesを返します。待機のEINTRを含むI/Oエラーは呼出側へ返します。隠れたread bufferは持たず、読んだpacket・未完了termcode・期限・cooked中の読み取り停止は呼出側が管理します。

実ptyのexampleで同一descriptorをcooked child前後に使い、子の継承stdioと読取り、CLOEXEC、終了0/7、raw復帰と起動前termiosの完全復元を検証します。MainもこのRawInputを使います。通常端末のNative shellは子の実行中に親が入力を読みません。ACK後の未消費入力も同じdescriptorに残し、一括送信したEnterと後続の編集・保存を実ptyで比較します。


### Mainの入力イベント集約

Mainと明示設定付きの実pty driverはapp::runを共有します。RootのInputStateは名前付きデコーダーと確定出力を所有し、OS packetの境界でキーを確定しません。期限を必要とするprefixだけがEngineへterminal_input_timerを要求し、mapping/従来Escapeと同じ単調増加IDからSetTimerを得ます。入力・設定変更で古い期限を無効化し、期限通知のIDが現在のものと一致した場合だけexpireします。timeout/ttimeoutが両方無効なら期限を発行せず、ttimeoutlenの負値はtimeoutlenへ従います。

すでにOSで読める続きbyteは期限通知より先に処理します。これによりttimeoutlen=0でも同時に送られた完全なコードを読み取り境界で分割しません。確定したキーはEvent::Keyへ渡し、EngineでEscapeを再び待機させません。UTF-8の途中入力にはtermcode期限を発行しません。EOFは未完了のbyteをfinishで返してから閉鎖を通知します。

メインループはキーの背景readerを持たず、worker/タイマーの同一mpscと端末sizeを確認した後に最大5msのraw pollを行います。この5msはworker通知を処理するためのidle上限であり、termcodeの確定時間ではありません。現段階では一回のreadを1byteに制限し、処理済み設定を次のbyteの前に反映します。子のstdioとsignal/cooked属性の管理は既存shell実行を使い、ACKだけを同じ入力所有者へ差し替えます。


最初の:editで無名初期bufferをそのまま使う場合、現在のbuffer番号を維持し、そのbuffer自身を代替名にも記録します。起動fileとして直接openする場合には代替名を作りません。名前の有無とbufferの存在は、公開された番号/記号からのbuffer ID取得で区別します。#<正数のoldfilesが現在ない場合はエラーとし、代替名の切詰めへ混同しません。


### シェルread/writeの既定経路

`:read !command`/`:read! command`と`:write !command`は、通常filterと同じRunFilter/FilterDoneへShellIoModeを所有して渡します。Readはstdout/stderrだけを出力tempfileへ集め、stdinは端末を継承します。Writeは選択行をinput tempfileへ書き、stdout/stderrは端末へ出します。既存のfilter APIはReplaceモードのwrapperとして保持します。Writeは成功時もEnter待ち、Read/Replaceは非ゼロ終了やI/O失敗時にEnterを待ちます。global内のWriteは子ごとの待機を延期し、global終了後に同じraw reader/cooked/親signal制御で一度だけ待ちます。Rootの同じraw reader/cooked mode/signal復元を使用します。

Readは最後のアドレスの後へ挿入し、最後の新規行の先頭非空白へ移動します。tempfileのundo用cursorは最初のアドレスの列0で保存し、0番地だけはCoreのcursor_before_startとして表してundo/redo先の先頭非空白を選びます。0 byteでもundo headerを予約し、LF一つの出力とは区別します。非ゼロ終了の部分出力も適用し、I/O失敗時は元cursorへ戻します。Writeは既定で全行、指定時はその行範囲を送信し、本文/undo/保存状態/cursorを変更せず、実行前に操作markを設定します。空commandは直前履歴を繰り返さず実行しません。`r!!`のscript先頭bangは履歴展開まで保持します。既定の符号化/復号経路を共用し、++/追加codecと画面・先読み入力境界は引き続き未完了です。


### shellredirとshelltemp

shellredir/srrはGlobalの文字列、shelltemp/stmpはGlobalのBoolです。起動時shell名に基づくsrrの既定はsh系で>%s 2>&1、csh/tcshで>&、その他で>です。Nativeと同じraw先頭word/path tailで判定し、引用解除後の実行名と混同しません。runtimeのset shellでは変更せず、明示したsrrを起動時既定値で上書きしません。要求はFileOptionsとは別の所有ShellIoOptionsを持ち、発行後の設定変更に影響されません。

noshelltempはRootでstdin/stdoutを共にpipeとし、stderrを継承します。本文でも端末でも子へ入力を供給しない場合は、最初に入力パイプの書き込み端を閉じてEOFを伝えます。端末から単独のCtrl-Dがバイトとして届いた場合も入力パイプを閉じ、画面に `^D` を表示します。その表示だけでEnter待ちを開始することはありません。子の失敗や書き込みなどの通常の確認条件は引き続き適用します。入出力をnonblocking pollで同時に進め、出力を読み切ってから終了状態を返します。早期終了のEPIPEでも有用な出力を失敗へ変えません。Readはstdoutを捕捉し、Writeはstdoutを端末へ転送し、Replaceは本文byteを送ってstdoutを捕捉します。Nativeのpipeと同じく、入力は内部本文の原byteと末尾LFで、fileencoding/BOM/改行形式の再符号化をしません。出力もfileencodings判定を通さず、BOM/原byteを保持し、各行末のCRを取り除きます。tempfile側の文字コード判定は設計上の既定fileencodingsに従います。

pipeのRead/Replaceは最後のアドレス行をundo headerへ保存します。操作markの列は既存値を保持し、空Readでも変更markを設定します。0番地の空出力では先頭非空白へ移動せず列0を保ちます。Mainの既存RawInputを借用して物理入力を1 byteずつ出力待ちを挟んで送り、低レベルcallbackは未消費byteを返しますが、Mainでは固定Nativeの非GUIビルドに合わせて破棄します（Vim 8.2のui_incharで再利用する処理はFEAT_GUIの条件内）。単独のCtrl-D以外の物理入力をechoしたReadは成功時もEnter待ちへ入ります。ACKで返したキーは完了通知の後、残りの端末入力より先に再開します。一時Interruptedでは子を失敗にせず処理を継続します。shellのexec失敗はNative同様にstatus122と空出力を返し、pipe/プロセス資源のI/O失敗と分けます。Readの行入力、Write中の文字破棄、Replace後のtypeahead、SIGINT後の部分出力保存を実端末で比較します。すでにdecode済みの先読み入力の引渡しや追加の特殊キー/表示境界は引き続きM3の残件です。


### 一時fileformat指定

read/edit/write/wqの先頭にある`++ff=unix|dos|mac`と`++fileformat=`を、ファイル名とshell判定より先に解釈します。複数指定は最後の値を使います。空の `++ff=` または `++fileformat=` は先行する一時指定を解除し、読込時は通常の形式判定、保存時はバッファの形式を使います。無効値ではI/Oを発行しません。FileIoOptionsはコマンドごとの所有値で、filename解決やbar後続をまたいで漏れません。既定APIとLoadFile通知を維持し、指定付きの読込はLoadFileConfiguredでRootへ渡します。read/writeのbuffer formatは変えず、editはLoadedの指定formatを反映します。Writeの要求だけに一時formatを適用し、PendingSaveには元のbuffer formatを残します。

明示UnixはCRを本文に残し、DosはLF直前のCRを除き、Macは構造上のCRとLFを交換して行を表します。Mac保存も逆の交換を行い、原byteの由来を保ちます。末尾改行の有無は従来の設計どおり保持し、Native byte比較では既存codec比較と同じnofixeolを指定します。Vim既定の改行補完との差は別テストで双方を固定します。

Shell Read/Writeも同じ一時formatを要求へ所有します。tempfileでは復号/符号化へ適用し、pipeではNativeの内部byte経路に従い無視します。`%!++ff=...`は範囲filterのshell scriptの一部として保持します。++enc/binary/bad/read-editはこの実装と分けて継続し、ファイルMVP全体やM3のチェックをこれだけで閉じません。


### 一時encoding指定の入出力経路

FileIoOptionsはformatに加えてencodingを要求ごとに所有し、`++enc=`/`++encoding=`をfilename/shell判定の前に処理します。自動判定の既定codecはUTF8/CP932/EUC-JP/Latin1とし、明示encodingにはSJIS/MS932/Windows-31Jも対応します。既存4codecではASCII大小文字・underscoreを正規化し、8bit-/2byte-を1回除いた後、既存4codecへ解決するNativeの別名だけを正規化します。Latin1のANSI/ISO表記、CP932の932/microsoft-cp932、EUC-JPのujis/unix-jis/japanを含み、LinuxのjapanはEUC-JPとします。SJISはCP932と区別し、MS932/Windows-31JはCP932の変換と別の表示名を持ちます。任意のcanonical名はEncoding::Named(ByteText)として要求・buffer・snapshotへ所有し、名のASCII正規化は元byte上で行い、元byteをRootのLinux iconvへ渡して利用可否を解決します。環境localeは変換descriptorの寿命に限り呼出threadへ選択し、終了時に元へ戻します。process全体のlocaleは変更しません。利用不能readは空fencと内部UTF8のbad処理へfallbackし、binaryでは原byteを保ちます。新規missing bufferには要求名を残します。通常writeはE213、write!はBOMなしの内部byteへfallbackします。shellのtempfile入力は空bufferでも変換可否を検査し、write!でもforceへはしません。pipeは一時encodingを無視します。shellのUnicode builtinではUCS2を下位16bitへ、UTF16の上限外値を20bitへ折り返したsurrogate pairへ写します。通常fileの表現不可拒否とは分けます。tempfile入力でcodecを利用できない場合はE213とE482を報告します。変換失敗時はE513、Nativeのwarning、E482を報告します。どちらもMainのEnter確認へ接続します。Unicode builtinのBE既定・2/4byte BOM・surrogate/UCS値・変換suffixを別に処理し、ucs-bomはBOMに従ってcodecを選びます。read/writeはbuffer encodingを保ち、editは指定encodingを反映します。tempfileのshell入出力も同じcodecを使い、pipeは内部原byte経路を保ちます。

強制復号は不正先頭1byteを`?`にして次byteを再解釈します。Nativeのiconv EOF経路に合わせ、CP932/EUC-JPの未完suffixは出力へ追加せず、変換警告は残します。UTF8ではNative形式の完全な2〜6byte列の原byteを保持します。既存7codecではBOMを除くのはUTF8だけです。追加Unicodeでは宣言した幅とendianのBOMを除き、ucs-bomはUTF8/UTF16/UCS4のBOMを検出します。auto候補選択は従来の分岐を保ち、強制変換のために候補の判定を変えません。

復号後の論理空状態は実ファイルの長さと別に持ち、Decoded.empty_bufferとconfigured-state loaderからFileLoadedConfiguredでEngineへ渡します。物理FileMetaを空fileへ見せかけず、元APIのLoaded/FileLoadedは保ちます。改行だけの1行、BOM-only、変換結果0行を区別し、0行のshell tempfile出力もNoneとして扱います。変換警告がある元ファイルへの通常保存を拒否し、新規の別名保存は許します。既存の外部変更/既存file/強制保存の条件は維持します。

Coreの原byte文字境界と観測投影はこの経路でも使います。ex-driverのobserve_native_textはByteTextの観測用本文を返し、内部代理表現の既定dumpを変更しません。3〜6byteの非標準文字単位と非スカラー値の幅/描画は後述の経路へ接続し、正規表現/捕捉/置換への完全な接続、readonly警告時の実端末遅延や残context/typeahead境界は引き続き未完了です。今回の復号/保存byte一致をM3/ファイルMVP全体の完了へ広げません。


### Native UTF8文字単位の境界と表示

完全な原UTF8の2〜6byte形はu32の文字値と格納byte長を読み、非スカラー値も失わずに扱います。Line.raw_utf8_atは原byteの由来が連続した場合だけを対象とし、リテラルの代理Unicode文字と混同しません。境界用Ropeの疎なsource/logical範囲は長さごとの縮小量を持ち、原rope/保存byteは正規化しません。制御文字・非スカラーの境界用代理とC1制御文字も後続の結合文字を伴えます。リテラルC1の位置集合をBuffer/Snapshotへ共有し、Editの挿入・削除・座標移動で更新するため、通常の編集で全文を検索しません。貼り付けの非正規NUL判定と単語分類は同じ値を使います。

幅計算はNative値を使い、非正規ASCII制御文字の論理幅と実表示幅の区別を全長へ広げます。Nativeのutf_printable区間を使い、サロゲート等は6セルの16進表記、Unicode上限を超えるNative値は1セルとします。Cell.native_codepointは文字列で表せない先頭値だけを保持し、Cell.textの先頭置換文字は観測用の代理です。端末出力はterminal_bytesでNativeの正規形4〜6byteと後続の合成文字を出し、値の違いも差分描画で比較します。本文とレジスタの元byteへは反映しません。

byte-view-driverの既定vt100観測は維持し、--native-codepoints時だけ論理セルをu32列で返します。Native screenstringは上限外の値を不正UnicodeとしてJSONへ出すため、比較側もstr2listで数値化します。通常の端末出力はvt100で増分/全面の一致を確認し、非スカラーの実byte送信はPTYでも別に確認します。正規表現の3〜6byte/u32評価、捕捉の変換出力や追加の大小変換/filename境界は別の必須残件で、文字単位/画面の検証だけで完了させません。


### 矩形貼付けの操作mark

矩形putの]は、短行で最後の補完空白を書かなかった場合も、Nativeの予定した貼付けbyte数（省略した最後の補完を含む）までを保持します。物理本文は従来どおり末尾の余計な空白を省き、markへジャンプすると実在する最終文字へ整列します。生のmarkとジャンプ後の位置を区別し、ジャンプ後も生のmarkを保ちます。


### C1制御文字の位置変換

C1制御文字にも後続の結合文字を結び、scalar位置と書記素位置を区別します。例えばU+0080 U+0C81 Xのscalar境界2byteは保持しますが、書記素の次位置は5byteです。Unicode単体のcontrol breakを位置APIの期待にはしません。位置propertyは元の全入力とscalar roundtripを保持し、C1を同じbyte幅の通常文字へ投影した独立segmenterの全境界で往復を検証します。


### Pipeの未読typeahead回収

子プロセスへ書き込んだ物理入力も、子が読む前に終了した場合はtypeaheadへ戻します。Linux pipeのFIONREADで送信履歴を未読末尾へ絞り、子終了またはreader閉鎖後の残byteを未送信入力の前へ戻します。stdoutを先に閉じた子がstdin EOFを待つ場合はwrite側を閉じて終了を待ち、まだreaderが生きているbyteを重複して返しません。ファイル本文のpipe送信とは区別します。


### Native UTF8の検索・捕捉・文字列置換

ByteTextとSnapshotは原byteの由来がある完全な2〜6byte列をu32値と格納長で読みます。NFAはその値でdot・class・literal・合成尾を評価し、scalar guardで検査したliteralのbyte経路はcanonical UTF8で進めながら、遅延消費には元の格納座標を使います。非スカラーをFFFDと同一視しません。否定classとprintはサロゲート/Unicode上限外を区別します。ASCII開始hintの元byte条件と、bare literalの先頭だけパターンbyte幅で報告するNative経路も保持し、捕捉は元byte範囲から取得します。

大小無視の後方参照は原byte予算が同じ範囲でNative値をfoldし、不完全な原byte列は既存経路へ渡します。捕捉の置換出力は2〜6byteの値をNativeのcanonical byteへ再符号化し、固定大小変換表を適用します。これは一般の編集で元byteを保持する方針と区別します。制御値の後処理、非スカラーの元値も保持します。bufferと文字列モードでは原value10のliteral条件を区別します。filenameの連続空一致はutfc_ptr2lenと同じ文字本体/合成尾/LAM-ALEFの長さで進み、単に代理Unicode scalarを一つずつ飛ばしません。

差分比較のcursor_startはNative cursor()が合成文字上の指定位置を基底へ戻す操作だけを再現し、直接Regex.findの開始位置契約や旧比較の条件を変更しません。全状態比較はobserve_native_codepoints/native_codepoints指定時にu32本文を採取して非スカラーのJSON誤変換を防ぎます。既定dumpと文字列による既存観測は保ちます。一般のVisual小文字化に残る3〜6byteのASCII先頭書換え等は別の必須残件で、捕捉のcanonical化成功へ振り替えません。

### コマンド所有の不正byte処理

`FileIoOptions::bad_char` は `++bad=keep` / `drop` / ASCII1byteまたは原byte 80〜BF・FE・FFの置換値を要求ごとに所有します。keep/dropの値は大小文字を区別せず、空値・複数byteの文字・未知の値はI/O前に拒否します。非ASCIIの1byteを指定する場合はcommandの元byteを使い、C0〜FDの単独lead byteや正規UTF8の複数byte文字は拒否します。後の同種指定を優先します。readは元bufferのencoding/formatを保ち、editは読込結果を反映します。writeは指定を検証した後、符号化には使いません。shellのtempfileは指定の復号を使い、pipeは従来の内部原byte経路を使います。

UTF8/CP932/EUC-JPの非ASCII置換値は原byteのまま保持します。Unicode surrogateの変換では既存の文字値への置換を維持し、UTF16LEの不正surrogateで80/FFを指定した場合はそれぞれU+0080/U+00FFになります。

UTF8のkeepは不正byteを保持して変換警告を設定せず、drop/置換は各不正byteへ適用して警告を残します。自動判定で別codecへ再試行する条件はbad指定によって変えません。受理済みUTF8の不完全な末尾には指定を適用します。CP932/EUC-JPでは1byteずつ不正byteを処理し、未完のEOF suffixはkeepだけが原byteとして保持し、その他は捨てます。keepでも変換警告を残し、非UTF8保存で表現できなければ元ファイルへ触れず拒否します。空ファイルの既定endoflineによる見かけのLFは往復警告の理由にしません。

Nativeのreadonlyと本実装の往復警告は観測を分けます。Nativeが変換errorを報告しなくても、非UTF8の再符号化で実byteが変われば既定の往復検査で上書きを保護します。Nativeが変換失敗時に空/部分targetを作る場合も、本実装は事前の符号化失敗で書込を開始しません。差分テストはNativeのerrorと保存byteを両方記録し、この既存の保存保護規則を独立に検証します。

### read ++edit の設定所有

`FileIoOptions::read_edit` は `:read ++edit` の要求に所有させ、成功した読込のencoding/format/endofline/bomを現在bufferへ反映します。名前・mtime・recovery・既存の変換警告は元fileのものを保ちます。無名/未load bufferの設定はFileOptionsのfallback mapに持ち、ロード済みのBufferFileと同時には保持しません。保存とshell入力は同じfile_options getterを使い、名前のないbufferに架空のfile metadataを作りません。

I/O側はNativeのopen前検査の後、既定または指定fileformatをFileReadInitializedで通知します。Engineはrequestとread用途を確認してformatだけを更新します。この段階を通ったmissing/permission失敗ではformat更新が残り、directoryや不許可のcharacter deviceでは更新しません。成功した応答で残りのdecode設定を採用します。完了・失敗・取消後の遅い通知は無視します。通常名のcharacter deviceは読込を拒否し、Nativeが許す/dev/fd/数字（単独0/1/2を除く）だけを例外とします。

Shellのtempfile readは任意のdecode設定をFilterResultへ返し、matching requestの++editだけへ反映します。pipeは内部byte経路を維持して設定を採用しません。空出力/BOMだけでもtempfileの設定は反映します。writeの++editは構文として消費し、buffer設定を変えません。Nativeと同じく++editの後は空白なしのfilename/!も許します。

### binaryの要求とbuffer設定

`binary`/`bin`は既存のBuffer-scoped OptionDefで所有する。`:set`は現在のlocalとglobal、`:setlocal`はlocal、`:setglobal`はglobalを更新する。新しいedit先はglobal、同じ既存fileの再読込はそのbufferのlocalから要求を作る。`FileIoOptions.binary: Option<bool>`は明示された`++bin/++binary/++nobin/++nobinary`（binary部分は最小3文字）だけを保持し、継承値は`default_binary`へsnapshotする。lexerと実行側は同じprefix判定を使い、直後のfilename/!shell/bar/commentを残す。読込のopen前初期化通知は要求IDを検査し、対象file種別の検査後に明示binaryを現在のbufferへ適用する。通常editは成功した先のbufferへ反映し、既存の失敗時buffer保護を維持する。

binaryの自動読込は変換せず、空fencを`Encoding::Internal`で表す。BOMと不正byteは本文に保持し、既定改行はUnix。明示されたencoding/ffは別々に優先する。binaryと明示UTF8の組合せもBOM除去/UTF8修復を行わず、明示legacy codecは変換する。新規のmissing fileは明示codecがなければ空fencから始める。

保存要求の`WriteOptions.binary`は一時的な有効値であり、元buffer設定へ書き戻さない。formatは要求作成時に「明示ff、binaryのUnix、元buffer ff」の順に解決する。binaryはformatにかかわらずBOMを抑制する。非binaryでもBOMを出すcodecはUTF8/Internalだけとする。`:read`で末尾改行を欠いた行番号は`endofline`と別に記録し、binaryの範囲保存でその最終行と一致すると改行を抑制する。この記録は普通の編集/undoで行追従せず、次のreadで初期化し、writeの開始通知で消去する（directory/既存copy/readonly等の事前拒否では保持する）。filterの出力は削除後の位置へ変換して記録する。

tempfile shellでは明示binary/codec/ffを読込・保存に適用し、readの明示binaryを保持する。pipeは明示++設定を無視し、buffer-local binaryが有効なときだけ末尾CRを本文へ残す。pipeの改行欠落は同じ行記録へ伝える。tempfile入力は行末記録を要求snapshotへ移して消費するため、shell起動失敗でも古い行記録を残さない。pipe writeは消費しない。

バッファローカルの `expandtab`/`et` は既定でfalse。挿入モードの通常Tabは、本文の仮想列から次の既定8列境界までの空白を挿入する。繰り返しは元のTabキーを現在の列と設定で再評価する。Ctrl-V/Ctrl-Qで引用したTabと数値のTabはそのまま挿入する。

binaryを有効にするとexpandtabを退避して無効化し、解除時に復元する。Bothでは変更前のローカルbinaryを基準にlocalとglobalのexpandtabへ適用する。setglobal binはbinaryの既定値だけを更新する。明示++bin/++nobinは読込先に同じ退避・復元を適用する。退避値は新規バッファへ継承しない。

バッファローカルの `textwidth`/`tw` と `wrapmargin`/`wm` は既定で0。正のtextwidthを優先する。textwidthが0でwrapmarginが指定されていれば、ウィンドウ幅からwrapmarginを引き、numberが有効ならさらに8列を引く。結果が0以下なら自動折り返しを無効にする。binaryを有効にすると両方を退避して0にし、解除すると復元する。新規バッファはglobalの設定値と退避済みの幅を継承する。

グローバルの `paste` は、初回の有効化でローカルとグローバルの挿入設定を退避する。既存バッファのexpandtabを無効にし、textwidthとwrapmarginを0にする。expandtabのグローバル値は有効化時に維持する。再適用時も初回の退避値を保持し、`nopaste` で復元する。有効な間に作られたバッファは復元用のグローバル値を継承する。挿入とコマンド行のマッピングを抑制し、挿入モードは `-- INSERT (paste) --` と表示する。

グローバルの `pastetoggle`/`pt` は、特殊キーや文字の列をVimの内部キー形式で保存する。NormalとInsertで、通常のマッピングが成立しない場合にこの列を照合する。前方一致は既存のマッピング待ちを使い、時間切れや不一致では打鍵を通常処理へ返す。単一の起動設定ファイル内の<SID>は<SNR>1_に展開する。対話入力では値を保持してE81を報告し、同じset内の処理後にbarの後続を停止する。

Insertでは非空白の挿入で幅を超えると、カーソル前の空白のまとまりを改行へ置き換える。分割点を持たない単語は維持する。既定のコメントリーダーでは継続行にも接頭辞を作る。折り返しと文字挿入を同じトランザクションにまとめ、移動した本文にマークを追従させる。挿入履歴は入力したキーを保持し、繰り返し時の幅で折り返しを評価する。

バッファローカルの `modeline`/`ml` は通常有効、rootで起動する場合は既定で無効にする。グローバルの `modelines`/`mls` は既定5。対象数が正なら、ファイル先頭を上から、続いて重複を除いた末尾を下から調べる。`vi:`、`vim:`、前置空白のある `ex:`、Vimの版条件、終端コロン付きの `set` 形式を認識する。明示して無効にした行の残りの設定を処理し、次の行の走査を止める。

通常編集・再読込と起動ファイルの読込時に設定を適用する。起動時の編集でファイルの一部を置き換える場合も、読込時の内容から設定を得る。行を追加する `:read` の本文は走査対象外とする。ファイル内の指定は設定パーサのローカル更新に渡す。Vim 8.2で許可される実装済みオプションを対象とし、外部コマンドや環境依存の評価を要求する設定は拒否する。設定エラー発生時も読込済みの本文を保持する。binaryの有効化時にmodelineを退避して無効化し、解除時に復元する。新規バッファはglobalに退避した値を継承する。

端末から受けた通常の特殊キーをInsertで引用した場合は、端末コードへの変換前のバイト列を編集と挿入履歴に使う。マッピングから渡る特殊キーは共通のキー名表で `<Key>` 表記へ変換し、擬似キーの再実行では表記をそのまま挿入する。Ctrl-Vは入力待ちに揃ったCSI uとmodifyOtherKeysを復号し、Ctrl-Shift-Vは端末シーケンスを保持する。構成可能なコメント・書式オプションとの組み合わせ、複数ウィンドウを切り替える際のmodelineの局所適用は引き続き実装・検証する。追加charset/利用不能codec fallback、readonly遅延、残context/typeaheadとM4/M5も継続する。

### DOSのCtrl-Z EOF

binaryが無効なDOS読込では、最終の未完行がliteral Ctrl-Zの1文字だけならEOF記号として扱う。CRLFを論理LFへ戻した後でこの最終行を除外し、最後の実データ行の改行とlogical-emptyを区別する。Ctrl-Zのみなら空bufferでendofline true、CRLF+Ctrl-Zなら改行付きの空1行となる。BOMは従来のcodec別条件で保持する。途中のCtrl-Z、同じ行のA+Ctrl-Z、Unix/Mac、binary、過長UTF8で表されたCtrl-Zはこの除外に含めない。ByteTextのstorage文字を判定してraw byteの由来を保持する。

UTF8以外の往復検査は元byteとの比較を維持するため、EOF記号の除外でも保存byteが変わる場合は従来の変換警告が残る。通常fileの表現不可保護は変更しない。これはNative 8.2のfileio.cのEOF判定に合わせるファイル形式の処理であり、pipeのshell出力へDOSの意味を適用しない。

### 既存bufferのBOM状態と追加読込

通常のfile readとshell tempfile read/filterでは、既存bufferのbombが有効なら入力先頭のBOMを本文として残す。file readの要求はkeep_bomへその状態を所有させ、shellはsnapshotのFileOptions.bomを使う。新規editとread ++editは設定を再初期化してBOMを検出する。binary時のBOM保持とpipeの原byte経路は従来どおりとする。追加読込で保持したBOMは本文なので、保存時にbufferのBOMと両方を出力する。

### shell tempfile入力のLatin1変換

通常fileの事前符号化と上書き保護を保ち、shellのtempfile入力だけLatin1専用の変換を使う。UnicodeでLatin1へ表現できない文字は0xBFへ置き換え、原byteと2〜6byteのNative文字単位も変換する。CP932/EUC-JPの表現不可入力は従来どおり変換失敗でchildを起動せず、pipeは内部原byte経路を使う。

固定Nativeのbufwrite.cと同じ8192byte単位で検査passと書込passを通し、未完UTF8のremainderをpass間でも保持する。Latin1の変換は作業用buffer内で行い、末尾の未完列を含む場合のNativeの上書き順も再現する。snapshotやbuffer本文を変換済みbyteへ書き換えない。BOM/改行/末尾改行は既存の要求snapshotから先に解決する。

### Named Japanese encodingの変換と名前

EncodingはSJISと、prefixを所有するMS932/Windows31jを区別する。標準SJISはJIS Romanの5C/7Eを円記号/overlineへ変換し、JIS0208の区点を既存の標準EUC-JP対応へ写す。leadは81〜9F/E0〜EAとし、CP932のvendor/私用拡張を標準SJISへ混ぜない。通常の不正byteと未完EOFを分け、bad指定を既存の共通経路へ渡す。

Vimのcanonical tableにあるSJIS/shift-jis/pckでは8bit-/2byte-を除く。非canonicalのMS932/Windows-31Jではそのprefixをfileencoding名へ残すため、EncodingPrefixを同じ値へ所有し、Encoding::nameから表示名を得る。Copyでの要求snapshotを維持し、名前用の別mapを増やさない。

符号化はNativeのone-way aliasも受理する。CP932/MS932/Windows-31Jの¢/£/¬/‖/〜とSJISの全角通貨記号3種を、実測したbyteへ写す。Unicode全体の正規化は行わない。表現不可と原byteの通常file保護は従来どおり維持する。未対応codec fallbackは別の残件である。


### readonly権限とバッファ状態

Rootは成功した読込のfile handleからmodeを取得し、write bitとLinux access(W_OK)で判定したreadonlyをLoaded.readonlyへ所有する。Coreには中立なboolだけを置き、既存のLoaded/FileLoaded/FileLoadedConfiguredとload APIの結果に含める。Engineは成功したedit/reloadの対象bufferのreadonly/ro（Buffer scope）だけを更新する。global値はOptionTargetで所有し、read/read ++editでは現在bufferのreadonlyを保持する。失敗/古いrequestでは既存状態を変えない。往復変換警告とは別に管理する。

現在名への通常保存はE45で拒否し、部分保存の制約より先に検査する。コピーは元bufferの論理readonlyでは拒否しない。forceによる現在file保存の開始でlocal readonlyを解除し、copy/古い通知では解除しない。既存callerが開始通知なしで成功を返した場合も同じ解除を行う。論理readonlyをset noroで解除しても、Rootの物理save guardと保存開始判定はmode+accessで実際のwrite権限を照合する。mode0464の可否は実行actorに依存する。表現不可/往復/原子的保存の保護は維持する。

権限と保存制約に加え、Normalのx、Insert開始（i/a/I/A/o/O）、u/Ctrl-R/g-のW10を編集前に接続した。パース済みCommand、要求ID、対象buffer、入力源とsilent状態を保持し、undo保存直前で警告を待つ。xは警告前に削除対象をregisterと操作markへ記録し、本文削除を完了後へ保留する。Ctrl-Cではxの空undo headerと記録済みregister/操作markを残し、入力の継続を中止する。Insert開始の中断は開始位置と終了markを反映し、o/Oは挿入した空行を残す。通常完了では保持したCommandと入力順を再開する。警告済み状態はbufferが所有し、未変更時のlocal readonly=true設定と再読込で再警告を有効にする。global-only設定は既存bufferの警告済み状態を変更しない。

Normal u/Ctrl-Rは保存済み履歴の警告中断でも元のcountを適用し、その後で残りの入力を破棄する。Native u_doはこのloopをgot_intで停止しないため、一律に編集を中止する操作とは区別する。履歴情報footerと、g-/g+/Ex undo/historyの中断規則は引き続き実装・検証する。

MainはW10を表示して1002ms待ち、一時的にISIGを有効にする。通常入力は読み捨てず、Ctrl-Cは中断をEngineへ通知し、Ctrl-\は待機を終了して編集を続ける。SIGINT/SIGQUITのハンドラと端末設定を保存・復元する。Normalのx/Insert基本経路ではW10表示を保持したままcursorを本文へ戻す。undo/redoの履歴情報footerは引き続き接続する。Engine内では時計待ちやI/Oを行わず、headless driverは待機完了を明示通知する。

Ex置換は通常/複数行/確認付きで同じ行taskを使い、コンパイルしたRegex/Replacementと未実行のEx末尾を所有してPrefix/Rowのundo保存直前で停止する。count-only/未一致/確認の拒否だけでは警告しない。確認のyはまずpreviewに反映し、行確定時に警告する。改行prefixの保存は対象0行なので、Native同様Ctrl-C後もprefixだけを挿入し、行本体は捨てる。結合fast pathも保存直前から再開する。global/mapping/barは入力源と継続を保持する。

Ex中断はW10/Interrupted/hit-enterを表示し、Enterか次のコマンドで本文へ戻る。既定のreport=2を超える置換報告、および警告直後に終了した確認付き置換もhit-enterを表示する。後続の確認promptへ進んだ場合は再描画して警告を消す。globalの警告は入力済みの外側コマンドを残し、全対象行の置換数を集計する。警告時の本文・highlight・cursor・viewportを一緒に保持し、ACK中の表示位置索引に変更後のcursorを適用しない。起動時のfile loadだけは最初の非空白位置へcursorを置き、低水準のopen_file APIの位置規則は保持する。Nativeの-c初期設定は起動後打鍵と開始位置が違うため、ex-driverは従来の入口を既定にし、起動後打鍵を比較する場合だけstartup_cursor=trueを明示する。

この接続だけでW10全体やファイルMVP/M3を完了とはしない。その他のNormal演算/put/replace/Visual、Exのundo/行操作、置換のprint/report設定や長い画面出力、read/filterの出力等には未接続または未検証の警告境界が残る。生成入力の全経路、resize/他の制御入力、変換失敗時のreadonly状態と往復警告の関係も継続して確認する。変更後にsleepを置く方法は使わない。


#### read/filterの保存前警告と匿名作成

通常の`:read`はpath・挿入先・読込オプションを警告待ちへ所有させ、再開後にだけLoad要求を発行する。後続ExはそのLoadへ結び付ける。SIGINTでは0行のundo予約を残して読込を止める。明示した既存buffer名だけはalternateに設定し、新規名は作成しない。引数なしreadはalternateを変更しない。ファイル名置換の診断は警告を跨いで保持し、現在のreadの完了後に後続を取り消す。非同期のファイル名解決を跨ぐ場合も、以前のcolonを警告とLoadへ引き継ぐ。

shell read/filterはcommandとsnapshot/設定を含む準備済み要求を保持し、警告完了後にdispatchする。SIGINTでもshell出力は適用し、保存済み0行予約へ同じundoとして合流する。既定の短いfilter報告は変更前背景でW10と件数を表示し、少数行ならW10 footerを残す。globalのfile readは通常完了時にfilename/行数/byteを報告し、中断時はW10/InterruptedのACKを表示する。tempfile入力の符号化・準備失敗の警告順序、診断を含むMain表示/ACK、長い出力/可変report/resizeは残件であり、この接続だけで完了とはしない。

匿名readの準備には`:enew`（最小省略`:ene`）を使う。引数と範囲を拒否し、未保存の変更は`!`なしでは破棄しない。空の匿名bufferを繰り返し作るときはnamed alternateを保持する。新しい匿名bufferのreadonlyはglobal設定に関係なくfalseとする。buffer/window管理全体の実装はM4に残す。


#### filename診断付きreadの報告

既存のエラーmessageは保持し、描画用Native messageを別に所有する。未閉じ捕捉/非捕捉グループは、元tokenのescape有無を使ってE54/E53を選ぶ。診断付きreadonly readは警告前の本文・viewport・commandを保持し、診断→W10を表示する。通常完了時はW10を消してfilename/行数/byteとACKを出し、中断時は診断/W10/Interruptを残す。globalでは外側commandも保持し、中断時にInterrupted行、通常時に既定reportを超える行数増減を加え、global集計が終わってから1回のACKへ進む。ACKまたは異なるbufferへ切り替わった要求の完了で表示所有を解除する。

Rootの既存WarnReadonly待機は、診断付きfile readが非中断の場合にだけ1006msのfile報告待機を続ける。通常の1002ms警告待機をSIGQUITが終えても追加待機へ進み、SIGINTならreadを止める。Engineへsleep/I/Oを入れない。今回確認したE53/E54以外の診断、長い表示/codec報告/可変report/resize、tempfile準備失敗の警告順序は引き続き確認する。


#### filter入力準備と資源の所有

temporary read/replace/writeは、PrepareFilterでsnapshot/読込設定/構築済み要求をRootへ渡し、FilterPreparedの成功後にW10へ進む。失敗は警告済み状態とundoを消費しない。Write/Replaceの操作markは入力書出しを試みた場合にだけ範囲へ合わせ、一時名確保の失敗では保持する。FilterPreparationErrorは元IoErrorとinput_attemptedを所有し、表示文字列から準備段階を推測しない。準備taskは入力源/silent/以前のcolonを保持し、重複・古い完了と実行前に届いたFilterDoneを無視する。準備中のCtrl-Cと古いbufferへの警告完了は要求を解除する。

RootのPreparedFilters poolは私有dir・書込済みinput・構築済みCommandを保持し、RunFilterが一度だけtakeして実行する。警告後にinputを符号化/作成し直さない。失敗/取消/古い要求は資源をdropし、Engineへfile handleやI/Oを持ち込まない。input作成のE212/E482は複数行messageとして既存history出力へ渡す。globalは外側commandと集計を終えてから一度のACKを行い、Root側が別のACKを先に出さない。

入力作成EACCESはNative/Root両方の実write-openへ同じfaultを注入し、本文/履歴/mark/register/警告回数/元fileと実端末の表示/復帰を照合する。Nativeのtempname()はOS資源を確保する参照側startup fixtureにだけ使い、Editor操作の打鍵は揃える。一時場所は既存の安全な/tmp方針を保ち、TMPDIRへの権限制限をRootの失敗注入と取り違えない。書込途中や符号化の他の失敗、実際の長いI/O中の取消と、ファイルMVP全体は別に検証する。


`<silent>` mappingはcommand echoを抑えるが、readonlyのW10は抑えない。元の入力源/silent属性を保留処理で保持し、警告/報告完了後に残りの入力を処理する。準備中にreadonlyが解除された場合も、成功したReadの空出力に対するundo予約を一度だけ行う。


一時名確保失敗はE483としてEditorへ返し、外部端末への切替やundo予約を行わない。Rootは私有dirを入力符号化より先に確保する。単独commandのE483は本文cursorを保ってfooterへ表示し、globalは外側command/errorを集計して一度のACKを行う。Writeは準備してもW10/undoを作らず、pipeの経路は保持する。


一時filter入力は、write失敗後もfsyncとcloseを行ってから準備結果を返す。Native既定の同期を適用し、成功したすべての段階の後でだけ子を起動する。close失敗はE512、sync失敗はE667、write失敗はE514とし、後段の失敗を優先する。filename付き診断・損傷注意2行・E482を一つの出力に所有し、既存history/globalの一度のACKへ渡す。入力書出しを試みた失敗では、前の改行なしreadの印も消費し、次の範囲保存が余分にLFを省かないようにする。一時名確保の失敗ではこの印を保持する。

#### filter入力完了後の先読み割込

RootはW10表示の直前に先読みしたCtrl-Cを待機の中断へ渡し、通常キーへ再生しない。Nativeが認識するmodifyOtherKeysの小文字/大文字2形式（ESC[27;5;99~、ESC[27;5;67~、ESC[99;5u、ESC[67;5u）も同様に扱う。通常の先読みbyteは従来どおり保存する。filter子終了後にも先読み割込を消費し、取得済み出力の適用と報告を続ける。編集エンジンへ端末I/Oを持ち込まない。

readonlyでない置換filterも、元範囲が既定の2行を超えた成功時に元範囲の件数を報告する。出力の挿入行数では数えない。readonlyのW10背景付き報告/ACKは既存の経路を保つ。この短い入力の完了境界だけで、入力途中の割込や可変report/長い報告の互換性を完了とはしない。

既定の件数報告を出さない1〜2行の通常filterは、入力済みコマンドの表示を残す。Root復帰後にも表示できるよう、Engineは既存の表示済みechoのセル/空白/文字幅を使って保持し、本文側cursorを保つ。直接API等で入力済みechoがないときは新たなコマンド文字列を作らない。filter開始時に、対象範囲の後ろに既存行が残るかを保持する。途中置換で行数が変わったときは描画でfooterを消す。末尾までの置換では、行数が増減しても件数報告または入力済みechoを保持する。Ctrl-L等による消去は従来の経路を使う。

#### filter入力のphysical chunkと変換後write

RootのShellInputは変換前のphysical byte列を8192ごとに区切り、それぞれの変換後write終端と、行末で満ちた完全chunkのcheck位置を所有する。DosのCR側だけで満ちたflushはcheckしない。BOMは別writeでbuffer境界へ数えず、最終の短いflushでもcheckしない。Latin1/Unicode/namedは既存の二度の変換passとrest/shift stateを保ち、Japaneseのstateless変換ではUTF8未完suffixを次chunkへ渡す。非変換のVecは不要に複写しない。

PreparedFiltersとsnapshot直接実行は同じchunk writerを使う。writerはwrite_all完了後にだけcontrol callbackを呼び、失敗時はpollしない。通常のfsync/closeと失敗優先を維持する。変換のchecking passも同じphysical入力chunkの行末満杯位置でだけcontrol callbackを呼ぶ。中断したら入力ファイルのcreate/write/fsync/closeへ進まず、中立な中断結果を返す。通常fileの保存encoder/public raw-byte shell APIとpipeのI/O経路を置き換えない。

UTF8/Internalの改行形式自動判定は、Nativeの最初の64KiB readにLFがなければUnixを選ぶ。BOMもそのread byte数へ含める。後続の長い行末にCRLFがあってもDosへ変更しない。最初にDosを候補にしても、後続に裸のLFがあれば従来どおりUnixを選ぶ。他charsetの初回変換buffer判定までこのUTF8境界と同じとするものではない。


#### filter入力準備workerと端末入力の返却

interactive MainはPrepareFilterを受けると、owned snapshot/設定と複製したraw fdを専用workerへ渡す。準備中はMainのraw readとdecoderからの打鍵取出しを止め、同じmpscの完了/タイマーと端末resizeを確認する。workerはNativeのwrite checkpointでだけ最大4096byteのraw packetを読み、Ctrl-CとmodifyOtherKeysの4形式を消費する。通常byteは保持し、bufferが満ちたら新しく読まない。短い最終flushでは読み取らず、残った割込は既存W10/子終了の受付へ渡す。

workerのPreparedFilterと通常byteはprivate courierで返し、その後に中立な完了Eventを送る。Mainはcourierを受取り、workerをjoinしてから既存のMain専用poolへ資源を収め、EditorへEventを渡す。Editor/EventにFile/Command/Threadを含めず、poolをthread間共有しない。古い要求は取消して資源を破棄し、後続要求のreaderは前のjoin後に開始する。終了時にもcancel/joinし、未受取の資源を破棄してから端末を復元する。

入力準備の割込はFilterPreparationInterruptedで返す。子/W10/undoへ進まず、改行なしread印を保持し、filename付きInterrupted・損傷注意2行・空行・Interrupt ACKを一度表示する。globalでは最後の空行をInterruptedに変え、残りの対象行を処理しない。準備中のcommand echoを保持し、cursorはcommand行先頭へ置く。通常I/O失敗との判別は中立な状態値で行い、診断文字列を解析しない。非interactiveの同期prepare/public APIとpipe経路は維持する。


#### 変換検査の制御と準備中の画面

Latin1/Unicode/namedの検査passと出力passの間で、元のrest/shift stateを保持する。callbackは検査chunkの変換が完了した後でだけ呼ぶ。Japaneseにも検査passを持ち、後方の変換不能文字や原byteはそのchunkで判定し、前方の割込より先に全体を拒否しない。同じchunkの変換エラーはその後のpollより先に返す。UTF8/Internalへ検査passは加えない。通常保存とpublic raw-byte/pipe API、同期snapshotのno-op controlは維持する。

準備中はviewportの更新を保留し、範囲先頭へ動かした論理cursorだけで本文をscrollしない。通常filterとglobalの中断historyは、保持された表示位置を使い、ACK後は実際のcursorへ戻る。Mainはworkerを開始する前に準備画面を描画する。Coreに新しい背景snapshotを増やさず、EventへOS資源も渡さない。

Nativeのmove.cは有効な端末画面とheadlessでviewport更新を分ける。genericなRenderer::prepare/ensure_cursor_visibleはheadlessの規則を維持し、Mainはprepare_interactiveで有効画面の位置を更新する。近い下移動は必要な分だけscrollし、遠い移動は上下の実行を交互に数えて中央へ置く。EOFを越える仮想tildeは窓の高さに加算せず、EOF近傍では実行を埋める。まとめて描画するときも各入力Event後のvirtualなviewportを更新する。これは未対応のオプションやresize/長い報告全体まで検証済みという意味ではない。

### 短い置換filterの可変report

`report` はglobalな整数optionとして登録し、既定値を2、下限を0とする。負値の指定はエラーとし、Native Vim 8.2と同じく1へ戻す。`setlocal`/`setglobal`も同じglobal値を更新する。置換filterの成功報告は完了時の設定値と元の対象行数を比較し、出力行数では判定しない。readonlyの警告背景とACKは既存の経路を使う。

通常のEx filter報告と少数行のcommand echo/W10は、Nativeの`msg_scroll`により再表示用messageとして保持されない。Rendererは直前に描画したbufferの行数が変わる再描画で、そのfilter footerを消し、同じbuffer/versionの後続描画でも復活させない。Engineのmessageと履歴・保存結果は変えず、ACK待ちの報告には適用しない。この境界は80×24の短い行で検証する。折返しによる物理行数変化、長い報告、resize、globalの集計とshell read、置換など他のreport参照箇所は引き続き残件とする。

### 通常readonly置換の可変report

短い通常置換のW10後報告は、`report`を超え、かつ手入力・変更行数が複数・`report=0`のいずれかを満たす場合に表示する。mappingとglobal内部は生成入力として扱う。globalでは件数報告を省く場合にも、外側commandとW10を保持して一度のACKを要求する。件数・行数の単数形と複数形を分ける。

W10中のSIGINTでは、Nativeが警告前に数えた未適用の先頭行の置換数・行数を報告に使う。条件を満たす場合は`(Interrupted)`付きの件数、満たさなければ既存の`Interrupted`を表示する。件数のために置換を適用せず、警告背景・本文・register・undo予約の処理は既存の境界を保つ。ここでの追加比較は短い通常置換の手入力/mapping/global/mapped-globalと通常/INT/QUITを対象とする。確認付き・改行置換・join最適化・print/barと他の生成入力の可変report、readonlyでない置換、global行数増減・shell read、長い出力・resizeは引き続き検証を要する。

### global file readの正味件数報告と連続message

filename報告を所有するfile readが正常に完了したことを、そのbufferを所有するGlobalFrameへ記録する。global完了時に開始時からの正味行数を求め、reportを超える場合にfilename報告の後へ追加する。診断付きのreadも同じ閾値と単複数形を使う。後続deleteを実行した通常readは挿入数から削除数を差し引き、E54で後続を止めたreadは読込分だけを数える。置換の件数報告が選ばれる場合は行数報告を追加しない。

既定shortmessの`o`/`O`に合わせ、連続した成功file報告は同じmessage行を上書きする。読み取り専用の警告背景がある場合は、直前の履歴がfile報告であることを保持し、他の履歴を上書きしない。readonlyでないreadでは最初の変更前の背景と最後のfile報告を保持し、正味件数がreportを超える場合にfile報告と件数を一度のACKへまとめる。この場合、外側のcommand行はfile報告に上書きされる。

本文のscrollによるcmdline再描画では、完了したEx入力の表示を消す。Rendererが最後に描画した同bufferのviewportと比較し、対話表示のviewportが変わったときEngineの完了済みechoを消す。入力中のコマンド、Moreやreadonlyの待機中には適用しない。画面内に収まる通常移動では保持し、短いscroll、画面より大きい折返し行や遠方Gへの移動では消し、再描画で復活させない。

コマンド名を省略したEx範囲は、末尾番地の最初の非空白へ移動し、行の表示や前位置markの更新を行わない。0は先頭行、EOFより後は末尾行へ移り、逆順の範囲や途中の負数も最終番地で判断する。semicolonは次の番地の現在行を更新し、正のEOF超過はそこでclampする。末尾barがある場合は従来の暗黙printを行う。公開パーサーの巨大数値拒否を保ち、実行時のliteral番地は飽和してNativeのLONG_MAX sentinelを現在行として扱う。通常17条件と境界12条件の全画面/保存を検証する。負semicolonで失敗した後の現在行はWindowのsigned Ex contextへ保持し、Core Posはbuffer内へ投影する。jはそのsigned行から数え、kは先頭以前で拒否し、横移動・取消・空Insertは文脈を保つ。正のsemicolonでは従来通り最終文字へbyteを収める。絶対移動・明示print・正常load/enew・Normal undo・検索成功で通常の現在行へ復帰し、検索取消は入力開始時の文脈を戻す。負の既定番地を使うEx undoは編集前に拒否する。bare検索番地は正/負起点ともwrapを本文cursorのまま報告し、従来のquiet検索APIと公開strict range APIの契約を保つ。元9+追加21の全30条件で全画面/cursor/独立保存を検証する。

通常の範囲付き`:print`は解決した全行を順に表示する。単一の短い行はfooterへ出して本文cursorを保ち、複数行と折返し行はHistoryOutputへ渡す。最終cursorは範囲末尾の最初の非空白、前位置は実行前のcursorとする。出力行が端末右端を満たした場合は改行後の空行も保持し、全角が右端の1cellへ収まらない場合は`>`を置いて次行へ送る。空bufferは`E749: empty buffer`を報告する。More中はbarの後続を保留し、qで取消、SPACEで残りを表示してから再開する。More中のresizeは既表示行と未出力raw位置を分けて扱う。任意のglobal出力集約・read/filter混在の位置追跡は引き続き検証を要する。

同じbar連結内のprint・設定照会・置換出力は、コマンド順に同じ出力へ追加する。Moreから再開するEx後続は直前のページを引き継ぐ。独立した範囲printは個別に表示する。 `:undolist`は時刻整形の要求へ先行出力を結び付ける。空履歴の報告を含め、同じEx入力の後続へ画面出力を渡す。More中はページ位置と後続を保留する。
print報告では、`number`が有効な場合と行番号出力を指定した場合に行番号を付ける。既定の番号幅は3桁を下限とし、バッファの総行数に応じて広がる。本文のTab列は番号を含めずに計算する。

元バイトを含むprintでは、C1の論理列送りと端末が受け取る可視セルを別に記録する。右端では、後続を同じfooterの先頭から描き直す場合、`>`を描いて消費する場合、`>`の次の行で同じ文字を描く場合がある。保存するメッセージバイトは表示位置の変更を受けず、Moreの継続とresizeは表示済みの行と次の元位置を保持する。

行の出力は本文の原バイトから求め、`MessageLine` に論理出力のバイト列と画面用の投影を保持する。完全なマルチバイト列は論理出力に元の綴りを残す。単独の非UTF-8バイトはVimの単文字出力に従い、対応する文字値をUTF-8にする。C1の空白セル、結合文字、Tabの展開列はそれぞれの表示規則で処理する。通常、範囲、global、および出力フラグのある行操作と置換で同じ行の整形を使う。表示によって本文、保存バイト、undo履歴は変更しない。

More中のresizeでは表示済みwrapped行を再折返しせず、最後に出力したraw位置から後ろだけを新しい幅で折り返す。表示済み画面はclipと拡大領域の空cellを保ち、helpの変化した部分だけを新しい下端へ出す。同じhelpを再出力しない場合は物理cursorも保つ。j/SPACEは現在の物理画面をscrollして未出力行を追加し、kは先頭への挿入、b等は履歴の再表示を行う。Rootが複数eventを1描画へまとめても再現できるよう、出力寿命内の表示操作はその時点の行文字列とpromptを所有する。ViewのFrame操作とTUIの実scrollを対応させ、端末に切り取られた全角の半セルを再出力しない。

範囲printはMore中だけ開始時のpresentation cursorを保持する。global read/printは継続中のcursorを持ち、resize時に表示背景から旧高さでcursorを検証した後、Vimのwindow fractionで新しいtoplineを決める。同じ出力の再resizeは調整済みwindowを基点にし、q後に古い背景viewportへ戻してやり直さない。resize後のfile報告の先頭省略は既定のshortmessに合わせ、右下の1cellを予約した幅に`<`と末尾を収める。短い報告とprint本文は省略しない。

Moreの右端cursorはFrameの範囲内位置とpending-wrapを分けて保持し、TUIは末尾cellを出してcursorを可視に保つ。同寸法の通知ではこの状態を維持し、実際のgeometry変更では端末によるclipへ合わせて解除する。resizeなしのMoreからACKへ移る場合は旧More Frameを保持しない。

SIGWINCHはRootの対話guardがAtomicBoolへcoalesceして入力loopへ渡し、同寸法でもEngineへ通知する。guard稼働中は同じ変更を寸法pollから二重に発行しない。既存SIGINTのhandler・共通中断処理を保持し、Dropで元のWINCH actionを戻す。PTY比較は子がforeground groupであることを確認し、寸法変更のioctlがkernelから送るWINCHと明示signalを重ねない。同寸法の明示通知は別条件として保持する。キー列・画面比較・閾値は変更しない。

resize済みglobal出力の内容更新は同じ出力の物理画面へ継承し、直前printのfile報告による上書きと、新しい行の追加を分けて反映する。静的print26対、ro/noroのglobal read/print15対で幅/高さ変更・連続変更・取消/継続・全文表示・既表示のwide cell・保存/元file/端末復元を確認する。ほかの待機や任意の長い混在出力は未検証範囲を残す。

通常readにprintまたは設定照会が続く場合は、ファイル報告と挿入前の表示背景を後続へ渡す。表示中の同じファイル報告を再提示する場合は、元の端末セルを保つ。
同じEx入力で先行printのページを再開して通常readに進む場合は、ページの最後の出力行をファイル報告で上書きする。その後のprintや設定照会は同じページへ追加する。
resizeを挟まずにこのページ送りを閉じるときは、挿入前の画面で最後に表示できた論理行の次を基準にする。折返し行は表示行数で測る。基準から最終cursorまでの論理行数が本文の画面高を超えたら中央寄せし、それ以外は通常の対話用scroll規則で復帰する。

global file read後のprintは独立した出力行として保持し、次のfile報告で最後のprint行だけを上書きする。物理表示行数がページを超えた時点でHistoryOutputを作り、GlobalStepとprint後のEx continuationを保留する。SPACEで表示範囲を進めて保留処理を再開し、q/Ctrl-Cでは未実行のglobalとEx continuationを取り消す。適用済みの本文は残し、undoのグループは一度だけ閉じる。global終端では現在のページ位置を保って正味件数を追加する。

OS SIGINTの基底handlerはRootのInputReaderが通常対話の全期間で所有する。More表示中も同じguardを使う。handlerはAtomicBoolだけを立て、pollのEINTRやworker通知ではMoreを解除しない。次の成功したraw readで最大4096byteのpacketを破棄し、decoder候補・ready・古いdeadlineも捨ててESCをEngineへ渡す。Moreを離れても基底handlerを保ち、Dropで元のsigactionを復元する。readonly/shellの既存guardは基底handlerを保存して一時的に置き換え、待機完了時に復元する。通常キーのdecodeは引き続き1byteずつ進める。

ro/noroのglobal途中・完了後と静的undolist、SIGINT後のq/SPACE/Enter/戻り/無効キー/複数byte、重複signal、undo、続くW10/read待機の中断を28実端末対で検証する。SIGINTを無視してglobalを再開したり、信号直後に即座にMoreを解除したりしない。

通常対話のOS SIGINTは、入力待ちであれば信号直後の画面を保ち、次の成功したraw readを破棄する。その後も読み取れる入力を空になるまで捨て、ready・未確定decoder・deadline・生成typeaheadを取り消す。RootからEngineへ専用のInterrupt eventを送り、キーボードのCtrl-C mappingを迂回して既存の中断処理を呼ぶ。Normalのrunnableなmacroにtypeaheadがある場合は、新しい打鍵を待たず割込を消費し、実行中のregister commandの中断としてidleの終了案内を出さない。適用済みの本文は残し、Normalの終了案内、Insert/Command/Visual/operatorの取消、記録中の表示と履歴を既存のCtrl-C規則へ合わせる。MoreのESC応答と物理Ctrl-Cのmapping例外は保持する。通常12条件、4095〜8192byteの境界4条件、readonly/pipe/shell ACK後のhandler復帰3条件、実行中Normal macroの1条件を全画面・cursor・保存・端末復元で比較する。起動設定の実行中はInterrupt eventで残りの設定行も取り消す。他のsignalや未検証の待機文脈は引き続き残件とする。

生成されたMapped/Macro接頭辞を持つInsert/CommandのSIGINTでは、Nativeのtypebufに合わせESCを選び、後続のNormal flushのCtrl-Cとともに記録する。適用済みの文字と取消済みの挿入回数の扱いは共通の中断処理を使う。生成Exだけで作ったdraftをTyped履歴へ追加せず、必要な完了echoを保持する。mapping待機では新打鍵またはそのmappingの期限まで待ってから割込を消費し、無関係・古いtimerで先に消費しない。末尾の一時cellはblocking read前に描画し、本文・論理cursorを変更しない。UnicodeやC-A/Tabの接頭辞も固定Nativeへ比較する。

未確定端末コードのbyteもblocked incharに属するため、新しいreadまたはそのdecoderの期限までSIGINTを保持する。decode済み入力とrunnableな生成入力はすぐに割り込める。同じNative typebuf slice内で本文を変更してから単独ESCへ進む場合は、未描画本文のupdate_screenが仮解除を上書きするためINSERT表示とcursorを保つ。別readの単独ESCは既存の25ms仮表示を使う。同じraw readにInsert開始キーと単独ESCがある場合も、先行するdecode済みキーを処理してから残るESCの期限を決める。単独ESCとreadyキーが共存する間は旧期限を無効化してtimer_dirtyを保ち、Insertへ入った後に本文未変更なら25ms仮表示、同じslice内で本文を変更したなら通常期限を使う。部分CSIの既存期限契約は変えない。slice開始時のbuffer ID/versionをRootで所有し、編集エンジンへ端末I/Oや待機を入れない。

入力一時fileを準備するworkerも基底handlerのcoalesced SIGINTをNativeの書出しcheckpointで確認する。中断時は子を起動せず、W10/undoを消費せず、既存のInterrupt案内へ進む。短い最終writeや長い行の途中では、既存の8KB/EOL checkpoint条件を広げない。そこで残ったSIGINTは子の終了後に消費し、取得済みの出力を適用する。readonly/noroのReplace/Writeと短い入力・8192byte EOL/8193byte長行を、書込みを保持するshimから実信号を送って比較する。中断の受付位置をNativeの既存8KB/EOL checkpointに保つ。

More取消後は元viewportから通常の対話用jump規則で表示位置を決める。ACK用の最小scroll復帰を使わず、遠いcursorの位置と実際のEOFを考慮する。80×24の短いread/printで、ro/noro・ページ境界・q/SPACE/Ctrl-C・後続delete・undoを34実端末対で検証する。

ACK直後のNativeの部分再描画はビューの表示行キャッシュで再現し、欠けたセルを保存本文へ反映しない。80×24の元15条件と後続操作25対に加え、ro/noro・1/2/30回・report0/2/100の連続read18対で全画面とcursorを検証する。SIGINT以外のsignalと他の待機文脈、任意幅とresize、長い行、置換や他の出力との混在、shortmess変更は引き続き検証を要し、global read全体を完了とはしない。

正常に完了した手動`:edit`と起動引数の初回loadはfilename・readonly/noeol/dos/macのflag・行数・元fileのbyte数を本文cursorのまま報告する。byte数はdecoded本文でなくLoadedのFileMetaを使い、空fileとBOMのみは0行、未作成fileは既定shortmessの[New]とする。既存の回復/往復変換診断を優先し、成功情報を設定sourceのpath:line診断へ集約しない。報告を所有する文字列を保持し、後続data出力では所有を解除する。同寸法を含むresizeではその成功情報だけを消し、狭い幅で再editした場合は右下1cellを予約して<と末尾件数を残す。元の対照/負context復帰2に形式・access等10とresize3を加えた15条件で全画面/cursor・保存/元file・端末復元を比較する。初期loadも同じ成功報告を使うが、低水準open_fileとreadの経路は従来のままとする。RootがHOMEと起動引数の元表記を中立なPathで渡し、Engineは表示名だけをHOMEのpath component境界で~/へ短縮する。起動buffer名は既存のcwd相対表記を保ち、初回報告だけ元の引数表記を使う。起動fileの形式・空/BOM・readonly・字下げ・未作成とHOME境界/cwd・幅20/40/同80のWINCHの15条件に、記録終了/Ex後の記録終了2条件を追加して検証する。マクロ記録終了は既存のcmdline再描画世代を進め、Rootが開始から終了までを1frameへまとめた場合にもViewが以前のfile報告を復活させないようにする。file MVP全体と設定で本文を作成した場合の報告、他の待機/resizeは未完了のまま扱う。


PTYのMore/read観測では、SPACEで既存の件数計算上40件すべてを完了する場合だけ、応答後の固定pumpに続いてEnter待ちpromptを待つ。上限は既存の10秒のままとし、完了前の画面から次のACKキーを選ばない。Rootを400ms停止/再開する制御実験で、固定250ms採取の競合と、完了待ちによる全画面・独立保存byteの一致を検証する。元の15条件/キー列/全phase比較・件数式/byte期待と、他のobserver呼出しの既定動作は保つ。


起動readは対象fileを取得後、最初の非空appendで未読込argumentのLoadを要求する。元readのPendingLoad/Loaded/保存済みundo行範囲/Ex継続を第二Loadへ所有させ、応答後にCoreへ純粋な物理Transaction群を適用して元read要求へ戻る。argumentは通常readのtargetのcodec/meta/readonlyとなり、read ++editだけが取得側optionを上書きする。空/失敗readはargumentを先行読込せず、後置openの報告を初期ACK後へ保つ。未作成readのsource位置付きE484はRootが型付き結果から組み立てる。変更markはappend開始位置、操作終端と行数報告はnested argumentの追加行も含める。確認付き/複数行/特殊join置換やput等の最初の行操作とpermission/暗黙writeは引き続き残件とする。末尾改行は従来設計どおり有無を保持し、起動readでもNative nofixeolを対照とする。Native既定の末尾LF補完との差は別に保持し、fixendoflineオプション全般の対応とは区別する。

起動設定の最初の `:read` が起動引数ファイルを参照する場合、引数なしと修飾子なしの `%` は起動引数の元表記を成功報告に使う。修飾子や接尾辞付きの `%` は起動引数の元表記を展開の基点にし、明示パスは指定された表記を使う。

起動設定の `:read` が引数ファイルを遅延読込し、読み取り専用の本文を変更する場合は、引数ファイルの読込報告に設定のファイル名・行番号とW10が続く。`:read` の結果はその最終表示行を上書きし、端末幅で折り返した先行行は残る。続く保存拒否は同じ設定ファイル名を繰り返さない。同じ設定行で `|` の後に拒否した場合は行番号も共有し、読込報告と診断を1回のEnter待ちにまとめる。`silent[!]` の読込ではこの出力を抑止する。

起動設定が読込前から `readonly` を有効にしている場合は、設定ファイル名・行番号付きのW10をファイルの読込に先立って表示し、同じ操作で警告を繰り返さない。成功報告は警告の最終表示行を上書きする。読込先が見つからない場合はW10を残してE484を続け、同じ設定ファイル名と行番号を共有する。W10の待機中に割り込んだ場合は読込と設定の残りを中断し、Interruptの確認後に元の起動ファイルを開く。

履歴PTYの前置saveは、保存byteの可視化に加えて本文cursorへの入力再開まで同じ10秒以内で待つ。atomic rename後もdirectory syncとFileSaved処理は未完了になり得るためである。元44ケース/打鍵/比較を保ち、従来の400ms書込前遅延と700ms directory sync遅延下のex-number/global-zero-timeで、警告区間・全画面/ACK・保存/元file/終了/復元を比較する。


readonly readのPTY観測も、警告のISIG解除だけでは非同期Loadの完了としない。元12×3条件/打鍵/警告の時間境界/全比較を保ち、診断付きreadはhit-enter、通常readは本文cursor復帰まで既存10秒のwaitで待つ。二度目のsource readだけを700ms遅らせ、通常read・診断付き通常/QUIT・診断によるbar取消の4対/8観測で、全画面/ACK/独立保存byte/元file/終了/復元を照合する。Native/旧6a/現CLIで完了前の採取を再現し、単なる再試行や長い固定sleepにしない。最終27のread1失敗と未到達後段も原本に保持する。


起動設定の通常行置換は、未読込の空行に対して検索と置換本文を準備した後、最初の物理操作前にargumentをLoadする。準備済みByteText・元範囲/options/件数・保存済みundoと元Ex継続を要求へ所有し、読込後にregexを再実行しない。plainは固定先頭行保存、splitはprefix追加を読込前に保存してから読込後の元先頭行を通常Saveでtailへ置換する。Loaded/prefixはText、行置換はSubstituteという変更通知を用いる。cursorは最後の追加行の最初の非空白、変更markは先頭、操作範囲の末尾は追加行数を含める。通常loadのSave/Resetとgroup closeを流用せず、元requestのfinish_ex_ioでbarへ戻る。argument成功報告は置換前の元行数/byte数/flagsを既存の起動報告へ渡し、回復/往復警告を優先する。確認付き/複数行regex/特殊join等は別経路であり、通常行の検証をもって全置換対応とはしない。


起動設定の確認なし置換が読み取り専用の引数ファイルを遅延読込した場合は、引数の元表記を使う読込報告に続けて、設定ファイル名と行番号付きのW10を別の行に表示する。続けて通常保存を拒否した場合は、同じ設定ファイル名を繰り返さずE45を追記する。`silent` と `silent!` は読込報告とW10を抑止する。

全画面端末を開く前の起動設定で、`print` や置換の `p`・`l`・`#` が出す行は標準出力へ蓄積し、起動時のEnter待ちには対応する行だけを確保する。出力は通常終了の端末復元後に書き出す。起動設定内で終了した場合も蓄積分を出す。`silent[!]` の対象になった出力は蓄積しない。Linuxでは出力先のブロックサイズ（上限はlibcのBUFSIZ）を使い、バッファに次の出力が入らなくなった時点までの完全なブロックを、全画面を開く前の出力に含める。端末の通常スクロールで表示し、Enter待ちを出す。UTF-8文字の途中で切れた場合も原バイトの分割を保持する。

起動時の置換確認の質問は、画面幅に合わせて中央を省略する前に、書式化した原バイトを固定Vimと同じ1,024バイトまでに制限する。置換確認の後に印字が続くときは、全画面を開く前に読込報告、起動中に書き出す印字、Enter待ちの順で表示する。端末の行単位入力で回答を送ったときの改行は、そのEnter待ちにも使う。

最初の置換確認より前に印字した場合は、読込報告とその時点で書き出せる印字に続けて質問を表示する。長い出力は端末の通常スクロールに従う。確認対象が見える位置に本文を重ね、本文が上書きしなかった先行表示を残す。確認を終えるときは先行の印字を再送せず、残った標準出力は端末復元後に書き出す。

置換確認の後に印字してEnter待ちを表示するときは、既に質問を出した画面の最下行から読込報告と印字を続ける。VEOFで改行なしの回答を受け取った場合は、そこでraw入力に切り替え、Enterを受け取ってから全画面を開く。

read/filterの差分観測では、W10の有無を80+120msのrawから推測せず、固定caseの期待として渡す。現102条件ではread-globalの/^a/がどの行にも一致しない6条件だけが警告なしで、他96条件は警告ありである。この規則は前commitのNative全102状態と照合する。Nativeをcommand投入直前から300ms停止する対照で、自動判定がFalseになった後のW10到着によるassert失敗と、明示Trueによる元10秒waitでの成功を確認した。共通helper・入力/corpus・全比較・警告なしassert・deadlineは保ち、callerの期待値だけを明示する。初回失敗の末尾rawと後続対照の完全rawを区別し、原本の未保存を後の採取で補ったとはしない。


起動argumentの未読込bufferはglobal第一passに対して論理0行とする。Coreのdummy空行は編集用であり、起動予約が現bufferを所有し版0/emptyの間だけ走査を空範囲へ揃える。pattern compileと履歴更新は行い、g/vいずれも本文を実行しない。対象なしの情報報告は現在messageとの所有照合でRootの設定エラー蓄積から除き、後置file報告に上書きさせる。読込済み空bufferの一行は通常どおり走査し、一般globalの走査と報告は維持する。


起動argumentの未読込状態での文字/行単位putは、開始時の本文・位置・mark policy・cursorをPutPlanとしてLoad要求へ所有する。文字単位はdummy空行上で用意した本文で読込後の先頭行を置換し、行単位は読込後の先頭行の前後へ挿入する。LoadedのSaveとputのContinueを同一undoへ結び、undoでは読込前の空buffer全体へ戻す。通常putのTransaction/marks/cursor処理を共有し、Insert専用の記録/undo状態は流用しない。Load成功報告は既存finish_loadの元行数/byte数/flagsとRootの起動出力を使い、argument options/meta/readonlyと警告優先を保持する。欠損/空registerは元経路のままで先行Loadを要求しない。矩形putは行ごとに準備/読込後の本文を扱う別経路であり、以下のBlockPutPlanで区別する。


undolistの通常PTYで前置saveを二度行う条件は、二度目の保存完了報告（既知入力の5L/29B）と本文cursor復帰を既存10秒以内で待ち、その後に元のCtrl-L/全snapshotへ進む。固定80〜100msのpumpだけではNativeがfile名を書き始めた途中を採取し得る。Native第二fsyncを600ms遅らせる対照で元の採取と完了待ちを区別する。元42条件・打鍵・全画面/footer/cursor比較・既存pump/時計は保ち、独立した保存byteも検証する。


起動矩形putはregister本文・count・方向・矩形幅・columns・ambiwidthをBlockPutPlanへ所有する。最初の空行で編集計画が得られた場合にだけargument Loadを要求し、巨大countの拒否では先行読込しない。読込前の空bufferで行保存を行い、再開時は先頭行を空として同じ入力/幅設定で既存矩形計算を使い、後続行にはLoaded本文を使う。LoadedのSave＋空先頭行/矩形編集のContinueを同じundoへ結ぶ。再開時に読込後の行数で行保存を追加するとundo終端markがNative2行目から3行目へずれるため、既に準備済みの保存を使う。通常呼出しは従来どおり行を保存する。空行・Tab・count・Unicode補完・待機中の幅変更と取消/遅着/失敗を区別し、共通のfile metadata/readonly/回復/警告経路は維持する。

差分用ex-driverのdefer_startup_argumentは明示trueのときだけ初期Loadを保留して予約し、従来の入口/出力は既定falseで維持する。Native設定内のsetregとRoot Register APIで同じ矩形を準備し、本文/cursor/操作・変更mark/modified/file optionsと実保存byteを比較する。これは新13状態の差分であり、実端末の全画面比較を行う既存起動PTY23とは検証範囲を区別する。

起動確認を改行なしで受諾した後のraw ACKは既存InputStateで完成キーまで読む。空白・Enter・Ctrl-CはACK内で消費し、短い出力の上方向キーは待機を保ち、通常キーは解釈済み状態をMainの入力readerへ渡す。未完UTF-8を確定せず、後続byteも通常入力へ引き継ぐ。最初のキーがコマンド行を開く場合は、最初の本文描画を保留する。NormalのCtrl-DとCtrl-Uは本文の画面行数で半画面を数える。ファイル末尾または先頭まで表示した後は、画面を固定してカーソルを残りの行数だけ動かす。明示countは本文の高さまでに制限して両方向で共有し、端末やステータス行によって高さが変わると既定の半画面へ戻す。画面下端に収まらない非先頭行は本文の一部の代わりに@を表示する。

確認回答のcanonical recordはRootが残byteと改行属性を所有し、1回答ずつ次の確認へ進める。設定継続が完了して残byteがあれば、既存InputStateへ一度だけ渡してACKと通常操作へ引き継ぐ。余剰の改行と分割UTF8も保持する。次質問では論理本文cacheと実端末frameを分け、途中読込報告のscrollを実frameへ反映してから本文差分を重ねる。termcap開始前のmsg_clr_eosに合わせ、最後の本文出力cursorから後ろを消しても論理cacheは保つ。通常readのRead報告は新規fileでも保持し、確認受諾のNew報告の消去とは区別する。後続の質問が報告を消費した場合は最後のACKで再利用しない。設定が単独Quitで終わる場合は質問行を消してcanonicalのまま終了し、全画面端末へ入らない。

複数の起動確認では、canonical recordを読み終えた後の次質問と最終ACKで端末サイズを取得する。実frameは左上を保持し、Native screenalloc(doclear=false)と同じく論理cacheは下端揃えで移す。NonTextの行末空白の属性も比較し、物理本文の最後の出力位置へ戻ってmsg_clr_eosの消去を行う。cooked echoや途中読込のfile名prefixは実端末に残すため、続く質問は全Frame再送ではなく差分で描く。途中reportは新しい下端へ出してscrollし、通常画面の前に再利用しない。確認中SIGINTの診断ACKはraw scopeで完成キーを読み、既存InputStateをMainへ渡す。診断の改行はCR/LFを明示し、OPOSTに依存しない。初期I/O読込の割込み診断は別の経路として保持する。

置換文字列内のliteral CRはbuffer用では行分割へ変換し、backslashで引用したCRと捕捉由来のCRは行内の物理CRとして保持する。既存のbackslash-rと同じ内部改行へcompileするが、履歴に保存するsourceは元のCRを保つ。filename用のstring modeではliteral CRも保持し、buffer用の行分割を適用しない。


### global printの表示とNormal復帰

global本体の設定照会はprintと同じ順序で出力に追加する。global終了時に行数の増減を報告する場合は、先行出力があればそこへ追加する。件数を報告しない場合は、行数が同じなら短い先行出力を再表示し、行数が変わったなら古いfooterを消す。通常readの後続からglobalに入るときは、ファイル報告と挿入前の表示背景をglobalへ渡す。

通常global printは開始時snapshotとcommand行を保持して各行を既存出力へ蓄積し、Moreで停止・継続・取消を扱う。同じEx入力の先行出力があれば、globalのprintはその出力を保持して続ける。先行するMoreを読み終えた場合は同じ表示位置から追加する。最初のglobal操作がファイルを読む場合、最初のファイル報告は短い先行printを上書きする。:normal内部はNativeのmsg_scroll=FALSEに従い、通常printを非scrollの報告へ渡す。read/error/readonlyのACK所有は保つ。ACKから入ったcommandの間は本文復元を保留し、入力完了の再描画で完了echoを消す。printは既定の先頭非空白へ移動し、確認置換は基準の上流3995に合わせ、q/Escape/Ctrl-Cで終わった直後も候補の仮想EOL cursorを保持する。undoが保存する前位置も、その観測位置を使う。Typed Ctrl-Cで確認を中断した場合はInterruptedを表示し、既存の本文カーソルを保つ報告経路を使う。


差分検証の基準はDockerfileがSHA固定する上流Vim 8.2.3995です。CI開始時にcheck-vim-reference.pyでpatch範囲1-3995と4保存byte対照を確認し、security patch付きの別挙動を同じoracleへ混ぜません。ローカルでは同じ版をPATHへ選びます。実行物のversion/SHAと診断を記録し、異なる実行物での成功は基準版の成功へ読み替えません。

### more設定とACK後の入力境界

moreはglobal Bool、通常の既定はtrue、&viだけfalseとする。nomoreではHistoryOutputのページ停止を無効にし、streaming出力の蓄積・journal・resizeは共有する。外部ACKのbkug/Up/PageUpはmore時だけ読み飛ばし、nomoreでは元の入力属性を保持して通常操作へ渡す。出力ACK後の通常操作は既存ContinueInputの前にviewportを準備する。Rootのevent処理順とheadless driverを揃え、: / ?のcommand prefixは従来のskip-redraw経路を保つ。

More中のUp/Downはk/j、PageUp/PageDownはb/SPACEと同じ行数で進退する。長い出力末尾のACKではUp/PageUpで出力へ戻り、Down/PageDownは過剰入力として保持する。nomoreの再実行条件は従来どおり維持する。

Select所属データは:smap/:snoremap/:sunmap/:smapclearで独立更新できる。最小省略はsmap/snor/sunm/smapcとする。既存のbuffer/global・unique・remap/script属性とVisual所属の分離を共有し、Select編集UIへは遷移しない。

マッピングの定義・照会・解除では、引用されていない `|` と実LFで後続Exを区切ります。`cpoptions` に `b` がない場合は、区切りの直前にあるバックスラッシュを一つ除き、その文字をマッピングの引数に入れます。Ctrl-Vに続く文字は区切りにしません。定義の右辺をキー列へ変換するときは、末尾に残った引用符を消費します。左辺ではその引用符をキーとして保持します。`mapclear` 系では `b` にかかわらず、引用されていない二重引用符から行末までをコメントとして扱います。

Mapping照会はmodeを3桁、LHSを表示幅12桁（最低1空白）、remap/script・buffer属性を2桁に配置する。所属を共有するentryを重複させず、buffer-localを先に、固定Vimの先頭内部byteによるbucketと保持した定義順で一覧を出す。LHSの空白とRHS先頭/末尾の空白は<Space>、RHS中央は空白を保つ。短い1行は本文cursorを保持し、複数行/長行は既存HistoryOutputを使い、全幅行の後の空行も保つ。More中はbar後続を保留し、完了で再開、取消で破棄する。

Mappingのraw C1は端末上で2cellを進めても既存cellを置換しない。短い報告はメッセージに結び付けた完了入力echoを保持し、複数行は最初の行のechoをHistoryOutputへ保持する。翻訳済みtermcode報告の2空白とは報告APIで区別し、文字列patternで種類を推測しない。未折返しjournalにはC1原文字を保持する。


`:set`の照会は直接APIでは改行を含む論理messageとして捕捉し、入力Exでは複数行/端末幅超過をHistoryOutputへ渡す。全幅行の後の改行とC1の翻訳幅を保持する。確認待ちの本文は照会前に見えていたcellを使い、同じsetやbarによるnumber等の変更は確認終了後の再描画へ反映する。More取消しでも同じset内の残wordは処理し、bar後続だけを取消す。More完了はbar後続を再開する。

barで続くset照会はExecutorが同じ照会配列へ蓄積し、環境展開へ移るときだけpending要求へ所有を渡す。More継続は既存出力のraw行を引き継ぎ、表示済み行と未出力位置を保って更新する。初回と継続で同じ行分割・制御文字変換を使う。


文字列optionの照会は設定値のOsStringを保持したまま、固定Vimのmsg_outtrans/transchar規則で出力する。C0/DELはcaret、LFは^@、Mac形式のCRは^J、C1/不正単独byte/非表示Unicodeはhexへ変換する。Nativeの2〜6byte decoderとcomposing/Arabic clusterを使い、UTF8標準decoderで一律に置換しない。先頭composingの論理上のblankと物理表示位置を別々に保持し、hexへ翻訳する非表示composingには独立字のgapを追加しない。

MessageLineは照会の出力byte、従来API用のUTF8投影、View用の表示文字列を所有する。String報告は同一値のadapterで受ける。Exの照会配列とExHandler::resume_option/環境展開pending、TextCursorMessage、HistoryOutputのMore継続に同じ値を渡す。単行のbyte取得はmessage_bytes、ページ出力ではmessage_linesのbytesを使い、message/raw_linesは従来のUTF8参照として保つ。Viewはpresentation_messageと表示行で描画し、現在の値や文字列一致から表示情報を再構成しない。汎用report API、Exの既存報告リセット、OptionExpandedの新報告開始で以前の表示所有を失効させる。

非標準UTF8は出力byteを保ち、参照端末用の表示は復号値から投影する。実SHELL値を使ったNative/Main比較で、overlong AのAへの正規化、4byte範囲外値の置換1字、5/6byte大値の無描画、接頭辞/接尾辞、異なる長さで符号化した同じ値を検証する。これだけで任意長/ambiwidth/resize/他TERM・全raw入力や属性色の一致へ広げない。


明示的な行領域rangeの番地は、禁止range/bangの検査後に一度評価し、検索状態とsemicolonの現在行を確定する。逆順の通常入力は編集・境界検証・引数の展開へ進む前に質問する。回答待ちはEngineの解決済みcommand・入力由来・対象buffer/window/versionが所有し、端末readやI/Oを行わない。yで評価済みの数値範囲を入れ替えて再開し、n/Esc/Ctrl-Cは同じEx行の後続を破棄する。他の回答は再質問し、mappingや通常編集へ漏らさない。bare移動や別の番地領域へこの行範囲規則を適用しない。

質問の診断byteと画面上の履歴を分ける。折返したcommandの完了処理は保留中のrange質問を通常出力のACKへ変えない。初回質問には元commandの物理行数に応じた末尾空行を持たせ、n回答後の履歴ACKにもその複数行境界を適用する。全幅行末のpending wrapと単なる空行のcursorを区別する。番地検索のwrap報告は質問前のbyteに保持するが、質問画面では上書きされる。再質問や後続エラーは編集前の背景でEnter確認し、read/writeの正常完了報告は最後の承認質問を置換する。非同期の出力所有は要求IDへ結び付け、filename解決と同一行の継続をまたぐ。保存完了のSavedMeta.new_fileはRootが実際の保存前のfile状態から返し、Coreは選択行数・完了報告・形式を使って基本成功報告を作る。RootはSavedMeta.reportへ中立なWriteReport（WriteConversionと表示byte数）を返す。表示byte数は変換前の内部byte数に物理改行と出力BOMを含め、実ファイル長SavedMeta.meta.lenと分離する。変換成功は[converted]、不可codecのforce fallbackは[NOT converted]を報告する。追加報告を持たないbackend/recoveryのNoneは従来のmeta.lenへfallbackする。通常fileの表現不可保護は設計997のまま維持する。通常画面へ戻るkept報告の再表示とEnter確認後の消去を区別する。基本Unix報告と既定端末でのtext/cursorは検証済みであり、任意の属性/幅/形式・wq/bar/readonly混在・取消と古い通知・全入力由来の検証は引き続き必要とする。


### command行のCtrl-V引用待ち

Editorはcommand行のCtrl-V/Ctrl-Q引用待ちを所有し、通常文字または数値指定から得た値を、通常の編集キー解釈より前に現在byte位置へ挿入する。decimalは3桁、x/Xはhex2桁、o/Oはoctal3桁、u/Uはhex4/8桁まで読み、指定中はcommand mappingを適用しない。prefixの併用時もそれまでの値と桁数を保持し、32bitのwrappingと非Unicodeの旧UTF8をByteTextへ保持する。数字なしの終端は引用文字として消費し、数字ありの終端は入力キューと端末消費を重複させず通常処理へ戻す。Nativeの戻し値sentinelである-1は再配送しない。0は内部LFへ変換し、引用されたCRと実行キーのEnterを区別する。引用したCtrl-Cは文字として保持するが、Event::Interruptは待ちとcommandを取り消す。Rootは既存physical_ctrl_c_interruptsの結果を使い、Coreへ端末I/Oを持ち込まない。Ex/検索の入力開始と明示割込で待ちを初期化し、Ctrl-Rのregister名待ちを先に処理する。

引用待ちの^は本文へ追加せず、表示用snapshotへ挿入する。途中のsuffixと右端の物理空行を維持し、引用後は既存のcommand echoへ戻す。Ctrl-V Tabの元15条件はcommand/colon/history/全状態と保存byteを比較する。数値指定のbyte値と端末protocolの固定条件を追加検証するが、他の特殊キー・modifier/aliasの全交差・検索や全入力由来は引き続き検証が必要であり、この接続だけで引用全体や通常Tab補完を完了とは扱わない。

引用中の物理ESC列は通常のtermcodeへ変換せず、既に型aheadにある完全なMOK/CSI-uだけをNativeと同じ文法で解釈する。RootはI/O済みの型aheadからそのprefixだけを渡し、部分列の続きを新たに待たない。Shift付きCtrl-Vはこの変換を抑止する。Coreは全signed値とmodifierを引用状態へ渡し、Unicodeのcharへ縮退させない。変換で直接消費した後続byteは端末所有の消費通知へ反映するが、Nativeのgotcharsを通らないためマクロへ重ねて記録しない。数値終端の再処理ではwildchar/wildcharmによる補完も適用する。


### 既定のEx名前補完と候補巡回

ExHandlerは、現在cursorまでの入力prefixからI/OなしのCommandLineCompletion（Matches/Literal/Unavailable/LiteralWithDiagnostic/Files）を返す。Matchesは置換開始byteと候補列だけを返し、Coreがcursorまでを置換してsuffixを残す。Ex側は既存のrange/bar/置換区切りの構文を使い、実行時にtrimした引数ではなく元の末尾空白を含む文字列から補完位置を求める。コメントや置換pattern内のTabはliteralとして保持し、不正な先行commandを越えてbar後の候補を作らない。

名前catalogはCIと同じ上流8.2.3995のBig/X11を正とする。command589件、option359件（短縮名とboolean121件を含む）の順序を保持し、option名はall/termcapと機能条件付きの並びも保持する。名前の候補と実行可能性は分離し、MVP外のcommandやoptionを実行する機能をこの表だけで追加しない。Normalのoption333/boolean107という別の照会結果はBigの候補へ読み替えない。比較スクリプトはRV_COMPLETION_VIMで参照を指定でき、path/version/SHAをartifactへ保存する。

既定Tabは複数候補と元のprefixを巡回する。初回の物理ShiftTabは最後の候補を選び、候補中のShiftTab/CtrlPは逆方向、CtrlNは次へ進める。候補が一意ならcacheを破棄し、後続CtrlPを通常の履歴操作へ戻す。編集・明示割込・新しい入力開始で巡回を破棄する。引用/生成入力のliteral Tabは既存の入力元の区別を維持する。候補照合はignorecase/smartcaseをprefixごとに適用する。ファイル名・option値・動的termcodeやuser command・modifier/global body・wildmode等の一般化、検索と全入力由来は未完了であり、この既定名前補完だけでTab全体やM3を閉じない。

### wildmodeの補完段階

wildmode/wimは既定値fullのグローバル文字列で、wildchar/wildcharmが補完を続けるたびに最大4段階を進める。fullは候補と元の入力を巡回する。longestは元バイトの文字境界で共通部分を取り、listは候補と元の入力を一覧に表示する。前後候補キーは同じ候補列を使う。候補が一件の場合は設定にかかわらずその候補で確定する。非同期ファイル補完は要求時の設定と置換位置を保持する。候補一覧は端末幅で列数を決め、項目を列優先順に置く。バッファのlastused順は複数バッファ実装時に検証する。

Exコマンド行のCtrl-Lは、現在のwildmodeの段階を進めずに候補の最長共通接頭辞を補完する。候補が複数あれば次の巡回を先頭へ戻し、既存の候補を使う。最初の`*`か`?`までの入力より共通部分が短い場合は文字列を保持する。fileignorecaseが有効なファイル・シェルの候補は大小文字を区別せず、表示には先頭候補の表記を使う。補完を行わない文脈ではCtrl-Lを文字として保持する。

Exコマンド行のCtrl-Aは、現在の候補を順番どおり半角空白で連結し、カーソルまでの候補部分を置換する。既存の引用と元バイト、カーソルより後ろの文字列を保持する。非同期ファイル補完は要求完了時に置換し、保留中の入力を続けて処理する。置換後は候補巡回を終了し、出ているメニューはコマンド行の入力中に引き続き表示する。補完対象外の引数と検索ではCtrl-Aをリテラル入力として扱う。

moreが有効で、一覧が端末高に達すると、コマンド行の入力をページャーへ渡す。通常のEx出力と同じ前後移動を使い、最終行と最後の改行を表示した時点でコマンド行へ戻る。qで中断した場合は、そのときの一覧画面を残し、元のコマンド行の位置から入力を続ける。nomoreでは待機せず、一覧の末尾を表示する。

wildmenu/wmnuを有効にすると、full段階で複数候補がある場合に、コマンド行の上へ横一列のメニューを表示する。選択中の候補を強調し、端末幅に収まらないときは左右の端に続きがあることを示す。左右キーは同じ候補列を巡回する。ファイル補完では、下キーで選択中のディレクトリを開き、上キーで一つ上のディレクトリの候補を取得する。固定ディレクトリの候補には末尾名を使う。

候補メニューを置くステータス行がなければ、通常の補完では `laststatus` を一時的に2へ変更し、候補巡回を破棄するときに以前の値を復元する。Ctrl-Aで候補を連結して巡回を終了した場合、コマンド行を閉じても設定値を保持する。後で通常の候補巡回が破棄された時点で復元する。

Ctrl-Dは現在のコマンド行とカーソル位置を基点として候補を一覧に追記し、入力内容と位置を保持する。長い候補は共通のページャーへ渡す。ファイル候補では表示用に引用を外し、固定ディレクトリの候補を末尾名で表示する。検索や補完対象外の引数ではCtrl-Dをリテラル入力として扱う。

### マッピング左辺の補完

map/noremap系の候補は指定modeによらず6modeの定義を対象とし、unmap系だけ指定modeで絞る。通常はglobal定義だけ、先頭attributeの<buffer>を認識した後は現在bufferの定義だけを参照する。attributeは隣接していても認識し、候補へ属性名も含める。簡略化されたキーのaliasも列挙し、補完用の表記へ変換してからbyte順にsort/dedupする。listingの表記は流用しない。

既定のcpoptionsにあるBに従い、space/Tab/LF/Ctrl-V/less-thanをCtrl-Vで引用する。 Bを外した場合はbackslashで引用する。<を設定すると特殊キーの補完候補を省略する。定義時は<special>を使って特殊キー表記を有効にできる。検索ではcがあれば一致の末尾から進み、外すと同じ行の重なる一致を探索する。増分検索と検索強調も設定を保持した要求で走査する。通常の制御文字はrawのまま、特殊キーは名前へ変換し、Nulの特殊符号は空の候補となる。候補検索はNativeのaddstarと同じく先頭を固定し、wildcardをVim正規表現へ変換する。rv-exはEngineの純粋な候補照合を使い、rv-regexへの新しい直接依存は作らない。候補がなければtriggerをliteralへ戻し、候補があれば既存の範囲置換/巡回へ渡す。cpoptions/magicの設定機能そのものは未実装であり、内部producerの設定差テストだけで利用者向けの設定対応完了とはしない。

補完の正規表現エラーは診断付きliteralの結果としてCoreへ返す。Coreは待機中のcommandを維持したまま診断を表示し、triggerを通常の入力へ戻す。診断表示の所有はEnter待機するEx出力から分け、同じ出力レイアウトを再利用する。逆範囲E944では補完前のcommandに...を付けた行と診断行を表示し、command再描画とEsc後の表示を保持する。長い/raw prefix、診断の反復、resize/pager交差は引き続き検証を要する。

### ファイル名補完の要求境界

補完のByteText入口は、rawを既定のstr callbackへ黙って変換しない。ExのFiles結果は置換開始位置と元pattern byteを持ち、Editorは独立した補完pendingに要求ID・元command全体・cursor・方向を保持する。通常キーと数値引用終端は補完から返るeffectsを呼出側へ渡す。候補応答前のtypeaheadは待機し、対応する応答で置換/既存cycleを適用してから再開する。違うIDは待機を解除せず、取消後の遅着も現在のcommandを書き換えない。

実行ファイル側は要求時cwdと、要求に所有されたshell/flag/xquote/xescape・現在/代替fileを使う。CompleteFilenameは既存ExpansionRegistryのleaseとcontrolled glob/shell展開を利用し、取消は同じCancelFilenameで要求ごとに行う。候補は元byteにslash/引用を付けByteTextで返す。補完用のglobal設定wildignore/wig（空）、wildignorecase/wic（false）、fileignorecase/fic（Linuxではfalse）、suffixes/su（.bak,~,.o,.h,.info,.swp,.obj）は要求時の所有値を使う。wic単独は列挙時の照合に適用する。fic有効時は、内部globのワイルドカード成分、wildignore照合、suffix比較、パス整列に大小文字を区別しない規則を使い、wicを併用してもリテラルなディレクトリ成分の表記は維持する。Exの内部globとshell展開ではwildignoreで除外後にsuffixesの非一致候補が単独ならそれを選ぶ。未展開のリテラルへの復帰は元の候補として扱う。ficが有効なeditは、Rootのworkerで要求時cwdを使って絶対名にし、実在する親の構成要素を解決してから既存バッファ名と照合する。一致すればそのバッファのパスで開く。writeとwqの照合対象は現在のバッファで、一致した場合は元のパスへ保存する。新規の明示パスとreadのファイルは入力によるパスを使う。不正なUTF-8列に出会った場合は、以降を原byteで比較する。親が存在しないときはeditと通常の起動時読込で[New DIRECTORY]を表示する。suffixesの空要素は末尾要素にdotがない候補を後ろへ送り、空設定と末尾の空要素はこの条件を作らない。wildignoreとsuffixesの文字列演算は項目境界で重複を抑制・削除し、必要なカンマを補う。これらの候補規則はNative260条件と演算576条件で検証した。先頭の%/#/番号付きbuffer名とcursor tokenはExがI/Oなしで解決し、値・消費位置・無名状態・修飾子可否を所有descriptorとして渡す。Rootはaddstar後に既存の文字列修飾子/置換を共有し、パス修飾子だけを所有cwd/HOMEで解決する。変数評価に失敗すれば元patternへ戻り、展開した名前のglobは列挙時に有効になる。元patternが~/で始まる場合だけ候補のHOMEを~へ戻し、backslash+tildeで始めた入力には候補にも引用を加える。これらは所有descriptorを与えたRootのNative196+HOME14候補条件、実入力から要求までのEx3test、Native-only端末4条件で確認した。wildignoreはfile_pat_to_reg_patのUnix規則でVim正規表現へ変換し、各候補で先行patternが一致した後のpatternは評価しない。候補ゼロでも未評価の構文エラーを発生させない。対話用の詳細結果は候補と診断列を同時に所有し、getcompletion互換のquery wrapperだけが最初の診断をErrへ返す。変換失敗はその候補の後続patternを止め、regexp構文診断は次patternへ進む。候補ごとの反復診断は一回のcommand...行と共に表示し、ACKを作らず候補巡回を続ける。候補594条件（Native例外112を含む）で結果/診断を照合し、未知POSIX名のliteral解釈とE55は別25条件で確認した。literalパスは元byteで比較し、wildcard成分と並び順はNativeの文字単位で扱う。入力/返却パスの元byteは保持し、raw FF/Unicodeÿと通常/overlong UTF8の等値比較が候補byteを変換しない。literal/wildcardの14条件でも区別を確認した。起動引数の `##` はシェルと同じ引用で結合し、候補列挙時にワイルドカードを有効にする。引数がなければ元のパターンへ戻す。非scalar/control-byteの追加regexp、残るcontext/quote policy、Nativeの待機/割込と全入力由来の交差は未完了である。

ファイル名補完で波括弧などの特殊ワイルドカードをシェルに直接渡す場合、バッククォートの外ではドル記号を引用します。この場合の `${名前}` はシェル変数へ展開せず、その綴りを含むパスを候補にできます。通常の環境変数展開を経て未解決の変数をシェルへ渡す場合は、既存の展開を許可します。ファイル名、オプション値、シェルコマンドとその引数の補完は同じ分岐を使います。

### 型付きオプションの現在値補完

既存のOptionDef/OptionValueで保持する数値・原byteを持つ文字列について、set/setlocal/setglobalの空の=、:、+=、^=、-=の直後へ現在値を補完する。setglobalだけglobal_optionを参照し、set/setlocalは現在のscopeを参照する。演算子より前を置換せず、cursorより後ろのsuffixも保持する。候補の生成はI/Oや先行commandの実行を伴わない。P_EXPAND相当のHOME短縮は既存のoption照会処理を共有し、空白・Tab・backslash・quote・barを引用する。空文字も一意候補として扱う。

Nativeのset_context_in_set_cmdと同じく、補完対象を未引用の半角spaceで区切り、literal Tabを次のoption名の区切りにしない。boolean/未知optionへの代入と非展開optionの非空値はliteral Tabを受け入れる。no/invを付けた非booleanへの代入は補完しない。

set/setlocal/setglobalのオプション名では、magicが有効なときに`*`を任意長の文字列に対応させる。先頭から正式名と省略名を照合し、カタログ順に正式名を返す。no/invの直後ではbooleanだけを照合する。通常名が見つからない場合は出力・入力端末コードと特殊キー名を調べる。ignorecase/smartcaseを使い、特殊キー名では大小文字を区別しない。オプション値の補完には従来どおり正確な名前が必要となる。

閉じる前の`<...>`の端末キー名は、マッピングと同じ候補パターンの変換を使う。`?`、`*`、文字クラスなどをVim正規表現として先頭から照合し、端末コード、特殊キー名の順に返す。入力パターンの診断があるときは、コマンド行を保持して補完キーを消費する。閉じ括弧がある未知のキー名にはliteral Tabを挿入する。閉じ括弧のある`<t_xy>`では、現在の入力コードと端末プロファイルから文字列を参照する。見つからないコードや数値の`Co`ではE436を表示し、TabやCtrl-Dを入力として保持する。診断の最終表示行に入力の折り返し後の桁を重ね、上書きしない文字を保持する。繰り返しや取消では描画済みの行を既存のメッセージ出力へ移す。入力を再描画して折り返した後の取消では、その行数に合わせて消去する。診断を繰り返すCtrl-Lもコマンド行に保持する。診断の色、表示中の端末サイズ変更、Enter後の診断は引き続き検証対象である。

既存型付き定義のraw現在値も、原byteへASCII escapeを適用したByteText候補として入力/編集/履歴/実行へ接続する。NUL打切りと4095byte上限を維持する。option値補完全体、wildchar/pastetoggle等の特殊キー値とoutput termcap、既存型付き定義にないoptionとfile option、ファイル名候補・一般wildmode・全入力由来は未完了として残す。

### input termcodeの現在値補完とsetの構文引用

set/setlocal/setglobalのinput termcodeも、空の=/:/+=/^=/-=直後へ現在値を補完する。裸のt_xy、<t_xy>、Up等の名前を解決し、端末値へ共通のASCII escapeを適用したByteText候補を返す。非空の値の後はliteral Tabを受け入れる。未定義の裸t_xyは空候補、未解決のbracket名は補完しない。scope指定によって端末キー表を分けず、候補取得は既存表の参照だけで行う。input termcodeの実行には元ByteTextの値範囲を渡す。output termcapの値、wildchar/pastetoggle等の値変換と全入力由来は残件である。

出力termcapの値は、入力キーの列とは別に固定xterm-256colorの初期表と明示設定を保持する。照会、空値、scope、5演算子、既定値へのリセットとコマンド行補完を通す。全描画時にt_clの明示設定があればその列を端末へ出力する。空の場合は全セルを描き直し、非空の場合は本文行の末尾を設定列の消去効果に任せる。コマンド行は全セルを描き直す。 t_Coを明示した場合は色数に応じて検索・増分検索と行末マーカーのスタイルを選び、設定・リセットで全描画する。 行末の通常属性の空白を消すときは明示したt_ceを使い、空なら空白を書き込む。描画前の非表示と描画後の表示はt_vi/t_veを使う。同じExコマンドで両方を空にするときは、変更前の非表示列が有効だった場合にその列でカーソルを隠す。 明示したt_mdを太字の開始に、t_meを描画属性の切り替えと解除に使う。t_meの設定・復元は完了済みのコマンド行を消して全描画する。 カーソル移動ではt_cmの数値書式を展開し、空値の設定はE437を報告する。明示パラメータは行・列の順、パラメータを省く旧書式は列・行の順で渡す。 前景と背景の明示出力コードt_AF/t_ABにはANSI色番号を渡す。優先コードが空のときはt_Sf/t_Sbを参照し、代替も空なら対応色を指定しない。色出力はNO_COLORに従う。 反転属性を開始するときは明示したt_mrを使い、空なら反転列を出力しない。

set系ではEx構文の引用解除をoption値の引用解除から分ける。bar/quote/newlineは直前にbackslashがあれば偶奇に関係なく1個を消費し、Ctrl-VもEx段階で消費する。その後、通常optionは引用解除した語を使い、input termcodeは残るbackslashを含む元byteを使う。語境界はspace/Tabであり、引用されたnewlineを同じ境界へ変えない。環境展開の継続は加工後位置に対応する元位置から後続を取得し、加工済みの文字列を再び引用解除しない。Native70条件の格納byte/成否と、36端末条件の全phaseを検証する。

### command行のbyte由来

Coreはcommand行、補完候補と元prefix、command履歴、colon registerとそのrollback用の所有をByteTextで保持する。置換/挿入/切詰めは原byteの位置を移し、同じproxy文字を持つliteral Unicodeとは区別する。旧command_line()のstrは格納表現の観測用で、原byteの受渡しにはcommand_line_text()/execute_ex_text()/ExHandler::execute_textを使う。strから呼ぶ既存execute_exは通常のUTF-8として接続する。

表示はraw FF/80を<ff>/<80>、literalÿを通常文字、原C0AFを/として区別する。完全な原UTF8形は元のbyteを変えず一つの文字境界として扱い、単独不正byteには後続の結合文字を消去範囲へ含めない。invalid byte直後の結合文字の完全なframe一致、他の非正規/非スカラー形の網羅は残件である。

Nativeの通常CtrlR貼付けはbyte列の複製とは異なる。単独FFを文字値255のUTF-8へ、原C0AFを文字値/へ変換してcommand行へ入れるため、register本文は変更せずbuffer_textの文字値を通常文字列として挿入する。Tabによる&srr現在値補完は原byteを保持するという別の規則を維持する。CtrlR CtrlR等のliteral貼付けや全入力由来は未検証である。

ExHandlerの既定execute_textはrawを通常strへ黙って落とさず未対応として拒否する。rv-exの実装済みoption引数と継続には原byteを渡し、raw現在値補完を有効にする。この接続を全raw Ex実行やoption値補完整体の通過とは扱わない。

不正byteの表示変換は元ByteTextの区間を保ち、Nativeの論理cell cache・cached cursorと物理cursorを分ける。同じ論理cellは再出力せず、曖昧幅/emojiではcursor cacheを失効する。5/6byteの非描画文字では論理位置だけが進む。先頭結合文字の物理付加と論理cell格納、成功/失敗補完の一時...、部分/全再描画を同じcacheで扱う。末尾clearは論理空白を飛ばし、最初の非空白へ明示移動してcursor cacheを失効する。C080の表示^@とcursor幅4、改行の^@、非スカラーの元端末byteも分けて扱う。元42へ独立Native参照10とbare/emoji/blank条件を加えた56端末条件（unique55）の全phaseを検証した。silent/任意折返し/他TERM/属性と全入力由来の交差は残件である。

Unixの初期SHELL値は未設定/空なら/bin/sh、ASCII空白だけをescapeし、他byteを保持する。初期値のescapeを候補生成の追加escapeへ混同しない。option照会では不正byte直後の先頭結合文字に続く表示用空白を保持し、報告の原byteへは加えない。

### Ex option引数と保留継続のbyte由来

rv-exは構文解析用のstrと元のByteTextを分け、parserが借用した引数・remainingの範囲を元入力から切り出す。空のremainingはparserが静的な空文字列を返す場合もあるため、pointerからoffsetを求めず空ByteTextを返す。option lexerの引用解除もByteTextの範囲を連結し、値の代入/+=/^=/-=には原byte列を使う。rawを含むerror_argumentは既存のNative表示変換を共有し、FFをliteralÿへ変換せず<ff>の報告byteへする。通常UTF-8の既存診断規則は保持する。

PendingEx.command、HistoryContinuation.command、PendingHistoryOutput.continuationはByteTextで所有する。環境展開後の同set/後続bar、共通のsave/load完了、ファイル名の解決/省略/警告付き再開、ページャー/undolistには明示的なtext入口を使う。既存str用入口は通常UTF-8のwrapperとして残す。workerの通知ID照合と失敗/取消の所有規則は維持する。

range質問、readonly警告、時刻付きhistory報告、確認置換とstartup load、normal frameの後続、global bodyもByteTextで所有する。逆順rangeの再構築では確定した数字のprefixへ元引数とremainingを連結する。globalは通常UTF-8の検索式とbyte由来を持つbodyを分け、各選択行と再帰実行でも同じtext入口を使う。globalの対象行がない場合はpatternを含むNativeの報告を使う。

シェル本文もByteTextで展開し、literal部分の原byteを既存のOsString要求へ渡す。`:!`、範囲filter、`:read !` / `:read!`、`:write !`と有効な++指定の後でも同じ入口を使う。filename修飾子によるI/O待機では元commandを保持し、解決後に原byte付きの前後本文を再評価する。修飾子の置換構文も元byteで解析し、file/補完と同じ区切り消費と置換処理を共有する。

`:edit`、`:read`、`:write`、`:wq`の通常ファイル名もByteTextで組み立て、引用解除した文字と未引用部分の原byteを保って既存PathBuf要求へ渡す。glob/環境展開用の引用位置は内部文字位置で管理し、要求生成時に元byteへ戻す。`%`/`#`のファイル名レジスタと番号付きbuffer名、通常のfilename修飾子の結果も原byteで保持する。パス解決からの再開では、元commandと要求IDを引き続き使う。raw encodingのfile optionは引き続き未対応として拒否する。editの+commandはByteTextで引用解除して読込要求に所有させ、読込成功後に内側コマンドを実行し外側barを継続する。読込失敗時は両方を破棄し、内側の診断は原byteで保つ。filename修飾子の検索/置換構文は元byteで処理し、通常のwrite等で先頭が+のファイル名とは区別する。

コマンド行で `Ctrl-R` に続けてレジスタを指定すると、Native文字単位で正規化して挿入する。単独不正byteとscalar aliasは文字値へ変換し、サロゲートや上限外の完全Native UTF8単位は保持する。`Ctrl-R Ctrl-R` と `Ctrl-R Ctrl-O` は元バイトを現在のカーソル位置へ挿入する。どちらの挿入方法もレジスタの行境界をCRにし、行単位レジスタの末尾にもCRを付ける。 通常の `Ctrl-R` は登録内容をマッピングなしの生成入力としてコマンド行に戻す。Backspace、カーソル移動、`Ctrl-U`、`Ctrl-W`、別レジスタの挿入は通常の入力処理を使う。CR、Escape、`Ctrl-C` などの保護対象は引用し、レジスタの行境界や制御文字でコマンド行を確定・破棄しない。 空のコマンド行ではBackspaceで通常モードに戻る。文字の残る行の先頭でのBackspaceと、空の行での `Ctrl-W` は入力を継続する。

全producer/継続の移行が完了したという意味ではない。filenameの残る名前環境・番地/他コマンド引数・global検索式・normal本文、input termcode以外の特殊キー値、表示と全入力由来は未完了である。実装済みoption値のraw補完を接続しても、rawの未対応引数をproxy文字として実行せず拒否する。段階的な移行中の拒否を意図的な既知差異として扱わず、M3の残件とする。

### 範囲writeから外部shellへの報告所有

write後のbar継続がRunShellを返す場合、範囲の出力所有をshellの要求IDへ移す。成功writeのkept再表示をそこで確定せず、shell echoと終了statusを同じ診断byte列へ残す。完了済み/別要求/重複通知は追記しない。明示Interruptは取消済みrangeの出力所有だけを解放し、発行済み保存やshell結果の管理そのものを破棄しない。この通知契約の検証と実OS I/O中のNative取消は区別する。

Rootは対話shellのstatus前にNativeと同じ空行を出す。実端末でEnter確認まで終えた結果はShellDoneAcknowledgedでCoreへ渡し、Coreは診断byteを保持してstatus footerを再表示しない。headless/未確認のShellDoneは従来どおりstatusをmessageへ返す。既存filename診断と実行エラーの優先は維持し、端末I/Oやchild実行をCoreへ追加しない。


### 設定可能なcommand行の補完キー

wildchar（既定9）とwildcharm（既定0）はglobal数値optionとして保持する。Typed入力はwildchar、生成入力を含む入力は非0のwildcharmを補完起動キーと比較する。Enter/newlineと生成Escのcommand確定は補完より先に扱う。ShiftTabをwildcharへ設定した場合は前方向、通常のShiftTabは逆方向とする。wildcharを変更した後のTabは通常文字へ戻す。Escを起動キーにした場合は初回補完後だけ状態を保持し、次のEscで取り消す。

ExHandlerのLiteralは通常のキー処理へ戻し、Unavailableは消費する。マッピング右辺の非引用space以降では候補のない補完キーをliteralとして入力できる。mapping LHSの候補とno-match fallback全体は残件であり、右辺の検証だけでmapping補完全体を完了にはしない。特殊なsigned値やUnicode外の数値引用終端も、元の数値identityで補完判定してから通常挿入へ進める。値の解析・照会・現在値候補はByteTextを使い、単byteとUnicode文字、2byteの特殊キー名、longからintへの変換、診断の制御文字変換を区別する。残るmodifier/alias/全入力由来とoption補完全体の検証は継続する。


### isfnameとファイル名補完の語頭

Global文字列isfname/isfはLinux既定`@,48-57,/,.,-,_,+,,,#,$,%,~,=`を持つ。設定前に純粋なFilenameCharactersでNative UTF8の文字表を検証し、不正値はE474で元の値を保つ。160..255を初期filename文字とし、番号/文字/rangeと^除外を順に適用する。単独@は固定Nativeのcase変換対象（ßを含む）、@-@はliteralで、separator後はspaceを飛ばす。範囲外番号/逆順range/不正separatorを拒否し、setlocal/setglobalもGlobal値を更新する。comma-listの演算はwildignore/suffixesと共通化し、重複と削除境界を保持する。

補完語頭は元ByteTextのNative文字単位で走査する。delimiter後はisfname文字またはwildcardまで飛ばし、backtick内では最後の語を使う。isfnameにspaceがあればそのspaceを置換範囲に含める。要求発行時にこの範囲とpatternを所有するため、待機中の設定変更で既発行の範囲を再計算しない。++optionは最初の1語をNativeと同じ9..13番文字またはspaceで終え、space/Tabを飛ばした後からfile文脈へ進む。終端なら空patternを末尾から補完する。raw/non-scalarの設定文法、+command内の別補完、残るquote/入力由来の交差は引き続き未検証である。


### editの+command内の補完文脈

MVPのfile commandではeditだけが+commandを持つ。先頭++optionを除いた+wordが未完なら、その+の次から元ByteText上のoffsetで既存のEx補完ループへ戻す。+wordの終端は9..13番文字またはspaceで、backslashと次の文字は一緒に飛ばす。+wordの走査をgenericなbar/commentより先に行い、完了した+wordの後だけfile tailのterminatorを調べる。file tailはCtrlVと次の文字を飛ばし、直前がbackslashでないbar/newlineを次のcommandへ、quoteをliteralへ進める。w/r/wqの+prefixは従来どおりfile候補になる。

ループの再開offsetは必ず前進させ、再帰やI/Oを追加しない。通常のfile commandではbar/commentの文脈を決めてからfile語を走査する。候補APIのgetcompletion cmdlineはset_one_cmd_contextを1回呼ぶだけだが、物理Tabは返された文脈を繰り返し解析するため、outer APIの空候補を実入力のno-opと扱わない。固定inner API45条件の候補byte/offsetと実入力14条件は一致した。shell PATH等の未実装producer、さらに入れ子の文脈、残るquote/入力源の交差と補完親の完了は引き続き検証を要する。


### shell commandとshell引数の補完要求

補完では `:read!` の引数先頭の `!` と、空白を挟まない `:!!` の2つ目の `!` を候補の置換範囲から外す。実行時のシェル履歴展開は実行側の規則に従う。単独の `:!` の引数にある `++` から始まる語や、`:write !` の直後にある `>` から始まる語はシェルの入力として扱う。

Exは通常FilesとShellFilesを分け、shellの先頭語か引数かを元ByteTextの語頭で判定する。shell文脈のbar/quoteはgeneric Ex separatorより先にfile語の走査で扱い、semicolonは語の途中へ残す。EngineはFilenameCompletionKind（Files/ShellCommand/ShellArgument）を既存の要求contextへ所有し、ID・元command・cursor・置換範囲・取消/遅着/typeaheadのpending処理を共有する。search_pathの所有値がある場合はその値を使い、未指定の場合だけRootが環境PATHを取得する。ExとEngineにfilesystem/environment I/Oは追加しない。

RootのShellCommand producerは、PATH各directoryで実行可能fileを選び、directoryは明示.か現在directory補完時だけ含める。current directoryの裸fileを再びPATH検索せず、空要素と明示.の違いを保持する。各directory内でNative順のsort/ignore/suffix処理を行い、付加したprefixを除き、最初のbasenameだけを保持する。ShellArgumentは通常file候補を使い、両shell文脈でshell用引用を適用する。候補と診断を同時に所有する対話結果と、最初の診断でErrを返すquery wrapperの区別も保持する。追加PATH長制限・permission race・未知environment/raw/control/quote/全入力交差は検証を要し、補完親やM3全体は閉じない。

### 環境変数名と値展開の補完文脈

file/shell補完語が$で始まり、後続の全byteが現在のisidentに属する場合、ExはEnvironmentNamesを返し、置換範囲を$の次から所有する。$そのものはcommandへ残す。EngineはEnvironment kindを既存filename補完要求へ載せ、要求ID・command/cursor照合・取消・遅着・queued inputと候補巡回を共有する。Ex/EngineはOS環境を読まない。$NAME/など識別byte以外を含む語は既存の値展開とfile/shell候補へ進む。既定分類はASCII英数字/underscore、192..255とcase変換対象のmicro sign byteを含み、Unicode scalar全体のis_alphabeticとは区別する。isidentのglobal設定と補完時の適用は次節の文字表を使う。

Rootは環境の名前だけを候補へ使い、各名を99byteへ切り詰め、空名を除き、重複は保持する。Native文字単位でprefixを強制ignorecase照合し、space/Tab/backslash/dotを引用してbyte順に整列する。通常file用wildignore/suffix処理を環境名へ適用しない。取消と期限を候補生成全体で確認する。shell展開のStrict/Ex/Completionを区別し、補完用途のshell非zero終了は空候補へ戻す。起動I/O失敗や取消/期限は既存エラーとして保持する。追加raw/control/99byte切詰めUTF8境界・全入力交差と他producer/一般wildmodeは引き続き検証を要する。

### isident設定と環境名補完の文字表

Global文字列isident/isiのLinux既定値は`@,48-57,_,192-255`とする。isfnameと同じ番号/文字/range/@/除外/commaの文法を既存パーサーで共有し、IdentifierCharactersは初期の256byteをすべてfalse、FilenameCharactersは160..255をtrueとして構築する。識別文字は256以上をfalse、filename文字はtrueとするため、同一のcontains規則へ統合しない。不正更新はE474で以前の値を保持し、set/setlocal/setglobalのいずれもglobal値を更新する。+=/^=/-=は既存comma-list演算を共有する。

補完は要求発行時のisident表で$の後ろをbyte単位に判定し、要求へ元pattern/置換範囲を所有させる。待機中に設定が変わっても、既発行要求の範囲を再計算しない。62直接値とset系306条件、480候補条件・14実入力の参照を用いるが、正規表現の識別文字クラス、evalの名前走査など他の消費経路への設定伝播は未完了として追跡する。環境値展開への伝播は次節の固定範囲を実装・検証する。raw/control文法と追加UTF8切詰め/全入力交差も引き続き検証を要する。


### isident表を所有する環境値展開

`ExpandOption`と`ExpandFilename`は発行時の`IdentifierCharacters`を所有し、`FilenameCompletionContext`も同じ時点の表を保持する。Rootのoption/file/補完前処理は共通のbyte単位の名前走査へその表を渡す。ワーカーが後からEditorの設定を読み直すことはない。既存の要求ID・取消・期限・遅着と入力再開の所有を共有し、Core/Ex/Engineに環境変数の取得やOS I/Oを追加しない。従来の公開展開APIは既定isident表を使う入口として保持する。

`$`の後ろのbyteを識別表で走査し、最初の`{`が識別文字でない場合だけbraced名として走査する。先頭に`{`があれば閉じ`}`も確認する。UTF-8途中の名前もOsStringの原byteで照会し、Unicode文字列へ暗黙変換しない。option値の既存長さ上限・空値・空白・ホーム展開と、file側の後続shell/glob処理はそれぞれの経路で保持する。単回`expand()`の結果と実`:edit`では前処理が異なるため、同じ参照結果へ統合しない。

親が通常ファイルである読込対象のENOTDIRは、空バッファを開きreadonlyと`[Permission Denied]`報告を保持する。Rootの`FileLoadedDiagnosed`を既存の読込要求IDへ返し、Engineの通常読込完了経路で本文・設定・報告を適用する。起動時の読込待機も同イベントで完了する。非同期ファイル名解決の失敗報告は本文カーソルを保持し、生成入力の破棄とTyped入力の再開は既存の方針に従う。

固定参照は12設定×18入力の216条件についてdirect/set/expand/実editを別々に保持する。このうちMainのset216・実edit216、要求発行後の設定変更、実Main/Native44端末条件を検証する。direct216とexpand216はNative-only参照でありMain一致とは扱わない。一般permission失敗、raw/control/長さ上限/UTF-8境界の全交差、起動時VIM/VIMRUNTIME namespaceは引き続き検証を要する。


### setの端末コード名補完

set/setlocal/setglobalの名前補完は、通常optionカタログの後に固定termcap名84個と現在の非空入力termcode名を加える。termcap名は固定表の順、入力名は2byte名の順で、初期profileに対する明示上書きを反映する。空値への変更は候補から除外し、出力termcapとの重複を作らない。bracket名では`<t_xy>`に加えて固定キー名144個を既定順で候補にする。termcap名には既存のignorecase/smartcase判定を使い、固定bracketキー名は常に大小文字を無視する。no/inv接頭辞のBool限定、cursorまでの置換と後続文字の保持、候補巡回は既存のoption補完を使う。

候補取得は所有値とcompile時の固定表だけを参照する。output termcapの値設定・照会や、未宣言optionの機能をこの名前補完で実装済みとはしない。
