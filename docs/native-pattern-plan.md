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


## Engine接続前に確認した追加境界（a6cfde2）

ライブラリ入口からdriverまでの固定32条件は639787eで受入済み。次の接続のNative18観測を/tmp/rust-vim-engine-search-a6cfde2/observations.jsonへ保存した。同じ6領域（FF、UTF8ÿ、D800、110000、5byte、6byte）について、検索registerからn、Normal検索入力、検索番地を区別する。Nativeは全て対象行へ移り、register/番地のFFは元FF、Normal入力のFFはUTF8ÿを検索registerへ保存した。現行RootのNormal/番地12比較はUnicode対照等3一致・9不一致。これは実装前の基線であり、受入件数ではない。

既存のsearch_pattern/search_slot_patternとcommand_lineはByteTextだが、input.rsの検索確定がas_strを渡し、search.rsの正規化とcompileがstrへ落とす。さらにSearchHighlightRequest.pattern、IncSearchRequest.previous_pattern、repeatの保存検索がStringである。compile呼出しだけを変えても、入力・preview・dotの元byteが戻らないため、次の所有境界を揃える。

```text
command_line: ByteText → 正規化したByteText → search_pattern / slot → compile_text
                              ├→ 保存した検索入力: ByteText → Nativeキーのdot再生
                              └→ highlight/preview要求: ByteText → worker → compile_text
Exの所有source → patternの元slice: ByteText → search_address_text → 同じ検索状態
                                                 └失敗→ 元byte付きMessageLine
```

- Engineには元のstr関数をwrapperとして残し、ByteTextを受け取るsetter・検索番地・正規化入口を設ける。後方検索の引用除去とoffset/連結検索は、元sourceのsliceから出力し、proxy文字のStringからByteTextを作り直さない。空pattern再利用、失敗時のregister更新、方向・count・wrapとoffsetは元の規則を保つ。
- 検索確定、n/N、highlight/previewの実compileをcompile_textへ接続する。要求のpattern/previous_patternとcache identityはByteTextで所有し、表示用Stringと元ByteTextを二重に保持して食い違う状態を作らない。版・本文共有・ID・取消・遅着/重複・Visual範囲の照合と、workerエラーが通常messageを上書きしない規則を保つ。
- operator検索の保存入力もByteTextで持ち、既存のNative文字値を読むキー復号へ接続する。保存した検索をchars()でproxyキーへ変えない。検索を含むdot変更、macroと数値入力/物理入力の再生を区別して検証する。
- Exは既存RangeSpecを元sourceへ対応付け、検索patternをByteTextのsliceで番地解決へ渡す。単にraw prefix拒否を外すだけでは進めない。E486などpatternを含む失敗のMessageLineは元byteと表示を保持し、返すErrの表示との一致と既存の非同期継続を確かめる。

実装順はEngineの検索状態/入力/要求/再生を先に接続して検証し、その後Exの番地と診断、最後にraw plusのguard解除を行う。各段階で元の検索/番地/強調/preview/Normal/dotの差分と実PTYを残す。18成功観測だけで失敗・履歴・offset・遅着を証明したと扱わず、不一致/compile失敗・空pattern再利用も固定Nativeから採取する。M3親、元置換UB10、M4-M5と最終全CI/性能は引き続き未達である。

## Ex番地接続の先行比較と診断の所有（919400c作業tree）

Engineの最終比較中は製品sourceと実行物を固定し、Exの次段階を独立したNative観測で確認した。/tmp/rust-vim-ex-address-919400c/observations.jsonの6失敗観測では、FF/D801の検索失敗でも検索registerとE486に元byteが残る。D801に`\?missing`を続けた入力は、前方番地ではbackslashを保持し、後方番地では除去する。したがってE486を元のRangeSpec.patternからformatするだけでは誤る。空pattern再利用も含め、実際に解決した検索registerを診断の入力にする必要がある。

同directoryのbaseline.jsonは6文字領域×前後方×移動/print/delete/検索失敗と、引用の失敗2条件の計50条件を保持する。現在の固定Engine作業treeで6一致/44不一致、差はcursor・検索register・失敗診断・delete後の保存byteへ現れる。これはEx未接続の実装前比較で、受入成功ではない。元sourceの不変と参照/driverの前後SHA一致を確認した。printの成功出力全体やwrap表示はこの比較だけでは証明しない。

接続箇所はrv-ex/src/address.rsのlookup/resolve系/evaluateと、executor/line_operation/line_transfer/global/substituteの呼出元。既存の私有番地関数に所有sourceの参照を渡し、parseされたpatternの借用位置をtext_partでByteTextへ戻す。後方正規化とEngineのtext APIを用い、成功後の数値番地への変換、semicolonの現在行とsearch_offset更新は既存range処理へ委ねる。line_transferの宛先は元のcommand.argumentsからparseされるため、同じsourceを維持する。

