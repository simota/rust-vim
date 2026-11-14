# M3 正規表現の対応と検証

基準はCIと同じ、配布元のVim 8.2.3995を`--with-features=big`でビルドしたもの。OS配布元の追加パッチを含むVimとは区別する。実行時は`RV_REGEX_VIM`で指定し、構文と非線形のartifactへ実際の実行ファイル名と`--version`を保存する。

## 対応表の下限

`scripts/differential-regex-nonlinear.py`の`requirement`付き入力は、対応表の各構文を検証する明示的な120件である。文字列から構文を推測して数えず、各ラベル5件以上・合計100件以上をassertする。対応ケースのVim/Rustいずれかがエラーなら失敗する。一致しない入力も双方の正常な不一致結果として比較する。

| 要求 | ラベル | 件数 | 入力の性質 |
| --- | --- | ---: | --- |
| very magic / magic / nomagic / very nomagic | `magic_v`, `magic_m`, `magic_M`, `magic_V` | 各6 | literal、dot、反復、group、選択、collection |
| 最短反復 `\{-}` | `non_greedy` | 12 | 省略・上限・下限・固定回数、日本語、magic切替 |
| `\c`, `\C` | `case_flags` | 12 | ignorecase/smartcaseの3設定と4パターン |
| `\zs`, `\ze` | `match_bounds` | 12 | 開始・終了・多重指定・捕捉・空報告範囲 |
| `\<`, `\>` | `word_boundaries` | 12 | 両端、片端、日本語、underscore、句読点 |
| `\%V` | `visual` | 12 | 開始・終了・両端、選択肢、ASCII/日本語のbyte範囲 |
| 後方参照 | `backreference` | 12 | group1/2、反復、Unicode、不一致 |
| `\@=`, `\@!`, `\@<=`, `\@<!` | `lookahead`, `negative_lookahead`, `lookbehind`, `negative_lookbehind` | 各6 | 正/負、前/後、日本語、一致/不一致、可変幅 |

120件と、両実装が拒否する反復とアサーションの連接1件は元33,270件の後ろへ追加する。全33,391件で一致範囲、全10捕捉、捕捉の生byte、エラーを厳密比較する。結合文字、改行/NUL、casefold、Nativeの候補選択と状態の寿命も既存入力へ保持する。artifactは`target/regex-nonlinear-differential.json`。

## 未対応構文をliteralへ近似しない監査

固定Vimの`src/regexp_nfa.c`の`nfa_regatom`、`nfa_regpiece`、`nfa_regconcat`と、`src/regexp.c`のエンジン選択を、[ast.rs](../crates/rv-regex/src/ast.rs)の`Lexer::tokens`、`special`、`class`、`builtin`、Parserへ照合した。認識する構文ファミリごとに、実装か明示的エラーへの経路を確認した。

