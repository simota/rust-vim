# 元byteのfile報告が失われる境界

状態: 起動/editと起動継続/printfの修正をRootへ反映し、診断後のfile報告分岐も回帰で修正した。Root全体検証は実行中。read/write/range/global/readonly等は未完了。filename構文とは別の既存不具合であり、新しい既知差異や人の確認待ちにはしない。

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

## 追加の実測

- 起動42と元Main20はNative比較で全一致。隔離実装の標準2388とNative2の既存11群が成功し、恒久53のobserverのstr(source).encodeをos.fsencodeへ直したNative3も全53一致・source/runtime/helper監査差異0。実runtime41はNative2/3で同一。証跡は/tmp/rust-vim-native-file-report-ecc2e98/native2-preservedとnative3-preservedに保存した。
- 診断後の分岐にはeditor.message()の再String化が残っていた。新しいstartup_raw_report.rsはRootと第2段階持ち戻し直後の双方でFFの表示が�/Native <ff>となりexit101。file報告が現在のmessageを所有している場合だけmessage_bytesを保持し、一般診断は既存MessageLineの改行を保つ修正で、新しい7入力と既存config31testが成功した。Root全体gates3/Native4は未受入。
- 保存済みの第1段階実Mainでread/write/edit×14領域の42対を実際に行った。元file/独立saved/終了/TTYは全42一致、表示17差。FF/surrogate/above/five/six/過長A/NULのread/write14と、control/C1/Arabicのwrite3である。入力途中/報告後/移動後/再描画をすべて保持した。SourceString化と保存報告の非Native描画が残るため、第3段階の先行失敗とする。
