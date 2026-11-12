# 逆順rangeの実装引継ぎ

260bd96を基点とする基本子項目の実装・検証記録と残要件。通常の質問/拒否/承認、質問履歴/ACK、先行query/検索wrap、通常read/基本Unix writeの完了報告は、最新2087Rust/標準8gate・1573状態/225PTY・恒久63状態で確認した。任意幅/属性/形式、wq/bar/readonly混在、取消/古い通知や全入力由来等が残るため、逆順range全体とファイルMVP/M3は未完了。初期/中間の失敗を下記へ保持し、現在の成功へ読み替えない。証跡は `/tmp/rust-vim-reversed-range-260bd96`。

## 確認済みの契約

- `red30.json` は6コマンド×5回答の通常入力。Native全30件の出力byte・43register/71mark/options/cursor/text・元fileを保持し、現Rustとの差は30件。回答は `y`, `n`, Esc, Ctrl-C, `Yn`。`n`は同じEx行のbar後続も中断し、回答だけを通常操作へ再生しない。Esc/Ctrl-Cは`n`、大文字Yは再質問。
- 承認前には境界検証や++解析を行わない。`99,1read ++ff=bad missing`のyはE16、`3,1read ++ff=bad missing`のyはE474。nはどちらのエラーも出さない。semicolonによる現在行は拒否しても残る。
- `source3.json` は設定実行時E493、global実行中E16、silent設定実行時の自動入替を実測。前二者は本文不変、silentは全行削除。通常入力の拒否と同じ規則へまとめない。
- `native-ui7.json` は通常端末の質問、回答後、確認解除後、Ctrl-L後の画面・cursor・保存・TTYを保持。初回質問は80×24でcursor(40,23)。n後は本文cursorと回答済み質問が残る。複数質問や承認後E16ではEnter確認へ進む。単独Escの250ms後の画面はキー列判定待ちを含むため、即時の回答完了を証明しない。元観測を消さず、後続実装では入力到着位相も検証する。

## 実装順と所有

1. **評価と検証の分離（WIP実装済み）**。`rv-ex/range.rs`の`evaluate_range_addresses`は符号付きfirst/lastを返す。既存のstrict/jump/validation APIは同じ評価結果へ元の境界検証を適用し、契約を変えない。新3unitは成功。99の後のlookupも完了してから境界を検査できる。
2. **Exの事前評価**。禁止range/bangの検査後、行領域の番地を一度評価する。検索slotとsemicolonはこの時点で確定する。回答後に元文字列を再解釈して検索を繰り返してはいけない。quit/windowやundo/OTHER等の領域はNativeの定義に従い、行領域と混ぜない。
3. **Engineの回答待ち**。入力済みcommand履歴とは別に、解決済み符号付き範囲、残りのcommand/bar、先行MessageLine、入力由来、対象buffer/window/versionを所有する。回答待ちは`command_is_pending`/`command_needs_response`と入力取得へ接続する。回答は既存InputQueueを使い、mappingとNormalEnd/GlobalStepの先行実行を防ぐ。I/Oや回答用の端末readをEx/Engineへ足さない。
4. **回答と再開**。yでfirst/lastを入替後、境界検証と引数解析へ進む。n/Esc/Ctrl-Cで現在のcommandと同一行の後続を破棄する。他のキーは回答表示を記録して再質問する。回答キーを通常操作へ漏らさず、Ctrl-Cを一般編集割込と混同しない。古いI/Oや版違いで待機を再開しない。
5. **実行由来**。設定実行、通常入力、normal/macro、global、silentを区別する。KeySource::Scriptだけで設定実行と決めない。`execute_script_ex`と非同期/normal継続の所有を調べて実行由来を保持する。設定中E493、global中E16、silent時自動入替をそれぞれテストする。
6. **出力所有と観測**。質問と回答のbyte記録を表示投影から分ける。元30には回答後の診断も含まれるが、現在のex-driverのobserve_outputはEnter直後しか採取しない。回答中・再開後の出力を採る省略可能な観測契約を追加し、既存1510等の入力・field・既定動作を保持する。出力差を無視して成功へ読み替えない。質問履歴に応じたACKと復帰後表示を実Mainでも検証する。
7. **最終検証**。新対話2unitと全元30/Native UI契約を通し、検索が一度だけである回帰、bar/入力由来/拒否時無I/Oを追加する。標準8gateと既存range/bang/file/shell/画面コーパスを固定source/runtimeで検証してからcommitする。