| 構文ファミリ | 実装の扱いと根拠 | 実行証拠 |
| --- | --- | --- |
| magic、caseフラグ、制御文字、通常文字の引用 | `tokens`でモード/文字を解釈する。Nativeが通常文字にする未定義の引用もliteralにする | nonlinear、syntax、controls |
| dot、行頭/行末、単語境界、group/非捕捉group、選択 | `special`とParserでAST化する | nonlinear、基本regex、words |
| `*`, `+`, `?`, `=`, 回数と最短反復 | `special`とParserで解釈し、不正な数値/対象なしはエラー | nonlinear、syntax、rv-regex単体 |
| 4種のアサーションと`\1`〜`\9` | 対応。未定義の参照、`\@>`、数値付き後読みはエラー | nonlinear、syntax、rv-regex単体 |
| `\zs`, `\ze`、外部捕捉`\z(`と`\z1`〜`\z9` | s/eを実装し、それ以外のz構文は`tokens`でエラー | nonlinear、syntax |
| `%`構文 | `\%(`と先頭/末尾の`\%V`だけ対応。中間のVisual、位置/mark/現在位置、ファイル頭尾、数値文字、合成文字、任意文字列、カーソル、エンジン指定はエラー | syntax、rv-regex単体 |
| `\&`、前回置換の`~` | magicで演算子になる場合に`special`でエラー。引用された通常文字とは区別する | syntax |
| 組み込み文字クラス | `dDsSxXoOwWhHaAlLuU`は対応。`fFiIkKpPZ`は`tokens`でエラー | syntax、controls、単体 |
| `\_`拡張 | dot/collection/行頭尾/対応済みbuiltinだけ実装。未対応builtinの大文字側もエラー | syntax、controls |
| collection/POSIX | 通常範囲と12種のPOSIXは対応。ident/keyword/fname/tab/return/backspace/escape、数値指定、認識された等価クラス/照合要素、改行を端点とする範囲は`class`でエラー | syntax、controls、全scalar POSIX比較 |
| 閉じていないcollection、複数文字の等価クラス様表記、クラス内の未知の引用 | Nativeがliteralにする場合だけ同じ扱い。未知の引用はslashも含める | syntaxの`string_oracle`を含む全比較 |
| 後方参照/アサーションと改行消費の組合せ | [lib.rs](../crates/rv-regex/src/lib.rs)のcompileで行単位契約を検査してエラー | rv-regex単体 |
| 深さ、group数、バックトラック上限 | パース/コンパイル/実行エラー。無制限の近似実行はしない | rv-regex単体 |

`scripts/differential-regex-syntax.py`は元2,045件の入力と順序を保ち、現在位置・mark比較・外部捕捉・大文字の未対応クラス・数値付き後読み100件を追加する。計2,145件の内訳は、対応一致1,765件と明示拒否380件。拒否のうちNativeもエラーになるものは47件、Nativeでは認識されるがRustで未対応とするものは333件である。拒否380件をNative一致件数へ加えない。artifactの`cases[].rejected`と両実装の全結果から区別できる。

この監査は、Vimの全正規表現機能の実装完了を意味しない。対応範囲は設計書の表と上記のAST/実行契約であり、未対応はエラーにする。置換文字列とExのコーパス、M3全体の通過条件、M4/M5は別の未完了項目である。過去の30分Parser fuzzはparseだけが対象で、実行エンジンのfuzzとして数えない。


## Native UTF8の完全な2〜6byte形

`differential-native-utf8-regex.py`は34,446観測を持ち、24,076件の範囲/物理捕捉、4,845件のbuffer開始位置、5,525件の既存方針による明示拒否を区別します。数値文字・fFiIkKpP・POSIX ident/keyword/fnameは従来の拒否方針のままで、一致件数へ加えません。cursor_start指定はNative cursor()の合成位置正規化だけを比較入口へ反映します。旧24,192の直接検索条件は変更しません。

`differential-native-utf8-substitute.py`は2,890件の保存byte/cursor/undo-redo、同-filename.pyは6,120件の文字列置換byte/error、同-states.pyは566件のu32本文/全register/mark/履歴/file options/実保存byte、pty-native-utf8-regex.pyは36件の実端末保存/undo-redo/端末復元を比較します。参照は従来の固定Vim8.2.3995（patch1-3995）です。追加patchを含むシステムVimは矩形末尾markや非線形で異なるため、固定版の代替に数えません。

この範囲は完全な原UTF8文字単位の評価と捕捉変換です。ここで発見した単独不正byteの捕捉8差とVisual小文字化のASCII先頭書換え4差は、後続の3615856で修正しました。基点5e96605の実行物でも、既存の`differential-native-case.py capture` 1,206件と`visual` 1,356件の保存byte/cursor、`differential-native-case-states.py` 120件の本文/register/mark/履歴/file options/保存byte、`pty-native-case.py` 48件の保存/undo-redo/終了/端末復元が固定Big Vim 8.2.3995と一致しました。証跡は`/tmp/rust-vim-m3-case-audit-5e96605`です。比較前後の全source 1,072件・実行物2本・helper2本・固定NativeのSHA/modeは不変で、全4群がexit0、比較processも終了しています。これはこの2件の残件記載を訂正するものであり、部分捕捉/Native UB10等を解消済みへ変更せず、M3全体の完了とも扱いません。