```text
所有source ──parse──> RangeSpec.patternの借用位置
   └─slice─────────> ByteText → 後方正規化 → Engine番地検索
                                               ├成功→既存のrange評価/数値化
                                               └失敗→解決済みregisterの元byte
                                                       ↓ E486 MessageLine
                         継承context / bare番地 / command検証の合成
                                                       ↓ 元byte・display・Errの一致
```

prefixのraw guardは、parse済み検索patternの範囲だけを許可する。command名/mark/未知の接尾辞まで一括で許可しない。引数側のguardは番地のrawを理由に安全なprint/delete等を拒否しないよう、実際の引数範囲を判定する。宛先番地など別のproducerを許す場合も、そのparse済み範囲の外にrawがないことを要求し、未接続のglobal/substituteのpattern/replacementやraw plusは別途接続するまで拒否を維持する。

E486は元byteをMessageLineへ一度組み立て、displayには既存の原byte表示関数を使う。inherited contextとbare jumpのinspect_errで同じエラーをStringから再報告すると元byteが失われるため、既存のtyped messageが一致する場合は保持する。report_command_errorも同じmessageに付随する元byte/displayを利用し、wrap/先行報告の既存の合成規則は変えない。失敗後のbar抑止、空検索の履歴再利用、wrapscan、範囲/bang検証、遅延Load/確認/global文脈を回帰対象にする。

Engine最終11群の受入前にはEx実装を同じsourceへ混ぜない。Exの新Rust回帰と固定Native比較を先行失敗から成功へ通し、既存番地/範囲/ファイル/実PTYの関連群と標準gateで確認してから受入する。これはM3親や置換UB10、M4/M5の完了を意味しない。

Exの失敗優先順位も/tmp/rust-vim-ex-address-919400c/priority.jsonへNative6条件で固定した。未知commandより先に番地検索が走り、不一致なら元D801のE486、見つかれば元の`/D800/bogus`全体を含むE492になる。delete!も検索不一致を先に報告し、見つかった場合だけE477になる。一方setのようにrange不可のcommandは検索を走らせずE481で、検索registerは空のまま。したがってparseエラー前のresolve（messages=false）でも検索失敗はNativeのE486へ変換する必要がある。単に既存のmessages/inherited分岐へtyped診断を入れるだけでは、この経路が汎用の日本語エラーのまま残る。E477のv:exceptionには元commandの接尾辞も含まれたため、command validationの既存診断との比較はcatch例外と画面メッセージの観測を区別して確認する。

## E486の6byte出力と背景セルの追加切分け

新12PTYの最初の実行では、D800/110000と成功した6byte検索は一致し、6byteの不一致検索のpost/acknowledgedだけが2条件で異なった。Nativeはerror prefixの次のセルに、直前の前方wrapの'u'、後方wrapの'g'を残す。Nativeのlegacy出力が物理セルを置き換えず、論理位置だけ進むため。診断byte、本文cursor、後続入力、保存、終了/端末復元は一致していた。元source1173/実8runtime/失敗12条件はfirst-source/first-runtime/native-address-pty-red.jsonへ保存した。

既存NativeScreenを再利用する純粋なCommandLineEcho::message_displayを追加した。option/message formatterの論理byte（制御文字の表示変換後）を、直前のwrap背景へ描画して残った物理セルからdisplayを作る。診断の元byteとは分けてMessageLineへ渡し、記録byteへ背景文字を混ぜない。

```text
元pattern → 解決済みregister → E486の元byte ───────────→ MessageLine.bytes/text
                              └表示用の論理byte
                                      ↓
                     wrap背景 → 既存NativeScreen → 物理セル → MessageLine.display
```

同じ先行失敗unitを含む新9testが成功し、標準gates3は2351Rust/failed0/ignored0・全10command0。native2の同じ74入力と同じ12PTYは全成功した。範囲/bang等の既存12群全体は実行中のため、段階全体の受入は保留する。元raw plus/global/substitute/print/置換UB10や全M3を完了とはしない。

## 番地後に残るpattern所有者（読取確認のみ）

rv-ex/src/global.rsは原byteのbodyを既にsliceで渡すが、patternのraw guardを残している。rv-engine/src/ex_global.rsのexecute_global_textはbodyだけByteTextでpatternはstr、空patternでは検索registerをas_strへ落とす。さらにglobalとsubstituteが共有するEditor.substitute_patternはStringである。rv-engine/src/substitute.rsのcompile_substitutionも検索slot/検索registerをas_strへ落としてcompileを呼ぶため、番地の接続だけで空patternを使うg/sまで対応したとは扱わない。

次のproducer接続では共有substitute_patternをByteTextで所有し、global/substituteのpattern入口と再利用・compileを同時に移行する必要がある。既存str APIはwrapperとして残す。globalの一致なし/全行一致のreportと置換失敗のpattern付き診断も元byteへ接続する。replacementのliteral/sourceは別のString所有者であり、patternだけを移行してraw置換文字列を許可しない。Nativeのliteral/captureと非正規符号化の出力規則を採取し、元の置換UB10を残して接続する。この段階はまだ読取と計画で、製品のglobal/substitute guardやraw plusは変更していない。