即時エラーの維持や無条件swapは採用しない。元文字列を保存して回答後に再評価する案も、検索slot/semicolonと非同期再開を二重に更新するため採用しない。矩形選択等の範囲外事項は今回変更しない。file/shell MVP親・M3–M5・全goalは未完了。

## Engine接続後の実測と次の変更

- `range_confirmation.rs`が待機command、先行MessageLine、入力、buffer/window/versionを所有する。`ExHandler::resume_range`とExecutorの数値range再構成でlookupを繰り返さない。`uses_line_addresses`はNative ADDR_LINESの16commandに限定。暗黙のbare range移動を除外する。初回全rv-exでbare移動2回帰を検出して修正し、全rv-exは成功した。
- InputQueueの確認応答処理でmappingとactionの先行処理を抑止し、回答だけをconsumeする。Ctrl-Cはこの待機中には一般の編集割込として扱わない。`execute_script_ex`の実行由来を保持し、global/normal内部のexecute_exで質問出力所有を消さない。全行削除時の情報は共有行削除処理が生成し、silentでは抑止する。
- `ex-driver`の新しい省略可能flag `observe_range_confirmation`だけが回答後までの記録を採る。既存observe_outputの採取位置/既定動作は保持する。`engine30.json`は30全状態一致・全行削除のbyteだけ3差。`engine2-30.json`では元全30が全byte/全状態一致。Native oracleと全input/fixtureは元red30から保持する。
- `paired-ui7.json`ではyes/no/Escape/Ctrl-C/bar-noの5条件が全7field一致。uppercaseとboundsの2条件はfollowing画面だけが不一致。Nativeは質問履歴2行とEnter確認を出すが、現Engineは単一messageで終わる。原失敗を残して既存出力確認へ接続する。Yとnを分割して到着させる追加観測も必要で、元7だけで質問途中の表示を証明しない。
- Native再質問/エラーACKへの接続では、質問記録のbyte所有を表示投影から分けたまま、履歴の行と背景/scroll/cursorを扱う。現在のbounds unitは内部messageでE16を確かめるだけなので、Native画面に基づく質問履歴・ACK・復帰の強い期待も追加する。元30の出力fieldを削除したり、2差を成功へ数えてはいけない。
- 先行queryや検索wrapのあとに質問するケース、回答後に本物のread/write/filename展開を行う非同期ケースを追加する。現記録はresume_rangeが直ちに返す出力までで、後続I/O完了の診断所有は未接続。prefix重複/欠落と古い通知、設定からnormal/macroへ渡る入力由来も追加検証する。
- 最新sourceでsilent抑止の新回帰を加え、rv-ex全618testとworkspace clippyが成功。標準8gate/2068Rust成功はこのsilent抑止前の候補であり、最終gateとして使わない。最新workspace全testはdirect_saveの既存5秒待ちtimeoutでexit101。保存test/fileio sourceはHEADから不変。同一実行物の3testを期限/並列数そのままstraceすると成功したが、原因未確定なので元workspace失敗を成功へ数えない。最終全8build/固定Native全corpus/監査/commitは未完了。

## 質問UIの追加実装と実測

- 完了質問の履歴をEngineが保持し、Viewは質問ごとの物理行数とちょうど端末幅になる場合のpending-wrap cursorを扱う。再描画による重複scrollを防ぐ。複数行の回答または後続エラーは既存HistoryOutputのEnter確認へ進める。
- 履歴背景は承認編集より前に取得する。空buffer情報は質問ACK中へ混ぜず、ACK後に保持して幅に応じて中間を省略する。新Ex12/View3、最新標準8gate/2075Rustが成功。前段のworkspace direct_save timeoutは原因未確定の失敗記録として残る。
- question-ui26.jsonは狭幅ACK観測の前提も含め12差を保持。ACK検出を折返しへ対応したquestion-ui26-wrapped.jsonでは3差を保持。その3差を背景/保持情報で修正したquestion-ui26-kept.jsonと最終ui-regression/question26.jsonは26一致。幅20/39/40/41/80/120、高さ12/24、Y/n分割到着を含む。狭幅のraw診断byte一致までは証明していない。
- 元状態/全診断byte30は最終ui-regression/owned30.jsonで一致。旧176PTYも一致。元1510も最終比較で全状態/全byte一致。source/8runtime/observer/Nativeは不変、全process terminal回収済み。記録監査10772/errors=[]。commitは未完了。
- 次は先行query/検索wrap、実read/write/filename非同期完了の診断所有と背景/保持情報の寿命、normal/macro/設定由来、古い通知、特殊入力/長出力/resizeを検証する。親項目は完了にしない。

