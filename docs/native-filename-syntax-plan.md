# filename置換構文の元byte接続計画

状態: T2 / 改訂3。本文replacementの比較用worktreeを固定し、別のdetached worktree `/tmp/rust-vim-filename-syntax-1216ac8`で先行Engine実装を行う。Rootへの持ち戻しは本文replacementの固定Native19群と受入commitの後に行う。goal全体の範囲はM0–M5とリリース確認のまま。

## 判断と根拠

問いは「filenameの`:s`/`:gs`のpatternとreplacementを、どの境界で元byteのまま渡せば、file要求・shell展開・補完を同じ規則にできるか」。調査範囲はEngine文字列置換、Ex filename/shell/補完、既存driverと各回帰。Rootの非同期I/O実装の変更は不要と判断した。`crates/rv-engine/src/ex.rs:598`は元commandをByteTextで既に保持する。Effectのpathは既存PathBufのままとする。

現在は`crates/rv-engine/src/substitute.rs:308`の文字列APIがpattern/replacementをstrで受け、`crates/rv-ex/src/filename.rs:108`のparserもstr sliceを持つ。Ex filename入口`crates/rv-ex/src/executor.rs:1001`とshell展開`crates/rv-ex/src/shell.rs:121`は消費したraw修飾子を拒否する。補完`crates/rv-ex/src/filename_completion.rs:42`もsuffixをstrへ投影している（以上inspected）。

Native `/tmp/rust-vim-native-filename-syntax-1216ac8/native.json`（SHA256 `6880285e578a731c448f36f2f802f2c14b8cf9ab1844403b0fb775ed399f3354`）に8領域×replacement9形の72と、pattern4形×global有無の64、計136入力を保存した。固定Big Vim 8.2.3995の`substitute()`と`fnamemodify()`は全136の結果byte/errorが一致した（executed）。overlong NULをcapture括弧内へ入れる130/131番はE54で元入力を返す。Native processはこの既知2エラーによりexit1。初回observerのexit0固定による失敗と、verboseによるE54診断はfirst-native-failureへ保持した。修正版は136件・エラー位置2件・E54全文を検査する。

追加の実Ex基線は`/tmp/rust-vim-native-filename-syntax-1216ac8/ex-baseline.json`。元commandの同じ7 literal入力でNativeは全7の期待pathへbodyを保存し、凍結中のRoot driverはUnicode対照1一致・元byte6不一致だった（executed）。元Sourceは不変。空結果になるoverlong NULはこの実保存7には含めず、上の136に保持する。

## 選ぶ方式

ByteTextの所有・storage offsetをpattern/replacementまで通す。`as_str()`は構文走査にだけ使い、切り出しは元ByteTextのsliceを使う。既存の本文置換と同じ方式であり、別のraw位置配列を追加しない。

- Engineに静的`substitute_filename_text(name: &[u8], pattern: &ByteText, replacement: &ByteText, global: bool, ignore_case: bool) -> Result<FilenameSubstitution, String>`を追加。既存`substitute_filename_bytes`とstr APIは変換wrapperとして維持する。Regexの既存`compile_string_text`とReplacementの既存`compile_text_mode(..., string_mode=true)`を使う。
- Exの`Substitution`はpattern/replacementのByteTextを所有し、`used`は元suffixのstorage offsetを返す。`modify`/`modify_with`/`valid_unnamed`へsuffixのByteTextを渡す。lexical/path修飾子のASCII走査は維持する。消費したrawが許可したpattern/replacementの外にあれば実行前に拒否する。
- filename入口、shell展開、補完は元sourceからsuffixをsliceして同じparserへ渡す。Ioで要求する`:p`等は従来のASCII Stringのまま。再開時は元commandを再parseし、返却pathの個数と既存request ID照合を維持する。結果の`used`で元sourceを進め、出力byte長で進めない。
- 回復可能なregex診断は元filename/valueと診断の両方を保持し、後続`:t`等と既存の表示/ACKへ伝える。未対応regex/式置換は従来どおり失敗にし、空の展開結果も従来どおりエラーとする。

