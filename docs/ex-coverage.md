# M3 Exコーパスの監査

2026-11-11、初回監査の実装基点 `8165766`、quit追加検証の基点 `79cedcc`。設計書「Ex」のMVP表と作業指示の「各コマンド5件以上、合計100件以上」を対象とする。段階の通過条件は別途、全MVPの差分一致を必要とする。件数はコマンドの出現回数ではなく、そのコマンドを対象にした独立fixtureで数える。同じfixture内の反復・後始末の `qa!`・観測用Exは加算しない。

## 今回再実行した範囲

次の5スクリプトを変更せず実行した。全て実Ex入口を通り、本文・cursor・register・markの辞書をNativeと比較する。`:e`/`:r`/`:w`は同じファイル操作でも比較する物理ファイルの範囲が異なるため、下表へ明記する。全てCIから呼び出される。

| コマンド | 永久スクリプト（scripts/以下） | fixture数 | 当該コマンドの保守的な下限 | 物理ファイルの比較 |
| --- | --- | ---: | ---: | --- |
| `:d`, `:y` | differential-ex-lines.py | 170 | 各48（先頭の2本文×6範囲×4引数） | 元ファイルのbyte保持 |
| `:m`, `:t` | differential-ex-transfer.py | 194 | 各72（先頭の3本文×6範囲×4宛先） | 元ファイルのbyte保持 |
| `:e` | differential-ex-edit.py | 36 | 36 | 元・別・欠損pathの存在/byte |
| `:r` | differential-ex-read.py | 87 | 87 | 物理保存byteの比較なし |
| `:w` | differential-ex-write-range.py | 27 | 27 | 元と別名保存先の存在/byte |

計514fixture。エラー条件・空buffer・undo/redoも数に含む。下限の組合せは生成コードを直接読み、ファイル全体の件数はfixture生成部分だけをASTで評価して確認した。行操作の下限にはエラーとなる範囲も含むため、成功操作だけを48/72件証明したという意味ではない。いずれも成功操作とエラーの両方を含むコーパスである。

`differential-ex-read.py`は元ファイルをNativeへ読み込ませた後、Rootも同じ元ファイルを読み込んで全状態を比較するが、保存byteのassertはない。読込後の実保存や元file不変をこの87件で証明したとはしない。全状態は各スクリプトの観測契約に従い、別のoption/history/error-message辞書まで全て比較したとはしない。

## 未確定の範囲

次は所在の確認までで、今回の実行済み514件へ加算しない。以前の成功履歴があっても、最新のコマンド別集計と実行が揃うまで、この監査では未検証とする。