## 非同期readの出力所有

- async-red18.jsonは18条件中5output差、stateと元fileは全一致。先行queryは既に記録されたprefixを再開後エラーへ再投入していた。質問表示履歴へ移し、resume_rangeには既出MessageLineを再投入しない。prefix-unit-red.logを保持。
- read完了は質問byte記録をRequestIdへ結び付ける。承認直後の「読み込み中」は完了診断ではないので記録しない。read report生成時に元の名前と形式付きbyteを記録し、finish_ex_ioがbar継続へ移るとき記録を保持する。async-unit-red.logを保持。
- meta=Noneの欠落readはE484と質問付きEnter確認。元の日本語期待はNativeとの差だったため既存missing-sourceテストもexact E484へ強化した。async-missing-red.logを保持。要求の質問/背景は完了まで保持する。
- async-candidate2-18.json全18とasync-ui8.json全8が一致。最初のcandidate18の欠落file1差、UI8-initialの同1差を保持。一般のI/O継続すべてを証明しない。取消/古い通知、反復read、途中read/codec/空、filename expansion、write/shell、再質問後成功ACKは引き続き検証する。

- 最新標準8gateは2079Rust/失敗0/ignore0で成功、追加監査3943/errors=[]。async-finalで最新8runtimeを固定し、75170（元1510）、99792（旧176PTY）、44863（新18/元30/UI8/元26）を最終比較中。終了を確認するまでsource/runtime/observer/helperを変更しない。最終監査/commitはまだ未完了。

## 未commit WIPの点検（最終比較待ち中、部分レビュー）

- 状態/入力/Ex/描画の変更と追加testを読んだ。全review完了や欠陥なしの判定ではない。通常read以外の次の具体的条件は`UNVERIFIED`で、コードからの疑いを実行済みの欠陥と呼ばない。レビュー中はsource/observer変更を行っていない。
- `crates/rv-engine/src/loading.rs:600`のordinary判定は末尾readに限り、`632`の診断記録はfile_reportがある場合だけ。3行bufferで`2,1read other`をy承認すると、途中へ挿入できてもreadのraw報告を失う疑い。元3,1readの成功に一般化しない。Nativeとstate/output全fieldを照合し、その後に生成位置を直す。
- `crates/rv-engine/src/ex.rs:526`のfinish_filename_completionは受理した要求を取り、handlerが別IDのLoadFile等を生成するが、range_confirmation_ioを新要求へ移す経路がない。`3,1read <absolute-path>*`のyで質問はあるが完了報告/ACKを失う疑い。途中/拒否/警告/未一致も併せて観測する。
- `crates/rv-engine/src/ex.rs:599`ではrange出力は失敗だけを共通採取し、成功はread hookだけ。`3,1write <new-path>`のyで書込は正しくても成功診断が欠落する疑い。Native/Rustを同じpathの不存在状態から実行し、元fileと出力先byteも独立検証する。
- `crates/rv-engine/src/range_confirmation.rs:212`は非同期待ちなら同期の再質問ACK分岐より先にreturnし、finish_ex_io成功時は保存質問を破棄する。`Yy`でreadを承認した時の画面/ACKをNativeで確認する。
- 取消/古い通知、幅変更、特殊キー、検索wrapの診断prefix、normal/macro/設定由来、狭幅raw byte、shell/filterも未達。観測中の固定を解除した後、上から再現し、失敗と予測を保存して一原因ずつ修正する。

## 点検シナリオの実行結果と次の設計