費用はEngine1、Regex2、Ex4、既存driver1とテスト/CI。比較案の「str APIの横へraw位置配列を付加」は呼出し元ごとのoffset同期と継続状態を増やし、同じByteText所有を二重化するため採用しない。既存の拒否を外すだけの案は元byteを失うので採用しない。永続形式・依存crate・外部通信を増やさない。

## 不変条件と範囲

buffer、検索/置換履歴、registerをfilename置換で変更しない。name入力のNUL終端、CR/LF/string-mode、raw literal/引用/大小変換/capture、0幅前進はNativeの既存規則を維持する。str wrapperの既存利用者と返却形式を壊さない。原raw拒否3入力のうちfilename replacementの1入力はNative positiveへ移し、file optionと+commandの同じ2入力は拒否回帰のまま維持する。

raw delimiter、raw file option、raw +command、全producer/表示交差、Native UB10、M4/M5はこの接続の完了に含めない。これらは未達のまま別途進め、既知差異へ移さない。open_questionsは0（goalの規定どおり、未記載事項はNative観測で判断する）。

## 実装順と検証

1. Native136をfixtureとして固定し、既存str投影経路の先行失敗を確認する。型付きEngine入口と既存wrapperを実装し、同じ136の値/診断、履歴不変、既存string-mode/Native UTF8 6120を検査する。
2. parserとfile要求を接続し、raw pattern/replacement、連鎖修飾、`:p`の往復、stale応答、後続barを検査する。shellと補完を同じ所有型へ接続し、元filename回帰を保持する。
3. 既存driverに明示的byte入力だけを追加し、通常str入力の出力を維持する。Native136の実driver比較と、file編集/保存・shell argv・補完の実Main比較を追加する。fixture期待を1か所破損した対照が失敗することも確認する。
4. fmt/clippy/全Rust test・拡張有無build・debug例/releaseを実行。比較source/runtime/helperを固定し、既存string-mode179/bytes回帰/Native UTF8 6120とfilenameのPTY群、新入力を比較する。監査後に証跡保存・文書・commit。

この計画が誤りなのは、同じByteText fieldでもfilename parserの消費位置がNativeと異なる場合、または136で既存string-modeと共通化できない差が出る場合。その時は該当入力を保存してparser/文字列モードの境界を診断し、拒否を無条件に外さない。現在のNative136は製品の受入ではなくoracleである。実装後は本書の手順を検証結果へ置換し、型/APIの唯一の定義はコードへ戻す。


改訂2の隔離規則: 新worktreeはRootのtracked/untracked 1229fileをcopy2し、非doc1199file一致をsource-before.jsonへ保存した。独立targetだけでRustをbuildする。本文比較のfollowup source/runtime/helperへ変更しない。Rust buildは同時1本とし、比較は既存followupの同じ監督1534231を継続する。元19群の完了前に次の修正をRootへ持ち戻したり、元19群の受入へ読み替えたりしない。


改訂3: 既存compile_string_textを呼ぶだけで136全件が通るという前提は先行検証で反証された。ByteText API接続では128一致・過長A/NULの8差。最初のparser幅補正は新136を通したが、既存の過長star/結合記号2回帰を壊したので撤回した。固定tagのregexp_nfa.c:2139–2173/6356–6420とregexp.cのgetchr/skipchrを読み、pattern側のcanonical幅による継続byteのatom化は維持し、入力側のmarks照合を同じcanonical幅のsource歩進へ直す。raw NULのpattern終端はlexerで維持する。修正後にNative136、追加のmatchstrpos48、既存Native32/負lookahead、Regex/Engine全852が成功した。旧matcherへ実際に再compileした48対照はexit101、修正へ戻すと成功。copy2の古いmtimeにより再compileされなかった最初の対照は無効として保存している。

Exの原raw拒否はfile3＋shell1の計4入力だった。fileのreplacement1とshell1を、同じ元入力のNative実write/printf観測後にpositiveへ移し、file option/+commandの元2を維持した。raw delimiter拒否を別途追加。Native実writeのreplacement7＋元拒否1＋raw pattern16は計24のfixtureとして保存先/補完/shell要求で検査する。パス解決後のraw保持/stale IDも検査する。実Main・実driver136/既存6120・標準全gateはこの段階では未検証である。
