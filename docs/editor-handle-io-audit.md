# Editor::handleのI/O境界監査

対象は2e26196時点の実行ファイルが組み立てるEditor、組込みExHandler、通常依存である。横断チェックの受入資料として、現構成の静的境界と実行による観測を併記する。

## 境界とデータ

`rv-engine/src/lib.rs:833`のhandleは同期関数で、Eventを受けてEffectのVecを返す。undoの時刻同期は`rv-engine/src/undo.rs:11`で注入済みclockをBufferへコピーする。時刻取得は行わない。

Editorの保存callbackは`Rc<dyn ExHandler>`である（`rv-engine/src/lib.rs:454`）。実製品は`rust-vim/src/app.rs:522`で`rv_ex::Executor`を注入する。Event/Effectのpath、Snapshot、FileMeta、文字列、識別子、ExitStatusはデータで、開いたfile/socketやI/O callbackを渡す型ではない。Snapshot/BufferはCoreのmemory内Rope、Arc、履歴等を保持する。

組込みExecutorのtrait実装は`rv-ex/src/executor.rs:52`以降にあり、解析・補完・再開をEditorの値と所有した要求へ変換する。filename補完では`expression`がdescriptorを返す。別の`expand_completion_filename_pattern`はresolve callbackを取るが、呼出し元はRootの`rust-vim/src/fileio/completion.rs`である。termcode設定の検索/reset callbackはEditorの所有する現在値/既定値のmapを見る。

実I/OはRootのEffect処理へ分離される。`rust-vim/src/app.rs`のsubmitはRunShell、SearchHighlights、Clipboard、SaveFile、CompleteFilename、LoadFile、SetTimerを処理する。初期環境/terminal profile/configもRootで取得してから注入する。

任意の外部ExHandlerを同期traitへ渡せること自体は純粋性を保証しない。外部実装もこの契約を守る必要があり、callbackの実装や注入先を変えたら再監査する。

## 通常依存の候補分類

offline/locked/all-featuresのmetadataから、Engine/Core/Ex/Regexを含む通常到達集合は**19package**。過去の20という集計は誤記で、旧metadataとの名前集合の差はない。dev依存はこの通常到達集合へ混ぜない。host API、別名import、unsafe/FFI、path検査、時計、process/thread、出力等の候補を検索し、次のように分類した。これは静的に読んだ証拠であり、文字列検索の件数を到達可能I/Oの件数とはしない。

| 対象 | 判定 |
| --- | --- |
| rv-core / rv-engine / rv-ex / rv-regex | 直接host endpointなし。EngineのExitStatusとReadonlyWriteはデータ型/識別子 |
| fancy-regex 0.20.0 | 実使用delegateはoptions_to_rabuilderからoptions_to_raconfigを通る。vendorの明示pool_capacity(1)でCPU照会を回避。VMのtrace出力は通常captures_inputが渡す0では無効。未使用のRegexSetや任意Write expanderへ保証を広げない |
| regex-automata 0.4.18 | Config既定pool容量のCPU照会は上記明示値で通らない。with_available_parallelism_capacityは通常呼出し元なし |
| regex-cursor 0.1.5 | memoryのSnapshotCursorを使用。cacheのthread_localはthread生成ではない。poolの既定容量は固定8、host入力候補はtest内 |
| regex-syntax 0.8.11 | thread Builderはcfg(test)。canonicalizeはUnicode/intervalの正規化でPath操作ではない |
| aho-corasick 1.1.5 | stream APIは呼出し側のRead/Writeを必要とする。現経路はmemory Inputで、I/O objectを供給しない |
| ropey 1.6.1 | from_reader/write_toは呼出し側のRead/Writeを必要とする。Coreはmemory上のRope操作を使う |
| log 0.4.35 | featuresなし、既定NopLogger/max level 0。製品はlogger/levelを設定していない。将来loggerを導入する場合は再監査 |
| memchr 2.8.3 | libc候補は文書、出力はtest。SIMD/CPUIDはmemory検索のCPU feature判定でfile読込ではない |
| smallvec 1.16.4 | io Write feature無効。Write実装自体もmemoryへextendしflushはOk |
| bit-set 0.8.0 / bit-vec 0.8.0 / slotmap 1.1.1 | 出力候補はrustdoc。memoryの集合/arena操作 |
| str_indices 0.4.4 / unicode-segmentation 1.13.3 / unicode-width 0.2.3 | memory文字列の索引/分割/幅。出力候補はrustdoc |

metadata、検索候補、分類前の原結果は`/tmp/rust-vim-handle-io-audit-db6b860`に保存する。

## 実行による境界観測

Linux/x86_64のGDBでhandle入口と実returnを対応付け、その間のsyscall entry/returnを観測した。heap/anonymous memory/private同期は許可候補だが、下記7caseでは内部syscall自体が0だった。syscall停止はentryとreturnの両方を数えるため、件数を一意なsyscall数とはしない。