- async-finalは1558状態/210PTYが全成功、全process terminal回収、audit7001/errors=[]。これ以降の変更をその通過へ混ぜない。
- ownership-red15は5command×y,n,Yyで9output差、全state/元file/書込先byte一致。新Ex3は先行red後に修正、最新Ex19/全628とworkspace clippyが成功。途中read報告の生成をfooter採否から分離し、filename要求の移管を接続し、検索wrapをraw質問前へ記録した。元15は全Native metadata/oracleを保持して13一致/未修正write2のみ差。
- ownership-ui12は4一致/8画面差。midread-repeated/expanded-yes/repeated/prefixread-yes/repeatedのfollowing5とsearch全3。全独立保存/元file/終了/TTY一致。これは未完了の証拠で、通過へ数えない。
- 成功readのNative画面は最後の承認質問をreportで置き換える。以前のquery/質問行が残る場合にEnter確認し、確認後はreportを残さない。通常の単一質問readはreport footerを保持する。現deferred contextの質問/背景をこの投影へ使う。
- 検索wrapはraw記録だけを質問前へ加え、質問表示履歴には加えない。Nativeのsearch単独3では質問中はscrollせず、y/n後も質問が1行残り、Yyだけ質問2行のEnter確認。queryとwrap複合・狭幅等は別検証が必要。
- filename展開後readはCtrl-Lで最終画面/保存が一致するが、その前の更新がない原因は未確定。元UI12の0.25秒位相/全失敗を保持し、別の完了readiness観測で遅延と描画更新を区別してから修正する。既存timeoutの緩和で通さない。
- write2はNativeのyだけ成功報告2回、Yyは1回のbyteがあり、元rawを保持して原因と画面を調べる。単純な重複除去やy条件のhardcodeをしない。
- 追加監査2942/errors=[]、全process terminal回収済み。最新candidateの8runtimeはdebug Main/driverだけ新build、他は前段全8buildの実行物。前の8gate/2079とexact4file差で、最新全8gateとは扱わない。最新4file後の全回帰/commitは未完了。

## write完了通知の決定（実装前）

- Native write-redraw4で、末尾Escapeなしでも単一承認の成功報告は2回、YyのACK後はEscape/Enterどちらでも1回。Escapeによる再表示仮説はmiss。set_keep_msg後に通常画面へ戻る際の再表示とACKによる消去を区別する。
- Coreにファイル存在検査を追加する案は採用しない。別の開始通知へ新規状態を載せる案は、実際の保存結果と別要求/取消の所有が増える。既存のSavedMetaへnew_fileを追加し、Rootが保存前のcheck結果から返す。atomic新規はtrue、既存へのdirectとrecoveryはfalse。Engineの架空の保存通知testは既存fileをfalseとして明示し、新規は別回帰で確認する。公開型の構築箇所は機械的に更新するが、既存test/期限/コーパスを削除しない。
- PendingSaveは実際の選択行数を保持し、meta.lenとformat/endoflineから完了報告を作る。通常成功表示をNative形式へ移す。range質問の最後の承認行はreportへ置換し、以前の出力がある場合はACK・なければkept reportを再表示する。byte記録はRootの表示I/Oと分けたまま維持する。wq/bar/任意codec/狭幅/shortmess/readonly混在等は別途Native検証が必要で、今回の基本writeだけで親を閉じない。

## 最新write/read候補と最終比較

- read成功時は最後の承認質問をreportへ置換し、以前の質問/queryがある時にEnter確認。検索wrapはrawだけに保持。別reportが出ない同期完了は回答済み質問を1行残す。新Ex22成功。元0.25秒UI12の3差と、途中read reportが消えるNativeに対する誤ったreadiness観測timeoutを保持する。展開readだけ完了reportを待つ別completed12は全成功し、既存10秒deadlineは変更していない。
- Native write-redraw4でEsc原因仮説を棄却。single承認はEscなしでもreport2回、再質問ACK後はEsc/Enterどちらも1回。基本writeの初期報告と通常画面復帰のkept再表示を区別して実装した。
- SavedMeta.new_fileはRoot atomic保存の既存checkから返し、direct/recoveryはfalse。Coreは選択行数/meta.len/形式を使い、I/Oなしで完了報告を作る。既存構築箇所はfalseを明示。戻り型fn本体へ誤ってfieldを挿入したcompile失敗と、共有filename helperの可視性compile失敗は記録を残して修正した。
- Ex23/Rootsave9、元ownership15・writeUI3・completed read/searchUI12が全成功。最新標準8gate/2087Rust・失敗0/ignore0。completion-finalへ最新source/全8runtime/observer/helper/Nativeを固定し、15244（元1510）、65073（旧176PTY）、91428（新63状態+49PTY）で1573状態/225PTYを比較中。全terminal回収までsource/runtime/observer/helper変更・rebuildをしない。最終監査/commitは未完了。
- wq/同一行bar/形式変換/任意幅/shortmess/readonly混在/空行・範囲切出し/取消と古い通知・入力由来等は残件。基本比較だけで逆順range全体やfile MVP親を閉じない。

## 基本子項目の検証完了