## global/置換の前提となる診断formatterの共有

Engine側のglobal/substituteからExのformatterを呼ぶと既存の依存方向を逆転する。そこでrv-ex/src/options.rsのNative文字値decoder、表示変換、1025byte上限のset error整形を、同じ本体のままrv-engine/src/native_message.rsへ移す。Engineの公開入口はbytesを受け取るformat_native_messageとByteText引数のformat_native_error。Ex側の元関数はOsStr→bytesのwrapperとして残す。I/Oや新たな状態は追加しない。

この段階は構造変更で、pattern/replacementの所有型、global/substituteのguard、raw plusや表示規則は変更しない。移行前option_bytesと移行後option_bytes/string_display/errors/outputが成功。予測は既存のNative raw option/補完/診断/検索番地も元の全fieldで不変であること。標準gateと固定source/runtimeの関連比較を通してから別commitにし、その後にpatternのByteText接続を行う。

## global/置換patternの実装手順（基点8fdf8f0）

固定Nativeの36成功条件は現行Rootで30不一致、追加の欠落/全行一致/置換失敗18条件と実PTY6条件も採取済み。新native_pattern_usersの4testはコンパイル上のslice型指定を訂正後、既存guardと空検索再利用のString化で全件失敗した。実装対象は共有substitute_pattern、global/置換の明示pattern・空再利用・共有slot・compile_textとpattern付き診断。replacement/raw plus/filename置換/元置換UB10をこの段階の受入へ含めない。

既存str APIをwrapperにし、元sourceから切り出したByteTextをtyped入口へ渡す。置換引数はparse済みpatternの範囲だけrawを許可し、replacement/flags/delimiterのraw拒否は維持する。診断はglobal情報の変換後logical byteと置換E486の元byteを区別し、先行messageとの合成でもMessageLineを保持する。予測は上記4test、同じNative36成功条件・18診断・6PTYが一致し、既存global/substitute/番地/設定の回帰が不変であること。標準gateの後に全実行物を固定して比較する。未検証の交差はM3親の未完了として保持する。

追加の再利用枝として、置換slotの:&、直近値の:~、明示置換と別の実検索slotの:s\/、global bodyの空検索置換も各6領域で比較する。元36成功条件を残して成功60/診断18（計78）とする。元36は実装前の失敗証拠があり、追加24は固定Nativeをoracleとする追加検証。元のslot/last_idx規則をこの追加で変えない。

実78条件は全一致したが、新12PTYのうちglobal削除後3件で完了command echoが残る。初回source1177/実41runtime/helper2の前後差異0と全失敗をfirstへ保存した。ASCII対照でもglobal/直接deleteだけ同じ差、normal/set/yank/copy/moveはNative/Rootともechoを残す。したがってglobalのline delta全般ではなく、正常完了したEx deleteの既存入口でcompleted echoを消す。readonly待機前は消さず、正常削除のmark記録と同じ分岐に置く。先行unit redを保持し、設定/copy/yankの反例を残す。予測は元12PTYと新delete unitが成功し、元readonly Ex行編集の観測が不変であること。

## 次のreplacement接続で確認した所有境界（未実装）

固定Nativeの通常6領域と非正規符号化6領域についてliteral/引用/大小変換/改行/history/captureの84条件を採取した。現在の固定ex-driverはUnicode対照7一致、raw77不一致。原sourceと実行物の前後hash/属性不変を確認し、比較結果を/tmp/rust-vim-native-replacements-8fdf8f0/root-baseline.jsonへ保持した。別の数値引用6PTYは確認質問・y回答・保存まで採取済み。ただしxFF/u00ffの数値入力は共にUnicodeÿの質問表示なので、raw FFをprogrammaticに渡した確認質問の証明にはしない。

次はPreviousSubstitute.replacement、previous_replacement、Replacement.source/partsのliteralをByteTextで保ち、tilde展開にも元byteを渡す必要がある。既存str入口/filename用string modeはwrapperとして保つ。引用は元unitの先頭byteを文字として出し、unit全体を消費するNative規則がある。引用したD800はí、overlong literal AはASCII Aへ再符号化するので、元byteを無条件にそのまま貼り付ける実装にはしない。

case::Stateはcaptureだけraw_utf8_atを扱う。literalにもNative文字値の再符号化が必要だが、newline/CR/backslash/0とcase制御はcaptureとliteralで経路が異なる。とくに非正規符号化の制御値と0を追加採取してから方式を決め、既存capture/文字列置換の2890等を一括変更しない。確認/readonly/起動時の質問にReplacement.sourceをformatする2箇所も表示所有者で、ByteTextのas_strをそのまま表示してguardを外してはいけない。元置換UB10とM3親は未解決のまま保持する。
