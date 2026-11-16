# 原byte置換文字列の接続計画（改訂2）

対象はM3の置換文字列・置換履歴・確認表示。現行global/検索式の17群比較が終わり受入commitを作るまでは製品source/runtimeを変更しない。質問はせず、基準Big Vim 8.2.3995の実測を判断に使う。filename用string modeのraw引数、raw plus、元置換UB10、M3親/M4/M5の完了はこの段階へ含めない。

## 判断に使った実行済み基線

/tmp/rust-vim-native-replacements-8fdf8f0にNativeの36領域×7構文=252条件、元source/command/保存byte/cursor/検索registerを保持する。現行の同じex-driverはUnicode対照14一致/raw238不一致。通常84条件の7一致/77不一致の記録も残す。いずれもsource/参照/driverのhashと属性を保持した。実装済みとは扱わない。

- FF literalはUTF8ÿへ再符号化する。引用したD800は元の先頭EDの文字íとなり、元unit全体を消費する。
- overlong 0は以降の置換展開を切り、overlong LFは行内NUL、overlong CRは改行となる。overlong backslashは最後の引用除去にも作用し、後続captureや改行を変える。
- `A`に続くoverlong U+0345は元3byteのまま残る。先頭のoverlong U+0345だけなら通常UTF8へ再符号化され、大小変換でΙとなる。各scalarを一律に再符号化する案はこの反例で棄却する。
- 不正単独FFと正規UTF8ÿに続くoverlong U+0345も区別する。前者は後続を別の基底文字として再符号化し、後者は結合部分の元byteを保つ。Arabic lam/alefの後続raw部分も保持する。
- programmaticな確認8PTYではFF質問は`<ff>`、D800は`<d800>`、overlong 0は`^@`。5/6byte値は元commandの背景文字とcursorが残る。数値引用6PTYとregister入力の経路はこれと同じではない。入力経路での変換を置換rendererの変換へ混ぜない。

## 選択する所有と入口

既存ByteTextを使う。Stringにsidecarを足す案は、PreviousSubstitute/previous_replacement/tilde/確認の所有を別々に同期する必要があり棄却する。parse時の全面canonical化は引用の先頭byteと後続結合byteの区別を失うため棄却する。永続format/依存crate/スレッド境界を増やさない。

1. `substitute.rs:22`のPreviousSubstitute.replacement、Replacement.source、ReplacementPart::Literal、`lib.rs:555`のprevious_replacementをByteTextへ移す。元str公開APIとfilename用compile_modeはwrapperで残す。現行のpatternだけtypedなsubstitute_textも残し、pattern/replacement両方を受け取るsubstitute_bytes/without_lines_bytesとprepare_substitute_textを設ける。private compileは元ByteTextを受け取る。
2. tilde展開は元ByteTextをpush_textし、backslashに続くNative unitも元sliceを保つ。compileの引用は変換済み文字をLiteralへ混ぜず、新しいQuoted(ByteText)として元の基底文字/結合範囲を保持する。render時に元unitの先頭byteを文字として出し、元の結合sliceをそのまま付ける。raw_utf8_atの基底unit全体を消費する。通常scalar/数字capture/既存escape/式置換拒否の順序は変えない。
3. `case.rs:75`のcapture経路を一括変更しない。literal専用経路で`substitute.rs:195`の既存native_string_stepを利用し、基底文字だけを再符号化/大小変換し、後続の結合文字/Arabic連結の元sliceをコピーする。raw UTF8の制御値は既存finishへの直接出力、通常escapeから作った制御値は既存write_quotedを使う。これを混ぜるとoverlong CR/LF/0/backslashが壊れる。
4. `confirm.rs:79,723`の質問を、元source byte・表示・physical cursorへ分ける。質問全体を共有formatterへ渡し、先頭結合文字をsource単体の表示へ変換して空白を余分に追加しない。legacy値の背景とcursorは既存CommandLineEcho/NativeScreenの純粋な描画を再利用する。通常/readonly/起動時・長い質問の既存中央省略とcanonical入力の所有を保つ。
5. EngineのNative252と既存capture/string-mode検証が通ってから、Exのreplacementを元sourceのsliceとしてprepare/実行へ渡す。pattern/replacementのparse済み範囲だけrawを許可し、delimiter/flags/count等の未接続raw拒否は残す。現行のraw拒否testを消すのではなく、同じreplacement入力をNativeの正しい保存byteのpositive回帰へ移し、flagsの拒否は保持する。

## 順序と受入

① Engineの型・展開・literal経路と先行redの252 golden → ② 質問と旧str/string-mode/readonly/canonical回帰 → ③ Ex入口と同じ252比較・物理入力/継続/undo → ④ 標準fmt/clippy/全test/拡張有無build → ⑤ source/全実行物を固定したNative比較と証跡保存 → ⑥ 文書・commit。

①〜②の間はEx raw guardを残す。③でraw replacementを許可する前に、確認・readonly・非同期再開へByteTextが届くことを実行で確かめる。失敗やCtrl-Cは元の入力queueとTyped応答の処理を使い、後続Exを独自queueへ移さない。