- completion-finalの全processは同handle terminal0、1573状態/診断byte/元file・225PTY/独立保存/TTYが全一致。最終監査16644/errors=[]。初回監査16642中1誤判定は、formatterの元構文エラーを後続のE0624ログから探した記録先の誤り。初回audit-initialを残し、元tool出力と明示的な別再現を区別して保存した。
- scripts/differential-reversed-range.pyへ元30/async18/ownership15の63条件を恒久化し、scripts/ci.shへ追加。別の短いfixtureでも全Native状態/metadata・診断byte・元file/独立書込先が一致。AST/bash構文確認と追加監査1952/errors=[]。Rust/実行物は2087gate時から不変で、以後のcode差は恒久Python1本とCIの1行だけ。CI全体の最新clone実行はまだ行っていない。
- チェックリストはこの基本子項目だけ[x]とし、file MVP/M3/M4/M5と全goalはactive/PARTIALを保つ。残要件は上記のままで、次はwq/同一行barと取消・古い通知、任意形式/幅/属性と全入力由来をNativeで再現する。


## write後bar継続の候補（基点0ae8a91）

- 成功writeのkept report再表示はFileSaved到着時ではなくbar継続完了時に決める。後続query/print/errorは履歴を所有し、別readは型付きCompletionReportを置換する。quiet setだけ元write footerと通常復帰時の再表示を保持する。wqの未検証をこの結果で閉じない。
- 非同期bar再開の先頭space/tab/colonはdispatch前に読み飛ばす。直接ExHandler APIは元入力を保持する。typed物理Tab補完およびCtrl-V Tab履歴は別の未解決差として保持する。
- HistoryBackgroundへnumber値を保存し、ACK中は保存背景のgutterを使う。実buffer/motionの設定値は現在値を使う。read reportでACKすると既存ScreenCacheの部分画面再利用を有効にし、Ctrl-L後は全bodyを再描画する。
- Native observerはcapture_messagesと正常mode待ちの併用時にresult生成後へoutput代入する。併用の元E121/10秒timeoutとmode r部分観測を保持し、既定observer script/stateはbyte一致を確認した。
- 元63と継続18の恒久81、UI18/位置2/状態18/元63、対象Core31/View5は成功。標準8gateと全8build後の最終広域比較・記録監査・commitは別途必要。詳細の全失敗/段階/証跡はdocs/progress.mdと/tmp/rust-vim-write-tail-0ae8a91に記録。親機能・M3-M5・全goalは未完了。


## write継続の確定した契約と検証

- 完了報告はRead/Writeのenumで所有し、writeの通常復帰時再表示をbar継続完了へ延期する。quiet setは保持、query/print/errorは後続出力へ所有を移し、readは完了reportを置換する。
- 長い保存先は既存file省略処理を使う。質問開始時の表示済みcommand行数を保持し、再質問で1行へ戻す。単一承認の折返しcommandには複数行のmessage領域が残る。write報告が端末幅ちょうどで終わる場合、次readの先頭CRを追加しない。元長fixture81/14差→一律省略候補1差→最終0差でNative oracleを保持して検証した。任意幅/属性・shortmess全体を検証したとは扱わない。
- ACK背景は元number値を保持し、readのACK解除は既存部分画面cacheを再利用、Ctrl-Lで全再描画する。Native observerのcapture_messagesと正常mode待ちの併用を修正し、既定生成script/stateはbyte同一を確認。
- 最新標準8gate/2096Rust、最新全8実行物の恒久81状態/診断byte/独立fileとUI18/read位置2が全成功、監査20398/errors=[]。元1510/旧176PTYは幅修正前候補で全成功。保存障害注入の先行5秒timeoutは未確定残件として保持し、最新workspace成功や同実行物trace3成功で元失敗を消さない。
- 物理Tab補完/literal Ctrl-V Tabは各15観測中6件で残存差を保持。wq・取消/古い通知・全入力由来・任意形式/幅/属性、file MVP親/M3-M5/全goalは未完了。


## wqの基本終了と保存後の拒否

