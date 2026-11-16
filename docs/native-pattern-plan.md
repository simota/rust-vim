# 元バイトを保持する検索パターン

M0〜M5全体の目標は維持し、raw `+command`と検索番地に必要な正規表現入力を接続する。ユーザーの既存指示に従って質問せず判断する。ここでライブラリの実装完了やM3親の完了を宣言しない。

## 実測で固定した規則

`scripts/collect-native-patterns.py`は固定Big Vimの既定backendで32条件を採取し、`crates/rv-regex/tests/fixtures/native_pattern_lexing.rs`を照合する。これはNative側のgoldenであり、まだRootのpattern APIの成功ではない。

- FF単独はUTF8のÿを一文字、引用したFFは二文字消費する。FF patternはÿ＋結合文字も消費するが、普通のUTF8のÿ patternでは同じ本文に一致しない。
- 非正規UTF8のC0 AAは通常の`*`へ変換できない。未引用は`**`に一致せず、引用すると一文字の`*`に一致する。
- D800、110000、5/6byte値はliteral/引用/集合で受理される。引用した場合は二文字を消費する。exactの不一致、正/負の集合、非scalar間の範囲と範囲外、結合文字の有無も採取した。

固定8.2.3995のregexp.cのpeekchr/skipchrとregexp_nfa.cのnfa_do_multibyteを読むと、文字値、元のUTF8列幅、符号化後の文字幅が別々に使われている。nfa_do_multibyteは元位置からの結合列長とutf_char2len(c)が違うか、先頭文字自体が結合文字ならcomposing atomを作り、元位置＋その列長へ戻る。引用の元位置にはbackslashも含む。文字値だけへ変換して既存str parserへ渡す案は、この実測を壊すため採用しない。

参照元は上流タグの[regexp.c](https://raw.githubusercontent.com/vim/vim/v8.2.3995/src/regexp.c)と[regexp_nfa.c](https://raw.githubusercontent.com/vim/vim/v8.2.3995/src/regexp_nfa.c)。採取した上流ファイルと既存cacheのSHA256が一致することも確認した。

## 接続する形

```text
Root/Ex/Engine → rv-regex → rv-core
                         （既存の依存方向を維持）

ByteTextの元byte・格納位置
    → Native文字値と元byte範囲を読む字句処理【新規】
    → literal/composing/集合のAST【31bit値を追加】
    → Emitterの文字値predicate【新規】
    → 既存WordNfa/Atom/原byte Snapshot → 元の格納範囲
```

1. `Regex::compile_text`とstring-modeの対になる入口を追加し、既存str APIは同じ既存経路を保つ。byte-regex-driverは`pattern_bytes`を受け取り、元の`pattern`入力も保持する。最初の受入はライブラリ入口から検索結果まで通し、型だけを追加して終えない。
2. 字句処理はByteTextの由来と元byte位置を持つ。Native文字値は既存のNativeCodepointで制限する。Sourceの位置、UTF8列長、canonical幅を混同せず、引用による再解析とcomposing atomを表す。ASCII構文判定を全入力のcanonical String化で代用しない。通常のUTF8で動いている既存parserの規則は保持する。
3. Nativeのliteralとcomposingを表すAST、および31bitの集合要素/範囲を追加する。集合のnon-scalar可否を現在の2bit maskだけで表すと、D800/D801や110000/110001を区別できない。値/範囲のpredicateを持たせ、scalarに該当する部分は既存のclass生成とcasefoldを使う。
4. 既存Atom guardへexact/rangeの比較を接続する。regex-cursor/fancy-regexへ不正なUnicode literalを渡さない。Native値があるpatternでは、通常のprefilterやfancy単体が実際の一致を決めないようにする。Broadな内部programを使う場合も、必ず実文字値を検査する既存coordinator NFAで結果を決める。ASCII/Unicodeの既存高速経路を一律に落とさない。
5. regstart/native_startと後読み幅にもNativeの文字値/符号化幅を接続する。Nativeだけを無条件にhintなしへ落とすと、本文の非正規NUL後の探索規則が変わる可能性があるため、その経路も受入へ含める。

## Engine・Exへの順序と失敗経路

```text
検索入力/検索番地のByteText
    → 元byteを検索registerへ保存 → 字句解析/compile
                                   ├─ 失敗 → 既存の検索履歴更新規則＋元byte診断
                                   └─ 成功 → Snapshot検索 → cursor/offset更新

:edit ++option +word filename
    → 元byteの引用除去 → Load要求 → FileLoaded
                               ├─ 失敗/割込 → 元の取消経路
                               └─ 成功 → 所有入力queue → Ex/Normal
                                                         → 外側barの継続
```

Engineの検索履歴は既にByteTextだが、search_address/Regex::compileへstrを渡している。ByteTextの検索入口とnormalize処理を接続し、str wrapperを残す。空pattern再利用、方向、offset、失敗時の履歴、検索registerの元byteをそれぞれ保持する。ExのRangeSpecにあるpatternのsliceは元sourceから切り出し、番地解決後の数値化・非同期継続へ再接続する。

原byteの未知commandのE492はcf6b47bでMessageLineへ接続済み。pattern compile/検索失敗の診断は別に検証する。raw plusの早期拒否は、ライブラリ・検索状態・番地・診断・load後実行を接続し、元の状態/実PTY比較が通ってから外す。Load/confirm/Quit/interruptと外側barの所有は、b667cffの既存queueを再利用する。

## 検証と残件

Native32件をRustの新入口へ同じ入力/期待値で対応付け、先行redから実装する。固定参照の元byte・範囲・captureを比較し、元の正規表現/Ex corpusとassert/deadlineは減らさない。string-modeの32件だけでbuffer/search modeを証明したとは扱わず、前turnの検索番地4件と元の番地/検索状態/実PTYも対応付ける。compile失敗を一致なしへ読み替えない。

parser変更後は最新の固定sourceで正規表現/Ex各30分以上のfuzzを実施し、元corpusを保つ。既存のstr parserとassertに加え、新ByteText入口へも不正UTF8の入力を渡し、UTF8変換の失敗で新経路を丸ごとskipしない。元の標準gate・I/O境界・依存方向も確認する。元の置換UB10、M3親、M4/M5、最終cloneの全CIと性能目標は別の未達要件として残す。参照版/backend変更、PUAやU+FFFDによる代用、全入力のcanonical化、元コーパスの縮小、未対応を既知差異へ分類する案は除く。