| 経路 | handle入口/return | 確認した結果 |
| --- | --- | --- |
| Insert後に保存 | 10/10 | X挿入後の本文と実保存byte |
| read後に独立保存 | 30/30 | alpha/gamma/betaと保存byte、元file/other不変 |
| edit後に独立保存 | 30/30 | gammaと保存byte、元file/other不変 |
| filter後に独立保存 | 33/33 | uppercase本文と保存byte、元file不変 |
| filename Tab補完 | 14/14 | otherへの切替とgamma本文、元file/other不変 |
| shell | 21/21 | 実process起動、本文/元file不変 |
| 検索不一致 | 4/4 | 検索失敗の診断、本文/元file不変 |

全7caseの違反/errorsは0、exitは0。外側ではopen/read/fsync/rename、directory走査、process生成等を観測した。同じ監視v3を修正前のcold regexpへ適用すると13/13でcgroup読込等の42違反を検出し、監視が既知の違反を見逃さないことを確認した。実製品/監視scriptのSHAを前後で照合した。

別途、commit444d24cのLinux regressionはunguarded6/guarded6を独立processで実行し、禁止open/writeのcontrol2も確認済み。元Native24比較群は全成功している。これはcold compile修正の受入であり、全handleの全入力列を動的に列挙したという意味ではない。

## 失敗資料と限界

最初の追加監査は未作成TMPDIRを指定しており、通常実行でもfile操作が失敗した。原結果を保存し、directoryを作成してから再検証した。GDBの表示とinferiorのstdoutも交差したため、v3ではfd1 writeのentry bufferを別保存して完全な状態JSONを検証した。

straceのunwindは既知の違反でもhandle frameへ届かなかった。stackにhandleがないことを純粋性の証明には使わない。GDBの結果も選んだ7経路の実行証拠であり、任意callbackや未使用公開APIへ一般化しない。

原結果、negative、7経路、source検索とmetadataは`target/verification/named-input-and-io-audit-96b1584.tar.gz`にも保存した（SHAは隣接sidecar）。静的台帳と現source/通常依存の対応、保存callbackの契約、再監査条件を最終照合した。

## 標準HashMapのseed取得と受入照合

標準ライブラリの間接I/Oも監査した。実使用rustc 1.92.0/ded5c06cfのローカルrustdoc sourceでは、std/hash/random.rs:68のRandomStateは最初のseedをthread-localへ取得し、その後はk0をmemory上で加算する。Linuxのstd/sys/random/linux.rs:164はこの初回seedをgetrandomから取得する。

Editor::defaultはrv-engine/src/lib.rs:587でOptions::defaultを呼び、options.rs:354のHashMap collectで同じthreadのseedを初期化する。EditorはRc<dyn ExHandler>を保持してSendではなく、安全なAPIでこのEditorを別threadへ移動できない。後続のhandle内でstd HashMap/HashSetを新しく作っても同じthread-local seedを使い、OS乱数の取得を繰り返さない。

GDBのgetrandom entry時stackでも、RandomState::new→Options::default→Editor::default→ex_driver::mainを実観測した。乱数取得は全てhandle外で、後続10入口/10return・内部syscall0/errors0/exit0、期待するX挿入と保存byteを確認した。これは現標準ライブラリの実装への依存であり、toolchain更新時に再監査する。

最終照合で通常19packageのsource397fileのSHA/modeを保存した。下位4crateのsource111fileとRootの実6runtimeはcold compile修正の元Native24群受入時と同一である。直前の同製品sourceの標準8gate/2292Rust・failed0/ignored0も全成功しており、今回の変更は受入文書とチェック印だけである。全CIは2e26196の固定checkoutで別途実行中であり、この横断項目の受入をM3-M5や全CIの成功へ読み替えない。

実行資料のcase名invalid-regexは元資料として保持するが、実際に観測した診断は検索不一致である。構文compile errorの検証としては数えない。最終受入JSONはhandle-final-acceptance.json、標準ライブラリ資料と追加traceはstd-source/およびhost-boundary-v3/write/random-v4-result.jsonへ保存する。


## 端末コード名補完追加後の再監査（基点55776d2）

Exのcompletion.rs/terminal_codes.rsと新completion_names.rsを再監査した。追加経路は固定84termcap名・144キー名とEditor所有のeffective入力名から候補を組み立てる。名前のsort、空値除外、大小文字比較はmemory上で完結し、型/保存callback/Root dispatcher/依存方向は変わらない。include_strの読込はcompile時である。通常19packageのsourceは398fileとなり、前受入397fileのうちExの2fileだけが変更、新1file以外の395fileはSHA/mode同一だった。

再buildした実6runtimeとnon-doc source1123file、固定Native2実行物を凍結して、元7経路に端末名補完を加えた8経路167entry/167returnを再実行した。内部syscall0/違反0/errors0、期待する本文/保存byteと全exit0を確認した。端末名19実PTYと元端末値36実PTYも全観測field/独立保存/TTYが一致し、同sourceの標準8gate・2296Rust/failed0/ignored0も成功した。旧Native24群の記録は2e26196構成の受入資料として保持する。

新記録は/tmp/rust-vim-dynamic-termcode-55776d2/acceptance.jsonとhandle-finalに保存する。source/runtime/Nativeの終了監査は差異0。全CIは別の2e26196 checkoutでreadonly PTY観測に失敗しており、今回の再監査や新機能の通過を全CI成功へ数えない。