予測は、元Native252の保存byte/cursor/検索register、確認画面/physical cursor・回答後/後続操作・実保存・終了/TTYが一致し、既存の置換963/引用465/確認480/Native UTF8 2890と関連PTYが不変であること。最大の未証明点は、literalのunit境界と質問のphysical投影が全入力経路で既存helperだけで表せるか。①のgoldenと②のNative画面比較で反証し、差が出たらguardを外さず原因を分離する。

#TODO(agent): UNVERIFIED — 実装前の計画。programmatic/数値/registerの確認画面差と長いlegacy質問は受入未達。raw置換guardの解除やM3完了をこの計画で主張しない。見直し対象はNative252と確認PTYに対する反例。

## 改訂2の反証と最小probe

初案をRootに触れない/tmpの独立Rustプログラムで実行したところ、Native252のうちliteral/引用/大小変換/改行の対象180に先立つ150条件で4差が出た。FF/C3の引用後にraw U+0345を誤って結合し、lamの引用後には元のArabic連結を失っていた。変換後の文字だけでgroupingし直すことが原因で、Quotedは元unitのgroupingを持つ必要がある。

Quoted(ByteText)を追加した2版目は元150と追加escape/結合30の180条件すべての出力byteが一致した。入力252行を生成中に読む誤ったprobe実行は100行分の部分結果とJSON読取失敗として別保存し、完了済みデータの全hash/252行数を確認後に180を再実行した。これはliteral変換方式のprobeであり、Engine/Ex/cursor/history/確認/実保存の受入ではない。Rootのsource/targetを変更せず、既存Core/tableを読み、実行物は/tmpへ出力した。

programmaticの確認8は全保存/TTYを採取済み。register入力は最初の7でFF→Unicodeÿ、5/6byteの質問cursor等の差を確認し、8番目のoverlong 0では予測が外れた。追加観測でregister経由は行内NULを挿入し、raw source C080の置換出力なしとは異なることを確認。入力による変換をraw rendererで補正せず、元sourceが何かをfixtureごとに保持する。設定ファイルのUTF8制限はdesign.mdの規定であり、これを迂回してrawを渡す方法は作らない。


## 確認表示の追加診断（改訂3）

Engine本文252は成功したが、確認の先行testはoverlong Aのlogical byteがC181のままでNativeの41と異なった。画面へ出す時点ではcanonical再符号化が必要で、これは置換本文の元slice保持とは別のconsumerである。Native質問alias8ではlam＋raw alefはFEFBへ整形される。元byteを保持する所有は変えず、質問を作る時だけNative unitを走査し、画面用canonical値とArabic presentation formへ変換する。

```text
元replacement ─┬─本文renderer → 元引用group/結合slice保持
               └─全caption → 画面unit＋結合列 → Arabic形/UTF8再符号化
                                  ↓                      ↓
                       invalid byteのrun境界保持    logical message bytes
                                  ↓
                        属性を含むNativeScreen cache → physical cells/cursor
回答 → gotocmdline相当の質問消去 → 次候補 → 次の質問
```

Vim v8.2.3995のex_cmds.c:4302はprefix/source/suffixを一つのsmsg_attrで出す。別々の呼出とする仮説は棄却し、full captionを維持する。message.cの翻訳によるrun境界とscreen.cのglyph/属性cacheは保持する。常に描くStream案は撤回し、message属性をcellに含める。既存E486のmessage_displayは元cached動作へ戻す。質問の回答後はVimのgotocmdline(TRUE)に対応して消去し、同じ5byte質問でも初回cursor33/残留uと2回目cursor32/残留なしを区別する。

参照（公開上流のreadのみ）: https://github.com/vim/vim/blob/v8.2.3995/src/ex_cmds.c 、同じtagのmessage.c / screen.c / mbyte.c / arabic.c。Unicode presentation formの数値表はUnicodeDataの分解値から生成し、Vimの対象文字集合とjoin条件へ限定する。新依存は増やさない。

予測: question-alias-red.logのlam/alef byte差を画面専用整形で解消し、追加8質問と既存8質問のbytes/cells/cursor/回答後本文が通る。repeat-questionのNative3条件は、質問を消さない現状ではfiveの2回目cells/cursorに差を生じ、回答時消去で全一致する。長い質問/readonly/起動時/実Mainの比較、Ex guard解除は依然UNVERIFIED。


### 本文consumerのArabic投影（followup）

基準Vimの本文9と起動3により、質問だけでなく本文の表示にもArabic字形選択が必要と判明した。保存/検索のByteTextは保持し、元Lineのnative_character/native_previous_byte/native_next_byteから前後を読むarabic_displayを既存shape表へ接続する。TextMetricsとViewが同じ投影を使い、隣接するlam/alefだけを1セルへまとめる。markが間にある場合は別形、ligature後のmarkはNativeと同じ消費とする。0セルalefのcursorは先行ligatureセルへ投影する。一般messageのcontrol翻訳/canonical化全体を本文へ流用しない。

検証: Native9本文goldenと別採取9末尾cursor、実Main起動Arabic3/numeric6の全画面・保存・TTYが成功。恒久PTY22/起動39と全標準gateは追加後の実行待ち。初期runtime3の未整形本文と全ソース/実行物はthird-runtimeに保存済み。