| MVPコマンド | 既存の入口 | 次に必要な証拠 |
| --- | --- | --- |
| `:s` | differential-substitute.py / differential-replacement-history.py / differential-substitute-confirm.py / probe-substitute-counts.py / pty-substitute-counts.py | 2026-11-14、固定Big 8.2.3995で元112件数入力の全状態・実PTY全8fieldが一致。飽和long・訪問行なし・colon・診断と成功報告/ACKを検証し、引用465と旧963/126/480/global969の3003状態も再一致。2273Rust/標準8gate、既存14群と関連端末370/open99も成功。件数112をCI接続済み。固定実行物の加算観測を一般Cの定義済み動作とはせず、最新の置換検証は[下記](#置換コマンドの再検証) |
| `:earlier`, `:later`の時刻指定 | differential-ex-history-time.py | 2026-11-14、実装基点2105bfe・固定Big3995で元410入力の全基本状態/履歴5値/元fileが再一致。数値/保存単位は下記の別490契約 |
| `:undolist`の実端末表示 | pty-ex-history.py / pty-undolist-screen.py | 2026-11-14、同基点/基準で元54入力の独立保存/全TTYと、42入力208全画面/footer/cursor/全TTYが再一致。下記191状態と区別する |
| `:set`全体 | differential-typed-options.py / differential-scoped-options.py / pty-ex.py | 下記322値袋と42実Ex状態が成功。未対応のtermcode照会等は残件として確認する |
| `:map`系の照会/表示等 | differential-mapping.py / pty-mapping.py / pty-silent-mapping.py | 下記で32形各5件の下限を確認。照会/特殊キー/表示の残実装と実端末比較は別途継続 |
| `:!`全体 | differential-shell-command-argv.py / pty-shell.py | 下記argv17と実TTY17が成功。基本下限を全外部コマンド機能の通過としない |
| `:b`, `:sp`, `:vs`, `:tabnew` | rv-exのparser tests | M3は解析だけ。実体の差分成功には数えず、M4で検証 |

総数514だけでは各MVPコマンドの下限を証明できないため、チェックリストの「Exコマンドの差分コーパス」とM3通過条件は未完了のまま保持する。`:q`/`:wq`は下記の追加検証で下限を確認した。`:g`/`:v`と`:normal`の下限は下記で確認した。時刻指定とundolist表示の現在証拠は末尾で更新した。set/外部コマンド等の残る監査と、設定等の残件と照合を継続する。

## 証跡

`/tmp/rust-vim-ex-coverage-8165766/`へ実行前の5スクリプト・共通Native observer・ex-driver、SHA、実行stdout/stderr、終了値、AST生成件数を保存する。実行前後のsource/runtime SHAが同一であることを確認する。元の5スクリプトは成功時に各fixtureの全辞書を永続保存しないため、今回の保存証拠は全fixtureの実比較assertとterminal 0のログであり、514件の全辞書JSONを保存したとは扱わない。これは対象5群の再検証で、最新全CI・clean clone・性能・fuzzの成功ではない。


## quitの追加検証（基点79cedcc）

単一windowの先頭番号と後置countを一律拒否する欠陥を修正した。新Ex2testを含む1914Rust・標準8gateは成功。元main86fixtureの完全な前置を保ってquit31を追加し、後段40も維持する。主要118と後段39の全157がterminal0で成功した。

quit31は受理14/拒否17。0/1/current/last/offset・正count/巨大count・未保存拒否・余分な引数・無効range・後続write停止・undo後終了を扱う。各条件でNativeとRootへ同じ入力を送り、それぞれ独立の期待file bag/exit0/全termios復元をassertする。wqは既存mainの0始まりindex11/12/55/56/57/58の6条件を下限とする（wq/wq!、別名保存の未保存拒否/force、範囲保存と終了/拒否）。観測のための後始末quitを下限へ含めない。

PTYは終了・保存byte・拒否時の継続停止・全TTY属性を比較し、全register/mark・全frame・エラー文面の完全一致を証明しない。既存の設計上のLatin1拒否1条件も別の期待のまま維持する。最新全MVP/CIの成功へ広げず、M3の各コマンド監査は継続する。複数windowの選択はM4、逆順rangeの対話確認は未検証である。

追加検証のsource/runtime/SHA・原126と最終157のログ・終了値・Native sourceと探索結果は`/tmp/rust-vim-ex-exit-79cedcc/`へ保存した。実行中runtimeと文書以外のsourceは不変。元observerは成功時の全raw/各fixtureの状態を永続保存しないため、157条件の全rawを保存したとは扱わない。

`differential-quit.py` は50形式を通常・`silent`・`silent!` と保存済み・未保存の組み合わせで実行し、300状態の終了、診断バイト、後続設定、カーソル、変更フラグ、元ファイルを固定Vim 8.2.3995と照合する。逆順範囲の対話確認と抑止、引数・件数・範囲診断、終了および端末属性は `pty-silent-enew-quit.py` の追加8対で比較する。


## global/Normal/マッピング/履歴（基点3604e40）

2026-11-11開始、11-12まで継続。既存4群の入力は変更せず、生成値とコマンド別下限を監査した。

| 対象 | fixture総数 | コマンド別の保守的下限 | 比較する状態とファイル |
| --- | ---: | --- | --- |
| global | 969 | `g`/`global`各144で合計288、`v`/`vglobal`各144で合計288。`g!`144は別枠 | 本文/cursor/43register/71mark、実source bytes |
| Normal | 1288 | `normal`/`norm`/`normal!`/`norm!`各297で合計1188 | 同上 |
| mapping | 591 | 空/n/v/x/o/i/cの7prefix×map/noremap/unmap/mapclear、bang4形の計32形について各5 | 同上と補助file bags、Native observer終了値/全TTY復元 |
| earlier/later | 490 | `earlier`366、`later`238。両方を含むfixtureは重複するため合算しない | 本文/cursor/43register/71mark、実source bytes、Native observer終了値/全TTY復元 |

global/Normal/mapping初回はterminal0、履歴初回は4差でterminal1。履歴の観測完了待ち修正後の490と、既定falseのmapping591もterminal0で成功し、4群3338状態と実file bytesが一致した。

globalの先頭720の綴りを抽出して各144を確認した。後段81はglobalを使わないVisual対照であり、969全てをg/vの下限へ加算しない。Normalの先頭1188は実際に内側のEx normalを呼ぶ行列で、後段のNormal wrapperだけのcaseを下限から除外した。SourceのNormal wrapperと、その後にTypedで送るundo/redoの境界も元のまま維持する。

mappingの各5件はfixtureのcommand metadataを分類し、生成コードも確認した。履歴は各fixtureの入力に含まれる正式名を数え、同じfixture内で何度も実行しても1件とする。件数には拒否/未完の操作の対照を含むため、全てが本文を変更する成功操作という意味ではない。全体件数だけから下限を推定しない。

履歴初回のcase301/382/383/385は全てNative mode=cで、colon registerが最後の履歴Exでなく前のwriteだった。最終Enterを保留する独立対照では、旧timerは入力途中を採取し、Normalかつgetchar(1)==0を待つtimerは最終履歴を実行した後に採取した。回帰テストはNative callback実行のmarkerを待ってから同じ保留byteを配送し、旧誤観測/修正後の完了状態を両方assertする。history490だけ完了待ちを指定し、他の観測の最終modeを一律に変えない。10秒期限、入力490、全状態/byte比較は維持する。

これらのRoot側はex-driverであり、実アプリの全画面・診断文・全option/history metadataまでを今回の比較範囲には含めない。数値/保存単位の履歴を時刻指定の再検証として扱わない。Nativeのtimer終了値は別に保存する。mappingの既存case19はNative observer終了値1を明示期待する入力であり、検査プロセスの失敗を無視しているのではない。

実行前source/runtime・fixture全生成値・全観測JSON・原4差・独立診断・回帰テスト結果・標準8gateのログとSHAを`/tmp/rust-vim-ex-global-normal-3604e40/`へ保存した。Rust1914/全8gateは成功し、ex-driverは初回と同SHAである。今回の追加で最新全CI/clean clone/性能/fuzzやM3全体を完了とはしない。

修正前後のcross-run監査ではfixture directoryの文字列だけを正規化し、mapping591の全観測、履歴のRoot490状態、初回に差のなかったNative486の全観測が不変であることも確認した。run内のNative/Root辞書と実byteは無加工で比較する。global/Normalが使うobserver/fixture/Rust sourceとex-driverも実行前後同SHAである。履歴初回4差と失敗終了値1は別保存し、最終成功へ置き換えない。


## 残る基本コーパス下限（基点37360a4、2026-11-12）

入力・期待・期限を変えず、undolist191、scoped option42、typed option322、shell argv/cwd17、実shell PTY17が全terminal0で成功した。置換963と既存ファイル/行操作5群514も現行実行物で再検証し全成功。実行前後のsource870と4実行物のSHAは不変である。

| 検査 | コマンド別下限 | 比較契約 |
| --- | ---: | --- |
| undolist191 | 先頭の通常入力行列120 | 本文/cursor/43register/71mark、履歴seq_cur/seq_last/save_cur/save_last/time_cur、source bytes。Native test_settimeとRootの時刻eventを使用 |
| scoped option42 | setを含む42fixture | 同じ基本状態とnu/sw/icのlocal/global値、元/別file bytes |
| typed option322 | setを含む322fixture | 8 optionの値袋・成功時の照会文字列・エラー有無。エラー文面の一致ではない |
| shell argv17 | 外部コマンド17 | 実argv/cwdのbyte配列 |
| shell PTY17 | 外部コマンド17 | 子のTTY/入力/終了診断token、ACK後の編集/保存byte、親exit0、全termios復元。全frame比較ではない |
| substitute963 | 先頭の通常置換48 | 本文/cursor/43register/71mark/source bytes |
| file/line514 | 初回表の下限を現行実行物で再検証 | 各スクリプトの従来契約。read87に保存byte比較は追加していない |

これでM3実体対象の19コマンド（w/q/wq/e/r/s/g/v/d/m/t/y/normal/earlier/later/undolist/set/map系/!）について各5件以上の基本fixtureを特定・検証した。map系は別途32形それぞれ5件。合計100件以上はex-linesの170組が初期本文/打鍵の組としても全て異なることを確認して証明し、コマンドが重複するfixtureの加算には頼らない。b/sp/vs/tabnewの実体はM4であり、ここへ含めない。

q/wqの保存・終了と前段3338状態については既存証跡を参照し、前段のfinal-source870が今回実行前の全sourceと同SHA、q/wqを実行したCLIも今回と同SHAであることを直接確認した。記録するのは基本コーパス下限の完了であり、全Vim挙動やMVP通過条件の完了ではない。置換の境界保護は既知の差異として保持する。設定・外部コマンド等の残件は別項に記録する。

証跡は`/tmp/rust-vim-ex-remaining-37360a4/`。undolist/scoped/substituteとshellの全観測を保存した。typed option322とfile/line514は従来scriptが全観測JSONを保存しないため、成功ログ・実行source・fixture生成値の契約として扱い、全JSONを保存したとはしない。補助auditの初回はsubstituteのNative欄がnativeではなくvimというschemaの違いで停止し、元結果を変えずschemaに合わせて再監査した。Rust/CI/test sourceは今回変更していない。


## 上流3995への参照固定後の確認置換

基点f4de1a9で上流3995の旧963/126/969/引用区切り465とPTY26は成功したが、確認480には終了cursor14・undo後の前位置mark10の24差があった。終了時のclampはUbuntu修正版に合わせたものだった。独立timerのq/Escape/Ctrl-C/yqを根拠に仮想EOLを保持し、Typed Ctrl-CのInterruptedは既存の本文cursor報告APIへ渡す。

修正後の同じ480入力/全state/file比較は全件一致した。新Main4は終了直後と後続queryの全24行/cursor・独立保存/終了/TTY、既存145は質問到達/保存/TTY、W10 30は既存の全phase比較が一致した。Rust2002件/標準8gate、最終audit954項目/errors=[]。証跡は/tmp/rust-vim-confirm-canonical-f4de1a9/final。先の2523状態は修正前の上流結果であり、全3003を最終実行物で再実行したとはしない。Native UB10、112件数診断の28差、全MVP/最新clone全CI/性能/fuzzの残件は維持する。

more/nomore: pty-more-ack.pyの18条件はtyped/map/noremapとb/k/Upの全画面・独立保存・TTYを比較する。pty-nomore-output.pyの15条件はrange/global print/global readとEnter/k/Up/dd/Ctrl-Dの全phase・保存/元file・TTYを比較する。長いreadonly混在/resizeの全組合せは未検証。

Moreナビゲーション: pty-more-navigation.pyはpending/完了ACK×Up/Down/PageUp/PageDownの8条件を比較し、元のfollowing差8件を修正した。pty-nomore-output.pyは元15条件を保持してreadonly30回read×応答5を加えた20条件。全phase・保存/元file・終了/TTYが一致しCIへ登録した。

外部長出力ACK: pty-more-ack.pyは元18入力を先頭に保持し、seq 1 60の長出力18を追加した36条件。more/nomore×typed/map/noremap×b/k/Upの全partial/final frame・独立保存/TTYが一致する。基点3ebad39のRust/Cargoと6runtimeは不変で、旧ACK16/shell17・実argv17も再検証した。69PTY条件のうちshell17は元のTTY/保存/診断契約であり、全frame比較52条件とは区別する。

Select所属データのEx更新: differential-select-mapping.pyは4コマンド×global/buffer×3変種の24に省略4・優先/拒否/clear/script8を加え36入力。各コマンド6以上で、mapargの6mode有効定義・rhs/remap/script/buffer・error有無を比較する。新mapping-state-driverはASCII fixture専用であり、Select編集UIや全画面の証拠ではない。原36差を修正後に全件一致、旧mapping591全状態/元byte・PTY47保存/TTY復元も成功した。

Mapping照会: differential-mapping-list.pyは9 mode指定×remap/script×scopeの54、文字/キー名17、ambiwidth3、所属/順序/prefix/未定義14の元88に、raw C1複数行2を加えた90。Native redir原文を保持し先頭改行だけを除いて全空白/行順を比較する。pty-mapping-list.pyは元4を保ちbar取消/完了・nomore・79/80/81桁の6、C1 mapping3と既存termcode2を加え15。全24行/cursor・ACK後/後続・独立保存/元file/退出/TTYを比較する。原88・元4・80桁・C1の全失敗は別名保持し全件修正した。旧Select36/mapping591/termcode1122と既存PTY47/range21/resize26も再検証、最終2019Rust/標準8gate/audit3565が成功した。属性色や任意混在の証拠ではない。

## 時刻履歴・undolist表示の現在証拠（基点2105bfe、2026-11-14）

固定Big8.2.3995（SHA d9409827efd0cabea67f21ded8f95a510bdeb00e7096ba646bb5ac99e132d2fe）で、既存3scriptを無変更・同じ期限で直列実行し、時刻410・履歴PTY54・undolist42入力208画面が全exit0で成功した。実8runtimeと追加のhistory-screen/terminal-app-driverを含む実使用10本、全source、基準Vim、helperのSHA/modeを比較前後で照合した。

時刻410は本文/cursor/43register/71markとseq_cur/seq_last/save_cur/save_last/time_cur、元file byteを比較し、Native全undotreeとobserver終了値も保持する。Native全undotreeをRoot全treeとの一致とは扱わない。54PTYはそれぞれ独立期待保存と全TTY復元を比較し、全画面比較とはしない。undolist42は208個の全cell/footer/cursorと端末復元を比較する。Nativeの元fileを保存するが、Rootの実保存の証拠には加算しない。

証跡/tmp/rust-vim-history-audit-2105bfe。監査21611/errors=[]、予測hit、全worker/childの終了とOS handle消滅を確認。製品コード変更0、Rust2273/標準8gateは2105bfe受入時の成功を保持し今回再実行したとはしない。M3親、set/file/外部の残る契約、Native UB10、最新clone全CI/性能/fuzzと全goalは未達のまま維持する。

基点 `111b38e` の隔離再監査では、case 404で保存直後、キューにあるCtrl-Rを処理する前の固定Vimを採取して410件中1件が差になった。100ms・250msの保存遅延を加えた対照で再現し、Normalモードに加えて未処理入力を確認する既存の採取条件を時刻指定にも適用した。元の410件の入力、時刻注入、本文・カーソル・レジスタ・マーク・履歴5値・ファイルバイトの全比較を通過した。一時ディレクトリ名の違いを揃えると、再実行間で変化した採取は固定Vimのcase 404だけだった。証跡は `/tmp/rv-m3-corpus-111b38e.xPxKVO/` の `differential-ex-history-time.original.json`、`differential-ex-history-time.fixed.json`、`history-404-delayed-write.json`、`history-observer-barrier-*-timed-redo.json`。

## 通常確認質問の原4画面（実装基点7f1aa7e、2026-11-14）

全CIを止めた待機testを修正した後の追加監査で、通常確認だけ日本語の質問文が残る4差を発見した。元4入力の全回収後にinitial questionの等値をassertし、Engineのexact文面unitとともに先行redを保存した。literal1箇所の修正後、原Nativeを変えず初期4/回答後/後続queryの全frame/cursor・独立保存/TTYが一致した。

既存480全状態/元fileと、確認保存145/readonly30/報告180も再成功。後者210の画面は従来のstatus行投影を保持し、145は質問到達/独立保存/TTYの契約である。2274Rust/標準8gate・実8runtimeが成功、監査41219/errors=[]。証跡/tmp/rust-vim-confirm-prompt-7f1aa7e。全MVP/全CIの成功とはしない。


## 置換コマンドの再検証

`3bda06d` の実行物を固定し、Vim 8.2.3995で通常987、確認付き480、引用区切り465、原バイト区切り237、置換履歴126、件数112の各コーパスが一致した。実端末では確認待ちと保存145件、パターン診断10件、既定フラグ121件、区切り13件、件数112件と件数専用13件がそれぞれ成功した。確認後のカーソルと完了報告の比較も成功した。

大小無視の異常な一致終端は12条件で境界保護を検証した。大小変換の別比較では、本文12条件と保存10条件が一致し、Latin1保存を拒否する2条件も確認した。[既知の差異](known-differences.md)

スクリプト・実行物・基準VimのSHA-256を照合した。件数112の状態、実端末の全8項目、件数専用13件も同じ実行物で再実行した。証跡は `/tmp/rv-substitute-audit-3bda06d.8IVGfK/`。M3の通過条件はチェックリストで追跡する。

## 外部コマンドの履歴・引用・応答画面

| 対象 | 比較した項目 | 結果 |
| --- | --- | --- |
| 範囲なしの `:!` と履歴 | 空・未設定・原バイトを含む履歴と、連続する `!`、バックスラッシュ。子に渡った引数と起動回数 | `3e1c7c5` の315件で一致。実端末26対では端末属性の復元も照合 |
| 範囲フィルタ・`:read !`・`:write !` | 一時ファイルとパイプ、空の引数から通常のコマンドまで、`shellquote`・`shellxquote`。子の引数と標準入力、本文、カーソル、変更フラグ、元ファイル | `403b009` の72対で一致。実際の `/bin/sh` を通る実端末6対でも保存バイト、端末復元と書き出し入力を照合 |
| シェル後の `E486` | Enter・Ctrl-L・移動、分割入力した `:set nu`・`:set nu?`、確定後の画面 | `403b009` で前者3手順は全段階一致。後者は待機の境目の途中画面に差があり、確定後に120 msを追加して採取した画面と以後の画面が一致 |

応答画面の再調査では `:q!` で終了し、画面・カーソルと元ファイルの不変、端末復元を比較した。この調査の件数は保存検証に含めない。既知の入力順については確定後の状態まで一致し、発生時刻が揃うことは未確認。外部コマンド全体の差分とM3の通過条件はチェックリストで追跡する。

証跡は `/tmp/rv-m3-shell-history.2jEyet/`、`/tmp/rv-m3-filter-shellquote.sbO9Ze/`、`/tmp/rv-m3-serialized-ci.a0foFn/` の比較結果と実端末ログ。


## 2026-11-26 ファイル名とExの再監査

作業ディレクトリを使った相対・絶対表記の照合候補で、固定Vim 8.2.3995との12群、延べ5,303状態を再検証した。両試験ディレクトリのex-driverと固定VimのSHA-256は同じだった。通常置換の大文字小文字境界データと比較スクリプトも実行前後で照合した。

| 対象 | 検証数 | 各群で比較した項目 |
| --- | ---: | --- |
| 編集・読込・範囲保存・終了 | 116・87・27・300 | 本文、移動、状態。編集・範囲保存・終了は各スクリプトが検査する保存先、終了は診断も比較 |
| 行の削除・ヤンクと移動・複製 | 170・194 | 観測状態と元ファイルの不変 |
| global・Normal・マッピング | 969・1,288・591 | 観測状態と各スクリプトが検査する元ファイル、補助ファイル |
| 履歴・局所設定・通常置換 | 490・84・987 | 本文、カーソル、マーク等。履歴は履歴番号、局所設定は局所値とグローバル値、通常置換は元ファイルの不変も比較 |

証跡は `ex-audit-replay-latest` と `buffer-path-identity-latest` の `file-audit-latest`。別名の同一inode照合を加えた実装の検証と、最新コミットからの全CIは進捗記録で追跡する。


同じバッファ照合候補を使った外部コマンド比較では、引数17、読込・保存75、リダイレクト96、改行54と実端末2対、入出力・遅延読込150、ファイル名代入468件が一致した。実端末のTTY・保存26対、コマンド表示・原バイト12対、画面、コマンド継続、保持画面、リサイズの各群も固定Vimと比較した。

コマンド表示と実TTYの試験は通常ディスクの初回に各1条件で止まった。コマンド表示は200 ms後の端末属性の検査、実TTYは子の完了後の保存待ちだった。tmpfsで全入力を通過後、同じ入力・比較・期限のまま通常の `/tmp` で12対・26対を再実行し、成功した。保存待ちの単独対照は通常ディスクで3回の同期が0.143・0.280・0.301秒で完了した。証跡は `shell-audit-latest` の `disk-final-status.tsv`、出力JSONと `sync-traces`。


### 外部コマンドの追加比較

`0f90e1b` の製品実行物で、追加入力17群を固定Vim 8.2.3995と比較した。通常の外部コマンド、名前引用49、名前の文字と診断225、カーソル参照36、シェル設定70、起動フラグ42、実行失敗9、一時ファイル・パイプの原バイト28、空シェルの状態144と実端末32対、単独の空シェル7対、silentの実端末38対、読込46対、保存27対、端末コード・無名ファイル・シェル補完を含む。

通常ディスクで使う一時ファイル名の期待値を照合する群は `/tmp` で再実行した。補完の比較データを確認した。空シェルとsilentの実端末試験は、診断、シェルからの復帰、本文とカーソルの復帰を従来と同じ上限で待ち、元の画面比較をすべて通した。証跡は `shell-supplement-latest`、`empty-filter-ready-latest` と `silent-autowrite-ready-latest`。先行比較と合わせて外部コマンドの29群を通過した。


### オプション値補完

宣言済み数値・文字列36種を固定Vim 8.2.3995のコマンド行から採取した。正式名・短縮名、3スコープ、5演算子について既定値1,065件と明示設定1,065件を比較した。既定値は設計の `fileencodings` の違い30件を照合し、明示設定は全件一致した。wildcharmの数値は527件、shellとviminfofileの入力済みファイル名補完は原バイト・空白・HOME・環境変数を含む360件が一致した。

補完の既存12群は、値・端末コード名と値・診断後の再描画・特殊起動キー・候補巡回と一覧・環境変数と識別子を含む。環境変数と識別子を必要な比較データとともに再実行し、全群が通過した。証跡は `/tmp/rust-vim-m3-option-matrix-latest` と `/tmp/rust-vim-m3-option-path-latest` の参照先。
### 設定とマッピング

`0f90e1b` の製品実行物を固定Vim 8.2.3995と比較した。16群は設定の型・スコープ・復元・一括リセット・原バイト、固定端末コード、モードとマッピング属性、照会・補完・実端末出力を対象とする。設定出力138対では画面・保存・端末復元を比較した。設定の値袋と診断322状態、マッピングのキーレクサ336状態、端末コードの既定84件と操作36件、マッピングの実端末56件も通過した。端末コードの定義ソースと端末ドライバの複製が不足した2群は、固定入力を補って同じ試験を完走した。結果と入力は `/tmp/rust-vim-m3-settings-scope-latest` が指すディレクトリの `status.tsv`、`replay-status.tsv`、ハッシュ一覧、各ログに保存した。

### 同じファイルの別名への保存

相対・絶対表記、`..`、シンボリックリンク、ハードリンクと別ファイルへの保存を比較した。既存の範囲保存27状態と追加22状態は、保存内容、変更フラグ、現在と代替のファイル名、診断と後続Ex、inodeとリンク構成が一致した。実端末では同じ実体を指す4種の名前に `:wq` と `:wq!` を実行し、8対で保存、終了、リンク構成、端末復元まで確認した。通常ディスクでの `:wq` の完了待ちを保存し、実端末8対は一時メモリで完走した。証跡は `/tmp/rust-vim-m3-write-alias-latest` が指すディレクトリの `verify-latest` にある。

### M3対象19コマンドの統合比較

固定Vim 8.2.3995と19コマンドを既存の17群で照合した。`0f98e37` で読込・編集・終了、行操作、global、Normal、履歴の数値・ファイル・時刻、undolist、設定、マッピング、shellのargvと実TTY等の15群が一致した。置換は隔離先に上流由来の大小文字表が不足していたため、同じコミットの表を入力に固定して再実行し、全987状態で一致した。対象コマンドと下限は[基本コーパスの表](#残る基本コーパス下限基点37360a42026-11-12)に対応する。

実端末の `pty-ex.py` で判明したファイル名警告の回帰は、別名照合中に警告を保持する修正を加えた。修正を含む候補で保存55状態と警告のRust試験12件が通過し、`pty-ex.py` の119条件、文字コード、Normal・globalの継続、Visual変換も完走した。入力・固定Vim・実行物は各証跡ディレクトリでハッシュを照合した。基点の結果は `/tmp/rust-vim-m3-mvp-latest`、修正後の結果とソースは `/tmp/rust-vim-m3-warned-alias-latest` が指す場所にある。