- 対象は全文wq、変更済み部分wq!、変更済み別名wqと後続barの3command×y/n/Yy/Esc/Ctrl-C。元15実端末対では保存/終了/TTYは全一致し、別名保存後の未保存拒否だけ応答2差。Native ex_exit→do_write→check_changed_anyを照合し、成功保存と終了拒否を別段階として扱う。
- savingは元bufferがmodifiedならE37/E162を返す。rangeのdeferred failureでは成功済みWrite(quit=true)報告を質問の後へ保持し、両診断を追加する。元q診断や保存状態/IO/quit判定/後続停止条件は変えない。新Core1は先行red後成功、関連36成功。
- scripts/pty-reversed-wq.pyは元の質問/応答/ACK/後続画面を全保持し、独立した元file/範囲保存byte/終了/TTY期待値を比較する。初回raw ASCII readiness失敗は画面decoder条件へ直し、元10秒期限を保持。移植後は元fixture15と異なるtempfixture15を実走し、CIへ追加した。
- 最新全8gate/2097Rust・最新全8実行物で30PTY/元range81が全一致、監査6946/errors=[]。先行direct_saveの既存5秒timeoutは保持し、同workspace/同実行物trace成功と最新標準検証成功で原因解決とは呼ばない。
- 実I/O失敗・取消/古い通知・任意codec/幅/属性/全入力由来、Tab差、file MVP親/M3-M5/全goalは未完了。


## Core取消と遅延通知の分離

- cancel_ex_ioは発行済みsaveを保持してquit=falseにする。取消要求とrange_confirmation_ioが一致するときはio/deferredを解放し、後から正当なFileSavedが届いても取消済みrange transcriptへ追記しない。保存結果のmetadata/保存版反映や通常報告は保持する。製品差分はこの4行。
- 新3testでwrite/wq×y/Yy×Typed Ctrl-C/Event::Interruptの8取消、旧readが新質問へ届く経路、完了済みsaveの重複が新read+Typed queueへ届く経路を検証。初回testの同時save/read前提は既存I/O排他に反し、3,1readの挿入位置期待値は旧Native81の末尾追加と異なったため訂正し、両元失敗と原testは証跡へ保持した。元の取消ledger追記失敗は修正前後で確認。関連Ex34/既存保存21成功。
- 標準8gate/2100Rust成功。最初の最終PTYはNative終了待ちの2poll間競合で失敗したがexit0/TTY復元済み。実helper関数をAST抽出した決定的testでbefore失敗/after成功を確認し、元10秒期限のまま終了時predicateを再確認するよう修正。Rust/全8runtimeはgateから不変、Python helperは別途AST/race/再Nativeで検証した。
- 最新実行物の元81状態/wq30PTYが全一致、最終監査5540/errors=[]。元Native oracle・先行部分3/競合例外raw/exit0/TTYを保持。Core通知順序の検証と、実OS I/O中にNativeを中断する検証は区別する。実I/O中取消・任意通知順/全入力由来・wq実I/O失敗・Tab・任意形式/幅/属性、file MVP親/M3-M5/全goalは未完了。


## 実保存失敗の段階とRoot APIの順序

- 元24（copy、dir、強制dir、親不存在/force、親0500/force、copy+bar×y/n/Yy）では全file/dir/mode/他stateが一致し16output差とcolon2差を再現。Native do_writeはE13/E17でbuf_write前に拒否し、開始後はfilename行とE502/E212を返す。private型付きWriteDiagnosticでRootのcanonical診断を返し、public IoErrorや安全保存/外部変更保護を保つ。
- 最初の案は低レベル変換より前へcopy検査を移して既存unavailable_encoding testを壊した。既存testを維持し、Ex入口preflight_file_write（Main/ex-driver）を分離して、上位E13/E17優先と低レベルE213優先を両立する。不可codecと既存copy3を追加してNativeでも確認した。
- 質問開始時のprevious_commandをdeferralへ渡し、失敗した非空barの':'を復元する。通常Exでは直前set nonuを保持し、global生成bodyでは既に保存されたouter globalの':'を保持することを全状態2件で確認。
- 開始名はbyteだけではなくdeferred質問履歴へ一度追加し、成功時は外して完了報告へ置換する。最初のUI27は開始後失敗10でfilename行を欠落したが、同Native oracleを保ったまま全一致へ修正。
- 最新標準8gate/2102Rust、最新全8実行物の元29/別29/旧81=139全観測状態、UI27/旧wq30=57PTY、保存marker7が全成功、監査9049/errors=[]。元失敗/compile失敗/編集helper ValueError（転記を明示）と旧APIの順序差を保持。
- 新恒久helperのUID0分岐は検証子を65534へ落とすが、ローカルUID1000では未実走。既存Docker/CI確認に含め、現在の部分検証を全CI/最新clone成功へ一般化しない。他保存段階・実OS I/O中Native取消・任意形式/幅/属性/特殊file・全入力由来/Tab、file MVP親/M3-M5/全goalは未完了。
