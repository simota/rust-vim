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
| `:s` | differential-substitute.py / differential-replacement-history.py / differential-substitute-confirm.py | 前段で963/126/480成功。区切り・履歴の残件とNative UB10を解決し、全体を再検証 |
| `:g`, `:v` | differential-global.py | 969件の生成形から両コマンドの件数を分離し、全状態/byteを再検証 |
| `:normal` | differential-ex-normal.py | 1288件の全入力キュー/範囲/undo比較を再検証 |
| `:earlier`, `:later` | differential-ex-history.py / differential-ex-history-time.py | 数値/保存単位/時刻の件数をコマンド別に確認して再実行 |
| `:undolist` | differential-undolist.py / pty-ex-history.py | 全状態と一覧表示を区別して再検証 |
| `:set` | differential-typed-options.py / differential-scoped-options.py / pty-ex.py | 値袋/照会/失敗と実Ex入口の全状態を区別して再検証 |
| `:map`系 | differential-mapping.py / pty-mapping.py / pty-silent-mapping.py | mode別map/noremap/unmap/mapclear各5件の生成を確認。照会/特殊キー/表示の残件を含めて再検証 |
| `:!` | differential-shell-command-argv.py / pty-shell.py | argv比較だけでなく実TTY/子入力/割込/復帰・保存を再検証 |
| `:b`, `:sp`, `:vs`, `:tabnew` | rv-exのparser tests | M3は解析だけ。実体の差分成功には数えず、M4で検証 |

総数514だけでは各MVPコマンドの下限を証明できないため、チェックリストの「Exコマンドの差分コーパス」とM3通過条件は未完了のまま保持する。`:q`/`:wq`は下記の追加検証で下限を確認した。次は`:g`/`:v`と`:normal`の各コマンドの件数・比較範囲を監査し、未完了の置換/設定等の実装も継続する。置換の残件も継続し、未検証の全交差を新たに完了条件へ追加することはしない。

## 証跡

`/tmp/rust-vim-ex-coverage-8165766/`へ実行前の5スクリプト・共通Native observer・ex-driver、SHA、実行stdout/stderr、終了値、AST生成件数を保存する。実行前後のsource/runtime SHAが同一であることを確認する。元の5スクリプトは成功時に各fixtureの全辞書を永続保存しないため、今回の保存証拠は全fixtureの実比較assertとterminal 0のログであり、514件の全辞書JSONを保存したとは扱わない。これは対象5群の再検証で、最新全CI・clean clone・性能・fuzzの成功ではない。


## quitの追加検証（基点79cedcc）

単一windowの先頭番号と後置countを一律拒否する欠陥を修正した。新Ex2testを含む1914Rust・標準8gateは成功。元main86fixtureの完全な前置を保ってquit31を追加し、後段40も維持する。主要118と後段39の全157がterminal0で成功した。

quit31は受理14/拒否17。0/1/current/last/offset・正count/巨大count・未保存拒否・余分な引数・無効range・後続write停止・undo後終了を扱う。各条件でNativeとRootへ同じ入力を送り、それぞれ独立の期待file bag/exit0/全termios復元をassertする。wqは既存mainの0始まりindex11/12/55/56/57/58の6条件を下限とする（wq/wq!、別名保存の未保存拒否/force、範囲保存と終了/拒否）。観測のための後始末quitを下限へ含めない。

PTYは終了・保存byte・拒否時の継続停止・全TTY属性を比較し、全register/mark・全frame・エラー文面の完全一致を証明しない。既存の設計上のLatin1拒否1条件も別の期待のまま維持する。最新全MVP/CIの成功へ広げず、M3の各コマンド監査は継続する。複数windowの選択はM4、逆順rangeの対話確認は未検証である。

追加検証のsource/runtime/SHA・原126と最終157のログ・終了値・Native sourceと探索結果は`/tmp/rust-vim-ex-exit-79cedcc/`へ保存した。実行中runtimeと文書以外のsourceは不変。元observerは成功時の全raw/各fixtureの状態を永続保存しないため、157条件の全rawを保存したとは扱わない。
