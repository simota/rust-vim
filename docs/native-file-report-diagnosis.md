# 元byteのfile報告が失われる境界

状態: 原因を確認済み、修正は未実装。filename構文の接続とは別の既存不具合で、M3のfile/表示残件として扱う。新しい既知差異や人の確認待ちにはしない。

## 実測

`/tmp/rust-vim-native-filename-syntax-1216ac8/main-pty.json`は5入力×write/edit/shell/patternの20 Main/Native対。元Source、保存内容、target、実child argv/TTY、終了、端末復元は全20一致。全画面/cursorの比較では16対一致、patternのsurrogate/above/five/sixの4対だけinitial footerが異なる。全20のafter-command/after-edit画面は一致した。

| 起動名の末尾 | Native initial footer内の名前 | Root |
| --- | --- | --- |
| ED A0 80 | `input<d800>` | `input`＋U+FFFD×3 |
| F4 90 80 80 | `input`＋U+FFFD×1 | U+FFFD×4 |
| F8 88 80 80 80 | `input` | U+FFFD×5 |
| FD BF BF BF BF BF | `input` | U+FFFD×6 |

Main-firstへ元helper/全20結果/logを保存し、使用したNative/Main/decoder/helperのSHA/属性不変を確認した。さらに`startup-label-baseline.py/json/log`で本文replacement段階の旧Mainにも同じ4起動を実行し、Native/旧Root/次filename実装のinitial screenがそれぞれ同一であることを確認。filename構文APIや新しいRegex修正による回帰ではない。

## 原因と影響範囲

```mermaid
flowchart LR
  A[PathBuf 元OS byte] --> B[HOME prefixを短縮]
  B --> C[Path::display でString化]
  C -->|ここで元byte消失| D[filenameとflags/countのformat]
  D --> E[TextCursorMessage]
  E --> F[Viewのstatus描画]
```

`crates/rv-engine/src/loading/startup_read.rs:153`の`file_report_name`が、HOME短縮時のtailと通常pathの両方を`Path::display`で文字列化する。`loading.rs:939`のstartup/edit報告がこの名前を`String`へ埋め、`loading.rs:1154`から`show_file_read_report`へ渡す。そこでmessageのbyte列を作っても、既に元の不正UTF8は戻せない。HOME短縮そのものはPathのprefix操作なので元byteを保持できる。

同じhelperはread、write、startup insert/put/substituteにも呼ばれる。`file_read_report`の退避先とRootの`config/startup.rs:147`もStringで受けるため、単にstartupの見える文字だけを書き換えると別consumerや後続継続へ同じ損失が残る。

## 次の実装前に確定すること

- file名と報告全文を元byteのまま所有し、既存MessageLine/ByteTextを使う。PathBufと実I/Oの名前を表示のために書き換えない。
- screen描画とtermcap前のprintfを区別する。本文replacementで導入したNative formatter/echoを再利用する境界を、Nativeのfile報告呼出しと追加観測で確定する。
- HOME短縮、長い名前の左省略、flags/count、ACK/More、stale I/O、警告優先度、reportsの取得/解除を維持する。Stringの既存public wrapperを残す場合もRootの実consumerは元byteを使う。
- Nativeの追加oracleは単独FF、過長A/NUL、control/mark/Arabic、幅境界、read/write/edit、設定内のprintf/遅延load。初期4差を先行testにし、元のfile報告/IO/PTY回帰も保持する。

この診断は設計確定や修正済みの主張ではない。次は上流file報告と既存MessageLine継続を読み、型付きの全文所有と表示cacheを決めてから実装する。Main20の4差を成功へ数えず、filename構文の実Main全体も未受入のままにする。
