# 進捗

## 現在

起動readの遅延読込・undo・報告をEngine/Rootへ接続して局所検証済み（基点6a7f976、全体active/PARTIAL）。元read要求/Loaded/PreparedLineUndoを第二Loadへ所有させ、argument読込後にCoreの物理Load＋appendを適用し、元Ex継続へ戻す。空/失敗readは予約と空headerを保ち、後置argument報告をACK後へ保持する。変更/操作終端mark、codec/meta/readonly、警告優先と二段の取消/遅着も検証した。新Engine10/Root3、最終1850Rust/失敗0/ignore0・全8gateがterminal0。元29を完全な前置に保った通常PTY40は全画面/cursor/ACK/独立保存byte/元file/終了/復元が一致し、CIの既存呼出しで実行する。

初回818hashの27群は26成功/UI1失敗、marks修正後の818hash/実entry41の27群も全handle回収済みで26成功/read1失敗。どちらも完了前の画面採取をNative/旧6a/現CLIの遅延対照で診断した。元の入力・corpus・全比較・時間閾値・10秒deadlineを維持して完了待ちを加え、履歴44/従来遅延2/新directory遅延4と、影響read群全体（元36/新遅延8/実PTY24/状態102/global969）が全成功。初回の失敗・未到達後段とfixture/oracleの誤りは別保存し、成功へ置き換えない。最終819hash/実entry41の監査はPARTIAL_STARTUP_READ_INTEGRATION/verification_errors=[]。原本/runtime/前後JSON/metadata/log/trace/次段prototypeを/tmp/rust-vim-startup-read-integration-6a7f976へSHA付きで保存する。

永久10のread8は全field一致だが、置換2は依然red/UNVERIFIEDでCI未登録。次段置換の隔離Ex6は4有効red/2control成功、Native8状態と848source/実test binary/patchを保存済みでmain未統合。plain/空置換とsplit置換でundo範囲が違うため、次はCoreのprefix保存と読込後の通常行保存を区別して実装する。未読込globalとnonbinary fixendoflineは旧CLIでも差を再現し未解決。permission readonly/W10・暗黙write/他の最初の行操作・file MVP/M3-M5/latest clean cloneのrelease性能/fuzzと全goalは未完了。過去の原本喪失/~/.viminfo未復元/保存Timeout/未確定EOF/終了待ち競合/未回収assertも保持する。

前段（6a7f976 commit時）:

読込前に保存した行範囲をundoへ結ぶCore APIを実装・検証済み（基点5a454f2、Root/Engine未接続・全体未完了）。前turnは名前参照のcommit/1824Rust/全27成功と原本保存まで進捗あり。prepare_line_undoは保存行・固定/動的終端・line_count・版/Snapshot/headerを所有し、apply_with_line_undoは共有Ropeの作業bufferで物理Transaction群を検証してから、保存範囲だけのundo/redoと本文/marksを公開する。通常apply/undo replay・既存tests・I/O境界は保持する。新6は全有効redからgreen、新7を含む13でNativeのread undo=abc、0read=end、置換=空先頭行+後続行、原byte・marks/redo/分岐・古い予約/不正batch/終端・空headerを検証した。

全8gateは1837Rust/失敗0/ignore0でterminal0。816hash/実entry41/clock hookを固定した既存全27群を元handleで全terminal0まで回収し、runtime816/2,423,916,024bytesを全SHA照合保存した。永久29は前段5a454f2とNative/Main双方の全fieldが一致。新APIのproduction callerは0で、永久10は従来と同じ8保存差/2表示差のまま（Native期待・全画面/cursor/ACK/元file/終了/復元を保持）。このCore単位でRootのread/置換成功やfile MVPの完了へ広げない。

次段は別のgit archive workspaceへCore4fileだけをコピーし、Engineの4新回帰を有効redで固定した。通常read/0readは最初のappendでargument Loadを要求しない2差、空/失敗readは予約名を消す2差で、main Engineは未変更。846source hash・正確なtest patch/source/binary/logを保存済み。次は元read結果・PendingLoad・Ex継続とPreparedLineUndoを所有したEngineの待機/再開を実装し、CoreへI/Oを入れずRoot報告/ACKを合わせる。permission readonly/W10、暗黙read/write/他の物理操作・M3-M5/latest clean clone release性能/fuzzと全goalは未完了/active。既存のraw喪失/~/.viminfo未復元/保存Timeout/未確定EOF/終了待ち競合と未回収assertも保持する。

前段（5a454f2 commit時）:

未読込の起動argument名の参照APIと明示editを修正・検証済み（基点1bd3824、全体未完了）。前turnはRoot統合のcommit/証跡保存まで進捗あり。今回は予約中・InsertのLoad待機中のpathを、buffer番号・%/#特殊register・名前lookupとeditの既定名へ公開する。名前の参照だけで本文/version/metaを変えず、実名table・I/O要求の寿命とcancel/disarmを維持する。新Root1/Engine3は旧22/15を前置に有効redからgreen。全8gateは1824Rust/失敗0/ignore0でterminal0。

元25を前置にedit %/#1/%:p/省略の4条件を加えた永久29はNative/Mainの全画面/cursor/ACK・独立保存byte/元file/両終了/復元で全一致。保存済み1bd3824 CLIは元25全一致/追加4のinitialだけ不一致。813hash/実entry41/clock hook/旧CLIを固定した最終全27群を元handleで全terminal0まで回収し、runtime813/2,420,632,581bytesを全SHA照合保存した。Core/View/Root controller/入力/CI/依存/旧assertと既存26群のobserverは不変。

read/置換の最初の行操作は未実装。新scripts/pty-startup-first-line.pyに10の独立Native期待と全画面/ACK/byte比較を固定し、Native-onlyは全成功、Rootは8保存差/2表示差の有効redを保持する。CI未登録・TODO(agent): UNVERIFIEDであり、名前参照29の成功やfile MVPの完了へ数えない。通常PTY7・Native状態10・GDB3でread undo=abc、0read undo=end、置換undo=空の先頭行+後続3行を確認した。Nativeの保存済みtop/bot/newbotとue_bot規則をCoreのbyte inverseと区別する次段設計へ進む。permission readonly/W10・暗黙read/write・他の物理行操作・M3-M5/latest clean clone release性能/fuzz、全goalは未完了/active。過去の原本喪失・~/.viminfo未復元・保存Timeout/未確定EOF・前段の終了待ち競合と未回収assertを保持する。

前段（1bd3824 commit時）:

Rootの起動argument遅延読込・初期報告を統合・検証済み（基点508a263、今回の局所単位を検証済み、全体未完了）。前turnのEngine13/1803Rust/全8gate/26群commitから進捗あり。Insert準備済み操作をRootのLoadへ接続し、missing時は既存と共通の回復候補走査と空Loaded constructorを使う。file報告をsource診断から分離し、初期画面前のblank canvasでACKするorigin、undoの連結/保持、空Insert後のfileinfo消去、20列のprompt折返しを実装。DirectoryはNative NOTDONEとして準備済み編集を続け、本当のread failureと区別する。hard failure後に同じ引数を二度読まないよう名前を保持し、stale/取消を検証した。新Engine2/Root8/Root I/O3/回復候補1/View3に、既存シグナル隔離child内の新Reader helperを含む1820Rust/失敗0/ignore0・全8gateがterminal0。

元11を前置に保つ永久PTY25（明示edit/20・40列/Directory/文字Ctrl-C/OS SIGINT/長い名前）でinitial/全ACK/before_save・cursor/保存/元file/終了/端末復元が全一致しCIへ追加した。両子processのtime/CLOCK_REALTIMEだけを1000へ固定し、SystemTime=1000と実Instant/monotonicの20ms進行を別に検証、入力タイマーは実時計のまま。812hash/実entry41と観測clock hookを固定した旧26+新25の初回27群は、全handleを回収し26成功/More26の終了待ちobserver1失敗。More26はshorter/Rootが成功終了0した瞬間の二重poll競合で、raw38910bytes/geometry/exit0を別保存したが、当該caseの保存・復元のassertは未回収。全27回収とruntime812の保存後にobserver1fileだけをexit専用の単一poll待機へ修正した。他811hashは不変。元10秒/全入力/全phase/独立byte/復元assertを維持し、利用するMore26/resize7/print21/ACK13の4群は元handleで全terminal0を回収した。元の失敗と後続の成功を区別し、frozen/jobs/全handle/collected・変更前176JSONを/tmp/rust-vim-startup-root-integration-508a263へ保存した。Rust sourceと実entry41は全8gate後から不変のため、observerだけの修正後にRust gateを重複実行しない。

permissionのreadonly/W10と同じnormal内の失敗後入力、早期名参照/Exの最初の行操作/codec等は未完了。Native/Rootの独立診断8はEx置換・read other・read %の3保存差と、dd/rZ/ccZ/J/>>の5対照一致を確認しただけで成功へ算入しない。file MVP/M3-M5/latest clone release性能/fuzz、全goalは未完了/active。新signal fixtureの独立child追加で旧EOF testを再度誘発し、既存注意書きに従い新assertを元の隔離childへ移した（旧EOF/旧signal assert・並列度は不変）。straceは現失敗のclone/exec間のwriter保持を捉え、初期failとtracefailを保持する。過去の原本喪失・~/.viminfo未復元・保存Timeout/別の未確定EOFも後の成功で相殺しない。

前段（508a263 commit時）:

起動argument遅延読込のEngine単位を実装・検証済み（基点2d4d8eb、Root未接続/全体未完了）。未変更の無名空bufferへargumentを予約し、InsertのPreparedNativeEdit後・Core適用前で行置換/行追加と記録キーをPendingLoadへ移す。既存のpending_load待機で同じnormalの続きを止め、照合済みLoadedを空bufferへSave、準備済み操作をContinueで適用して再開する。Core/一般interrupt_input/RootStartup/旧assertは保持する。新Engine13と最終全8gateは1803Rust/失敗0/ignore0でterminal0。Native通常PTY6でundo未変更状態・先頭空白ASCII/Unicode/O/Insert内Enterを採取し、Enterをo/Oと区別する1件の有効redからgreenへ修正した。

Root Startupはまだarm APIを呼ばず、Native11に対するRoot6保存差は未修正。v2の新11も同じ6保存差/5対照でterminal1、全Native期待・元file/終了/復元を保持した。file MVP/M3-M5/latest clean clone release/性能/fuzzは未完了、goal active/PARTIAL。v1/v2の全26はそれぞれ809hash/実entry41を保って全terminal0。最終v2はNativeで確認したInsert内Enterの修正後の本体を使用した。元handle/frozen/jobs・v1全runtime809/変更前176JSONを/tmp/rust-vim-startup-lazy-engine-component-2d4d8ebへ保存し、最終全26を元handleで回収し前後SHA一致を確認した。sandboxの次段Root試作はmissing対応後にRoot16/load5/recovery7/候補検出1とNative比較11の保存byteを通したが、main未反映で表示/ACK等は未検証。補助Native状態probe初回はACK未処理のvoidでraw/state保存漏れを記録し、前段の保存Timeout/初期red raw喪失/~/.viminfo未復元等も保持する。

前段（診断commit時）:

起動設定が作る本文と既存argumentの遅延読込を診断・回帰固定（基点bf9ac28、production未修正/全体未完了）。Nativeは最初の準備済み行操作からopen_bufferへ入り、Rootは設定終了後に変更済みbufferへname/metaだけを付ける。GDBでml_replace_len/ins_strとml_append_flags/open_lineの実スタックを採取した。通常PTYの11条件を新scriptへ独立期待byte付きで固定し、valid11/22543はNative全11成功・Rootの保存6不一致/5対照一致（元file/終了/復元は全一致）。--native-only/67926は全11を別実行してterminal0。初回のheadless由来の後続コマンド期待は通常PTYとcursor位置が異なるためvoidとして訂正し、partialと両モードの原本を保持した。

docs/startup-lazy-load-plan.mdはPARTIAL。準備済み行操作＋継続を既存の非同期Loadへ接続する方向だが、停止境界/undo/ASCII batch/表示/早期名参照は未検証で、単純な後置合成や先行openを実装済みとはしない。新scriptはTODO(agent): UNVERIFIEDの有効redでCI未登録、当該checkbox/file MVPは[ ]のまま。production/既存test/CI/全26のobserver sourceは一切変更していない。既存全8gate9991は1790Rust/失敗0/ignore0でterminal0、前commitの807hash/実entry41本と一致を監査する。全goal active/PARTIAL。次は準備済みNative行置換/行追加を止めてLoad応答後へ再開するEngineテストと実装へ進む。M3-M5/latest clean clone release/性能/fuzz・既存の保存Timeout/原本喪失/~/.viminfo未復元等は保持する。

前段（Esc修正完了時）:

同一raw readのInsert開始と単独ESCを修正・検証済み（基点129e5df、全体未完了）。Root InputState.timerは未確定単独ESC+readyキーに限って旧期限を無効化し、timer_dirtyを保って先行キーの処理後へ判断を回す。Insert開始後の25ms仮表示と、同じsliceの本文変更時の通常期限を既存規則で選ぶ。部分CSI/旧Root test・Engine/decoder/Core・中断処理は保持する。新Root4は全redから全greenへ、lib74/既定CLI150ms red→green各1/元12を前置に残す永久26が成功。Root CLI/terminal-app-driver双方の現本体を使用し、新packet14だけ追加ESC settleをFalse、他のobserver既定Trueは従来の1.1秒待機のままとする。

最終全8gate74253は1790Rust/失敗0/ignore0でterminal0。807hash（current806+旧129e5df CLI1）/実entry41本固定の全26群を元handleでterminal0まで回収し、Native元12の全phase/keysと既定CLIの元oracleも保持した。Esc表示項目だけ[x]とし、file MVP/M3-M5/latest clean clone release/性能/fuzzは未達、goal active/PARTIAL。新fixture初回の1.1秒追加待機見落としはvoidで、Native即確定の説明を訂正し、partial/raw・GDB最適化値取得のvoidも保持する。前回の保存Timeout/同期trace・red raw喪失/上書き・~/.viminfo未復元等も消していない。別の次診断v2/67061では、起動設定normal! iZ+既存2行fileでNative保存Z\nlast\n対Root Z\nを確認した。これはEsc成功へ含めず新[ ]に記録し、次はこの既存argumentの後続行読込を診断する。

前段（Esc最終検証中）:

同一raw readのInsert開始と単独ESCを修正・最終検証中（基点129e5df、全体未完了）。Root InputState.timerが先行readyキーの処理前にNormalの期限を決める経路を、未確定単独ESC+readyに限って判断を遅らせた。旧期限を無効化しtimer_dirtyを保持して、Insert開始/同一slice本文変更を処理した後に既存25ms/通常期限を選ぶ。部分CSIの旧契約・Engine/decoder・既存Root tests/中断処理は保持する。新Root4は全redから全greenへ、Root lib74成功。元150msのCLI red/fixed各1と、元12を完全な前置に保つ永久26（新packet14）/61765が全phase/独立byte/復元で成功。補助observerの既定settleは保ち、新packet条件だけcommand内ESC追加1.1秒をFalseにする。

最終全8gate74253は1790Rust/失敗0/ignore0でterminal0。807hash（current806+旧129e5df baseline CLI1）/実entry41本を固定し、新26を含むhint+旧25群の全26handleを検証中。元一覧/tmp/rust-vim-escape-packet-final-handles.json、全回収まで本体/observer変更・再buildしない。新条件初回はobserverのESC追加1.1秒を見落としたfixture voidで、Native即確定の説明を訂正しfull partialとログを保持する。GDB追加1は最適化済み局所値取得で終了したvoid。Esc項目は最終結果まで[ ]、file MVP/M3-M5/latest clean clone release/性能/fuzzは未達、goal active/PARTIAL。前回のdirect-save Timeout/同期trace、初回3+5red raw上書き、旧filter2/W10/EOF、~/.viminfo未復元・More初回red raw喪失も保持する。

前段（初期file報告完了時）:

初期file loadの成功報告を実装・検証済み（基点464c55c、全体未完了）。RootからHOMEと起動引数の元表記を渡し、buffer名のcwd短縮/実pathを保ってfilename/flag/元件数を本文cursorへ表示する。低水準openは従来の無表示、既存診断を優先する。記録終了のcmdline再描画世代を進め、batch中の古いfile報告の復活を修正した。新Engine11/View2を含む1786Rust/失敗0/ignore0・全8gate66416は成功。807hash（current806+旧baseline1）/実entry41本固定で最終4はstartup17/対話SIGINT20を含む25群成功、read15のtall-space採取だけ失敗。400msの制御停止で固定250ms採取の競合を再現し、元10秒の完了prompt待ちで全phase/独立byte一致を確認した。

全26handleを回収・変更前59fileをSHA保存後、observer2fileだけを変更。既存の件数式でSPACEが全40件を終える場合だけ既存のACK完了を待つ。元固定pump/10秒/15条件/キー/全phase/byte期待と、他の呼出しの既定経路を保つ。最終5 read15/14407と制御対照v2/32022はterminal0、Rust source/実entry41本を含む805hashは最終4と同一。監査PASSED_STARTUP_REPORT_COMPONENT_GATES/verification_errors=[]/running=[]。初期報告の項目だけ[x]とし、設定で本文/名前を作る起動経路・i+ESC150msの既存表示差・file MVP/M3-M5/latest clean clone release/性能/fuzzは未達、goal active/PARTIAL。初回direct-save Timeoutはstage未採取、再発分は8fsync計4.483562s+9回目で期限killをtraceへ保持し、保存code/旧test/5秒/並列を変えず最終成功したが修正済みとは主張しない。初回3+5red raw JSON上書き・旧filter2/W10/EOF・~/.viminfo違反未復元・More初回red JSON未保存も保持する。次は初期open後のEsc表示差と、設定作成buffer/残るfile MVP経路を診断する。

前段（最終3/4検証中）:

初期file loadの報告と、記録終了時の古い報告の復活を実装・最終3検証中（基点464c55c、全体未完了）。最終2の旧25群+startup15は全26を回収し、25成功/interactive20のnormal-macro1だけ失敗。806hash前後一致と928fileの変更前snapshotを保存後、記録終了で既存cmdline再描画世代を進める修正を追加した。新View2は1有効red/1対照greenから全成功へ、新Engine11も成功。元15の前置assertを保った永久17/70532と旧interactive20/55494は全phase/独立byte/復元でterminal0。最終3全8gate38883は旧direct-saveの5秒Timeoutで失敗し、8回fsync計4.483562sと9回目の同期中の期限killをtraceで確認した。保存code/旧test/Core/閾値/並列を変えず、I/O状態を別記録した最終4全8gate66416は1786Rust/失敗0/ignore0で成功。807hash（current806+旧baseline1）/実entry41本を固定し、最終4の旧25群+startup17を全26handleで検証中。元handle一覧は/tmp/rust-vim-startup-report-final4-handles.json、全回収までsource変更/再buildしない。初期報告[ ]とfile MVP全体を最終結果まで維持する。旧i+ESC150ms差は別[ ]、初回direct-save Timeoutのstage未確定・初回3+5red JSON上書きも隠さず保持する。M3-M5/latest clean clone release/性能/fuzz未達、goal active/PARTIAL。

前段（最終2開始時）:

初期file loadの成功報告を実装・最終検証中（基点464c55c、全体未完了）。手動editと同じfilename/flag/元件数の報告へ接続し、RootのHOMEと引数元表記を中立Pathとして渡す。buffer名のcwd短縮/実pathと低水準open_file・診断優先を保持する。新Engine11を含む1784Rust/全8gate9121がfsync trace付きで成功。初回52719の旧direct-save通知Timeoutは未確定の一過性失敗として保持し、同3testの既定並列診断67406は2.56s成功・0.25s超のsyscallなしだった。閾値/並列/旧assertは不変、初回の停止stageは証拠不足なので原因を断定しない。

永久startup15/9225は全phase/独立保存byte/復元を一致させ、保存済み旧本体のbaseline15/75188は全15で報告欠落を再現した。初回補助3+5のred raw JSONは出力先共有で上書きしたため復元扱いにせず、元metadata/logと別baselineを分ける。806file（current805+旧baseline本体1）/実entry41本を固定し、旧25群+startup15の全26群を元handleで検証中。/tmp/rust-vim-startup-report-final2-handles.json・frozen.jsonとrunner metadata/logへ記録する。全終了まで本体/観測sourceを変更・再buildしない。初期loadのcheckboxは最終結果まで[ ]、設定で本文/名前を作る起動経路やfile MVP/M3-M5/latest clean clone release/性能/fuzzは未達、goal active/PARTIAL。

前段（正常edit完了時）:

正常editのfile報告を実装・検証済み（基点bcdc4df、全体未完了）。手動editの成功情報にfilename/flags/行数/元byte数を表示し、幅末尾の省略とresizeでの消去、設定source診断との区別を実装した。新Engine10を含む1773Rust/失敗0/ignore0、全8gateは初回修正後95088と時計fixture修正後3117で成功。803file/実entry41本を固定し、元2を含むedit15と旧23群が初回terminal0。旧UI群だけ保存遅延条件の経過秒数0対1でterminal1となったため、初回全結果と本体を920fileのSHA付きで保存した。旧44条件/全画面/400ms実遅延/時間閾値を保ち、テスト用time/CLOCK_REALTIMEだけ固定して、単調時計の実時間一致を追加検証した。UI群46366と独立の固定時計条件32554がterminal0。Rust sourceと実entry41本は初回25群/最終全8gateを通して同一であり、fixture2file以外の801hashも同一。正常edit報告だけ[x]とし、初期open・一般の待機resize/任意read-filter混在・file MVP/M3-M5/latest clean clone release/性能/fuzzは未達。全goal active/PARTIAL。旧filter2/W10/EOF、~/.viminfo更新違反・未復元、More同寸法signal初回red JSON未保存も記録を保持する。次はfile MVPの初期open/残る報告経路をNativeから確認する。

前段（正常edit検証中）:

正常editのfile報告を実装・検証中（基点bcdc4df、全体未完了）。成功した手動editにfilename/flags/行数/元byte数を表示し、狭い幅では末尾を保ち、resizeで消す。設定読込時の成功情報と診断の区別も追加した。新Engine10を含む1773Rust/全8gate95088は成功。803file/実entry41本固定で初回25群を回収し、edit15と旧23群がterminal0、UI群だけ末尾の保存遅延条件の経過秒数0対1でterminal1。これは実時刻の秒境界をまたぐ比較で、画面assertを保持したまま専用shimのtime/CLOCK_REALTIMEを固定する。単調時計と400ms遅延は維持し、そのAPIも独立に検証する。変更前920fileをSHA保存後にfixture2fileだけを変更、同じ本体でUI群46366を検証中。全8gateのRust source/実entry41本は不変。旧25の失敗を成功へ置換せず、正常edit[ ]も最終結果まで保つ。M3-M5/latest clean clone release/性能/fuzzは未達、goal active/PARTIAL。

前段（範囲Ex完了時）:

負semicolon例外後の現在行とbare検索の報告を実装・検証（基点fd3b476、全体は未完了）。Windowのsigned Ex contextでCore Posをbuffer内へ保ち、j/k・横移動/取消、正semicolonのbyte clamp、Normal uとEx undoの区別、load/enew・検索の入力/復帰を実装した。bare検索は正/負の起点ともwrap情報を本文cursorのまま表示する。従来quiet API/公開strict range APIとCore・Root・共通interrupt_input/旧assertを保持する。最終3の全8gate41173は1763Rust/失敗0/ignore0。802file/実entry41本固定でaddress29/31466・context30/4867と旧22群、計24群が元handle terminal0。元9のNative全画面/入力も前回と一致し、旧9/26を前置に保った30と新13Rustの証拠を監査した。

正常editのfile報告2/19772は予測通りterminal1で、filename/行数/byteがRootに出ない別の未実装としてscript/marker/checkbox[ ]に保持する。本文・その後のprint/保存/元file・端末復元は一致し、負contextの復帰は成功している。監査PASSED_ADDRESS_CONTEXT_COMPONENT_GATES/verification_errors=[]/running=[]、全goal active/PARTIAL。次は正常editのfile報告を実装する。一般の待機resize/任意read-filter混在、M3-M5/latest clean clone release/性能/fuzzは未達。旧filter2/W10/EOF、~/.viminfo更新違反・未復元、More同寸法signal初回red JSON未保存も記録を保持する。

前段（最終3、検証中の記録）:

負semicolon例外後の現在行とbare検索の報告を実装・最終3検証中（基点fd3b476、全体は未完了）。Windowのsigned Ex contextとCore Posの安全な投影、j/k・水平移動/取消、Normal uとEx undoの区別、検索入力/復帰、正のsemicolonのbyte clampを実装した。初回全8gateの元clamp回帰を旧assertを変えず修正した。前回最終2の802hashでは旧23群+context26が全24群terminal0だったが、別のbare検索対照4でwrap情報の欠落を発見したため、従来quiet APIを保つ情報表示APIを追加した。

最終3の全8gate41173は1763Rust/失敗0/ignore0でterminal0。元9・元26を前置に保った30が候補成功し、改めて802file/実entry41本を固定して旧23群+context30とpending edit2を25handleで実行中。元handle一覧は/tmp/rust-vim-ex-context-final3-handles.json、runner metadata/logは/tmp/rust-vim-native-regex-ex-context-final3-*、固定hashは/tmp/rust-vim-ex-context-final3-frozen.json。全て終わるまでsource編集/再buildしない。範囲移動checkboxはこの最終回帰まで[ ]を保つ。正常editのfile報告2条件は別の未実装でありterminal1を予測して保持する。一般の待機resize/任意read-filter混在、M3-M5/latest clean clone release/性能/fuzzは未達、全goal active/PARTIAL。旧filter2/W10/EOF、~/.viminfo更新違反・未復元、More同寸法signal初回red JSON未保存も記録を保持する。

前段（最終2、signed context26）:

負semicolon例外後の現在行を実装・検証中（基点fd3b476、全体は未完了）。Windowにsigned Ex現在行を保持し、Core Posはbuffer内へ投影する。新Ex11と元9+追加17のNative26対が候補成功。最初の全8gate90939で元semicolonの末尾文字clampを失う回帰を発見し、旧assertを変えず修正した。再検証41454は1761Rust/失敗0/ignore0・全8gateがterminal0。802file（観測helper/固定Native込み）と実entry41本を固定して、旧23群+新context26の24群を実行中。元handle一覧は/tmp/rust-vim-ex-context-final2-handles.json、runner metadata/logは/tmp/rust-vim-native-regex-ex-context-final2-*、固定hashは/tmp/rust-vim-ex-context-final2-frozen.json。全jobが終わるまでsource編集/再buildしない。

別の未実装として、通常:edit! %のfile報告がNativeには出るがRootで消える対照/例外後2条件を保持し、同じ本体でterminal1を予測して検証中。負contextの復帰自体と保存本文は一致する。範囲Ex checkboxは最終回帰まで[ ]、file MVP/一般待機resize/任意read-filter混在、M3-M5/latest clean clone release/性能/fuzzも未達、全goal active/PARTIAL。旧filter2/W10/EOFの未確定記録、~/.viminfo更新違反・未復元、More同寸法signal初回red JSON未保存も保持する。

前段（fd3b476、範囲だけのEx基本経路）:

範囲だけのEx移動の基本経路を実装・検証（基点e3783cd、項目と全体は未完了）。最終全8gate7647は1750Rust/失敗0/ignore0。793file/実entry binary41本を固定し、新address29/92639・footer7/26467と旧21群が成功した。初回IO74755のNative post観測失敗と外部traceのJSON化失敗を保存し、故障処理400ms遅延でNative/Root双方の早過ぎる採取を証明。旧44の全assert/キー/10秒wait/並列を保持したACK画面の前置条件と遅延2を追加し、最終IO26898を同じruntime41本で全4script成功へ検証した。

範囲Exの負semicolon例外後はNativeの不正な現在行が次のprint/Normalへ残る。永久context9/45818は8失敗・1G対照1成功のterminal1で、その失敗を隠さず項目[ ]/CI未登録/未実装markerを保持する。監査はPARTIAL_ADDRESS_ONLY_CONTEXT_PENDING、verification_errors=[]/running=[]だがremaining_failures=8。次はCore Posの安全な境界とは別にsigned Ex contextを保持し、例外後の現在行とNormal復帰を一致させる。一般の待機resize/任意read-filter混在、M3-M5/latest clean clone release/性能/fuzzも未達、全goal active/PARTIAL。旧filter2/W10/EOFの未確定記録、~/.viminfo更新違反・未復元、同寸法signal初回red JSON未保存の記録も保持し、今回の成功で相殺しない。

前段（e3783cd、本文scroll後の完了済みEx入力）:

本文scroll時の完了済みEx入力の消去を先行実装・検証（基点b019f24、全体は未完了）。HEAD archiveにEngine/Viewの表示修正2source・新View2・新PTY7だけを入れた独立sourceで、全8gate/83345は1738Rust/失敗0/ignore0、新7対/20795も全phase・保存/元file/端末復元でterminal0。範囲だけのEx移動は12RustとMain/Native16+12が候補成功だが未コミット、永久29対と統合全回帰は実行前/検証中で、checkbox[ ]を保持する。前回Moreの全21群成功はb019f24の証拠であり、この表示修正の旧全群成功へ流用しない。M3-M5/latest clean clone release/性能/fuzzは未達、全goal active/PARTIAL。旧filter2/W10/EOF未確定、~/.viminfo更新違反・未復元、同寸法signal初回red JSON未保存の記録を保持する。

前段（b019f24、More resize）:

More中のresizeを実装・検証（基点c9358bb、全体は未完了）。最終2の全8gate21388は1736Rust/失敗0/ignore0。実entry binary41本を含む788fileを固定し、新26/22950・global15/29712・旧19群の全21群が元handle terminal0。Engineの既表示行/raw位置/所有行journalとfile報告更新、Viewの物理Frame/window fraction/範囲print開始cursor、TUIの実scroll/clip/pending-wrapを実装した。Rootが同寸法SIGWINCHも受け、旧SIGINT handler/共通interrupt_input/Coreを保持。observerはforeground groupを確認して実寸法変更のkernel通知と明示signalを重ねず、同寸法条件は保持する。監査PASSED_MORE_RESIZE_COMPONENT_GATES/errors=[]/pending=[]。旧assert/corpus/閾値/並列/人待ちを保持し、More項目だけ[x]へ更新した。次は範囲だけのEx移動と大きい行への通常j後footer差。ほかの待機/任意read-filter混在、M3-M5/latest clean clone release/性能/fuzzは未達で全goal active/PARTIAL。旧filter2/W10/EOF未確定と~/.viminfo更新違反・未復元、同寸法signal初回red JSONの上書きと別release-redの記録も保持し、成功で相殺しない。

前段（c9358bb、通常範囲print）:

通常の範囲printを実装・検証（基点1fb3508、全体は未完了）。最終全8gate16489は1718Rust/失敗0/ignore0。実entry binary41本を含む782file固定で、新21/73385・前回ACK13/12279・wrap30/45533+resize7/47618・旧15群の全19群が元handle terminal0。Exの解決範囲を全行表示し、短い単一行の本文cursor/字下げ/前位置、満杯行後の空行、全角右端marker、E749、Moreのbar継続/取消をNativeへ合わせた。監査PASSED_PRINT_RANGE_COMPONENT_GATES/errors=[]/pending=[]。共通formatterの既存変換/旧oracle/assert・corpus/CI順序/依存/人待ちを保持する。More resizeは恒久4/29642で対照のみ一致し、幅/高さ変更3件のsnapshot差を[ ]として保持。表示済みphysical行と未出力raw位置の分離が次の項目。旧filter2/W10/EOF未確定と~/.viminfo更新違反・未復元も記録を保持。M3-M5/latest clean clone releaseは未達、全goal active/PARTIALで、性能/fuzzの新計測とは数えない。

前段（1fb3508、Enter待ちresize）:

Ex出力ページャーのEnter待ち中のresizeを実装・検証（基点81bf3c3、全体は未完了）。最終全8gate87198は1710Rust/失敗0/ignore0。実際に起動するentry binary41本を含む779file固定で、新13/33254・前回30/18172+resize7/39543・旧生成22/準備8/interactive20/history36/arrow45/raw40/mapped55/境界12/hint99/UI104+遅延注入2/read60+意味1071/paging・SIGINT62+undolist42入力208画面/Normal1288+mapping591/IO4scriptの全18群が元handle terminal0。Rendererが出力ごとの物理Frameを保持し、clipと空領域・cursorを追跡する。TUIはresize中に半分切れた全角を再出力せず、解除/新出力では通常描画へ戻す。Engineの論理折返し・Moreの経路を保ち、出力内容/割込promptの更新は別のidentityで表示する。元Native6位相/Core/Root/共通interrupt_input/旧assert・corpus/CI順序・依存・人待ちを保持し、出力resize項目を[x]へ更新した。監査PASSED_ACKNOWLEDGEMENT_RESIZE_COMPONENT_GATES/errors=[]/pending=[]。旧filter2/W10/EOFの未確定記録と、前turnの~/.viminfo更新違反・未復元記録は保持する。次はMore/readonly/shell待機のresizeと長いread/filter出力混在。M3-M5/latest clean clone releaseは未達、全goal active/PARTIALで、性能/fuzzの新計測とは数えない。

前段（81bf3c3、長いExコマンド行の折返し）:

長いExコマンド行の折返しを実装・検証（基点d1776f3、全体は未完了）。最終全8gate22252は1707Rust/失敗0/ignore0で全8gate成功。1005file/271binary固定で新30対47588/resize7対51492、旧生成22/準備8/interactive20/history36/arrow45/raw40/mapped55/境界12/hint99/UI104+遅延注入2/read60+意味1071/paging・SIGINT62+undolist42入力208画面/Normal1288+mapping591/IO4scriptの全17群が元handle terminal0。論理入力を保って本文の一時scroll/peak行/cursor/右下予約/全角marker/結合文字BS/silent/resizeをNativeへ合わせ、長い完了診断・readの部分再描画とE518/E492を実装した。Runtime/Rust/271binaryのhashは第三と同じで、旧history44へ強い前置source事前条件と遅延注入2だけを加えた。Core/共通interrupt_input/旧assert・corpus/CI順序/依存/人待ちを保持し、折返し項目を[x]へ更新した。初回filter2観測（Root/Native各1）のassert位置、旧W10/EOF singletonの実所有者はUNVERIFIEDを保持。補助headless2回の-i NONE漏れによる~/.viminfoの意図しない更新はユーザーへ報告済みで、元内容未取得・未復元、内容読出し/追加変更なしとして違反記録を残す。次は長い出力の幅/resizeとread/filter混在。M3-M5/latest clean clone releaseは未達、全goal active/PARTIALで、性能/fuzzの新計測とは数えない。

前段（d1776f3、生成入力・準備workerのOS SIGINT）:

生成入力・準備workerのOS SIGINTを実装・検証（基点42fb463、全体は未完了）。最終全8gate34164は1686Rust/失敗0/ignore0。C support込み731file固定後、新22対17996/準備8対8724、旧interactive20対93104/history36対25278/arrow45対18669・86876/raw40対7290/mapped55対20236/境界12対18916/hint99対2889/UI104対57542/read60対+意味1071条件13445/paging・SIGINT62対+undolist42入力208画面63334/Normal1288・mapping591条件28003/IO4script95943は全て元handle terminal0。生成prefixのESC→C-C記録と非Typed履歴/echo、mapping/decoder待機の次read/期限・一時cell、同slice編集後ESCの再描画と別packet25ms、準備checkpointのOS flag消費/子未起動と短write後の子終了時消費をNativeへ合わせた。共通interrupt_input/Core/旧oracle/依存/人待ちを保持し、生成/準備SIGINT項目を[x]へ更新。次は長いExコマンド行の折返し（独立68556 terminal1、Native2行/cursor13対Root1行/cursor79、通常の取消/保存/復元は成功）。旧W10/EOF singletonの実原因・継承者はUNVERIFIEDのまま保持する。他signal/wait・幅/resize/長い出力、M3-M5/latest clean clone releaseは未完了、全goal active/PARTIAL。性能/fuzzの新計測とは数えない。

前段（42fb463、通常対話のOS SIGINT）:

通常対話のOS SIGINT所有を実装・検証（基点4868f40、全体は未完了）。最終全8gate78288は1677Rust/失敗0/ignore0。720file固定後の新SIGINT20対27906・履歴36対57816・矢印45対87369/62112・raw40対82550/mapped55対16485/境界12対69934/hint99対7229/UI104対25288/read60対+意味1071条件11964/paging・SIGINT62対+undolist42入力208画面80757/Normal1288・mapping591条件37264/IO4script69389は全て元handle terminal0。基底handlerを対話全期間で保ち、idleでは次packetと残りrawを捨て、mappingを迂回するInterrupt eventで適用済み本文を保って中断する。MoreのESC・readonly/shellの既存所有・共通interrupt_input/旧oracle/依存を保持し、起動設定の残りも取り消す。通常SIGINT項目を[x]へ更新する。次は生成Insert/CommandのESC選択と準備worker等のSIGINT。candidate EOF singletonの実所有者と旧W10 singletonはUNVERIFIEDで、初回失敗/制御fd継承probeを保存した。一般signal/幅/resize/長い出力、M3-M5/latest clean clone releaseは未完了、全goal active/PARTIAL。性能/fuzzの新計測とは数えない。

前段（4868f40、コマンド行履歴）:

コマンド行履歴を実装・検証（基点84dd6ce、全体は未完了）。境界を含む最終全8gate36943は1674Rust/失敗0/ignore0。717file固定後の新history36対53311・旧矢印45対19754/80976・raw40対16885/mapped55対83630/境界12対22853/hint99対27390/UI104対33475/read60対+意味1071条件48125/paging・SIGINT62対+undolist42入力208画面65501/Normal1288・mapping591条件3704/IO4script38840は全て元handle terminal0。prefix/取消/重複・容量0〜10000・vi reset・入力源/search区切り/同一mappingの置換をNativeへ合わせ、query/診断/wrap案内の本文cursorとfooter保持、履歴端の生成tail破棄とTyped tail保持を実装。元history1のAST/assertを保持し35を追加、矢印/履歴項目を[x]へ更新した。Root/Core/共通interrupt_input・旧oracle/依存/人待ちを保持。次は通常Normalの外部OS SIGINT（Native生存/Root exit=-2、独立観測26168 terminal1）を恒久化してhandler所有と次のpacketの割込消費を修正する。旧W10 singletonは原因UNVERIFIED。一般signal/幅/resize/長い出力、M3-M5/latest clean clone releaseは未完了、全goal active/PARTIAL。性能/fuzzの新計測とは数えない。

前段（84dd6ce、矢印の基本編集）:

名前付き矢印の基本編集を実装・検証（基点7a85665、履歴と全体は未完了）。最終全8gate23178は1660Rust/失敗0/ignore0、714file固定の元矢印12対58408・追加33対79819が全phase/全画面/cursor/独立保存/元file/端末復元で一致した。旧raw40対10955/mapped55対57068/境界12対2942/hint99対86696/UI104対92192/read60対+意味1071条件84018/paging・SIGINT62対+undolist42入力208画面15140/Normal1288・mapping591条件68934/IO4script21267も全て元handle terminal0。4方向を独立Keyとしてmapping/macroへ保ち、Insertのundo/dot/count/mark/既定BS拒否とコマンド行左右cursor、同一event内の生成Insertで消すfooter世代を実装。元12の入力/期待/assertを保ち新33とCI登録した。一方Cmdline Up/Down履歴は未実装で恒久1条件46113がfollowing.0差のterminal1、marker1と元checkbox[ ]を保持し次の優先項目とする。前段のW10 singletonは今回も再発しないが原因UNVERIFIED。最初の誤fixture・旧Insert mark回帰・footer差の2段階診断・Ctrl-H失敗を保存し、成功へ書き換えない。一般signal/幅/resize/長い出力、M3-M5/latest clean clone releaseも未完了、全goal active/PARTIAL。性能/fuzzの新計測とは数えない。

前段（7a85665、ui/typebuf先読み境界）:

物理Ctrl-Cのui/typebuf先読み境界を実装・検証（基点a5d3983、全体は未完了）。最終全8gate61458は1647Rust/失敗0/ignore0。固定709fileの境界12対78980・短40対40205・mapping55対77880と旧hint99対60678/UI104対74091/read60対+意味1071条件50170/paging・SIGINT62対+undolist42入力208画面10698/Normal1288・mapping591条件96247/IO4script18534は全て元handle terminal0。全107対の保存・元file・全画面/cursor・端末復元が一致した。UI rawと未decode typeaheadを分け、転送直後の割込走査、実消費/termcode幅、mapping/macro挿入後の容量を追跡し、生成入力がrunnableの間はUIを転送しない。元境界3を保ち長い行9を追加してCI登録、Ctrl-C優先項目を[x]へ更新する。内部interrupt_input・旧oracle・依存を保持。前段W10観測1失敗は今回も再発しないが原因UNVERIFIED、旧large6失敗の全raw JSON上書きと候補wrapper143も記録を残す。次は未通過の名前付き矢印12条件。その他signal/幅/resize/長い出力、M3-M5/latest clean clone releaseは未完了、全goal active/PARTIAL。性能/fuzzの新計測とは数えない。

前段（a5d3983、短packet/mapping例外）:

物理Ctrl-C優先の短いpacket/mapping例外部分を実装・検証（基点a133601、全体は未完了）。最終全8gate94491は1638Rust/失敗0/ignore0。固定706fileの短packet40対36125/mapping55対44106、旧hint・protocol・物理mapping99対53543/UI104対27839/read60対+意味1071条件58644/paging・SIGINT62対+undolist42入力208画面76929/Normal1288・mapping591条件77945/IO4script32916は元handle terminal0。全95の独立保存・元file・全24行/cursor・端末復元が一致した。rawの遅延decode、mapping時のIRQ例外、修飾5形式のfallback、Ctrl-C案内前後の継続/描画、mapped行変更時のecho破棄を実装。内部interrupt_input・旧oracle・依存を保持する。一方4095/4096byte境界ではRootの先頭x適用が残り、恒久boundary3入力の最初でterminal1。元のCtrl-C優先checkboxは[ ]を維持し、次はNative ui/typebuf二層の先読み/消費を合わせる。監査はVERIFIED_SHORT_RAW_INTERRUPTS_WITH_BOUNDARY_PENDING/errors=[]/実行中jobなし。前段W10観測1失敗は原因未確定のまま保存し、診断10と最終元44条件は成功しても修正済みと扱わない。名前付き矢印・その他signal/幅/resize/長い出力、M3-M5/latest clean clone releaseも未完了、全goal active/PARTIAL。性能/fuzzの新計測とは数えない。

前段（a133601、Normal終了案内/Insert ESC仮表示）:

通常Normal Ctrl-Cの終了案内とInsert単独ESCの仮表示を検証完了（基点e51b253）。最新全8gate10708は1626Rust/失敗0/ignore0。固定後の案内40対55605と明示Alt端末code付きproduction app loop12対98040、旧UI104対96039/read60対と意味1071条件27713/paging・SIGINT62対とundolist42入力208画面39922/Normal1288・mapping591条件4270/物理mapping47対67174は全て元handle terminal0。prefix取消echo、全bufferの変更判定、案内の保持/消去、25msの表示だけの仮解除とその後の全timeout、遅着codeでの復帰、記録中表示を合わせた。内部interrupt_input・旧oracle・依存を保持し、source/binary701fileを固定、最終監査PASSED_NORMAL_INTERRUPT_HINT_COMPONENT_GATES/errors=[]/pending=[]。次は同packet Ctrl-C以前の入力破棄を優先する。名前付き矢印のEngine接続は元12条件を未通過回帰として残す。その他signal・幅/resize/長い出力、M3-M5/latest clean clone releaseも未完了、全goal active/PARTIAL。性能/fuzzの新計測とは数えない。

前段（e51b253、More中のOS SIGINT）:

More待機中のOS SIGINTを検証完了（基点553d1b1、fixture修正4947ab8）。Root InputReaderがMore中だけhandlerを所有し、信号直後はMoreを保ち、次のraw packet/decoder候補/deadlineを破棄してESCを渡す。通常入力1byteと既存readonly/shell所有を保持する。新Root2と最終28対51049、旧198対（paging9638/UI70151/read67700）・意味1071条件67700・undolist42入力/208画面67192は全て元handle terminal0。最新全8gate82310は1618Rust/失敗0/ignore0。filenameの断続的Noneは診断でETXTBSYを捕捉し、並列forkの書込みFD継承を制御再現、3fixtureのwriterを別processへ分けた。全旧assert/入力/timeout/並列設定を保ち、25件×100回の92244もterminal0。最初のgate83122/診断61817/追加fixture誤り20778の失敗は保持。最終監査はPASSED_MORE_SIGINT_COMPONENT_GATES/errors=[]/pending=[]。次は別観測で発見した通常Normal Ctrl-Cのqa/qa!案内footerをNativeへ合わせる。その他signal文脈・幅/resize/長い出力/混在・M3-M5/latest clean clone releaseは未完了、全goal active/PARTIAL。性能/fuzzの新計測とは数えない。

前段（553d1b1、協調ページング）:

短いglobal read/printの協調ページングを検証完了（基点27a7bac）。file/printの出力種別を追跡し、物理ページ超過時に次のGlobalStepとEx continuationを保留する。q/Ctrl-Cは残りを取消し、SPACEは現在のページ位置から再開する。More取消はACK用の最小scroll復帰を使わず、対話用jump規則でcursor/EOFを表示する。新Ex2/16条件・View1、元24+後続delete4+undo6のMain/Native34対77515が成功。最新全8gate17688は1616Rust/失敗0/ignore0。旧UI104対27726・read系60対/意味1071条件89057・undolist42入力/208全画面21399も全て元handle terminal0。合計Main/Native198対と別undolist描画42入力が一致した。監査はPASSED_GLOBAL_READ_PAGING_COMPONENT_GATES/errors=[]/pending=[]、旧oracle/CI行順序・Core/View/Main本体/依存を保持。別観測でOS SIGINT時にRootがexit=-2となる未修正問題を発見し、明示[ ]へ追加した。Nativeは信号直後Moreを保ち次のq/SPACEで残りglobalを止めるため、次は通常signalの所有と入力時の中断消費を修正する。任意幅/resize/長い行/その他混在・M3-M5/latest clean clone releaseも未完了で全goal active/PARTIAL。性能/fuzzの新計測とは数えない。

前段（27a7bac、連続readの既定上書き）:

連続global file readの既定message上書きとnoroの正味件数ACKを検証完了（基点d852b08）。成功file報告を区別して連続分だけを上書きし、noroは変更前背景と最後のfilenameから正味件数付きACKを作る。新Ex1/18条件は本文・警告回数・一度のundoとreport境界を検証。最新全8gate32391は1613Rust/失敗0/ignore0、固定binaryの新Main/Native18対40921と旧UI102対・意味1071条件の77698は全て元handle terminal0。全24行/cursor・ACK/Ctrl-L/undo・元file/保存/端末復元が一致した。旧observerの任意ready以外のASTと旧CI行順序を保ち、新18対をCI登録した。監査はPASSED_REPEATED_READ_COMPONENT_GATES/errors=[]、source676/主要binary3の固定hash一致。More必須という最初の仮説と完了待機fixtureの誤りは下記へ保存した。一般のMore中断/混在/任意幅/resize・M3-M5/latest clean clone releaseは未完了、全goal active/PARTIAL。性能/fuzzの新計測とは数えない。

前段（d852b08、後続表示キャッシュ）:

後続操作の表示行対応と履歴footerを検証完了（基点46d205c）。Nativeの行番号/行高/有効性、変更下端のanchor、近似bottomと再帰scroll、2回prepareの冪等性をViewへ実装した。セルとgeometryの世代を分け、Ctrl-Lは確定位置を保ちResizeは位置も破棄する。通常履歴は本文の論理描画を保って行対応をfooter判定だけに使い、行末挿入の仮想cursorで本文を押し下げない。新View8を既存4へ追加した最新全8gate35259は1612Rust/失敗0/ignore0でterminal0。固定source694/binary40の最終25対56484・元strict1552958・通常undo2の90632は全て元handle terminal0、全phase/全24行/cursor/保存/元file/端末復元が一致した。元8・元15・各拡張時の入力/assert/timeoutを保持しCIに新2scriptを追加した。後続操作項目だけ[x]へ更新した。既存描画5群42947（history44/read-filter24/filter80/Normal72/Ex行48）も全て元handle terminal0。最終監査はPASSED_READ_SCREEN_CACHE_FOLLOWUP_COMPONENT_GATES/errors=[]/pending=[]。Core/Main/依存/人待ち/既知差異は保持。長い出力/ページング/任意width/resize/他の混在、M3-M5/latest clean clone releaseは未完了で全goal active/PARTIAL。性能/fuzzの新計測とは数えない。

前段（46d205c、ACK接続）:

ACK後のNative部分再描画をEngine/Viewへ接続（基点64248b2）。historyの元画面・変更範囲・出力scroll・近似下端位置をViewに保持し、通常移動/変更行だけを更新、Ctrl-L/resize/表示位置変更で破棄する。Core本文/保存/undoは保持。Buffer::from_snapshotのversion初期化による誤破棄を実versionの別保持で修正した。新View4込み最終全8gate72768は1604Rust/失敗0/ignore0でterminal0。元15全phaseはcandidate8262と共通observer化後1244でterminal0、同じ入力/assert本体のAST保持を確認しCIへ登録した。source692/binary40をfreezeし、最終strict1538684、既存描画5群96214（24/36/44/80/180対）・Normal1288/mapping591の59528を全て元handle terminal0で完走した。read/filter102/global969も一致したが、その後のランナーのfile名誤りで31080はterminal1として保持する。監査はVERIFIED_ACK_SCREEN_CACHE_WITH_FOLLOWUP_RESIDUALS/errors=[]/pending=[]。追加8対はACK/本文セル/cursorが一致するが短い3/6行のundo後Gのfooter3差を新常設scriptへ保持（49376 terminal1、CI未登録）。この残件を新[ ]として分け、元15条件を通したACK項目のみ[x]にした。Native2対のj/k/l/h/G/ggでも同じfooter保持を観測した。全goal active/PARTIAL、M3-M5/latest clean clone releaseと長い出力/混在/resize全組合せは未完了。性能/fuzzの新計測とは数えない。

前段（64248b2、Core通知）:

ACK後の表示キャッシュ用の変更通知を追加（基点3d472f8、表示状態の接続は未完了）。CoreのLineChangesは現在座標の変更範囲と行編集entryの行数差を固定サイズで蓄積し、take_line_changesで消費する。新Core3で行挿入後の文字編集の合成/no-op/削除時の座標移動/undoを検証した。本文・Snapshot・既存changed_from・undo処理は保ち、View/Engineにはまだ接続していない。全8gate初回37802は既存filename_paths quoted expansionのNoneでterminal1、単独90202とtrace付き全25は成功したが原因は未確定として保存。全8gate再check4272は1600Rust/失敗0/ignore0でterminal0。新binaryの厳密15対77966も同じACK4差だけでterminal1となり、表示を直したとはしない。source689/binary40の監査はVERIFIED_LINE_CHANGE_API_WITH_SCREEN_CACHE_PENDING/errors=[]、既存496testfileとEngine/View/Main・依存/CI/人待ち/既知差異/チェックリストを保持した。Native8条件2199と後続キー94484、30行の小刻みscroll29891を保存し、Core通知だけでなくw_lines/近似botlineを含む表示位置の有効範囲とセル再利用を合わせて扱う方針をdocs/native-screen-cache-plan.mdへ記録した。次はEngine/Viewの復元状態を接続し、元15条件/全phaseと追加条件を通してCI登録する。全goal active/PARTIAL、M3-M5/latest clean clone releaseは未完了。性能/fuzzの新計測とは数えない。

前段（3d472f8、readonly global readの正味件数）:

readonly global file readの件数報告を修正（基点08da5cc、ACK表示は未完了）。通常のfilename報告付きreadの成功をGlobalFrameへbuffer付きで記録し、global終端で正味行数とreportから報告を選ぶ。診断付きも同じ閾値/単複数形を使う。新Ex1は通常/診断付き×閾値6値×挿入1〜4行×後続delete有無の96条件で成功。全8gate37043は1597Rust/失敗0/ignore0、元15対29707・正味15対51888・旧意味回帰4本74741・旧描画3本24266は全て元handle terminal0。元15のduring/postは全て一致し、正味15は全phaseが一致。元の全15条件/全phaseをassertするscripts/pty-global-read-report.pyを追加し、93701は予測どおり1行read/報告省略のACK後4条件でterminal1。Native送信列の欠落は独立ANSI再生23本文行とCtrl-L復元67911で確認し、Core本文/保存は変えない。監査はVERIFIED_GLOBAL_READ_LINE_REPORT_WITH_ACK_RESIDUAL/errors=[]/running=[]、residual_ack=4。source688/binary40、旧494testfile、Core/View/Main、依存/既存CI/人待ち/既知差異/既存checklistを保持した。新scriptのCI登録と4条件の表示状態を含む未完了項目を[ ]で1件追加。global read全体・混在コマンド/途中中断・readonlyでないread・長い出力/resize・その他report/診断・ファイルMVP/M3-M5/latest clean clone releaseは未完了。全goal active/PARTIAL、性能/fuzzの新計測とは数えない。

前段（08da5cc、通常readonly置換の可変report）:

通常readonly置換の可変reportを検証完了（基点cf11c7c）。閾値だけでなく手入力/生成入力・変更行数で判定し、単複数形、globalの報告省略時ACKと外側command、SIGINT時の本文未適用先頭行の件数を修正した。元Main180対/83差を保存し、同じ180対は通常/INT/QUITのduring/post/ACK全rows/cursor・保存/元file/端末復元が一致した。新Rust2は通常72+中断72の144条件で成功。source686/binary40固定の最新全8gate51466は1596Rust/失敗0/ignore0、新180の62002、意味回帰8本17990、描画回帰6本49803は全て元handle terminal0。旧readonly60/置換963/確認480/global969/Normal1288/mapping591/silent14、旧置換30/filter80/read-filter24/history44等を再確認した。最終監査はPASSED_READONLY_SUBSTITUTE_REPORT_COMPONENT_GATES/errors=[]/pending=[]。既存492testfile・Core/View/Main全source・option inline・依存/人待ち/既知差異/CI元行順序/既存checklist項目を保持し、確認済みの通常readonly置換項目だけを1件追加した。確認付き/改行置換/join/print/bar等の可変report・readonlyでない置換・global read/shell read・長い出力/resize・その他診断/ファイルMVP/M3-M5/latest clean clone releaseは未完了。global readの独立15対には10画面差があり、次の残件として保持した。全goal active/PARTIAL。性能/fuzzの新計測とは数えない。

前段（cf11c7c、短い置換filterの可変report）:

短い置換filterの可変reportを検証完了（基点da87433）。global整数option/既定2/負値fallback1を登録し、成功報告は完了時の設定値と元範囲件数で判定する。Native設定35条件、新Engine1（48組）/Ex1/View1が成功。設定未登録・固定>2・描画の独立した有効redを保存した。縮小40対に出た14footer差はNativeのmsg_scroll=1/keep_msg=NULLをgdbで立証し、Engineのmessageを保ってRendererの行数変更時に一時footerを消す最小修正で解消。元40を先頭に保った恒久80Main/Native対の全frame/cursor/ACK/保存/元file/警告/端末復元が一致した。監査対象source681/主要binary3を固定し、最新全8gate51190は1594Rust/失敗0/ignore0、Native80の74392・旧変換36の71385・描画4本43341・正式回帰10本21053は全て元handle terminal0。最終監査はPASSED_SHORT_FILTER_REPORT_COMPONENT_GATES/errors=[]/pending=[]で、旧489testfile・既存inline tests・CI元行順序・依存/人待ち/既知差異/既存checklist項目を保持した。チェックリストには確認済みの短い置換filter項目だけを1件追加した。折返し/長い出力/resize・global集計/shell read/置換等の他のreport参照・その他の診断・ファイルMVP/M3-M5/latest clean clone releaseは未完了で、全goal active/PARTIAL。性能/fuzzの新計測とは数えない。

前段（da87433、変換検査中の割込）:

filter入力のCPU変換検査中の実Ctrl-C受付を検証完了（基点2ca0c06）。Latin1/Unicode/named/Japaneseの検査chunk完了後、Nativeと同じphysical EOL満杯位置でだけ制御を確認する。中断なら入力create/write/fsync/closeへ進まず、既存のneutral interrupt/NoEOL保持/一度のACKへ返す。元pass/rest/shift state、同chunk errorと後方errorの順序、通常file/public API/pipeを保つ。最初のNative4対の大入力2差（Native write0対Root7×8192）と新Root2の有効redを保存し、新Root4と恒久36Main/Nativeで実I/O/画面/保存/資源/端末復元を確認した。Go/末尾の変換不能文字/global/EOF成功の追加比較から見つかった背景の差は、準備中のviewport保持と有効画面用prepareで修正。元24を保ったNative150条件、新View3と旧headless API/testを通した。仮のCore背景snapshotは不要と立証して除き、Core/worker/inputの既存状態は全byte不変。最新全8gate6337は1591Rust/失敗0/ignore0。source742/binary359固定の正式recheck-native10902/errors-ui11628/encoding92794/view56499も元handle terminal0、予定63本を全て完走。14168の最終監査はPASSED_FILTER_CONVERSION_INTERRUPT_COMPONENT_GATES/errors=[]/pending=[]、旧220Rust testfile/264Python・Root inline・元CI行順序・依存/チェックリスト/人待ち/意図的差異と元red入力を保持した。ローカルcommitへ進む。その他の診断/長い出力・可変report/resize・ファイルMVP/M3-M5/latest clean clone releaseは未完了で全goal active/PARTIAL。性能/fuzzの新計測とは数えない。

前段（2ca0c06、準備worker/write中の割込）:

filter入力準備workerとwrite中の実Ctrl-C受付を検証完了（基点26bbb9c）。workerだけがNativeのwrite checkpointでraw fdを読み、Mainは完了/resize等を受ける。ownedなPreparedFilterと通常byteをprivate courierへ返し、中立Eventの前にMainでjoin/pool登録する。stale/後続queue/Drop cancel-joinを新Root5、owned移送/controlled resourceを各1、Coreの通常/NoEOL/global3とView1で確認した。本treeの全8gate64535は1584Rust/失敗0/ignore0。元4対を先頭に拡張した恒久28Main/Nativeは準備中/中断後/ACKの全frame/cursor・子/W10・source/saved・marker・ISIG/端末復元・資源cleanupが一致し、有効red28も保存した。source735/binary353固定の正式native20123/encoding19056/errors-ui94375は全て元handle terminal0、47本を元順序で完走。57168の最終監査はPASSED_FILTER_PREPARATION_WORKER_COMPONENT_GATES/errors=[]/pending=[]、旧218Rust testfile/旧263Python・Root inline tests・元CI行/順序・Cargo/lock/チェックリスト/人待ち/意図的差異を保持した。ローカルcommitへ進む。CPU変換checking-pass途中受付、他の診断/長い報告/可変report/resize・ファイルMVP/M3-M5/latest clean clone releaseは未完了で、全goal active/PARTIAL。性能/fuzzの新計測とは数えない。

前段（26bbb9c、input chunk/checkpoint）:

Native filter入力のchunk/checkpointを検証完了（基点d76966e）。変換前8192byteと、行末で満ちたflushだけのcheck、BOM別write、変換後のwrite長をRootが所有する。Latin1/Unicode/namedの変換pass/rest/shift stateを保持し、JapaneseのUTF8未完suffixは次chunkへ渡す。同期prepare/snapshot経路へ接続し、callback付きwriterの新Root3testを通した。72Nativeのinput bytes/write境界/保存が一致し、比較から見つかった長DOS行のUTF8最初64KiB形式判定も新Rust1とNative88条件で一致した。144 prepared/snapshot21907と全8gate84045は元handle terminal0、1573Rust/失敗0/ignore0。source731/binary281固定の正式encoding4877/decoding83030/errors-ui73079も全て元handle terminal0。47426の最終監査はPASSED_FILTER_INPUT_CHUNK_COMPONENT_GATES/errors=[]/pending=[]、旧217Rust/旧261Python全byteとRoot既存inline tests・Root app/全rv-* source・元CI全行/順序・依存/人待ち/既知差異を保持した。ローカルcommitへ進む。新fixtureの未対応setlocal・直接driverの保存eol/Native候補/encoding canonical差を混ぜた最初の観測は分けて保存した。worker/実Ctrl-Cの途中受付・CPU変換checking pass途中受付・中立なinterrupt完了/表示はまだ未実装で、大入力2対の不一致を残す。その他の診断・codec/長い報告/可変report/resize、ファイルMVP/M3-M5/latest clean clone releaseは未完了、全goal active/PARTIAL。性能/fuzzの新計測とは数えない。

前段（d76966e、短入力の先読み割込/報告）:

短入力filterの先読みCtrl-C・W10完了・通常成功報告/入力済みechoを検証完了（基点0ee9ec7）。Rootは物理Ctrl-CとmodifyOtherKeys4形式をW10の中断へ渡し、filter子終了後にも先読み割込を通常キーへ再生しない。Engineは元範囲が2行を超える通常成功の件数を報告し、少数行なら既存表示済みechoを保って本文cursorを維持する。新Root2/Engine2の有効redを保存し、最新全8gate88154は1569Rust/失敗0/ignore0。最初のsource725/binary276固定3群warnings56976/shell80789/state43984は全て元handle terminal0、global969含む旧corpusを保持した。少数行echo修正後は再固定し、最終18Main30046/filter40544/native56448は全て元handle terminal0。35218の最終監査もPASSED_PENDING_FILTER_INTERRUPT_COMPONENT_GATES/errors=[]/pending=[]、旧216Rust testfile/旧260Python全byteと元CI行/順序・依存/人待ち/意図的差異を保持した。ローカルcommitへ進む。大入力の途中停止/workerは未実装で、元4観測の短入力2対は一致、大入力2対は未一致を/tmpへ保持する。単一行8191/16383だけ中断し8192/140000はchildを起動するNative境界4も確認した。その他の診断・codec/長い報告/可変report/resize、ファイルMVP/M3-M5/latest clean clone releaseは未完了、全goal active/PARTIAL。性能/fuzzの新計測とは数えない。

前段（0ee9ec7、input完了/診断）:

input write/fsync/close完了と診断を検証完了（基点d91edf6）。Rootはwrite失敗後もsync/closeを完了し、close E512 > sync E667 > write E514の順で4行診断/E482を返す。Input FDを一度だけ明示closeし、準備失敗では子/W10/undoへ進まない。失敗後の改行なしread印も中立なinput_attemptedに従って消費/保持する。新Ex1の有効redと48条件の実I/O red、元Main8・NoEOL保存4の差を保存し、恒久64全状態/4履歴値/元file/子非起動/私有dir削除/I/O順序・44Main全frame/cursor/ACK/保存/termios・NoEOL保存4とcreate/tempdir対照4が一致した。最新全8gate62901は1565Rust/失敗0/ignore0。source722/binary274固定の最終errors90364/io-ready60286/readonly-ready46571は全て元handle terminal0、shell IO/redirection/binary192・codec960/境界864/marker/64状態/64Main・旧readonly102/24・silent14/21・E21220/8・E48314/8を再検証した。最終監査97812はPASSED_FILTER_INPUT_COMPLETION_COMPONENT_GATES/errors=[]/pending=[]、旧215Rust/旧258Python全byte・inline resource assert・Root app/shell所有者・元CI行/順序・Cargo/lock/人待ち/既知差異を保持。次は実際の長いI/O中の取消と準備workerの所有。その他の符号化失敗/診断/長い表示/codec/resize、ファイルMVP/M3-M5/latest clean clone releaseは未完了、全goal active/PARTIAL。性能/fuzzの新計測とは数えない。

前段（d91edf6、input準備）:

filter input準備→W10境界を検証完了（基点3234b99）。全temporary Read/Replace/WriteのPrepareとRootのdir確保→入力符号化/作成、段階情報input_attemptedに従うmark/undoを実装。資源を一度だけ消費し、重複/順序逆/stale/Ctrl-Cを処理する。E212/E482・E483の表示とglobalの一度のACK、<silent> mappingのW10を修正した。最新全8gate98098は1564Rust/失敗0/ignore0、source718/binary273固定の最終warning81667/io94658/editing91331は全て元handle terminal0。新E48314全状態/8Main・input作成20/8・silent14/21と、既存102/24/診断36/基本13・shell/codec/pipe・read ++edit1280/388/失敗32/PTY24・global969/undo809/Normal1288/mapping591/input/silentを再検証した。最終監査8660はPASSED_FILTER_PREPARATION_COMPONENT_GATES/errors=[]/pending=[]、旧209Rust/旧252Python/Root旧assert/元CI全行/依存/人待ち/意図的差異保持。旧12testfileの20siteは準備完了helperの追加だけで、readonly2siteとsilent2siteのNativeに従う完了手順も照合した。依存graphは循環/ライブラリtokio/Engineの逆依存なし。次はinput write/fsync/closeの完了とE514/E667の4行診断/ACK。ENOSPC12状態は一致するがMain8は全差、fsync/書込FD closeは各4状態で子起動の差を/tmpへ保持した。実I/O長時間取消・他符号化失敗/診断/codec/resize、ファイルMVP/M3-M5/latest clean clone releaseは未完了、全goal active/PARTIAL。性能/fuzzの新計測とは数えない。

前段（3234b99、診断read表示）:

filename診断付きreadonly readのE53/E54表示・追加待機を検証完了（基点6cba9f1）。元messageを保持してcapture/noncapture・通常/very-magicのNative情報を所有し、診断/W10/filename報告とACK、globalの行数増減/Interrupted・一度のACK、stale buffer解除を実装した。先行View2/stale1/Ex2/global6の失敗を保持し、新6Rust・元12/30を先頭にした36Main/Native対が全phase/保存/ISIG/端末復元で一致。最新全gate1351は1546Rust/失敗0/ignore0、fmt/clippyと全8build gateでterminal0。source704/binary266固定の正式UI9503/native58802/filename37233/regex70625は全て元handle terminal0。既存102/enew36/read87/global969、旧read24/基本13/置換30/履歴44/filename実端末、文字列/原byte置換・診断/bar/入力/shell/NativeUTF8 filename、regex syntax/controls/composing/nonlinear33391/NativeUTF8/overlongを保持して再検証した。最終監査21737はPASSED_READ_DIAGNOSTIC_REPORT_COMPONENT_GATES/errors=[]/pending=[]、/tmp/rust-vim-read-report-audit.json。旧206Rust testfile/旧Python251本は全byte不変、Rootは追加待機8行だけ、元CI行/順序・依存・人待ち/意図的差異も保持。次はfilter input準備失敗のW10順序。Native2のE482/0警告/seq0と、実際のRoot input作成へEACCESを注入した2の1警告/seq1の差を/tmpへ保持済み。TMPDIRを使った最初のRoot fixtureは不適切と判明し、成功/失敗証拠には混ぜない。その他の診断・長い表示/codec報告/resize・M3-M5/latest clean clone releaseは未完了で全goal active/PARTIAL。性能/fuzzの新計測とは数えない。

前段（6cba9f1、read/filter基本境界）:

read/filterのW10基本保存境界と匿名read準備のenewを検証完了（基点a563f4d）。通常fileは中断停止、準備済みshellは中断後も適用し0行undoを一度だけ予約する。options/後続/filename診断と非同期path解決前のcolonを保持し、明示/暗黙名のalternateをNativeへ合わせた。先行16/82/Main24/enew24/追加20の失敗を保持し、元入力を削らず新102全状態/4履歴値/警告回数/元file・24Main全phase/保存/ISIG/端末復元・匿名36・旧read87が一致。最新全gate12399は1540Rust/失敗0/ignore0、fmt/clippyと全8build gateでterminal0。変更前source700/binary262固定の正式8群は全てterminal0、追加診断修正後の差は6fileに限定して再固定し36720/14564で関係する差分を再検証した。前8群と修正後gate/差分を別phaseに記録し、前8群が最新binaryで実行されたとは主張しない。最終監査11931はPASSED_READ_FILTER_READONLY_COMPONENT_GATES/errors=[]/pending=[]、/tmp/rust-vim-read-filter-audit.json。旧204Rust testfileは警告完了protocol追加だけ、旧Python248本・Root・元CI行/順序・依存・人待ち/意図的差異を保持。次はfile名診断付きreadのMain表示/ACK（独立12の6失敗を/tmpへ保持）。SIGQUITのNative待機条件、tempfile準備失敗順序・長い出力/codec報告・M3-M5/latest clean clone releaseは未完了で全goal active/PARTIAL。性能/fuzzの新計測とは数えない。

前段（a563f4d）:

Ex行d/m/tのW10基本保存境界を検証完了した（基点7b85224）。解決済み範囲/register/print flags/後続を保留し、SIGINT時のdelete停止・copy完了・move複写後停止、barのcolon保持を接続した。未報告本文/空headerの保存前後undo/redoとmodified metadata、未描画背景・Ctrl-L・p/l/#のACKをNativeの先行失敗から修正。148全状態/警告回数/4履歴値/元file・48Main/Native全phase/cursor/保存/ISIG時間/端末復元が一致した。最新全gate61593は1528 Rust/失敗0/ignore0・fmt/clippy・全targets/拡張有効無効/releaseでterminal0。source695/binary262を固定した正式7群native95930/pty64089/input76233/history57625/editing3805/readonly76693/case-raw87658は全て元handleでterminal0。最終監査42084はPASSED_EX_LINE_READONLY_COMPONENT_GATES/errors=[]/pending=[]、旧201Rust testfile・元CI全行/順序・既存Python全246本（共有observerへの既定値付き追加だけを除く）・Root source・依存・人待ち/意図的差異を保持した。監査ファイルは/tmp/rust-vim-ex-lines-audit.json。次はread/filterのW10境界（独立Native16成功・同条件baseline16全差を/tmpへ保存済み）。W10全体/長い出力・scroll・表示option全組合せ/file MVP/M3-M5/latest clone releaseは未完了で全goal active/PARTIAL。今回性能/fuzzの新計測とは数えない。

前段（7b85224）:

Normal編集のW10保存境界を検証完了した（実装commit e49cd1979cb8c03964092069735fde037adb0adc、基点154b23a）。範囲/行d・c、s/C/S、r、文字/行Putの保存前待機と中断後のdot、J/gJ・gu/gU/g~/~、Rootのraw typeahead保持、Insert/W10 footerを実装した。先行40/136/184・J80/84・case96・Main60/72の失敗を保持し、元corpusを削らず正式184全状態/警告回数/4履歴値/元file、J84/case108、72Main/Native全phase/保存/ISIG/端末復元が一致。最新全gate80494は1519 Rust/失敗0/ignore0・fmt/clippy・全targets/拡張有効無効/releaseでterminal0。source690/binary262を固定した正式7群native75781/pty47628/input26355/history3247/editing65493/readonly47813/case-raw6794は全て元handleでterminal0。最終監査53781はPASSED_NORMAL_READONLY_EDITS_COMPONENT_GATES/errors=[]/pending=[]、旧197testfile・旧Root assert・元CI全行/順序・既存全Python corpus・依存・人待ち/意図的差異を保持。次はEx行d/m/tのW10境界（独立Native16と同条件baseline16の12差を/tmpへ保持）。特殊「.」Put・ブロック全条件、他W10/read/filter・長い出力/resize、ファイルMVP/M3-M5/latest clone releaseは未完了で全goal active/PARTIAL。今回性能/fuzzの新計測とは数えない。

前段（154b23a）:

履歴情報footer/Ex ACKの80×24基本表示と:undo番号を検証完了した（基点1bee474）。Nativeのentry件数/header/日時とEx/Normal別の連続報告、W10後の背景/ACK/globalを実装した。先行Main44のACK後2差・番号248のcolon8差を保持して修正し、元入力を削らず正式44実端末対/248全状態が一致した。全gate67039は1486 Rust/失敗0/ignore0・fmt/clippy・全targets/拡張有効無効/release成功。source680/binary262を固定した正式6群UI22089/history97341/input70325/editing60009/readonly64101/input-state91534は全て元handleでterminal0、旧履歴490/410/191・undo809/Normal1288/mapping591・global969/置換963/確認480・readonly60/132/206/140/176/60・履歴54保存/置換30PTY/日時33と入力/silentを検証した。/tmp/rust-vim-history-report-audit.jsonはPASSED_HISTORY_REPORT_COMPONENT_GATES/errors=[]/pending=[]、旧193testfileはNative画面に基づくACK期待値1箇所の訂正と追加以外を保持し、元CI全列/依存/人待ち/意図的差異も保持。次はNormal編集のW10保存境界で、Native20操作×通常/実SIGINTの40観測を/tmpへ用意した。readonly長出力/折返し/resize、他W10・M3-M5/latest clone releaseは未完了、全goal active/PARTIAL。今回性能/fuzzの新計測とは数えない。

前段（1bee474）:

時間指定のEx earlier/laterのW10状態適用を検証完了した（基点9b45837）。Coreの探索失敗と原点/現在headerへの一致を分け、解決したtargetだけ既存History intentへ保留する。先行Ex新2testの失敗とNative176の91差を保持し、待機後clockのfixture不足1差はNativeの前/後header timestampをDriverへ注入して修正した。元176入力と全5counterのassertは保持した。新Core2/Ex2込み1468 Rust/失敗0/ignore0・fmt/clippy・全targets/allfeatures/no-default/release成功。source673/binary262を固定した最終Native99329（176）/legacy13032（元410）/observer58448（観測14対・元置換60）/Main6232（4実SIGINT対）は全て元handleでterminal0。監査/tmp/rust-vim-w10-time-history-audit.jsonはPASSED_W10_TIME_HISTORY_STATE_COMPONENT_GATES/errors=[]/pending=[]で、元193Rust testfile・既存差分corpus/CI順序・依存/人待ち/意図的差異を保持した。次はNormal/Ex undo/historyのNative情報footerとEx ACK描画。その他W10・M3-M5/latest clone releaseは未完了で、全goalはactive/PARTIAL。今回性能/fuzzの新計測とは数えない。

前段（9b45837）:

保存回数指定のEx earlier/laterのW10状態適用を検証完了した（基点9338557）。先行Native56の48差と新Ex2testの実失敗を保持し、Coreの探索失敗と現在headerの完全一致を区別して、解決できたtargetだけ既存History intentへ保留する。新Core2/Ex2込み1464 Rust/失敗0/ignore0・fmt/clippy・全targets/allfeatures/no-default/release成功。source671/binary262を固定した最終Native79439（新140）/legacy74324（元490）/PTY82907（4実Main/Native SIGINT対）は全て元handleでterminal0。140全状態/警告回数/4counter/元file、490全状態、4実保存/ACK後cursor/端末復元が成功した。監査/tmp/rust-vim-w10-file-history-audit.jsonはPASSED_W10_FILE_HISTORY_STATE_COMPONENT_GATES/errors=[]/pending=[]、元193Rust testfile・先頭56入力・元CI列・依存/人待ち/意図的差異を保持した。次は時間指定W10と履歴情報footer/ACK描画。Nativeの警告前時刻を<F12>/<Cmd>から取得するtmp試作は14対で編集状態とcolonを変えないことを確認したが、まだ共有observer/Engineへは接続していない。他W10・M3-M5/latest clone releaseは未完了で、全goalはactive/PARTIAL。今回性能/fuzzの新計測とは数えない。

前段（9338557）:

g-/g+とEx undo/数値履歴のW10状態適用を検証完了した（基点9b600f4）。Native同様、移動先を警告前に解決し、SIGINT時は最初のundoだけを適用してredoは行わない。再読込での欠番/redo予約とbar/globalの継続cancel、bar中断時のcolon保持も接続した。新9test込み1460 Rust/失敗0/ignore0・fmt/clippy・全targets/allfeatures/no-default/release成功。source670/binary262を固定した最終direct23441/history46449/PTY74634/input71101と短いnested91791は全て元handleでterminal0。Normal132/Ex206/旧undo60/置換60、4Main実SIGINT対・元13基本対・54履歴実保存、元undo809/数値保存490/時刻410/undolist191・Normal1288/mapping591/interrupt/silent/待機29関数が成功した。監査/tmp/rust-vim-w10-history-audit.jsonはPASSED_W10_SEQUENCE_HISTORY_STATE_COMPONENT_GATES/errors=[]/pending=[]。元191Rust testfile・元CI列・依存・意図的差異/人待ちを保持した。次は保存単位のW10境界（先行実CTTY56で48差を保持）、続いて時間指定と履歴情報footer/ACK描画。他W10・M3-M5/latest clone releaseは未完了で、全goalはactive/PARTIAL。今回性能/fuzzの新計測とは数えない。

前段（9b600f4）:

保存済みNormal u/Ctrl-RのW10中断後の状態適用を検証完了した（基点6c95e8e）。Native同様、Ctrl-Cでも指定回数を実行してから入力の残りを捨てる。新2Engineの先行2失敗/Native60の15差を保持し、修正後の同60が全state/register/mark/cursor/modified/undo counters/実保存byteで一致した。最新全gate8830は1451 Rust/失敗0/ignore0・fmt/clippy・全targets/allfeatures/no-default/release成功。source666/binary262を固定したformal direct16489/history76981/PTY11602は全て元handleでterminal0。新60/旧置換60/元13Main対/2実SIGINT Main状態対、既存undo809・数値/保存490・時刻410・undolist191・履歴54保存/割込/silent等が成功。監査/tmp/rust-vim-w10-normal-undo-audit.jsonはPASSED_W10_NORMAL_UNDO_STATE_COMPONENT_GATES/errors=[]/pending=[]であり、footer2差を別欄へ明記した。Nativeの履歴情報footerとRootのW10には未修正の差がある。次はg-/g+とEx undo/historyの保存済み中断規則、履歴情報表示を失敗goldenから接続する。W10全体/file MVP/M3-M5/latest clone releaseの全goalはactive/PARTIAL、性能/fuzzの新計測とは数えない。

前段（05cde39）:

W10のEx置換の保存前停止を検証完了した（基点c5bebe4）。通常/複数行/結合/確認付き、bar/global/mappingの再開と中断、ExのInterrupted/既定件数報告のACKを接続した。Nativeの反例に基づきNormal xの警告前register/mark、Insert中断の位置/空行、Main起動cursorも訂正した。最新全gate92624は1449 Rust/失敗0/ignore0・fmt/clippy・全targets/allfeatures/no-default/release成功。source663/binary262を固定し、新60全状態/30Main-PTY対、元13対/4typeahead/readonly109読込・52保存・8Main-PTY、旧置換963/確認480/global969/Normal1288/mapping591/確認145実保存/拡張UTF8置換2890/原byte3920の全formal群が元handleでterminal0。監査/tmp/rust-vim-w10-substitute-audit.jsonはPASSED_W10_SUBSTITUTE_COMPONENT_GATES/errors=[]/pending=[]。初版driverの開始位置によるmapping14/global12の失敗資料は保持し、Native-cと起動後打鍵の条件差を明示して旧corpusを変更せず解消した。W10全境界・file MVP/M3全体・M4/M5/最新clone releaseは未達、全goal active/PARTIAL。次は保存済みNormal u/g-とEx undo/historyのSIGINT適用順序を、記録済みの2実差/34Native観測から直す。今回性能/fuzzを新計測したとは扱わない。

Normalの基本経路（x、Insert開始、u/Ctrl-R/g-）にW10の編集前停止を実装した（基点d6c27c1）。要求ID付きの再開/中断、入力源/silentの保持、bufferごとの警告済み状態、local ro/再読込でのreset、Mainの1002ms待機とSIGINT/SIGQUIT・端末復元、警告表示と本文cursorの保持を接続した。最終main gate17083は新14Engine+1View込み1426 Rust/ignore0・fmt/clippy・全targets/allfeatures/no-default/release成功。13Main/Native PTY対・6画面対・4typeahead観測、既存readonly109読込/52保存/8MainPTY、normal1288/mapping591・割込/silentの元corpusが元handleでterminal0。監査/tmp/rust-vim-w10-main-audit.jsonはPASSED_W10_NORMAL_BASIC_COMPONENT_GATES。旧187testfileの入力/assertと元CI列を保持した。初回の既存quoted expansion 1失敗は原因未確定のまま記録し、後続全workspace成功と分ける。W10の他のNormal/Ex/read/filter等、file MVP/M3、M4/M5/latest clone全CI・リリースは未完了、全goal active/PARTIAL。今回性能/fuzzを新たに計測したとは扱わない。

readonlyの権限状態と物理save guardを実装した（基点574192d）。Loaded.readonlyを既存の読込結果へ所有し、EngineのBuffer-scoped readonly/roとE45・copy・強制開始時の解除へ接続した。Rootはloadとsave/startでmode+accessを照合し、set noroでも実権限を迂回しない。最新source603/39binaryを固定し、109読込・元48+4保存・8MainPTY、新10単体込み1411 Rust/ignore0・fmt/clippy・全build・関連save/error回帰・100x10性能/Criterion10が成功。初版の広いI/O/codec回帰は完走資料を保持し、最終access guard修正後の全CI実行とは区別する。Core/Regex25は新ASan1801秒/8,281,203回/artifact0/source/lock不変、Ex3は同hashの1801秒/26,750,653回を再照合した。I/O runtime fuzzではない。性能は100MB max340.095006ms、input p99最悪1.174656ms、startup max3.097705ms。監査PASSED_READONLY_ACCESS_STATE_COMPONENT_GATES/errors=[]/pending=[]。W10/1002ms/SIGINTとfile MVP/M3全体、M4/M5/latest clone全CI・リリースは未完了、全goal active/PARTIAL。

M3 undoコマンドの再検証を完了した（基点34985b4、実行コード未変更）。数値/保存単位490・時刻410・undolist191の全状態/元file、3timezone/DST/境界の時刻書式33、54Main保存/端末復元・42入力208全画面が成功。workspace23389はfmt/clippy/1401 Rust・ignore0成功。全正式群を元handleでterminal0まで追跡し、source597/39binaryの固定hashを確認した。監査/tmp/rust-vim-m3-undo-audit.pyはPASSED_M3_UNDO_COMMAND_GATES/errors=[]/pending=[]。undo Ex項目を完了へ更新した。file MVPのreadonly実端末4観測ではW10表示と150ms後のISIGだけに差があり、入力iX/保存byte/元file/端末復元は一致した。こちらをundo成功へ混ぜず、file MVP/M3全体と全goalはactive/PARTIALのまま。

PTY終了待ち競合を修正した（基点eb0c742）。23待機関数/21scriptを変更し、26実関数/182条件の決定的退行検証が成功。fmt/clippy/1401 Rust・ignore0と変更21scriptの全元PTY corpus（4群88640/28262/28834/84167）が成功。全群を元handleでterminal0まで追跡し、source597と既存39binary hashは固定後不変。待機関数以外のAST、元入力/期待/保存/termios検査と10秒期限、既存CI順序、依存/既知差異/人待ち5件を保持した。監査/tmp/rust-vim-pty-wait-audit.pyはPASSED_PTY_WAIT_RACE_GATES/errors=[]/pending=[]。元の実PTY一過性失敗の原因確定とは分け、正常終了競合の決定的再現だけを修正対象とする。runtime source/binaryはeb0c742と同じで、性能/fuzzを再計測したとは数えない。全goalはactive/PARTIAL、M3-M5/latest clone全CIは未達。

利用不能codec fallbackと任意名所有を実装した（基点f88be385）。Arc所有・Native canonical60/alias61・Root iconv/Unicode builtin・ucs-bom・missing名・通常E213/強制raw・shell/pipeを接続した。正式source596/binary39を固定し、元400を保持した全単位723712・設定28032・名前757・missing48・保存1008・shell1520・128全状態・112MainPTYと既存I/O/codec/bad/++edit/binary/DOS/shell/alias/Japanese/Latin1/意図的保護の回帰が成功。1401 Rust/ignore0・fmt/clippy・全buildも成功。Core25のBOM-only修正後ASan1801秒/8,157,218回、Ex3の同hash1801秒/26,750,653回はartifact0/source/lock不変。I/O runtime fuzzではない。性能100x10/Criterion10は100MB max435.623398ms、input p99最悪1.294201ms、startup max4.056748ms。監査PASSED_UNAVAILABLE_ENCODING_COMPONENT_GATES/errors=[]/pending=[]。全goal active/PARTIAL、file MVP/M3全体・M4/M5/latest clone全CI・リリースは未達。

前段階（f88be385）:

Named SJIS/MS932/windows-31jを実装した（基点d147cfb）。SJISのJIS Roman/JIS0208とCP932系vendor拡張を区別し、MS932/Windows31jはEncodingPrefixを所有して8bit-/2byte-名を保持する。Source579/binary39を固定し、正式197376復号/8640 option/81952符号化/2160保存/1080 shell/64全状態/32実PTYと既存codec/bad/I/O/++edit/binary/DOS/shell/alias/Latin1回帰が成功。1383 Rust/ignore0・fmt/clippy・全feature/無効/全targets/release/bench no-runも成功。Regex/Core25の新ASan1801秒/8,645,012回・Ex3の同hash1801秒/26,750,653回は各artifact0/source/lock不変（I/O runtime fuzzではない）。性能100x10/Criterion10はopen max443.077937ms、input p99最悪0.848179ms、startup max5.311660ms。監査PASSED_NAMED_JAPANESE_CODEC_COMPONENT_GATES/errors=[]/pending=[]。元compile/変換/fixture/UTF8回帰の失敗は保持した。旧Native PTY終了待ちの初回失敗も保持し、同全群と24組の再比較は成功したが原因は未確定とする。全goal active/PARTIAL。利用不能codec fallback80と二重prefix2、残context/typeahead、他M3-M5/latest clone全CI・リリースは未達。

前段階（d147cfb）:

shellのLatin1 tempfile入力を実装した。Unicodeの表現不可文字を0xBFへ写し、原byte・2〜6byte・未完suffix・8192byte境界をNativeの2pass/remainder/in-place順で処理する。通常fileのstrict符号化/復号/保存・CP932/EUC-JPの変換失敗・pipeは維持した。最新1378 Rust/ignore0・fmt/clippy・全feature/無効/全targets/release/bench no-run成功。Source569/binary39固定で実Ex960・境界864・元4marker・64全状態・64実PTYと、関連する既存shell/保存/binary/alias回帰が成功した。全正式runを元handleでterminal0まで追跡し、監査PASSED_SHELL_ENCODING_COMPONENT_GATES/errors=[]/pending=[]。性能100x10/Criterion10も成功（100MB max356.085437ms、入力p99最悪1.095567ms、起動max2.466709ms）。pure Ex3/Regex-Core25は同hashの各1801秒を再照合し、I/O runtime fuzzとはしない。全goal active/PARTIAL、Named SJIS/MS932/windows-31j・利用不能codec fallback・残context/typeahead・他M3-M5/latest clone全CI・リリースは未達。

前段階（5e620bd）:

4既存codecのcanonical aliasと既存bomb有効bufferへの追加読込を実装した。最新1376 Rust/ignore0・fmt/clippy・全feature/無効/全targets/release/bench no-run成功。Source562/binary39を固定し、Native101表記のread/edit2020・保存3030・shell3636・独立BOM228・236全状態・80実PTYと、旧DOS/binary/I/O/bad/codec/shell/++edit回帰を全て元handleでterminal0へ追跡した。性能100x10/Criterion10も成功（100MB max443.425693ms、入力p99最悪0.872389ms、起動max3.405835ms）。pure Ex3/Regex-Core25の各1801秒は同hashを再照合し、I/O runtime fuzzとは区別する。監査PASSED_CODEC_ALIAS_COMPONENT_GATES/errors=[]/pending=[]。初回shell12差と独立BOM14差を保持し、元input/assert/依存/数値目標/既知差異/人待ち5件を維持した。全goal active/PARTIAL、SJIS/MS932/windows-31j・利用不能codec fallback・shell表現不可codec入力・M3-M5/latest clone全CI・リリースは未達。

前段階（f4ca850）:

DOS EOFの独立Ctrl-Z行を実装した。非binaryかつDOSで、最後の未完行がliteral Ctrl-Z1文字の場合だけ除外し、logical-empty/endofline/raw由来/BOMを保持する。最新1373 Rust/ignore0・fmt/clippy・全feature/無効/全targets/release/bench no-run成功。Source552/binary39固定の元144を含む3168直接比較・144全状態・32実PTYと、既存binary/I/O/bad/codec/shell/++edit群が成功した。性能100x10/Criterion10も成功（100MB max394.392ms、入力p99最悪0.844ms、起動max3.165ms）。pure Ex3/Regex-Core25は変更せず同hashの各1801秒の証拠を再照合した。監査PASSED_DOS_EOF_COMPONENT_GATES/errors=[]/pending=[]。Native fencs準備漏れ16とglobal nofixeol準備漏れ10は元全入力/観測を保持して再検証し、元assertを削除していない。全goal active/PARTIAL、file MVP/M3-M5/latest clone全CI・リリースは未達。

前段階（1538338）: binaryのfile/shell要求と空fencを実装した。++bin/++nobinのread時永続化・write時一時性、buffer-local/global所有、明示codec/ff、BOM、no-EOL行記録、保存開始通知を接続した。最新1370 Rust/ignore0・fmt/clippy・全feature/無効/全targets/release/bench no-run成功。source548/binary39固定の読込1152/保存576/shell192/空enc288/EOF144/失敗192+7/missing20/reload24/scoped84/構文50/shell起動失敗8/288全状態/48実PTYと、旧++edit/I/O/codec/bad/shellの正式群が成功した。純粋Ex3source ASan 1,801秒/26,750,653回、Regex/Core25source 1,801秒/6,881,828回でartifact0/source/lock不変。性能100x10/Criterion10も成功（100MB max378.303ms、入力p99最悪1.219ms、起動max5.511ms）。監査PASSED_BINARY_REQUEST_COMPONENT_GATES/errors=[]/pending=[]。初回保存byte120/BOM18/pipeCR6/missing fenc10/構文20/shell失敗後marker2、保存失敗後marker2差とNative fixture誤り、初回PTY timeoutを別記録へ保持した。timeoutは同条件24反復と元48再比較で再現せず、原因未確定とする。旧入力/assert/CI列/依存/閾値/既知差異/人待ち5件は維持する。全goal active/PARTIAL、M3-M5/latest clone全CI/リリースは未達。

前段階（5cdcd2c）: `:read ++edit` を要求所有へ接続し、無名bufferの設定保持・元fileの名前/stat/警告保持・tempfile/pipe・open前format初期化を実装した。通常名のcharacter deviceの読込拒否もNativeへ合わせた。1357 Rust/ignore0・fmt/clippy・拡張無効/有効build・alltargets/release/bench no-run成功。source531/39binary固定の新1280 metadata/実保存・undo後1280・388全状態・32失敗条件・24実PTYと、旧I/O388+format84/EOF6/保存16/UTF8 byte10/PTY11+9、旧bad16750/1880/104/36/36PTY、旧shell96/132/60/28/9と14PTYが成功。純粋Ex3sourceのASanは1,801秒/50,326,531回/artifact0/source/lock不変で完走し、Regex/Core25sourceの同hash証拠も再照合した。最新性能100sample×10/Criterionは成功（100MB max270.448ms、入力p99最悪0.519ms、起動max3.458ms）。監査PASSED_READ_EDIT_COMPONENT_GATES/errors=[]/pending=[]。-esと通常Nativeの空行差、fixture不一致48、pre-init差8、device差8、初回clippy失敗はそれぞれ修正後の正式結果と分けて保持した。旧input/assert/依存/閾値/既知差異/人待ち5件は維持し、旧5testfileはFilterResultの任意field Noneを11追加しただけと監査した。全goal/M3-M5/latest clone全CIは未達、active/PARTIAL。次はbinaryを同じM3ファイル項目として実装する。

前段階: 9bf875c/cleanから次のM3ファイル項目へ進み、binaryに必要なbuffer設定所有の前段として `++edit` を先に実装中。FileIoOptions/PendingLoad/PendingFilterへ要求所有のread_editを追加し、成功したdecode設定だけを現在bufferへ採用する。無名/未load bufferの設定はfallback mapに持ち、save/shellも同じgetterを使う。sourceのfilename/meta/recovery/readonly保護は置き換えない。非binaryの全1280組合せでNativeの本文/metadata/実保存byteは予備成功した。失敗時24観測でmissing/permissionはformatだけをopen前に更新、directoryは不変と確認し、FileReadInitializedの要求ID付き通知を追加中。旧binaryの失敗8件を保存した。Normalと-esの空buffer読込はNative自身で異なり、実PTY2対照で既存RootがNormalへ一致すると確認したため、誤ったtest期待だけ修正して本文編集は変更しない。純粋Ex3sourceはattached filename解析で変わり、新30分ASanをsession66277で実行中。workspace buildはclippy指摘を修正後に予備成功、init通知追加後の正式build/全回帰/性能はこれから。Rootは未コミットでgoal active/PARTIAL。binaryは次の同じM3項目として保持し、++edit完了へ全体目標を縮めない。

前版の証拠: `++bad=keep/drop/ASCII1byte` を要求所有へ実装し、quote/bar/backslashを含むNativeの解析順へ合わせた。1351 Rust/ignore0・fmt/clippy・拡張無効/有効build・alltargets/release/bench no-runは成功。source525/39binary固定の新16750復号/保存・CP932私用1880・構文104・225全状態・36保存保護・36実PTYと、旧codec263168/65792/1294/17672・388全状態・保存16/追加UTF8 byte10/改行84+6/旧PTY11+9・shell96/132/60/28/9と14PTYは成功。追加の記号8PTY診断も成功。純粋Ex3sourceの新ASanは1,801秒/35,700,938回/artifact0/source/lock不変で完走し、Regex/Core25sourceの前回30分証拠も同hashを照合した。性能100sample×10/Criterionは全成功（100MB max303.725ms、入力p99最悪0.618ms、起動max3.825ms）。監査はPASSED_BAD_POLICY_COMPONENT_GATES/errors=[]/pending=[]。初回の既存25差/拡大568差/error順序2差/記号3差と、binary更新により中断した旧388途中資料は修正後の正式runと分けて保持した。旧入力/assert/既知差異/人待ち5件/依存/閾値を保持する。全goal/M3-M5/latest cloneは未達、active/PARTIAL。次のbinary/++editはNativeだけを観測済みで、Root未実装。

前版の証拠: 原byteの描画と特殊register putを実装し、1342 Rust/ignore0・fmt/clippy・拡張無効/有効build・alltargets/release/bench no-runを成功した。source516/38binaryを固定し、新画面2304・put4352・全register byteを含む全状態192・独立byte期待付き96実PTYと旧Cursor3744/288/96・旧Word/Case/UTF8/Regex/置換/codec/shell/filename/undo-global-normal/端末、元seed10000・元手書き全Corpus・repeat2943は成功した。Core/Regex25sourceのASanは1801秒/6,375,032回/artifact0/source/lock不変。性能100sample×10/Criterionも成功（100MB max456.146ms、入力p99最悪2.553ms、起動max9.834ms）。最終監査はPASSED_NATIVE_DISPLAY_COMPONENT_GATES/errors=[]/pending=[]。初回の既定60/30秒timeoutとNative state未生成は、同じ全入力/制限/固定binaryで成功した切分けと区別して保持する。旧mapping_referenceの追加は既定Falseの2 blockだけで、旧AST同一を監査した。旧input/assert/CI列/既知差異/人待ち5件/依存/閾値は保持する。全goal/M3-M5/latest cloneは未達、active/PARTIAL。次はNative375を観測済みの++badと、残binary/read-edit/codec/readonly/typeahead/contextへ進む。

前版の証拠: Native cursor/byte編集をCoreからEngineへ接続し、1336 Rust/ignore0・fmt/clippy・拡張無効/有効build・alltargets/release/bench no-runを成功した。source510/38binaryを固定し、元160（基準104差）を含む3744 byte/cursor/register・288全状態・96実PTY、全旧Native/Regex/置換/codec/shell/filename/undo-global-normal/端末回帰、元seed10000・元手書き全Corpus・repeat2943は成功した。Core/Regex25sourceのASanは1801秒/5,675,908回/artifact0/source/lock不変。性能100sample×10/Criterionも成功（100MB max442.785ms、入力p99最悪0.922ms、起動max4.651ms）。最終監査はPASSED_NATIVE_CURSOR_COMPONENT_GATES/errors=[]/pending=[]。shell初回3差はRoot132が前版と同一と照合し、36対照/元132再検証/後続は成功したが、Nativeの原因未確定を保持する。描画追加96中87差は次の別worktreeで2016まで試作し、Rootには未反映。特殊register put256中19差もそのworktreeだけの追加観測として保持する。通常Buffer.applyのUTF8境界拒否・原byte由来・旧Corpus/既知差異/人待ち5件/依存/閾値は保持する。全goal/M3-M5/latest cloneは未達、active/PARTIAL。

前版の証拠: 原byte+合成文字の単語境界94差と、KeywordSet追加で見つけた非正規LFの29差を修正し、1320 Rust/ignore0・fmt/clippy・拡張無効/有効build・全targets/release・全feature bench no-runを成功した。source502/38binaryを固定し、元4224/拡大42608/144全状態/144PTYと旧Regex/置換/codec/shell/filename/undo-global-normal等、元seed10000・元手書き全Corpus・repeat2943は成功。最新ASanは1801秒/4,585,211回/artifact0/source/lock不変で完走し、純粋Parserのチェックを完了へ戻した。性能100sample×10/Criterionは成功（100MB max437.209ms、入力p99最悪0.951ms、起動max2.644ms）。最終監査はPASSED_RAW_WORD_BOUNDARY_COMPONENT_GATES/errors=[]/pending=[]。初回shell132のNative位置ずれは同条件全件再観測で再現せず、初回資料/36対照を原因未確定として保持する。Core基本モーション112中58差と拡大160、残++/codec/readonly/typeahead/context、M3-M5/latest clone全CI・リリースは未達。Core試作は別checkoutだけに保持し、本体Core/既知差異/人待ち5件は不変。

前版の証拠: 単独不正byte捕捉とVisual小文字化を実装し、1317 Rust/ignore0・fmt/clippy/workspace allfeature test/build・全targets/release・全feature bench no-runを成功した。source498/38binaryを固定し、新capture1206/Visual1356/全状態120/48PTYと旧Regex/Native units/置換/codec/shell/filename/全状態566/undo-global-normal、元seed10000・元手書き全Corpus・repeat2943は全成功。ASanは最新23sourceで1801秒/5,528,922回/artifact0/source/lock不変を成功し、Ex純粋Parser3source/targetも再照合してparserチェックを完了へ戻した。性能100sample×10とfresh Criterion10指標も成功（100MB max273.110ms、入力p99最悪1.123ms、起動max2.919ms）。最終監査はPASSED_NATIVE_CASE_COMPONENT_GATES/errors=[]/pending=[]。追加4224検索probeの単語境界94差と、基本モーション112中58差は次の必須残件として全入力/assert/結果を保持する。M3全体/M4/M5/latest clone全CI・リリースは未達、人待ち5件/既知の差異は不変。

前版の証拠: Native UTF8のNFA/捕捉/置換/filename空一致を実装し、1314 Rust/ignore0・fmt/clippy/workspace allfeature test/build・全targets/release・全feature bench no-runが成功した。source492/38binaryを固定（当初498のうち6は生成Python cacheで、全hash不変を確認後に別archiveへ分けた）。Regex buffer/string ASanは更新版Core/Regexの23sourceで1801秒/5,743,983回/artifact0/source/lock不変を成功した。性能100sample×10とCriterionも成功（100MB open max289.549ms、入力p99最悪1.058ms、起動max2.935ms）。生サンプルの保存先衝突は別名への再計測で解消し、初回ログ/summaryも保持した。正式差分の参照PATHが追加パッチ付きシステムVimだったことをcase783で検出し、同一2入力でhost末尾[4,5]/固定1-3995末尾[4,7]と切り分けた。Rootは固定版へ一致し、実装/期待/入力を変更せず、全比較を既定の固定8.2.3995へ明示して実行中。以後は各runへ実参照path/version/hashを残す。NFA関連の最終固定版gateと監査は成功した。先行のpipe修正e2e481cと位置property e93f853も完了。全goal/M3全体/M4/M5/latest clone全CI・リリースは未達。pipeの単独不正byte捕捉8差とVisual小文字化の3〜6byte ASCII先頭書換え4差は次の必須残件で、人待ち5件/既知の差異は増やさない。

直前はNative UTF8の2〜6byte文字単位をCore境界/word/put/幅/表示/非スカラーbyte送信へ接続し、C1位置索引で100MBの毎編集走査を除いた。生成M2の既存case783で見つけた矩形putの仮想末尾markも修正し、旧7入力と旧位置をjump結果の検証として保持してRaw Native末尾とjump後不変を追加した。1301 Rust/ignore0・fmt/clippy/全feature test/build・全targets/release/Criterion no-runが成功。source484/38binaryを固定した全combined runがterminal returncode0で、新5440/2295/16PTY、元6920/10371/3920・codec65792/1294/17672・263168/388/FF84/shell/filename/Regex・191undolist/809undo/969global/1288normal・最新手書き全Corpus/repeat2943/追加mark群が成功。元の生成10000も同一runtime Scopeの組合候補で全一致し、M2通過条件を完了へ戻した。最新Regex ASanは1801秒/5,104,636回/artifact0/source/lock不変で成功。性能10指標×100sampleとCriterionも成功し、最終監査はPASSED_NATIVE_UTF8_UNITS_COMPONENT_GATES/pending=[]。次は3〜6byte/u32のNFA/捕捉/置換の追加12750観測中1923差を必須残件として進める。M3全体/M4/M5/最新commit clone全CI・リリースは未達、既存の人の確認待ち5件と既知の差異は不変。

直前は`++enc`/`++encoding`を既存FileIoOptionsの要求所有へ接続し、4codecの強制復号・BOM・一byte置換・Native iconv未完suffixと論理空状態を実装した。read/writeのbuffer encoding保持、editの指定値反映、同名上書き保護と新規コピーの区別、tempfile/pipeの異なる実byteも検証した。1292 Rust/ignore0・変更crate全test・fmt/clippy/workspace全feature test/build・全targets buildが成功し、source477/35バイナリを固定した。正式新263168復号/388全状態/保存保護16/追加UTF8 byte10/11実PTYと旧codec/filename/FF/shell/Regex・191undolist/809undo/969global/1288normalの長回帰は全成功。最終監査はPASSED_FORCED_ENCODING_COMPONENT_GATES/pending=[]で、旧test/fuzz/script/CI/目標/人の確認待ち5件と既知の差異を保持した。3〜6byteのCore文字単位/非スカラー表示・readonly警告の実端末遅延等は未達として保持し、復号/保存byte一致をM3全体へ広げない。

直前はread/edit/write/wqとshell read/writeの一時`++ff`/`++fileformat`を実装した。FileIoOptions/LoadFileConfiguredで要求へ所有し、write/readのbuffer設定保持とeditの指定format反映、非同期filename/無効値/bar継続、MacのCR/LF交換を検証した。1284 Rust/ignore0・fmt/clippy/workspace全feature test/build・全targets buildが成功し、source469/35バイナリを固定した。新84全状態/履歴/保存byte・EOF差固定6・9実PTY、旧shell設定/既定IO/filename/Regex・codec65792/1294/17672と読込/保存PTYは成功。同じ固定版の191undolist/809undo/969global/1288normal長回帰も成功し、最終監査を保留0で通過した。末尾改行の保持は以前からの設計で、Native nofixeol条件を明示し、Vim既定の補完との差も別に固定した。

直前はshellredir/srrとshelltemp/stmpを所有した要求へ接続し、tempfileのredirect書式・起動shell別既定値と、noshelltempのstdin/stdout並行pipeを実装した。pipe固有の原byte/BOM/末尾CR、undo cursor・操作mark、空Read/0番地、物理入力/ACK、exec失敗status122を固定Nativeへ合わせた。ACKで返したキーは完了通知の後、残りの入力より先に処理する。1276 Rust/ignore0・fmt/clippy/workspace全feature test/buildと全targets buildが成功し、source462/35バイナリを固定した。正式96redir/132read-write/60filter/28byte/9execと14新PTY、旧75全状態/9PTY・Native/PTY/9443文字列・Regex/入力回帰は成功。同じ固定版で191undolist/809undo/969global/1288normalの長回帰も成功し、最終監査は保留0で通過した。

最新版のRegex buffer/string両Parser fuzzは1801秒・4,310,119回、Ex Parserは1801秒・41,044,596回・artifact0/lock不変で完走し、現targetと純粋parserの呼出経路のhash一致を確認した。今回のCore undo/Engine shell・undo/Ex executorは経路外として分け、runtime fuzzと混同しない。パーサfuzzチェックを完了へ戻した。最新版の性能/benchは未実行。

次は非標準UTF8のCore文字境界/表示と残る++指定へ進める。特殊UTF8 filename区切り、名前環境・arglist/oldfiles/source context、追加codec/++/UI/先読み入力境界、M3全体/M4/M5/最新commit cloneのリリース条件は未完了。人の確認待ち5件を増やさず、全goal active/PARTIAL。

直前のMain修正ではraw入力・termcode期限・cooked/ACKの同一readerを接続した。確定キーをEngineへ渡し、既定Escape→160ms→コロンの誤Alt解釈と、継続通知による物理Ctrl-Cの飢餓を解消した。1212 Rust/ignore0、fmt/clippy/workspace全feature test/build、Nativeの旧46decoder/625設定/88named/591mapping/25shell/30filter、元filter5・mapping47・追加protocol10・shell17・cooked9・raw4・中断5・macro8・既存端末/画面回帰が正式成功。M1の端末期限チェックを再検証して完了した。release性能とbenchも成功した。:!全体/他M3/M4/M5/最新clone全CI・リリース条件は未完了。次はfilenameの:s/:gs等の追加修飾子と環境・arglist、filter/codec/UI等を進める。他TERM/未表現special keyとmodifier/scalar外入力・追加typeahead境界も残す。

M0/M1/M2の既存ローカル通過条件を確認済み。再度開いたM1の実端末ttimeoutlen接続も、Main置換後の正式gateで再検証して完了した。非正規UTF8の128件の復号差を解消し、元の全65,792入力とBOM/CRLF/末尾修復等の追加1,294件を固定Nativeへ一致させた。検索・置換の対応はファイルMVPの残件として続ける。標準EUC-JP/JIS X0212は全17,672区点の復号・実保存byteを固定Nativeへ一致させた。M3は:normalとglobal/vの2パス・単一undoを実装済み。確認付き置換の再開状態、暫定表示、回答/中断/undo、:&/:~を実装し、正式480全状態と145確認端末保存を通過した。global/vは原byte修正後の969全状態・126pty・release性能を通過した。Ex/非同期I/O/名前展開/基本編集、正規表現、同期検索とhlsearch/incsearchに加え、同期`:s`の一般の複数行一致、空replacementでの改行結合の特別経路、固定Unicode表による大小文字変換を実装した。属性の基準コミット6e61b46はbuffer-local/silent/script/Alt修正を含み992 Rust/ignore0、fmt・clippy・build成功。576全状態/47端末保存/9×6画面比較と最新回帰・release性能・30分Ex Parser fuzzも成功した。設定Ex行の残存、silentリサイズ直後cursor等の残件により:map系全体は継続中。LoadedをByteTextへ変え、新規読込/再読込/:read/保存通知/undoで原バイトの由来を保持した。非正規ASCII列の文字境界/基本編集6,920件と本文描画10,371件もNativeへ一致させた。Root復号は原byte保持/BOM候補の棄却/空ファイルを実装した。非正規ASCIIの検索器は24,192入力（23,040一致/1,152明示拒否）を通過し、捕捉の置換出力も3,920件で実保存byte/cursorをNativeへ一致させた。通常検索と置換の追加の全状態条件は残す。原byte小文字化修正前の置換963の証拠は歴史的結果へ分け、現在版でも固定Vim 8.2.3995 bigへ全963の本文/cursor/43register/71mark/元file bytesが一致した。修正後のglobal969件は本文/cursor/43register/71mark/元file bytes一致。最新実端末は既存126比較（124保存一致/readonly保持1件/設計上の拒否1件）と追加145確認保存の計271比較が成功し、全端末を復元した。改行結合後の再検索、zs/zeの報告範囲、仮想末尾LFの捕捉、count-only、undo/redoと削除行のmarkを検証した。式置換`\=`は明示的に拒否する。前回flags/r/失敗時履歴/先頭barの204件も先頭へ維持した。

前回までの正規表現33,391件、構文2,145件（正常一致1,765/明示拒否380）と要件別120件の証拠は維持する。Regex Parser fuzzは1,801秒・7,346,353回をクラッシュなしで完走済み。Ex Parserのe202相当のrunは1,801秒・16,671,552回・artifact0で完走したが、先頭bar修正前の証拠として区別する。修正版は2026-11-07T03:46:18Zに1,801秒・17,291,594回・artifact0で完走した。targetと呼出経路2ファイルのhash一致を確認し、パーサの証拠として扱う。置換実行のfuzzではない。引数終端保持より前の証拠として区別する。終端保持版も05:00:02Zに1,801秒/38,025,058回をクラッシュ0で完走した。

確認付き置換の最新480件は一致し、973 Rust/145確認端末保存と350マッピング全状態/18端末保存、Ex Parser更新後30分fuzzも通過した。`:s`の区切り/履歴追加境界、byte診断44件中10件のNative不安定な結果、マッピング、setのローカル定義/値とファイルMVP残件、M3全体の差分条件、M4/M5、最新clone全CI/リリース検証は未達。Nativeの不安定な10件を既知の差異や対応一致へ振り替えない。goal active/PARTIAL。

## 作業の範囲と検証計画

全体はM0〜M5とリリース検証。M2の生成反例は先行失敗→最小修正→同じ全コーパスで検証した。M2の全runtime/Cargo154件は当該検証中に固定し、完走後もhash不変を確認済み。外部送信/質問なし、人の確認待ちはCI関連3件と夜間性能/夜間fuzzの計5件。

## 次の作業

W10のNormal基本経路を出発点として、残る演算/put/replace/VisualとEx置換・undo/行操作、read/filter出力の編集前停止へ広げる。Nativeの空/無効操作、未一致・同文置換・count-only、silent、生成入力と警告済みresetを先に観測し、失敗testから接続する。低層の検証済み編集意図を保持し、raw Ex文字列の再実行で検索/置換履歴や範囲を二重更新しない。現在の主作業はmainで、一時treeは過去の試作checkpoint（SIGQUIT対応前）として保持する。readonlyと往復警告/変換失敗時のreadonlyを区別し、他M3残件、M4/M5、最新commit clean clone全CI・リリースのscopeを維持する。

描画/putの全正式runとASanを元handleでterminalへ追跡し、同-native-display-audit.pyはerrors=[]/pending=[]を通過した。この項目をcommitし、次はM3の++bad指定を実装する。Nativeの15入力×5 encoding×5方針の375は/tmp/rust-vim-next-bad-policy-native.py/.jsonへu32本文/option/保存byte/書込error込みで保持した。UTF8 keepはro0で原byteを保存するが、CP932/EUCのkeepはro1や変換失敗もある。ASCII置換/dropと、CP932/EUCの未完suffixでkeepだけを残す挙動も区別する。コマンド所有FileIoOptionsへ追加し、Auto encodingの候補選択を既存のまま保ち、UTF8採用時の末尾修復にも方針を適用する案を同-next-bad-policy-plan.jsonへ保存する。invalid値/大文字KEEP/DROP、read/shell tempfile/pipe/write無視、fullstate/PTY/保存保護は次の実測が必要。binary/++edit/追加codec/readonly遅延/typeahead/context/M3-M5/latest cloneも残し、目標を縮めない。

一時encoding指定の全正式gateと最終監査は完了した。source477/35バイナリを全targets最終build後から保持し、388全状態/session60127は09:05:40Z、191undolist/809undo/969global/1288normal/session50151は09:09:07Zにreturncode0。監査同-audit-forced-encoding.pyはPASSED_FORCED_ENCODING_COMPONENT_GATES/pending=[]。新263168復号/保存保護16/追加UTF8 byte10/11PTYと元FF84/EOF6/9PTY・shell設定/既定IO・codec65792/1294/17672・filename/Regexも成功した。

現在のCore/Engine/View/TUI変更と矩形put修正は最終固定版gateを完走した。source484/38binaryはcombined-final-builds-second/session83495の10:24:38Z成功後から不変。combined-performance/session5462は10:30:59Zに100sample×10指標とCriterion成功。以後の全combined runは元handleでterminal returncode0へ追跡し、最終監査同-audit-native-units-combined.pyはPASSED_NATIVE_UTF8_UNITS_COMPONENT_GATES/pending=[]。M2は最新手書き全Corpusと元seed10000の一致を確認して完了へ戻した。

次は正規表現の3〜6byteとu32の評価、capture/置換、追加の大小変換とfilename境界を進める。現在の文字単位・画面の比較だけで検索やファイルMVP全体を閉じない。readonly警告の実端末1002ms遅延、++bad/binary/read-edit、追加charset/fallback、UI/decode済みtypeahead、残filename/他M3/M4/M5/最新clone全CI・リリースも未達。人の確認待ちや既知の差異へ振り替えない。

時刻suffixと枝の直前の状態表現はb84912dへコミット済み。undolistの一覧/Enter待ち/ページ送りの正式gateを通過した。最終ページj/d/fとBS mappingの固定gateも通過した。bar後続編集時の背景保持と一覧終了時のviewport復元も1068 Rust/164状態/137画面を通過した。:normal生成入力と一覧回答の区別も1070 Rust/173状態/173画面を通過した。Moreのbar継続・中断・global undo同期も1076 Rust/191状態/208画面/54保存を通過した。Nativeの部分描画/長いEx右側残存/resize等は保持する。設定reader11/起動14単体と1102 Rust、設定11実pty/既存54保存/191状態/208画面/性能/benchを通過し、設定3チェックを完了した。OptionDef scope/基本setとambiwidthは末尾の最新gateを通過して該当チェックを完了した。Mainへの接続と原filter5（160ms）・明示Alt/20msの旧mapping47（byte間隔10ms）の同時成功を完了した。無名の%:p:hとlegacy <は完了し、次はM3の:! filename残構文（:s/:gs等の追加修飾子、名前中の環境変数、arglist等）とfilterの残境界へ進む。:!の残filename/画面/設定/codec等も保持する。独立Native6件の保存境界予測は全的中した。時刻suffix/undolist、既存のmap照会/UI/set/ファイル/シェル/置換境界とM4/M5/最新clone条件も残す。

global/vは原byte修正後の924 Rust/969全状態/128実保存とcursor/126pty/release性能が正式gateを通過し、該当チェックを完了した。確認付き置換と:&/:~は正式480全状態/944 Rust/145確認端末保存/30分Ex Parser fuzzを通過した。既存置換963、global969、normal1,288、126pty、性能、30分fuzzを同じ最新版で通過し監査も完了した。マッピングcoreのtrie/待機/noremapの3チェックを完了した。modifier/WORD/query/C1修正を含む350全状態、973 Rust/ignore0、18マッピングptyと最新性能を通過し、固定版の480確認/963置換/969global/1,288normal/元126pty/145確認保存も全て完走した。30変更ファイルと全原データのhash監査も成功した。属性/buffer-local/silent/scriptとAlt修正、:undoの基本入口を追加し、最新992 Rust/ignore0、576全状態、47pty、9×6段階の80セル/cursor、元回帰/性能/30分pure Ex Parser fuzzを通過した。33変更ファイルの監査も成功した。設定Ex行の表示保持と記録停止の表示取消しは、996 Rust/ignore0、576全状態、47pty、18入力/108画面、全既存回帰と最新release性能/benchの正式gateと11変更ファイルの監査を通過した。vmapが持つSelect共有modeの8反例は解消し、最新1000 Rust/ignore0、591全状態、47pty、108画面、元回帰/最新release性能/benchと7変更ファイルの監査を通過した。元576入力と追加15独立Native予測をすべて保持した。次は残るM3の設定/ファイルMVP/シェル/undo Exを進め、表示の残件も保持する。silent resize直後cursor、Native undo報告、照会のmode統合/特殊キー等も残す。Nativeの元失敗は保持し、設定コマンド行/M3全体をまだ閉じない。:s区切り/履歴追加境界、通常検索・置換の追加の全状態/byte境界、setの定義/ローカル値とファイルMVP残件も保持する。Native不安定10件とシェルtest一過性失敗の原因も維持する。M3全体/M4/M5/最新cloneの全CI・リリース条件は未達。

前コミットのEx Parser fuzzはmapping-ex-parser-fuzz/session82106で12:03:15Z returncode0、1,801秒/42,275,422回/elapsed1810.871394秒/RSS516MiB/corpus14821/artifact0/lock不変で完走した。literal map引数の末尾空白を保つpure parse closureのtarget/lib/search_pattern/Regex AST・文字表のhashは一致し、/tmp/rust-vim-mapping-parser-closure-audit.jsonへ記録した。Engine/Executor/driverの実行処理は途中から変更しており、そのruntimeをfuzzした証拠へ流用しない。結果とlogは/tmp/rust-vim-mapping-ex-parser-result.json、同-ex-parser-run.logへ保持する。直前confirmの1,801秒/34,191,494回は同-confirm-ex-parser-result.json/run.logへ別に保持し、最新のpure parse検証と区別する。

最新Ex Parser fuzzはmapping-attributes-ex-parser-fuzz/session16394で15:29:59Z returncode0、1,801秒/13,524,958回/elapsed1812.550136秒/corpus16,211/artifact0/lock不変/RSS522MiB。:undoを加えたpure Parser closureのhash一致を確認し、runtimeのfuzzとは分ける。結果/logは/tmp/rust-vim-mapping-attributes-ex-parser-result.json/run.logへ保持する。

非正規UTF8の通常検索・置換の全状態と追加の境界、:sの区切り/履歴は残件として保持する。置換捕捉の再符号化は中間文字列と引用/改行の処理へ分け、全128列を含む3,920件の実load/:s/:w!保存/undo/redoでcursorと保存byteが一致した。検索用Match.captureは原byteのまま保持する。検索器は元11,520入力を先頭へ保った24,192入力のNative差分を通過した。内訳は範囲/原byte捕捉15,616件、指定列からの複数行検索開始7,424件、既定の数値文字構文の明示拒否1,152件である。通常検索は先に行頭の一致を選ぶEngine経路なので、この指定列の検索器比較を通常検索の完了へ読み替えない。RootのDecodedもByteTextへ変え、元の全65,792入力は本文/原byte/optionが一致した。追加1,294件では実ファイル読込からEngine通知までを通し、BOM/CRLF/行内NUL/不完全末尾/空状態と再符号化を比較した。実保存とreadonly保持はptyで別に確かめる。読込通知以降の文字境界/基本編集6,920件と本文グリッド/カーソル10,371件も再検証して一致した。期待文字列をRust側に合わせて代理文字へ変換しない。

固定Nativeでは非正規C180をdotが消費する一方、ASCII先頭hintを持つliteral @は見つけない。C080でdotの走査は停止するが、後方のliteral Bは検索できる。Snapshot全体の正規化やNUL位置での一括切捨てでは再現できない。捕捉は元の2byteをcanonical ASCIIへ再符号化し、非正規LFは行内NUL、非正規CRは改行になる。word_nfa Contextは文字値と元の消費範囲を分け、原byteがある場合はproxyのprefilterを使わず、非線形経路の行Snapshotも由来を保つようにした。非正規NULの行終端/次行遷移とbyte hintの走査も検証した。実際のload_file→Normal検索の追加1,280件ではcursor/元file保持が一致した。Engine search.rsのproxy単位の開始位置更新を直ちに欠陥と断定せず、全register/mark/本文byteを含む観測と、検索offset/演算/Exアドレスを加えて不足を切り分ける。Match.captureは原byteを保つ検索観測APIとして維持し、置換だけでcanonical化する。非正規CR/LF/バックスラッシュ/NULも引用処理とcase制御を含めて検証した。Nativeの追加観測は/tmp/rust-vim-overlong-search.jsonと同-overlong-semantics.jsonへ保持する。

標準EUC-JP/JIS0212の17,672区点と、元の65,792codec/追加1,294はCI gateへ登録した。C1保存差2件は解消済み。Latin1の表現不可拒否2件だけは設計上の差として実保存を固定する。:sの区切り/履歴の追加境界と元のNative不安定10件は未解決で、:s/置換文字列やファイルMVP全体のチェックは閉じない。

マッピングの後はsetのローカル定義/値、ファイル名補完/制御文字とfilename残構文へ進む。既存のEx差分をMVP各コマンド5件以上/合計100件以上のM3全体条件の達成とは扱わない。engineからrv-exへの逆依存とライブラリのI/Oを追加しない。

## 最新M2の検証証拠

- /tmp/rust-vim-m2-final-ci-result.json/logは424 Rust/ignore0、fmt/clippy/build、全ptyと既存編集/markコーパスの成功を保持。ただし起動時のRV_CLIPBOARD_VIM指定漏れによりclipboard機能検査で2026-11-06T07:10:28Z returncode1となった。全CI自体を成功と記さない。
- 同じsourceの未実行5コマンドは同-m2-final-ci-continuation.shへ現ci.shからそのまま抽出。RV_CLIPBOARD_VIM=/tmp/rust-vim-clipboard-reference/source/vim-8.2.3995/src/vimを明示し、同-m2-final-continuation-result.json/log（ハンドル17039）が2026-11-06T07:34:22.392962Z returncode0。clipboard258/pty6、mark transactions63+189+4、Python性能4、生成live10,000/10,000が成功。元30コマンド+後続5コマンドが現ci.sh全35に厳密一致することを同-continuation-plan.jsonと監査で確認した。
- python3 /tmp/rust-vim-audit-m2-final-component-gates.pyはPASSED_COMPONENT_GATES_BEFORE_COMMIT/exit0、pending=[]。出力同-m2-final-component-gate-audit.jsonは元CIexit1とwhole_ci_succeeded=falseを保持し、後続exit0、全件数marker/424 Rust/ignore0、source154 hash、100MB/全10条件×100 sampleのp99/max再計算、release SHAを検査する。旧同-audit-m2-final-gates.pyは元CI失敗を拒否したまま保持し、最新cloneで全ci.sh exit0を得る最終条件は変更しない。
- 最新benchは同-m2-final-bench-result.json/logで2026-11-06T06:19:41Z returncode0。設定なし起動max2.368854ms/p99 2.240012ms、100MB max ASCII180.678395/Unicode238.008707/単一行207.443894ms、入力p99最大0.755432ms/sample最大0.804926ms。全目標内、原データ同-m2-final-observations.json、release SHA256=372cbee17a22a40a87189b024fbad9ef78695d9264d9e786d944d05f6f307d48。
- 固定source同-m2-final-source.jsonとdriver同-m2-final-driver。保存Native10,000も同-m2-final-generated-differences.jsonでobserved=passed=10000/failures=[]、旧Visual2,354は同-m2-final-visual-failures.jsonで失敗なし。seed90530550456358/canonical SHA f15834fe6c5ea0996e7d2706cd9cede6d1e0efb35ef9945e2c18725b436a06b3、全41 register/71 markを維持する。
- 最終横断監査同-m2-final-boundary-audit.jsonはpassed。cargo tree --workspace --all-features --depth 1 --lockedとrgで、依存方向/循環なし、ropeyはcore内、tokioは現時点未導入、engineにfs/io/processなし、apply_rawはcore private/履歴再生内、handleは同期と確認した。横断チェック項目の全体完了はM5後の最終監査で判断する。

## 過去版の検証（最新候補の成功へ数えない）

- 旧主CI同-generated-main-ci-result.json/log（ハンドル1566）は生成10,000 live/全pty/空保存14の後、$jykkのcursor不一致で2026-11-06T06:11:26Z returncode1。旧154 source manifestと旧bench成功は履歴として保持。現在の主runtimeは意図した修正によりこの旧manifestとは異なる。
- g+だけを追加した/tmp/rust-vim-generated-stage-31u141kqの全CI同-history-sync-ci-result.json/log（ハンドル39377）は同じ後方yank欠陥を含むため、正確なcwd/PGID/commandを確認してgeneratorだけSIGTERM終了。2026-11-06T06:13:47Z returncode143。理由/対象PIDは同-history-sync-ci-superseded.json。残存する同PGIDのprocessがないことも確認した。観測時間切れによる再起動ではなく、既存コーパスで確認済みのregressionによる旧対象の終了。元入力と結果は全て保持。
- g+版のworkspace423/native3/benchは成功済みだが、現在の主には後方yankの修正もあるため最新性能へ流用しない。旧benchは同-history-sync-observations.json、release SHA=d845b2e3cd0f6c25e0b563f98b738e1cb30271e6ee6a44dba73472af92e7a6ad。最新benchの終了値と測定値は別途確認する。

## 残る範囲

M3〜M5、最新commitのcloneで全CI/リリース検証は未達。M2は全項目のローカル通過条件を満たした。人の確認待ちは既存5件だけ。goal active/PARTIAL。

## 環境

rustc/cargo 1.92.0。ローカル `/usr/bin/vim` は8.2（Debianパッチあり）。外部送信・push・hooks変更は実施しない。

## 直近の検証結果

- 実装前の `cargo test -p rv-engine` は未定義のEditor/Event/Effectで失敗（exit 101）。
- 実装後の `cargo fmt --all --check`、`cargo clippy --workspace --all-targets --all-features -- -D warnings`、`cargo test --workspace --all-features` は全てexit 0。実テスト3件成功。予測どおり。
- `q` のQuit要求はM0の一時的な入口。M1以降のNormal操作とEx入口へ置き換える。
- Event/EffectはKey/Resize/TimerとQuit/SetTimerの骨格のみ。ファイルや拡張イベントの定義、タイマーの実際の配送は未実装なのでチェック項目は未完了のまま。
- 全crateの依存は設計の向きに設定。まだ外部依存なし。最終クローン検証、性能計測、pty検証は未実施。
- 今回はコードと状態文書を新設したためprogress。阻害要因なし。

## 2026-11-05 描画と端末ループ

- Frame/Cell（書記素・幅・スタイル・カーソル）を追加。空バッファとコマンド入力を描画する。コマンド入力は暫定の `:q` のみ実行する。
- crossterm 0.29.0によるraw mode、代替画面、差分描画と復元を実装。入力スレッドとタイマーの完了は単一mpscチャネルへ送る。ワーカーを使うI/Oはまだないため「キー入力、ワーカー完了通知、タイマーの集約」のチェックは未完了。
- 受信イベントを空になるまでまとめて処理し、Effect投入後に描画する。TimerIdを保持する配送テスト、Quitの終了テストあり。
- 予測と結果: rv-view/rv-tui/コマンド入力のテストは未定義APIで失敗（exit 101）し、実装後成功。予測どおり。
- `cargo fmt --all --check`、`cargo clippy --workspace --all-targets --all-features -- -D warnings`、`cargo test --workspace --all-features` はexit 0。テスト計13件。vt100では差分と全描画、リサイズ時の消去、全角文字の上書きを確認。
- `cargo build -p rust-vim` と `python3 scripts/pty-smoke.py` はexit 0。pty上の入力による描画、`:q` 終了、termios属性の完全復元を確認。
- M0のVim差分ハーネスとCI構成は未実装。M1以降、性能、保存、拡張、最終clone検証は未完了。今回もprogress、阻害要因なし。

## 2026-11-05 M0差分ハーネスとCI

- Vimを `-u NONE -N -n -i NONE` でpty起動し、キーを端末経由で個別配送。getpos()/getline()/getreg()/getregtype()をwritefile()でJSONとして採取する。
- rv-engineの同期差分ドライバと、空・ASCII・日本語と複数行の初期化/Escapeの3件で内容・カーソル・レジスタが一致。編集ケースは未検証でありM1/M2で追加する。
- 先行テスト: diff-driverのcheckはEditor::with_text未定義でexit 101、実装後成功。初期Bufferと観測APIを導入。編集APIは未実装。
- 入力・汎用ワーカー・タイマー通知が同一mpscに届くテストを追加。
- `sh scripts/ci.sh` はexit 0。ビルド、fmt、clippy（全target/feature、警告拒否）、全テスト14件、pty smoke、差分3件が成功。
- `docker build -t rust-vim-ci .`、`docker run --rm rust-vim-ci` はexit 0。固定Vim v8.2.3995でも同じCIスクリプトが全て成功。実際のGitHub Actions実行は人の確認待ちとして記録。
- M0横断監査: `cargo tree --workspace --depth 1` で依存が設計の向きで循環なし。`rg`でengineのfs/io/process依存なし、ropey/tokio未導入を確認。Bufferは初期化と読み取りのみで変更経路なし。差分不一致の修正はまだない。
- M0の通過条件はローカルとDockerの代替検証で充足。人の確認待ちは許可されたCI3項目だけ。M1以降、性能、保存、拡張、最終clone検証は未完了。今回もprogress、阻害要因なし。

## 2026-11-05 M1バッファとトランザクション

- ropey 1.6.1をdefault-features=false, simdで導入。外部へropeyの型を公開せず、テキスト・論理行・長さを取得できる。
- Edit/Transaction/Buffer::apply/ChangeNoticeを実装。UTF-8バイト範囲の逐次置換、逆操作、versionとcursor情報の通知を保持。編集の途中で不正な範囲が見つかっても元バッファは変更しない。
- Snapshotは共有rope cloneとversionを保持。全文のString化は明示的なtext()の呼び出しでのみ行う。
- 先行 `cargo test -p rv-core` は新API未定義でexit 101。実装後は5テスト成功。proptestは最大100操作の編集列をString::replace_rangeの独立モデルと比較（既定256ケース）。予測どおり。
- `sh scripts/ci.sh` はexit 0。ビルド、fmt、全target/featureのclippy、全19テスト、pty smoke、Vim差分3件が成功。
- マーク追従、位置変換、undoツリー、編集キー、保存、性能計測は未実装。Bufferのversion更新自体は検証済みだが、マークと一緒のチェック項目は未完了のまま。
- 今回はバッファを実装して検証したためprogress。阻害要因なし。最終cloneの完了条件検証は未実施。

## 2026-11-05 M1位置変換と書記素境界

- coreにbyte_to_char/char_to_byte、byte_to_pos/pos_to_byte、grapheme_to_pos/pos_to_grapheme、floor_posを追加。UTF-8途中と行外は拒否し、補正は直前の拡張書記素境界へ丸める。
- unicode-segmentation 1.13.3を設計どおり導入。LFだけを行区切りとして、CR、結合文字、国旗、ZWJ、空行、末尾改行を検証。
- エンジンのカーソルを非公開Posで保持し、set_cursorを境界補正へ通す。行末挿入位置も表せる。Normalの行末制限とモーションは後続。
- 先行テストは新API未定義でexit 101（core positions、engine events）。実装後はcore追加4件とengine追加1件が成功。proptestでString::char_indicesと行ごとのgrapheme_indicesを独立オラクルに往復一致（既定256ケース）。予測どおり。
- `sh scripts/ci.sh` はexit 0。全24テスト、fmt、全target/featureのclippy、ビルド、pty smoke、Vim差分3件が成功。
- マーク追従はまだ未実装でチェックを残した。性能と最終clone検証は未実施。今回もprogress、阻害要因なし。

## 2026-11-05 M1アリーナ管理

- slotmap 1.1.1を導入し、BufferId/WindowIdを分離。Buffer/Windowを別のSlotMapで管理し、Windowにbuffer ID・cursor・toplineを持たせた。
- 先行テストは観測API未定義でexit 101、実装後成功。WindowのID参照、初期topline、同じWindow上のカーソル更新を検証。
- `sh scripts/ci.sh` はexit 0。全25テスト、fmt、clippy、ビルド、pty smoke、差分3件が成功。
- マーク追従より先に、依存しないアリーナ管理を実装。toplineは保持のみでスクロール制御は後続。複数ウィンドウ操作の実装完了は主張しない。

## 2026-11-05 M1 Insert基本入力

- Normal/Insertの状態を追加し、iから文字入力、Enter、Backspace、Escapeを処理。すべての変更はBuffer::applyを通す。Escapeは同じ行の直前の書記素へ移る。
- Insertでの拡張書記素単位のBackspace、改行の挿入と結合を単体検証。行境界・入力開始前へのBackspaceはVimの既定オプションとの照合が残るため、Insert全体のチェックはまだ閉じない。
- 画面へバッファの可視論理行とカーソルを出力する。現時点は横幅で打ち切る暫定描画で、折り返しとtopline制御は未実装。完成したビューポート描画の代替とはしない。
- 先行テスト: InsertはMode/API未定義でexit 101、表示は空白と日が不一致で失敗。実装後成功。
- `sh scripts/ci.sh` はexit 0。全29テスト、fmt、全target/feature clippy、ビルド、pty smoke、Vim差分7件（初期化3＋Insert4）が成功。差分は英語・日本語の挿入、改行、行内Backspaceを含む。
- マーク追従からアリーナ・Insertへ依存しない作業を先行した。次に未解決の境界挙動と残りの入口・モーションを進める。今回もprogress、阻害要因なし。保存、性能、最終clone検証は未実施。

## 2026-11-05 M1 Insert入口と境界

- i/a/I/A/o/Oを実装。o/OはBuffer::applyで空行を追加し、挿入開始地点を記録する。空・ASCII・日本語・複数行・インデント・空白だけの行で比較。
- Vim実測でInsert開始前へのBackspaceと挿入改行の結合が禁止されることを確認。旧実装は開始地点を記録せず行頭で無条件にLFを削除していたため不一致。先行回帰テストで再現後に修正。前回の誤った結合期待値はVim実測に基づいて訂正し、削除テストの削除や範囲縮小はしていない。
- 差分で空白行のIが `X  ` になり、Vimの `  X` と異なることを発見。単体回帰ケースを追加し、非空白がない場合の挿入位置を行末へ修正。
- Tab入力も差分で欠落を再現し、端末入力のKeyCode::TabとInsertの制御文字フィルタを修正。単体回帰と差分ケースを追加。画面でのTab幅展開は次の描画作業に残る。
- コーパス拡大中、Vimのwritefileによるファイル作成と内容書き込みの間で空JSONを読む競合を検出。存在だけでなく最終改行が届くまで待つよう修正。再試行によるJSONエラーの抑制はしない。
- `sh scripts/ci.sh` はexit 0。全32テスト、fmt、全target/feature clippy、ビルド、pty smoke、Vim差分47件が成功。予測どおり。
- 今回もprogress。M1のマーク追従、モーション、描画、保存、性能は残る。最終cloneの完了条件検証は未実施。

## 2026-11-05 M1位置モーション

- h/j/k/l/0/^/$/gg/Gを追加。Bufferを読む純粋な移動先関数と、Editorの位置反映を分離。Windowに希望桁を保持し、短い行を挟んだ上下移動と$の行末追従に対応。
- テストDSLは初期/期待テキスト内の | からPosを組み立てる。横移動の行端・書記素境界、全角、空行、希望桁、gg/G、gのEscapeキャンセルを17ケースで検証（3テスト関数）。先行実行は全3テスト失敗、実装後成功。
- Unicode幅0.2.3と書記素1.13.3をengineにも導入。Tabは既定8セルで上下移動先を計算。w/b/eとword_classは未実装なので基本モーション全体の項目は未完了のまま。
- 差分を113件へ増加。6種類のバッファ×11種類のモーション列を追加し、内容・カーソル・レジスタが全件一致。
- 初回clippyは末尾取得でDoubleEndedIterator::lastを指摘。next_backへ修正し、`sh scripts/ci.sh` はexit 0（ビルド、fmt、全target/feature clippy、全35テスト、pty smoke、Vim差分113件）。予測どおり。
- 今回もprogress。保存・マーク追従・折り返し/スクロール・性能・M2以降と最終clone検証は残る。阻害要因なし。

## 2026-11-05 M1単語モーション

- w/b/eとword_class(char)を実装。ひらがな・漢字・カタカナ、英数字、記号、絵文字を分類。既定分類の区間表は固定Vim 8.2.3995のソースから取得し、docs/third-party.mdとlicenses/Vim.txtに由来とライセンスを記録。
- Walkerは行ごとの書記素とクラスを保持し、隣接行へ進むときだけ読み替える。バッファ全体のString化を使わない。w/bは空行で停止し、eは空行を飛ばす。
- 先行word_motionsテストはwで移動せず失敗（exit 101）。実装後に12件のゴールデンケースが成功。文字種分類のテストも追加。
- Vim差分に空・単語・句読点・日本語・空行・Tab・Latin1・混合文字種の9バッファ×12キー列と、絵文字/日本語記号の6件を追加。計227件で内容・カーソル・レジスタ一致。
- `sh scripts/ci.sh` はexit 0。ビルド、fmt、全target/feature clippy、全37テスト、pty smoke、差分227件が成功。予測どおり。基本モーションと文字分類の項目を完了にした。
- 今回もprogress。マーク追従、x、描画の折り返しとtopline、保存、性能、M2以降は残る。最終cloneの完了条件検証は未実施。阻害要因なし。

## 2026-11-05 M1 xの書記素削除

- xで現在の拡張書記素クラスタをBuffer::apply経由で削除。LFは削除せず、空行ではversionもレジスタも変えない。行末を削除すると同じ行の直前の書記素へ戻る。
- 無名と小削除レジスタに削除文字列と文字単位の種類を記録し、番号レジスタは変えない。M2の全レジスタとRegister型の実装は残る。
- 先行deleteテスト2件は内容未変更で失敗（exit 101）、実装後成功。ASCII、日本語、結合文字、国旗、ZWJ、行末と空行を検証。
- fmt、全target/feature clippy（警告拒否）、全39テスト、ビルドがexit 0。差分267件で内容・カーソル・レジスタが一致。指定済みの国旗/ZWJ差異2件も、Vimとrust-vimの削除内容を固定した期待値で検証成功。既知の差異としての検証以外のスキップなし。
- `python3 scripts/pty-smoke.py` はexit 0。Insertによる表示、xによる消去、コマンド描画、q終了と端末属性復元を確認。
- pty追加検証の初回はEscape+xの一括送信がcrosstermでAlt-xになり画面更新せず失敗。個別打鍵を検証するため、Escape後のカーソル描画を確認してからxを送るよう変更。ttimeoutlenによる識別は未実装のまま記録し、完成扱いにしない。
- 今回もprogress。マーク追従、描画、I/O、性能、M2以降と最終clone検証は残る。阻害要因なし。

## 2026-11-05 M1マーク保持と追従基盤

- Vimのgetposで12入力を実測。文字挿入/削除では同じ行の列を保ち、o/Oの行挿入で行番号が追従する。単純なバイトアンカーと同じではないことが判明し、TransactionへMarkPolicyを追加。
- Bufferが名前付きマークをPosとして所有し、Text/Linewiseの区分でapply中に更新。更新はcloneしたマーク表に対して行い、全編集が成功したときだけテキストとversionと同時に確定する。o/OはLinewiseを渡す。
- 先行marksテストは新API未定義でexit 101。実装後は5テスト成功。文字編集・行挿入削除・行分割・不正編集・複数編集の途中失敗におけるマーク/内容/versionの原子性を検証。
- 差分ドライバに初期マークのfixture入力とa〜zの観測を追加。Vimはsetposで同じ初期マークを設定し、getposで比較する。文字挿入・x・改行・o/Oの8 fixtureが一致。
- 検証途中の1回は、実行中の旧ハーネスに対してドライバを再ビルドしたため、新しいmarksフィールドの有無が不一致になった。編集を終えてから全検証を再実行し解消。コンパイル時にテストヘルパーへの機械置換の誤りも修正した。
- 最終 `sh scripts/ci.sh` はexit 0。ビルド、fmt、全target/feature clippy、全44テスト、pty smoke、通常差分267件、マークfixture8件、指定差異2件が成功。予測どおり。
- 行結合での列補正、末尾行全体の削除、undo時のマーク復元はまだ検証・実装が必要。マーク追従全体のチェックは未完了のままとし、基盤の実装だけで完了としない。M2のキーボードからのmとマーク移動も未実装。
- 今回もprogress。描画、I/O、性能、M2以降と最終clone検証は残る。阻害要因なし。

## 2026-11-05 M1可視行の折り返し

- rv-viewの横幅打ち切りを折り返しへ置換。Window::toplineから可視領域に入る論理行だけを取得し、画面高に達した時点で走査を終了する。行自体の取得は現在Stringを返すため、非常に長い単一行の取得コストは後の性能検証で評価が必要。
- unicode-widthでセル幅を計算し、残り1セルに全角文字が入らなければ > を置いて次の画面行へ送る。幅1の端末は > に代替して進める。Tabは8桁刻みの空白へ展開し、折り返しをまたぐ。ASCII制御文字は^表記でFrameに入れ、制御シーケンスとして送らない。
- 論理カーソルを折り返し後のセルへ対応付け、Insertの右端ちょうどの挿入位置は次の行へ置く。コマンド行は別に保持する。toplineは読むだけで、自動更新と長い論理行内のスクロールは未実装。
- 先行rv-view追加5テストは全て失敗、実装後成功。vt100統合テストでは全角を含む折り返し画面の期待内容を検証し、全角文字削除後の差分と全描画の内容・カーソルが一致。初回の期待文字列は明示的に出力した空白セルを含んでおらず、画面幅・高に合わせて正確な空白込みの期待値へ訂正した。
- `sh scripts/ci.sh` はexit 0。ビルド、fmt、全target/feature clippy、全50テスト、pty smoke、通常差分267件、マークfixture8件、指定差異2件が成功。予測どおり。
- 今回もprogress。スクロールと常に可視カーソルへ追従する処理、ttimeoutlen、マーク追従の残件、ファイルI/O・性能・M2以降と最終clone検証は残る。阻害要因なし。

## 2026-11-05 M1スクロールとカーソル追従

- Windowにtop_screen_rowを追加し、先頭論理行内の非表示画面行数を保持する。toplineと合わせて長い単一行の途中も表示できる。
- rv-view::ensure_cursor_visibleで表示位置を更新し、実行ループの初回と各入力バッチ後のrender直前へ組み込んだ。render(&Editor)は変更なし。計測と描画を共通のdraw_lineへ統合し、全角・Tab・制御文字の折り返し規則を共有。
- 累積画面行をusizeへ変更。大きく離れた行へのジャンプでは対象行から表示を始め、ファイル先頭からの走査を避ける。長い単一行の文字列取得と折り返し走査のコストは後続の性能検証に残る。
- 先行viewportテスト2件はAPI未定義でexit 101、実装後成功。追加で7万画面行を持つ単一行、全角マーカー・Tab・空行を含む上下移動も検証。4テストで論理カーソルが常に本文領域に収まることを確認。
- `sh scripts/ci.sh` はexit 0。ビルド、fmt、全target/feature clippy、全54テスト、pty smoke、通常差分267件、マークfixture8件、指定差異2件が成功。予測どおり。toplineスクロールと実カーソル配置の項目を完了とした。
- 今回もprogress。ttimeoutlen、マーク追従の残件、ファイルI/Oと安全な保存、障害注入、性能、M2以降と最終clone検証は残る。阻害要因なし。

## 2026-11-05 M1ファイル変換層

- rust-vimにfileioライブラリを追加し、encoding_rs 0.8.44でUTF-8/CP932/EUC-JPを厳密復号、Latin1へフォールバックするdecodeと、表現不能文字をエラーにするencodeを実装。実ファイルI/OとEvent/Effectへの接続は次の作業。
- LF/CRLFを検出して内部LFに揃え、最終改行1つとUTF-8 BOMをFileOptionsへ分離し、encode時に復元する。混在改行とCRだけのファイルがUnixになることをVim 8.2のptyで実測。具体的な決定はdecisionsに記録。
- 先行codecテストはAPI未定義でexit 101、実装後に基本8件が成功。CP932重複マッピング、EUC-JPへのフォールバック、Latin1のC1文字、再エンコード不能文字も検証。
- 全1・2バイト入力65,792通りの追加検証で [0xf0,0x40] が復号成功・再エンコード失敗なのに警告falseとなる不具合を発見。codec単体と続くCIで同じ失敗が出たため再試行を止めて確認し、is_ok_andがErrをfalseにしていたことを診断。Errを警告trueへ変更し、全件成功。
- 最終 `sh scripts/ci.sh` はexit 0。ビルド、fmt、全target/feature clippy、全63テスト、pty smoke、通常差分267件、マークfixture8件、指定差異2件が成功。APIの先行失敗→成功の予測どおり。変換層の境界ケースで見つかった警告漏れも修正済み。
- FileLoaded/FileSaved、Bufferへの形式保持、画面上の警告とw!の制御、安全な実ファイル保存はまだ未実装。変換関数だけでファイルI/O全体の完了とはしない。fileformat/最終改行のチェックも実際の読込保存へ接続するまで残す。
- 今回もprogress。ttimeoutlen、マーク追従の残件、ファイルI/Oと保存・障害注入・性能、M2以降と最終clone検証は残る。阻害要因なし。

## 2026-11-05 M1実ファイル読み込み

- FileOptions等をrv-coreのI/Oなしの中立型へ移し、実行ファイル側codecから再公開。Loaded/FileMeta/IoErrorとRequestId、Effect::LoadFile/Event::FileLoadedを追加。
- 実行ファイルが起動パスをワーカーへ渡し、std::fs::Fileで読み込んで既存codecで復号し、同じイベントチャネルへFileLoadedを返す。読み込み前後のハンドルmetadata（mtime/サイズ）を照合。NotFoundは空の新規ファイル、それ以外はエラー。
- エンジンは要求IDの一致を確認して結果を適用し、古い通知を無視。保留した入力を読み込み後に実行し、失敗時は既存内容を保持。パス・形式・最終改行・mtime/サイズ・往復警告をBufferIdに関連付けて保持し、警告やエラーをメッセージ行へ出す。
- 先行engine loadテストはAPI未定義でexit 101、実装後に3件成功。入力が失われないこと、古い結果の無視、失敗時の内容保持、形式と警告の編集後保持を検証。実ファイル2テストとワーカー配送1テストも追加。
- scripts/pty-load.pyでUTF-8/CRLFとCP932の日本語ファイルを実際に開き、画面への表示、元バイト列と端末属性の保持を確認。CIスクリプトにも組み込んだ。
- 最終 `sh scripts/ci.sh` はexit 0。ビルド、fmt、全target/feature clippy、全69テスト、pty smoke/pty load、通常差分267件、マークfixture8件、指定差異2件が成功。予測どおり。
- 書き込み、:w/:w!と未保存変更の終了制御、mtime/サイズの保存前照合、障害注入は未実装。形式復元のcodecと読込時の保持は検証済みだが、fileformat/最終改行の保存往復チェックは実ファイル保存へ接続するまで閉じない。
- 今回もprogress。安全な保存、ttimeoutlen、マーク追従の残件、性能、M2以降と最終clone検証は残る。阻害要因なし。

## 2026-11-05 M1通常ファイルの原子的保存

- rv-coreにWriteOptions/SavedMetaを追加。実行ファイル側にsave_file/save_file_with_hookを実装し、スナップショットを符号化して同じディレクトリのtempfileへ書く。fsync、既存権限継承、rename、親ディレクトリfsyncの順で保存。
- シンボリックリンクは実体を解決し、リンク自体を残す。未作成の実体を指すリンクも検証。mtime/サイズは準備前とrename前に照合し、外部変更はforceなしで拒否する。往復警告と符号化エラーも書き込み前に拒否。
- 先行saveテストはAPI未定義でexit 101、実装後成功。合計8テストでCRLF/最終改行、権限0640、保存後metadata、外部変更、force、シンボリックリンク、警告と表現不能文字を検証。
- エラー注入ではrename前の4段階で元内容と一時ファイルの後片付けを確認。SIGKILL検証は子テストプロセスがTempCreated/DataWritten/DataSynced/PermissionsCopied/Renamed/DirectorySyncedに達したことを通知し、親がkillする。6段階で保存先が完全な旧内容または完全な新内容となることを確認。
- 最終 `sh scripts/ci.sh` はexit 0。ビルド、fmt、全target/feature clippy、全77テスト、pty smoke/load、通常差分267件、マークfixture8件、指定差異2件が成功。予測どおり。
- DEFERRED: ハードリンクと書き込み不能ディレクトリのバックアップ付き直接書き込みは未実装。コードのTODOとdecisionsに記録。現時点でハードリンクは拒否してリンクを誤って切らないことをテストした。直接書き込み経路が揃うまで障害注入ハーネス全体とM1通過条件のチェックは閉じない。
- Effect::SaveFile/Event::FileSavedと:w/:w!への接続も次の作業。backendの検証だけで編集から保存まで完成とは扱わない。ttimeoutlen、マーク追従の残件、性能、M2以降と最終clone検証も残る。今回もprogress、阻害要因なし。

## 2026-11-05 M1保存イベントとコマンド接続

- SaveFile/FileSavedを追加し、ワーカーから既存の原子的保存を実行する。SnapshotとWriteOptionsは要求時点で固定。要求IDとversionで結果を照合し、保存後のmtime/サイズ・形式と保存済みversionを更新する。
- 保存中の編集は受け付け、新しいversionをclean扱いにしない。失敗時は内容とmodifiedを保持。qは未保存変更で拒否、q!は明示破棄、wqは成功後かつ追加編集がなければ終了する。既存のpty-smokeもq拒否の確認を追加してからq!で終了する形へ強化。
- M1の仮の入口としてw/w!/qに加えwq/wq!とパス引数を接続した。正式Exパーサは未実装。Vim実測で別名へのwは元の名前とmodifiedを維持すると確認し、その回帰テストを追加。未編集の新規空バッファを0バイトで保存する扱いも実測から追加。
- 先行saveテストはAPI未定義でexit 101、実装後成功。6テストでスナップショット、保存中の編集、失敗/成功、無名とforce、別名書き出し、古い通知、未編集空バッファを検証。
- scripts/pty-save.pyをCIへ追加。UTF-8/CRLF・最終改行なし・CP932を実際に開いて編集し、wqで保存したバイト列と端末属性を確認。外部変更でwが拒否され、元の外部変更が残り、wq!で明示上書きできるケースも成功。
- 最終 `sh scripts/ci.sh` はexit 0。ビルド、fmt、全target/feature clippy、全83テスト、pty smoke/load/save、通常差分267件、マークfixture8件、指定差異2件が成功。予測どおり。
- ハードリンクと書き込み不能ディレクトリのバックアップ付き直接書き込み、全保存経路での障害注入、ttimeoutlen、マーク追従の残件、性能、M2以降は未完了。最終cloneの完了条件検証も未実施。今回もprogress、阻害要因なし。

## 2026-11-05 M1 ttimeoutlenと端末入力

- Event::TerminalKeyとKey::Altを追加。端末EscapeはSetTimerを返して保留し、Timerで確定、期限前の後続キーをAltへ分類する。確定済みEvent::Keyは従来どおり即時に処理する。
- crosstermのAlt修飾付きキーを保持してエンジンへ渡す。Alt文字に加えてEnter/Tab/Backspace/Escapeを正規化。重複Escapeと古いTimerの扱いも実装。待機は既存のワーカー・イベントチャネルを使い、handleは同期・I/Oなしを維持。
- 先行escapeテストはAPI未定義でexit 101、実装後成功。6テストで期限待ち中のリサイズ処理、Alt合成、期限後のNormal操作、重複Escape、設定値、Alt制御キーを検証。
- 初期実装の仮の100msは採用せず、Vim 8.2のオプション実測[-1,1000,0]に基づきttimeoutlen未指定は1000msのtimeoutlenへ従うようにした。設定APIはあるが:setはM3で接続する。
- scripts/pty-key.pyをCIへ追加。Alt-xでInsertを保ち、単独Escapeの確定後にxで削除し、wqで期待どおりA＋LFが保存されることを確認。端末属性も復元した。
- 最終 `sh scripts/ci.sh` はexit 0。ビルド、fmt、全target/feature clippy、全89テスト、pty smoke/load/save/key、通常差分267件、マークfixture8件、指定差異2件が成功。予測どおり。
- バックアップ付き直接書き込みと全保存経路の障害注入、マーク追従の残件、性能、M2以降と最終clone検証は未完了。今回もprogress、阻害要因なし。

## 2026-11-05 M1バックアップ付き直接書き込み

- ハードリンクがある保存先は元のinodeへ直接書き込み、全リンクから新内容が見えるようにした。親ディレクトリへ一時ファイルを作れず、既存ファイルがある場合も同じ経路へフォールバックする。原子的保存の既存6段階とそのテストは維持。
- 専用の `.rust-vim-backup-*` ディレクトリに旧バイト列の独立コピーと復元先の生パスを置き、両ファイル・ディレクトリ・その親を同期してからtruncateする。通常エラーは同じinodeへ復元し、復元も失敗した場合はバックアップを保持して場所を報告する。正常終了後は削除し、親を同期する。
- 先行のhardlink成功・inode保持テストは従来の拒否エラーで失敗（exit 101）。新しい保存段階を使う先行テストもAPI未定義でexit 101。実装後は成功。最初のSIGKILL検証でバックアップディレクトリの権限が0775となることを検出し、tempfileのBuilderへ0700を明示する修正で解消した。予測どおり機能の先行失敗→成功を確認。
- 追加3テストで、6段階の通常エラー時の復元、バックアップ中の外部変更拒否、ハードリンク/書き込み不能ディレクトリそれぞれの成功と7段階のSIGKILL（計14回）を検証。truncate後と途中書き込みでは保存先が空/部分内容でも、同期済みバックアップに完全な旧バイト列と復元先が残ることを明示的に確認した。
- `sh scripts/ci.sh` はexit 0。ビルド、fmt、全target/feature clippy、全92テスト、pty smoke/load/save/key、通常差分267件、マークfixture8件、指定差異2件が成功。`docker build -t rust-vim-ci .` とDocker内の `cargo test -p rust-vim --test direct_save --test save --locked` もexit 0（11テスト）。rootから権限テスト全体をUID/GID 65534へ切り替える経路も実行した。
- バックアップ付き直接書き込みの項目は完了。DEFERRED: 残ったバックアップの検出・復元UIは未接続であり、コードのTODOとdecisionsに記録した。保存先パスの常時完全性と直接書き込みの矛盾は未解決なので、障害注入ハーネス・M1通過条件は未完了のまま。新しいバックアップ保全テストだけを根拠に通過扱いへ変えない。
- 変更8ファイルのうちRust4ファイルはテスト/静的検査を実行、状態・設計文書4ファイルは差分監査。TODO 1件とDEFERRED残件は一致。今回もprogress。マーク追従の残件、性能、M2以降、最新cloneによる完了条件の検証は未完了。人の確認待ちは従来のCI3項目だけで追加なし。

## 2026-11-05 M1マーク追従の境界

- Vim 8.2でJ/gJ/3J、末尾行・全行削除、複数行の文字単位削除の内容とマークを実測。既存のTextは中間行のマークを消さず、末尾行のマーク列へ開始列を足していなかった。Linewiseはバイト範囲から削除行を推定するため末尾行を無効化せず、空行のoとOも区別できなかった。影響はマークの座標であり、保存済みテキストの破損はない。rgで更新箇所を確認し、原因はBuffer::applyの1箇所に限定された。
- 先行coreテスト2件とengineテスト1件は期待どおり失敗（exit 101）。Textの中間行無効化と末尾行の列調整を修正し、Join方針を追加した。Joinは隣接2行を結合するEditごとにインデント/区切りを反映する。Linewiseへ変更前の行位置・削除行数・挿入行数を明示し、Transaction全体に1回適用する。o/Oは異なる行位置を渡す。
- 新しいMarkPolicy APIを使う先行テストも未定義で失敗し、実装後成功。移行時に末尾行削除テストへ先頭行at=0を誤って渡し、先頭マークが消える失敗を検出。期待値は変えずat=1へ直し、元の先行テストを含む11件のcoreマークテストが成功した。行数メタデータが不正な場合の原子性と、複数Editでの二重調整防止も確認。
- 新しいmark-driverでcoreのTransactionを適用し、VimへJ/gJ/3J・dd/dG・複数行Visual削除・o/Oを端末経由で送る63ケースで内容と全名前付きマークが一致。これはcore更新方針の検証であり、M2の文法・レジスタ・undoの実装を完了扱いにはしない。
- ハーネスで内部テキストの末尾LFをVimが形式情報として取り除き、空の論理行を失うことを発見。Vim用ファイルと内部テキストの入力を分離して修正した。最初は空の初期値にもLFを足したため、Vimの空状態が変わってddでマークが無効になる不一致が出た。0バイトの初期値は0バイトで渡すよう訂正。Vimの-c上限も初期マーク設定を1コマンドへまとめて解消した。
- `sh scripts/ci.sh` はexit 0。ビルド、fmt、全target/feature clippy、全99テスト、pty smoke/load/save/key、通常差分267件、マークfixture20件、指定差異2件、新規マークTransaction差分63件が成功。先行失敗→成功の予測どおり。versionとマーク追従のM1チェックを完了とした。
- 変更12ファイル（Rust5、Python2、シェル1、設計/状態文書4）をテスト実行または差分監査で確認。今回追加のTODOは0件。undo時のマーク復元とユーザー向けマーク操作は計画どおりM2の項目で扱う。
- 今回もprogress。M1の性能計測、直接書き込みのバックアップ検出・復元と障害注入通過条件、M2以降、最新cloneによる完了条件の検証は未完了。許可された人の確認待ちは従来のCI3項目だけ。

## 2026-11-06 M1性能計測器と初回診断

- 実releaseバイナリを80×24のptyで起動し、起動・ロード完了の描画・物理キー入力から描画完了までを計測するscripts/performance.pyを追加。100,000,000バイトのASCII複数行・Unicode複数行・単一行を生成し、各先頭/末尾で入力する全10条件を固定した。各サンプルのナノ秒値とnearest-rank p99、最大値をJSONへ記録する。
- Python先行テストは実装ファイル不在でexit 1、Criterion先行ビルドはbench target不在でexit 101。実装後に集計/p99・厳密な閾値・全条件100件以上の要求・測定ファイルのサイズ/UTF-8整合の4テストが成功した。予測どおり。性能ゲートは平均値で判定せず、全条件と100件以上がそろわなければ成功しない。
- Criterion 0.5.1を開発依存へ追加し、同じ計測器の個別実測時間だけをiter_customへ渡す。scripts/bench.shは正式測定とCriterionを両方実行し、いずれかが失敗すれば非ゼロで終わる。夜間ワークフローも同じコマンドで実行し、生データとCriterion出力を失敗時も保存するよう作成した。外部への実行・送信は行っていない。
- 最初の診断は計測器の終了処理が未確定Escapeの最初の描画だけを待って:q!をInsertへ送ってしまい、終了待ちでタイムアウト。既定タイマー確定後の描画も待つよう修正した。`sh scripts/bench.sh --diagnostic` はexit 0。全10条件の各2件、Criterionの全10条件の--test、正常終了・termios復元を通した。これは正式な統計計測や性能ゲートの代替ではない。
- 生データはdocs/performance-baseline.json、条件と再現手順はdocs/performance.mdへ保存。各2件の最大は起動2.364 ms、100 MBを開く時間はASCII156.769 ms・Unicode200.702 ms・単一行284.654 ms。複数行の入力は0.197〜0.269 ms、単一行は先頭333.976 ms・末尾11,052.218 ms。正式100件以上は未実施で、単一行の16 ms目標は明白に未達。数値目標・対象ケースは緩和しない。
- 単一行が2回の診断で遅かったため、盲目的な再実行を止めて同じreleaseライブラリの処理を分けた。一時計測で行全体のString化51.472 ms、末尾の1文字挿入1,311.578 ms、表示位置計算3,517.807 ms、描画3,419.055 ms。コピーだけで16 msを超え、末尾では幅/書記素の全走査が重なることを切り分けた。次はここを改善する。
- `sh scripts/ci.sh` はexit 0。ビルド、fmt、全target/feature clippy、全99 Rustテスト、pty smoke/load/save/key、通常差分267件、マークfixture20件、指定差異2件、マークTransaction差分63件、追加Python4テストが成功。`cargo bench --workspace --all-features --no-run --locked`、`sh -n scripts/bench.sh` も成功。
- 変更12ファイルをコンパイル・診断の実行・JSON検証・差分監査で確認。DEFERREDは単一行最適化と正式測定で、performance.mdのTODO 1件と一致。夜間ワークフローは静的に確認しただけで、正式コマンドのローカル通過もまだないため、人の確認待ちへの移動もチェックの完了もしていない。
- 今回もprogress。M1の性能チェック、保存バックアップの検出・復元と障害注入通過条件、M2以降と最新cloneによる最終検証は未完了。許可された人の確認待ちは従来のCI3項目だけ。

## 2026-11-06 M1借用Lineと書記素の近傍アクセス

- coreにropeyのRopeSliceをprivate fieldへ隠した借用Lineを追加。line_contentはLFを除き、長さ・文字・チャンク・書記素と前後の境界を返す。通常の書記素はCow::Borrowed、複数チャンクをまたぐ書記素だけを所有文字列にする。GraphemeCursorのPreContext/PrevChunk/NextChunkへ必要な実チャンクを渡し、固定の文脈長でUnicode規則を近似しない。
- 先行coreテストはline_contentが非公開でexit 101。実装途中の位置変換移行で編集スクリプトの置換範囲を誤り、grapheme_to_posへfloor_posの式が入ったコンパイルエラーを検出。既存のAPIと期待値を維持して修正し、先行4テストと既存の位置変換・マーク・バッファテストが成功。チャンクをまたぐ結合文字、国旗、ZWJ、Indic、編集で分割したropeをString::grapheme_indicesの独立オラクルと比較した。ASCIIの借用と、複数チャンクをまたぐ1クラスタの所有も確認。
- engineのInsert入口・Backspace・Escape・x・水平移動を近傍の書記素APIへ切り替えた。水平移動時に行全体の書記素配列や表示桁を作らず、希望桁は上下移動で初めて必要なときに計算する。viewも借用行で読み、表示用文字列は通常の書記素を借用する。チャンクをまたぐ長い結合文字、Tab、全角文字の実描画テストを追加。
- rv-viewからrv-coreへの直接依存を追加。cargo treeで下向きの依存だけであることを確認。ropeyの型・可変アクセスは外へ公開せず、全変更は引き続きBuffer::applyを通す。所有Stringが必要な既存のline() APIは維持した。
- releaseビルド後に同じ10条件×2件の実pty診断を実行（exit 0）。単一行先頭の入力最大値は333.976 msから0.551 msへ短縮。単一行末尾は8,671.064 msで未達。全生データをdocs/performance-borrowed-lines.jsonに保存。測定条件と100件以上の正式ゲートは変更していない。
- 処理分離の1回の診断では、借用行取得0.003 ms、先頭での挿入0.021 ms、末尾移動0.002 ms、末尾での挿入0.005 ms。先頭の表示位置計算0.003 ms/描画0.157 msまで短縮した。一方、末尾の表示位置計算4,397.898 ms/描画4,165.223 msは全文の幅走査が残り、各文字を走査するコスト自体は前より増えた。次はここを索引から処理する。先頭の改善だけで最適化全体を完成扱いにしない。
- `sh scripts/ci.sh` はexit 0。ビルド、fmt、全target/feature clippy、全104 Rustテスト、pty smoke/load/save/key、通常差分267件、マークfixture20件、指定差異2件、マークTransaction差分63件、Python4テストが成功。予測どおり先行API失敗→成功し、既存のUnicode・モーション・描画の挙動を維持。
- 変更16ファイル（Rust9、manifest/lock2、設計/状態/測定文書5）を実行・JSON検証・差分監査で確認。残件は行内表示位置索引と正式測定で、rv-view::layout::measureのTODO 1件へ記録。performance.mdの重複TODOはこのコード上の記録へ移した。
- 今回もprogress。M1の性能チェック、保存バックアップの検出・復元と障害注入通過条件、M2以降、最新cloneの完了条件検証は未完了。人の確認待ちは従来のCI3項目だけ。

## 2026-11-06 M1行内表示索引と性能ゲート

- rv-viewにRendererを追加し、1024バイト程度ごとのバイト位置・表示行/列・Tab用論理桁を保持する。先頭から再走査せずcheckpointから描画を再開する。実行ループは同じRendererを再利用し、Frameの複製へ索引を含めない。従来の走査関数は同じglyph処理を使う入口として残した。
- Snapshotの共有テキストをO(1)で照合し、Bufferが直前1版の変更開始位置を提供する。既知の直前版なら変更直前の書記素より前を残し、後続行を無効化。文書・幅変更、追跡できない複数Transactionでは再構築する。短い行はキャッシュせず、全ての行に索引を持つ増大を避ける。
- 先行テストはSnapshot/Buffer API・Renderer未定義でexit 101。実装後は、古い文書との共有判定、複数編集・不正Transactionでの原子性、末尾編集で前半の索引を保つこと、Unicode・Tab・制御文字・行挿入・編集・幅1を含むリサイズ・文書切替・一括編集後の画面/viewportが従来の走査版と一致するテストが成功。初回clippyはcollapsible_ifを検出し、条件をまとめて修正した。予測どおり先行失敗→成功。
- `sh scripts/bench.sh` はexit 0。release・全featureで全10条件×100件（計1000件）の実pty性能ゲートとCriterionの全10条件の統計測定を通した。起動の最大2.993410 ms、100 MB読み込みの最大はASCII166.304728 ms・Unicode219.109637 ms・単一行196.085116 ms。入力p99は全条件で最大0.714499 ms、単一行末尾0.354609 ms（最大0.358687 ms）。16 ms、30 ms、1秒の目標を全て満たす。
- Criterionの推定平均は起動1.726897 ms、読み込み167.979076〜209.725449 ms、入力0.171744〜0.556164 ms（単一行末尾0.318450 ms）。平均値は傾向用にとどめ、成功判定は個別100件のp99/最大値で行った。全個別値とCriterion平均の信頼区間をdocs/performance-indexed.jsonへ保存。
- 初回の未索引位置や幅変更等では索引構築の走査が必要。既存の性能計測定義は位置の準備後の入力であり、その条件を変えずに測定した。全操作の初回応答時間の証拠に広げない。最新cloneでの最終性能検証はM5までの実装後に実行する。
- `sh scripts/ci.sh` はexit 0。ビルド、fmt、全target/feature clippy、全108 Rustテスト（ignore 0）、pty smoke/load/save/key、通常差分267件、マークfixture20件、指定差異2件、マークTransaction差分63件、Python4テストが成功。
- M1のcriterion計測と100 MB読み込みの通過条件を完了。夜間性能実行は既存ワークフローと同じローカルコマンドが成功したため、実際のCI実行だけhuman-verificationへ追加した。リリース前の同名チェックはM5後の最新cloneで検証するまで未完了とした。
- 変更14ファイル（Rust7、設計/状態/測定文書7）をテスト・実pty・統計測定・JSON検証・差分監査で確認。行内表示索引のTODOは実装と測定で解決したため削除し、今回追加のTODOは0件。保存バックアップの残件は従来のコードとdecisionsの記録を維持。
- 今回もprogress。M1の保存バックアップ検出・復元と障害注入通過条件、M2以降、最新cloneによる完了条件の検証は未完了。人の確認待ちは許可されたCI3項目と夜間性能実行1項目。

## 2026-11-06 M1中断保存の検出・復元と通過監査

- バックアップへ同期済みready記録（device/inode/長さ/FNV-1a）とプロセスロックを追加。元データ・記録・ディレクトリを同期してから保存先を破壊し、保存先のfsync後にreadyを先に外してから後片付けする。使用中・複数候補・所有者/種別不正・破損・外部変更・inode置換では上書きしない。旧形式は元データの場所を通知して保持する。
- load_fileは有効な中断保存を見つけたら、部分内容ではなく完全な保存前データとRecoveryInfoを返す。エンジンは未保存として扱い、通常qと元ファイルへのw!を拒否する。仮の:recoverはRecoverFileをワーカーへ出し、FileSavedで完了する。生バイト列を同じinodeへ復元し、追加編集や往復警告を失わない。未保存編集のジャーナルはM4のまま。
- 先行engine/backendテストはRecoveryInfo/RecoverFile/RecoveryStage等の未定義でexit 101、実装後成功。Loaded初期化の一括移行でEvent::FileLoadedや関数本体まで誤挿入し、2回のコンパイル失敗後に置換範囲とインデントを調べ、Loadedの初期化だけへ修正した。既存の期待値は変更していない。
- 実pty検証の最初の失敗は、差分描画で保持された「未」をANSI除去だけでは観測できない計測器の問題。画面モデルへ変更して全文のメッセージを検証した。その後、復元後にメッセージが残って編集カーソルが下端へ出る既存の共通不具合を再現。先行engine回帰テストを失敗させ、キー処理でメッセージを閉じる1行の修正後に成功。実ptyで検出→q拒否→recover→編集→wq、CRLFとリンク・termios保持を確認した。
- 原子的保存6段階と、直接書き込み10段階（rollbackを含む）で子プロセスの到達通知を待ってSIGKILLする。既存の旧/新完全性と直接経路の部分状態のassertは維持し、ハードリンク・書き込み不能ディレクトリの両方で復元を追加した。復元の5段階も再強制終了し、元バイト列が完全に残って同じinodeへ戻ることを確認。外部変更、inode置換、同じ長さのバックアップ破損、使用中、symlink/同一ディレクトリのhardlink別名、旧形式の拒否も検証。
- データ保全の解釈は設計のバックアップ付き直接書き込みに合わせて明確化した。直接経路で元パスが常に原子的に見えるとは保証せず、完全な元データを同期保持して復元する。原子rename経路の元パス完全性は維持。元の指示・目標数値・テスト下限や既存の強制終了assertは変えず、復元の検証を追加した。詳細・検出範囲・形式はrecovery.md/decisionsに記録。
- `sh scripts/ci.sh` はexit 0。fmt、全target/feature clippy、ビルド、全118 Rustテスト（ignore 0）、復元を含むpty、通常差分267件、マークfixture20件、指定差異2件、マークTransaction差分63件、Python4テストが成功。API失敗→成功の予測どおり。
- `docker build -t rust-vim-ci .` とDocker内の `cargo test -p rust-vim --test direct_save --test recovery --locked` もexit 0（10テスト）。rootからUID/GID 65534で実行する実権限フォールバック・復元の経路も通過し、skipしていない。
- 読み込みへバックアップ探索を加えたため `sh scripts/bench.sh` を再実行してexit 0。10条件×100件とCriterionの全10条件を通過。起動最大2.744832 ms、100 MB読み込み最大218.678406 ms、入力最大p99 0.564538 ms（単一行末尾0.314800 ms）。全生データと統計はperformance-recovery.jsonへ保存。
- M1横断監査: cargo tree --workspace --depth 1で依存方向と循環なしを確認。rgでengine/viewにfs/io/process・tokio・ropeyの依存がないことを確認。I/Oとロックは実行ファイルの境界、Bufferの変更はapply経由、ropey型はcore内、handleは同期のまま。M1の未チェックはhuman-verificationの夜間性能CI実行だけ。障害注入の2項目を検証済みにしてM1のローカル通過条件を閉じた。
- 変更23ファイル（Rust15、Python1、文書/測定7）をテスト・実pty・Docker・性能測定・差分監査で確認。検出/復元のTODOは実装と検証で解決し、今回のTODO残件0。M2〜M5、未保存編集のジャーナル、最新cloneの完了条件検証は未完了。人の確認待ちは従来の許可された4項目だけ。

## 2026-11-06 M2入力キューとインクリメンタル解析

- load_keysとpending_gを廃止し、Typed/Mapped/Macro/Scriptとremapを保持する単一VecDequeを導入。Event::Key、端末タイムアウトの解決結果、Event::Input、prepend_keysから同じ処理経路を使う。読み込み中は消費せず、完了後に同じ出所のまま配送。Quitで末尾を破棄し、読み込み成功では途中のパーサ状態をリセットする。
- Parse::NeedMore/Invalid/Done(Command)を返すParserを追加。レジスタ・前後のカウント・d/c/y・モーション・dd/cc/yy・6テキストオブジェクトをデータへ解析。無効入力/Escape/完了で状態を捨て、カウントの省略と明示を区別する。Vimソースの上限999,999,999で桁追加と積を飽和させる。
- 既存モーションのカウント、絶対行のgg/G、複数行の$、一括Transactionのカウント付きxを接続した。削除レジスタは全削除文字列を保持し、改行を越えない。移動は境界で反復を止め、上下移動は目標行へ直接移る。通常キーの配送に中間Vecを作らない。
- 先行parser/inputテストは新型・API未定義でexit 101。最初の実装は大きなカウントでu32の桁追加がoverflowし、飽和演算へ修正。追加countsテストのStringの型推論エラーは型を明示して修正した。テストの期待値は弱めていない。
- 初回CIは追加差分の最終行2$で失敗。Vimのnv_dollar/cursor_downを読んで、最終行では正の下移動が失敗するが希望桁Endは残ると確定。先行回帰テストをexit 101で失敗させ、2$と境界のj/kを修正後に成功。追加した90件の全状態差分（テキスト/カーソル/レジスタ/マーク）は個別実行でexit 0。
- DEFERRED: operator/テキストオブジェクト/名前付きレジスタ/put/repeat/カウント付きInsertは解析のみ。実行はinput.rsのTODO 1件と次の作業へ記録し、未実装の実行はメッセージを表示する。Exのカウント由来の範囲はM3。解析3項目だけをチェックし、カウント掛け算の編集例・各実行機能・M2通過条件は未チェックのまま。
- 再実行した `sh scripts/ci.sh` はexit 0。ビルド、fmt、全target/feature clippy、全131 Rustテスト（ignore 0）、復元を含むpty、通常差分357件、マークfixture20件、指定差異2件、マークTransaction差分63件、Python4テストが成功。API未定義→実装後成功の予測どおり。新規Rustテストはparser5・input4・counts4の13件。
- 変更14ファイル（Rust9、Python1、文書4）を実行または文書差分監査で確認。Rust9件はengine/全workspaceテスト、Pythonは全CIで実行、文書4件は設計・テスト結果・未チェック残件との整合とgit diff --checkで確認した。今回のTODO 1件は上記DEFERREDと一致し、UNVERIFIED残件0。入力キューのmetadataは保持のみで、マッピング展開自体の完成は主張しない。
- 今回もprogress、goal全体はPARTIAL。M2以降と最新cloneの完了条件検証は未完了。今回の変更では性能ゲートを再計測していない。直近のM1正式計測は起動最大2.744832 ms、100 MB読み込み最大218.678406 ms、入力最大p99 0.564538 msで、リリース時は改めて最新cloneから測る。人の確認待ちは従来の許可された4項目のみ。

## 2026-11-06 M2行単位編集・レジスタ・貼り付け

- 直前のgoal turnは581410bで入力キュー/パーサを実装・検証したためprogress。今回はdd/cc/yy、p/Pとレジスタ記録を接続した。各編集をBuffer::applyの1 Transactionへまとめ、ヤンクはカーソル/versionを変えない。ccは先頭の行とマークを保持して後続行だけを削除する。
- Register/RegisterKindと型付きマップを導入。無名は直前の格納先の別名とし、0、1〜9、小削除-、名前付きと大文字のCharwise/Linewise追記、ブラックホールを共通記録層で扱う。既存xもこの経路へ通す。registers()は観測時に従来の文字列形式を導出し、内部に同じ値の複製を置かない。set_registerはLinewiseの末尾LFを正規化し、名前付き値の事前設定で無名の参照先を変えない。
- Charwise/Linewiseのp/Pはカウントと名前付き・番号・無名の読み取りに対応。行単位は最初の挿入行の非空白へ、1行の文字単位は最後の挿入書記素へ、改行を含む文字単位は先頭の挿入文字へカーソルを置く。行境界を越える場合もNormalの行末制限を適用する。
- 先行registers/line_operatorsテストはRegister API未定義/未実装の編集でexit 101、実装後成功。追加のset_registerテストは無名の別名が変わって失敗し、参照先を復元・Linewiseを正規化して成功。setter変更時に編集スクリプトがRustの改行リテラルを実改行へ変えてコンパイル失敗したため、エスケープを修正して再実行した。既存の期待値は弱めていない。
- 初回の行編集差分は空バッファの2yyで不一致。nv_lineop/cursor_downの失敗を読んで、最終行でcount>1ならオペレータ自体を実行しないと特定。先行回帰テストがInsert/Normalの不一致でexit 101となった後に修正して成功。最終行以外からの過大カウントは末尾まで実行する。
- 改行から始まるCharwise貼り付けのカーソルが行末外へ出る回帰テストを先に追加し、exit 101で失敗させた。Normal位置へ補正し、Transactionのcursor_afterも先に計算して成功。新しい差分ハーネスはVim側をsetregで準備し、エンジン側は同じJSONをset_registerへ渡す。改行・制御文字をエスケープした文字列を-cで渡し、キーは引き続きptyで個別打鍵する。
- 追加の行編集160件とマーク追従14件、事前レジスタを使った貼り付け36件の全状態差分を個別実行してexit 0。空行・末尾行・Unicode・カウント・名前付き・明示した無名・番号・大文字追記・ブラックホールを含む。
- DEFERRED残件はinput.rsのモーション/テキストオブジェクトのオペレータ・repeat・カウント付きInsert、put.rsのBlockwise貼り付け、register.rsのBlockwise追記とクリップボード（TODO計4件）。読み取り専用値の導出も後続。無名・番号・小削除・ブラックホールだけをチェックし、名前付きの全種類の追記と3種類の貼り付け、オペレータ全体、MotionResult、M2通過条件は未チェックのまま。
- `sh scripts/ci.sh` はexit 0。最後の監査でddのTransaction::cursor_afterを削除後の非空白位置へ揃えたため全CIを再実行し、再びexit 0。ビルド、fmt、全target/feature clippy、全145 Rustテスト（ignore 0）、復元を含むpty、通常差分517件、マークfixture34件、事前レジスタfixture36件、指定差異2件、マークTransaction差分63件、Python4テストが成功。新規Rustテストはregisters7・line_operators7の14件。API失敗→実装成功の予測どおり。
- 変更14ファイル（Rust9、Python1、文書4）を実行または文書差分監査で確認。Rust9件はengine/全workspaceテストと差分ドライバ、Pythonは全CIで実行し、文書4件は設計・実測・残件の整合とgit diff --checkで監査した。TODO 4件は上記DEFERREDへ対応し、UNVERIFIED残件0。新しい外部依存やI/Oはengineへ追加していない。
- 今回もprogress、goal全体はPARTIAL。M2〜M5と最新cloneの完了条件検証は未完了。今回の性能再計測はなく、直近のM1正式計測（起動最大2.744832 ms、100 MB読み込み最大218.678406 ms、入力最大p99 0.564538 ms）は今回の新しい編集コマンドの性能を証明しない。最終リリースでは最新cloneから改めて計測する。人の確認待ちは従来の許可された4項目のみ。

## 2026-11-06 M2モーションを伴うオペレータ

- 直前のgoal turnは1706aedで行単位編集・型付きレジスタ・p/Pを実装し検証したためprogress。今回は不変Bufferを読むresolve_operator_motionとMotionResult/MotionKindを追加。Exclusive/Inclusive/Linewiseの範囲を位置順に正規化し、h/l/0/^/$/w/b/e/j/k/gg/Gのd/c/yへ接続した。行単位範囲は既存の共通処理へ通し、文字単位範囲は借用行のチャンクから選択部分だけを抽出して1 Transactionにする。
- 2d3wの掛け算、cwの初回だけ現在の単語末尾で止まる規則、最後のdwカウントは行末で止まる規則、複数行Exclusiveの行頭終端の短縮とLinewiseへの変換を実装した。逆向きヤンクのカーソル、上下移動の希望桁も扱う。純粋な範囲APIで共有snapshotが変わらないことを検証。設計のwdwの出力誤記をpty実測のfoo+空白1つへ直した。
- 先行operator_motionsは新型/API未定義でexit 101、実装後成功。最初の単語走査でEOFの仮想位置を追加する編集がstepの行境界判定にも当たり、存在しない行へ進むpanicを検出。末尾空行の先行回帰テストを失敗させ、EOFを越える条件だけを戻して成功。差分ドライバが失敗した際も初期文書・キー列・終了コードを表示するようにした。
- bの境界を最初は各カウントの呼び出しとして近似したが、差分とbck_word/skip_charsの読み直しで誤りを特定。開始時点で後退できない場合は取消し、単語または空白の走査中に先頭へ到達した場合は余ったカウントを捨てて成功する。最初の空行で次のカウントを始める場合は失敗し、カーソル移動だけを残す。l9ybの「未設定」の初期期待値は実測なしの誤った仮定だったため、実測のa/Charwiseへ訂正し、j2cbの失敗も別のassertで追加した。期待を緩めたり比較項目を省いたりしていない。
- lcjXの差分で、変更に失敗した後のNormal Xが未実装であることを検出。ケースを削除・変更せず、先行テストを失敗させてXをDelete+Leftへ解析する機能を追加した。またlyggの同じ行での逆向きヤンクと、非空バッファ内の空行に対するinclusive変更の空Charwise記録を、実測と失敗する回帰テストから修正した。
- 追加744件を独立したptyで診断し、最終的に744/744一致。追加マークfixture16件と表示桁fixture2件も一致。各ケースの打鍵間隔・起動引数・内容/カーソル/レジスタ/マークの比較を維持し、一時的な診断だけ4スレッドで並行実行した。正式なCIコーパスは従来どおり直列実行する。
- 最初の全CI成功後、空行の次がインデント付きの行になるwを追加診断し、余分なインデント削除を検出。先行回帰テストが失敗した後に、最終カウントの最初の一歩で空行を離れたときは次行頭で止めるよう修正。追加12件が一致。さらに空白+結合文字の^で書記素を分割する先行テストを失敗させ、全移動先を既存floor_posで書記素境界へ揃えて成功した。
- DEFERRED残件はinput.rsのテキストオブジェクト/repeat/カウント付きInsertと、既存のBlockwise貼り付け・追記/クリップボード（TODO計4件）。読み取り専用値、undo、マクロ、Visualも次の項目として残す。MotionResultとカウント/cw/dwの例外4項目だけをチェックし、オペレータ全体・テキストオブジェクト・M2通過条件は未チェックのまま。
- 最終コードで再実行した `sh scripts/ci.sh` はexit 0。ビルド、fmt、全target/feature clippy、全157 Rustテスト（ignore 0）、復元を含むpty、通常差分1,282件、マークfixture50件、事前レジスタfixture36件、指定差異2件、マークTransaction差分63件、Python4テストが成功。新規Rustテストはoperator_motionsの12件。新API未定義→実装後成功の予測どおり。
- 変更13ファイル（Rust8、Python1、文書4）を実行または文書差分監査で確認。Rust8件はengine/全workspaceテストと差分ドライバで実行し、Pythonは全CIで実行した。文書4件は設計・実測・未チェック残件との整合、git diff --checkで監査した。変更したTODO 1件はテキストオブジェクト等のDEFERREDへ対応し、従来の3件も維持。UNVERIFIED残件0。新規外部依存やI/O、coreの変更経路は追加していない。
- 今回もprogress、goal全体はPARTIAL。M2〜M5と最新cloneの完了条件検証は未完了。今回は性能を再計測していない。直近のM1正式計測は起動最大2.744832 ms、100 MB読み込み最大218.678406 ms、入力最大p99 0.564538 msだが、新しい編集コマンドや最終リリースの性能を証明しない。最終リリースは最新cloneから再検証する。人の確認待ちは従来の許可された4項目のみ。

## 2026-11-06 M2テキストオブジェクト

- 直前のgoal turnは4696a88でモーション付きオペレータと範囲規則を実装・検証したためprogress。今回はresolve_text_objectと6種類のNormalオペレータ用オブジェクトを追加。引用符/括弧の対応、単語クラス、空白とカウントからMotionResultを決め、既存モーションと共通のoperate_range・Transaction・レジスタへ渡す。字句・区切りの探索はBufferを読むだけで、全文のString化や新しい依存は使わない。
- 単語はVimのcurrent_wordと同じく行末NUL相当位置も走査し、iwでは空白のまとまりも1カウントにする。awは後続空白、なければ前側空白を優先するが、単語から始める場合は前側の行頭インデントを追加しない。引用符の内側でカウント2以上なら引用符も含む。括弧は開始位置が内側なら外へ、開始括弧が前になければ前方探索を繰り返す。空の選択でも始点へカーソルを置き、単語の対象不足による失敗は途中までの走査位置をNormal位置へ丸めて残す。
- 先行text_objectsはresolve_text_object未定義でexit 101、実装後に基本6テストと既存engineが成功。初回の追加差分は1,077/1,092一致し、15件が空行だけの括弧本文で不一致。NULをインデントに数えていたためで、先行回帰テストを失敗させ、現在文字が空白の場合だけ末尾インデントを飛ばす修正で1,092/1,092一致した。
- バックスラッシュ+結合文字は括弧をエスケープしないとする追加テストの初期期待は、実測なしの誤った仮定だった。ptyでは括弧をエスケープしており、既存の実装も一致していたため実装は変えず、実測値へ期待を訂正して格納文字列のassertを追加。引用符の同じ並びではエスケープしないことも別の実測・assertで確認した。基準の違いを既知差異へ逃がしていない。
- 引用符前の空白+結合文字をda"で余計に消す不一致は、先行テストを失敗させ、Vimのバイト単位の前側空白判定へ合わせて修正した。括弧の開始探索で引用符を無視する規則を閉じ探索へも適用していた不一致は、先行テストとfindmatchlimitの読み直しで修正。閉じ探索は偶数個の二重引用符・ASCII文字リテラル・行継続を扱い、奇数個で継続のない行では引用符を無視する。拡張した1,332件が全一致した。
- 開始引用符に結合文字が続くdi"/yi"/ci"は、実測では結合文字も選ぶ。先行回帰テストを失敗させ、引用符内側の始点を次のUTF-8文字境界にし、モーションの書記素補正をモーション側へ移して共通範囲正規化がその始点を壊さないようにした。表示カーソルは従来のfloor_posを通すので、yi"では開始引用符の書記素先頭へ戻る。d/c/yの内容・位置・レジスタを全てassertした。
- 最終の追加コーパスは1,380/1,380一致。マークfixture16件、結合文字・日本語・入れ子の個別9件も一致。独立したptyでの一時診断だけ4スレッドで実行し、起動引数・打鍵間隔・全状態比較を維持した。正式CIは既存コーパスを削らず直列で実行する。元のアルゴリズムの参照先・ライセンスはthird-party.mdへ追記。
- テキストオブジェクトの1項目だけをチェックして仮印を外した。DEFERREDはinput.rsのrepeat/カウント付きInsert、従来のBlockwise貼り付け・追記とクリップボード（TODO計4件）。Visualでの選択拡張はVisualの項目で接続する。読み取り専用値、undo、マクロ、Visual、M2の生成10,000件と通過条件、M3以降、最新cloneの完了条件検証は未完了のまま。
- `sh scripts/ci.sh` はexit 0。ビルド、fmt、全target/feature clippy、全168 Rustテスト（ignore 0）、復元を含むpty、通常差分2,671件、マークfixture66件、事前レジスタfixture36件、指定差異2件、マークTransaction差分63件、Python4テストが成功。新規Rustテストはtext_objectsの11件。新API未定義→実装後成功の予測どおり。
- 変更12ファイル（Rust6、Python1、文書5）を実行または文書差分監査で確認。Rust6件はengine/全workspaceテストと差分ドライバ、Pythonは全CIで実行した。文書5件は設計・実測・未チェック残件・出典とライセンスの整合を読み、git diff --checkで監査した。変更したTODO 1件は上記DEFERREDへ対応し、従来の3件も維持。UNVERIFIED残件0。新規依存、engineへのI/O、coreの変更経路は追加していない。
- 今回もprogress、goal全体はPARTIAL。M2〜M5と最新cloneの完了条件検証は未完了。今回は性能を再計測していない。直近のM1正式計測（起動最大2.744832 ms、100 MB読み込み最大218.678406 ms、入力最大p99 0.564538 ms）は新しい編集コマンドや最終リリースの性能を証明しない。最終リリースは最新cloneから再検証する。人の確認待ちは従来の許可された4項目のみ。

## 2026-11-06 M2 Blockwise貼り付けと混合追記

- 直前のgoal turnは5b35a1dでテキストオブジェクトを実装・検証したためprogress。今回は幅付きBlockwiseのp/Pを接続。現在の表示桁を基準に、Tabの分割・全角/制御文字の途中・短い行・行追加・カウント・画面折り返し端を扱う。末尾の行追加と既存行の逆順Editを1 Transactionへまとめ、同じ行のマーク列を維持する。Ctrl-V選択は既定どおり対象外。
- オペレータの大文字追記と事前設定のset_registerの追記を区別し、Charwise/Linewise/Blockwise全組み合わせの種類・行結合・幅をVimのop_yank/str_to_regへ合わせた。Blockwiseの末尾LFは最後の空行を意味するため、Vim側の準備だけはsetregの配列を使う。既存の文字/行単位の準備・全状態比較・無名の別名規則は維持した。
- 先行block_put/register_appendは未実装の貼り付けと不正な事前追記でexit 101、実装後に成功。最初の追加差分は770/840一致で、70件が結合文字の幅10の補完で不一致。固定ソースのdo_put/utf_char2cells/utf_ptr2cellsを読み、結合文字先頭を1セル、UTF-8継続バイトを各4セルと数える規則を特定した。
- 折り返し端の12件を追加した後、上の修正を反映する編集スクリプトが空白の違いで置換できず、回帰テストが失敗し同じ70件が残った（782/852一致）。再試行前に実ファイルを読んで未反映を確認し、置換を適用して回帰テスト成功・852/852一致。以降の依存するコマンドはset -eで、テスト失敗後に診断やCIへ進まないようにした。比較項目や既存ケースは減らしていない。
- 過大カウントはVimの符号付きint上限を根拠に、計算上i32::MAXを超える行を確保前に中止する。巨大なStringを作らずに失敗を確認できる先行テスト（Option未実装のコンパイル失敗、exit 101）から実装した。Vimは最初の行で中止してもpで次の文字へ進みmodifiedを立てると実測し、空のTransactionも適用する回帰テストを追加した。マークfixture12件と過大カウント1件の追加差分はexit 0。
- 新しい差分はBlockwise貼り付け588件、オペレータ追記90件、事前混合追記162件、折り返し端12件、過大カウント1件の853件。独立ptyによる一時診断だけ4スレッドで実行し、正式CIは従来どおり直列。差分ドライバを実行中に再ビルドした診断では不一致が発生したため、その実行は証拠に用いず、実行ファイルを固定して検証し直した。
- `sh scripts/ci.sh` は成功。ビルド・fmt・全target/feature clippy・全178 Rustテスト（ignore 0）・pty smoke/load/save/key、通常差分2,671件・マークfixture78件・事前レジスタfixture36件・Blockwise/追記fixture853件・指定差異2件・マークTransaction差分63件・Python4テストが成功した。完了プロセスと最終成功マーカーも別コマンドで検証（exit 0）。新規Rustテストはblock_putの7件・register_appendの2件・内部の過大カウント1件の計10件。先行失敗→実装後成功の予測どおり。オペレータ・名前付き追記・3種類の貼り付けの3項目をチェックし、オペレータの仮印を外した。
- 次項目の読み取り調査（coding-explore、変更0）: Event/Effectはlib.rs:77/97、待機中の入力保留はinput.rs:38のpending_load、put入口はput.rs:4、書き込みはregister.rs:99、外部I/O配送はrust-vim/src/main.rs:9のsubmit。クリップボードのEvent/Effect/バックエンドはまだない。既存のrequest ID・ワーカー完了通知・drain_inputを接続候補とする。engineとmainの該当経路のみを読んだ段階で、外部のクリップボード手段や実挙動は未調査。
- DEFERREDはinput.rsのrepeat/カウント付きInsert、register.rsの非同期クリップボード（TODO計2件）。読み取り専用値、undo、マクロ、Visual、M2の生成10,000件と通過条件、M3以降、最新cloneのリリース検証は未完了。新規依存・engineへのI/O・Bufferの変更経路は追加していない。人の確認待ちは従来の許可された4項目のみ。
- 今回もprogress、goal全体はPARTIAL。今回は性能を再計測していない。直近M1の正式計測（起動最大2.744832 ms、100 MB読み込み最大218.678406 ms、入力最大p99 0.564538 ms）は新しい編集コマンドやリリースの性能を証明しない。最終リリースは最新cloneから再検証する。
- 変更12ファイル（Rust6、Python1、文書5）を全て検証。Rust6件はengine/全workspaceテストと差分ドライバでexecuted、Python1件は全CIでexecuted。文書5件はコード・実測・未チェック残件・出典とライセンスの整合を読み直しinspected（実行対象のない仕様/記録）とし、git diff --checkでも確認した。削除したTODO 2件は今回完了したBlockwise貼り付け/追記へ対応し、残る2件はDEFERREDと一致。UNVERIFIED残件0。

## 2026-11-06 M2 非同期クリップボードのエンジン境界

- 直前のgoal turnは4460e6cでBlockwise貼り付け・混合追記を実装・検証してコミットしたためprogress。今回はClipboardのI/Oを同期エンジンへ入れず、型付きEvent/Effectと要求ID、読み取り待ちのp/P、書き込み完了通知を追加した。Linuxバックエンドは次の単位に残し、全体のチェック2項目は未完了のまま。
- 読み取り待ちの間は同じキューにTyped/Macro/Mapped/Scriptの順序とメタデータを保ち、Resize等を処理する。当初は無名が+を指す場合のpも外部値を要求する仮定で実装したが、下記のネイティブ反証で訂正した。成功時は既存のCharwise/Linewise/Blockwise putへ渡し、失敗時に古いキャッシュを貼らない。古いIDの通知を無視し、open_fileで古い読み取りを取消す。書き込みは各キーの成功した格納から順序付きEffectへ変換し、外部失敗でも編集を取り消さない。
- 先行clipboard統合テストはClipboard/Event/Effect未定義でexit 101。実装後は11テストが成功した。両方の選択、キー保留/ソース/Resize、カウントとP、型付きLinewise/Blockwise、古い通知、連続する読み取り、失敗時の再開、未実行/空操作/ブラックホールで書かないこと、書き込み順序/失敗を検証した。rv-engineとrust-vimの影響crateのテストも成功。予測どおり。
- mainはバックエンドのDEFERREDを明示し、未実装の読み書きをワーカーから失敗通知として返す。対応する実行ファイルのテスト1件は実デスクトップを触らず、request IDと失敗のmpsc配送を検証する。クリップボード全体が使えるという主張はしない。
- 次の実装に向け、隔離Xvfb上のxclipでPRIMARY/CLIPBOARDの独立したUTF-8往復を実測（exit 0）。TARGETSで_VIMENC_TEXTが提供されないことも確認した。単純なテキスト所有で型の問題を隠さず、永続所有者・順序・型付きターゲット・INCRを次の検証対象とする。標準の固定Vimは-clipboard/-X11のため、そのままではネイティブ照合できない。後述の補助ビルドで解決し、人の確認待ちへは追加しない。
- 最終コードの `sh scripts/ci.sh` はexit 0。ビルド、fmt、全target/feature clippy、全192 Rustテスト（ignore 0）、pty smoke/load/save/key、通常差分2,671件・マークfixture78件・事前レジスタfixture36件・Blockwise/追記fixture853件・指定差異2件・マークTransaction差分63件・Python4テストが成功した。新規Rustテストはclipboardの13件とmainの1件、計14件。今回の性能は未計測。M2の残りとM3〜M5、生成10,000件、最新cloneでの完了条件は未達でgoalはPARTIALのまま。
- 標準Vim/Dockerとは別に、固定アーカイブ（SHA-256 0ee1c1dd0269939e67a9904174b4f6cc8c1767c415ceb7a836c17a2db5185adb）から補助Vimを一時ディレクトリへビルドし、+clipboard/+X11/+xterm_clipboardを確認した。ヘッダーはapt-get downloadしたlibxt-dev=1:1.2.1-1、libsm-dev=2:1.2.3-1build2、libice-dev=2:1.0.10-1build2を/tmp内へdpkg-deb -xで展開し、configure --with-features=normal --disable-gui --with-x --disable-xsmp --disable-gpm --disable-nlsとmake -j2がexit 0。システム/基準Vimは変更していない。
- 補助バイナリは/tmp/rust-vim-clipboard-reference/source/vim-8.2.3995/src/vim。/tmp/rust-vim-native-clipboard-probe.py（ログは同名.log）で隔離Xvfb上の11件のネイティブ観測を完了（exit 0）。操作4件の内容・無名・+/*・番号を採取し、UTF8_STRINGと_VIMENC_TEXTの7件でテキスト・カーソル・種類を採取した。XYはCharwise、XY+LFはLinewise、型付きのmotion=0ならXY+LFでもCharwise。BlockwiseのX+LF+Y+LFはtext=X+LF+Y/幅1、日本語+結合文字は幅10、Tabは幅1となる。これはバックエンドの次のテストオラクルで、現エンジンとの全状態差分が済んだという主張ではない。
- 補助Vimで所有権変更を挟む4件を追加し、当初の「無名への貼り付けで外部を再読込する」という仮定を反証した。+yy→pはLinewiseのキャッシュを使う。+yy→外部所有者NEW→pは本文を変えず無名が未設定になる。明示した+pならNEWを貼り、+dd→外部変更→pは番号1の削除行を戻す。当初の「無名なら再読込」のテスト期待は未実測の仮定で誤っていたため、実測へ訂正し、所有権喪失と古い喪失通知の回帰テストを追加した。初回CIは190 Rustテスト/ptyまで成功して差分を実行中だったが、この反証により実装変更が必要なため特定の実行PIDを終了（exit 143）し、全CIの成功証拠には用いない。
- ClipboardLostの先行テストはAPI未定義でexit 101。所有者の書き込みIDと対象を保持し、正しい喪失通知だけが+/*の値を消すよう実装した。無名pは既存のputへ戻し、明示した+/*だけを待機させる。エンジンの回帰テストは成功した。実装を変更したため、最終コードで全CIを改めて実行する。
- 補助のネイティブ観測をさらに2件追加。1 MiB（1,048,576 byte）の外部UTF-8は内容・カーソル・レジスタ全体をassertして成功し、_VIMENC_TEXTでencoding=cp932とした日本語もUTF-8へ変換されて貼り付けられることを確認した（exit 0）。観測は計17件。これらは次のバックエンドを小さいASCIIだけで検証しないためのオラクルとする。
- 外部からNEWを読み込み、所有者をNoneへ変えて再び+pを実行する追加のネイティブ観測で、失敗時は+と無名のキャッシュが未設定になることを確認（計18件）。当初は本文を変えないことだけを検証してキャッシュを残しており、後の無名pで古い値を貼れる不一致があった。読み取り失敗の先行回帰テストをexit 101で失敗させ、失敗時に値と所有者IDを消す修正後にrv-engine全テストが成功した。
- この反証前の2回目のCIも191 Rustテスト/ptyまで成功して差分を実行中だったが、実装変更のため特定PIDを終了（exit 143）。2回の途中実行を全CI成功として数えない。新しいコードで3回目のsh scripts/ci.shを/tmp/rust-vim-clipboard-ci-verified.logへ実行し、上記のとおりexit 0で完了した。nativeの所有権と失敗規則の診断を終えてコードを固定し、既存コーパスを減らさず通す。
- 変更10ファイル（Rust7、文書3）を全て検証した。Rustはrv-engine/src/{clipboard,input,lib,loading,register}.rs、rv-engine/tests/clipboard.rs、rust-vim/src/main.rsの7件を影響crate/全workspaceテストでexecuted。文書はdesign.md/decisions.md/progress.mdの3件を実測・未完了範囲・出典・コードと突き合わせinspected（実行対象でない仕様/記録）とし、git diff --checkも成功した。UNVERIFIED残件0。register.rsの旧TODOは非同期境界の実装で外し、Linuxバックエンドをmain.rsのDEFERREDへ移した。input.rsのrepeat/カウント付きInsertと合わせてTODO計2件が残件と一致する。新規Cargo依存・engineへのI/O・Buffer変更経路は追加していない。
- クリップボードのチェック2項目はバックエンド未完了のため未チェックのまま。人の確認待ちは従来のCI3項目と夜間性能実行の4項目で追加なし。次は補助Vim/Xvfb/18件の観測を使い、Linuxの永続選択所有・型付き転送・大きなデータ・喪失/失敗/タイムアウトを実装・差分検証する。その後、読み取り専用レジスタへ進む。直近M1の正式性能（起動最大2.744832 ms、100 MB読み込み最大218.678406 ms、入力最大p99 0.564538 ms）は今回の新APIや最終リリースの性能を証明せず、最新cloneで改めて計測する。

## 2026-11-06 M2 Linux X11クリップボード

- 直前は6e3e386で非同期クリップボードのエンジン境界を実装・検証したためprogress。今回は実行ファイルへClipboardServiceを接続し、未実装の応答を外した。永続する専用ワーカーで選択を所有し、PRIMARY/CLIPBOARDの要求順序を保つ。最初の要求まで接続せず、待機中にengineを止めない。型付き形式・通常UTF-8・自己所有の幅保持・外部幅推定・INCR・所有権喪失・失敗/タイムアウトを実装した。
- 先行XvfbテストはAPI未定義でexit 101。最初の実装のビルドではatom_managerの末尾カンマ、ConnectAddressのモジュールとRequestConnectionのimport、X11ErrorのDisplayを誤っており、キャッシュ済みソースと診断を読んで修正した。基本4テストは成功し、独立した選択・自己所有の矩形幅・外部の型/推定幅・約1 MiBのINCR転送・喪失通知のIDを確認した。
- 境界テストの初回はプロパティ原子の定数名/型を誤ってコンパイル失敗。任意のプロパティに使えるSTRING原子をu32として渡すよう修正し、実行するとBOMを失うことと、読み手が終了すると所有権全体を失う2件がexit 101で失敗した。BOMを保持する変換とBadWindowの局所的な取消へ修正した。その後、cp932がfor_labelで認識されず失敗したため、既存のファイルI/Oと同じSHIFT_JISへの対応を追加した。最終の7テストは成功。無応答所有者のタイムアウトと、その後の要求再開も含む。期待値や比較項目は弱めていない。
- clippyは同じUTF-8形式を返す分岐の重複とDropの入れ子を指摘し、条件を統合して成功。allowによる抑制なし。manifest/lockはx11rb 0.13.2（新規3パッケージ）と既存unicode-widthの直接依存だけを追加し、engineへI/Oや依存を入れない。
- scripts/differential-clipboard.pyとclipboard-driverを追加し、固定ソースの補助Vimとの172件が全一致（exit 0）。各ケースは本文/カーソル/38レジスタ/26マークの全状態と、PRIMARY/CLIPBOARDのUTF8_STRING/_VIMENC_TEXT公開バイト列を比べる。型・改行・日本語/結合文字/Tab・CP932・BOM・位置/カウント・ヤンク/削除/自己貼り付け・1 MiBを含む。通常の編集コーパスとハーネスは変更していない。
- 実行ファイルのptyでは6件の読み取りと、読取中の:wqによる保存・元ファイル形式・端末復元が成功（exit 0）。UTF-8/Linewise/Charwiseの改行/Blockwise/CP932/1 MiBを含む。mainの旧「未実装応答」テストは、実際のワーカー入力へ値と順序を保って配送するテストへ置き換えた。バックエンドの実エラーは隔離した無効displayで引き続き検証する。
- DockerfileへX11ヘッダー/Xvfb/xclipを追加し、同じ固定ソースを--with-xでビルド。docker build -t rust-vim-ci .はexit 0、Vim 8.2.3995の+clipboard/+X11/+xterm_clipboardを確認した。ローカルの全CIはRV_CLIPBOARD_VIM=/tmp/rust-vim-clipboard-reference/source/vim-8.2.3995/src/vimを指定して/tmp/rust-vim-x11-ci.logへ、Dockerの同じCIも/tmp/rust-vim-x11-docker-ci.logへ実行し、両方exit 0で完了した。
- 全CIの中間結果はホスト/Dockerとも199 Rustテスト成功（ignore 0）。Dockerログを単純合計すると200件になるが、direct_saveの既存テストがroot時に同じ1件を非特権UIDで子プロセス再実行するためで、親の件数は同じ。ログのスイート別比較とソースで確認し、X11のcodec/tests/x11.rsのSHA-256がホストとイメージで一致することも照合した。両方の全CI終了を確認して下記へ最終結果を記録した。
- 最終のローカル/Dockerの `sh scripts/ci.sh` は両方exit 0。lockedビルド・fmt・全target/feature clippy・親199 Rustテスト（ignore 0、Dockerではさらに既存の非特権子テスト1件）・通常pty・通常差分2,671件・マークfixture78件・事前レジスタfixture36件・Blockwise/追記fixture853件・指定差異2件・新規クリップボード全状態/公開形式172件・新規pty6件・マークTransaction差分63件・Python4テストが全て成功した。Clipboardの読み書き2項目をチェックし、読み取りの仮印を外した。新規Rustテスト7件、既存mainテスト1件は実装された配送経路の検証へ更新した。
- 変更18ファイルを検証した。Rust7件（lib/main、clipboard、clipboard/{codec,x11,tests}、examples/clipboard-driver）は両環境のビルド・テスト・差分/ptyでexecuted。Python2件は新しい全状態差分172件とpty6件でexecuted。scripts/ci.sh、Dockerfile、manifest/Cargo.lockの4件はlockedビルドと両CI/Docker buildでexecuted。文書5件（design/decisions/progress/implementation-checklist/third-party）はコード・実測・未チェック残件・出典/ライセンスとの整合をinspected（実行対象のない仕様/記録）とし、git diff --checkでも確認した。mainのDEFERREDを外し、残るinput.rsのrepeat/カウント付きInsertのTODO 1件と残件が一致。UNVERIFIED残件0。engine/coreのコード、Bufferの変更経路、既存コーパスは変更していない。
- goal全体はPARTIAL。次は読み取り専用レジスタ、その後undo/ドット/マクロ/Visual、M2の固定シード生成10,000件と通過条件を進める。M3〜M5と最新cloneのリリース検証は未達。人の確認待ちは従来の許可された4項目だけで追加なし。性能は今回再計測していない。直近M1の起動最大2.744832 ms・100 MB読み込み最大218.678406 ms・入力最大p99 0.564538 msは今回の新機能と最終リリースの性能を証明せず、最新cloneで改めて測る。

## 2026-11-06 M2 特殊レジスタ

- `. : % # /` の値を状態から導出した。通常値の借用を保つCow、特殊5値の観測、Insertの生キー記録とp/Pでの再投入、確定Ex入力、検索値API、BufferIdごとの名前と番号、Windowの代替IDを追加した。名前と保存済みI/Oメタデータを分け、初回:wの失敗時の名前と別名への保存、ファイル切替後の古いwq完了を扱う。
- 先行テストはAPI未定義でexit 101。最初はgetterの条件を誤って編集し、新規10件中4件が失敗した。実ファイルを確認して修正した後、旧テストの#拒否の仮定が失敗。ネイティブとvalid_yank_regで#のオペレータ書込は0の別名と確認し、ケースを削除せず期待値を訂正した。set_registerの/と#は検索状態/代替ID更新という別の責務で、. : %の拒否は維持する。
- 最初の追加差分468件中70件が不一致。58件はLFパターンの貼付がVimの行内NULになるためで、12件は同じバッファの再読込で代替IDを変えていたため。先行回帰テストを失敗させ、fake registerのLF→NULと同一ID時の代替保持へ修正した。従来のjoin(getline)では区切りとNULを区別できないので、行配列/getregの配列から行内NLをNULへ復号して比較する。比較対象やケース数は減らしていない。
- 修正後468/468件が一致。さらに/tmp/a→/tmp/./aで最初の名前表記が失われる先行テストをexit 101で失敗させ、名前のentryを保持する修正後に成功。別表記12件を追加し、独立ptyによる一時4スレッド診断で480/480件の本文・カーソル・レジスタ・マークが全て一致（exit 0）。正式CIは従来どおり直列。新規Rust統合テストは12件で、rv-engine全テストが成功。clippyのmap_entry指摘もEntryへ修正し成功した。
- 全CIはRV_CLIPBOARD_VIM=/tmp/rust-vim-clipboard-reference/source/vim-8.2.3995/src/vimを指定し、/tmp/rust-vim-readonly-ci.logへ実行してexit 0で完了した。lockedビルド、fmt、全target/feature clippy、全211 Rustテスト（ignore 0）、通常pty、通常差分2,671件、マークfixture78件、事前レジスタfixture36件、Blockwise/追記853件、特殊レジスタ480件、指定差異2件、クリップボード全状態/公開形式172件とpty6件、マークTransaction差分63件、Python4テストが全て成功。読み取り専用のチェックを完了にした。今回のコードでDocker CIは再実行しておらず、前項のDocker結果とは区別する。
- DEFERREDはinput.rsのrepeat/カウント付きInsert（TODO 1件）、undo/マクロ/Visual、M2の生成10,000件と通過条件、M3〜M5、最新cloneのリリース検証。検索UI/Exパーサと名前パターンによるバッファ選択の関数公開は後続へ接続し、今回の準備APIだけで完成とはしない。新規依存、engineへのI/O、Bufferの変更経路は追加していない。人の確認待ちは既存4項目のみ。
- 性能は再計測していない。直近M1の起動最大2.744832 ms・100 MB読込最大218.678406 ms・入力最大p99 0.564538 msは今回の追加機能や最終リリースを証明しない。goal全体はPARTIAL、阻害要因なし。

- 次項目の読み取り調査（コード変更0）: coreのBuffer::applyは既にChangeNoticeへ逆順のinverseを返すが、undoノードと開いたグループの状態はまだない。engineのdrain_inputはTyped/Mapped/Macro/Scriptを保持しており、ここがInsert外の区切り候補。固定Vimのundo.c::u_savecommon/u_undoredo/u_undo/u_redoを読み、マークを保存・復元する処理と、undo後の新規変更を分岐へ残す処理を確認した。/tmp/rust-vim-undo-native.jsonの24件と/tmp/rust-vim-undo-mark-native.jsonの60件をptyで観測（exit 0）。これらは次のテスト設計の材料で、未実装engineとの一致やundo項目の完了を意味しない。

- 変更19ファイルを検証した。Rust13件（engine/srcのlib/input/insert/loading/put/register/saving/special_register、examples/diff-driver、testsのclipboard/register_append/registers/readonly_registers）は影響crate/全workspace/差分でexecuted。Python1件（scripts/differential.py）は既存と追加コーパス、クリップボードからの共通関数呼出しを含む全CIでexecuted。文書5件（design/decisions/progress/implementation-checklist/third-party）はコード・実測・未完了範囲・ライセンスと照合してinspected（実行対象でない仕様/記録）。git diff --check成功。CI開始後にRust/Python14ファイルが変わっていないことをSHA-256でも照合した。新しいTODOは0件で、残るinput.rsのDEFERRED 1件と未完了項目が一致する。UNVERIFIED残件0。今回もprogress、goalはactive/PARTIALのまま。

## 2026-11-06 M2 coreのundoツリー

- 親/選択された子/作成順番号を持つ差分ノードを追加した。apply成功後だけ履歴へ追記し、close_undo_groupで区切る。undo/redoは既存の編集検証を共用し、共通祖先を経由して別の分岐へも移動する。ノードには全文やRopeを保持せず、逆差分の先頭追記にはVecDequeを使って長いInsertで二乗時間にならないようにした。通知versionは増やし続け、履歴内容の作成時versionはstate_versionで別に観測する。
- 先行undoテストはAPI未定義でexit 101。最初の実装で6件が成功。独立した文字列状態モデルによるproptestで全undo/redo、後から追加した枝の全ノードへの移動を検証し、原子的失敗・グループ・変更通知・version/状態・不存在番号・マーク交換を含む10件が成功した。cargo test -p rv-core、全workspaceテスト、全target/feature clippy、fmtも成功した。
- 初回のネイティブマーク追加差分は単一行dd→u→Ctrl-Rで失敗。当初は常に変更行のマークを無効化する仮説だったが、固定undo.cのoldsize != newsize条件を読み、同じ行数なら調整しないと判明した。全行削除と編集後に新しく設定したマークの先行回帰2件をexit 101で失敗させ、条件を追加した後は全coreテスト成功。元のケースや比較対象は減らしていない。
- scripts/differential-marks.pyの元の63件を全て維持し、各々のundo/redo/再undo189件と編集後のマーク設定4件を追加した。本文と26マークの256件がVim 8.2に全一致（exit 0）。直列の正式ハーネスで検証し、終了ハンドルも確認した。キー文法を経由しないcoreのTransaction差分なので、エンジンのu等を実装済みとはしない。
- 全CIはRV_CLIPBOARD_VIM=/tmp/rust-vim-clipboard-reference/source/vim-8.2.3995/src/vimを指定し、/tmp/rust-vim-undo-core-ci.logへ実行しexit 0で完了した。lockedビルド、fmt、全target/feature clippy、221 Rustテスト（ignore 0）、通常pty、通常差分2,671件、マークfixture78件、事前レジスタfixture36件、Blockwise/追記853件、特殊レジスタ480件、指定差異2件、クリップボード172件とpty6件、マークTransaction既存63件+undo/redo189件+編集後マーク4件、Python4テストが全て成功。coreとproptestの2項目だけをチェックした。Docker CIと性能は今回再実行していない。
- 次単位の予備観測として/tmp/rust-vim-undo-cursor-native.jsonへ28件のInsert入口別undo/redoのカーソル・modified・undotreeを採取した（exit 0）。a/I/Aの挿入位置やo/Oの復帰位置が異なるため、汎用Transactionのcursor_afterをそのままVimのredoカーソルと見なさない。未実装engineとの一致を証明する観測ではない。
- DEFERREDはengineのu/Ctrl-R/g-/g+、Typed境界とMapped/Macroの継続、カーソル/保存状態の統合、M3のEx undo、既存のrepeat/カウント付きInsert（input.rsのTODO 1件）/マクロ/Visual、生成10,000件、M3〜M5と最新cloneのリリース検証。性能は今回未計測で、M1の数値は今回や最終リリースを証明しない。人の確認待ちは既存4件のまま。goalはactive/PARTIALで、阻害要因なし。

- 変更10ファイルを検証。Rust4件（core/src/lib.rs、src/undo.rs、tests/undo.rs、engine/examples/mark-driver.rs）は影響crate/全workspace/マーク差分を含む全CIでexecuted。Python1件（scripts/differential-marks.py）は256件でexecuted。文書5件（design/decisions/progress/implementation-checklist/third-party）は実測・コード・未完了範囲・出典と照合しinspected（実行対象でない仕様/記録）。git diff --checkも成功し、全CI中のRust/Python5ファイルのSHA-256が不変であることを確認した。新規TODO 0件、既存input.rsのDEFERRED 1件と後続項目を照合。UNVERIFIED残件0。今回もprogress、goalはactive/PARTIAL。
- 全CIのコードを固定するため、次単位の予備実装を/tmp/rust-vim-undo-engine.UMZODKへgit archiveで分離した（元コミット35b1402と今回のcoreをコピー）。このディレクトリは本コミットに含めず、次単位で再検証して適用する。予備コードはキー/境界/保存状態/カーソル等の14テストが成功。最初の6先行テストは全て失敗し、接続後成功。通常540件は502件一致から38件のカーソルを修正して全一致。上方向/複数行/枝/3種類の貼付を含めた772件も最初の33件不一致から全一致へ修正した。native :normal! xx2uで開いたグループ内のundoはcountを1へ制限すると確認して先行失敗から修正。ptyは最初の待機条件でCSI間の文字を連結文字列と誤認し、画面の終端文字位置へ修正してCtrl-Rの未配送を再現した。Ctrl-Rの変換を追加し、既定Escape待機1秒を経た後の7件の保存/未変更:q/端末復元が成功。別枝のg-が最後にredoするカーソル差分も先行失敗から方向付きの移動結果へ変更したが、最後の変更後の全差分と全CIはまだ未検証。予備の主ログは/tmp/rust-vim-undo-engine-{sweep,deep-before,direction-after}.log、失敗詳細は同-failures.json、コードと対象パスの記録は/tmp/rust-vim-undo-engine-stagepath。core以外のキー項目は未チェックのまま。

## 2026-11-06 M2 undoエンジン統合

- 42a1a1fのcoreへu/Ctrl-R/g-/g+、Typed消費時の境界、Mapped/Macro/Scriptの継続、カウント、復元カーソルと保存状態を接続した。主作業ツリーの先行15件は未実装で失敗し、予備実装を適用すると14成功/複数行Scriptのカーソル1失敗。HistoryChangeに方向・保存位置・変更行範囲による候補行を付けてこの再現を修正した。現在は通常のundo統合19件と空バッファcore3件を含む影響crateのテストが成功している。
- Typed773件とScript36件の809件は全一致（/tmp/rust-vim-undo-main-sweep.log）。Scriptは-cでnormal!を実行し、制御文字はnr2charで渡す。予備の540件は38件のカーソル、拡張772件は27件のカーソル/6件のレジスタを先行再現から原因別に修正し全一致。Y未対応はundoなしでも同じレジスタ不一致を再現した既存の不足なので、yyへ解析する最小接続でケースを維持した。複数行ccの保存時点、上下の希望桁、存在しない行の復元、古い枝への最後のredoを固定ソースで確認した。
- クリップボード読取待ち中のu、非同期保存のundo/redo、初期空状態の名前再利用・保存を追加し、最初の18統合テストとcore/全workspace、fmt/clippyが成功した。pty7件の保存内容/未変更:q/端末復元も成功。Ctrl-Rの未配送を先行失敗から修正。ptyの初期連結文字列判定はCSIを無視していたため位置付きの最終文字へ訂正した。次の追加プローブでは固定時間のEscape待機と、出力を排出せずprocess.waitする方法も不十分と判明し、新しい保存差分は描画カーソルとフレーム終端、保存完了を待ち、終了まで出力を排出する。
- /tmp/rust-vim-undo-engine-ci.logへの最初の全CIは239 Rustテスト（ignore 0）/通常pty/undo pty7件が成功し、通常差分を実行中だった。その間に保存バイト列の反証が得られたため、自分が開始したCI PID35011と子2件をSIGTERMで終了。ハンドル94499のexit143を確認した。この途中CIを全CI成功として数えない。
- /tmp/rust-vim-empty-history-probe.logとobservations.jsonで、Vimは空の二重保存/保存した挿入をundo後の空保存/全行削除後の保存が0 byte、既存の空行のundo後の保存はLF1 byteになると実測。rust-vimは全てLF1 byteになった。前者の二重保存はundoなしでも再現する既存の不足。FileOptions.endoflineだけでは、0バイトの空バッファと改行だけの空行を区別できない。SnapshotとBufferに空バッファ状態を追加し、通常の文字削除は空行、全行のLinewise削除は空バッファとする。履歴に前後の状態を保存し、undo/redo/枝で復元する。PendingSaveの元のendofline設定は保持し、書くときだけSnapshotの空状態で末尾LFを抑制する。
- 統合の二重空保存テストは修正前に失敗（/tmp/rust-vim-undo-empty-repeat-before.log）、新APIのcore3件も未定義でexit101。実装後は両crateが成功。正式な保存バイト列ハーネスscripts/differential-empty.pyも、旧バイナリの最初のempty-twiceでb空対bLFの先行失敗を確認し、修正後14fixture（BOM/CP932/枝/文字削除との区別を含む）が全て一致（exit0）。全文テキストやレジスタの既存コーパスは減らしていない。
- 上記の時点では未完了だった空状態修正後の全差分/pty/全CIは、下記の最終コードで成功。文書整合を確認し、undoキー/入力元3項目をチェックした。前のcore2項目はコミット済み。通常ドット/カウント付きInsert/マクロ記録再生/Visual、生成10,000件、M3〜M5、最新cloneのリリース検証はDEFERRED。性能は下記の通り再計測し、人の確認待ちは既存4項目だけ。goalはactive/PARTIAL、阻害要因なし。以後も主作業ツリーを正とし、予備ディレクトリを上書き適用しない。

- 空状態の修正後はSnapshot/Buffer/履歴の前後に状態を保持し、読み込みは元のEOF/メタデータから初期化する。文字編集と全行Linewise削除をcoreの同じ検証経路で区別する。core3件/統合19件を含む全243 Rustテスト、fmt/clippy、保存14件と描画待機方式のundo pty7件が成功した。/tmp/rust-vim-undo-engine-verified-ci.logへ2回目の全CIを実行中（ソース20件のSHA-256は/tmp/rust-vim-undo-engine-final-source.json）。このログの終了ハンドル70071と最終成功マーカーを確認してから完了記録・チェック・コミットを行う。
- 途中監査: cargo tree --workspace --depth 1で依存方向が不変、新規依存なし。rgでcore/engine/srcにfs/io/process/tokio追加なし、ropeyは引き続きcore内だけと確認。外部の通常変更はBuffer::apply、履歴再生は同じ内部検証/通知を使い、フラグも確定後だけ更新する。input.rsのrepeat/カウント付きInsertのDEFERREDは1件のまま。M2全体の横断監査は段階完了時に再実行する。
- 次の予備調査（コード変更0）: 「変更コマンドとInsert入力をどこで保存し、カウントをどう置換するか」を問いとして固定edit.c::ins_esc/start_redo_insとgetchar.c::start_redoを読み、/tmp/rust-vim-repeat-native.jsonの32件と/tmp/rust-vim-repeat-edge-native.jsonの15件をpty観測した（exit0）。3iXYは本文を3回繰り返すがgetreg('.')はXYの1回分、3o/Oは繰返し前に改行を入れる。3.は正規化した元カウントを置き換える。番号1の貼付に続く.は2、さらに.は3へ進む。iX後の空Insertは以前の変更を置き換え、yankと失敗した引用符オブジェクトは以前の変更を保つ。一方、空行の失敗xや読取専用宛先の失敗xの後に.で以前のInsertを再生しない。".2pの後の.は拡張済み挿入を1回再生するため、単にPutコマンドを再実行するモデルでは回数が増えて誤る。次単位で先行テストへ落とし、カウント付きInsertと通常ドットを接続する。まだ実装・チェックはしていない。

- 性能再計測: 固定した同じ実装でsh scripts/bench.shを実行しexit0（ハンドル52739）。release/全featureの全10指標×100サンプルのゲートとCriterion全10条件が成功。起動最大2.175306 ms、100 MB読込はASCII最大174.904023 ms/Unicode最大227.645323 ms/単一行最大201.349606 ms、入力最大p99は単一行先頭の0.900339 ms。入力全条件の最大値も0.987866 ms。基準30 ms/1,000 ms/p99 16 ms内。生データはtarget/performance/observations.json、Criterionはtarget/criterion、ログは/tmp/rust-vim-undo-bench.log。バイナリSHA-256は83365391de0fa1183c8e6f878fa495697b1777edb3372e653a96ff4027d1e634。全CIと並行した現実装のローカル測定であり、M3〜M5実装後と最新cloneでの最終測定は未達。夜間ジョブの実行を伴わないため人の確認待ち4件は増減しない。

- 最終コードの全CI（/tmp/rust-vim-undo-engine-verified-ci.log）はexit0。lockedビルド、fmt、全target/feature clippy、243 Rustテスト（ignore0）、通常pty、undo pty7件、空バッファ保存14件、通常差分2,671件、マークfixture78件、事前レジスタfixture36件、Blockwise/追記853件、特殊レジスタ480件、指定差異2件、undo全状態809件、クリップボード172件とpty6件、マークTransaction既存63件+undo/redo189件+編集後設定4件、Python4テストが全て成功した。ハンドル70071のexit0と最終成功マーカーを確認し、Rust/Python/Shell20ソースのSHA-256が開始後に変わっていないことも照合した。M2のundo5項目は全てチェック済み。Docker CIは今回のコードでは再実行していない。
- 変更25ファイルを検証。Rust15件（rust-vim/src/main、core/src/lib・undo、core/tests/undo・empty_buffer、engine/examples/diff-driver、engine/src/input・insert・lib・loading・operator・parser・saving・undo、engine/tests/undo）は影響crate・全workspace・差分/ptyを含む全CIでexecuted。Python4件（differential・differential-undo・differential-empty・pty-undo）とShell1件（ci.sh）は全CIでexecuted。文書5件（design/decisions/progress/implementation-checklist/third-party）は実測・コード・未完了範囲・出典と照合してinspected（実行対象でない仕様/記録）。git diff --check成功。新規TODO0件、残るinput.rsのrepeat/カウント付きInsertのDEFERRED1件と未完了項目を照合した。UNVERIFIED残件0。今回もprogressで、goalはactive/PARTIALのまま。通常ドット/カウント付きInsert/マクロ/Visual、生成10,000件とM2通過条件、M3〜M5、最新cloneの最終検証は未達。人の確認待ちは既存4件だけで追加なし。

## 2026-11-06 カウント付きInsert・ドットの差分診断（進行中）

- 新規全状態2,175件の初回診断は2,141一致/34不一致。coding-debugのT1として既存単位内で診断する。残るマクロ/Visual等は今回の範囲外。失敗c$、カウント不足の括弧オブジェクト、undo後のcbで、挿入テープXYがNormalのX/Yとして実行され、本文/レジスタを破壊する。Vim normal.c::clearopbeep → misc1.c::beep_flush → getchar.c::flush_buffers(FLUSH_MINIMAL)はstuff bufferと先頭の非打鍵入力を破棄するが、現在のcancel_changeは候補だけを消す。予測: 失敗時に先頭の非Typed入力を破棄すると33件が解消する。単体で失敗リピート後のTyped入力が残ることも検証する。残る読取専用ddのカーソルは別途診断し、まとめて原因にしない。初回全CI/文書/コミットは未実施。

- flush修正の先行単体はexit101→修正後成功。初回の失敗33件をそのまま再実行して全一致し、予測hit。読取専用の別原因: normal.c::nv_lineopとops.c::do_pending_operatorは操作開始点へ移動してからop_deleteでレジスタを拒否する。しかもop_deleteはOKを返すのでop_changeはInsertに入る。こちらは対象解決前のwritable_registerで戻っていた。読み取り専用dd/db/ccとドットの回帰単体は先行exit101。予測: writable判定を正規化範囲の後へ移し、失敗した生成入力もflushし、ChangeはInsertへ入ると先行単体と残る1差分が一致する。nativeの未終了cc調査はEscape不足で状態採取がtimeoutとなったため結果に数えず、Escapeを含む観測で取り直した。

- 読取専用の先行回帰も修正後成功（予測hit）。元2,175件を削らず、読取専用のd/c・対象・日本語・先行移動・反復カウント480件を追加して2,655件へ拡張した。独立pty4並列の診断実行は2,655/2,655全状態一致（/tmp/rust-vim-repeat-sweep-round2.log、ハンドル56466のexit0）。診断の並列化は隔離した一時ディレクトリ/ptyのみで、正式CIは従来どおり順次実行する。Rust256テスト、ignore0、fmt/clippyもexit0。全CI/性能はこれから実行するため、この時点では成功扱いにしない。
- 非同期クリップボードの反復は再読込・カウント置換の保持・undo後の反復を統合テストへ追加して成功。実行ファイルのpty4件もカウント付きi/O・2.・失敗c$・undoと保存バイト列/termios復元を確認して成功（/tmp/rust-vim-repeat-pty.log）。既存クリップボード差分172件へ反復54件を追加し、正式CIで全226件を検証する。依存追加なし、cargo treeで方向不変、core/engine/srcにfs/io/process/tokio追加なし、ropeyはcore内だけ。

- 次単位の読取専用調査（coding-explore、コード変更0）: 「記録する打鍵を現在の入力処理のどこで識別し、再帰をどこで止めるか」を問いに、engineのEvent::Key/Input → drain_input → consume_keyと固定Vimのregister.c::do_record/stuff_yank/do_execreg、getchar.c::gotchars/get_recorded、normal.c::nv_record/nv_atを確認した。記録はTyped原入力、展開はMacro、qの停止キーを保存から除外し、マクロ実行中のqは無効にする。番号/名前/無名への記録、@@、大文字追記、種類と無名参照の保持を要検証。/tmp/rust-vim-macro-native.jsonの22件で、qa3iXY<Esc>.qは展開を記録せず、qa…@a…qも@aだけを記録した。l@a/h@aの再帰は端のモーション失敗で停止した。大文字追記はLinewise/Blockwiseの種類を保ち最後の行に連結する。最初の予備プローブは誤ってlh@aの無限反復を用意してtimeoutとなり、成功には数えず、端へ進む再帰へ修正してexit0を確認した。通常モーションの失敗通知とq/@の解析・記録・展開は次単位の残件。今回のRepeat全CIの実装ソースには触れていない。

- 現コードの性能再計測はsh scripts/bench.shがexit0（ハンドル57709、/tmp/rust-vim-repeat-bench.log）。release/全featureの全10指標×100サンプルのゲートとCriterion全10条件が成功。起動最大2.542807 ms、100 MB読込最大はASCII178.282811 ms/Unicode223.283331 ms/単一行209.159826 ms、入力の最大p99は単一行先頭0.632930 ms（最大サンプル0.975522 ms）。全て30 ms/1,000 ms/p99 16 ms内。生データtarget/performance/observations.jsonを/tmp/rust-vim-repeat-observations.jsonにも保存し、Criterionはtarget/criterion。バイナリSHA-256は4884cc4a674451aa6cde7bb263554636ea8827ea7d7e75f6a614a2877666d1c1。CIと並行したローカル測定であり、M3〜M5実装後と最新cloneの最終測定は未達。通常のworkspaceテスト256件はignore0。cargo benchがライブラリの通常テストをignored表示することと混同しない。

- 最終見直しで読取専用Yankへの波及を反証した。ll"%yyはnativeが列3を保つのに現実装が列1へ移る。新しい範囲解決後の拒否が、nv_lineopでカーソルを動かさないYankにもundo_startを適用したことが原因。ll"%y2j/yb/yiwは一致。修正予測: Linewise拒否時のset_cursorをYankでは行わないと先行回帰と追加差分が一致する。/tmp/rust-vim-repeat-ci.logの全CIは256 Rust/全pty/空保存14件を通過し既存矩形差分中だったが、自分のCI PID117963と子をSIGTERMで終了した。ハンドル81141はexit143。この途中CIを全成功と数えず、修正後に全CIを再実行する。先の性能値も修正前の実装の測定であり、修正後の値を再取得する。

- Yankの修正後エンジン全テスト成功。続いて空範囲を反証し、()に"%ci(ab<BS><BS><Esc>.x<Esc>はnativeが)だがRustが(x)と判明した。ops.c::do_pending_operatorのoap->emptyはExclusiveかつ同じ始終点で、op_deleteはこの場合レジスタ検証より前にu_save_cursorへ戻る。現実装は空範囲も拒否して内部入力をflushしていた。予測: Yank以外の空Exclusive範囲ではwritable判定を省き、挿入テープをそのまま実行すると先行テストが一致する。空行のccはLinewiseなので従来の拒否を保つ。最初の空ccプローブはドット後にInsertが残るnative仕様に対しEscape不足でtimeout、Escapeを追加した観測は一致した。空括弧の不一致とは分けて記録する。2回目の全CI/性能は自分のプロセスツリーを終了し、ハンドル15044/34889のexit143を確認。途中の成功を最終証拠にしない。

- 空範囲の先行回帰はexit101→修正後成功（予測hit）。読取専用720件の単独再検証も、ソースを変える前に自分のPID138285と子を終了し、ハンドル1521のexit143を確認したので成功数には入れない。元コーパス2,655件を維持してYank240件と空範囲48件を追加し、2,943件の全状態診断を開始した。今回の不具合による既存ファイルへの書込なし（テストの一時バッファ/一時ファイルだけ）。通常のモーション解決、文字範囲、行範囲、delete_charの拒否順序を読み直し、空Exclusiveの例外は文字範囲だけへ置いた。

- 3回目の診断は2,943/2,943全状態一致（/tmp/rust-vim-repeat-sweep-round3.log、ハンドル16479のexit0）。修正後Rust258テスト/ignore0、fmt/clippyが全成功。新規クリップボード反復を含む226件も、独立X11の実データと全状態が一致（/tmp/rust-vim-repeat-clipboard.log、ハンドル48544のexit0）。これで実装を固定し、/tmp/rust-vim-repeat-final-ci.logへ正式な全CIを、/tmp/rust-vim-repeat-final-bench.logへ性能を再実行する。これらの完了ハンドルと最終マーカーを確認するまで、全CI/現コードの性能は未完了とする。

- 最終コードのsh scripts/bench.shはexit0（ハンドル29507、/tmp/rust-vim-repeat-final-bench.log）。release/全featureで全10指標×100サンプルのゲートとCriterion全10条件が成功。起動最大2.443438 ms、100 MB読込最大ASCII184.242316 ms/Unicode222.802652 ms/単一行211.840722 ms、入力の最大p99は単一行先頭0.663823 ms、全入力サンプルの最大0.962994 ms。基準30 ms/1,000 ms/p99 16 ms内。生データtarget/performance/observations.json（/tmp/rust-vim-repeat-final-observations.jsonにも保存）、Criterionはtarget/criterion。バイナリSHA-256はbe9ae1da27e2d668393be5ac2a896095bc1a31b8c8b460694b6dce7d3165b97c。CIと並行した現コードのローカル測定であり、以前の途中コードの測定と区別する。最新cloneでの最終完了条件はまだ未達。

- 最終コードの全CI（/tmp/rust-vim-repeat-final-ci.log）はexit0（ハンドル7905）。lockedビルド、fmt、全target/feature clippy、258 Rustテスト（ignore0）、通常pty、undo pty7件、反復pty4件、空保存14件、通常差分2,671件/マークfixture78件/事前レジスタ36件/矩形・追記853件/特殊レジスタ480件/指定差異2件、undo809件、反復2,943件、クリップボード226件とpty6件、マークTransaction既存63件+undo/redo189件+編集後設定4件、Python4テストが全て成功した。完了ハンドルと最後のOKを確認し、開始時のRust/Python/Shell全ソースSHA-256が変わっていないことも照合した。2回の中断CIと中断した性能測定/部分診断は、この成功へ合算していない。Dockerは現コードで再実行していない。
- 変更17ファイルを検証した。Rust8件（engine/src/input・insert・lib・loading・operator・register・repeat、engine/tests/repeat）は影響crate/全workspace/全CIでexecuted。Python3件（differential-repeat・differential-clipboard・pty-repeat）とShell1件（ci.sh）は全CIでexecuted。文書5件（design・decisions・progress・implementation-checklist・third-party）は実測/仕様/出典/未完了範囲と照合してinspected（実行対象でない仕様・記録）。git diff --check成功。今回の新規TODO0件、旧反復/カウント付きInsertのDEFERRED1件を解消。17変更/17証拠あり、今回単位のUNVERIFIED0。ドット2項目をチェック済みにした。
- 今回単位は完了してprogress。goal全体はactive/PARTIAL。マクロ、通常モーションの失敗による再帰停止、Visual、必要な全M2機能を含む生成10,000件とM2通過条件、M3〜M5、最新cloneのリリース完了条件はDEFERRED。人の確認待ちは既存4件だけで増減なし。新たな確認依頼や意図的差異は追加しない。次は予備調査22件を踏まえ、マクロを失敗するテストから実装する。

## 2026-11-06 M2 マクロ（進行中）

- 先行macro10件は旧実装で全失敗（/tmp/rust-vim-macro-before.log、exit101）。パーサ追加2件は新Command未定義でexit101。基本接続後、macro10件は全成功。パーサの追加1件はparse("d@a")が途中Invalidではなく最後のaの結果を返す既存helperに対する誤った期待だった。d→@のInvalidとリセット後のaのAppendを別々にassertし、入力と検証範囲を維持した。未実装が動くという予測はhit、パーサhelperの使い方の予測はmiss。

- 初回の正式macroコーパスは829件中788一致/41不一致（/tmp/rust-vim-macro-sweep.log、ハンドル86144 exit0）。coding-debugで分類した。Linewise末尾のNLはCtrl-Jで希望桁を保つが、記録したEnterはCRで非空白先頭へ動く。decoderが両方Key::Enterにしたことが原因。予測: NLをChar(LF)として残し、NormalではDown、Insertでは改行へ通すとLinewiseの12件程度が解消する。単独nativeのx+NLは2行1列、x+CRは2行3列と確認。初回単体の列2という期待は未検証の仮定だったため、NL/CRを分けた2つのassertへ訂正し、先に失敗を確認する。既存コーパスは縮小しない。残る原因候補はUnicodeのU+0080文字列と記録の特殊BSの混同、未対応Normalのs、未定義Normalキーのflush欠落。829件の最終1timeoutはq"xq@"が正しくInsertに残るのに観測用Escapeがなかったためで、原キー列を維持して観測前にEscapeを足して検証する。

- NL/CRの回帰は修正前exit101→修正後成功し、元の失敗11件の再照合も全一致（ハンドル13700 exit0、予測hit）。未定義Normalキーをflushしないため日本語のレジスタ実行が末尾NLまで進んだ件も、先行単体を失敗させてから修正し成功。sはVim normal.c::nv_subst/nv_optransがclへ変換する既存Changeの別名で、無名レジスタの削除本文secondを実行するため必要。先行回帰exit101→別名を追加後成功。
- UnicodeのU+0080+kbをsetregで用意した内容と、q記録で生成した特殊BSは、観測用Stringでは同じ表記でも元のバイト列が違う。register.c::do_record/get_recordedの特殊キーとdo_execregのvim_strsave_escape_csiによるリテラルUTF-8の区別に合わせる必要がある。予測: レジスタ本文は維持し、q記録の特殊BSのバイトオフセットだけを別に保持し、通常write/上書き/大文字追記/番号移動へ追従すると両方の先行テストと24件程度の差分が一致する。全文の二重保存ではなく位置集合を採る。記録由来だけをデコードし、リテラルU+0080はUnicodeとして挿入する（ASCII制御文字とは区別）。prepared Unicodeの先行回帰はexit101。

- 制御キーのprobeは最初getreg('.')を採取対象に入れ忘れKeyErrorになり、観測項目を指定して取り直した。nativeでは準備したDELとCtrl-HはBSとして動作するが、'.'の記録はDEL由来が特殊BS、Ctrl-H由来が生0x08になる。リテラルU+0080の'.'はK_SPECIALエスケープを含む。insertのASCII制御判定と特殊'.'のバイト列表示もedit.c::add_char2bufに合わせた。qのBS位置集合は、上書き時に消し、大文字追記で保持、番号移動で本文と一緒に移す。先行Unicode回帰と番号移動回帰を含むengine全テストが成功した。
- 2回目の全状態診断は、観測用Escapeのファイル置換が実際には適用されていないとrgで分かったため、自分の診断プロセスツリーを終了した（ハンドル83797のexit143確認済み）。原キー列を残すEscape追加をassert付きで適用し、完了しなかった診断を成功に数えず再実行する。

- 追加したqa2q@aは正しく数値だけのマクロを再生してパーサが後続キー待ちになるため、状態採取のExがそのカウントへ結合される。全fixtureの元キー列を保持したまま、最後に観測用Escapeを1つ足す形へ統一した。新規の診断もソース変更前に終了し（ハンドル75876）、この未完了実行は成功に数えない。マクロがInsert/プレフィクス待ちに残る合法状態の観測完了処理であり、テストの対象キー列や比較フィールドは削除しない。

- 841/841全状態が一致（/tmp/rust-vim-macro-sweep-round4.log、ハンドル47469 exit0）。clippyも成功。追加の失敗境界調査では「空xが失敗してflushする」という仮説はnativeのxiQ<Esc>→Qで反証された。x@aの再帰もnativeで停止せず観測timeoutになるため、仕様を狭めてxを強制停止する変更は行わない。空の範囲は成功する場合がある。pの欠損元はregister.c::do_putでemsg(E353)となりflushするが、既存の空文字レジスタ/ブラックホールはそのまま後続を実行する。先行回帰はexit101、欠損putと欠損'.'だけにflushを追加した。再帰退行でCI全体が無期限に止まらないよう、差分ドライバにも既存Vim側と同じ10秒の失敗タイムアウトを追加する。成功として扱う制限ではなく、超過はテスト失敗とする。

- 欠損putの先行回帰は修正後成功し、追加8fixtureを含む849件の診断へ進んだ。実クリップボードの@+/@*・カウント・Charwise/Linewise/Blockwiseの追加16件を既存226件へ足し、242件が独立X11で全状態/公開データ一致（/tmp/rust-vim-macro-clipboard.log、ハンドル56581 exit0）。
- 記録中のレジスタをrecording @aとしてステータス行へ表示する。コマンド入力/メッセージを優先し、記録表示だけでは実カーソルを移動しない。view先行回帰はexit101→修正後view全テスト成功（/tmp/rust-vim-macro-view-before.log/after.log）。実行ファイルのraw key・BS/CR/Escape・回数・undo・再帰失敗・欠損putを保存バイト列と端末復元まで検証するpty5件を追加した。期待バイト列は別途nativeの同じキーで確認済み（ハンドル75977 exit0）。

- 最終macro診断は849/849全状態一致（/tmp/rust-vim-macro-sweep-final.log、ハンドル51658 exit0）。新規pty5件も保存バイト列/termios復元まで成功（/tmp/rust-vim-macro-pty.log、ハンドル1402 exit0）。clip242件は前述の通り成功。中断した2つの診断（83797/75876）はexit143で、成功数に含めない。これで実装/テストを固定し、正式な全CIと現コードの性能測定へ進む。

- 最終diff見直しで、レジスタ内LFがコマンド行でもEnterとして動く必要があると確認した。Nativeの:foo+LFを@aで実行すると':'がfooに更新されるが、現処理はLFを無視して入力中に残った。先行回帰はexit101、command_line分岐でLFもEnterとして扱うと成功。元849件を維持しEx改行の9件を追加する。予測は':'/command_lineの一致。新規依存なし、これを最後にコードとコーパスを固定して全CIへ進む。

- Ex改行の最初の見立てはmiss。nativeの実測値は':'が空のままだったのに、fooへ更新するという予測を書いていた。実際にLF/CRとも:fooを実行するが、errorは後続のixをflushし、生成入力だけのコマンドは履歴へ保存しない。ex_getln.c::getcmdlineのsome_key_typedとnew_last_cmdlineの条件を読み、:previousをTypedで入力後に:fooを再生しても':'はpreviousのままと実測した（ハンドル32156 exit0）。先の単体期待値はこの独立native根拠へ訂正し、LF/CR実行・失敗flush・前履歴保持・Typedで確定する混在入力へ検証を増やした。CommandLine内にTypedが1つでもあれば履歴を保存し、生成入力だけなら保存しない。空Exはエラーにせず、エラーでEffectなしの場合だけ生成入力を破棄する。9件照合の修正前不一致はハンドル71722 exit1。

- Ex履歴・LF/CR・混在入力を含む最終872件は全状態一致（/tmp/rust-vim-macro-ex-final-sweep.log、ハンドル60385 exit0）。影響engine全テストも成功。/tmp/rust-vim-macro-ci.logへ正式全CI、/tmp/rust-vim-macro-bench.logへ全feature/releaseの性能をこれから実行し、終了ハンドルと最後の成功マーカーを確認する。開始時のRust/Python/Shell全ソースSHA-256を/tmp/rust-vim-macro-final-source.jsonへ保存し、ソースを固定する。途中の成功だけで全CI/性能を完了としない。

- 実行中の正式全CIはハンドル89188（/tmp/rust-vim-macro-ci.log）、性能はハンドル22236（/tmp/rust-vim-macro-bench.log）。再開時はこの同じハンドル/生存プロセスを先に確認し、観測のtimeoutだけで再実行しない。全pty（新規macro5件を含む）と空保存14件まで成功し、既存通常差分を実行中。
- 次のVisualの予備調査はコード変更0。固定Vimのv/V・前進/後退/複数行・d/c/y・直後のドットの144状態を/tmp/rust-vim-visual-native.jsonへ保存した（ハンドル40528 exit0）。通常26マークに加え、選択/操作マーク<>[]も一時namespaceで採取した。主ハーネスの既存比較を縮めたり変更したりしていない。実装は次単位で、Visualの行末位置、最後の選択形状によるドット、選択スタイルとマークを接続する。

- 現コードのsh scripts/bench.shはexit0（ハンドル22236、/tmp/rust-vim-macro-bench.log）。release/全featureの全10指標×100サンプルのゲートとCriterion全10条件が成功。起動最大2.338084 ms、100 MB読込最大ASCII186.499913 ms/Unicode226.431208 ms/単一行570.064495 ms、入力の最大p99は単一行先頭0.572642 ms、全入力サンプル最大0.584734 ms。基準30 ms/1,000 ms/p99 16 ms内。CIとVim予備調査を並行したローカル実測で、単一行の最大値も省かず記録する。生データtarget/performance/observations.jsonを/tmp/rust-vim-macro-observations.jsonにも保存、Criterionはtarget/criterion。バイナリSHA-256はdff55decbabc20d9070f3d9adeb0d44bdd94649d1e33f45d212bd8189615dc28。最新cloneでの最終完了条件の計測は別の未完了事項。

- 全CIの最終見直し中、公開Key::Altを記録するとEscape+文字へ変わって再生時に別操作になることを先行回帰で確認した（/tmp/rust-vim-macro-alt-before.log、exit101、Qabc→@aが期待QQabcに対しabc）。このまま出さず、自分のCI PID247461と子を終了し、ハンドル89188のexit143を確認した。性能は修正前の測定として残す。記録の位置集合をBSだけから特殊Keyの位置→Key値へ拡張し、Altも型のまま再投入する。
- Raw Ctrl-Jはstuff_yankで1つの行内NLになり、観測上のRegister.textではNULになる。NativeのqaiX+LF+Y<Esc>q@aは'a'=iX+NUL+Y<Esc>、本文X LF X LF YYabcと実測した。先行Ctrl-J単体はLFのまま保存して失敗（/tmp/rust-vim-macro-ctrlj-before.log、exit101）。LFを行内NULとして記録し、既存decoderでCtrl-Jへ戻す。Key::Char(NUL)はVimのK_ZEROへ区別して保存する。Text用Stringへのflattenでキー情報を失わないことが今回の修正基準。

- 特殊Key位置→Key値への拡張でAlt/Ctrl-Jの先行回帰が成功した。Char(Escape/CR/DEL)と専用Keyの差も同じflatten原因になるため、既存Editorの意味を変えない回帰を追加し、先に失敗させてからこれらも型で保持した。BS由来/リテラルUnicodeの区別は維持し、位置/Keyは上書き・追記・番号移動へ従来通り追従する。

- Altの端末ケースは通ったが、追加Ctrl-Jケースは改行が消えてPTYの描画位置待ちが失敗した（/tmp/rust-vim-macro-special-pty.log、ハンドル77596 exit1）。原因はrust-vim/src/main.rsがControl文字をCtrl-R以外捨てていたこと。固定crossterm0.29.0のunix/parse.rsではrawのLFをCtrl-J、0x08をCtrl-Hとして返す。既存Ctrl-Rと同じ制御コードへJ/Hも配送するよう接続し、Ctrl-H端末ケースも維持して検証する。待機を延ばしたり期待位置を変えたりしない。

- Ctrl-J/HはMainがCtrl-R以外のControlを捨てたことが原因と確定し、必要なH/Jを同じ制御コードへ配送した。Alt/Ctrl-J/Ctrl-Hを含むpty8件が全成功（/tmp/rust-vim-macro-control-pty.log、ハンドル57173 exit0）。エンジン側の型保持後の872件も一致（/tmp/rust-vim-macro-keytype-sweep.log、ハンドル90028 exit0）。
- 実際の残件: @a自己参照に後続Ctrl-C/Escapeを送る比較で、Vimは中断して状態を出したがRustはCtrl-Cを消費せず10秒でtimeout（/tmp/rust-vim-macro-interrupt-before.log、ハンドル35301 exit0はこの失敗の捕捉スクリプトの終了であり、機能成功ではない）。現在のdrain_inputは生成入力を最後まで処理するため、失敗しない無限再帰でイベントループへ戻れない。DEFERRED M2協調再生/Ctrl-Cとしてinput.rsへmarkerとチェックリストの未完了項目を追加し、次単位の先頭へ置いた。既存の失敗停止と区別し、意図的差異や人の確認待ちへ逃がさず、M2通過前に解決する。goalはactive/PARTIAL。
- 1回目の全CI（89188）は282 Rust/全pty/空保存14件まで成功したが、Altの回帰が見つかり自分で中断したexit143なので全成功とは数えない。特殊KeyとMain配送の修正後、/tmp/rust-vim-macro-verified-ci.logと/tmp/rust-vim-macro-verified-bench.logへ再実行する。現時点では未完了。

- 修正後の全CIはハンドル16817（/tmp/rust-vim-macro-verified-ci.log）で実行中。性能はハンドル53523（/tmp/rust-vim-macro-verified-bench.log）がexit0。release/全featureの全10指標×100サンプルのゲートとCriterion全10条件が成功。起動最大2.221029 ms、100 MB読込最大ASCII181.520723 ms/Unicode232.523039 ms/単一行212.023488 ms、入力の最大p99は単一行先頭0.530485 ms、全入力サンプル最大0.553096 ms。基準30 ms/1,000 ms/p99 16 ms内。生データtarget/performance/observations.jsonと/tmp/rust-vim-macro-verified-observations.json、Criterionはtarget/criterion。バイナリSHA-256は76959383067829ce58e5a5db7d961495606f2992d69484dd9246fa3dedfb1053。旧282テスト時の中断CI/旧性能とは分ける。新コードのRust286テスト（ignore0）、全pty（macro8件を含む）と空保存14件まで成功し、既存通常差分を実行中。Ctrl-Cの未達は解消済みと数えず、M2の次項目に残す。

- 次の中断処理の読取専用予備調査: /tmp/rust-vim-interrupt-native.jsonへ8状態を保存（ハンドル56672 exit0）。レジスタ内のCtrl-CはNormalでは後続iQを実行し、InsertではEscapeのように抜けて後続キーを実行する。物理TypedのCtrl-Cによる生成入力中断とは分ける必要がある。Typed iXY+Ctrl-CはXYを残してNormalへ戻り、'.'はXY、続くドットやundoも動く。
- 接続点はmain.rsのreceiver.try_recvで空になるまで処理する内側ループと、input.rsのdrain_input。即時に継続イベントを自己送信するだけでは描画へ戻れない場合があるため、公平なyield境界が必要。diff-driverは現在Event::KeyのEffectを無視するため、有限再生の継続を駆動しつつTyped中断を受け付けるよう同期ハーネスも対応が要る。macros.rsはカウント分のキーを先に実体化している（inspected）ため、大量カウントの割当中も中断を阻害しないよう、同じレジスタ内容のスナップショットを保つ遅延投入を次単位で検討する。今回はこれらのコード変更は行っていない。

- 追加の読取専用反証: /tmp/rust-vim-macro-put-bytes-probe.logと同-jsonへ2状態の不一致を保存した。abcにqaix<DEL>Y<Esc>q"apは本文/全レジスタが同じ観測文字列でもカーソルがnative列8対Rust列9。続くyy@0<Esc>は本文もnative `Yix\u0080kbYYbc\n<Esc>abc` 対Rust `Yix\u0080kbYx\u0080kbYbc\n<Esc>abc` へ分岐した。観測上のU+0080はVimの内部0x80と同一のUTF-8文字を意味しない。現コードはRegisterのKey位置だけを保持し、putでString化すると生バイト/キー由来を失う。DEFERRED M2の実際の不具合として本文・保存・再ヤンクを含めて次単位で診断/修正し、意図的差異にも人の確認待ちにも分類しない。現872件を削らず、この2反例も次の回帰へ追加する。全CIが実行中のため実装ソースは変更していない。

- 中断の追加native観測10件は/tmp/rust-vim-interrupt-count-native.json/logへ保存（ハンドル38748 exit0）。物理3iXY+Ctrl-CはXYを1回だけ挿入するが、続く.は元カウント3を再生する。レジスタ内の3iXY+Ctrl-CはXYを3回挿入する。3oも物理中断は1行、保存キーは3行となるため、Ctrl-Cを一律Escapeへ置換してはならない。qaiXY+Ctrl-C+q/qa+Ctrl-C+qの今回観測ではレジスタにCtrl-Cが2つ入り、コマンド入力中の中断は1つだった。前回の「記録char3」という要約だけで個数を決めず、次単位でgetchar.cの中断入力と記録経路を確認する。
- 途中監査: cargo tree --workspace --depth 1で新しい依存なし、方向不変。core/engineのrgはfs/io/process/tokio追加なし、ropeyはcore内だけ。git diff --check成功。28変更ファイルの差分（新規4件を含む）を読取り、実行対象18 Rust/4 Python/1 Shellは正式CIの終了待ち、文書5件は仕様/測定/残件と照合中。

- 生バイト原因の確認: nativeへ:w!で保存させた2件はハンドル88625 exit0（/tmp/rust-vim-macro-native-raw-save.log）。記録BSを含むqaix<DEL>Y<Esc>q"apは保存hex `596978806b62591b6162630a`、リテラルU+0080を記録/貼付した場合は `c2806b6269c2806b621b6162630a`。前者は0x80を1バイト、後者はC2 80をUTF-8文字として持ち、観測JSONの文字列が似ていてもカーソルのバイト列が異なることを独立に確認した。現在の本文Stringと特殊Key位置の両方を追跡する設計の境界が原因であり、比較フィールドの正規化で隠さない。

- 次単位の実装計画（まだコード変更0、T2）: 単一入力キューをキー列のsegmentへ変え、レジスタ内容スナップショットと残回数を保持して同じ列を遅延反復する。公開QueuedKey/source/remap/queued_keysの意味と順序は維持する。最後のキーを返す前に使い切ったsegmentを除き、自己再帰で不要な継続フレームが積み上がらないようにする。失敗flushは残反復を1打鍵ずつ走査せず、次のTypedまでsegment単位で破棄する。drainには一定打鍵数のquantumを設け、継続Event/Effectを同じmpsc経路へ返す。Mainは継続の処理後に必ず描画へ戻り、receiver.try_recvが空にならなくても公平に扱う。物理Typed Ctrl-Cは生成入力の後ろで待たず、pending Escape/読込済み待機との整合を取って生成入力を中断する。保存済みMacro Ctrl-Cは通常の入力として処理する。同期差分/clipboard driverも継続を駆動し、次のTyped Ctrl-Cを受け付けるようにする。
- 計画の反証条件は、遅延化で元レジスタの変更が残反復へ混入する、失敗で後続Typedまで消す、yieldでundo境界が増える、または継続イベントだけで描画が飢餓になる場合。その場合はsegment/駆動境界を再診断する。任意の再帰上限はnativeの合法な再生を失敗させるため採らず、編集エンジンの別スレッド化/第二のキーキューも既存の同期・単一キュー契約を変えるため採らない。この単位には生バイトの本文往復とVisualを混ぜず、次の別単位で解決する。既存の中断timeoutを先行失敗とし、有限再生・大量カウント・無限再帰・Typedと保存キーのCtrl-C差・undo・非同期読込キャンセル・pty描画/保存を回帰へ追加する。

- CI待ち中の予備実装は主作業ツリーから分離した/tmp/rust-vim-interrupt-stage-gq99p8ib（パス記録/tmp/rust-vim-interrupt-stagepath）。5600b9eのgit archiveへ今回の差分と新規4ファイルを適用した。最初のgit apply --directory絶対パスはGitが拒否したexit128で、展開済みディレクトリをcwdにしたgit applyで成功。主作業ツリー/履歴への予備実装の変更なし。新規interrupt.rsの7先行テストはContinueInput未定義でexit101（/tmp/rust-vim-interrupt-stage-before.log、ハンドル70842）。遅延segmentキュー、256打鍵でのContinueInput Event/Effect、Typed Ctrl-Cの優先中断、Insertカウント中止、stale clipboard無視を予備実装した。7件は全成功（/tmp/rust-vim-interrupt-stage-after.log、ハンドル12487 exit0）。影響engine全テストもexit0（同-engine.log、ハンドル69035）。大量2,147,483,647回、失敗flush、元レジスタのスナップショット、yield後のundo1回、保存キーとTypedのCtrl-C差を含む。
- 予備コードは未統合/PARTIAL。MainのCtrl-C配送と公平な継続/描画、同期diff/clipboardドライバの継続処理、Ctrl-Cの記録個数、バッチ中断の細部、pty/全差分/全workspace/性能はまだUNVERIFIED。MainのEffect matchへも未接続なので、この予備ディレクトリを完成コードとして適用しない。次単位は予備コードとの差分を読み、先行テストを主作業ツリーで再現してから必要な変更だけを移す。予備ビルド先/tmp/rust-vim-interrupt-targetは現在の全CIのtargetを上書きしていない。

- 上の予備実装の続き: MainへCtrl-C配送とContinueInputの単一mpsc配送、継続処理後または64イベント後の描画復帰を接続した。同期diff-driverは継続を駆動し、次のTyped Ctrl-Cを優先できるよう予備変更。予備全featureのビルドはexit0（/tmp/rust-vim-interrupt-stage-build.log、ハンドル76515）。元の中断失敗@a+Ctrl-C+Escape、物理3iXY+Ctrl-C+ドット、保存した3iXY+Ctrl-C+iQの3全状態はnativeへ一致（同-probe.log、実行exit0）。実際の予備バイナリでもqa@aq@aの無限自己再帰をCtrl-Cで中断し、iQ/Escape/:wqの保存バイト列とtermios復元が成功（同-pty.log、ハンドル7380 exit0）。clipboard driver・記録個数・バッチ中断はまだ未接続/未検証で、主作業ツリーへの反映なし。予備clippy/全workspaceはこの記録時点で実行中。

- 予備コードのclippy（全target/feature・警告拒否）と全workspaceは、最初の7中断テストまで含めてexit0（ハンドル8762、同-clippy.log/-workspace.log）。追加の3先行テストを入れた現在は8成功/2失敗、exit101（同-edge-before.log、ハンドル45351）。失敗は一括Event::Inputの@a+Typed Ctrl-Cが生成入力の後ろに残ること（残キー3）、物理Ctrl-Cの記録がnativeの2個に対して1個になること。古いEscapeタイマーの無効化テストは成功した。期待値は前述native10状態に基づき、この2件は消したり弱めたりせず次単位の入口にする。予備ソース8ファイルの一覧は/tmp/rust-vim-interrupt-stage-changed.json。現在の正式CI/主作業ツリーのテスト結果と、既知の失敗を持つ予備コードを混同しない。

- 主作業ツリーの正式全CI（/tmp/rust-vim-macro-verified-ci.log）はハンドル16817のexit0と最終OKを確認した。lockedビルド、fmt、全target/featureのclippy、Rust286テスト（失敗0/ignore0）、通常pty、undo pty7件、反復pty4件、新規macro pty8件、空保存バイト列14件、通常差分2,671件/マークfixture78件/事前レジスタfixture36件/Blockwise・追記853件/特殊レジスタ480件/指定差異2件、undo809件、反復2,943件、新規macro872件、X11クリップボード242件とpty6件、マークTransaction63件+undo189件+編集後設定4件、Python4テストが全て成功。開始時のRust/Python/Shell106ファイルのSHA-256が終了時も一致し、予備ディレクトリのビルドが正式CIを上書きしていないことも確認した。上の途中CI/旧性能/失敗中の中断予備コードは、この成功へ混ぜない。Dockerと最新cloneの最終ゲートは今回未実行。
- 主作業ツリー28変更ファイルの証拠: Rust18件（rust-vim/src/main、engine/src/clipboard・input・insert・lib・loading・macros・motion・parser・put・register・saving・special_register・word、engine/tests/macros・parser、view/src/lib・tests/render）は影響crate/全workspace/全CI/対応する差分またはptyでexecuted。Python4件（differential・differential-macro・differential-clipboard・pty-macro）とShell1件（ci.sh）は全CIでexecuted。文書5件（design・decisions・implementation-checklist・progress・third-party）は実行対象でない仕様/記録なので、コード・native実測・ログ・残件と照合しinspected。全差分を新規4ファイルを含めて読取り、git diff --check成功。
- marker照合: 主作業ツリーの新規marker2件（input.rsのDEFERRED Ctrl-CとチェックリストのDEFERRED生バイト往復）をopen2件へ対応させた。現在の28ファイルについてUNVERIFIED残件0。今回のq/@/失敗停止3項目は検証範囲でチェックし、追加したCtrl-Cと生バイト往復2項目は未チェックを維持する。予備ディレクトリの変更8 Rustファイルは別のPARTIAL成果で、7テスト時点の全workspace/clippyと追加後10テストの実行証拠あり（8成功/2失敗）。Main/diff接続後のnative3件/pty1件は成功したが、全CI/クリップボードの継続/バッチCtrl-Cと記録個数の2失敗/性能は未解決・未検証で、正式成果へ組み込まない。
- 今回もprogress、goalはactive/PARTIAL。次は予備コードの2失敗を主作業ツリーで再現して協調実行/Ctrl-Cを仕上げ、次に記録特殊キーの本文往復、その後Visual/マーク/M2生成10,000件へ進む。M2全体とM3〜M5/ファジング/最新cloneのリリース検証は未達。人の確認待ちは既存4件だけ、追加なし。見直しを依頼する新しい判断なし、質問/外部送信/push/hooks変更なし。

## 2026-11-06 M2 協調再生・Ctrl-C（進行中）

- 主作業ツリーの10先行テストはAPI未定義exit101→予備実装適用で8成功/2失敗（予測hit）。固定getchar.c::vgetorpeekのgot_int分岐、main.c::main_loopの中断後vgetcによる再記録と、edit.c::ins_escのgot_intによるcount抑制を読んだ。Normal/Insertの物理中断は通常2つ、CommandLineは1つを記録する。保存キーCtrl-Cはgot_intを起こさない。入力queueのsegmentを反復回数だけ展開せずに走査してTyped Ctrl-Cを検出し、I/O待ち/継続時にも優先中断する。10件は修正後全成功（/tmp/rust-vim-interrupt-main-fixed.log、ハンドル69952）。queueと展開済みVecDequeの独立モデル比較も追加してengine全テスト成功（同-engine.log、ハンドル3122）。
- clipboard driverの1000@+は生成ContinueInputを扱わず終了し、JSON採取がexit1（同-clipboard-before.log、ハンドル94100）。ドライバをnativeハーネスと同じ10msの打鍵間隔にし、Typed・I/O完了・再生継続を公平に駆動するよう接続した。追加native21状態の初回は20一致/1不一致（同-macro-new.log/-macro-failures.json、ハンドル9568）。1000000000@a+Ctrl-Cでnativeはabc/レジスタ空のまま、Rustは空/削除レジスタc。normal.c::nv_atはcount回のdo_execregを先に呼び、再生前の準備中もline_breakcheckする。現遅延方式は準備を飛ばして編集を始めていた。予測: segmentの反復準備もquantumへ数え、巨大カウントの準備を編集より先に中断可能にすると同じ反例が一致する。割当を増やしたりsleepで遅らせたりしない。
- 新規clipboard4fixtureの初回は大量反復が通り、@+自己参照のnative採取でtimeout（同-clipboard-new.log、ハンドル47263）。中断のFLUSH_INPUTが直後に送った観測Exも消すため、状態ファイルが出ない。予測: Typed Ctrl-Cを含む場合だけ、同じ状態採取コマンドを一定間隔で再送し、既存10秒上限内でファイルを待てば観測できる。採取する本文/カーソル/全レジスタ/マーク/公開wireは変えず、fixtureと上限を減らさない。成功した採取コマンドは再送しない。

- 反復準備を1コピー1打鍵予算で進める最初の実装は、既存の新規2,147,483,647回の失敗flushテストで完了上限10,000継続を超えた（/tmp/rust-vim-interrupt-workspace.log、ハンドル66347 exit101）。巨大countをO(count)のカウンタ呼出しにしたためで、キー割当はないが無駄な処理を増やしていた。予測: 1準備stepで最大1,024コピーの仮想範囲を予約し、256stepのquantumは維持すると、同じ2,147,483,647回を8,192回以下の継続で準備し、最初のh失敗で残反復を一括破棄できる。テストのカウント・継続上限・Typed末尾の期待値は変えない。Ctrl-Cを受ける前に準備を終えてしまわないことは、巨大カウントのnative反例とptyでも再確認する。

- 追加native21件の2回目は全一致（/tmp/rust-vim-interrupt-macro-new-round2.log、ハンドル44058 exit0）。clipboardの新規4件も公開UTF8_STRING/_VIMENC_TEXTを含め一致（同-clipboard-new-round2.log、ハンドル12227 exit0）。前述の準備順序と観測コマンド再送の予測はhit。準備範囲を1,024コピーずつにした後の全workspaceは298 Rustテスト、ignore0でexit0（同-workspace-round2.log、ハンドル85396）。2,147,483,647回の失敗flushもテストを変えず成功した。実行ファイルの中断pty5件は無限自己参照・10億回準備・編集再帰のundo・記録したCtrl-C・コマンド入力中断の保存バイト列/termios復元が全成功（同-pty-round2.log、同ハンドル）。新規ptyは既存macro ptyのhelperを__main__ guardで共有し、既存8件は従来のCI呼出しでそのまま実行する。
- このコードで正式全CIとrelease/全feature性能をこれから実行する。実装・検証用ソースを固定してSHA-256を/tmp/rust-vim-interrupt-final-source.jsonへ保存し、終了ハンドルと最終成功マーカーが得られるまで全成功と数えない。Ctrl-Cチェックは未チェックのまま、本文生バイト往復/M2全体/M3〜M5は未達。

- 実行中の正式検証はCIハンドル4513（/tmp/rust-vim-interrupt-final-ci.log）、性能ハンドル2296（同-final-bench.log）。開始ソース109件のmanifestは同-final-source.json。再開時は同じハンドルを確認し、観測timeoutだけでは再実行しない。現時点で全298 Rust/ignore0、全pty（macro8+interrupt5）と空保存14件まで成功。性能の生ゲートは読込Unicode最大249.741ms、入力の暫定最大p99 0.619msまで出たが、全指標/Criterionの終了前なので完了と数えない。
- 次の生バイト残件の読取専用調査（コード変更0）: 固定Vimで同じ記録BSの本文をUTF-8/CP932/EUC-JP/Latin1へ:silent! w!した4状態を/tmp/rust-vim-raw-encoding-native.json/logへ保存（ハンドル28206 exit0）。UTF-8とLatin1はhex596978806b62591b6162630a、CP932/EUC-JPは出力ファイルなし。生バイトを一律U+0080として各encodingへ変換すればよいわけではなく、通常のUnicode本文と生バイトの由来を残して変換エラーを扱う必要がある。次単位でエラーメッセージ/既存ファイルの保全も観測する。
- 生バイトの設計候補: rv-coreのEdit.textをUTF-8本文+未復号バイト位置を保持する値型にし、Buffer/SnapshotはUTF-8 ropeと由来集合を保持する。逆Editを作るとき削除範囲の由来も抽出すれば、既存undoツリーのforward/inverseをそのまま使って復元できる。通常文字の公開Posは従来どおり内部UTF-8バイト座標に保ち、差分観測/ファイル出力で生バイト座標へ変換する。Register.textも同じ値型へ接続する案は、put/yank/追記/番号移動/clipboardで由来を別々に複製する案より一貫する。ただし文字列APIへ暗黙変換するとrepeat/split/push_strで由来を失うため、全呼出しの監査が要る。Lineと描画は生0x80の<80>表示・幅とリテラルU+0080を区別する必要がある。まだ設計選定/予備実装前で、現在の協調再生ソースには触れていない。前回2反例・保存バイト列・undo/redo・文字編集・非UTF8保存の保全を独立オラクルにしてから次単位で進める。

- 現コードのsh scripts/bench.shはハンドル2296のexit0を確認（/tmp/rust-vim-interrupt-final-bench.log）。release/全featureの全10指標×100サンプルとCriterion全10条件が成功。起動最大3.347362ms、100MB読込最大ASCII195.141196ms/Unicode249.740922ms/単一行217.446853ms、入力の最大p99は単一行先頭0.618784ms（最大サンプル0.832999ms）。基準30/1,000/p99 16ms内。生データtarget/performance/observations.jsonを/tmp/rust-vim-interrupt-final-observations.jsonにも保存。バイナリSHA-256は214e73423cc7b3aad5fbf31a0641388a08c76e0af031a58eefb846074eb3607a。cargo benchの通常テストignored表示は通常298テストのignore0と区別する。最新cloneの最終ゲートは未達。
- 次単位の追加native8状態（/tmp/rust-vim-raw-encoding-errors-native.json/log、ハンドル76103 exit0）は、生0x80とリテラルU+0080を区別して既存SAFE改行ファイルへ保存した。UTF-8/Latin1は成功。CP932は両方E513でSAFEを保持。EUC-JPは生0x80がE513/SAFE保持だが、リテラルU+0080は0x80へ変換して成功。次の値型と保存処理は、この区別と元ファイルの保全を回帰にする。
- 次単位の値型だけを/tmp/rust-vim-byte-text-prototype.rsで試作し、rustc --edition=2024 --testで5テスト成功（同.log）。全256バイト/切れたUTF-8の往復、同じ代理文字列の原バイト差、連結/反復、削除範囲を逆Editへ渡す切出し、観測byte列の補正を独立bytes列へassertした。これはBufferへ未接続の予備型で、正式な実装の成功には数えない。
- core接続の予備作業は主ツリーから分離した/tmp/rust-vim-raw-stage-u8dgb6g3（パス記録/tmp/rust-vim-raw-stagepath）。現在の未コミット協調再生コードをarchive+差分+新規3ファイルで複製した。新規core raw_bytes.rsの5先行テストを追加し、ByteText/抽出API/生バイト位置/undoの原バイト保持が未定義で失敗することをこれから確認する。ビルド先/tmp/rust-vim-raw-targetは正式CIのtargetと別。主ツリー109ソースは固定のまま。

- core予備作業の先行5件はByteText/抽出/位置API未定義でexit101（/tmp/rust-vim-raw-core-before.log、ハンドル16944）。予備のByteTextとBuffer/Snapshotの原バイト位置集合、Edit/逆Editへの由来保持を実装し、5件が成功（同-after.log、実行exit0）。既存core全テストとclippy全target/feature・警告拒否も成功（同-suite.log/-clippy.log、ハンドル85280 exit0）。空バッファ/位置/マーク/undoの既存テストは変更していない。Edit.textをByteTextへ変えたため、engine/IO/描画はこの予備APIへまだ未接続で全workspaceは未検証。現時点の予備差分はcore/src/lib.rs、core/src/byte_text.rs、core/tests/raw_bytes.rsの3ファイル。ByteTextのDeref先strを使うとsplit等で由来を落とせるため、Register.textへの適用時は全変換点を監査する。主ツリーへ予備コードを上書きしない。

- core予備型からDeref<str>を外し、文字列への変換を明示する方針を試した。既存undoのString独立モデルが&Edit.textを受け取れずコンパイルエラーとなったため（同-explicit.log/-explicit-clippy.log）、モデルへの入力2箇所だけをas_str()へ変えた。期待値/ケース/生成回数は不変。追加の複数行削除・Snapshot不変・undo/redoの原バイト保持1件を含め、core44テストとclippyが成功（同-explicit-round2.log/-explicit-round2-clippy.log、ハンドル54756）。現在の予備変更は前述3件とcore/tests/undo.rsの計4件。暗黙にstrのrepeat/split等へ落ちないAPIにすることで、次のengineへの適用で由来を失う呼出しをコンパイラで見つける。Register.text/描画/clipboard/保存はまだ未接続で、全workspaceは未検証。
- 生バイト表示のnative6状態を/tmp/rust-vim-raw-display-native.json/logへ保存（ハンドル84882 exit0）。abcへraw80/FE/FFをpで挿入するとstrtransはa<80>bc/a<fe>bc/a<ff>bcで幅7、末尾cのbyte列4。UnicodeのU+0080は同じa<80>bc/幅7でも列5、þ/ÿはaþbc/aÿbcで幅4/列5。原バイトによる表示幅と、UTF-8の内部Posと観測byte列の変換を別々に検証する根拠になった。主ツリーの109ソースへは未反映。

- 次単位のengine予備作業: raw_registers.rsへ既存native2反例とリテラルUnicodeの3先行テストを追加した。ByteText Edit型へ挿入Stringの1箇所を.intoで適応すると、2失敗/1成功を再現（/tmp/rust-vim-raw-engine-reproduced.log、実行exit101）。Register.text/Recording.keysを同じByteTextへ接続し、putの反復/末尾LF/矩形補完、削除/yankの範囲抽出、上書き/追記/番号移動で原バイトを保持する。decoderはKey位置に加え原0x80/k/bを復元し、リテラルU+0080とは区別する。3件が全成功（同-engine-integrated.log、実行exit0）。既存engineテストの文字列比較はas_strへ明示し、観測上の文字列の期待値は不変。新しいto_bytesテストはそれと別に原バイトをassertする。engine全テストも成功（同-engine-suite-round2.log、ハンドル7027）。
- 予備viewにnative6状態を根拠とした短行とcheckpoint後の長行の2先行テストを追加し、両方失敗（同-view-before.log）。Lineへ原バイト照会を加え、通常描画とLineIndexの幅計算を同じ<xx>表示へ接続すると、2件と既存view全テストが成功（同-view-after.log、実行exit0）。Unicode C1と生0x80の表示幅は同じだが、þ/ÿと生FE/FFの幅は区別する。ファイル保存/clipboardのByteText適用、予備全workspaceと性能はまだ未完了。主作業ツリー109ソースは引き続き固定。
- core/engine/viewを接続した予備コードでは、macro全893件と元のput/yank2反例の計895全状態を、4つの隔離ptyで診断中（/tmp/rust-vim-raw-macro-sweep.log、ハンドルは次のログ参照）。観測byte列/マークの変換はdiff-driverの出力境界だけで行い、内部PosはUTF-8のままにした。全状態比較のフィールドは削らない。正式主ツリー全CIとは別の予備検証で、反映前に再検証する。

- 予備macro診断895/895全状態一致（/tmp/rust-vim-raw-macro-sweep.log、ハンドル67664 exit0）。core/engine/viewを接続した原バイトput/yankの2反例も含む。ここから予備保存とclipboardへ接続を進めた。主ツリーの協調再生全CIは通常差分全件とundo809件まで成功し、同じハンドル4513で反復差分を続けている。
- clipboardのnative観測は/tmp/rust-vim-raw-clipboard-native.json/logの3状態、同-execution-native.json/logの2状態（ハンドル16921 exit0）。UTF8_STRINGと_VIMENC_TEXTのutf-8とも、生80kbやFE/FFをpで本文へ保持する。実行@+では生FE/FFはUTF-8のþ/ÿへ変換して挿入し、80/k/bはBackspaceとして処理する。既存のKey::Charへの復号でこの挿入時の変換に合うため、RawByteキーの型は追加しない。最初のnative-onlyプローブは置換した既存script末尾の「matched」表示を残していたがRust比較はしていない。ログ末尾をnative観測だけと訂正し、差分一致数には数えない。
- 予備codecはUTF-8の未復号バイトをByteTextで保持し、raw payloadのwire往復を追加した。旧testのb"\0utf-8\0\xff"は「不正UTF-8なので拒否」というStringモデルの仮定だったが、nativeが同じUTF-8バイト列を受け入れるため正しくない。ケースを消さず、別のlossless受理テストへ移して原byte FF/Charwise/同一wireの3条件をassertする。空/不正motion/未知encodingの既存拒否3ケースは維持する。Header validationを緩めて通す変更ではなく、由来を保持できる型への接続でnativeの実データを受け入れる。両selectionのraw貼付/実行を将来の正式コーパスへ12件追加し、予備clipboardは258件へ増やした。
- 予備ファイル保存の先行3テストは全失敗（/tmp/rust-vim-raw-save-before.log、ハンドル68241 exit101）。UTF-8の生80がC2 80へ変わり、Shift_JISのWHATWG変換はU+0080を80へ書いてnative CP932のE513と食い違い、EUC-JPのUnicode C1は逆に表現不可となった。Snapshot.byte_textを保存境界へ渡し、UTF-8の原バイト・改行形式・CP932/EUC-JPのraw拒否・Latin1を分けて元ファイル変更前に変換する。3件は修正後成功（同-save-after.log）。CP932のUnicode C1拒否/SAFE保持も追加した。予備全workspaceは314テスト成功、clippyは残った同型.into()3箇所を除いて成功（同-workspace-round2.log/-clippy-round2.log、ハンドル53808）。実際の予備アプリのpty-raw.pyは2件の描画・生80とUnicode U+0080の異なる保存bytes・termios復元が成功（同-pty.log）。
- EUC-JP C1の一般化はnative全32値で反証した（/tmp/rust-vim-euc-c1-native.json/log、ハンドル21440 exit0）。8E/8FはSAFEを保ち、他30値はa+当該byte+bc+LFを出力する。新規32値回帰は最初8Eを成功させて失敗（同-before.log、実行exit101）したため、SS2/SS3の2制御値を変換エラーへ合わせた。ケース/期待値を変更せず再検証中。予備258件clipboardの全状態/公開wireもこの修正後に検証する。主ツリーのソースや検証中バイナリは変更していない。

- 予備保存の5件（EUC-JP全C1 32値/SS2・SS3拒否、CP932 Unicode C1拒否、raw UTF8/Dos保存、元ファイル保全を含む）が成功（/tmp/rust-vim-euc-c1-after.log）。予備全workspaceは315 Rustテスト/ignore0、全target/feature clippyはexit0（同-raw-workspace-round3.log/-raw-clippy-round3.log）。予備258件clipboardはハンドル96718（/tmp/rust-vim-raw-clipboard-full.log）で実行中。先の895 macro診断はexit0。追加ケースは旧893件/246件を残し、macro895件/clipboard258件へ拡張した。予備の全CI・全既存差分・性能は未完了で、主ツリーへは未反映。
- 原バイト予備コードのrelease/全feature性能も、別target（/tmp/rust-vim-raw-target）でこれから計測する。ソース115件のmanifestは/tmp/rust-vim-raw-stage-source.json、ログは/tmp/rust-vim-raw-bench.log。これは主作業ツリーの既存性能（ハンドル2296 exit0）と別の証拠であり、主ツリーの未コミットCtrl-C実装の成功数へ混ぜない。

- 協調再生の正式CIログは最終OKまで到達した。全298 Rust/ignore0、全pty（macro8+interrupt5、clipboard6、undo7、repeat4）、空保存14件、通常2671/マーク78/事前レジスタ36/Blockwise853/特殊480/指定差異2、undo809、repeat2943、macro893、clipboard246、マークTransaction63+undo189+編集後4、Python4が成功。再開時にハンドル4513と39587は失効し、psにも該当プロセスがなく終了済みと確認した。CIの厳密な終了値は再取得できず、exit0を直接観測したとは記さない。set -euのスクリプト末尾と全ゲートの成功ログを照合し、必須fmt/clippy/全workspace/Python4を再実行して個別exit0を確認（/tmp/rust-vim-interrupt-revalidated.log/.json、ハンドル73006）。109ファイルのハッシュも全一致。今後の長い検証は終了値を一時JSONへ保存し、セッション失効に備える。最終cloneのゲートは別の未達事項として保持する。
- 今回の主ツリー20変更ファイルを検証した。Rust9件（rust-vim/examples/clipboard-driver・src/main、engine/examples/diff-driver・src/input・input_queue・lib・macros・terminal_input・tests/interrupt）は影響crate/全workspace/差分/ptyでexecuted。Python5件（differential・differential-macro・differential-clipboard・pty-macro・pty-interrupt）とShell1件（ci.sh）は全CI内でexecuted。文書5件（design・decisions・progress・implementation-checklist・third-party）は仕様/観測/実装/残件を照合してinspected。全差分を読み、git diff --check成功。Ctrl-CのDEFERRED marker1件は実装と回帰で解消し、原バイト往復の既存marker1件は未チェック項目と一致する。主ツリーの変更ファイルにUNVERIFIED残件0。goal全体はactive/PARTIALであり、原バイト/Visual/M2通過条件/M3〜M5/最終cloneはDEFERRED。
- 原バイト予備315テストと895 macro/258 clipboard/pty2件は成功。性能は全10条件×100サンプルがpassed、Criterion全10条件の完了ログを確認したが、39587の終了値はセッション失効で未取得。予備最大起動2.615747ms、100MB読込最大ASCII182.793169ms/Unicode223.790695ms/単一行209.916783ms、入力の最大p99は単一行先頭0.487092ms（最大サンプル0.539760ms）。生データ/tmp/rust-vim-raw-observations.json、ログ/tmp/rust-vim-raw-bench.log、バイナリSHA-256は7e3414c5eb4080ed461faaa47617fafc39e009fb0498d6b7507cc4f50b4414ac。予備115ソースも変化なし。全既存差分と主ツリーでの再検証が残るため、原バイト項目は未完了のまま。

## 原バイト対応の主ツリー接続

- 634ae0bの後に新規4回帰ファイルを先に追加し、coreでByteText/API未定義のexit101を確認した。予備コードの31ソース（4回帰以外）を115ファイルのmanifest/Cargo.lockへ照合して接続し、fmt/全workspace/clippyを主ツリーでも実行した。新しいRawByteキー型は不要とnativeで確認し、マクロ中の未復号FE/FFは従来のKey::CharとしてUnicodeへ変換する。
- 見直しでnative_byte_columnがpos_to_byteを通すと、編集でUTF-8の途中に残った既存マークを観測できずpanicすると判明した。abc/mark列3へ日をpする全状態比較がexit101で再現（/tmp/rust-vim-raw-mark-probe.log/-failures.json）。原バイト編集のマーク保持、編集後設定したマークのundo、Unicode途中列の3先行テストは全失敗（同-mark-core-before.log）。編集のMarkPolicy計算を元byte列へ変換してから行い、編集後の内部UTF-8へ戻し、undoの保存/現在マークも対応する本文の座標で変換して修正。core全47テスト成功、追加32全状態は一致（同-mark-core-after.log/-mark-matrix.log、ハンドル17209）。
- 同じ幅の監査で上下移動が原バイト/C1の4セルを数えず、nativeより左へ移る2反例を捕捉（同-motion-before.log/-motion-failures.json）。5種の原byte/Unicodeでの先行unitが失敗（同-motion-unit-before.log）したため、Raw/C1/ASCII制御を表示と同じ幅にして希望桁を解決した。新しいscripts/differential-raw.pyはマーク5点と72組の編集/undo/モーションを全状態比較し、全一致。主ツリー全319テスト/ignore0、clippyも成功（同-main-workspace-fixed.log/-main-clippy-fixed.log/-main-matrix.log、ハンドル23794）。範囲/UTF-8検証や比較項目は緩めていない。
- 予備の性能は取り込み後のマーク/モーション修正前の値であり、主ツリーの新しい測定と区別する。これから正式CIを実行し、全既存コーパス、macro895、raw72、clipboard258、pty-raw2を含めて検証する。


## 原バイト対応の正式検証（実行中）

- 実行開始時のRust/Python/Shellソース116件を/tmp/rust-vim-raw-main-source.jsonへ固定し、主ツリーのソースを変更せずCI/性能を実行。CIは/tmp/rust-vim-raw-main-ci-result.json/log、性能は/tmp/rust-vim-raw-main-bench-result.json/logへ、ラッパーが起動PIDと終了値を原子的に保存する。これにより対話セッションが失効しても終了値を確認できる。
- sh scripts/bench.shは2026-11-06T02:27:55Zにreturncode0。全feature releaseの10条件×100サンプルとCriterion全10条件が完了した。起動最大5.212934ms（p99 3.363965ms）、100MB読込最大ASCII287.065962ms/Unicode240.954511ms/単一行209.387919ms。入力の最大p99は単一行先頭0.615858ms、最大サンプル0.869763ms。30/1,000/p99 16msの目標内。生データは/tmp/rust-vim-raw-main-observations.jsonへ保存。これは取り込み後のマーク/上下移動修正を含む主ツリーの値である。最終cloneゲートではない。
- CIは全319 Rustテスト/ignore0とpty（既存全件、raw2、interrupt5）、空バッファ保存14件まで成功し、通常編集の全状態差分を続行中。全CIの終了はまだ確認しておらず、項目のチェック/コミットは待つ。
- 待機中の次単位は一時コピー/tmp/rust-vim-marks-stage-gjk8awht、専用target=/tmp/rust-vim-marks-targetで予備実装。主ツリーの検証を固定するため、予備コードの上書きは禁止。まず名前付きローカルマークのm、正確な列へのbacktick、行頭へのquote、d/c/yとの組合せ、dotの現在マーク参照を対象とする。parser/input/motion/operator_motion/repeatとtests/mark_commands.rsの6ファイルに予備変更、scripts/differential-mark-commands.pyの1ファイルを追加し、全状態比較282件を実行中。これらはUNVERIFIEDな予備コードで、Visual、特殊/ファイルマーク、M2全通過条件を完了したとは扱わない。
- 予備mark_commandsの先行4件は3失敗/1成功（/tmp/rust-vim-mark-command-before.log、exit101）、実装後は4成功（同-after.log、exit0）。初回起動のtarget未作成によるsymlinkエラーはテスト実行前の環境不備であり、失敗再現数へ含めない。native16状態は/tmp/rust-vim-mark-command-native.json。固定Vim src/mark.cのsetmark_posを読み、特殊/ファイルマークとWindowの前コンテキストは名前付きローカルマークと所有先が異なると確認した。次の予備接続時にその境界を設計し、参照箇所をthird-partyへ記録する。人の確認待ちは既存4件のみ。

- ローカルマーク予備の初回282状態比較は270一致/12不一致（同-matrix-result.json、returncode1）。不一致の全てがregisters.1であり、本文・カーソル・名前付きマークは一致した。固定Vim normal.c/ops.cでmark motionのuse_reg_oneと小削除への二重記録を確認し、1行内削除の先行unitを追加してexit101を再現（同-numbered-before.log）。record_with_numberedへ明示的な属性を渡し、修正後は5unitと全target/feature clippyがexit0。元の282全状態を再実行して282/282一致、returncode0（同-matrix2-result.json/log、ハンドル50514）。予備変更はoperator/registerを含むRust8ファイルとPython1ファイルの計9件。前段の「6ファイル+1追加」は列挙時にoperator/registerを含める前の数である。主ツリーへ未反映で、全workspace/既存差分/正式CIは未実施。予備9件は/tmp/rust-vim-mark-prototype-282に保存し、manifestは同-source.json。今後のVisual予備作業で上書きしてもこの根拠を混同しない。


## 次単位のVisual予備実装（主ツリーへ未反映）

- raw正式CI中に同じ一時コピーでVisual予備を開始。local markの9件は/tmp/rust-vim-mark-prototype-282へ退避済みで、上書きしない。最初のengine Visual4テストはMode::Visual未定義でexit101（/tmp/rust-vim-visual-before.log）。Mode::Visualにanchor/kindと再生中の区別を持たせ、v/V/d/c/y/Escape、VisualのEOL、dotの形状を接続し、4件成功（同-after1.log）。物理/保存Ctrl-CもVisualを抜ける先行回帰を追加した。
- 保存済みnative144状態は26名前付きマークに<>[]と特殊レジスタ.:/を足した全状態。diff-driverへ任意の追加観測マーク引数を足し、最初の比較0/144から操作マーク/特殊マーク追従を接続して130/144、残りを個別に切り分けて144/144へ到達した（同-probe1/2/3.log）。失敗を繰り返す前に差分フィールドを抽出し、dot時にVisual範囲を短い行へ切り詰める規則、saved <>を新しい範囲へ上書きしない規則、反復した行削除の操作開始列をnativeとops.c/mark.cで確かめた。
- 追加native6状態でEOFを含む150状態へ広げると148/150一致（同-probe4.log）。EOFの見かけの改行は[]の端点には表れるがレジスタ本文へLFを足さない、という2反例だった。先行unitを失敗させて（同-eof-before.log、exit101）修正し、engine7件成功（同-eof-after.log）。Virtual EOFを現物の改行として保存する設計は採用しない。元の144状態/追加6状態/全観測フィールドは残す。
- viewの選択スタイル4件はStyle::Visual未定義で失敗（同-view-before.log、exit101）後に全成功（同-view-after.log）。全角/Tab/折返し/行末1セル/Escape解除を検証する。新しい選択行fillで画面外EOL時にpaintが進まず停止する経路を読み、単体1件でtimeout3秒/exit124を再現（同-fill-before.log）。可視下端判定を入れ、全5件成功（同-fill-after.log、exit0）。これは予備コード内の不具合修正で主ツリーに持ち込んでいない。
- 予備の最初の全workspaceはexit0（同-workspace.log、ハンドル49859、全件/ignore0）、clippyはVisualの入れ子ifにcollapsible_ifが1件（同-clippy.log、exit101）。警告抑制せず条件を結合した。後続の新規回帰を含む全workspace/clippyはこれから再確認する。
- 720全状態のnative比較を/tmp/rust-vim-visual-matrix-result.json/log（ハンドル12162）で開始。実行中のdiff-driverバイナリは固定し、その後のRust修正を再ビルドして混ぜない。最初の日本語反例から、形状の列は書記素数でなく表示セルを使うとops.c/getvvcolで確認した。またnative6状態（同-count-native.json）はVisualの3.で選択幅を3倍にしないことを示した。表示列/カウント/反復形状の保持/Ctrl-Cの先行3件はexit101（同-columns-before.log）で再現後、全engine Visual10件が成功（同-columns-after.log、exit0）。この修正は720比較の旧バイナリへ混ぜず、初回完了後に全件再実行する。
- Visual text object、カウント付き再選択、特殊/ファイルマーク、拡張したnative全コーパス、ptyと主ツリー接続はDEFERRED。予備実装の全ソースはUNVERIFIEDであり、チェックリストを閉じない。参照したops.c/mark.cと設計変更は取り込み時にthird-party/decisions/designへ記録する。主ツリーraw116ソースの固定は継続中。


## 原バイト対応の正式完了と次の予備作業

- sh scripts/ci.shは2026-11-06T03:02:54Zにreturncode0（/tmp/rust-vim-raw-main-ci-result.json/log、ハンドル77162）。全319 Rustテスト/ignore0、全target/feature clippy警告0、fmt、全featureビルド、全既存pty、追加raw2、interrupt5、空バッファ保存14件が成功。通常2671/事前マーク78/事前レジスタ36/Blockwise853/特殊レジスタ480/指定差異2、undo809、repeat2943、macro895、raw72、clipboard258全状態+公開wire、clipboard pty6、マークTransaction63+undo/redo189+編集後4、Python4件も成功した。比較フィールド、以前のコーパス、数値目標は維持した。
- 性能のreturncode0と前記10条件×100サンプル/Criterion10条件を再確認。起動最大5.212934ms、100MB読込最大287.065962ms、入力最大p99 0.615858ms。releaseバイナリSHA-256は74fcce1f127d76199b0c9c8a86fa392deb3d0157caad28d2fd6972ad548dc308。開始時116ソースのSHA-256は全一致し、並行したVisual予備は別ディレクトリ/別targetである。最新cloneでの最終ゲートは未実施で、今回の通常作業ツリーのゲートと混同しない。
- 主ツリー43変更ファイルを全て読み戻した。Rust33件はcore/engine/view/IOと回帰・観測アダプタを正式CIでexecuted、Python4件（raw/pty-raw/macro/clipboard差分）とShell1件（ci.sh）も同CIでexecuted。文書5件（design/decisions/progress/checklist/third-party）は実装・native観測・実行結果との照合でinspected（文書のため実行対象なし）。git diff --check成功。原バイトDEFERRED marker1件を検証済み項目とともに解消し、この単位のソースにUNVERIFIED残件0。43 changed / 43 evidenced。原バイトの単位はDONE、goal全体はactive/PARTIAL。人の確認待ち4件に変更なし。
- Visual予備の720状態比較は初回611一致/109不一致、次625/95、次699/21、次707/13と診断を進めた。日本語yankの]はUTF-8最後のbyte、空削除では既存]を更新しない、削除中間行の<>は無効化せず結合する、というnative回帰を加えた。core2件は1失敗/1成功から2成功、engineの先行2件も失敗後に成功。linewiseの<>列は実座標と分けてgetterで導出し、undoノードへVisual種類を保持した。undoの[]は保存値の復元ではなく、undo.cの行範囲計算へ合わせた。新規unit2件は失敗後に成功。空Transactionの既存undoテストが計算途中の0終端で失敗したため、変更範囲なしではop marksを更新しないよう修正し、core/engine全件が成功（/tmp/rust-vim-visual-undo-after2.log、ハンドル51755）。
- 次にTab上のカーソルはセルの右端を使うというnative反例lv$d.を切り分けた。先行unitはexit101（同-tab-column-before.log）、修正後engine Visual17件が成功（同-tab-column-after.log）。保存済みnative183状態（Visual144+EOF6+undo24+初期特殊マーク6+中間行3）は全フィールド一致（同-probe5.log）。word wはVisualではEOF位置も選べる先行unitを追加し、失敗後に修正した（同-word-eof-before/after.log）。TextObjectのVisual拡張は未実装で、native10状態だけを/tmp/rust-vim-visual-object-native.jsonへ保存済み。
- 端末の新規スタイルテストはNO_COLOR環境で色列がCSI mとなり、選択の背景がDefaultのままという失敗を再現した（同-workspace2.log/-color-diagnosis.log）。配色だけの強調を反転属性へ変更した。同じx/tilde/通常セル/差分解除のケースを残し、色の有無ではなく実際のinverse属性の設定/解除をassertして全6 TUIテストが成功（同-inverse-after.log）。独立した強調の可視性の要件は維持し、ANSI色を強制して環境を無視する方式にはしない。
- 予備720状態の5回目は720/720でreturncode0だったが、並行したcargo test --workspaceがexamplesの実行ファイルも更新し得ると判明した。これらの予備集計は診断履歴であり、固定版の最終完了の根拠へ使わない。differential.pyへRV_DIFF_DRIVERのパス指定を追加し、以後はビルドしたELFを/tmp/rust-vim-visual-diff-driver-frozenへコピーして固定する。主ツリーraw CIはソース固定でdebug examplesを更新する別ビルドを実行しておらず、この問題の影響を受けない。
- 予備の再検証は/tmp/rust-vim-visual-stage-validate-result.json/log、ハンドル71088で継続中。fmt/clippy/全workspaceは全349 Rust/ignore0で成功し、固定ドライバによる183状態も成功した。開始ソースとELFのhashは同-stage-frozen.jsonへ保存。固定ドライバで720全状態、既存ローカルマーク282状態、Visual pty6件、終了時のソース/ELF不変を確認するまで予備実装を完了としない。反転解除の制御列と既存ptyの観測トークンの照合もここで確認する。予備のソースは主ツリーへ未反映である。

<!-- #TODO(agent): DEFERRED M2 finish special/file/context marks, full 10000-case corpus and automatic minimization gates before M3. -->


## Visual基本予備の固定版検証とチェックポイント

- 原バイト対応は31f1873でコミットし、主ツリーの実装ソースは正式CIと性能の成功時から変化していない。goalはactive/PARTIALのまま。
- 予備の固定版ゲート（/tmp/rust-vim-visual-stage-validate-result.json/log）はfmt/clippy/全349 Rust/ignore0、固定ELFの183状態、Visual720状態、ローカルマーク282状態の全一致まで成功し、Visual ptyの最初の描画待ちでreturncode1になった。125ソースと固定ELFのSHA-256は終了後も全一致した。これはネイティブ比較の失敗ではなく、新しいNoReverseが毎セルのMoveTo/ResetColor間へ入り、既存ptyの初期描画トークンを分断する問題だった。
- rv-tui/src/lib.rsの反転解除を、直前に描いたVisualセルから非Visualセルへ切り替わる位置へ移した。初期化/描画の末尾/端末復元でも反転を解除する。選択反転の6 TUIテストは成功。既存ptyのトークンは変更せず、同じ位置・本文の描画を再び観測できるようにした。
- 次のpty失敗はEscape前後で同じカーソル位置を待つ新しいVisualケースだった（同-tui-pty-after.log）。未確定Escapeの途中描画を解除完了と誤認し、続く:wqのコロンをAltと解釈してしまった。単体のEscape実装は正しく、新しいptyケースの待機条件が不足していた。同じ6入力/保存byte列/termiosの期待値を維持し、vl-Escapeだけは通常スタイルに戻ったaの描画を待つように強化した。6件は全成功（同-tui-pty-after2.log、ハンドル59879 exit0）。
- 変更は125ソース中rv-tui/src/lib.rsとscripts/pty-visual.pyの2件だけと確認し、core/engine/view/比較ハーネスと固定ELFは変化していない。追加ゲートはfmt、全target/feature clippy警告0、全workspace349 Rust/ignore0、既存smoke/load/save/key/undo/repeat/macro/interrupt/raw/clipboardの全ptyとVisual6件が成功（/tmp/rust-vim-visual-post-tui-result.json/log、2026-11-06T03:08:30Z returncode0、ハンドル74858）。差分2件と実行コマンドは同-post-tui-evidence.jsonへ保存した。変更と無関係な固定ネイティブ比較を繰り返して結果を混ぜていない。
- 125ソースとCargo.toml/Cargo.lock/各crateのCargo.tomlを/tmp/rust-vim-visual-basic-checkpointへ退避。現在のstage、各SHA-256、固定ドライバ、基点31f1873は同.jsonへ保存。ここまでの検証はVisualの基本操作の予備証拠であり、主ツリーへ未反映、Visual全体の完了とはしない。
- 次はVisualのiw/aw/quote/paren拡張、カウント付きv/V再選択、特殊/ファイルマーク、全モーション/undo/マクロとの組合せを進める。現在のpush_visualは未対応のNormalコマンドも通すため、選択中の編集でanchorが不正にならないよう、対応操作をmodeごとに整理する必要がある（読取で発見、未実装/未検証）。この境界は先行回帰から扱い、nativeで未確認の動作を仮定してチェックを閉じない。M2の全機能込み生成10,000件、M3〜M5、最新cloneの最終ゲートは引き続きDEFERRED。人の確認待ちは既存4件のみ。


## Visualテキストオブジェクト予備の継続

- 前goal turnは原バイトの31f1873と記録のb244108をコミットし、Visual基本の固定版検証を進めたためprogress。再開時に作業指示と本記録を読み、主ツリーがクリーン、予備125ソースがbasic-checkpoint.jsonのSHA-256と全一致することを確認した。
- 今回のT2範囲はVisualでiw/aw/quote/parenを既存選択へ適用・拡張することと、modeごとの受付を分けてanchorの不変条件を守ること。coding-explore/implement/debugの既存手順で予備stageを継続する。M2全体、特殊/ファイルマーク、カウント再選択、生成10,000件、M3〜M5はDEFERRED。既存のVisual基本チェックポイントと固定ドライバを上書きしない。
- 先行engine visual_objects 2件（word6キー列とparen2キー列）はInsertへ入って失敗（/tmp/rust-vim-visual-object-before.log、exit101）。SelectVisualObjectをParser/Command/実行へ接続し、text_object/visual.rsでCursorと既存word/paren境界を使う。最初は子module関数の可視性を狭くしすぎたためビルドで失敗（同-after1.log）し、crate内へのexportへ修正後2件成功（同-after2.log、exit0）。
- quoteのnative8状態を/tmp/rust-vim-visual-quote-native.jsonへ保存。既存選択が引用符内側なら次i"は引用符を含み、終端が引用符なら次の引用を探索する規則を固定Vim textobject.c/current_quoteで確認した。先行quote unitはexit101（同-quote-before.log）。raw byte/Unicodeを区別するPhysicalLineと元byte->内部位置の対応を使い、選択方向・既存quote・空白の規則を実装して3件成功（同-quote-after.log、exit0）。保存済みword/paren10+quote8の18全状態は固定したobject-driver-1で全一致（同-object-probe1.log）。
- oA-Escape-v-u-y-Escapeの途中で、NormalのundoがVisualのanchorをバッファ外へ残すことを先行不変条件テストで再現（同-mode-boundary-before.log、exit101）。Visualでは指定されたmotion/object/d/c/y/v/V/m以外のNormal用実行を通さず、履歴移動/マクロ/Insert等への誤配送を防いだ。新規4unitは全成功（同-mode-boundary-after.log）。Visualの対応範囲外の操作をVim互換の完了項目として数えない。
- 新しいscripts/differential-visual-objects.pyは1728入力を定義し、全26名前付きマーク+<>[]、全レジスタ+.:/、本文・cursorを維持して比較する。正常テストを縮めず、v/V、d/c/y、前後向き、空行/Unicode、繰り返し/数値objectを追加した。nativeの採取は/tmp/rust-vim-visual-object-oracle-result.json/log（ハンドル78100）で実行中。各観測を同-oracle.jsonlへ逐次保存し、完了時に同-oracle.jsonへ保存する。これはnativeのみの採取でありRustとの一致数には数えない。追加の反例修正では保存した全状態を再利用し、最終版では同じ1728入力をライブ比較する。基準コードはVim8.2のtextobject.c/current_word/current_quote/current_blockで、取り込み時にthird-partyへ記録する。
- 主ツリー実装はまだb244108から変更せず、Visualの新規7変更ファイルは予備コードのUNVERIFIED残件。関連crate、全workspace/fmt/clippy、全追加コーパス、主ツリーへの接続を終えるまでチェックはしない。


## Visual objectの追加反例とライブ検証

- 1728 native状態の採取は/tmp/rust-vim-visual-object-oracle-result.json/log（ハンドル78100、2026-11-06T03:22:17Z returncode0）で完了。段階的な固定ELF診断では最初の436状態が424一致/12不一致で、EOFに足りない2iw/2awが最初の選択のanchorを失っていた。先行unitをexit101で再現（同-word-partial-before.log）し、成功/失敗ともanchorとcursorを返して途中の拡張を保持するよう修正。5unit成功（同-word-partial-after.log）。その後741/741、1179/1179の採取済み全状態が一致した。
- ネストしたa(a(の48 native状態を追加すると36一致/12不一致。Visualでは既に選択した開き括弧を飛ばさずに探索するのではなく、その位置からfindmatchを始めることをcurrent_blockで確認した。先行unitはexit101（同-nested-before.log）、通常operatorの挙動を変えずにparen_fromの探索開始だけを選べるようにして6unit成功（同-nested-after.log）。通常parenは従来どおりskip_opening=trueで呼ぶ。
- 1728+48全状態で残った36件は全て多行parenの閉じ括弧前のindent。通常operatorのexclusive行頭からVisualのinclusive端点へ変換する際、declが前行の改行も飛ばしていた。先行unitはexit101（同-paren-newline-before.log）。最初の文字列置換はfmt済みの行に一致せずコードが変わっていなかったため、同じ失敗を読み戻しで診断し、文脈付きpatchでdecによる前行EOLを保持して7unit成功（同-paren-newline-after2.log）。
- 結合文字付きquote3状態のnative端末出力を/tmp/rust-vim-visual-combining-native-{0,1,2}.ansiへ保存し、vt100でセル属性を採取（同-native.log）。quoteに付いた結合文字の選択も、その表示セルを強調する。view先行unitはexit101（同-object-combining-before.log）、描画の範囲をbyte始点の包含から書記素との交差へ変え、全6 view Visual unit成功（同-object-combining-after.log）。
- Unicode/C1/原バイトquote87状態とUnicode反復36状態を追加し、コーパスは元1728を残して1851入力へ拡張。最初は1849一致/2不一致で、quote+結合文字を含むd/cのdotだけが1セル不足だった（同-object-probe5.log/-object-failures5.json）。先行unitをexit101で再現（同-object-repeat-before.log）、希望桁のprefixを「書記素の始点」ではなく「完了した書記素」まで数え、部分書記素の選択開始セルを正しく求める。新規8unit成功（同-object-repeat-after.log）。
- 正式な予備ゲートのfmt/clippy/全workspaceは全358 Rust/ignore0、全featureビルドが成功（同-object-final.log）。一時ラッパーrunpyのimportパスが欠け、native開始前にModuleNotFoundErrorでreturncode1となった。stageソース/固定ELFは不変と確認し、ラッパーだけのsys.pathを修正して/tmp/rust-vim-validate-visual-objects-resume.pyから再開（ハンドル36060、同-object-final-resumed-result.json/log）。1851/1851保存状態に続き、同じ1851入力のライブ比較も全一致済み。旧Visual720/ローカルmark282/pty6と最後のハッシュ照合を完了するまで成功の全体集計は保留。object本体は固定中で変更しない。

## 次のカウント再選択の予備作業

- 検証待ちのobject本体を固定したまま、全ソース/Cargoの不変を確認して/tmp/rust-vim-counts-stage-sv_ogfsoへコピーし、targetも分離した。Vim normal.c/nv_visualとops.c/reselを確認し、操作した選択の種類/大きさをグローバルに記憶し、Escapeだけでは更新しないと確かめた。要求キーが2Vでも前の操作がcharwiseならcharwise、前がVなら2vでもlinewiseになる。
- native84状態は同-visual-counts-native-result.json/log（ハンドル66708 returncode0）、先行2unitは1失敗/1成功（同-visual-counts-before.log）。Editor.last_visualを操作時だけ記録し、カウントで幅/行数を再選択するようにして全2unit成功（同-visual-counts-after.log）。固定count-driver-1で84/84全状態が一致（同-visual-counts-probe1.log）。大きいカウント/非ゼロ列/終端/別のEscape選択を足した288 native状態もreturncode0（同-visual-counts-extra-result.json/log、ハンドル73687）。
- 288のうち285一致/3不一致は、末尾行のlinewise削除の[]が新EOFへclampされる点だけだった（同-visual-counts-probe-full1.log/-visual-counts-failures1.json）。nativeは削除した元の行番号を残す。先行unitを失敗させ、Countコピーのoperate_visualでop marksの行clampを除き、全3unit成功（同-visual-tail-marks-before/after.log）。この変更は固定中のobject本体へまだ戻さない。追加history32 native状態を採取し、現在のカウント/末尾/undoの組合せを次に比較する（ハンドル36942、同-visual-count-history-native.json）。
- 読取で疑ったVのEOLについては、nativeのv$/V$/V6lのいずれもcursorセル(0,6)で、misc2.cのone_moreも全Visualを対象とすることを確認した（同-visual-eol-native-{0,1,2}.ansi）。既存のEOL許容は正しく、Vだけを行末文字へ戻す変更はしない。新しい推測を無検証で実装しない。
- 追加の予備ファイルは引き続きUNVERIFIED。特殊/ファイルマークと全M2 corpus、M3〜M5、最終cloneはDEFERRED。人の判断・新たな確認待ちは不要。


## Visual予備の正式結果と主ツリー接続

- objectの再開ゲートは2026-11-06T03:42:15Z returncode0（/tmp/rust-vim-visual-object-final-resumed-result.json/log、ハンドル36060）。元の-final.logのfmt/clippy/全358 Rust/ignore0、全featureビルドに続き、固定ELFで保存1851状態と同じ1851入力のライブ比較、既存Visual720、ローカルmark282、Visual pty6、全source/Cargo/ELFの不変を確認した。途中の一時ラッパーのimport失敗は保持し、成功に読み替えず、修正後の再開結果と分ける。
- カウントの追加history32を含む320状態では310一致/10不一致で、全て非ゼロ列からの行選択削除のundo/redoカーソル列だった（同-visual-counts-probe2.log/-visual-counts-failures2.json）。VimはVisualのlinewise開始列を0へ正規化して履歴へ保存する。先行unitをexit101で再現し、Countコピーのoperate_visualのfirst.byteをlinewiseだけ0へ揃え、4unitが成功（同-visual-line-undo-before/after.log）。反復LineDeleteのop marksはanchor列を保持する既存規則を別に残した。
- Countコピーのゲートは2026-11-06T03:46:49Z returncode0（/tmp/rust-vim-visual-counts-final-result.json/log、ハンドル10244）。fmt/clippy/全workspace362 Rust/ignore0、全featureビルド、固定ELFで保存2354状態（counts320+objects1851+基本183）が一致。counts320のライブ比較、Visual pty6、macro pty8と全source/Cargo/ELFの不変も成功した。モード/形状の記憶、32bit列計算、末尾の[]、非ゼロ列からのhistoryまで同じ全状態で確認した。
- 主ツリーに新規6回帰ファイルを先に追加し、coreでset_visual_marks未実装のexit101を確認（/tmp/rust-vim-visual-main-before.log）。Count版manifestへ全ソース/Cargoの一致を確認し、診断用probe-visual-saved.pyを除く27追加ソースを取り込んだ。先行6件は同一内容のまま保存した。CIへ新規Visual ptyとVisual基本/objects/counts/localmarkの全コーパスを追加した。既存コーパス/観測フィールド/期待値/数値目標は維持する。
- 取り込み後の主ツリーfmt、全workspace、全target/feature clippyは全てexit0（同-main-fmt.log/-main-workspace.log/-main-clippy.log、ハンドル42858/65980）。次に主ツリー全CIとrelease性能を実行する。予備の成功をそのまま主ツリー正式ゲートの成功と数えず、結果/ソース固定を照合してからチェック/コミットする。マークの特殊/ファイル形式と全M2の生成10,000件、M3〜M5、最終cloneは残す。


## 主ツリーのVisual正式ゲート開始

- 141ソース/Cargoを/tmp/rust-vim-visual-main-source.jsonへ固定。全CIは同-main-ci-result.json/log（ハンドル54197）、性能は同-main-bench-result.json/log（ハンドル6200）。ラッパーがPID/開始/終了値を保存する。RV_DIFF_DRIVERの診断用overrideをCIでは解除し、同じ主ツリーで生成したdriverだけを使う。今後のRoot debug再ビルド/ソース変更は完走まで行わず、release計測と文書更新だけを分離する。
- CIは全362 Rust/ignore0と既存/Visualの全端末テスト、空バッファ保存14件まで成功し、従来の全状態コーパスを実行中。性能は計測中で、終了値前なので目標達成の集計へ加えない。
- マーク残件の別コピーを/tmp/rust-vim-mark-commands-stage-1ssx_oe2へ作成。基点141ソースの一致を確認し、.git/targetを含めずgitのtracked/untrackedファイルを複製した。主ツリーの検証とコードを混ぜず、特殊マーク、PC mark、file marksとNormal操作のマーク更新をnativeから切り分ける。

## Visual性能の完了と次のマーク調査

- 主ツリーのsh scripts/bench.shは2026-11-06T04:01:44Z returncode0（/tmp/rust-vim-visual-main-bench-result.json/log）。全feature releaseの全10条件×100サンプルとCriterionが完了。起動最大2.280467ms（p99 2.138841ms）、100MB読込最大ASCII192.686235ms/Unicode256.567089ms/単一行209.587341ms。入力の最大p99は単一行先頭0.736916ms、最大サンプル0.909367ms。30/1,000/p99 16msの全目標内。原データを/tmp/rust-vim-visual-main-observations.jsonへ保存し、141ソース/Cargoはmanifestと全一致。最終cloneの検証とは分ける。
- 主CIは引き続き実行中。次の予備stageだけで特殊マーク81状態をnative採取し、/tmp/rust-vim-special-marks-native.json/logへ保存（ハンドル76314 exit0）。観測のdouble quoteマークはVim式の引用符が壊れてTimeoutErrorとなることを再現（同-mark-quote-before.log、ハンドル5847 exit1）。既存vim_quoteでマーク名ごと引用する最小修正後、同じ状態と全特殊名を採取できた（同-mark-quote-after.json）。主ツリーの比較ハーネスは固定中で変更していない。
- 大文字・数字マークは削除された行を保持し、undo時は小文字のように復元せず行挿入へ追従する。予備coreの先行回帰はAPI名の誤記を直した後、期待Some/実際Noneでexit101（同-file-marks-before2.log）。削除追従とundo保存対象を分けた修正後のcore全件は成功（同-file-marks-core-after.log）。変更の読取でVisual専用getterの条件まで広がった箇所を発見し元の条件へ限定、coreを再検証中。予備は未反映/UNVERIFIED、マーク全体の完了ではない。

- 予備のfile markは先行engine7件のうち大文字/数字2件が失敗（同-file-marks-engine-before.log、exit101）した後、parser受付を追加して全7件成功。file mark名→BufferIdをEditorへ持ち、位置自体はBufferのマーク追従を使う。別bufferのoperatorを拒否し、未保存変更のあるbufferからは切り替えない。別file/再設定2件とVisual跨ぎ1件も先行失敗後に成功（同-file-mark-cross-before/after.log、同-file-mark-visual-cross-before/after.log）。Vimのcross-file6状態とVisual4状態も別に採取した。Visual跨ぎは拒否という最初の仮定がnativeで反証されたため、移動前に選択を保存・終了する方式へ訂正した。
- 新規予備scripts/differential-file-marks.pyは大文字・数字36名、Unicode/空行/空buffer、削除/undo/redoとoperatorの212入力で全状態（従来全レジスタ、全小文字マークに大文字/数字を追加）を比較し、212/212一致、ハンドル85131 exit0（同-file-marks-live1.log）。これは固定ELF同-file-marks-driver-1の結果。PC markと全特殊マークを含む81状態の診断は0/81で、未実装のPC markと初期last-cursor、通常operatorの[]/.、Insertの^が差分の中心（同-special-marks-diagnosis.log/-differences.json）。観測フィールドを減らして成功へ数えない。
- 特殊マークの先行2unitは失敗（同-special-marks-before.log、exit101）。通常x/d/c/yの[]と.、Insert Escapeの^、undoの.を接続中。最初の修正はborrow競合でcompile失敗、次はddの[]だけundo開始列0を流用していた。nativeの操作開始列とundo開始列を分け、元の先行testは変更していない。次にrQが未受付であると判明。先行tableに含めたrを放置しないため、rのcount/不足/改行/Unicode/結合文字/dot/undoをnative8状態へ固定し、先行追加unitを失敗させた後、Replaceコマンド/共通キューのdot/Transactionへ追加した。予備special_marksの3unitは同-after4.logで成功。rは従来M2実装範囲の外だったため、今回の追加範囲とし、正式native比較と全ゲート前には完了と数えない。

## PCマークと通常操作の予備検証

- 予備のcore/engineは全workspaceテストが成功（同-special-marks-workspace1.log、ハンドル45455 exit0）したが、全target/feature clippyはnested ifの警告で失敗（同-clippy1.log）。条件をlet-chainへ揃え、同-clippy2.logはexit0（ハンドル12941）。この時点の後にもPC mark等を追加しており、最新ソースの全ゲートとしては数えない。
- m<またはm>を片方だけ設定してもgetterは両側へ同じ点を返すnative規則を、core先行unit失敗後に修正（同-explicit-visual-before/after.log）。undoで保存開始点がない場合はVisualの片方だけを復元しない。次にWindow.context_marks=[現在のPC mark, 検査前の旧PC mark]を追加。core.with_context_marksは操作の間だけ2位置をBufferの追従処理へ接続し、取り出してWindowへ戻す。Windowの位置をundoの名前付きマークとして復元しない。先行core testはAPI未定義で失敗後に成功（同-context-marks-before/after.log）。
- エンジンは全Transaction/undo/redoへ上の追従を通し、G/gg/mark jump/history前にPC markを設定、コマンド末尾で位置が変わらない場合や削除された場合に旧PC markを戻す。m'/m`は明示した位置を保持する。先行engine testは失敗後に成功（同-context-engine-before/after1.log）。採取済み81状態の固定driver-3診断は60一致で、残件はddのundo列20状態と空putの[]1状態。単独ddのundo列は常時0ではなく、開始列と最初の非空白列の小さい方であるとnative追加12状態とj0/j4l/j$等で診断した（同-delete-undo-native.json/log）。新規回帰は失敗後、既存undo19件とともに成功（同-mark-history-put-before/after.log）。空putも試行位置を[]へ残す。
- driver-4の71/81で残った10状態は、プローブのddとu間のSpaceが未受付でPC markの列を1つ失っていた。先行回帰を失敗させ、Vim normal.c/nv_rightのwhichwrap=s、VisualのEOL、operatorでのNLのカウントを参照しSpaceRightを分けた（同-space-context-before/after.log）。先行special_marks全7unitが成功。固定driver-5では採取済み81/81が全フィールド一致（同-special-marks-diagnosis5.log）。基準を減らして合わせていない。
- 追加の正式予備corpusはscripts/differential-special-marks.pyの609入力。元81入力を全て残し、Unicode/空行/空buffer、x/dd/yy/put/Insert/change/Visual/r、undo/redo、Space/count/operatorを追加する。全レジスタ+.:/、全小文字に大文字/数字と[]<>.^"/PCを追加して比較。ハンドル、結果は/tmp/rust-vim-special-marks-expanded-result.json/log。nativeの全状態も同-expanded-native.jsonlへ逐次保存し、修正診断で使う。主ツリーの141ソースは変更せず、Visual正式CIは通常2671/mark78/事前register36/Block853/特殊register480/指定差異2まで成功した。全CIの終了前なのでコミット/チェックは待つ。

- 予備のPC/Space接続後のfmt/clippy/全workspaceは2026-11-06T04:16:41Z returncode0（/tmp/rust-vim-marks-workspace2-result.json/log、ハンドル81276）。直前の-workspace-result.jsonはSpace追加直後にfmt差分を検出してreturncode1で停止しており、cargo fmt後の別実行として保持する。その後さらに特殊markの修正を続けているため、最新ソースの正式ゲートは再度必要。
- 609入力の追加観測で、既定位置のlast-cursor " は最初の行を消しても(1,1)を保持すること、rはcountにかかわらず1入力分を読み取り専用.レジスタへ残すこと、putが挿入本文の[]/.を更新することを捕捉。先行unitの型の誤記を直して実際の失敗を確認（同-marks-put-register-before2.log）し、既定"の追従除外、rのlast_insert、line/char putの範囲/変更位置を追加して全special_marks10unitが成功（同-marks-put-register-after.log）。native609の固定driver-5は変更せず採取を継続し、修正の診断は新しい固定driver-6で保存状態を比較する。主ツリーへは未反映、UNVERIFIED残件を閉じていない。

- 拡張609入力の初回ライブ比較は終了値1（同-expanded-result.json/log、ハンドル17680）。native609全状態は同-expanded-native.jsonlへ保持。予備driver-6で474/609、初期PCをfirst-nonblankへ揃え、exclusive yankの終点・通常ddのoperation開始列・多行削除の.を修正したdriver-7で586/609へ進んだ（同-expanded-marks-diagnosis-full2.log/-diagnosis3.log）。余った23状態はput/空操作のundo範囲、Space/yankの行跨ぎ、PCのno-move検査で、未達のまま保持する。
- 初期PCの追加unitは先行失敗後成功（同-initial-pc-yank-before/after.log）。nativeではcursorが列0でもPCは行頭の非空白列（空白だけなら最終書記素）にある。buffer loadとwith_textの双方へ初期位置を設定した。通常yankはexclusiveならmotion終端をそのまま観測し、inclusiveのUnicodeは終端UTF-8の最後のbyteを観測する。Visual側の既存native回帰は維持する。
- putのredo範囲の診断は、元の固定Vimソース/実行ファイルを変更せず、106MBの一時コピー/tmp/rust-vim-vim-undo-debugを作りundo.cへheaderのみの計測を追加してmake成功（同-vim-undo-debug-build.log）。同じyypu-ctrlRの出力が既存nativeと同じ[]3行目を示し、undo headerには実際の1行挿入以外にold=0/new=0のentryがもう1つあると確認した（同-undo-header-diagnosis.json）。観測用ビルドの結果だけを正とせず、通常native609との一致も照合して原因を追う。主ツリーのVisualソース141件は引き続き固定、全CIは通常コーパスとundo809まで成功した。

- 予備driver-8は609状態中602一致。残る7状態を、Vim op_deleteのempty領域でのu_save_cursorと空ccのundo保存範囲から診断。core.save_undo_linesは本文/version/modifiedを変えずに保存範囲を作る。putはregister.c/do_putの事前予約（本文の変更前、現在行の次の0行）を記録する。空bufferの行挿入では元の空行もundo範囲へ含める。先行coreのAPI未定義とputのrange/PC回帰を失敗させてから成功（同-undo-reservations-before/after.log、同-put-undo-header-before/after.log）。
- 空行xのuは同じ行の保存を戻し、ccの0行削除/0行挿入は実際に変更した先頭行を保存する。undoの.は集約した[]の最小行ではなく、最後に処理したentryのchanged_lines位置へ設定する。先行unit失敗後にspecial_marks16件が成功（同-empty-undo-lines-before/after.log）。driver-9は保存609/609全状態一致（同-expanded-marks-diagnosis5.log）。これは固定済みnativeの再利用であり、最新ソースによる609ライブ再実行と全crate/性能はまだ必要。
- 診断用のcore UndoTree::record一時printは/tmpの予備ソースへだけ加え、ビルド後にfinallyで元byte列を復元した。固定したtrace専用ELFだけでcw空行の実際の保存範囲(2,0,0)を捕捉し、実際の変更行(1,1,1)とのずれを確認（同-core-undo-trace.log、ELF同-core-undo-trace-driver）。通常driver-9には計測printはなく、正式検証ではtrace ELFを使わない。
- 予備の最新fmt/clippy/全workspaceは/tmp/rust-vim-marks-workspace3-result.json/logで実行中。driver-9の既存Visual保存2354状態は同-mark-visual-regression.log、失敗一覧は同-mark-regression-visual-failures.json。主ツリーVisualの全CI/141ソース固定とは区別する。主ツリーは引き続き未コミットで、全体goalはactive/PARTIAL、M2生成10,000/M3〜M5/最新cloneは未達。

- driver-9は旧Visualの保存2354/2354も全フィールド一致（同-mark-visual-regression.log、ハンドル71220 exit0）。最新workspace3は新しく追加したinclusive-yankのnested ifをclippyで拒否してexit101。対象をlet-chainへ直し、last-cursorの別file移動の先行失敗/修正（同-last-cursor-file-before/after.log）を追加した。旧bufferを離れるとき、"をWindowカーソルへ更新する。最新workspace4を開始し、そのソースを同-marks-workspace4-source.jsonへ固定した。予備sourceと主sourceを混ぜず、最新全体の完了とはまだ数えない。

- 最新workspace4は2026-11-06T04:27:45Z returncode0。148ソース/Cargoを固定して予備正式ゲートを/tmp/rust-vim-mark-commands-final-result.json/log（ラッパー/tmp/rust-vim-validate-mark-commands.py）で開始。固定driver/appとmanifestは同-mark-commands-final-source.json。609特殊mark、212filemark、282既存localmarkのライブ比較、旧Visual保存2354、Visual/macro/undoのptyと最後のsource/ELF hash照合を行う。完走までは予備148ソースも変更しない。残る追加調査は別コピーまたは読取だけにし、過去のtrace ELFを検証対象へ混ぜない。

## 全M2の生成コーパス準備

- 正式予備148ソースを固定したまま、/tmp/rust-vim-generated-stage-31u141kq（target=/tmp/rust-vim-generated-target）へコピー。基点は同-generated-base.json、stagepathは同-generated-stagepath。次の新規scripts/differential-generated.pyはseed=0x5256494D2026、重複を除いた10,000入力を生成する。Normal motion/Insert/operator/register/Visual/textobject/marks/history/dot/macro/r/原バイトを10familyへ分け、各familyを1,000入力ずつ含める。初期状態には空、ASCII、Unicode、Tab/空行、quote/paren、事前Charwise/Linewise/Blockwise registerを使う。全register+.:/、全小文字/大文字/数字/特殊/PC marks、本文、cursorを比較する。
- nativeだけの採取を4独立ptyで開始（/tmp/rust-vim-generated-native-result.json/log、ハンドル80302、ラッパー同-collect-generated-native.py）。cases/manifest/採取済みstate-index.jsonは/tmp/rust-vim-generated-native/へ逐次・原子的に保存し、再開時はseed/全入力SHA-256/Vim版/各indexの入力を検証して未採取だけ続行する。コーパスSHA-256は6bcb6bdba4750e79ca0c941349c0e074ad1896d8f46a31bf579090de9f6e7bff。Rustとの一致数にはまだ数えない。400前後でindex133のnative観測timeout1件を捕捉した。入力と失敗を残し、コーパスを減らさず診断する。生成はtypedの連続キーで、文法の未確定countやモードの組合せも含むため、最終Esc2個が十分か、nativeの残りcount/特殊キー待ちがあるかをまず確認する。
- 主Visual CIは既存repeat2943まで成功。予備mark正式ゲートは609/609ライブ比較が成功し、filemark212を実行中。予備148 sourceは引き続き固定する。

- 生成pilotのindex133は同じTimeoutを再現し、pty全出力を/tmp/rust-vim-generated-133-native.ansiへ保存（ハンドル12471 exit1）。c(a)失敗後に「挿入用」のQがNormalへ配送され、nativeのclassic Ex modeへ入り、後続のZ/観測コマンドを同じEx行へ連結することを出力のEntering Ex mode/E492で確認した。観測timeoutをRustの不一致へ読み替えない。旧pilotの10,000 canonical入力/部分観測/失敗/生成scriptはそのまま/tmpに保持し、採取も継続する。これはM2の意図した文法を保証できていないpilotであり、release通過条件の10,000一致とは数えない。
- 正式M2生成は別のscripts/differential-generated-m2.py（VERSION=2）へ分けた。各atomの境界をEscapeで確定し、operator cの成否に関係なく、挿入payloadの直前で一度Normalへ戻して明示的なiを送る。count+0が未確定数字列にならないよう0 motionには直前countを付けない。10family各1,000、10,000重複なし、全比較fieldと初期register種別は維持する。失敗を除外したり結果に合わせてケースを選ばず、指定M2文法の入力生成条件を直した。直接のc+Insert結合は既存手書き多数と別609で保持する。V2 nativeは/tmp/rust-vim-generated-native-v2-result.json/log（ハンドルはtool参照）、状態は同-native-v2/、ラッパー同-collect-generated-native-v2.py。ケースとSHAを固定し、再修正で再生成しない。旧pilotとV2の結果を混ぜない。

- マーク予備の正式ゲートは2026-11-06T04:33:58Z returncode0（同-mark-commands-final-result.json/log、ハンドル64043）。最新388 Rust/ignore0とfmt/clippyのworkspace4に続き、全featureビルド、固定ELFの特殊609/file212/local282ライブ全状態、既存Visual保存2354、pty Visual6/macro8/undo7が成功し、148 source/Cargoとdriver/appのSHA-256も全一致。主ツリーへはまだ取り込まず、主Visualの正式CI完走/コミットを先に行う。マーク実装の全旧コーパス/主ツリー性能は後の主CIで再検証する。
- 生成V2の入力SHA-256はf15834fe6c5ea0996e7d2706cd9cede6d1e0efb35ef9945e2c18725b436a06b3。100観測時点はerror0で、全10,000の採取を継続。採取済み状態を最新固定mark driverへ比較する診断は/tmp/rust-vim-diagnose-generated-v2.py、結果同-generated-v2-diagnosis1.log/-differences1.json。この予備診断は採取済み件数しか数えず、10,000一致の通過条件へ先に加えない。

- 再開用メモ: main runtime34件（Rust/Python/Shell）と文書4件の差分を読取。Visual geometry/text object/undo/renderer/TUI、native/Ptyの期待値とCI接続を照合し、主ツリーgit diff --check成功。Runtimeは既にmainの362 Rust/fmt/clippyと同一ソースの予備native/ptyで実行証拠があるが、主全CIの末尾は未到達なのでVisual項目をまだ閉じない。M2生成V2の最初の329比較は256一致、field差分はmarks72件/registers3/cursor3/text2（重複fieldあり）。失敗全文は同-generated-v2-differences1.jsonへ保持。charwise putの.が挿入開始ではなく末尾へ置かれる反例（index4/8/21等）が最初の切り分け候補。これは読取からの仮説で、生成copyのRustはまだ変更していない。

## 生成V2のキー配送の切り分けと最初の修正

- 前goal turnは388 Rustとmark予備正式ゲート/生成329の反例を記録し2a3455fをコミットしたためprogress。再開時に作業指示/本記録を読み、主CIとnative採取プロセスが実際に生存することをpsで確認した。主141・mark予備148 sourceは変更しない。以後の修正は生成copy31u141kqだけで行う。
- charwise putの.は末尾ではなく挿入開始点であることを直接native観測（同-generated-put-change-native.json）で確認。生成copyへ新規generated_regressionsを先に追加し実際の位置不一致exit101（同-generated-put-before.log）後、putのset_change_markをoperation_startへ揃え、同-after.logで成功。
- cursor差分133/171はTab上の上下移動が左端の表示列0を使う点。先行unit（Tab単独行からabcdefghiへj）は失敗（同-generated-tab-before.log）、desired columnの初期化を既存cursor_column（Tabの右端セル）へ揃え同-after.logで成功。
- 本文差分25/232は再度nativeでも同じ結果だったが、pty出力を/tmp/rust-vim-generated-232-native.ansiへ採取してEsc O QがSS3のF2として扱われることを診断した。Vim起動をset ttimeout ttimeoutlen=1へ変え、各キーを10msで配送する条件にすると、同じ入力のnativeがRustと全状態一致（同-generated-key-escape-25.json/-232.json）。これはアプリのOやcの不具合ではない。新規Python NativeKeyDelivery unitは旧harnessで失敗し、設定後成功（同-generated-escape-before/after.log）。観測項目や期待する論理キーを変更して通していない。
- 旧pilot/v2の採取は、タイムアウト再試行ではなく、この確認済み配送欠陥を理由にcollectorだけをSIGTERMで終了（同-generated-collector-stop.json）。旧結果JSONはreturncode -15を保存。元の10000 canonical入力と採取済み状態/ログは削除しない。元のpty子は親終了でHUP終了し、現在は新collectorの4ptyだけ。主CIには手を触れていない。
- 正式V2は同じseed/入力/fieldを使い、配送設定を含むmanifestと新しいroot=/tmp/rust-vim-generated-native-v2-keys/へ全件再採取する。SHAは旧V2と同じf15834fe6c5ea0996e7d2706cd9cede6d1e0efb35ef9945e2c18725b436a06b3。結果同-generated-native-v2-keys-result.json/log（ハンドル53519、ラッパー同-collect-generated-native-v2-keys.py）。旧v2のnativeは端末フレーミングが違うため新しいapp修正のオラクルとして混ぜない。生成copyのfmt/clippy/全workspaceは同-generated-workspace1-result.json/logで開始（ハンドルはtool参照）。

- ttimeoutlen=1という最初の配送修正はEscape/O/Qの回帰だけを満たしたが、録画macroへVim内部のK_SPECIAL/KS_EXTRA/KE_NOP（80 FD 61）を追加する副作用があった。新しいmacro原byte回帰が失敗し（同-generated-escape-nop-before.log）、Vim getchar.c/vgetorpeekのtimedout&&c==ESCが直接gotchars(nop_buf)することを確認した。modifier付きEscape（CSI 27;1u）も後続O/Qと再解釈され、この候補は実装しない。どちらもfield正規化で隠さず不採用の証拠を残す。
- 生成copyのharnessは既定のVim timeout設定へ戻し、Escapeに続けてCSI 0;0RのCPR応答を送る。term.c/handle_csiはこの応答をKE_IGNOREとして消費し、handle_u7_responseは行2以外でambiwidthを変えず、getcharはキーとして録画しない。これでEscapeをSS3の前置きとせず、timeout由来Nopも作らない。logical cursor/本文を動かさないこととmacro原byteをPython2回帰で確認し、ともに成功（同-generated-escape-cpr-after.log）。これは時刻待ちではなく端末プロトコル境界の明示であり、入力/比較field/原macrobyteは維持する。
- keys版collectorはこの副作用を理由に停止（同-generated-collector-stop2.json、終了値-15）。元データは保持。現在の正しい採取先は/tmp/rust-vim-generated-native-v2-cpr/、結果同-generated-native-v2-cpr-result.json/log、ラッパー同-collect-generated-native-v2-cpr.py。manifestへharness SHAとCPR配送条件を含め、canonical10000入力SHAは同じf15834...06b3。v1/v2/keysのoracleは再利用せず、新しいCPR版だけを最新比較へ使う。生成stageのworkspace1は2026-11-06T04:40:48Z returncode0（put/Tab修正後390 Rust/ignore0、fmt/clippy/build、同-generated-workspace1-result.json/log）。その後の変更はharnessとPython回帰だけ。

## 主ツリーVisualの正式完了

- 主CIは2026-11-06T04:50:24Z returncode0（/tmp/rust-vim-visual-main-ci-result.json/log、元ハンドル54197）。141ソース/Cargoは開始manifestと全一致。362 Rust/ignore0、fmt、全target/feature clippy警告0、全build、全既存ptyとVisual6、空保存14、通常2671/mark78/事前reg36/Block853/特殊reg480/指定差異2、undo809、repeat2943、macro895、raw72、Visual720、objects1851、counts320、localmark282、clipboard258/X11、clipboard pty6、core mark Transaction63/undo189/編集後4、Python4が成功した。途中の観測を終了値へ読み替えず、ラッパーの厳密なreturncode0を確認した。
- 全feature release性能は先記のbench returncode0と同じ141ソース。起動最大2.280467ms、100MB最大ASCII192.686235/Unicode256.567089/単一行209.587341ms、入力p99最大0.736916ms、最大sample0.909367ms。release ELFのSHA-256は686524020b2a2bd3fa5cca4c83a93f8b936b18dc4ff82e03fab1d003639ea3dc。最終cloneゲートではない。
- 主変更runtime34件（core3/engine19/view3/tui2/Python6/Shell1の実際のpathはgit diffを参照）は全CIでexecuted。文書5件（design/decisions/progress/checklist/third-party）は仕様・native観測・残件を照合してinspected。Visualの選択適用と描画の2項目だけをチェックし、仮を外す。マーク全体/生成10000/自動最小化/M2通過条件はまだ未チェック。M3〜M5と最新cloneはDEFERRED、人の確認待ちは既存4件のみ。主の検証対象sourceにUNVERIFIED残件0、goal全体はactive/PARTIAL。

## マークの主ツリー接続と生成反例の修正

- Visualは2e0625aでコミット。主ツリーがcleanであることを確認後、mark予備148 manifestが不変であることを照合し、差分27ファイルを/tmp/rust-vim-mark-main-import-plan.jsonへ保存。先行6回帰ファイルだけを取り込み、core context_marksのAPI未定義exit101を確認（同-mark-main-before.log）。残る21 sourceを取り込み、全148 sourceが予備正式版と一致することを確認した。CIへfile212/special609の呼び出し2行を追加した。
- 主のfmt/clippy/全workspace/all-feature buildは2026-11-06T04:52:45Z returncode0（同-mark-main-workspace-result.json/log、ハンドル43599、388 Rust/ignore0）。続いて同-mark-main-gates-result.json/log（ハンドル20886、ラッパー同-validate-mark-main.py）で固定ELFとsource/全feature appの148 manifestを作り、special609/file212ライブ、旧Visual保存2354、Visual/macro/undo ptyを実行中。ここまでは旧予備mark版であり、生成copyのput/Tab/insert batch/CPR修正は主へまだ戻さない。全旧CIと性能はM2通過条件へ進む時点で改めて実行する。
- 生成copyのworkspace2は2026-11-06T04:48:16Z returncode0（同-generated-workspace2-result.json/log、ハンドル46590、391 Rust/ignore0）。count/macro/dotの連続挿入はnativeが先頭を.へ記録することを6状態で確認（同-generated-insert-batch-native.json）。先行回帰は失敗後成功（同-generated-insert-batch-before/after.log）。生成文字の連続runだけ.の先頭を保ち、typed文字/Tab/改行/Backspace/Escape/新しいInsertでrunを区切る。これは本文の編集やundoの単位を変更する実装ではない。
- CPR配送でも既存special609/609が全状態一致、returncode0（同-generated-cpr-special-result.json/log、ハンドル39481）。生成CPR版4073状態をdriver-2で診断し3855一致、218不一致（marks215/registers9/cursor9/text6、重複fieldあり）。全失敗は同-generated-cpr-differences2.jsonへ保存。まだ10000一致ではなく、入力・比較項目は維持する。
- 自動最小化の先行Python3unitはmodule未作成で失敗後、独立の算術overflow oracle/空失敗/Unicode順序で成功（同-minimize-before/after.log）。元の全状態と不一致pathを保つCLIは既知のput反例を7→5キー、7観測で1-minimalへ縮小（同-minimized-put-report.json、同-minimize-live.log）。生成失敗時に自動起動して元入力/Native/実装状態/縮小結果をtargetへ残すhookも実行して成功（/tmp/rust-vim-generated-minimize-hook/）。
- 文字ごとの縮小はVisualの対応外xを新たに組み立て、別のtext不一致を報告し得た（同-minimized-2618.jsonのvx）。元コーパスは変えず、正式自動報告は生成時のatom境界を別metadataへ保持して、文法を維持するatom削除で縮小する方式へ修正。全10000 canonical SHAは不変と確認した。先の一時helperではimportパス欠落とJSON list/元tupleの比較で失敗し、sys.path/JSON正規化だけを直した。collector再開時の同じtuple/list不一致もJSONとして比較するよう修正し、既存観測を削除しない。
- Visual末尾行の3$はnativeが移動失敗の位置を保つのに対し、Visual shortcutがEOLへ動かしていた。4native状態と先行unit失敗（同-generated-visual-dollar-native.json/-before.log）後、通常motionと同じ末尾行失敗条件を追加して回帰が成功（同-after.log）。この修正後の全workspaceはまだ未実行。

- 主markの固定版ゲートは2026-11-06T04:57:56Z returncode0（同-mark-main-gates-result.json/log、ハンドル20886）。主の388 Rust/ignore0、fmt/clippy/all-feature buildに続き、special609/file212ライブ、旧Visual保存2354、pty Visual6/macro8/undo7と148 source/Cargo/ELF不変が成功。変更runtime28件（27 importとCI配線1）は主workspace/追加差分/ptyでexecuted、文書4件はinspected。CI配線の2コマンドは個別実行済みだが、全CIはM2最終ゲートとしてDEFERRED。
- マーク設定/移動の基本実装をコミット単位にまとめるが、生成反例の前位置/undo/範囲更新が残るためチェックリストのマーク全体は未チェックを維持する。生成copyの3つの補正（putの.、Tabの上下移動、生成Insertの.）と末尾$の補正は主mark版へ未反映。性能の最新値はVisualソースの測定であり、新しいmarkソースの測定とは数えない。
- 自動最小化のatom版は元2618を25→19キー、3観測で1-atom-minimalへ縮小し、Visualの2vG3$と変更の組合せをそのまま保持した（同-minimized-2618-atoms.json/-minimize-2618-atoms3.log）。文字版のvx報告は診断履歴として保持するが、指定M2 grammar内の回帰根拠には使わない。正式generator hookはcase metadataに元atom列を含める。canonical10000キー/field/seedのSHAは不変。

- マークの主実装はef52272でコミット（32 files）。Generic markチェックは生成反例が残るため未完了のまま。Visual 2e0625aと区別し、全体goalはactive/PARTIAL。
- 次の追加修正は黒穴ヤンク。Native5状態（同-generated-blackhole-yank-native.json）で通常/Visualの_へのyは[]を更新しないと確認。先行unitが失敗後、4箇所の設定を抑制したが、countがregister prefixの前にある例だけ失敗した。parserがcount前の"を拒否し、_を失って無名yankになっていると読取で証明。Nativeの2"a3yw/2"a3d2wは6語/12語で、register前後とmotionの3 countを乗算する（同-generated-count-register-native.json）。先行追加回帰を失敗させ、register_countを分けて上限付き乗算へ変更後、generated_regressions全6unitが成功（同-generated-count-register-before/after.log）。旧手書き/生成入力は変更していない。
- 最新の生成copyのfmt/clippy/全workspace/buildとPython2+3unitは/tmp/rust-vim-generated-workspace3-result.json/log（ハンドル38945）で検証。これが終了するまで生成copyのRustを変更しない。mainはef52272のままで、これらの生成修正は未反映。

- 正しいCPR版のnative採取10000件は2026-11-06T05:05:31Z returncode0（同-generated-native-v2-cpr-result.json/log、ハンドル42063）。state-index.jsonが10000、errors.jsonが空、states.jsonも全件存在する。Rustとの10000一致はまだ未達で、native採取だけの完了と分ける。再開機構は同じmanifest/canonicalを読み、既存全10000を再利用して新しいVimを起動しない実行で検証中（同-generated-cpr-resume-result.json/log）。
- 主mark ef52272とは別に生成copyで、末尾削除の.を新EOFへclampしない修正を追加。Gdd/GVd後の.は削除した元の行番号のままと4native状態で確認（同-generated-delete-change-native.json）。先行回帰失敗後に成功（同-generated-delete-change-before/after.log）。
- Visualの上下移動は希望セルが短い行の終端以降ならEOLを選べる。失敗したRightは元の希望桁を壊さない。3native状態/先行回帰失敗後に修正し成功（同-generated-visual-vertical-native.json/-before/after.log）。Normalとの共通走査へvisual引数を渡し、余分な行全体の再走査をせずEOLを選ぶ。通常モードの既存走査は維持する。
- 空のdh/d3hなども、空buffer以外ではu_save_cursor相当のundo予約を作る。NativeのqaiX-Esc-q-@a-0dh-g-はXXabcを保つが、旧実装は予約がなくXabcへ戻った。先行unitを失敗させ、既存save_undo_linesへ接続して成功（同-generated-empty-operator-native.json/-before/after.log）。これらの最新修正は同-generated-workspace4-result.json/log（ハンドル94234）でfmt/clippy/全workspace/build/Python回帰を検証中。生成Rustソースはその終了まで固定する。

- Native10000は入力だけでも10000件重複なし（family metadataを除いて判定）、10familyが各1000件と確認。再開ラッパーはalready completed10000で新規Vimを起動せず、2026-11-06T05:10:39Z returncode0（同-generated-cpr-resume-result.json/log、ハンドル13163）。JSON化でtuple→listとなる差だけを正規化して同じcaseであることを照合した。
- 生成copy workspace4は2026-11-06T05:09:20Z returncode0、397 Rust/ignore0、fmt/clippy/build/Python2+3回帰（同-generated-workspace4-result.json/log、ハンドル94234）。固定driver-4の10000状態比較は同-generated-cpr-differences4.json/-diagnosis4.log（ハンドル55553）。これは入力/Native oracleを変えないRust側の全状態診断で、未一致があれば通過条件を閉じない。

## 生成反例の行ヤンク・空行・希望列

- workspace5は2026-11-06T05:18:32Z returncode0（/tmp/rust-vim-generated-workspace5-result.json/log）。後方VisualLineのyank/削除undoが行頭へ列を失う反例をnative7状態（同-generated-backward-line-yank-native.json）で確認。先行回帰はexit101（同-generated-backward-yank-before.log）、anchorより前の行ではactive cursor列を保持し、yank cursorとundo開始位置へ使う補正後に成功（同-after.log）。398 Rust/ignore0、fmt/clippy/build、Python2+3が成功。固定driver-5は9,722/10,000全状態一致、本文差分0。残るfieldはmarks275/registers2/cursor3で、全件一致とは数えない。
- Native追加8状態（同-generated-empty-line-probes.json）で、初期空bufferと文字削除後の空行を区別すること、後方line yankとVisual Escape後の希望列を実カーソルから再計算することを確認。Vim ops.cのw_set_curswant、normal.c/nv_escの同設定も参照した。先行2unitはregister未作成と希望列4/期待0で失敗（同-generated-empty-desired-before.log）、len_bytes==0による早期returnを既存is_empty_bufferへ変更し、backward line yank/leave_visualで希望列を破棄して成功（同-after.log）。最新の全workspace6は同-generated-workspace6-result.json/logで実行。これらは生成コピー内だけで、主ソースへ未反映。

- 生成workspace6は2026-11-06T05:19:38Z returncode0（400 Rust/ignore0、fmt/clippy/build/Python2+3）。固定driver-6の全10,000比較は9,726一致、本文/register差分0、marks274/cursor1で未達（同-generated-cpr-differences6.json/-diagnosis6.log）。旧Visual保存2,354/2,354も全状態一致（同-generated-visual-regression6.log、ハンドル80976 exit0）。検証対象source manifestは同-generated-fixed6-source.json。
- 残るPC mark183件の調査で、Vim undo.c/u_undoredoは実際の履歴一段ごとにsetpcmarkすることを確認。旧実装は複数段u/g-/g+の冒頭一度だけで、移動不能でも設定していた。生成の4反例を先行回帰へ固定して失敗（同-generated-history-pc-before.log）。coreへ一段移動step_to_undo_sequenceを追加し、枝分かれ履歴で一度に一段だけundo/redoする先行unitもAPI未実装で失敗（同-generated-history-step-before.log）後に成功（同-after.log）。既存の複数段APIは一段APIを反復して同じnotice列を返す。engineは各一段前にPCを記録し、移動不能では元contextを戻す。4反例も成功（同-history-pc-after.log）。最新workspace7は同-generated-workspace7-result.json/log（ハンドル27760）で検証中。主ツリーへの反映は保留したまま。

- workspace7は2026-11-06T05:21:46Z returncode0（402 Rust/ignore0、fmt/clippy/build/Python2+3）。driver-7の10,000比較は9,856一致へ進み、marks144/cursor1、本文/register不一致0（同-generated-cpr-differences7.json/-diagnosis7.log）。履歴補正で130件減ったがM2未達。固定driver-7でspecial609のライブ回帰を同-generated-special-regression7.log（ハンドル14929）へ採取中。途中値を完了と数えない。
- 括弧objectのPCはtextobject.c/current_blockがNormalまたはVisualのanchor==cursorでのみsetpcmarkすることを確認。Native6状態（同-generated-block-pc-native.json）と先行失敗（同-generated-block-pc-before.log）の後、Normal object/Visual objectへ条件を接続し全回帰成功（同-after.log）。workspace8は2026-11-06T05:23:17Z returncode0（403 Rust/ignore0、fmt/clippy/build/Python2+3）。driver-8とsource manifest同-generated-fixed8-source.jsonを固定し、全10,000比較を同-generated-cpr-differences8.json/-diagnosis8.log（ハンドル87740）で実行。
- 原macro byteを本文へputした行のlinewise yank終点は、内部UTF-8列とnative列の差によりMAXCOLを1失っていた。先行unitは2147483645/期待2147483646で失敗（同-generated-maxcol-before.log）。coreにset_linewise_operation_marksを追加してnative MAXCOLをinternal_columnへ変換し、Normal行yankへ接続後に全generated回帰成功（同-after.log）。最新workspace9は同-generated-workspace9-result.json/log（ハンドルはtool出力）で実行中。これらはすべて生成コピーだけにあり、main ef52272へは未接続。

- 最終固定driver-9は9,909/10,000、marks91件のみ（同-generated-cpr-differences9.json/-diagnosis9.log、ハンドル69607 exit0）。この診断スクリプトのexit0は収集完了を示し、差分ゲート成功ではない。本文/cursor/全registerは全10,000一致。workspace9は2026-11-06T05:24:25Z returncode0、404 Rust/ignore0、fmt/clippy/build/Python2+3。固定154 source/CargoとELF SHAは比較後も同-generated-fixed9-source.jsonと全一致。旧Visual2,354もdriver-9で全状態一致/exit0（同-generated-visual-regression9.log、ハンドル81717）。special609はdriver-7固定版で全状態一致/exit0（同-generated-special-regression7.log、ハンドル14929）。版を取り違えてdriver-9のライブ証拠とはしない。
- 未一致69は最新版driver-9でも自動atom最小化が再現し、26→13キー、6観測、inconclusive0、budget未到達、1-atom-minimal（同-minimized-69-atoms.json、ハンドル16862 exit0）。同じ/marks/]の不一致と元全fieldを保持し、2IQ<CR>Z<Esc>後のuだけで再現する。元10,000コーパスを縮小していない。残件91/Insert保存単位/putとVisual markの追従を次の対象とする。主ef52272のruntimeには未反映、全体goal active/PARTIAL、人の確認待ちは既存4件だけ。

## Insertのundo保存単位と操作マークの追加補正

- 前turnはf5e25c1の記録と生成9,909/10,000の診断でprogress。再開時に作業指示/進捗と主cleanを確認した。修正先は引き続き/tmp/rust-vim-generated-stage-31u141kqだけ。main runtimeへ未反映、M2/M3〜M5/最終cloneは未達、goal active/PARTIAL。
- 保存範囲の方式はTransaction.undo_saveへUndoSave::{Save, Continue}を追加する方針を選択。MarkPolicyへ混ぜる案、Bufferの次回編集を切り替えるmutable flag案、全ての重複範囲を無条件にまとめる案は採用しない。19ファイルの既存Transaction構築にSaveを指定し、Insertだけが最初の成功編集後の同一sessionへContinueを渡す。Editと逆Editは全て保持し、最後の保存範囲内の変更だけafter行数を拡張する。o/Oの初期改行とその後の文字保存は分ける。仮説の反証条件は改行/カウント/o/O/macroの7native状態、core3独立test、既存全corpusの差分で、実際の本文変更は従来と同じBuffer.applyのみ。
- Native7状態をengine先行unitへ固定し、iA<CR>B<Esc>uの]が行2/期待行1で失敗（/tmp/rust-vim-generated-insert-save-before.log）。上の方式を実装後7状態が成功（同-insert-save-after1.log）。coreのundo_save.rsはEdit3件を保持したundo/redo、明示した新規Saveの独立性、保存範囲外Continueの独立性3件で成功（同-core-insert-save.log）。engine全testも同-engine-insert-save.logで成功。全workspace10は2026-11-06T05:27:38Z returncode0、408 Rust/ignore0、fmt/clippy/build/Python2+3（同-generated-workspace10-result.json/log）。driver-10の生成10,000は9,922一致、marks78件だけ（同-generated-cpr-differences10.json/-diagnosis10.log）。
- Blockwise putの[]/.未設定をregister.c/do_putとnative7状態で確認（同-generated-block-put-marks-native.json）。空行/Tab/空row/空register/countも含めた先行回帰が失敗（同-generated-block-put-marks-before.log）後、最初の挿入列、最後の挿入byte、変更先頭行を記録し成功（同-after.log）。全workspace11は2026-11-06T05:29:03Z returncode0、409 Rust/ignore0/全check成功（同-generated-workspace11-result.json/log）。driver-11は9,947/10,000、marks53件のみ（同-generated-cpr-differences11.json/-diagnosis11.log）。
- 空Charwise putは既知の空値と未設定を区別する。Native5状態（同-generated-empty-char-put-native.json）で既知空/blackholeは.を更新し、未設定は更新しない。先行unit失敗（同-empty-char-put-before.log）後、既知空値を空範囲のTransactionへ通し、blackholeも空値として扱い回帰成功（同-after.log）。全workspace12は2026-11-06T05:30:17Z returncode0、410 Rust/ignore0/全check成功（同-generated-workspace12-result.json/log）。driver-12は9,951/10,000、marks49件だけ（同-generated-cpr-differences12.json/-diagnosis12.log）。
- Normal yankの終点がEOL NULになる場合、nativeは直前の最終byteを]へ残す。Native8状態（同-generated-yank-eol-native.json）、先行失敗（同-yank-eol-before.log）後に列を補正して成功（同-after.log）。語の途中のexclusive終点は維持し、Unicodeの最終byteと空行も検証した。
- 原macrobyteが含まれる行をlinewise削除した後、[]に削除前のinternal列をそのまま置くとnative列を1〜2失う。先行2回帰失敗（同-delete-native-column-before.log）後、削除前にnative列を保存し、新しい本文の内部列へ変換するcore.set_native_operation_marksへ渡して成功（同-after.log）。後方VisualLine削除も、ヤンク/undoで既に保持するactive列を[]で0へ潰さない。native生成2007の先行回帰失敗（同-backward-line-delete-before.log）後、再生以外でfirst列を保ち成功（同-after.log）。これらの最新workspace13は同-generated-workspace13-result.json/log（ハンドル17826）で検証中。まだ最新13の生成10,000/旧Visual2354/special609は未実行。

## マーク残件の完了と主M2ゲートの開始

- workspace13は2026-11-06T05:31:55Z returncode0、413 Rust/ignore0。driver-13は9,975/10,000、marks25件のみ（同-generated-cpr-differences13.json/-diagnosis13.log）。末尾の挿入はEOF外へ残ったmarkを調整しないnative規則をchange.c/open_lineとnative4状態（同-generated-tail-mark-native.json）で確認。先行失敗（同-tail-mark-before.log）後、Textの末尾単一行splitとLinewiseの末尾挿入でEOF外を移動せず成功（同-after.log）。workspace14は05:33:28Z returncode0、414 Rust/ignore0。driver-14は9,986/10,000、marks14件のみ。
- Visual保存時のanchor/cursorは方向を保持し、getterで順序を付ける。旧setterは保存時にsortして、明示m<またはm>が違う端を置換した。mark.c/getmark/setmarkと生成5208/7282から先行core testを追加して失敗（同-generated-visual-direction-before.log）後に修正し成功（同-after.log/-engine.log）。空Charwise putの.はPではcursor、pでは次の文字境界である。Unicodeもnativeで[1,4]と確認（同-generated-empty-put-after-native.json）。先行失敗の後、最初の実装はborrow競合でcompile失敗したが、境界をapply前に計算し直して回帰成功（同-empty-put-after-before.log/-after.log/-after2.log）。workspace15は05:34:45Z returncode0、416 Rust/ignore0、driver-15は9,990/10,000。
- register.c/do_putはBlockwiseの次の1行もu_saveする。先行block undoは]が行2/期待行3で失敗（同-generated-block-save-before.log）。既存save_undo_linesでその範囲を保存し、実際のputのLineChangeをContinueで反映して成功（同-after.log）。複数行cはops.c/op_deleteの「次の行から削除→先頭をu_save_cursor→truncate_line」の2保存を保つ。Native4状態（同-generated-line-change-save-native.json）と先行失敗（同-line-change-save-before.log）の後、実際の削除の後に先頭1行のundo予約を置いて成功（同-after.log）。workspace16は05:36:42Z returncode0、418 Rust/ignore0、driver-16は9,993/10,000。
- PC7411はマークがrで置き換えたUTF-8文字の内部を指す場合。Native prefix5状態（同-generated-pc-7411-prefixes.json）で、PCのno-move検査は文字境界補正前の移動を認識すると確認。先行失敗（同-generated-unaligned-mark-pc-before.log）後、範囲内の非UTF-8境界への実移動では旧PCへ戻さず、カーソル自体は境界へ補正して成功（同-after.log）。workspace17は05:37:54Z returncode0、419 Rust/ignore0、driver-17は9,994/10,000。
- 残るPC1165/2795をatom prefixでnative比較（同-generated-pc-prefix-probes.json/log）。1165の追加のVisual途中観測はEscapeを付けずcommand行を送るとVisual rangeとして解釈されtimeoutになったため、観測時だけ末尾Escape2個を付けてNormalへ戻し、元corpusは変えなかった（同-generated-pc-1165-prefixes.json）。差分の最初は未設定mark jump後の希望列。normal.c/nv_cursormarkは失敗時もw_set_curswantを立てる。Normal/Operatorの先行回帰をそれぞれ失敗（同-failed-mark-column-before.log/-failed-operator-mark-before.log）させ、共通jump/mark motionへ再計算を接続して成功（各after.log）。workspace18は05:40:19Z returncode0、420 Rust/ignore0。
- 空Visual deleteはops.c/op_deleteのearly returnが既存[]を保つ。Native yyjvdが以前の[1,1]/[1,MAXCOL]を維持することを確認（同-generated-empty-visual-delete-native.json）。先行失敗（同-empty-visual-delete-before.log）後、未編集の場合に[を新cursorへ置く処理を除いて成功（同-after.log）。workspace19は05:41:04Z returncode0、421 Rust/ignore0、driver-19は9,997/10,000。
- 最後の3件は空bufferのo/O。instrumented Vimのu_undoredo loggingで4状態を採取し、通常Vimの全状態と全て一致（同-generated-empty-undo-headers.json/log）。Oとoは初期追加0→1のheaderだけで、元の空行まで保存しない。core.applyのempty Linewiseをputと推定する例外が原因と証明。先行回帰失敗（同-generated-empty-open-save-before.log）後、この推定を除いて、元の空行を保存する処理をLinewise putへ明示的に移した。回帰成功（同-after.log）。workspace20は05:42:24Z returncode0、422 Rust/ignore0。固定driver-20は全10,000/10,000状態一致、元の本文/cursor/全register/全mark/seed/input/countは維持。診断exit0だけではなくJSONのobserved=10000/passed=10000/failures=[]を確認した。
- 正式generatorを4独立ptyに並列化し、入力順に最初の失敗を報告して残りの未開始jobをcancelする。元の全10,000入力/atom/fieldは維持し同じcanonical SHA。古いmark ELFを指定した動作確認はcase0の.不一致を保存・atom最小化して、2026-11-06T05:43:32Zに期待どおりreturncode1（同-generated-parallel-reporter-result.json/log、ハンドル97229）。失敗報告の実体は/tmp/rust-vim-generated-parallel-reporter-check/target/differential-generated/。実装前に作業先を作らずworkdir指定したhelper起動はENOENTだったが、mkdir後に同じ実体検証を行った。py_compileとnative delivery2/minimizer3の回帰も成功（同-generated-native-delivery-final.log/-minimize-final.log）。
- 主へ32 runtimeとCI配線3行を接続。先行core testはUndoSave/Transaction.undo_saveが未定義でexit101（同-generated-main-before.log）後、同-generated-main-import-plan.jsonのhashと全source一致を確認した。予備のci.shは主のfile212/special609追加を含まないためコピーせず、主の既存全コマンドへ3行だけ追加。pilotは除外した。主全CIは05:44:49Z開始（同-generated-main-ci-result.json/log、ハンドル1566）、benchは05:44:50Z開始（同-generated-main-bench-result.json/log、ハンドル77116）。154 source/Cargoは同-generated-main-source.jsonへ固定し、不変を確認済み。最初のmanifest helperはcwdが予備stageだったため、その内容を同-generated-stage20-source.jsonへ保持し、rootを明示した主154 manifestを取り直した。最終の参照はroot=/home/signity/repos/github/rust-vimのmain manifestだけ。
- 主CIの422 Rust/ignore0、fmt、全target/feature clippyが成功し、生成liveを実行中。予備ELFの保存Visual2,354/2,354も全状態一致/exit0（同-generated-visual-regression20.log、ハンドル54884）。全ゲートの終了値前なのでコードcommit/チェックはまだ行わない。design/decisions/third-partyへ新しい保存単位・生成/atom最小化・CPR配送の根拠と見直し条件を反映した。依存追加なし、既存corpus/目標/fieldは変更せず、人の確認待ちは既存4件だけ、goal active/PARTIAL。


## 主M2性能の完了と横断監査

- sh scripts/bench.shは2026-11-06T05:48:37Z returncode0（/tmp/rust-vim-generated-main-bench-result.json/log、ハンドル77116）。全feature release、全10条件×100 sampleの性能ゲートとCriterionが完了。設定なし起動max12.932476ms/p99 9.070747ms、100MB読込max ASCII614.516742ms/Unicode230.372666ms/単一行216.881742ms、入力p99最大0.595885ms、最大sample0.930786msで全目標内。原データを同-generated-main-observations.jsonへ保存。release ELF SHA256=adb519371c7586d21acccc53108ed2a47b7dfe38b52abf1c078df8b74de103e4（同-generated-main-release.sha256）。154 source/Cargoは主manifestと全一致。最終clone検証とは分ける。
- cargo tree --workspace --all-features --depth 1 --lockedで依存方向と循環なしを確認。rgでropey参照はcore内、tokioは現段階では未導入、engineにfs/io/process/tokio/ropey参照なし、apply_rawはcoreのprivateと履歴再生だけ、handleは同期関数と確認（同-generated-main-boundary-audit.json）。最初の即席監査は空の検索結果exit1をエラーと誤判定したため、Cargo.tomlと依存出力を読み、規則どおり「tokioが存在すれば実行ファイルだけ」を検査し直した。監査の最終結果passed。実装やテストを変更して通していない。
- 主全CIはハンドル1566を再pollして生存を確認し、生成liveを継続中。手書き/生成/mark/自動最小化/M2通過条件のチェックはまだ保留。33 runtime（32 import+CI1）は422 Rust・native delivery2/minimizer3・旧Visual保存2354・同Rust sourceのnative保存10000・release性能で検証し、CI全体と生成の最新live完走だけはUNVERIFIEDとして維持する。文書4件は実装/証拠へ照合してinspected。新しいPython importの__pycache__は生成物なのでcommit対象から除く。main runtimeのcode commitは全CI終了値を確認するまで行わない。


## 主CIの継続確認（2026-11-06T05:53:07Z）

- 前goal turnは主への実装接続、422 Rust/ignore0、保存native10000一致とrelease性能の完了を記録したためprogress。今回も作業指示/進捗を再読し、主CIハンドル1566を複数回poll、最後は50秒pollで同じsessionが生存することを確認。さらにラッパーchild1121296へkill(pid,0)で生存を確認した。新しいCIを再起動していない。
- 生成liveは2,600から3,700/10,000一致へ進んだ（同-generated-main-ci.log）。失敗・終了値はまだ出ていない。154 source/Cargoの全hashはmain manifestと不変。mainの新しいminimizerとM2チェック残件を読取で再照合したが、コード変更は行っていない。今回はverified waitとして記録し、全CI/生成完走と実装commitは未達のまま、goal active/PARTIALを維持する。


## 主コーパスの監査と、移動不能g+のundo区切り

- 前turnは主CIハンドル1566の生存/進行とsource不変を確認したverified wait。再開して作業指示/進捗を再読し、主で生成コーパスを再生成・監査した。入力自体が重複なし10,000、familyが各1,000、全atom連結が元キー列と一致し、canonical SHAも不変（/tmp/rust-vim-generated-main-corpus-audit.json）。最初のhelperはimportlibでscriptsをsys.pathへ入れずModuleNotFoundErrorだったが、helperだけの検索pathを直して完了した。アプリ/コーパスは変えていない。
- 続いて保存native10,000全件でindex/入力一致、text/cursor/registers/marksの4field、各41 register/71 markの欠落なしを検査。現在のVim版の先頭3行とharness SHA=1e187cc578f651ef775cefe160829881f7ba34fbb7b144f390a014668c815680も採取manifestと一致（同-generated-main-native-corpus-audit.json）。監査helperは同-audit-m2-corpus.py。主CIのlive完走とは分ける。
- 読取でmove_historyの「移動ゼロならstep APIを呼ばない」分岐を確認。旧複数段APIは無移動でもclose_undo_groupしたが、新しいloopはしない。Vim undo.c/undo_timeは移動の有無によらず先にu_sync(TRUE)する。prepared macro iX<Esc>g+iY<Esc>の後にTyped uを実行すると、NativeはXabcを残すのに、固定driver-20はabcへ戻す。999g+も同じで、編集のないg+から始めるcontrolは一致（同-history-noop-review-probes.json）。これは固定10,000の外で見つかった対応範囲内の新しい反例なので、既知差異/人待ちには加えない。
- 主の154 runtimeを変更せず、同-generated-stage-31u141kqへ先行回帰を追加してXabc/実際abcのexit101を確認（同-history-sync-before.log）。move_historyの冒頭でclose_undo_groupする1行だけを加え、回帰成功（同-after.log）。全workspaceは2026-11-06T05:58:40Z returncode0、423 Rust/ignore0、fmt/clippy/build/Python2+3（同-history-sync-workspace-result.json/log、ハンドル43540）。新しい固定同-history-sync-driverで3native状態の全fieldも一致した。主との差は実装1行と回帰testの2ファイルだけとhashで確認。
- 予備ci.shだけを主と同一へコピーし、既存全コーパス/件数/比較field/新しい生成10000と失敗最小化を保持した修正版の全CIを2026-11-06T05:59:37Z開始（同-history-sync-ci-result.json/log、ハンドル39377）。修正版benchも05:59:38Z開始（同-history-sync-bench-result.json/log、ハンドル58318）。両方の154 source/Cargo/固定ELFは同-history-sync-source.jsonへ固定した。main targetとstage targetが別であることを確認し、Xvfbもdisplayfdで各processが独立displayを確保する既存実装を確認した。
- 主CIは再起動/停止せず、最新観測で生成7,600/10,000一致へ進行中。修正版予備CIは600/10,000一致へ進行中。主154と予備154のhashはそれぞれmanifestと全一致。主のrelease測定は補正前の版なので、今後修正版の測定値と混同しない。旧主CIが成功しても既知のg+区切り反例が残るため、それだけでM2を閉じない。今回の分類は新しい反例の証明・先行失敗・1行修正・423 tests成功によるprogress。goalはactive/PARTIAL、M3〜M5/最終clone未達、人の確認待ちは既存4件だけ。

- 修正版のsh scripts/bench.shは2026-11-06T06:03:38Z returncode0（同-history-sync-bench-result.json/log、ハンドル58318）。全feature release、全10条件×100 sampleとCriterionが終了し、起動max3.363791ms/p99 2.641379ms、100MB max ASCII190.219227/Unicode239.070715/単一行220.314246ms、入力p99最大0.783095ms、max0.817740msで全目標内。原データ同-history-sync-observations.json、release SHA256=d845b2e3cd0f6c25e0b563f98b738e1cb30271e6ee6a44dba73472af92e7a6ad（同-history-sync-release.sha256）。予備154 source/Cargoはmanifestと不変。旧主測定値/旧主CIとは版を分け、修正版の全CI終了値はまだ未確定。

- 主CIは生成10,000/10,000のlive全状態一致を完了し、後続pty smoke/load/save/key/undo7/repeat4まで成功した（同-generated-main-ci.log）。後続の全手書き/nativeは実行中で、全CI終了値はまだない。追加修正版は生成3,000/10,000 live一致へ進行中（同-history-sync-ci.log）。main154と修正版154はそれぞれmanifestと全一致を再確認した。M2の最終対象はg+修正を含む版とし、主の旧固定版10,000成功だけでは閉じない。実装の追加反映/commitは両方の実行状態と修正版の全ゲートを確認して行う。


## 既存の後方line yank回帰と最新候補の再検証

- 前turnはg+の新反例・先行失敗・1行修正・423 testsと性能成功によるprogress。再開時に作業指示/進捗を再読。主と予備のCI sessionをpollして生存を確認した。M2監査を/tmp/rust-vim-audit-m2-gates.pyへ準備し、終了値/154 hash/423 Rust/全case marker/100MB/各100sampleのp99/maxを独立計算する判定を作った。最初はPENDING/exit3だった。
- 主CIが2026-11-06T06:11:26Z returncode1で停止したことをラッパーとtracebackで確認。初期本文「  日本\nx\nabcdef」の$jykkでNative cursor[1,6]、Rust[1,1]。全生成10,000成功の後でも既存手書きが失敗したので、完了とはしない。監査もこの非ゼロ終了値で正しく拒否した。
- Native追加probeは$jykkと4ljykでともに不一致、元のwm1j`."1ykは一致（同-backward-yank-column-review.json）。原因は生成6730の初期対処で後方line yankのexecute_motion前に希望列を無条件にNoneへしたこと。6730自体の根因は後に未設定mark移動で希望列を更新しなかった点として修正済みなので、無条件resetを残す理由がない。列末Endと通常Cellsの両方で希望列を保持するnativeを確認し、文字単位の特例ではなくそのreset1行だけを除く。
- 同じ欠陥のある予備CIはcwdとPGID1162278を検査し、generator1168802だけをSIGTERMした。wrapper/shellはその終了値を収集してreturncode143を保存した（同-history-sync-ci-superseded.json/-ci-result.json）。そのPGIDのprocessは全て終了。主の旧CIも既にterminalだったため、主を修正しても実行中の対象ソースを変えることはない。
- 予備のg+回帰を主へコピーした上で、後方yankの新規先行testがexit101（同-backward-yank-column-before.log）。g+実装1行を取り込み、後方yankのreset1行を除いて全generated回帰成功（同-after.log）。旧regressionは削除/変更していない。最新全workspaceは2026-11-06T06:14:37Z returncode0、424 Rust/ignore0、fmt/clippy/build/Python2+3（同-m2-final-workspace-result.json/log、ハンドル25100）。固定driver同-m2-final-driverで、g+3例とyank3例の6 Nativeを全41 register/71 mark含む全状態で比較して成功した。
- CIの生成10,000を末尾へ移し、既存コーパスを先に検査する順へ変更。以前のci.shとのcommand multisetが等しいこととsh -nを確認し、削ったテストはない。154 source/Cargoと固定ELFを同-m2-final-source.jsonへ固定し、最新主CIを2026-11-06T06:15:57Z（同-m2-final-ci-result.json/log、ハンドル19414）、最新benchを06:15:58Z（同-m2-final-bench-result.json/log、ハンドル59924）に開始した。
- 最新固定driverの保存Native10,000は10,000/10,000・失敗0（同-m2-final-generated-differences.json/-generated-diagnosis.log、ハンドル55878 exit0）。本文/cursor/全register/全markを保持した比較で、JSONのobserved=10000/passed=10000/failures=[]も確認する。既存Visual2,354も全状態一致（同-m2-final-visual-regression.log/-visual-failures.json、ハンドル30774 exit0）。live全CIと最新benchの終了値はまだない。監査の新しい対象は最新主154/424 Rustへ切り替え、過去のfailed/superseded結果を成功へ読み替えていない（同-audit-m2-final-gates.py、同-m2-final-gate-audit.jsonはPENDING）。人の確認待ちは増やさず、M2未達・M3〜M5/最終cloneも未達、goal active/PARTIAL。

- 最新主のbenchは2026-11-06T06:19:41Z returncode0（同-m2-final-bench-result.json/log、ハンドル59924）。全feature release、全10条件×100sampleとCriterionが完了。起動max2.368854ms/p99 2.240012ms、100MB max ASCII180.678395ms/Unicode238.008707ms/単一行207.443894ms、入力p99最大0.755432ms、sample最大0.804926msで全目標内。原データ同-m2-final-observations.json、release SHA256=372cbee17a22a40a87189b024fbad9ef78695d9264d9e786d944d05f6f307d48（同-m2-final-release.sha256）。最新154 hashも不変と確認。保存native JSONのobserved=passed=10000/failures=[]、保存Visual失敗配列=[]を明示assertした。
- 最新用の監査を実行し、100MB・全10条件・各100sample・p99/maxの再計算・release SHAは成功。現在の未達はm2-final/ciだけなのでPENDING/exit3（同-m2-final-gate-audit.json）。過去の不合格/終了済みCIを現在の成功へ変更しておらず、旧auditorも保存する。今回の分類は既存corpusの回帰原因の証明・先行失敗・最小修正・424 testsと性能成功によるprogress。M2チェック/code commitとM3〜M5/最終cloneは未達、goal active/PARTIAL。


## CI継続とEx接続点の読取（2026-11-06T06:37:59Z）

- 前turnは後方line yankの先行失敗/最小修正、424 Rust/ignore0と最新性能成功によるprogress。再開して作業指示/進捗を再読し、同じCIハンドル19414をpollして生存を確認した。今回も50秒pollでsessionが継続し、PGID1206256内のVim PIDが1238632→1239603へ更新され、無出力区間もfixtureを処理していることを確認した。プロセスを再起動していない。
- 最新CIで通常2671、mark78、prepared36、Blockwise853、特殊register480、指定grapheme差異2が全て成功した。続いてundo809 complete statesも成功（同-m2-final-ci.log）。この先にrepeat/macro/Visual/clipboard等と生成live10000があるため、M2通過条件とcode commitはまだ保留する。監査はm2-final/ciだけPENDING/exit3。154 source/Cargo不変も再確認した。
- 待機中の読取の問いは「M3 ExHandlerを現在のcommand入力とEffect実行へどこで接続するか」。coding-exploreとしてrv-ex/rv-regex、engineのinput/saving/Event/Effect、実行ファイルのsubmit/Editor生成と設計該当節だけを確認した。M3の実装・依存導入・Native検証はしていない（DEFERRED、M2通過後）。
- 接続点の事実（inspected）: crates/rv-engine/src/input.rs:150〜158はcommandを取り出してfile_commandへ渡し、Typedだけlast_commandを更新し、エラー時に生成入力を破棄する。crates/rv-engine/src/saving.rs:25はM1の簡易コマンド分解で、:q/:w/:wq/:recoverを処理する。crates/rust-vim/src/main.rs:135はEditor::defaultの生成点、同:9のsubmitはLoad/Save/Recover/Timer等の実I/Oを受け持つ。crates/rv-ex/Cargo.toml:7の依存はrv-engine向き、同src/lib.rs:1とrv-regex/src/lib.rs:1はまだ境界だけで実装なし。
- 設計docs/design.md:482どおり、engine側にtraitを置き実行ファイルでrv-exの実装を注入する必要がある。engineからrv-exへの逆依存を追加しない。入力由来によるlast_command/マクロ記録/undo区切りと、既存のpending save/load・原バイト保存を維持することが接続時の制約。最初のbuildable stepはpure parserとコマンド表の先行test（範囲/最小省略形/!・引数/コマンドごとのbar規則）。handlerの所有・再入・非同期継続の詳細はM2通過後の設計対象。読取の境界はこの接続経路までで、M3全体の完了とはしない。runtime変更0、M2 source154は固定したまま。今回のCI分類はverified wait、goal active/PARTIAL。


## CIのverified wait（2026-11-06T06:44:44Z）

- 前turnは通常2671等とundo809の成功、同CI生存/入力fixture進行を確認したverified wait。今回も作業指示/進捗を再読し、同じハンドル19414をpoll。50秒pollでもsessionが生存し、wrapperのchild1206294もkill(pid,0)で生存を確認した。PGID1206256内はdifferential-repeat.py（PID1242547）とVimを実行中で、後続のリピートコーパスを処理している。観測期限での再起動やテスト追加実行はしていない。
- 最新監査はm2-final/ciだけPENDING/exit3。154 source/Cargoはmanifestと全一致、release性能は既記の最新候補で成功済み。コード/コーパス/目標/チェック状態は変更しない。M2 code commit/通過条件、M3〜M5、最終clone検証は未達のまま、goal active/PARTIAL。


## リピート差分の完走（2026-11-06T06:48:42Z）

- 再開時に作業指示/進捗を再読し、最新CIハンドル19414を50秒ずつ2回pollして継続を確認。repeat2943 complete editor statesが全一致で完了した。PGID1206256の子はdifferential-repeat.pyからdifferential-macro.py（PID1250555）へ進み、Vim PID1251054を実行中。wrapper/child1206256/1206294も生存する。同じCIを再起動せず継続している。
- 最新監査は引き続きm2-final/ciだけPENDING/exit3。154 source/Cargo・性能原データ/ELFの照合は成功。design/decisions/third-partyの未commit差分も既存の実装/記録と読取照合し、新規runtime変更なし。git diff --check成功。今回の分類はverified wait。M2完了判定/code commit、M3〜M5、最終clone検証は未達、goal active/PARTIALを維持する。


## 生成差分の報告経路の読取監査（2026-11-06T06:52:12Z）

- 前turnの分類はrepeat2943の完走証拠を伴うverified wait。再開時に作業指示/進捗を再読。同じ最新CI19414を50秒ずつ3回pollし、PGID1206256内でdifferential-macro.py（PID1250555）とVim子が1251410→1252067→1253382へ進むことを確認した。最後の子はCtrl-Cを含むprepared macroを処理中。終了値は未確定で再起動なし。監査はm2-final/ciだけPENDING/exit3、154 source/Cargoとrelease SHA/性能は不変で成功。
- coding-reviewの対象を生成器、最小化、differential.py/ci.sh差分、Python回帰2ファイルへ限定して読取確認した（inspected、Rust diff全体のreviewとはしない）。全状態compare、入力順の最初の失敗、未開始futureのcancel、元case/atomの保存、JSONpointer、同じ不一致の維持、budget/inconclusiveの明示、元native状態の再照合、固定Escape suffix、1-minimal判定を確認。この範囲では具体的な欠陥を確認しなかった。実行証拠は既記のPython2+3/旧ELF失敗報告と最新CIを用い、追加runtime変更はしない。
- 今回はverified wait。M2のcode commitと通過判定、M3〜M5、最終cloneは未達、goal active/PARTIAL。


## マクロと原バイト差分の完走（2026-11-06T06:53:44Z）

- 前turnはCI19414のverified wait。今回も再開時に作業指示/進捗を再読し、同じsessionを50秒poll。macro895とraw72の全状態一致を確認。PGID1206256内はdifferential-visual.py（PID1253608）へ進み、Vim1254375が実行中。終了値は未確定で再起動なし。最新監査はm2-final/ciだけPENDING/exit3、154 source/Cargo・release SHA・性能は全て不変/成功。
- coding-reviewとしてcoreのlib/undo差分、engineのinsert/undo/delete/operator/put/block_put/motion/parser/marks/visual/lib差分、mark-driverとview変更、新規engine31回帰/core undo_save3回帰と追加undo/Visual回帰を読取確認した（inspected）。UndoSaveの継続が直前保存範囲に含まれる編集だけへ適用され、Edit/逆Editを削らないこと、一段履歴移動が親を経て対象の枝へ進むこと、無移動g+でもgroupを閉じること、Native反例の各assertが残ることを照合。この範囲では具体的欠陥は未確認。周辺全体を含むRust変更の全review完了とはしない。runtime変更なし。
- 今回はverified wait。M2通過判定/code commit、M3〜M5、最終cloneは未達のまま、goal active/PARTIAL。


## Visual差分の完走（2026-11-06T06:56:58Z）

- 前turnはmacro895/raw72の完走証拠を伴うverified wait。今回は作業指示/進捗を再読し、同じ最新CI19414を50秒ずつ3回poll。Visual720/720 full states matchedを確認し、PGID1206256内の子はdifferential-visual-objects.py（PID1255538）へ進んだ。Vim子1255816→1256483の更新も確認。終了値は未確定で再起動していない。
- 最新監査はm2-final/ciだけPENDING/exit3。154 source/Cargo・release SHA・性能は不変/成功。runtime変更なし、M2 code commit/通過条件、M3〜M5/最終cloneは未達。今回もverified wait、goal active/PARTIAL。


## Visual object/countの完走（2026-11-06T07:05:17Z）

- 前turnはVisual720完走を確認したverified wait。今回も作業指示/進捗を再読し、CI19414を50秒ずつ10回poll。同一sessionの継続と、Visual objects400→600→800→1000→1200→1400→1600→1800→1851、続くVisual counts100→200→300→320の全状態一致を確認した。visual objects: 1851 complete states matched Vim 8.2、visual counts: 320 complete states matched Vim 8.2の最終markerが記録済み。
- PGID1206256のwrapper/child1206256/1206294は生存し、現在differential-mark-commands.py（PID1261908）とVim1262005を実行中。CIの終了値はまだ未確定。観測期限での再起動はしていない。最新監査はm2-final/ciだけPENDING/exit3、154 source/Cargo・release SHA・性能は不変/成功。runtime変更なし。
- 今回もverified wait。M2 code commit/通過条件、M3〜M5/最終cloneは未達、goal active/PARTIAL。


## マーク完走とクリップボード基準Vimの指定漏れ（2026-11-06T07:11:20Z）

- 前turnはVisual object/count完走を確認したverified wait。作業指示/進捗を再読し、CI19414を同じsessionで50秒ずつ6回poll。local mark282/282、file mark212/212、special mark609/609の全状態一致を確認した。
- その後、CIは2026-11-06T07:10:28.902718Z returncode1で終了（/tmp/rust-vim-m2-final-ci-result.json/log）。原因は起動時に私がRV_CLIPBOARD_VIMを指定し忘れたことで、differential-clipboard.py:14の必須機能検査が既定Vimの-clipboard/-X11を拒否した。アプリの不一致ではないが、このCIを成功とは記録しない。PGID1206256のprocess不在も確認。旧監査はこの非ゼロ終了値を拒否するため、その結果を変更しない。
- 既記の補助/tmp/rust-vim-clipboard-reference/source/vim-8.2.3995/src/vimはVim8.2 patches1-3995/+clipboard/+X11/+xterm_clipboardであることを改めて確認。154 source/Cargo全hashが固定manifestと一致することを確認して、ci.shの失敗行から末尾までの5コマンドをそのまま/tmp/rust-vim-m2-final-ci-continuation.shへ抽出した。clipboard差分、pty-clipboard、mark Transaction差分、Python性能4件、生成live10000を保持し、元scriptとの差分割は/tmp/rust-vim-m2-final-ci-continuation-plan.jsonへ保存した。通過済み30コマンドを成功した事実と、scripts/ci.sh自体がexit1だった事実を区別する。最終cloneでの全CI成功条件は変えない。
- 上記環境変数を明示した後続を2026-11-06T07:11:06Zに開始（/tmp/rust-vim-m2-final-continuation-result.json/log、ハンドル17039、wrapper1265707/child1265745）。元CIの再起動ではなく、未実行分の実行である。runtime変更0。M2全コーパス通過/commit、M3〜M5/最終cloneは未達のまま。今回の分類は新しい失敗の原因特定と環境修正によるprogress。goal active/PARTIAL、人の確認待ちは増やさない。


## クリップボードと残りの既存ゲート完走（2026-11-06T07:13:53Z）

- 前turnは基準Vimの指定漏れを診断/修正し後続を開始したprogress。作業指示/進捗を再読し、後続ハンドル17039を50秒ずつ2回pollして生存を確認。clipboard258全状態/公開UTF-8・Vim target、pty clipboard6、mark transactions63+undo/redo189+編集後4、Python性能4が全て成功した（/tmp/rust-vim-m2-final-continuation.log）。既存コーパスの未実行分はなく、最後の生成live10000へ進んだ。seed90530550456358/canonical SHA f15834fe6c5ea0996e7d2706cd9cede6d1e0efb35ef9945e2c18725b436a06b3が既記と一致し、100/10000 full states matchedを確認。完走とは数えない。
- 現在PGID1265707内のgenerator1271952と独立Vim4個が実行中、wrapper/child1265707/1265745も生存。後続の終了値は未確定、source154/release性能は不変。元CI19414は終了値1のまま保存する。
- 同じsourceの段階ゲートの証拠を監査する/tmp/rust-vim-audit-m2-final-component-gates.pyを準備。元CIが609完走後のclipboard機能検査でexit1だったこと、起動コマンド/環境/作業path、通過済み30と後続5の連結が現ci.shの全35コマンドに厳密一致すること、後続scriptに削除がないことを検査する。旧全CI監査は変更しない。新しい結果/tmp/rust-vim-m2-final-component-gate-audit.jsonはPENDING/exit3で、whole_ci_succeeded=falseを明示し、元失敗と後続終了値を別保持。生成完走と後続exit0、全marker/424 Rust/ignore0、source154、全性能原sample/ELFが揃うまで段階ゲートを閉じない。
- 最終条件の最新cloneでscripts/ci.sh全体exit0を得る要件はそのまま未達。今回はverified wait。M2の生成完走/commit、M3〜M5/最終cloneは未達、goal active/PARTIAL。runtime変更0、人の確認待ちも追加しない。


## 生成liveの中間観測（2026-11-06T07:24:17Z）

- 前turnはclipboard/残り既存ゲートの完走と生成開始を確認したverified wait。今回も作業指示/進捗を再読し、後続17039を50秒ずつ11回poll。同じgenerator1271952が継続し、生成live400→800→1300→1700→2100→2500→3000→3400→3800→4300→4700→5100/10000の全状態一致を確認。PGID1265707内のwrapper/childと独立Vim4個も生存（最後は1284504/1284506/1284508/1284510）。途中値であり完走とは数えない。
- component監査は後続終了待ちでPENDING/exit3。154 source/Cargo・release SHA・全性能原sampleは不変/成功。元CIexit1/whole_ci_succeeded=falseを維持し、コード/入力/件数/比較fieldは変更していない。今回もverified wait、M2生成完走/commit、M3〜M5/最新clone全CIは未達、goal active/PARTIAL。


## 生成live10,000完走とM2の段階監査（2026-11-06T07:34:22Z）

- 前turnは生成5100まで確認したverified wait。今回は作業指示/進捗を再読し、同じ後続17039をpollし続け、10,000/10,000全状態一致と終了値0を確認した。component監査も全項目成功/exit0、source154とrelease ELFは最後まで不変。元CI本体exit1は環境指定漏れの事実として保持し、最新cloneの全CI exit0要件へ読み替えない。通過済みのRust補正/回帰を先に、生成ハーネス/最小化/CIゲートを次にコミットする。
- Rust27ファイルは同じ固定sourceの424 testsと全Native/pty/性能でexecuted、文書は実測値/コードと照合してinspected。入力/比較field/数値目標/既存testsの削除や緩和なし。生成物__pycache__はcommit対象へ含めない。今回の分類は生成完走・監査成功によるprogress。M3〜M5/最終cloneは未達、goal active/PARTIAL。


## M2ローカル通過条件の完了

- マーク/編集/undo補正とRust27ファイルをc7f8114へコミット。続けて生成器、最小化、配送と最小化の回帰、ci.shへの追加の6ファイルを独立したゲートとしてコミットする。固定seed入力10,000件と手書きの全既存コーパスを本文/cursor/全register/全markで照合し、既存テスト/比較field/数値目標を減らさず全一致した。失敗時の原case/全状態保存・atom単位最小化・非ゼロ終了は古い固定ELFの再現で検証済み、最小化の独立oracle3件とEscape配送2件も成功。6ファイルは最新の同一source実行でexecuted。チェックリストの手書き/生成/自動最小化/単一buffer編集一致を完了とした。
- 全35コマンドの分割実行は段階検証の証拠として保持する。元全CIの環境指定漏れによるexit1を隠さず、全CI本体がexit0だったとは主張しない。最終cloneで全ci.shを補助Vim指定付きで通す要件は未達のまま。全体goalはactive/PARTIAL、次はM3。


## M3 Exパーサの最初の単位

- M2はc7f8114/d90b545へコミット完了し、全生成/既存コーパスの実行証拠は固定したM2版のものとして保持する。以降rv-exを変更したため、M2 manifest154のhashを現在のM3 sourceへそのまま適用しない。M2旧全CIexit1と後続exit0、最終clone全CI未達は引き続き区別する。
- coding-plan/implementの境界は純粋な構文解析（Rust2ファイル）と定めた。engineの入口/保存/Effectを変えず、未解決アドレス、command/bang/arguments、表による最小省略形/bar policyを返す。先行10テストは未定義APIでexit101、実装後exit0。Vim fullcommand()で53定義の最小形を採取し、実装に対し全255 prefixも一括比較して一致（/tmp/rust-vim-ex-command-names.json、同-ex-abbreviation-final-audit）。これはExコマンドを実行した差分100件とは数えない。
- :r!printf x | catがExのcatと誤解釈される先行失敗を追加し、Nativeがtext=[x,a]/error空となることを確認（同-ex-read-pipe.json）してpipe保持を修正。escaped末尾spaceがpathだけへ切り詰められる先行失敗も固定し、Nativeが実際にspace付きfilenameへ保存することを確認後、escape-aware trimへ修正。既存テストを削らず、normal末尾space/mapの引用符/逐次parse_next/Unicode byte offsetを含め14テスト全成功。
- 最新の検証は同-m3-parser-final-checks-result.json/log、2026-11-06T07:43:20.302282Z returncode0。cargo fmt --all --check、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests438/ignore0、全feature buildが成功。旧13テスト/437件の検証とは分ける。監査同-m3-parser-final-audit.jsonは438/14/53定義/255観測を確認。最新155 source/Cargo hashは同-m3-parser-source.jsonに保存。Rust2ファイルはexecuted、設計/判断/進捗/出典/チェックの文書5ファイルはコードと実測へ照合しinspected。
- M3 Exパーサ先頭3項目のみ完了。ExHandler/実行ファイル注入・M1入口置換・実行/regex/mapping/options/差分/30分fuzzは未達。現在のEditorはM1のfile_commandのままで、このparserが日常編集へ接続済みとは主張しない。今回の分類はM2完走/2commitとM3先行失敗・実装・438テスト成功によるprogress。goal active/PARTIAL、人の確認待ちは既存4件だけ。


## ExHandlerのengine側境界

- 前turnはM2の2commitとM3 parser実装/438件成功によるprogress。今回も作業指示/進捗を再読し、保存/入力/Event/実行ファイルを読取。:w | qを単純なloopで接続するとSave完了前にqを評価するため、今回のbuildable単位はengineの再入可能な注入APIに区切った。最終目標とM3の注入/入口置換チェックは未完了のままである。
- 新規5先行テストはExHandler未定義でexit101、実装後に成功。Rc<dyn ExHandler>を複製して呼び、同じhandlerへの再入、Effectの伝達、command_line終了、Typed/Macro由来と:レジスタ、Errによるmacro残部破棄と後続Typed保持、過去のエラーがOk空結果のマクロを止めないことを検証。input.rsのEnterをexecute_exへ接続し、未注入の場合はM1へ委ねる。main.rsは変更しておらずrv-exの実装もまだ注入していない。
- rv-engine全testは/tmp/rust-vim-ex-handler-engine.logでexit0。最新全体は/tmp/rust-vim-m3-ex-handler-checks-result.json/log、2026-11-06T07:48:54.047381Z returncode0（ハンドル77668）。fmt check、workspace/all-target/all-feature clippy -D warnings、workspace/all-feature tests443/ignore0、全feature build、pty save（CRLF/末尾LFなし/CP932/外部変更force）、undo7、macro8が成功。現在のRust4ファイルはexecuted、設計/判断/進捗はコードと証拠へ照合してinspected。manifest同-m3-ex-handler-source.jsonの157 runtime/Cargo、監査同-m3-ex-handler-audit.jsonへ記録した。M2の旧manifestと混同しない。
- 次はstructured file API、requestに紐付く非同期Ex継続、rv-exからの実操作、実行ファイル注入の順で先行テストとともに接続する。ExHandlerとM1入口置換のチェックは、この接続とptyで実際に確認するまで保留。M3のコマンド/regex/mapping/options/差分/30分fuzz、M4/M5/最終cloneは未達。今回の分類は先行失敗・実装・443件/pty成功によるprogress、goal active/PARTIAL。


## 構造化したFileCommand API

- 前turnはengineの再入可能なExHandlerを31d1815へコミットしたprogress。再開時に作業指示/進捗を再読し、saving.rsと既存save/recoveryテストを確認した。今回の単位はM1の操作を文字列解釈から切り離すAPIで、async継続や実行ファイル注入を先に成功とは数えない。
- FileCommand/execute_file_commandの7先行テストは未定義APIでexit101、実装後に全成功。書き込みsnapshot/CP932/Dos/末尾LFなし/expected metadata/force、名前未設定のエラーでrequestを予約しないこと、PathBuf末尾space保持、dirty quit/force、roundtrip警告、二重保存拒否とstale応答無視、失敗後のdirty保持/再試行の新request、復元待ちをforceで飛ばさないことを確認した。M1文字列入口もこのAPIへ委譲し、既存の保存状態機械とfinish_saveは保持する。
- /tmp/rust-vim-m3-file-command-checks-result.json/logは2026-11-06T07:53:40.912050Z returncode0（ハンドル50841）。rv-engine全testは同-m3-file-command-engine.logでexit0。その後fmt check、workspace/all-target/all-feature clippy -D warnings、workspace/all-feature tests450/ignore0、全feature build、pty save/undo7/macro8が成功。Rust3ファイルはexecuted、設計/判断/進捗は実装/実測へ照合してinspected。manifest同-m3-file-command-source.jsonの158 runtime/Cargo、監査同-m3-file-command-audit.jsonに保存。
- M3 ExHandler/実行ファイル注入・M1入口置換・ファイルMVP等のチェックは変更しない。次は保存requestと成功versionに紐付くEx継続と入力の待機/再開・失敗/中断を先行テストで確かめ、rv-exの実行実装とmain注入へ接続する。M3の残り/M4/M5/最終cloneは未達。今回も先行失敗・実装・450件/pty成功によるprogress、goal active/PARTIAL。


## 保存成功後のEx継続と入力再開

- 前turnはFileCommand APIを4b74c07へコミットしたprogress。今回も作業指示/進捗を再読し、ex/input/saving/Eventを確認。保存requestへ継続を結び付けてキーキューを止める方式を選び、10先行テストをdefer_ex_after_save未定義でexit101にした後、実装して成功。復元の完了後にrecovery flagを外してから後続qを実行できる回帰も追加し、計11件が成功した。
- 新規11件はcallbackで状態遷移を観測し、保存完了前に後続を呼ばないこと、I/O失敗/版不一致、stale/重複応答、待機中のtyped/macro順序と別undo、失敗時のmacro残部破棄とTyped保持、連続する2保存のrequest分離、wq後のQuit優先、Typed Ctrl-Cで後続/quitを取り消して保存I/Oは完了まで保持、存在しない/重複deferの拒否、待機中の直接Ex呼び出しで上書きしないこと、復元継続を検証した。元の入力由来も保存し、継続実行の前に復元する。
- /tmp/rust-vim-m3-ex-save-checks-result.json/logは2026-11-06T07:59:51.169747Z returncode0（ハンドル82941）。rv-engine全testは同-m3-ex-save-engine.logでexit0。その後fmt check、workspace/all-target/all-feature clippy -D warnings、workspace/all-feature tests461/ignore0、全feature build、pty save/undo7/macro8/interrupt5が成功。Rust5ファイルはexecuted、設計/判断/進捗はコードと証拠へ照合してinspected。159 runtime/Cargo hashは同-m3-ex-save-source.json、監査は同-m3-ex-save-audit.json。
- main.rsはまだ従来の未注入Editorであり、rv-exの実行実装も未接続。この11テストは内部継続機構の検証で、実コマンド:w | qのNative差分としては数えない。M3の注入/入口置換とファイルMVP等のチェックはまだ変更しない。次はrv-ex実装とmain注入、実パーサ経由の統合テスト/ptyへ接続する。M3残件/M4/M5/最新cloneは未達、今回もprogress、goal active/PARTIAL。


## 実行ファイルへのEx注入とM1入口の置換

- 前turnは保存/復元継続を258d3d9へコミットしたprogress。作業指示/進捗を再読し、rv-ex/実行ファイル/既存ptyを確認。先行10統合テストはExecutor未定義でexit101。Executorを実装して全成功。main注入前の新規ptyはNativeがwrite | quitで保存・終了した一方、Rustがwriteを拒否してtimeout/exit1となった（/tmp/rust-vim-m3-ex-entry-before.log）。mainでExecutorを注入した後、同じ9ケース全てが両実装で期待保存バイト/ファイル名と一致し、端末状態も復元した（同-ex-entry-after.log）。テストを減らしていない。
- Executorはparse_nextからFileCommandへ渡し、Save/Recoverの残りをrequestへ結び付ける。統合10件はfull/short/force、保存後q・失敗、先行保存後の後続構文エラー、連続保存、escaped pipe/末尾space/literal %/日本語path、%/#展開、未実装フォームの拒否、macro tailとcomment、Typedの:register保持、復元を検証。rv-coreは通知型の統合テスト用dev依存だけに追加し、Cargo.lockも同時更新。新しい外部crateは追加していない。
- 最新/tmp/rust-vim-m3-ex-entry-checks-result.json/logは2026-11-06T08:10:31.364938Z returncode0（ハンドル12837）。先にrv-ex/rust-vimの全testが同-ex-entry-crates.logで成功。その後fmt check、workspace/all-target/all-feature clippy -D warnings、workspace/all-feature tests471/ignore0、全feature build、smoke/load/save/Ex9/key/undo7/repeat4/macro8/interrupt5/raw/Visual6のptyが全成功。Nativeのencoding=utf-8を明示した最終scriptでも9件一致。さらに現行clipboard-driverをbuildし、同-ex-entry-clipboard-result.json/logが08:11:25.677241Z returncode0、pty clipboard6も成功した。
- 162 runtime/Cargo hashは同-m3-ex-entry-source.json、監査同-m3-ex-entry-audit.json。cargo treeのnormal依存でengineにrv-exの逆依存なし、rv-ex runtime依存はengineだけ。engine/exのsrcでstd::fs/io/process/tokio参照なし。CIはpty-ex.pyを1行追加しただけで全既存コマンドと順序を保持し、sh -nも成功。このunitのローカル検証は全scripts/ci.sh実行とは区別し、最新cloneの全CI条件は未達のまま保持する。
- Rust4ファイル/Cargo2ファイル/Python1ファイルはexecuted。ci.shは構文検査/旧全コマンド保持/追加コマンドのローカル実行を確認し、配線の内容もinspected。設計/判断/進捗/チェック文書はコードと実測へ照合しinspected。sourceは最後まで固定した。M2性能値は固定M2版の証拠で、最新M3の性能へ流用しない。
- ExHandler実行ファイル注入とM1入口置換の2項目を完了。:e/:r・部分範囲書込・filename展開/追加フォームの残件や、M3全体の100件/各5件差分・regex/mapping/options/30分fuzzはまだ未達なのでファイルMVP/通過条件等は変更しない。既知差異/人の確認待ちへは追加しない。今回は先行失敗・実装・実行ファイル接続・471件/全pty成功によるprogress、goal active/PARTIAL。


## :eのNative切り分けとcore再読込トランザクション

- 前turnはEx入口を9cfbe67へ接続し471件/全ptyが成功したprogress。今回も作業指示/進捗を再読し、loading.rsとloadテストを確認。既存open_fileはBufferを作り直すため、そのまま:e!へ使うとundo/marksを失うと切り分けた。
- Nativeの実打鍵6観測を/tmp/rust-vim-m3-edit-native.json、追加5観測を同-m3-edit-more-native.jsonへ保存。dirtyな:eの拒否、:e!後もuで元の編集へ戻りredoできること、内容が同じreloadもundo項目になること、named/Visual/change/last-cursor marksの保持、EOF外の./"保持、読込後の[]、現在カーソルとundoカーソルの異なる位置を確認。さらに外部でファイルを短くした後の:e!を同-m3-reload-shorter-native.jsonへ採取し、短くなった行末を越すa=[2,3]と新EOF外のb=[3,4]を保持することも確認。Vimの固定ソースdo_ecmd/readfile/u_find_first_changedも読取で照合した。これはNativeだけの診断であり、Rustの:e差分成功件数へは数えない。
- 新規reload.rsの6先行テストはMarkPolicy::Reload未定義でexit101、実装後exit0。名前付き/Visual/change/Window markのnative座標保持、raw80を含む旧内部列→新Unicode内部列の変換とundo時の原バイト復元、empty fileとempty lineの4組、内容不変でも独立undo、部分全置換の原子的拒否、非空本文にempty flagを立てる誤用の拒否を検証した。Reloadは単一の全バイト範囲Editに限り、既存Buffer::apply/UndoSave/逆Edit記録を通す。まだloading.rs/Executorからは使っていない。
- /tmp/rust-vim-m3-reload-checks-result.json/logは2026-11-06T08:26:59.301310Z returncode0（ハンドル89273）。rv-core全testは同-m3-reload-core.logでexit0。その後fmt check、workspace/all-target/all-feature clippy -D warnings、workspace/all-feature tests477/ignore0、全feature build、smoke/load/save/Ex9/key/undo7/repeat4/macro8/interrupt5/raw/Visual6のptyが全成功。Rust2ファイルはexecuted、設計/判断/進捗/出典はコードとNative観測へ照合してinspected。manifest同-m3-reload-source.jsonは163 runtime/Cargo、監査同-m3-reload-audit.jsonへ記録。
- :eの実行・load完了後のEx継続・カーソル/[]設定は次の単位であり、ファイルMVP/通過条件のチェックは変えない。M3残件/M4/M5/最終cloneも未達。今回の分類はNative切り分け・先行失敗・core実装・477件成功によるprogress、goal active/PARTIAL。


## :eの実行・読込継続と履歴の区別

- 前の単位はcore再読込をc077db5へコミットしたprogress。作業指示/進捗を再読し、loading/ex/saving/ExecutorとVim固定ソースを確認した。別ファイルからの復帰を/tmp/rust-vim-m3-edit-return-native.jsonと同-return-tree-native.jsonへ採取し、undo項目が消えても変更番号が残ることを確認。さらに同-return-branch-native.jsonで直前にundoした状態を観測し、seq_cur=1/seq_last=2、復帰後の次の編集seq3、そのundo先0を確認した。単一のbaseだけで現在番号も表せるという仮説は棄却し、baseとroot_sequenceへ分けた。
- coreのReset先行テストは未定義APIでexit101。実装後は履歴を破棄して保存版を更新し、旧番号へ移れず、次の編集とundo/redoで新番号と起点へ動けることを確認。g-/g+は欠番を飛び越す。Exの9先行統合テストは実装前に0/9成功・exit101、接続後に全成功。busy/stale/二重登録・マクロ失敗後のTyped保持・空の既存/新規ファイル・分岐履歴・原バイトのWindow前位置も追加し、最終15件が成功した。
- FileCommand::EditをExecutorから既存読込ワーカーへ渡し、PendingLoadで起動とExを区別する。要求IDへ後続を結び付け、成功後に本文/形式/meta/保存版を確定してから継続する。失敗は元バッファを保ち、後続Exと生成入力を破棄する。Ctrl-Cは読込待ちを外して遅い応答を無視する。同一ファイルの再読込はReload/Saveで独立undo、別ファイルからの復帰はReload/Resetで既存mark/最終カーソルを保つ。unnamedの名前なし:e!とdirtyな通常:eは拒否する。
- 実ファイルI/Oを完了させるex-driverとdifferential-ex-edit.pyを追加。新規Vim差分は最初にindent付き新ファイルのPC mark、次に新規ファイルと空の既存ファイルの読込markに差を検出した。Vimのfileio.c/do_ecmdを読取で照合し、それぞれ回帰テストを追加して修正。本文/cursor/41register/71mark/保存バイトの24件が一致した。レビューで原バイトからUnicodeへのWindow前位置の列変換を見落としたことを発見。先行テストで旧内部列4が残る失敗を再現（同-edit-context-before.log、exit101）し、with_context_marksを通して新内部列3へ補正後15件成功（同-edit-context-after.log）。行追加/削除/Change後のreload/undo/redoを追加し、最終36件が全状態と保存バイトで一致した。
- 修正前candidateの同-edit-checks-result.json/logは2026-11-06T08:49:46.982292Z returncode0。492 Rust/ignore0、fmt/clippy/build、全pty（Ex13）とundo差分809件が成功。ただしWindow列補正前の証拠なので最終ソースの検証とは区別する。修正後の166 runtime/Cargo hashは同-edit-final-source.jsonへ固定し、同-edit-final-checks-result.json/logは2026-11-06T08:55:51.098246Z returncode0（ハンドル48180、wrapper1401576/child1401652も終了）。493 Rust/ignore0、fmt check、workspace/all-targets/all-features clippy -D warnings、全feature build、全pty（smoke/load/save/Ex13/key/undo7/repeat4/macro8/interrupt5/raw/Visual6）、Ex差分36、undo差分809が全て成功した。同-edit-final-audit.pyもexit0で、terminal0/全marker/source166の全hash/既存CI全コマンドの保持を検証し、同-edit-final-audit.jsonへ保存した。CIは既存clipboard example buildへex-driverを追加し、新差分を1コマンド挿入しただけで既存の検証を保持する。sh -nとgit diff --checkも成功。これは単位のローカル検証であり、全scripts/ci.shまたは最終cloneが成功したという意味へ読み替えない。Rust11ファイルとPython2ファイルはexecuted、ci.shは構文/配線/旧コマンド保持と追加コマンドのローカル実行で検証した。設計/判断/進捗の文書3ファイルはコード・Native観測・実測と照合しinspected。
- :rに向けたNativeだけの9観測は同-m3-read-native.json。0/現在/数値/%アドレスによる挿入、空の読込、undo/redo、不存在を調査した。空/失敗でもundo予約ができ、本文不変ならmodifiedは立たない。この調査はRustの:r差分成功として数えない。次は範囲解決と:rの予約・非同期挿入を先行テストから実装する。
- ファイルMVPは:r・部分範囲書込・追加filename指定等が残るためチェックを変更しない。M3の100件/各5件・regex/mapping/options/30分fuzz、M4/M5、最新cloneの全CI/性能/保存障害注入等は未達。M2の旧性能値は最新M3へ流用しない。今回もprogress、goal active/PARTIAL、人の確認待ちは既存4件だけ。

## :rへ向けた範囲解決

- 前turnはddc1897で:e接続と493件/Native36/undo809を完了したprogress。再開時に作業指示と進捗、clean worktreeを確認。今回もprogressとして、rv-exへResolvedRange/resolve_rangeを追加した。現在/最終/数値/offsetを解決し、mark/検索は現在行を渡すcallbackへ委譲する。commaは元の現在行、semicolonは直前のアドレスを基準とし、最後の2アドレスを範囲として返す。0を保持してコマンド固有の許可判定を後段へ残す。
- 先行4テストは未定義APIでexit101（/tmp/rust-vim-m3-range-before.log）、実装後rv-ex全test成功（同-range-crate.log）。既定/全体/0、comma/semicolon、mark/検索callback、複数アドレス、offset/overflow/未定義mark/逆順エラーを検証。Nativeの:rを実ファイルへ実行し、0/%/2,.+1/2;.+1/1,2,8/$-2の挿入位置6件を照合して一致（同-range-native.json）。これはRustの:r実行差分件数には加えない。
- 同-range-result.json/logは2026-11-06T08:58:09.291719Z returncode0。fmt check、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests497/ignore0が成功。Rust3ファイルはexecuted。Executorへの範囲接続、実検索、:rのundo予約/非同期挿入はまだ未実装なので、チェックリストは変更しない。M3残件/M4/M5/最終clone条件は未達、goal active/PARTIAL。次はこの範囲を:rの挿入位置へ接続する。

## :rの非同期挿入（作業中）

- 前turnはdd797f9で範囲解決をコミットしたprogress。今回はFileCommand::ReadとPendingLoad.afterを追加し、Executorのreadへ範囲解決を接続した。先行read統合テストはexit101、実装後に先頭/現在行後/末尾の3位置で本文・元buffer保持・undoが成功（/tmp/rust-vim-read-before.log、同-read-after.log）。実装はまだ未コミットである。
- 読込開始時にsave_undo_lines(after,0,cursor)を予約し、完了時の挿入をContinue/Linewiseで同じ履歴へ追加する。空の読込は本文を変えず操作markを更新し、metaなしの不存在はエラーとする。Ex継続は既存request経路を通す。現在のNative比較5件（同-read-diff.json）は全て本文/cursor/marks一致だが、代替名register #だけ不一致。Vimは:rの引数を代替名にするが現実装は未設定。次はsaving.rsのname_buffer/alternateの既存経路を確認し、この挙動を先行テストへ固定して補正する。
- semicolonで更新された現在行の反映、空/失敗/中断/連続read/マクロのundo、全体チェックと実ptyは未検証。全workspace検証とcommitはこれらを補正後に実施する。ファイルMVPチェックは未完了、goal active/PARTIAL。現在の差分を成功扱いせず、5件のNative反例を次の作業根拠として残す。

## :rの代替名補正と81件の差分

- 前turnは:r接続とNativeの#不一致を特定したprogress。今回も作業指示/進捗を再読し、保存で既に使うname_buffer/alternateを確認。先行テストの#空文字の失敗を再現後、読込開始時に対象を代替名へ設定するよう補正した。失敗しても代替名を保持し、後続quitを実行しないことを検証した。
- scripts/differential-ex-read.pyを追加し、3種の初期本文×3種の読込内容×3位置×undo/redoの81件を全text/cursor/register/markで照合。初回はcase12の空ファイルを0rで読む際の]だけ不一致（/tmp/rust-vim-read-failure.json）。終了位置が0なら]を未設定にする補正と回帰テストを追加後、81/81全状態一致（同-read-native.log、session57563 exit0）。古いfailure.jsonは初回反例として保持する。入力/比較fieldを削っていない。
- rv-engine/rv-ex全test（同-read-crates.log、session61423 exit0）、fmt、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests501/ignore0が成功。同-read-checks-result.json/logは2026-11-06T09:03:10.550602Z returncode0、session22271も終了。追加readテストは4件で、位置3種、代替名と失敗、空0r、Ctrl-C後の遅い応答を確認した。
- runtimeとテストは引き続き未コミット。次はsemicolonの現在行反映、連続read/マクロのundo、実pty、CIへの81件接続を確認してからコミットする。M3全コマンド各5件/100件という条件をreadだけの81件で満たしたことにはしない。ファイルMVP・M3残件・M4/M5・最終cloneは未達、goal active/PARTIAL。今回も不一致の修正と検証によるprogress。

## :rの連続実行と最終チェック開始

- 前turnは#と空0rのマークを修正して81件/501テストを通したprogress。今回も作業指示/進捗を再読し、同じ81件を保持したままsemicolon/comma、barでの連続read、独立した2read、録画/再生マクロとundoの6件を追加。87/87全状態一致（/tmp/rust-vim-read-expanded.log、session46642 exit0）。
- semicolonのundo位置を2行目と仮定した単体テストは失敗したが、実Nativeで同じ一行挿入を観測すると4行目だった（同-read-semicolon-native.json）。期待値の根拠が誤っていたため、Nativeに基づく4行目へ訂正した。実装を変更して誤った期待へ合わせていない。read単体は5件になった。
- pty-exへread %/0read %/連続read後の保存終了を追加し、既存13ケースを保持して16ケースとした。ci.shへread差分を1行追加。最新の全チェックは同-read-final-checks.sh、同-read-final-result.json/logで開始（session32879）。crate tests、fmt、全target/all-feature clippy、workspace tests/build、実ex-driver build、read87/edit36差分、pty Ex16/load/save/undo/macro/interruptの順。未完走のため成功やcommitとして扱わない。次回は同session/JSONと実processを確認して継続し、終端後に全件数とエラーなしを確認して文書/commitを完了する。goal active/PARTIAL、今回もprogress。

## :rの完走とコミット

- 前turnは87件の追加検証と最終チェック開始というprogress。今回も作業指示/進捗を再読し、同じsession32879、wrapper1432794/child1432922の生存と子プロセスを確認して待機。最終チェックは2026-11-06T09:08:22.303688Z returncode0で完走した。再起動していない。
- /tmp/rust-vim-read-final-result.json/logに502 Rust/ignore0、fmt check、workspace/all-targets/all-features clippy -D warnings、全feature build、read87/edit36の全状態差分、pty Ex16/load/save/undo7/macro8/interrupt5の成功を記録。CIは既存コマンドを全て保持してread差分1行だけを追加し、sh -n/git diff --checkも成功。監査同-read-final-audit.json、現在170 source/Cargo hashは同-read-final-source.jsonに保存した。今回の検証を全scripts/ci.sh/最終clone成功へ読み替えない。
- Rust4ファイル・Python2ファイルはexecuted。ci.shは配線/旧コマンド保持/構文/追加コマンド実行を検証。設計/判断/進捗は実装・Native・実測へ照合してinspected。途中の不一致、誤ったsemicolon期待値、未完走の記録は経緯として保持する。現在の同一ソースは上記の完走証拠を持つ。
- 通常ファイルの:rを構造化API・範囲解決・非同期読込・挿入・undoへ接続した。検索アドレス、shell読込、追加filename指定、部分範囲書込などが残るためファイルMVPはまだ未完了。M3各コマンド5件/regex/fuzz等、M4/M5、最新clone全条件も未達。次は部分範囲:wのsnapshotとdirty判定をNativeへ照合し、既存保存保護へ接続する。goal active/PARTIAL、人の確認待ちは既存4件だけ。今回は完走/監査/文書反映によるprogress。

## 部分範囲:wの事前観測

:rを17afd62へコミット後、Nativeの範囲保存5件を/tmp/rust-vim-partial-write-native.jsonへ採取。2w copyは指定行だけを保存してdirtyを保ち代替名を更新、2w! %は現在ファイルを部分内容へ置き換えてもdirtyを保つ。1,$wは全文保存としてdirtyを落とす。forceなしの2w %はE140でファイルを変更しない。次はこの違いを先行テストへ固定し、部分snapshotの保存と元buffer版照合を分離する。これはNativeのみの調査でRustの範囲保存成功件数には数えない。

## 部分保存用の行snapshot

- 前turnは:rの完走/commitと範囲保存のNative調査というprogress。今回も作業指示/進捗を再読し、保存要求・完了版の照合とSnapshotを確認。Snapshot::select_linesを追加し、原バイト・version・行区切りを保持する不変な部分snapshotを作れるようにした。Bufferそのものを編集せず、全文選択なら共有を保つ。
- 新規3先行テストはAPI未定義でexit101（/tmp/rust-vim-partial-snapshot-before.log）、実装後core全test成功（同-partial-snapshot-core.log）。原バイトの座標補正、元snapshot/version不変、全文、無効範囲、日本語の中間複数行、末尾空行と空ファイルの区別を検証。最終同-partial-snapshot-result.json/checks.logは2026-11-06T09:11:15.765602Z returncode0、fmt、全target/all-feature clippy -D warnings、workspace tests505/ignore0が成功。Rust2ファイルはexecuted、判断/進捗は実装へ照合してinspected。
- 末尾LFなしのファイルに対しNativeをset nofixeolで固定し、1/2/3/1,2/2,3の範囲保存バイトを観測（同-partial-eol-native.json）。最終行を含まない範囲はLFあり、最終行を含む範囲は元のLFなしを保持した。次のengine接続では部分snapshotだけでなくWriteOptions.endoflineも範囲に合わせる必要がある。
- まだExecutor/保存APIから部分snapshotを使っておらず、範囲:wの実操作成功とは数えない。次は構造化した範囲保存、force拒否、dirty維持、metadata更新とEx継続を先行テストへ固定して接続する。ファイルMVP/他M3/M4/M5/最終cloneは未達、goal active/PARTIAL、人の確認待ちは既存4件。今回もprogress。

## 範囲:wの接続（作業中）

- 前turnはd109378で行snapshotを追加したprogress。今回も作業指示/進捗と保存状態機械を再読。FileCommand::WriteRangeを追加し、Executorから解決した行範囲を渡すよう接続した。PendingSave.wholeを保持し、部分保存はmetadataだけを更新してsaved_versionsを変えない。現在ファイルへの部分上書きはforceを要求し、最終行を含まない範囲は末尾LFを立てる。先行2統合テストは実装前exit101、実装後成功（/tmp/rust-vim-write-range-before.log/after.log）。
- 実ファイルと全状態を比較するscripts/differential-ex-write-range.pyを追加（8範囲×別名/強制現在名/通常現在名の24件を予定）。初回case0の0w otherは保存バイト一致だが]だけNative=[1,1]/Rust=[1,2]（同-write-range-failure.json、同-write-range-native.log）。保存範囲の操作mark更新が必要。全24件成功とは数えない。
- 同-write-range-checks-result.json/logは2026-11-06T09:13:45.007103Z returncode101。fmt/clippyは成功したがrv-ex/tests/execution.rsのinvalid_arguments_and_unimplemented_file_forms_do_not_emit_a_save_or_quitに残る1write fileの拒否期待が失敗。これは新機能により実行可能になったケースなので、削除せず同じ入力の保存snapshotと結果を検証する期待へ更新する必要がある。他の未実装形式の拒否を保持する。次は操作markのNative反例を先行テストに固定して補正し、既存テストを新仕様へ更新して全チェックをやり直す。
- runtime/test/scriptは未コミット。保存失敗/版不一致/部分wqとEx継続、Native24件/pty/CI接続も残る。ファイルMVP・M3残件/M4/M5/最終cloneは未達。今回も実装と新しい失敗の切り分けによるprogress、goal active/PARTIAL。


## 範囲保存マークと部分wqの反例

- 再開時に直前のprocess/logを確認。操作マーク修正後のrv-ex全testとNative24件は成功（/tmp/rust-vim-write-marks-after.log、同-write-range-native2.log）。旧1write file拒否テストは同じ入力の保存snapshot/完了状態の検証へ更新し、他の拒否ケースを保持した。
- 保存失敗/保存版不一致/重複応答のpartial wqテストを追加し成功。ptyへ範囲保存を追加すると、Nativeのread % | 2wq outputが保存後E37/E162で終了拒否になった（同-write-range-pty.log）。単に保存成功で終了するという仮説が誤りだった。先行partial_write_quit_to_another_file_requires_force_to_discard_changesはQuitが返るため失敗（同-partial-wq-before.log exit101）。PendingSaveへforceを保持し、部分保存後dirtyならforceなしの終了を拒否してEx残部を破棄するよう補正した。変更後rv-engine/rv-ex全testsは成功（同-partial-wq-after.log、session49603）。ptyの同じケースを失敗/存続期待に訂正し、force版を追加して計21件とした。既存16件は保持。
- 全検証は同-write-range-final-checks.sh、同-write-range-final-result.json/log、session36683、wrapper1456797/child1456924で進行中。開始時ソースではworkspace/fmt/clippy/buildとNative write24/read87が通過したが、途中で上のNative反例に基づいてruntimeとptyを変更したため、このrunを最新ソース全検証として数えない。現在のex-driver/実行ファイルもforce判定修正前のbuildである。次回はこのrunのterminalとprocessを確認してから、**別の結果ファイルへ**最新ソースで全検証をやり直す。静かなログを理由に再起動しない。
- ci.shには範囲保存差分1行を追加、sh -nとdiff --checkを確認。design/decisionsへ保存版とmetadata、操作mark、部分wqの終了判定を反映した。全体完走と最新ptyはまだ未検証、runtime/test/script/docsは未コミット。ファイルMVP/M3残件/M4/M5/最終cloneは未達。今回も反例の再現・補正によるprogress、goal active/PARTIAL、人の確認待ちは既存4件。


## 別名への全文wqの終了保護

- 前turnは部分wqのNative反例を補正したprogress。今回も作業指示/進捗を再読し、旧wrapper1456797/child1456924が生存していることを確認して同session36683を待機。2026-11-06T09:21:07.093655Z returncode1で終了し、古い実行ファイルの部分wqが期待に反してQuitしたことを確認した。静かなログを根拠に再起動していない。
- 新しい同-write-range-verified-result.json/log（session58029、wrapper1471837/child1471914）へ全検証を開始。並行したNative調査で、全文のw otherもdirtyを保持し、wq otherはE162で終了を拒否することを確認（同-write-other-modified-native.jsonの5件、同-wq-other-native.jsonの4件）。partialだけを条件にする前回補正が狭すぎた。既存テストへ全文/forceの2ケースを追加し、同-whole-wq-before.logでQuit不一致exit101を再現。終了判定をforceとis_modifiedで行うよう補正し、同-whole-wq-after.logでrv-engine/rv-ex全test成功。ptyは既存21件を保持して全文wqの通常/forceを追加し23件へ拡張。
- この追加修正もverified runのbuild後なので、そのrunを最新ソース全検証には数えない。開始時のmanifest同-write-range-verified-source.jsonは現在のsaving.rs/testと一致しない。次は同session58029のterminalを確認してから別の結果ファイルで最新ソースのcrate/fmt/clippy/workspace/build/Native/ptyを通す。design/decisionsも部分限定を外して実観測へ合わせた。引き続き未コミット、ファイルMVP/M3残件/M4/M5/最終cloneは未達。goal active/PARTIAL、人の確認待ちの追加はなし。


## 範囲保存の最終検証とコミット

- verified runは2026-11-06T09:23:51.095549Z returncode1で終了し、旧binaryのwq outputがQuitしたことを確認。最新のforce/dirty判定を含めて同-write-range-complete-checks.shを実行し、同-result.json/logは2026-11-06T09:27:12.926139Z returncode0（session17006）。変更crate tests、fmt check、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests510/ignore0、全feature build、ex-driver buildが成功した。
- 同一RustソースでNative write24/read87/edit36の全状態比較、pty Ex23/load/save/undo7/macro8/interrupt5が成功。空ファイル/空行/日本語の3件を既存24件へ追加した範囲保存差分も27/27成功（同-write-range-expanded-native.log、session86193 exit0）。単発調査で空ファイルだけ不一致に見えたのはRust側入力にだけLFを付けた比較コードの不備であり、vim_stateと同じ空ファイルの初期化へ合わせた。全状態/保存バイトの比較は保持している。
- 同-write-range-complete-audit.jsonでterminal0、510/ignore0、全marker、crates配下133 Rust/Cargo.tomlの開始時hashと現在hashの一致、既存CI全行保持を検証した。今回のmanifest対象は同-source.jsonに列挙した133ファイルで、過去の異なる範囲のmanifest件数と混同しない。CIには範囲保存差分1行だけを追加し、sh -nとgit diff --checkも成功。Rust4ファイルとPython2ファイルはexecuted、ci.shは構文/配線/旧コマンド保持/追加コマンド実行で検証、design/decisions/progressは実装と実測へ照合してinspected。
- 範囲snapshot、末尾LF、部分上書きのforce、dirty維持とmetadata更新、操作mark、保存失敗/版不一致/重複応答、全文/部分の別名wqの終了保護を実装した。チェックリストのファイルMVPは追加filename形式/検索アドレス/shell/追記等が残るため変更しない。このローカル単位検証を全scripts/ci.shや最新clone/最新性能の成功とは扱わない。M3残件/M4/M5/最終cloneは未達、goal active/PARTIAL。
- 次のfilename修飾子へ向けたNative13観測を同-filename-modifiers-native.jsonへ保存した。:p/:h/:t/:r/:eと連結を確認し、:e:eはtar.gzのように拡張子を広げるため単純なPath.extensionの反復では一致しない。まだRust実装成功には数えない。次はこの仕様を先行テストへ固定して実装する。人の確認待ちは既存4件のみ。


## ファイル名のh/t/r/e修飾子

- 前turnはeddc11aで範囲保存と終了保護をコミットしたprogress。今回も作業指示/進捗/現在のworktreeを確認し、次のfilename修飾子を進めた。基準Vim 8.2.3995のfilepath.c modify_fnameを読み、10名前×15修飾子の150ケースを実Vimから採取してfixtureへ固定した。先行テストは未対応エラーでexit101（/tmp/rust-vim-filename-before.log）。h反復→t一回→r/e反復の順序、e反復で元の拡張子を広げること、先頭dot/Unicode/末尾slash/区切りなしを実装し、rv-ex tests成功（同-filename-after.log）。
- 初回全検証同-filename-result.json/checks.logは2026-11-06T09:32:27.568539Z returncode1。Rust/fmt/clippy/buildは通ったが、Nativeのw %:e.copy | q!がE500で停止した。空の拡張結果へ.copyを付ければ保存可能という期待が誤りだった。fixtureの空結果を同じ入力の拒否期待へ訂正し、先行テストで実装のOk(.copy)を再現（同-filename-empty-before.log exit101）。空結果ならsuffix結合前に拒否する補正後、rv-ex全tests成功（同-filename-empty-after.log）。既存150入力を削除していない。
- 最終同-filename-final-result.json/checks.logは2026-11-06T09:34:57.061993Z returncode0（session44247）。rv-ex、fmt check、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests512/ignore0、全feature build、pty Ex28件の保存バイト/失敗時の存続/端末復元が成功。前の23端末ケースを保持し、h/t/r/eと順序外t:hを5件追加した。
- scripts/check-filename-modifier-fixtures.pyで150fixtureを実Vimへ再照合して成功。fnamemodifyが捨てる未消費:hはExではliteralなので、その差だけを明示し、ptyの%:t:h.copyでも確認した。CIへこの照合を1行追加し既存行は保持。sh -n/git diff --check成功、同-filename-final-audit.jsonへ512/ignore0/pty28/fixture150、CI旧行保持と対象8ファイルの現在hashを記録した。Rust4ファイル・fixture・Python2はexecuted、ci.shは構文/配線/保持/追加コマンド実行で検証、design/decisions/progressは実装と実測へ照合してinspected。
- 150件は修飾子の保存先パスのfixture検証であり、M3各コマンド5件/合計100件の全状態Exコーパスを完了した意味ではない。:p/:./:~/置換/バッファ番号/環境・glob等の展開、他のM3、M4/M5、最新clone全条件は残る。ファイルMVPチェックは変更せず、goal active/PARTIAL、人の確認待ちも既存4件のみ。次は絶対化/相対化修飾子のファイルシステムに依存する挙動をNativeで固定して接続する。


## :pに向けたI/O側の絶対化

- 前turnはe06c8a5で文字列修飾子をコミットしたprogress。今回も作業指示/進捗/現在worktreeを再確認。Nativeの:p/:./:p:./:p:h/:p:t/:~/:p:~を12名前へ適用した84観測を/tmp/rust-vim-path-modifiers-native.jsonへ採取した。既存親はリンクを物理パスへ解決する一方、missing/../fileは保持し、絶対パスではdot構成要素の有無でも挙動が異なる。単純な文字列正規化や全パスcanonicalizeでは一致しないことを確認した。
- designのhandle同期/I/Oなしを維持するため、実行ファイルのfileioにabsolute_filenameを追加。ホーム展開済みPathと要求時点の絶対cwdを明示的に受け、親だけを条件付きでcanonicalizeし、ディレクトリには末尾slashを付ける。原バイトを保持し、プロセスcwdを変更しない。先行2テストはAPI未定義でexit101（同-path-before.log）、実装後rust-vim全tests成功（同-path-after.log）。
- filename-driverとscripts/differential-filename-paths.pyを追加し、空/./../既存/不存在/リンク/日本語/末尾slash/絶対パスの48件をNativeの:pへバイト単位で照合して全一致。CIの既存example buildへdriverを追加し、差分コマンド1行を追加した。Exの:pを接続していないので、この48件をEx入口の全状態差分やファイルMVP完了として数えない。
- 最終同-path-final-result.json/logは2026-11-06T09:39:24.217455Z returncode0（session57303）。変更crate tests、fmt check、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests514/ignore0、driver build、Native48件が成功。同-path-final-audit.jsonにterminal0/514/ignore0/48件と対象6ファイルhash、既存CIのコマンド保持を記録し、sh -n/git diff --checkも成功。Rust4ファイル/Python1はexecuted、ci.shは構文/配線/保持/追加実行で検証、decisions/progressは実測と実装へ照合してinspected。既存ptyは今回は変更しておらず、この未接続処理の検証として再実行したとは述べない。
- 次はfilename解決のEffect/Event、要求IDに紐付くEx継続と物理Ctrl-Cの取消、I/Oワーカー接続を先行テストから追加し、:p/:./:~の入口まで進める。残るM3/M4/M5/最新clone全条件は未達。goal active/PARTIAL、既存の人の確認待ち4件以外へ作業を移していない。


## ファイル名解決の非同期要求とEx再開

- 前turnはd9ff850でI/O側絶対化をコミットしたprogress。今回も作業指示/進捗を再読し、既存PendingEx・入力待機・Ctrl-C・save/load workerを確認。ResolveFilename/FilenameResolvedとExHandler::resume_filename、Editor::resolve_ex_filenameを追加した。要求IDとfilename種別が一致した応答だけを一度取り出し、元の入力出所と継続文字列を復元してPathBufをハンドラーへ渡す。保存や読込と同じPendingExで入力を待機させ、取消後の遅い応答は無視する。
- 先行3テストはAPI/variant未定義でexit101（/tmp/rust-vim-resolve-before.log）、実装後成功（同-resolve-after.log）。さらに失敗時のMacro残部破棄/Typed再開、Script出所の保持/連続解決の新ID/古い応答を追加し、engine全test成功（同-resolve-engine.log）。解決結果のbarをExに再解釈せず保存PathBufへ渡すことも検証。mainのworkerはsubmit時にcwdを取得し、ワーカーでabsolute_filenameを呼んで同じIDを返す。単体のworkerテストも成功（同-resolve-worker.log）。ex-driverにも同じ応答配送を追加した。
- 同-resolve-result.json/checks.logは2026-11-06T09:45:20.154236Z returncode0（session12545）。fmt、全target/all-feature clippy、workspace tests519/ignore0、全feature build、既存pty Ex28/interrupt5が成功。この開始後にmainへworkerテストだけを追加したため、最新ソースのfmt/clippy/workspaceを別run同-resolve-final-unit-result.json/logで再実行し、2026-11-06T09:45:11.997934Z returncode0、520/ignore0（session71380）。runtime処理は両run間で変更していない。同-resolve-audit.jsonへ両結果と現在のRust5ファイルhashを記録、git diff --check成功。
- engine2ファイル/新規テスト/mainは実行検証。ex-driverはall-target clippyでコンパイル検証し、追加配送分岐はEx構文がまだ要求を発行しないため実入力での実行は未検証とする。design/decisions/progressは実装・実測へ照合した。既存pty28は回帰検証であり、実ユーザーの:pが動作した証拠にはしない。
- 次はrv-exから:pを要求へ変換し、解決結果を含むファイル名の残りの修飾子/複数展開を、パスをExへ埋め戻さずに再開する。:.と:~、他のM3/M4/M5/最新clone全条件も残る。ファイルMVPを完了にせずgoal active/PARTIAL、人の確認待ちは既存4件のみ。


## :pのEx接続、複数展開と同一名保存

- 前turnは1dbb072で非同期要求/応答をコミットしたprogress。今回も作業指示/進捗と現行実装を再読。Executorが:pでResolveFilenameを発行し、解決済みPathBuf配列をPendingExへ保持してresume_filenamesで元コマンドを再開するよう接続した。複数の:pも先の結果を配列から消費し、結果をEx文字列へ埋め戻さない。後続h/t/r/eと保存/読込、成功後のbar継続へ接続。先行4テストは未対応で失敗（/tmp/rust-vim-ex-absolute-before.log）、実装後成功（同-after.log）。
- 全状態比較の初回case4で:r %:pの#だけ不一致（同-native.log）。現在ファイルの:rも#へ現在名を設定することをNativeで再確認し、先行テストで再現後にreadのsame-buffer除外を外した（同-read-before.log）。次のcase8は空ファイルへXを入力後の保存がX対X LFで不一致（同-native2.log）。Nativeはnofixeolでも空ファイルのendofline=1を保つ（/tmp/rust-vim-empty-eol-native.json）。decodeを直接変える最初の修正は既存codec往復契約に反しテスト失敗したため、codecは元へ戻し、同じ新規回帰ケースを実ファイル読込テストへ移して通常/復元のload時だけempty endoflineを立てた。元のcodec全ケースは保持。新規回帰の実装前失敗は同-empty-eol-before.log、最終変更crate成功は同-ex-absolute-crates-final.log。
- 相対名で開いた現在ファイルへのw %:pは、Nativeでは同一ファイル保存としてdirtyを落とし#を変更しない（同-ex-absolute-alias-native.json）。先行テスト同-ex-alias-before.logでexpected metadataがNoneの失敗を再現。解決元/絶対名をBufferIdへ関連付け、元表示名を保持して、保存のassociate/expected/部分範囲forceと再読込対象へ反映した。最初の編集ではalias登録行が入っていないことを同-ex-alias-after.logの同じ失敗から特定し、挿入漏れを補正した。先行ケースは削除せず、6新規Exテストと1読込テストが成功。
- 最新検証同-ex-absolute-final-result.json/logは2026-11-06T09:57:01.648356Z returncode0（session81372）。変更crate tests、fmt check、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests527/ignore0、全feature build、ex-driver build、Native absolute24/write-range27/read87/edit36の全状態/保存バイト比較が成功。pty Ex34（旧28保持+通常p5+相対起動1）、load/save/undo7/macro8/interrupt5も成功し端末を復元した。ex-driverのFilenameResolved配送も今回の:p差分で実行された。
- 同-ex-absolute-audit.jsonでterminal0/527/ignore0/全marker、同-ex-absolute-source.jsonのRust/Cargo manifest現在hash一致、CIの旧行保持を確認し、sh -n/git diff --check成功。Rust9ファイルとPython2はexecuted、ci.shは構文/配線/保持/追加コマンド実行で確認、design/decisions/progressはコード・Native・実測へ照合。CIへ新差分を1行追加し、既存コーパス/field/件数は保持した。この単位を全scripts/ci.sh/最終clone/最新性能成功とは扱わない。
- :pの入口からI/O・再開・実ファイル操作まで接続したが、:.、:~、home/環境/glob/置換/番号等のfilename展開、他のM3/M4/M5、最新clone全条件は残る。ファイルMVPチェックは未完了、goal active/PARTIAL、人の確認待ちは既存4件のみ。次は相対化とホーム相対化に必要な要求時点のcwd/home情報を明示して同じ経路へ接続する。


## :./:~のI/O側相対化

- 前turnは52b451aで:pを実Exへ接続したprogress。今回も作業指示/進捗を再読し、Vimのcwd/home境界と連結順序を調査した。path_modifiersをI/O側に追加し、先頭:p、続く:./:~/Linuxの:8と消費長を処理する。絶対化と相対化で異なる親解決/末尾slashをfull_filenameへ分離した。先行2テストはAPI未定義でexit101（/tmp/rust-vim-relative-before.log）、実装後成功（同-relative-after.log）。
- 名前52種×修飾子10種の520件をNativeとバイト単位で比較するscript/driverを追加。最初は空名の:~だけ末尾slash不一致（同-relative-native.log）。cwd.join(empty)の末尾slashが原因と特定し、先行テストに固定して失敗を再現（同-relative-empty-before.log）。emptyをcwdそのものとして扱うよう補正後、520/520一致（同-relative-native2.log）。原バイト、cwd不変更、home不明、後続:hの未消費も単体で検証した。
- 一時調査では子VimのHOMEを一時homeへ指定したが、恒久的な差分scriptはHOMEを変更せず、リポジトリ内の一時ディレクトリと実際のhomeを使う。外側の名前やhomeと同じ接頭辞の別名も検証し、バイト列や比較件数を減らしていない。最初のNative調査96件は同-relative-native.json。
- 同-relative-final-result.json/logは2026-11-06T10:01:51.996639Z returncode0（session85920）。変更crate tests、fmt check、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests529/ignore0、両driver build、既存絶対化48件と相対化520件が成功。同-relative-audit.jsonにterminal0/529/ignore0/48/520、CI旧コマンド保持と対象6ファイル現在hashを記録し、sh -n/git diff --check成功。Rust4/Python1はexecuted、ci.shは構文/配線/保持/追加実行で確認、decisions/progressは実測と実装へ照合。
- この520件はI/O関数の差分で、Exの:./:~接続成功ではない。次は要求に修飾子とcwd/homeを明示し、返却する表示用パスとバッファ同一性用絶対名を分離して既存継続へ接続する。ファイルMVP/他M3/M4/M5/最新clone全条件は未達、goal active/PARTIAL。人の確認待ちは既存4件のみ。


## 相対化に向けた応答値と絶対名の分離

- 前turnはac51ff3でI/O側相対化をコミットしたprogress。今回も作業指示/進捗/現行非同期処理を確認。FilenameResolvedの成功値をResolvedFilename { value, absolute }へ変更し、valueをExハンドラー/履歴、absoluteをBufferIdへの関連付けに使うよう分離した。既存:pは同じ値から両フィールドを生成する。相対表記が絶対名の関連付けへ入ることを防ぐための接続前提である。
- 新規先行テストは型未定義でexit101（/tmp/rust-vim-resolved-value-before.log）。表示値shownと絶対名/root/sourceが異なる応答で、ハンドラーがshownを受け取り、絶対名での保存にexpected metadataが付くこと、元の%がsourceのままであることを検証した。実装後engine全tests成功（同-resolved-value-after.log）。初回全チェックはmainの既存worker期待値1箇所の型変換漏れでexit101（同-resolved-value-result.json/crates.log）。期待するパスを変えずにResolvedFilenameへの変換を補正した。
- 最終同-resolved-value-final-result.json/logは2026-11-06T10:05:18.469241Z returncode0（session22344）。変更crate tests、fmt check、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests530/ignore0、ex-driver build、実:p全状態比較24件が成功。同-resolved-value-audit.jsonへ結果/530/ignore0/24と対象5ファイル現在hashを保存し、git diff --check成功。Rust5ファイルはテスト/worker/実driverで実行、decisions/progressはコードと実測へ照合した。既存テスト・比較field・コーパス件数は保持。
- :./:~の要求発行とworkerの修飾子適用はまだ未接続で、次にResolveFilenameの要求へ修飾子を渡す拡張と、ホーム相対表記を最終ファイル操作のパスへ展開する処理を接続する。ファイルMVP/他M3/M4/M5/最新clone全条件は未達、goal active/PARTIAL。人の確認待ちは既存4件のみ。


## 修飾子要求のワーカー接続

- 前turnはeed8c8bで応答値と絶対名を分離したprogress。今回も作業指示/進捗を再読し、ModifyFilenameとmodify_ex_filenameを既存要求管理へ追加した。実行ファイルは要求時点のcwd/homeを取得し、ワーカーでpath_modifiersを呼ぶresolve_filename_modifiersへ渡す。ex-driverも同じ配送を追加した。
- 先行I/OテストはAPI未定義でexit101（/tmp/rust-vim-modifier-request-before.log）、実装後成功（同-after.log）。相対値fileと識別用絶対名cwd/fileを分離すること、未消費:sを成功にせず拒否することを検証。実workerへ:p:.を渡して相対値と絶対名を返すテストも追加し成功。
- 同-modifier-request-result.json/checks.logは2026-11-06T10:07:29.671115Z returncode0（session15071）。変更crate tests、fmt check、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests532/ignore0、ex-driver build、既存:p全状態比較24件が成功。同-modifier-request-audit.jsonに結果/532/ignore0/24を記録し、git diff --check成功。engine/実worker/I/O関数は実行検証、ex-driverの新ModifyFilename分岐はコンパイル検証で、Ex構文からの実行はまだ未検証。既存コーパスと比較fieldは保持。
- 次はrv-exのfilename解析からI/O修飾子列を切り出してこの要求を発行し、ホーム相対値を最終ファイルパスへ展開する処理を接続する。:./:~の実Ex対応をまだ完了とはしない。ファイルMVP/他M3/M4/M5/最新clone全条件は未達、goal active/PARTIAL。人の確認待ちは既存4件のみ。


## 相対修飾子のEx接続（検証中）

- 前turnは6ac1f11で修飾子要求のworkerを接続したprogress。今回も作業指示/進捗を再読し、rv-exが先頭:pと続く:./:~/8列を切り出してModifyFilenameへ渡す処理を追加。解決済み履歴から結果を消費し、後続のh/t/r/eを適用する。最終結果に~/が残る場合は追加の:p要求で実パスへ展開する。エスケープした先頭tildeは展開しない。先行2テストは未対応でexit101（/tmp/rust-vim-ex-relative-before.log）、実装後rv-ex全tests成功（同-after.log）。
- scripts/differential-ex-relative.pyで3本文×8操作の24全状態/保存バイト比較を追加した。HOMEを変更せずrepo内一時cwdを使う。初回case0のw %:.で保存バイトが不変（同-native.log）。相対値vim-inputを現在バッファの別名と認識せず、既存ファイル上書きとして拒否していた。先行relative_resultテストでexpected metadataがNoneになる失敗を再現（同-alias-before.log）、確認済みの相対値もBufferIdへ登録するbuffer_aliasesを追加。変更後engine/rv-ex全tests成功（同-alias-after.log）。
- 初回全チェック同-ex-relative-result.json/checks.logは2026-11-06T10:09:55.561300Z returncode1。fmt/clippy/tests/build後、上のNative保存差分で失敗。修正前結果を最新ソース成功に数えない。terminalを確認後、同-ex-relative-final-result.json/logへ最新ソースで全検証を開始した（session85501）。crate/fmt/clippy/workspace/build/relative24/absolute24/pty Ex36の順。まだ完走していない。次回は同sessionと実process/JSONを確認し、静かなログを理由に再起動しない。
- runtime/tests/scriptは未コミット。新差分scriptのCI接続、実Native全24件成功、pty36、文書/commitは全体完走後に行う。ファイルMVP/他M3/M4/M5/最新clone全条件は未達、goal active/PARTIAL、人の確認待ちは既存4件のみ。


## 相対修飾子の全状態一致と完走

- 前turnは相対修飾子接続と別名補正を実装し全検証を開始したprogress。今回も作業指示/進捗と実状態を確認。前run同-ex-relative-final-result.json/logは2026-11-06T10:10:44.122789Z returncode1で既に終了していた。保存バイトは一致したがcase0の%だけNative=vim-input、Rust=絶対名だった。cwd内のNative起動名が初めから短縮されるため、修飾子処理後の期待値を変更するのでなく起動初期化へstartup_filenameを追加した。先行テストはAPI未定義でexit101（/tmp/rust-vim-startup-name-before.log）、実装後filename_paths全6テスト成功（同-after.log）。main/ex-driverのI/O境界で短縮し、外側の名前を保持する。
- 修正後relative全24件が全状態/保存バイト一致（同-ex-relative-native2.log）。最新の同-ex-relative-verified-result.json/logは2026-11-06T10:14:18.534276Z returncode0（session25832）。変更crate tests、fmt check、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests536/ignore0、全feature build、ex-driver build、relative24/absolute24の全状態比較、既存34を保持したpty Ex36の保存内容・失敗時存続・端末復元が成功。待機中の同wrapper1604945/child1605022とpty子プロセスを確認し、途中で再起動していない。
- CIへrelative差分を1行追加し、旧コマンド保持、sh -n/git diff --checkを確認。同-ex-relative-verified-audit.jsonへterminal0/536/ignore0/relative24/absolute24/pty36と対象hashを記録。変更Rustはcrate/worker/driver/実端末で実行検証、Python2は実行検証、ci.shは構文/保持/配線/追加コマンドの実行で検証、design/decisions/progressは実装と実測へ照合した。全CIや最新clone/性能を完了したという意味へ読み替えない。
- :./:~のI/O要求・解決履歴・字句修飾子・ホーム展開・実ファイル操作まで接続した。先頭tildeのescapeを保持し、同一性を確認した相対値も元バッファへ関連付ける。環境/glob/ユーザー名home/置換/番号等のfilename展開、他M3/M4/M5/最新clone全条件は残るためファイルMVPチェックはまだ未完了。goal active/PARTIAL、人の確認待ちは既存4件のみ。次はfilename展開の残件をNativeで固定して進める。


## #番号のファイル名展開

- 前turnは8b601fdで相対修飾子の接続/全検証をコミットしたprogress。今回も作業指示/進捗/既存buffer_numbersを再読し、Nativeの#0/#1/#2/#01/不存在/overflow/修飾子付き8観測を/tmp/rust-vim-number-native.jsonへ保存した。0は代替名、正の番号は登録済み番号、先頭ゼロは許可されることを確認した。
- engineへ読み取り専用buffer_name_by_numberを追加し、rv-exでASCII数字列をchecked u32へ解析して既存修飾子処理へ渡した。未登録/無名/overflowは保存と後続を実行せずエラーにする。先行2テストは未対応エラーでexit101（同-number-before.log）、実装後変更crate tests成功（同-number-after.log）。番号1/先頭ゼロ/修飾子/接尾辞、0と2の代替名、未登録とoverflowを同じ入力で検証した。
- 同-number-result.json/checks.logは2026-11-06T10:16:50.467974Z returncode0（session50582）。変更crate tests、fmt check、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests538/ignore0、ex-driver build、3本文×8操作のNative全状態/保存バイト24件が成功。保存/読込/強制再読込/代替名/エラーを含む。CIへ新差分1行を追加し旧行保持、sh -n/git diff --checkを確認、同-number-audit.jsonへterminal0/538/ignore0/24を記録した。Rust3/Python1は実行検証、ci.shは構文/配線/保持/追加コマンド実行、design/decisions/progressはコード・Native・実測へ照合。既存コーパスや比較fieldを保持した。
- 今回の単位を全CI/最新clone/性能の完了とは扱わない。環境/glob/ユーザー名home/filename置換、他M3/M4/M5/最新clone全条件は未達でファイルMVPチェックは保留。goal active/PARTIAL、人の確認待ちは既存4件のみ。次はI/O境界での環境展開など残るfilename処理を進める。


## 環境変数展開の前処理

- 前turnはc813ed0で番号展開をコミットしたprogress。今回も作業指示/進捗を再読し、Nativeのexpand関数11観測（/tmp/rust-vim-env-native.json）と実Ex保存先9観測（同-env-ex-native.json）を比較した。未定義/空値は後段展開が関わり、単純に環境値を置換するだけでは一致しないと判明。基準Vimのmisc1.c expand_env_escとfilepath.cの後段委譲を確認した。
- I/O側へexpand_environmentを追加。callbackによる名前指定の参照、定義済み非空値の非再帰展開、$NAME/${NAME}、slash重複、escape/未定義/空値/不完全brace保持、原バイトを検証した。先行2テストはAPI未定義でexit101（同-env-before.log）、実装後rust-vim全tests成功（同-env-after.log）。Ex/workerへはまだ接続していない。
- environment-driverと差分scriptを追加し、合成環境変数RV_PATH_TESTの5値×4式の20結果をNativeの実保存先へバイト照合。日本語/空白/brace/接尾辞が一致し、保存本文も確認。子環境へ指定した変数以外を変更せず、参照callbackも当該名だけを許可する。CIへexample buildと差分1行を追加した。
- 同-env-result.json/checks.logは2026-11-06T10:20:03.886962Z returncode0（session16561）。変更crate tests、fmt check、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests540/ignore0、driver build、Native20件が成功。同-env-audit.jsonへterminal0/540/ignore0/20/既存CI保持を記録し、sh -n/git diff --check成功。Rust4/Python1は実行検証、ci.shは構文/配線/保持/追加実行で検証、decisions/progressは実装・実測へ照合。
- 前処理20件はEx環境展開の全状態一致や未定義/空変数の最終結果を証明しない。次は未解決値の後段処理とwildcard境界をNativeで固定し、環境展開を要求・応答へ接続する。ファイルMVP/他M3/M4/M5/最新clone全条件は未達、goal active/PARTIAL、人の確認待ちは既存4件のみ。


## 環境未解決パターンの経路分類

- 前turnはb6f2853で環境展開の前処理をコミットしたprogress。今回も作業指示/進捗を再読し、基準Vim filepath.c has_env_var（3797行以降）と未解決の環境値/先頭~をshellへ渡す箇所を確認。前処理結果をそのまま保存先と誤認しないようprepare_environmentとEnvironmentExpansion::{Internal,Shell}を追加した。
- 先行テストはAPI/型未定義でexit101（/tmp/rust-vim-env-route-before.log）。実装後rust-vim全tests成功（同-after.log）。定義済み、未定義、空値、escape済み$、先頭~、値に含まれる未解決$、通常globの7入力を検証した。lookupを再帰呼び出しせず、後段へ渡すパターンのバイトを保持する。Internalもglob処理の完了を意味しない。
- 同-env-route-result.json/checks.logは2026-11-06T10:22:44.332706Z returncode0（session25848）。変更crate tests、fmt check、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests541/ignore0、既存driver buildとNative保存先20件が成功。同-env-route-audit.jsonへterminal0/541/ignore0/既存Native20を記録し、git diff --check成功。Rust3ファイルはテストで実行、decisions/progressはVimソース・実装・実測へ照合。Native20件は既存前処理の回帰検証であり、新たなshell処理の一致件数ではない。CI/コーパス/fieldは変更していない。
- 次はこのShell経路と通常glob処理に対する実展開を作り、要求/応答とExへ接続する。今回もファイルMVP/他M3/M4/M5/最新clone全条件は未達、goal active/PARTIAL、人の確認待ちは既存4件のみ。


## globの単一パス要素照合

- 前turnは2e64481で環境未解決パターンの経路を分類したprogress。今回も作業指示/進捗を再読し、通常globに必要な要素照合を進めた。Native globの16 pattern観測を/tmp/rust-vim-glob-native.jsonへ保存し、[!a]は否定でないこと、[^a]が否定、[.]hiddenでは隠し名を拾わないこと、?はUnicode文字単位であることを確認した。
- glob_component_matchesをI/O層の別moduleへ追加。先行2テストはAPI未定義でexit101（同-glob-before.log）、実装後成功（同-glob-after.log）。ByteTextの原バイト由来をUnicodeと区別してsymbol化し、動的計画法で照合する。rawFFとliteralÿを混同しない。再帰glob/braceは別段階のため明示エラーにする。
- glob-driverと実ファイルを用いたNative差分を追加。初回は[a\-c]がa-c範囲として扱われ不一致（同-glob-native-check.log）。先行回帰で失敗を再現（同-glob-class-before.log）し、クラス内escape由来を保持する補正後に全19 pattern×14名=266結果一致（同-glob-native-check2.log）。不一致入力やfield/件数を削除していない。
- 同-glob-result.json/checks.logは2026-11-06T10:26:30.089540Z returncode0（session61218）。変更crate tests、fmt check、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests543/ignore0、driver build、Native266結果が成功。CIへdriver buildと差分1行を追加し旧コマンド保持、sh -n/git diff --check成功。同-glob-audit.jsonへterminal0/543/ignore0/266/CI保持を記録。Rust4/Python1は実行検証、ci.shは構文/配線/保持/追加実行、decisions/progressはNativeとコード・実測へ照合した。
- この266件は要素照合であり、globによる実パス列挙やEx全状態一致の件数ではない。次はファイルシステム走査、名前付き文字クラス等の追加構文、再帰/braceと未解決環境のShell処理を進め、要求/応答とExへ接続する。ファイルMVP/他M3/M4/M5/最新clone全条件は未達、goal active/PARTIAL、人の確認待ちは既存4件のみ。


## 通常globの実パス列挙

- 前turnは3a40420で要素照合をコミットしたprogress。今回も作業指示/進捗を再読し、glob_pathsをI/O層へ追加した。明示cwdから複数階層の照合、directory限定の末尾slash、該当なし、原バイト順の結果、./と..の表記を扱う。先行テストはAPI未定義でexit101（/tmp/rust-vim-glob-path-before.log）、実装後成功（同-after.log）。
- 実Native列挙とdriverを比較し、初回は壊れたリンクと比較結果ファイルの混入が不一致（同-glob-path-native.log）。比較結果ファイルはRust実行前に取り除いて入力を揃え、壊れたリンク除外を先行テストへ固定してexit101（同-glob-broken-before.log）にした後に補正。次はdir//*.rsの結果表記がdir/a.rsになって不一致（同-glob-path-native2.log）。重複slashを原バイトで確認する回帰テスト（同-glob-separator-before.log exit101）を追加して補正後、全41パス列挙一致（同-glob-path-native3.log）。不一致ケースを削除していない。
- 同-glob-path-result.json/checks.logは2026-11-06T10:30:31.673273Z returncode0（session71513）。変更crate tests、fmt check、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests546/ignore0、両driver build、既存要素266結果とパス列挙41件が成功。CIへdriver buildと差分1行を追加し旧コマンド保持、sh -n/git diff --check成功。同-glob-path-audit.jsonへterminal0/546/ignore0/266/41/CI保持を記録した。Rust4/Python1は実行検証、ci.shは構文/配線/保持/追加実行、decisions/progressはコード・Native・実測へ照合。
- 41件はI/O関数の列挙結果で、Exのglob操作が全状態一致したという意味ではない。再帰/brace/追加文字クラス、未解決環境のShell処理、単一候補選択とEx接続を続ける。ファイルMVP/他M3/M4/M5/最新clone全条件は未達、goal active/PARTIAL、人の確認待ちは既存4件のみ。


## globの名前付き文字クラス

- 前turnは6612434で通常globのパス列挙をコミットしたprogress。今回も作業指示/進捗を再読し、Nativeの名前付きクラス13観測を/tmp/rust-vim-glob-classes-native.jsonへ採取。alpha/digit等はASCII、lower/upperはUnicode、printは非表示Unicode範囲を除くことを、追加のギリシャ文字/ª/º/不可視文字と基準regexp_bt.c/mbyte.cで確認した。
- 新規先行テストは名前付きクラス不一致でexit101（同-glob-named-before.log）、実装後成功（同-glob-named-after.log）。12クラス、通常集合との混在、否定、隠し名の規則を既存tokenへ接続。名前付き項目の前後で通常範囲の構築を区切り、項目をまたぐ偽のa-z範囲を作らない。未知のクラスは明示エラーにする。
- 既存の全pattern/nameを保持してUnicode/制御文字/12クラスのpositive/negative/mixedを追加し、要素比較は266から1980件へ拡張して全一致（同-glob-named-native.log）。パス列挙も旧41を保持して名前付きクラスの相対/絶対6件を追加し47件とした。
- 同-glob-named-result.json/checks.logは2026-11-06T10:34:10.194139Z returncode0（session21510）。変更crate tests、fmt check、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests547/ignore0、両driver build、Native要素1980/パス47が成功。同-glob-named-audit.jsonへterminal0/547/ignore0/1980/47を記録しgit diff --check成功。Rust2/Python2は実行検証、decisions/progressはNative・コード・実測へ照合。CI配線は変更せず、既存差分コマンドが拡張コーパスを実行する。
- 再帰/brace/シェル経路とEx接続、他M3/M4/M5/最新clone全条件は残るためファイルMVPチェックは未完了。今回の要素/列挙件数をEx全状態一致へ読み替えない。goal active/PARTIAL、人の確認待ちは既存4件のみ。次は再帰globとbrace等の残る列挙構文を進める。


## brace等の特殊globの分岐確認

- 前turnはc87f4beで名前付きクラスをコミットしたprogress。今回も作業指示/進捗を再読し、brace実観測を/tmp/rust-vim-glob-brace-native.jsonへ採取。{a,a}はaを2件返し、{a}や{}は単純に括弧を除去しない。[{]でE220となり、この調査loopの保存結果は9観測までである。基準Vimのshellは/usr/bin/zsh（同-native-shell.txt）。filepath.c has_special_wildcharとgen_expand_wildcards、os_unix.hのSPECIAL_WILDCHARを確認し、braceを独自の通常glob展開として実装すると設定shellによる意味を失うと判明した。
- prepare_filename_patternを追加し、backtick/単引用符/対応する}のある{を環境前処理より先にShellへ原パターンのまま渡す。escape/改行停止を保持し、`=expr`はシェルに流さず明示エラーとする。先行テストはAPI未定義でexit101（同-shell-route-before.log）、実装後rust-vim全tests成功（同-shell-route-after.log）。特殊パターンでlookupを呼ばないこと、未閉鎖brace/escape済みbrace/通常globが環境前処理へ進むことも検証。
- 同-shell-route-result.json/checks.logは2026-11-06T10:37:11.776100Z returncode0（session36408）。変更crate tests、fmt check、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests548/ignore0、既存environment-driver buildとNative前処理20件が成功。同-shell-route-audit.jsonにterminal0/548/ignore0/既存Native20を保存しgit diff --check成功。Rust3はテストで実行、decisions/progressはNative/基準ソース/コード/実測へ照合。20件は既存の回帰検証で、実shell展開の成功件数ではない。CI/コーパス/比較fieldは保持。
- 次は設定shellを明示的に受ける実展開サービスを実装し、brace・未解決環境・通常globの単一候補選択からExへ接続する。再帰glob、他M3/M4/M5/最新clone全条件も残る。ファイルMVPは未完了、goal active/PARTIAL、人の確認待ちは既存4件のみ。


## 設定shellによる実展開サービス

- 前turnは2a0c510でUnix特殊globの分岐をコミットしたprogress。今回も作業指示/進捗を再読し、基準os_unix.c mch_expand_wildcardsのSHELL_SPECIAL、zsh -G/print -N、POSIX vimglob、backtick直接実行、出力分離と存在確認を確認した。shell_expand_pathsを実行ファイル側I/O層へ追加し、shell/cwd/KEEPDOLLAR相当を明示的に受けるようにした。
- 先行2テストはAPI未定義でexit101（/tmp/rust-vim-shell-expand-before.log）、実装後成功（同-after.log）。実Native比較の初回はescape済みbraceをシェルへ渡したため{a,b}でなくa/bとなり不一致（同-native.log）。Vimでは内部パターンに留まるので先行分岐を適用してglob_pathsへ委譲し、12件一致（同-native2.log）。分岐変更で通常*にはshell不要となり、旧missing-shell期待は失敗（同-after2.log）。同じ*入力は内部処理の成功を検証し、shellが必要な{a,b}でmissing-shellエラーを検証するよう更新。既存入力を保持し、特殊pattern中のセミコロンが追加コマンドを作らない実shellテストも追加した。
- 最終同-shell-expand-result.json/checks.logは2026-11-06T10:41:13.176632Z returncode0（session4664）。変更crate tests、fmt check、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests551/ignore0、driver build、現在の基準shellを使ったNative12パス列挙が成功。braceの順序/重複/入れ子/空選択肢、escape、directory slash、backtick出力を照合した。CIへdriver buildと差分1行を追加し、旧コマンド保持、sh -n/git diff --check成功。同-shell-expand-audit.jsonへterminal0/551/ignore0/12/CI保持を記録した。
- Rust4/Python1は実行検証、ci.shは構文/配線/保持/追加実行、decisions/progressは基準ソース/Native/コード/実測へ照合。Native12は現在のzsh設定での差分であり、全shellの互換性証明ではない。POSIX系は単体で経路・エスケープ・エラーを検証し、csh等は明示未対応。既存コーパスとfieldを保持した。
- Ex新規保存先用NOTFOUNDポリシー、取消/timeout、shell設定とExへの接続、再帰glob、他M3/M4/M5/最新clone全条件は残る。ファイルMVPを完了にせずgoal active/PARTIAL、人の確認待ちは既存4件のみ。次は展開結果の単一候補選択と新規パス保持をNativeへ合わせて要求/応答へ接続する。


## 新規保存先を許す候補選択

- 前turnはd717ac6で設定shellの実展開をコミットしたprogress。今回も作業指示/進捗と基準os_unix.cのNOTFOUND/save_patternsを確認し、Native write!の9観測を/tmp/rust-vim-new-path-native.jsonへ保存。該当なしのmissing*は新規名を保持、braceの同名重複もE77、空選択肢を含む{,new}も複数候補と判明した。
- expand_filename_candidatesとsingle_filenameを追加。既存専用APIは同じ処理へfalseで委譲し、allow_missingで不存在/空候補を保持。内部globの該当なしとshellの出力ゼロは元パターンへ戻し、escapeを一段外す。単一非空候補だけを受理し、重複をdedupしない。先行2テストはAPI未定義でexit101（同-new-path-before.log）、実装後成功（同-after.log）。
- 新driver/差分scriptで、Vimの実保存前と同じ存在状態へ戻して選択結果を比較し9/9一致（同-new-path-native-check.log）。shellのNUL終端と空引数を区別し、空候補にcwdのdirectory slashを付けないようにした。既存shell12件は入力/出力fieldを保持して回帰検証した。
- 同-new-path-result.json/checks.logは2026-11-06T10:44:40.298457Z returncode0（session58635）。変更crate tests、fmt check、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests553/ignore0、両driver build、Native shell12/候補選択9件が成功。CIへdriver buildと差分1行を追加し旧行保持、sh -n/git diff --check成功。同-new-path-audit.jsonへterminal0/553/ignore0/12/9/CI保持を記録。Rust4/Python1は実行検証、ci.shは構文/配線/保持/追加実行、decisions/progressはコード・基準ソース・Native・実測へ照合。
- この9件はI/O関数の候補選択であり、RustのEx入口で同じキー列が完了した証拠ではない。次は展開要求/応答へこの処理を接続し、設定shell、取消/timeoutと実Exでの新規保存を確認する。再帰glob、他M3/M4/M5/最新clone全条件は未達。ファイルMVPは保留、goal active/PARTIAL、人の確認待ちは既存4件のみ。


## 環境・glob・shell・単一候補の接続

- 前turnはfbc7a9fで新規候補選択をコミットしたprogress。今回も作業指示/進捗を再読し、resolve_filename_patternで各I/O部品を接続した。先行2テストはAPI未定義でexit101（/tmp/rust-vim-filename-pipeline-before.log）、実装後成功（同-after.log）。当初は特殊globを環境前処理より先に分岐したが、Native比較のp-${RV_FILENAME_TEST}で未展開となり不一致（同-native.log）。ex_docmd.cで初回expand_env_escが先行することを確認してEx用の順序を補正した。
- 変数値からのbacktickについてNative単発調査を同-env-order-native.jsonへ記録し、literalな保存先へ近似するのをやめ明示未対応とした。元の同一テスト入力は維持し、期待を未対応エラー/副作用なしへ訂正した。これは互換性完了ではなく、後続の実装残件である。
- 次のp-$RV_FILENAME_TEST_EMPTYで複数候補エラー（同-native2.log）。診断用出力でシェル終端が空候補として残ると特定した。前の終端除去の編集が実ソースに反映されていなかった。先行回帰でexit101（同-terminator-before.log）を再現後、最後のNUL/改行だけを除き実空引数を保持する補正を行った。診断出力は削除した。修正後14件全一致（同-native3.log）、変更crate全testsも成功（同-after3.log）。
- 同-filename-pipeline-result.json/checks.logは2026-11-06T10:50:24.295157Z returncode0（session3348）。変更crate tests、fmt check、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests556/ignore0、3driver build、既存Native shell12/選択9と新pipeline14件が成功。新scriptは既存9入力を保持して定義/空/未定義の5式を追加し、合成変数だけを子環境へ渡す。CIへdriver buildと差分1行を追加し旧行保持、sh -n/git diff --check成功。同-filename-pipeline-audit.jsonへterminal0/556/ignore0/12/9/14/CI保持を記録。
- Rust6/Python1は実行検証、ci.shは構文/配線/保持/追加実行、decisions/progressは実装・基準ソース・Native・実測へ照合。14件はI/O関数の候補選択で、RustのExから同じ打鍵を実行した件数ではない。次はこの関数を展開要求/応答とExへ接続し、変数値由来の特殊構文、cancel/timeoutと設定shellを進める。再帰glob、他M3/M4/M5/最新clone全条件も未達。ファイルMVPは保留、goal active/PARTIAL、人の確認待ちは既存4件のみ。


## 環境・glob展開のEx接続

- 前turnはbf85950でI/Oパイプラインをコミットしたprogress。今回も作業指示/進捗を再読し、ExpandFilename/expand_ex_filenameを既存PendingExへ接続した。rv-exはescape位置と%/#から挿入した特殊文字のliteral由来を保持して全体パターンを作り、応答を再解析せずファイル操作へ渡す。先行2テストはvariant未定義でexit101（/tmp/rust-vim-ex-pattern-before.log）、実装後engine/rv-ex全tests成功（同-after.log）。展開失敗時のbar残部破棄と成功保存後のq!も検証した。
- main/ex-driverのI/O側でcwdとSHELL（未設定なら/bin/sh）を取得し、resolve_filename_patternを呼ぶ。最初のdriver buildはvar_os関数ポインタのlifetimeで失敗（同-build.log）。その直後の差分は旧binaryによる失敗なので実装のNative差分とは数えない。closureへ補正してbuild成功後、3本文×8操作の全24状態と保存ファイル集合が一致（同-native2.log）。glob新規名、環境値/brace式、brace複数エラー、read/edit、escapeを含む。合成RV_FILENAME_TESTだけを差分環境へ設定しHOME等を変更していない。
- 同-ex-pattern-result.json/checks.logは2026-11-06T10:56:05.901558Z returncode0（session63590）。変更crate tests、fmt check、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests558/ignore0、全feature build、driver build、新Native24/既存relative24、pty Ex39件が成功。旧端末36ケースを保持してglob新規保存・環境新規保存・複数候補失敗を追加し、端末復元も確認。同wrapper1697692/child1697768とpty子1705473の生存を確認して待機し、再起動していない。
- CIへ新全状態差分1行を追加し、旧コマンド保持、sh -n/git diff --check成功。同-ex-pattern-audit.jsonへterminal0/558/ignore0/24+24/pty39/CI保持を記録した。Rust6/Python2はcrate/実driver/実端末で実行検証、ci.shは構文/配線/保持/追加実行、decisions/progressは実測とコードへ照合。全CIや最新clone/性能の成功とは扱わない。
- 環境・通常glob・braceの展開が実Ex入口から保存/読込へ接続した。shellの:set設定、実プロセスの取消/timeout、変数値由来の特殊構文、再帰glob、他M3/M4/M5/最新clone全条件は残る。ファイルMVPは保留、goal active/PARTIAL、人の確認待ちは既存4件のみ。次は展開プロセスの取消/timeoutと設定shellを進める。


## 展開プロセスのtimeoutと取消実行器

- 前turnは45ed722で展開のEx接続をコミットしたprogress。今回も作業指示/進捗を再読し、run_expansion_processをI/O層へ追加した。専用process group、stdout/stderrの並行読込、親状態と両pipeの完了監視を行い、期限/取消でgroupを停止して親を回収する。シェル展開の既存output呼出をこの実行器へ置換し、既定10秒を接続した。
- 先行3テストはAPI未定義でexit101（/tmp/rust-vim-expansion-process-before.log）、実装後成功（同-after.log）。各100KBのstdout/stderrによるpipe詰まりなし、親終了後もpipeを持つ子のtimeout停止（後刻markerが生成されない）、起動前取消を検証。開始markerを確認してから取消flagを立てる実行中取消テストも追加し成功した。物理Ctrl-Cの実プロセスへの接続はまだであり、この4テストをUI取消成功とは扱わない。
- 既存Cargo.lockのrustix 1.1.6をprocess feature付き直接依存に追加し、ローカルソースの安全なPid/kill_process_group APIを確認した。offlineでlockを更新し、以後--lockedで検証。独自unsafeコードは導入していない。依存の目的と版をdesign/decisionsへ記録した。
- 同-expansion-process-result.json/checks.logは2026-11-06T10:59:30.826727Z returncode0（session23208）。変更crate tests、fmt check、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests562/ignore0、3driver build、Native shell12/候補9/pipeline14が成功。同-expansion-process-audit.jsonへterminal0/562/ignore0/12/9/14を記録しgit diff --check成功。Rust4/Cargo設定とlockはbuild/testで検証、design/decisions/progressはコード・API・実測へ照合。CI/既存コーパス/比較fieldは保持した。
- 次はExの取消要求から実workerのtokenへ接続し、設定shell、変数値由来の特殊構文、再帰globを進める。他M3/M4/M5/最新clone全条件も未達で、今回のI/O検証を全CI/最新clone/性能成功とは扱わない。ファイルMVPは保留、goal active/PARTIAL、人の確認待ちは既存4件のみ。


## 取消制御のパイプライン引渡し

- 前turnは1a83b85でprocess groupのtimeout/取消実行器をコミットしたprogress。今回も作業指示/進捗とCtrl-C経路を再読。engineは既に遅い応答を破棄するが、I/Oの取消tokenが固定falseだったため、通知接続に先立ちExpansionControlとcontrolled APIを追加してトークンをパイプライン全体へ渡すようにした。
- 先行テストはAPI/型未定義でexit101（/tmp/rust-vim-expansion-control-before.log）、実装後変更crate全tests成功（同-after.log）。取消済みの要求はlookupすら呼ばず副作用なし。追加の実shellテストでは3秒後のmarker生成を50ms期限で止め、2秒未満でエラーが戻ることを確認し、default10秒へ戻る引渡し漏れを検出するようにした。既存APIは同じ既定値で委譲する。
- 同-expansion-control-result.json/checks.logは2026-11-06T11:02:27.437593Z returncode0（session81132）。変更crate tests、fmt check、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests564/ignore0、3driver build、Native shell12/候補9/pipeline14が成功。同-expansion-control-audit.jsonへterminal0/564/ignore0/12/9/14を記録、git diff --check成功。Rust6はテスト/実プロセス/driverで実行検証、decisions/progressはコードと実測へ照合。CI/コーパス/比較fieldは変更しない。
- 次はengineの取消通知と要求IDからtokenを取り出すworker registryを接続する。物理Ctrl-Cが実プロセスを停止したとはまだ数えない。通常glob走査中の細かな取消、設定shell、追加構文・再帰glob、他M3/M4/M5/最新clone全条件も残る。ファイルMVPは保留、goal active/PARTIAL、人の確認待ちは既存4件のみ。


## 展開ワーカーの要求登録（2026-11-06）

- ExpansionRegistry/ExpansionLeaseをI/O層へ追加。要求ID重複を拒否し、取消後に同IDを再利用しても旧leaseの完了で新登録を消さない。registry終了時は全tokenを取消す。ファイルMVPのチェックは未完了のまま。
- 先行テストはAPI未定義でexit101（/tmp/rust-vim-registry-before.log）、実装後の変更crate testsはexit0（同-after.log）。追加した4テストで重複・通常完了・取消分離・旧世代完了・管理側終了と実shell停止を確認した。shellはstarted markerを確認後にIDで取消し、3秒後の副作用へ到達せず2秒未満で戻る。
- /tmp/rust-vim-registry-result.json/checks.logは2026-11-06T11:06:33.726536Z returncode0（session74980）。変更crate tests、fmt check、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests568/ignore0、3driver build、Native shell12/候補9/pipeline14が成功。CI・コーパス・比較fieldは変更しない。
- 次はengineの取消Effectと実行ループのregistryを接続し、物理Ctrl-Cが実shellを停止するpty検証へ進む。通常globの細かな取消、設定shell、追加構文・再帰glob、他M3/M4/M5/最新clone全条件は残る。goal active/PARTIAL、人の確認待ちは既存4件のみ。


## 物理Ctrl-Cから展開プロセスへの取消（2026-11-06）

- engineの物理Ctrl-Cで、保留中のファイル名要求についてCancelFilenameを一度だけ返すよう接続。実行ループはregistryへ通知し、ExpandFilenameワーカーはleaseから同じ取消token/10秒期限をcontrolled APIへ渡す。遅い応答の破棄・保存/読込中断の既存挙動を維持する。M3ファイルMVPの欄は未完了のまま。
- 先行テストはEffect未定義でexit101（/tmp/rust-vim-cancel-notify-before.log）。変更crate testsはexit0（同-after.log）、実行ファイルのworker接続テストも成功（/tmp/rust-vim-cancel-main.log）。engineテストで同IDの通知/二度目は通知なし/遅い応答の無視を検証。
- scripts/pty-expansion-cancel.pyをCIへ追加。実shellのstarted marker後に物理Ctrl-Cを送り、保留していたq!を取り消し、2秒以内に後続の:wq outputで正しいバイトを保存・正常終了・端末復元する。さらに3秒後のfinished markerがないことを検査し、単に応答を無視する実装を検出する。最初のpty試行はASCII複数文字がANSI描画で分断されるため開始token待ちでexit1。描画記録から原因を確認し、既存ptyと同じ1文字の日本語tokenで待つよう修正して成功（/tmp/rust-vim-cancel-pty.log）。期待バイトや取消/時間条件は弱めていない。
- /tmp/rust-vim-cancel-notify-result.json/checks.logは2026-11-06T11:11:57.091810Z returncode0（session14716）。変更crate tests、fmt check、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests569/ignore0、全feature workspace build、ex-driver build、Native Expatterns24/relative24、既存pty39、新規取消pty1が成功。同-audit.jsonへterminal0/569/ignore0/24/24/39/1を記録。CIは取消pty追加だけで既存コーパス・比較fieldを保つ。git diff --check成功。Rust変更は単体/実worker/pty、Pythonは実ptyで実行検証、文書はコードと実測に照合。
- 次は通常glob走査中の取消と、shell/期限の設定、追加構文・再帰globを進める。その他のM3、M4/M5、最新clone全条件も残る。今回の検証は全CIや最新の性能計測とは扱わない。goal active/PARTIAL、人の確認待ちは既存4件のみ。


## 通常globの取消と要求全体の期限（2026-11-06）

- glob_paths_controlledを追加し、各要素/親/エントリと照合途中のcheckpointで取消/期限を確認する。中断時は部分候補を返さない。環境前処理・glob・shell・出力解釈・絶対名解決には残り時間を渡し、段階ごとに期限をリセットしない。ファイルシステム呼出しやlookup自体の強制中断は行わず、戻った時点で検査する。
- 先行テスト2件は期限ゼロと遅いlookupでもOkになる反例でexit101（/tmp/rust-vim-glob-control-before.log）。実装後の変更crate tests成功（同-after.log）。追加の確定的なcheckpoint注入2件で列挙/長い名前の照合中のエラー伝播を確認し、公開APIの2件と合わせ4テストを追加した。通常の候補・順序・raw bytesの意味は保つ。
- /tmp/rust-vim-glob-control-result.json/checks.logは2026-11-06T11:15:37.081816Z returncode0（session82207）。変更crate tests、fmt check、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests573/ignore0、5driver build、Native component1980/paths47/shell12/候補9/pipeline14、全feature実行ファイルbuild、取消pty1が成功。同-audit.jsonへterminal0と全件数を保存。Rust6ファイルは単体/driver/実ptyで実行検証、文書はコードと実測へ照合。git diff --check成功。CI/コーパス/比較fieldは変更しない。
- 次は環境値から現れる特殊展開のNative確認と接続、設定shell/期限、再帰globへ進む。ファイルMVP全体・他M3・M4/M5・最新clone全条件は未達。goal active/PARTIAL、人の確認待ちは既存4件のみ。


## 環境値由来の特殊展開を接続（2026-11-06）

- Native Vim 8.2のwrite実測と固定ソースを確認（/tmp/rust-vim-probe-env-special.py、同-env-special-probe.log）。環境値{new}、引用符付き名、出力のない`true`が通常の展開結果として保存先になる反例を得た。Exの環境代入は値内の空白/タブをescapeし、その後の特殊構文を通常のglob/shell経路で処理するよう接続。一律未対応エラーを除去し、公開expand_environmentの出力契約は維持。
- 先行単体テストはexit101（/tmp/rust-vim-env-special-before.log）、Native pipeline追加ケースも{new}に対しNoneが返る反例でexit1（同-native-before.log）。実装後変更crate testsと同じNative pipelineは成功（同-after.log/native-after.log）。既存の`touch injected`が副作用を起こさないassertは保持し、Vimのescape順序を表すテスト名へ変更。新単体テスト1件で5値、pipelineへ10件、Exへ12件を追加。既存ケース・比較field・期待値を削除/縮小しない。
- /tmp/rust-vim-env-special-result.json/checks.logは2026-11-06T11:21:51.315093Z returncode0（session33020）。変更crate tests、fmt check、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests574/ignore0、全feature workspace build、4driver build、Native shell12/候補9/pipeline24、Expatterns36/relative24、既存pty39/取消pty1が成功。同-audit.jsonへterminal0と件数を保存。Rust2ファイルとPython2ファイルを単体/Native/実Exで実行検証、文書3ファイルを実測と照合。git diff --check成功、sweepは7変更/7根拠、追加marker0。
- 次は再帰glob、設定shell/期限、複雑な入れ子の変数とバッククォートなどの残るfilename構文へ進む。ファイルMVP全体・他M3・M4/M5・最新clone全条件は未達。今回を全CI成功や最新性能検証とは扱わない。goal active/PARTIAL、人の確認待ちは既存4件のみ。


## 再帰globの列挙とEx接続（2026-11-06）

- Native Vim 8.2と固定ソースfilepath.c:unix_expandpathで、独立した**の0階層、要素内の**、重複、隠し名、区切り、リンクと深さを調査（/tmp/rust-vim-probe-recursive.py、同-recursive-native-probe.log）。先行単体テストは再帰glob未対応エラーでexit101（/tmp/rust-vim-recursive-before.log）。
- 明示したstackで通常/再帰の各経路を走査し、取消/期限を各状態と既存checkpointで確認する。Native同様100回の再帰呼出しとし、循環リンクはOSのELOOPでも枝を止める。候補のdedupを外し、複数経路で生じた同一名を保持する。単一ファイルの候補数判定もその重複を含む。公開の要素照合APIは引き続き再帰を別段階として扱う。
- 変更crate tests成功（/tmp/rust-vim-recursive-after.log）。新しい単体3件で0階層と重複、raw bytesと隠し名、104階層中100/101/102境界を確認。Native差分は絶対/相対・循環・深さを含む64件が成功（同-native-depth.log）。CIへ新スクリプトを追加し、既存の通常glob47/要素1980を維持する。
- Ex差分へ深いファイルの:r/:e!/:w!を各3初期値で9件追加し、36→45件に拡張。保存内容の比較を子ディレクトリまで広げ、NativeとRustの間でそこも同じ初期値へ戻す。既存比較field/ケースは保つ。ptyへ深いファイルのread/edit後の保存2件を追加し、39→41件に拡張。
- /tmp/rust-vim-recursive-result.json/checks.logは2026-11-06T11:30:50.708341Z returncode0（session38734）。変更crate tests、fmt check、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests577/ignore0、全feature workspace build、6driver build、Native component1980/paths47/recursive64/shell12/候補9/pipeline24、Ex45、既存含むpty41/取消pty1が成功。同-audit.jsonへterminal0と件数を保存。Rust2ファイルとPython3ファイルを単体/Native/実Ex/pty、ci.shを該当追加コマンドの実行で検証。文書3ファイルをコードと実測に照合、sweepは9変更/9根拠・追加marker0、git diff --check成功。
- 次はshell/期限の設定と、複雑な入れ子の変数・バッククォートなど残るfilename構文へ進む。ファイルMVP全体・他M3・M4/M5・最新clone全条件は未達。全CIや最新性能検証を実行済みとは扱わない。goal active/PARTIAL、人の確認待ちは既存4件のみ。


## shell設定を要求へ接続（2026-11-06）

- OptionDef/OptionScope/OptionValueの定義表とEditor内の現在値/既定値を追加。最初のglobal文字列shell/shで代入・:代入・+=/^=/-=・照会・&を実装。起動時SHELLをI/O側から注入し、OsStringのraw bytesとruntimeのリセット先を保持する。ExpandFilenameは発行時のshell PathBufを持ち、後の設定や環境の再参照に依存しない。setの後続はループで実行する。M3のset全体の欄は未完了のまま。
- 先行テストは未定義API/Effect fieldでexit101（/tmp/rust-vim-shell-options-before.log）、実装後の変更crate testsは成功（同-after.log）。追加したrv-ex単体8件で演算/既定値/部分失敗/照会/型拒否/10,000連続set/発行済み要求の隔離/raw bytes/省略通知の一度消費・stale・取消後を検査し、I/O側2件でfallbackと無言の失敗/期限を区別する。
- Native比較の初期試行ではstdin実行時のコマンドechoと照会末尾LFが混ざったため、実出力を確認し、-Sスクリプト実行とLFの表示枠の除去へ修正。先頭の2空白・値・失敗状態の比較を保ち15件が一致した。最初の総合検証はclippyのsliced_string_as_bytes等5件でexit101（同-result.json/checks.log）。抑制せず修正した。
- 続く実Exではshell=/bin/falseの通常展開をNativeが元名へfallbackして保存する反例が出てexit1（同-final-result.json/checks.log）。os_unix.cのSTYLE_BT/notfound分岐を確認し、SpawnとOtherの型付き失敗を分け、通常の起動失敗/非ゼロ終了だけ新規名へ戻すよう修正。既存単独APIのバッククォートErrは保持する。
- さらに新規ptyケースの「失敗時はq!を止める」という仮説がNative実行で否定されexit1（同-recheck-result.json/checks.log）。Nativeはバッククォート失敗で保存せず、無言で後続Exを実行した。判明した期待値へ新規ケースを修正し、I/OのEx専用APIのOk(None)をFilenameExpansionSkippedへ写像、engineがIDを確認して現在の操作を省略し残りを再開するよう接続した。取消・期限切れはErrのまま。既存コーパス・field・assertを削除せず、Ex45→57/pty41→45へ増やした。
- /tmp/rust-vim-shell-options-complete-result.json/checks.logは2026-11-06T11:47:35.783903Z returncode0（session53363）。変更crate tests、fmt check、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests587/ignore0、全feature workspace build、2driver build、Native shell設定15/Ex57、既存含むpty45/取消pty1が成功。同-io-complete-result.json/checks.logも2026-11-06T11:44:39.740287Z returncode0（session91445）で最新I/O3driver buildとNative shell12/候補9/pipeline24が成功。同-audit.jsonへ両terminal0と件数を保存。
- Rust16ファイルは変更crate/全workspaceテスト・Native driver・実ptyで実行検証、Python3ファイルとci.shの追加コマンドも実行検証。文書3ファイルをコードと実測へ照合、sweepは23変更/23根拠・追加marker0、git diff --check成功。CI全体を通したとは扱わない。
- 次はshellcmdflag等と環境値を含むset代入、他のオプション型/定義、filename残構文へ進む。set全体・ファイルMVP全体・他M3・M4/M5・最新clone全条件は未達。goal active/PARTIAL、人の確認待ちは既存4件のみ。


## shellcmdflagを実行argvへ接続（2026-11-06）

- Native Vim 8.2.3995のos_unix.c:unix_build_argvを確認し、shellcmdflag/shcf（global文字列、既定値-c）を定義表へ登録。ExpandFilenameへ要求時のOsStringを保持し、ExpansionShell経由でI/Oへ渡す。既存のPathだけを受け取るAPIは従来の-cを保つ。flagを空白/タブで分割し、引用符の文字を保持、先頭空白は空の第1引数、空文字は引数なしとする。
- 先行単体テストはEffect field未定義でexit101（/tmp/rust-vim-shell-flags-before.log）、実装後の変更crate tests成功（同-after.log）。I/Oテストで6種のargvを記録し、間隔・空・タブ・引用符・raw bytesを検査（同-argv.log）。新Nativeスクリプトの最初の実行はPython内の引用符でSyntaxError（同-native.log）となり修正。
- 修正後のNative比較はTypedの引用したTABがRustで捨てられ-c-eとなる反例でexit1（同-native-fixed.log）。入力経路が制御文字を一律に捨てることを確認し、先行単体を追加してexit101（同-tab-before.log）。backslashで引用したTABをcommand lineへ渡すよう修正し、同じ単体/Native8件が成功（同-tab-after.log/native-final.log）。比較ケースやfieldを縮小しない。
- 設定の値/照会/部分失敗の比較を15→23件、flagのargv・全状態・保存内容の新Native比較を8件、既存Exを57→66件へ拡張。-eの有無でfalse後のprintf実行と保存結果が変わるpty2件も追加し45→47件へ拡張。新単体は計3件で設定snapshot、Typed TAB、argvの6パターンを検査。CIへflag比較を追加。
- OptionDefはEditorの型検査・既定値とrv-exのset実行が共有するためrv-engineが所有し、rv-exが公開表を参照する。依存方向を保つこの理由をdecisionsへ記録し、チェックリストの所有名だけを修正。scope・構文・対象機能は減らさず、全体チェックは未完了のまま。
- /tmp/rust-vim-shell-flags-result.json/checks.logは2026-11-06T11:57:36.661047Z returncode0（session73083）。変更crate tests、fmt check、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests590/ignore0、全feature workspace build、5driver build、Native設定23/flag8/shell12/候補9/pipeline24/Ex66、既存含むpty47/取消pty1が成功。同-audit.jsonへterminal0と件数を保存。Rust12ファイルは単体/Native/実Ex/pty、Python4ファイルとci.shの追加コマンドは実行、文書4ファイルはコードと実測へ照合。sweepは21変更/21根拠・追加marker0、git diff --check成功。全CIや最新性能を検証済みとは扱わない。
- 次はshellquote/shellxquote、shell自体の追加argv、set値の環境展開などへ進む。他のオプション型・定義、set/ファイルMVP全体・他M3・M4/M5・最新clone全条件は未達。goal active/PARTIAL、人の確認待ちは既存4件のみ。


## shellxquote/shellxescapeと出力リダイレクト（2026-11-06）

- Native固定ソースmisc2.c:call_shell、strings.c:vim_strsave_escaped_ext、ex_cmds.cとoptiondefs.hを確認。shellquote/shq、shellxquote/sxq、shellxescape/sxeを空のglobal文字列として登録し、filename要求にはsxq/sxeを複製する。shqはfilename展開に適用しない。外部!:等の実行側は未完了のまま。
- 先行テストはEffect field未定義でexit101（/tmp/rust-vim-shell-quotes-before.log）、実装後変更crate tests成功（同-after.log）。括弧の閉じ側、sxeが有効な場合、有効UTF-8とraw bytesの扱いを単体で照合する。新規単体は計4件でsnapshot、wrapの6組、成功時の一時出力読み取りと削除、開始marker後の取消と一時ディレクトリ削除を確認した。
- 引用がリダイレクトへ及ぼす意味を保つため、sxq非空の時だけ所有する一時ディレクトリの出力名0へredirectを挿入してから引用する。既存のgroup取消/期限監視を使い、成功/失敗/取消の全経路でRAII削除する。引用なしの既存pipe契約は維持する。
- Native設定の比較は23→41件、起動引数の8件は保ったまま引用とBT/埋込みBTを加えて32件へ拡張（初期20件も成功、同-options-native.log/native.log）。argv prefix/件数に加えて引用の先頭・末尾も確認し、全状態と保存内容の比較fieldを保つ。Ex66→78、pty47→50件へ追加。shellquoteがfilenameへ影響しないことも実Ex/ptyで確認した。
- /tmp/rust-vim-shell-quotes-result.json/checks.logは2026-11-06T12:10:18.763474Z returncode0（session71707）。変更crate tests、fmt check、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests594/ignore0、全feature workspace build、5driver build、Native設定41/argv引用32/shell12/候補9/pipeline24/Ex78、既存含むpty50/取消pty1が成功。同-audit.jsonへterminal0と件数を保存。Rust8ファイルとPython4ファイルを単体/Native/実Ex/ptyで実行検証し、文書3ファイルをコードと実測へ照合。sweepは15変更/15根拠・追加marker0、git diff --check成功。全CIや最新性能は未検証のまま。
- 次はshell値の追加argv解析（Native misc2.c:mch_parse_cmd）、set値の環境展開、filenameの残る構文へ進む。他のオプション型・定義、set/ファイルMVP全体・他M3・M4/M5・最新clone全条件は未達。goal active/PARTIAL、人の確認待ちは既存4件のみ。


## shell値のUnix argv解析とset入力の境界（2026-11-06）

- Native misc2.c:mch_parse_cmd、charset.c:rem_backslashと呼出し元を確認し、shell値を実行ファイル/追加引数へ分解する。二重引用符・backslash・空引数・未閉じ引用・単一引用符・改行・raw bytesの規則を保持し、shellcmdflag/scriptと連結後にCommandへ渡す。先行I/O単体はquoted pathを実行できずexit101（/tmp/rust-vim-shell-argv-before.log）、実装後変更crate tests成功（同-after.log）。
- Native argv比較の32→42件で、argvと保存内容が同じでもTypedの先頭Tabが:レジスタにだけ残る反例を得た（同-native.log）。P_EXPANDと補完対象の違いを固定ソースで確認し、OptionDefに属性、ExHandlerに純粋なTab分類を追加。rv-exのset字句分割を共有する。先行単体はexit101（同-tab-before.log）、同じ単体と全Native42件が成功（同-tab-after.log/native-final.log）。既存fieldは減らさない。
- 最初の総合検証は空shellでもflagsから起動してしまう反例でexit1（同-result.json/checks.log）。call_shellが空を先に拒否することを確認して修正。続く検証は空白だけの通常代入がNativeでは空になる反例でexit1（同-final-result.json/checks.log）。Nativeのoption_expand/expand_env_escによるskipwhiteと、追加/前置/除去には適用しない条件を確認した。先行の設定値比較と単体もexit1/101（同-space-before.log/space-unit-before.log）、修正後はNative44件と単体成功（同-space-native-after.log/space-after.log）。
- Typed用のTab分類をMacroへ適用しないことも新単体で反例を確認（同-macro-before.log）。Nativeのnormal! @aで/bin/sh<TAB>-eを保持することを実測（同-macro-native.py/log）。Macro/MappedはTabを文字として渡すよう修正し、Typedの既存期待も含め単体14件成功（同-macro-after.log）。修正前の全体検証0（同-complete-result.json、599件）は最終根拠へ流用せず、修正後に全体を再実行した。
- 新規Rustテストは計6件。argv解析10組、引用した実行ファイル/追加引数の実起動、空shellでflags側の実行ファイルが起動しないこと、TypedのTab、通常代入と前置の空白、MacroのTabを検査。Native設定41→44、argv/引用32→42、Ex78→96、pty50→53へ増やし、既存ケース・fieldを保つ。
- /tmp/rust-vim-shell-argv-verified-result.json/checks.logは2026-11-06T12:39:13.409843Z returncode0（session16890）。変更crate tests、fmt check、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests600/ignore0、全feature workspace build、5driver build、Native設定44/argv42/shell12/候補9/pipeline24/Ex96、既存含むpty53/取消pty1が成功。同-audit.jsonへterminal0と件数を保存。最後に説明commentだけを追加しfmt checkとdiff checkも成功。Rust8/Python4は単体/Native/実Ex/ptyで実行検証、文書3はコードと実測へ照合。sweepは15変更/15根拠、DEFERRED marker1/open1。全CI/最新性能は未検証。
- 追加probe /tmp/rust-vim-empty-shell-boundary-probe.jsonで、Nativeは空shellの通常展開ではE91を出しながら元の引用名へ保存し、バッククォートでは保存しないことを確認。現在の一律Errでは通常展開の警告付き保存が未対応である。意図的な差異や人の確認待ちにはせず、shell.rsにDEFERRED markerを付け、次の最優先修正とする。
- 次はこの警告付き保存と後続Exの中断を接続する。その後set値の環境展開・MAXPATHL等の前処理・ファイル名補完/制御文字、filename残構文へ進む。set/ファイルMVP全体・他M3・M4/M5・最新clone全条件は未達。goal active/PARTIAL、人の確認待ちは既存4件のみ。


## 空shellの警告付きファイル操作と確認入力（2026-11-06）

- 前回ab2c7c8で保留した通常展開の警告付き保存を実装。Ex用I/OのResolved/Skipped/WarnedとFilenameExpansionWarnedで元名/診断/要求IDを同時に渡す。legacy APIは警告をErrに保ち、実行ファイルとex-driverは診断付きAPIを使う。バッククォートの空shell、取消、期限は失敗のままであり、メッセージの文字列から成否を推測しない。
- Nativeの境界probe（/tmp/rust-vim-warning-boundary-probe.py/json、warning-macro-probe.json）と固定ソースを確認。write/readは現在の操作を完了して後続Exを止め、editは後続Exを許す。どちらもマクロ等の生成末尾を破棄し、Typedを残す。後段の失敗は警告より優先し、IDが古い/二重/取消後の通知は無視する。先行テストはEvent未定義でexit101（/tmp/rust-vim-filename-warning-before.log）、実装後変更crate tests成功（同-after.log）。初回総合検証はclippyのcollapsible_ifでexit101（同-result.json/checks.log）となり、抑制せず修正。
- Native全状態比較で:レジスタだけが不一致となった（同-final-result.json/checks.log）。do_cmdlineのnext_cmdlineと履歴更新を確認し、後続を捨てた場合は以前の履歴を維持する。先行する保存が同じ行にある場合も以前の値をPendingEx間で引き継ぐ。各反例の先行テストはexit101（同-history-before.log/history-chain-before.log）、修正後成功（同-history-after.log/history-chain-after.log）。
- -esのwq実測だけでは対話時のwait_returnが見えず、ptyで保存後もEnter待ちとなる反例を得た（同-verified-result.json/checks.log、session40531/exit1）。main.c:getoutとmessage.c:wait_returnを確認し、保存完了後のQuitを確認入力まで保留する。先行テストもexit101（同-ack-before.log）、修正後は単体とNative/Rustの保存前後のpty検証が成功（同-ack-after.log/ack-pty.log）。生成末尾のEnterが勝手に終了確認にならないことも検査した。
- 通常警告のEnterはカーソルを動かさないNative境界を追加確認（/tmp/rust-vim-warning-enter-probe.py/json）。最初のprobeはvim_stateがcwdを変えるという誤認があり、明示chdirで再実行し最初の結果は不採用。誤ったcwdにできた2ファイルは内容を照合して除去した。複数行のwriteとedit→writeで先行単体2件がカーソル移動の反例となりexit101（/tmp/rust-vim-warning-continue-before.log）。Continue/Quitの確認状態を設け、後続I/O/filename解決へ警告を引き継いで成功（同-after.log）。診断本文とviewの案内を分け、通常キーの再処理はTypedの順序/記録を保つ。editでエラー状態を解消してから後続quitに達する経路は以前の警告だけでは待たない。
- 新規Rust単体は13件（rv-ex 11、I/O 2）。Native Exコーパス96→126、pty53→57へ拡張し、既存ケース/比較field/保存内容の検査は保つ。今回の最新総合検証より前の611件成功（/tmp/rust-vim-filename-warning-complete-result.json/checks.log）は通常確認待ち修正前であり、最新結果へ流用しない。
- /tmp/rust-vim-warning-continue-result.json/checks.logは2026-11-06T13:44:02.742718Z returncode0（session39109）。変更4crate tests、fmt check、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests613/ignore0、全feature workspace build、5driver build、Native設定44/argv42/shell12/候補9/pipeline24/Ex126、既存含むpty57/取消pty1が成功。同-audit.jsonへterminal0/全件数/検証中runtime hash不変を記録。監査の最初の試行は取消ptyのログ見出しを誤記してassert失敗し、実際の見出しと成功文へ照合して成功した。
- Rust12ファイルは単体/driver/実Ex/pty、Python2ファイルはNative/ptyで実行検証。文書3ファイルはコード/実測へ照合、sweepは17変更/17根拠・追加marker0/open0、依存グラフとgit diff --check成功。今回のDEFERREDは解消したが、ファイルMVPの全体チェックは未完了のまま。全CI/最新clone/最新性能を検証済みとは扱わない。
- 次はset値の環境/ホーム展開・MAXPATHL等の前処理、ファイル名補完/制御文字、filename残構文へ進む。set/ファイルMVP全体・他M3・M4/M5・最新clone全条件は未達。goal active/PARTIAL、人の確認待ちは既存4件のみ。


## setの環境・ホーム展開と非同期継続（2026-11-06）

- 前turnは73bccc9で警告付きファイル操作を完了したprogress。今回も作業指示と最新進捗を再読し、M3のset残件へ進めた。Native固定ソースoption_expand/expand_env_esc/init_homedirと19件のprobe（/tmp/rust-vim-probe-option-env.py、option-env-probe.json）で、一回展開、未定義/空値の元表記保持、空白、重複slash、~user、引用、追記等には展開しない条件と4096バイト境界を確認。
- 先行RustテストはEffect/Event/API未定義でexit101（/tmp/rust-vim-option-env-before.log）。ExpandOption/OptionExpandedを追加し、engine/rv-exにOS環境読み取りを持ち込まずワーカーへ委譲。PendingExにオプション名と同じset内の既出照会を保持し、成功した値を適用してから元入力の残りを再開する。残りの各代入、照会、後続Ex、Typed入力の順を保つ。古いID/取消後の通知は無視し、失敗は旧値を保って生成末尾とEx継続を破棄する。実装後の先行5テスト成功（同-after.log）。
- I/Oの展開はraw bytesを保ち、HOMEのリンクはcwdを変えずcanonicalize、$HOMEは環境の元値を保つ。名前付きホームはLinuxのgetent passwd -- nameを既存の制限付きプロセス実行器から取得し、残り時間と取消tokenを引き継ぐ。shell式として評価しない。getentが利用不能ならI/Oエラーとする決定と代替案はdecisionsへ記録した。起動環境の全複製やrv-exへの同期OSコールバックは採らない。
- 変更crateの初回検証で、既存shell_option_parses_quoted_executable_and_extra_argumentsが展開省略を返してunwrap失敗（同-crates.log）。このテストのI/O経路は変更しておらず、単独再実行は成功（同-existing-shell-recheck.log）、変更crate全体の再検証も成功（同-crates-recheck.log）。原因は断定しない。テストや期待値は変更しない。続くclippyはgetent Commandのneedless_borrowでexit101（同-clippy.log）となり、余分な参照を除去した。
- 新規Rust単体は7件（rv-ex 4、I/O 3）。順序・同じset内の照会の結合・stale/取消・失敗時の生成入力破棄・一回展開・長さ境界・raw bytes・ホームのリンクとcwd保持を検証する。Native設定44→70、Ex126→138、pty57→58へ増やし、既存ケース/比較field/保存内容を維持する。設定driverはExHandlerのResultを観測し、メッセージ文字列から成否を推測しない。
- 既存取消ptyに--optionを追加し、CIへ呼出しを追加。遅いgetent代替プロセスの開始markerを待ってCtrl-Cを送り、2秒以内の後続保存/終了/端末復元と、3秒後の副作用がないことを確認する。/tmp/rust-vim-option-env-cancel-result.json/logは2026-11-06T13:54:10.687683Z returncode0（session35132）。対象binaryのmtimeは13:54:02Zで最新build後の実行であり、古いバイナリの検証ではない。既存filename取消ケースも同じ条件を保つ。
- /tmp/rust-vim-option-env-result.json/checks.logは2026-11-06T13:59:44.036345Z returncode0（session46190）。変更3crate tests、fmt check、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests620/ignore0、全feature workspace build、5driver build、Native設定70/argv42/shell12/候補9/pipeline24/Ex138、既存含むpty58/filename取消pty1が成功。同-audit.jsonはこれとoption取消pty1、Rust12ファイルの最終hash照合を検査して成功した。既存shell起動テストはこの最新の変更crate/全workspace両方でも成功。
- Rust12ファイルは単体/driver/実Ex/pty、Python4ファイルはNative/ptyで実行検証。ci.shの追加コマンドは実行とsh -nで検証し、全CIを通したとは扱わない。文書3ファイルをコード/実測へ照合、sweepは20変更/20根拠・追加marker0/open0、依存グラフとgit diff --check成功。set全体/ファイルMVP全体のチェックは未完了のまま。最新clone/最新性能/最終リリース条件は未検証。
- 次はBool/Intを含むset構文とオプション定義、ファイル名補完/制御文字とfilename残構文を進める。他M3・M4/M5・最新clone全条件も未達。goal active/PARTIAL、人の確認待ちは既存4件のみ。


## グローバルBool/Intオプションのset構文（2026-11-06）

- 前turnは2b5ac01でsetの環境・ホーム展開を実装したprogress。今回も作業指示/進捗を再読し、M3の宣言的定義表と型付きset処理へ進めた。固定Nativeのoption.cのBool/数値分岐・set_num_optionと51件のprobe（/tmp/rust-vim-probe-typed-options.py、typed-options-probe.json）を確認した。
- 先行単体5件は未登録のBool/Int値がなく全て失敗しexit101（/tmp/rust-vim-typed-options-before.log）。定義表へignorecase/ic、smartcase/scs、timeout/to、ttimeout、timeoutlen/tm、ttimeoutlen/ttmを追加し、型による共通構文へ接続して同じ5件が成功（同-after.log）。グローバル値の設定/照会が今回の範囲であり、検索/マッピングの利用やnu/sw等のローカル値は完成と扱わない。
- Boolは有効化/no/inv/!/?/既定値へ戻す操作を共通化。名前/省略名を先に照合し、?では接頭辞付きの非Boolも現在値を表示する。Intの^=は乗算、符号/16進/2進/8進/10進の境界をNativeに合わせる。入力の範囲外は飽和、演算は明示的な64bit折り返しとする。timeoutlenの負値は0へ補正してエラーとなるNative反例をminimum属性とset_option APIへ反映し、成功済み単語は戻さず残りを止める。文字列の既存演算/非同期展開は維持。
- 設定driverは既存の文字列raw bytes形式を保ち、6つのBool/Intの全値を同時に観測できるよう拡張。新Nativeスクリプトは258件で全値のbag、成功/失敗、成功時の照会を比較し成功（同-native.log）。未知名・不正な値・負値・極値・複数単語の部分失敗・環境展開を挟む継続も含む。CIへ追加した。既存Nativeケース/比較fieldは縮小しない。ptyへset ic tm=250後の保存/終了を追加し58→59件へ拡張。
- /tmp/rust-vim-typed-options-result.json/checks.logは2026-11-06T14:11:51.457446Z returncode0（session28609）。変更3crate tests、fmt check、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests625/ignore0、全feature workspace build、5driver build、Native型付き設定258/文字列設定70/argv42/shell12/候補9/pipeline24/Ex138、既存含むpty59/filename取消1/option取消1が成功。同-audit.jsonはterminal0/全件数/Rust4ファイルの最終hash照合を検査して成功した。
- Rust4ファイルは単体/Native driver/実pty、Python2ファイルはNative/ptyで実行検証。ci.shの追加コマンドは実行とsh -nで検証し、全CIを通したとは扱わない。文書3ファイルをコード/実測へ照合、sweepは10変更/10根拠・追加marker0/open0、依存グラフとgit diff --check成功。Bool/Intのグローバル構文は進んだが、nu/sw等を含むset全体のチェックは未完了のまま。
- 次はM3のEx編集（:d/:y）を進める。setのローカル定義/値、ファイル名補完/制御文字とfilename残構文も保持する。他M3・M4/M5・最新clone全条件は未達。最新性能/最終リリース条件は未検証。goal active/PARTIAL、人の確認待ちは既存4件のみ。


## Ex行削除・ヤンクと編集継続（2026-11-06）

- 前turnは71ba4deでグローバルBool/Intのsetを実装したprogress。作業指示/進捗を再読し、:d/:yを既存の行オペレータへ接続した。Nativeのex_docmd.c:ex_operators、reg/count解析と17件のprobe（/tmp/rust-vim-probe-ex-lines.py、ex-lines-probe.json）を確認。最初のprobeは同じ一時ディレクトリを使い、vim_stateの古いready/stateを再読していたため不採用。1ケースごとに新規ディレクトリで再実行し、以後のコーパスも同じ分離を使う。
- 先行5単体は未実装でexit101（/tmp/rust-vim-ex-lines-before.log）。実装時はrv-exのlibraryからdev依存rv-coreのPosを直接使ってcompile error（同-after.log）。既存Windowから得る型付きcursor値を使うよう直し、依存追加なしで5件成功（同-after-fixed.log）。解決済み範囲をengineのexecute_line_operatorへ渡し、Transaction/レジスタ記録/マーク追従/undoは既存operate_line_rangeを使う。deleteのundo開始位置と操作マークはEx用に調整し、yankはcursorを保持する。
- Nativeの追加batch probeでsemicolonによる現在行が後段の範囲/引数エラーでも残ることを確認。エラーでも現在行を返す純粋なresolve_range_with_currentを追加し、既存resolve_range APIは維持する。件数は末尾アドレスから数え直してEOFへ切り詰めるが、加算オーバーフローを検査する。先行境界2テストはexit101（同-boundaries-before.log）、修正後成功（同-boundaries-after.log）。LONG_MAX件のNativeは開始行によって後続観測なしのexit1やE342となる（/tmp/rust-vim-ex-line-count-boundary.json）。最初のbatchは未生成stateの読み取りで失敗したため、次は終了コードとstateの有無を記録して診断した。これら未採取状態は一致件数へ数えず、Rustは編集/レジスタ変更前のエラーとする。1行目から最大件数の成功は別に比較する。
- 新規コーパスは148→162件へ増やして成功。さらに複数文字の行8件のprobeで、semicolon後に短い行のEOL一文字先へcursorが残る3反例を確認（/tmp/rust-vim-ex-line-columns.json/log）。先行単体はexit101（同-columns-before.log）、文字位置へ補正して成功（同-columns-after.log）。この8件もコーパスへ追加し170件とした。既存コーパスと比較fieldは縮小しない。
- クリップボードへ続けてyankしてからExが失敗する場合や、option展開後にyankする場合も、操作順のSetClipboardを回収する。さらに:y + | quit!が[Quit,SetClipboard]を返す反例を先行単体で得てexit101（/tmp/rust-vim-ex-line-clipboard-order-before.log）。通知を後続Effectより前に置いて11単体成功（同-after.log）。同期実行とfilename/option/I/O完了後の継続で同じ順を保つ。
- 最初の総合チェック/tmp/rust-vim-ex-lines-result.json/checks.log（session17370）は2026-11-06T14:30:51.926115Z exit1。635 Rust/ignore0、fmt/clippy/build、Native行170/edit36/read87/部分保存27/型付き設定258/文字列設定70の後、新規ptyの「全行削除後はLF1バイト保存」という仮説がNativeの0バイトで否定された。新規期待値を0バイトへ修正し、双方の保存バイトの完全一致assertは維持する。この結果はclipboard順修正前でもあり、最新結果へ流用しない。旧sessionはterminal1を確認して閉じた。
- 新規Rust単体は11件。範囲、明示/黒穴レジスタ、count、undo位置、連続Ex、部分失敗、semicolon、overflow、非同期継続とclipboard通知順を検証する。Native行170件はASCII/Unicode/空buffer、本文/cursor/全41register/71mark、元ファイルのバイト保持を検証。新規スクリプトをCIへ追加し、ptyに削除/ヤンク後の保存2件を追加して59→61件へ拡張した。
- /tmp/rust-vim-ex-lines-verified-result.json/verified-checks.logは2026-11-06T14:38:08.747967Z returncode0（session35199）。変更2crate tests、fmt check、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests636/ignore0、全feature workspace build、2driver build、Native行170/edit36/read87/部分保存27/型付き設定258/文字列設定70（計648）、既存含むpty61/filename取消1/option取消1が成功。同-audit.jsonはterminal0/全件数/Rust8ファイルの最終hash照合を検査して成功した。
- Rust8ファイルは単体/Native driver/実pty、Python2ファイルはNative/ptyで実行検証。ci.shの追加コマンドは実行とsh -nで検証し、全CIを通したとは扱わない。文書3ファイルをコード/実測へ照合、sweepは14変更/14根拠・追加marker0/open0、依存グラフとgit diff --check成功。編集の共通チェックは:m/:tが残るため未完了のまま。検索アドレスはM3の正規表現へ接続する残件であり、対応済みとは扱わない。
- 次はM3のEx移動/複写（:m/:t）を進める。setのローカル定義/値、ファイル名補完/制御文字とfilename残構文も保持する。他M3・M4/M5・最新clone全条件は未達。最新性能/最終リリース条件は未検証。goal active/PARTIAL、人の確認待ちは既存4件のみ。


## Exの行移動・複写（2026-11-07）

- 前turnは97e4ed9で:d/:yを接続したprogress。作業指示/進捗を再読し、:m/:t/:copyを進めた。Native ex_copymove/do_move/ex_copy/get_flagsと13件の全状態probe（/tmp/rust-vim-probe-transfer.py、transfer-probe.json、transfer-probe-corrected.log）を確認。最初のundo用キー列には余分な末尾Enterがあり、意図したundoのみの根拠には使わず、本体と末尾操作を分けて再実行した。各ケースの一時ディレクトリは分離する。
- 先行coreテストはMarkPolicy::Move未定義でcompile error/exit101（/tmp/rust-vim-transfer-core-before.log）。先行Ex5テストは4失敗/1成功でexit101（同-before.log）。coreへ行配置によるマーク/前位置の追従と、履歴用の挿入・削除2件のLineChangeを追加し、engineのtyped transfer_lines APIへ接続した。実装後のcore1/Ex5テストは成功（同-after.log）。移動元内部は拒否、直前/直後はcursorだけを移して本文/変更済み/undo版を維持し、複写元が挿入位置と重なっても元の範囲を一度だけ複写する。レジスタは変更しない。
- Native batchで「移動先の後ろの余分な文字はエラー」という仮説が否定された。先行の新規テスト2件はexit101（同-flags-before.log）。同じextraのケースを成功時の本文を検査するテストへ保持し、Nativeと同じ読み捨てとp/l/#の単一行表示を実装して成功（同-flags-after.log）。既定Tab幅8・list・control/raw byte・行番号を扱う。既存のコーパス/期待fieldは弱めない。
- raw bytesの新規テストはLoaded.textをByteTextと誤認してcompile error（同-raw.log）。既存のレジスタ/貼付APIでraw bytesを入れる方法へ直し、複写/移動とundoで元バイトを保持する検査が成功（同-raw-fixed.log）。Loadedや公開テキスト型を変更せず、依存追加やunsafeもない。
- 最初のNativeコーパスは186件で全状態/元ファイルバイトが一致（同-native.log）。その後、移動元と移動先の間の全本文を作り直す実装を整理し、対象行だけの挿入・削除を一つのTransactionで扱うようにした。不要なgap全体のコピーを除き、同じマーク規則/履歴を使う。インデント行のundo/redoも追加し、最終コーパスは194件。整理前の186件を最終根拠へ流用しない。
- 新規Rust単体は9件（core1/Ex8）。移動/複写、自己範囲/無変更、マークと前位置、既存undo、レジスタ保持、dest offset、Nativeの末尾読捨て/表示、raw bytesを検証する。単一アドレスのparse_addressは既存のCursor文法を使う。新NativeスクリプトをCIへ追加し、ptyに複写後の保存と、read後に先頭行を移動して保存する2件を追加して61→63件へ拡張した。
- /tmp/rust-vim-transfer-result.json/checks.logは2026-11-06T15:07:11.161959Z（JST 2026-11-07）returncode0（session56706）。変更3crate tests、fmt check、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests645/ignore0、全feature workspace build、ex-driver build、Native移動/複写194/削除・ヤンク170/read87/部分保存27（計478）、既存含むpty63/filename取消1/option取消1が成功。同-audit.jsonはterminal0/全件数/Rust8ファイルの最終hash照合を検査して成功した。
- Rust8ファイルは単体/Native driver/実pty、Python2ファイルはNative/ptyで実行検証。ci.shの追加コマンドは実行とsh -nで検証し、全CIを通したとは扱わない。文書3ファイルをコード/実測へ照合、sweepは14変更/14根拠・追加marker0/open0、依存グラフとgit diff --check成功。d/m/t/yの数値/markアドレスは進んだが、共通の検索アドレスを正規表現へ接続するまでは編集チェックを未完了のまま保持する。
- 次はM3の正規表現ASTとマッチ処理へ進め、Exの検索アドレスへ接続する。setのローカル定義/値、ファイル名補完/制御文字とfilename残構文も保持する。他M3・M4/M5・最新clone全条件は未達。最新性能/最終リリース条件は未検証。goal active/PARTIAL、人の確認待ちは既存4件のみ。


## Vim正規表現のASTとスナップショット検索（2026-11-07）

- 前turnは1e68dc1で:m/:tを実装したprogress。作業指示/進捗を再読し、placeholderのrv-regexへVimパターンのAST、magic4モード、線形/行単位エンジンの選択、キャプチャ/報告境界、上限付き実行を追加した。検索コマンドやExアドレスへの接続はまだ行っていない。regex-cursor 0.1.5/fancy-regex 0.20.0を設計どおり固定し、lockへ4crateを追加、既存の版は変更しない。
- 最初の先行テストは公開API未定義でexit101（/tmp/rust-vim-regex-before.log）。実装後の7件から、クラス、逆順の繰返し上下限、大小文字フラグ、元ソースのバイトエラー位置、Visual、上限/行境界、深い入れ子、UTF-8位置、アンカー、後置構文、実チャンク境界へ検査を広げた。coreにはropey型を出さないchunk_at_byteとraw由来を保持するtext_rangeを追加し、既存snapshotテストへ範囲/文字境界の検査を加えた。
- 初回Native比較の5反例では、上下限の逆順を誤って拒否し、\cと\Cの優先順を誤っていた。固定Nativeのregexp.c/read_limitsに合わせて上下限を交換、\c優先へ修正した。またmatchstrposはsmartcaseを反映しないため、そのoracleはbufferのsearchposへ変更した。初期137件の成功は最後の拡張後の根拠へ流用せず、同じケースを維持して再検証する。組込み/POSIX名はignorecaseでも折り畳まず、集合のリテラル/範囲だけ折り畳むこともNativeの反例と単体で確認。
- 先行位置/制御テストはVisualの文字途中を受け入れてexit101（同-control-before.log）。検索開始と選択両端を検査し、逆順/範囲外/文字途中をエラーにした。固定regexp.cのアンカー文脈も確認し、改行直後の^、改行直前の$、先頭^後のリテラル*を先行テストで失敗させて修正（同-anchors-before.log/controls-after.log）。バックトラック上限5で検索エラーになること、行をまたぐ後方参照を許さないこと、200段の入力をクラッシュせず拒否することも検査した。
- 追加Native比較で量指定子へ直接\@=を付ける構文をRustだけ受け入れる反例を得た（同-native-expanded.log）。括弧でまとめた場合は受け入れ、直接の後置は拒否する先行テストがexit101（同-postfix-before.log）、修正後成功。さらに[a\-z]がbへ一致する反例（同-class-dash-before.log/単体同-unit-before.log）を得て、引用したハイフンの情報を解析時に保つよう修正した。失敗ケース/比較fieldは削除しない。
- Nativeコーパスは162件。一致文字列、バイト開始/終了、全10capture欄、解析エラーを比較し、4種の前後アサーションと表の各対応済み構文には5例以上を含む。VisualはASCII7/Unicode5例で選択両端を実際に設定してbuffer検索する。単語境界のiskeyword変更、未対応構文の全境界、検索UI/Ex接続は未完了なので、正規表現コーパス全体のチェックは閉じない。中間の\%Vは解析エラー、先頭/末尾は位置のアサーションへ変換する。選択外へ延びる一致を許すNativeの規則と、同じ開始位置の別枝を失わない理由をdesign/decisionsへ記録した。
- 初回総合検証はテスト内の不要な.into()をclippyが検出してexit101（同-result.json/checks.log）。警告抑制せず除去した。次のverified結果は661件/Native155件、その後のlast結果は662件/Native160件で成功したが、最終のハイフン修正前なので最新の全体検証の代用にはしない。
- /tmp/rust-vim-regex-complete-result.json/complete-checks.logは2026-11-06T15:56:27.591696Z（JST 2026-11-07）returncode0（session11723）。最終コードで変更2crate tests87、fmt check、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests663/ignore0、全feature workspace build、regex/ex driver build、Native正規表現162件、ci.shのsh -nが成功。新規Rust単体は正規表現18件、既存core1件へ範囲検査を追加。
- 回帰検証/tmp/rust-vim-regex-verified-result.json/verified-checks.logは2026-11-06T15:58:13.040321Z returncode0（session76488）。Native移動/複写194、削除・ヤンク170、保存pty4条件、Ex pty63件の保存バイト/終了/端末復元が成功。開始時の正規表現は155件であり、その値を最新の162件の代用にはしない。後の変更はAST内の引用ハイフンと正規表現テスト/比較の追加で、まだengine/Exから検索処理を呼び出す経路はない。最新の正規表現と全workspaceの根拠はcomplete結果とする。
- Rust7ファイルは単体/driver/実チャンク境界、Python1ファイルはNative比較で実行検証。ci.shの追加コマンドはdriver build/比較/sh -nで検証し、全CIを通したとは扱わない。Cargoの依存グラフでropeyの直接依存はcoreだけと確認し、文書4ファイルをコードと実測へ照合。/tmp/rust-vim-regex-audit.jsonに終了コード/件数/最終ファイルhashとmarker検査を保存する。追加TODO/FIXME/DEFERREDは0、git diff --check成功。
- 次は共通の検索状態とExの前方/後方検索アドレス、空パターン再利用、wrapscanをNativeで確かめて接続する。iskeyword変更と構文の残る境界も検査を継続する。検索/置換/マッピング、setのローカル定義/値、ファイル名補完等の他M3・M4/M5・最新clone全条件は未達。最新性能/最終リリース条件は未検証。goal active/PARTIAL、人の確認待ちは既存4件のみ。


## Exの前方・後方検索アドレスと範囲の継続（2026-11-07）

- 前turnは7a0aad5で正規表現ライブラリを実装したprogress。作業指示/最新進捗を再読し、未完了の検索アドレスをengineの検索状態へ接続した。既存の/レジスタ値を再利用し、方向、wrapscan/ws（global Bool、既定true）、ignorecase/smartcaseを反映する。Native18例のprobeと固定ソースget_address/do_search/searchitを確認し、失敗でも新パターン/方向を保持し、検索だけではcursorを移さない規則を採る。
- 先行Ex単体6件は全て失敗/exit101（/tmp/rust-vim-search-address-before.log）。共通lookup/resolveからengineのsearch_addressを呼び、d/y/m/tの範囲と移動/複写先を接続して成功（同-after.log）。read/write/wqもファイル名展開より先に範囲を確定し、継続には数値の範囲へ置き換えたコマンドを渡す。元の履歴/PathBuf/入力出所は既存の別状態で保持し、semicolonが変えた現在行から同じ検索を再評価しない。
- ファイル用の先行3件はexit101（同-files-before.log）。実装後は読込fixtureのLoaded.meta=Noneが「存在しないファイル」を表すため挿入されず、8成功/1失敗（同-files-after.log）。既存のfinish_readの契約を確認し、実在する読込のfixtureへSome(FileMeta)を設定した。本文/マーク/全履歴の期待は弱めない。0からの前方検索を最初の行から始める先行テストもexit101（同-zero-before.log）、0を通常の1行目扱いしていた順位付けを修正し、変更crate tests成功（同-crates.log）。
- 最初のNative比較はパターンの\{-}をPython.formatが置換欄と解釈しKeyError（同-native.log）。指定したファイル用placeholderだけをreplaceして再実行した。123件目の反例で後方検索の集合外の\?がNativeでは?として保存されることを確認（同-native-fixed.log）。先行単体2件を追加して失敗（同-delimiter-before.log）。区切り走査を追加したがCharIndicesとFilterの型不一致でcompile error（同-delimiter-after.log/driver-delimiter.log）となり、生成されなかったdriverによる比較はSIGINTで止めてexit130（session25312）。この比較は成功根拠へ使わない。型を直して単体成功（同-delimiter-fixed.log）。
- 次のNative反例は集合内の未引用の区切り（同-native-verified.log）。Native7例（/tmp/rust-vim-search-delimiter-probe.json）とskip_range/skip_regexp_exを確認し、集合を考慮しないコマンド名事前走査と、実際のパターン走査を分離した。検索履歴を更新してからコマンドエラーにする。未知コマンドの前にある有効な検索の状態も残す。先行2単体はexit101（同-prepass-before.log）、修正後成功（同-prepass-after.log）。先頭/末尾の区切りを含む集合のケースは削除しない。
- 同じ行の通常の一致の後で別の一致が\zsにより次行へ届く例は、Native2例（同-multiline-probe.json）で前方/後方とも次行のヤンクになることを確認。先行単体はexit101（同-multiline-before.log）。同じ消費行の後続一致を探索し、後方では最後の有効な一致を使って成功（同-multiline-after.log）。単に最初の一致がある行だけを記録する方法は使わない。
- 137件目の保存反例（同-native-complete.log）で、検索直後の最初の隣接offsetをNativeが範囲内へ切り詰めることを確認した。search.cの最初の補正とex_docmd.cの後続offsetは別である。先行単体はexit101（同-offset-before.log）。Addressへsearch_offsetを追加し、offsetの合計は維持、最初の補正を先に適用してから残りを検査する。空白後のoffsetは通常の検査とし、符号なしの後続数値もNativeの加算として解釈する。変更crate tests成功（同-offset-after.log）。
- 正規表現の18件を減らさず、Ex単体15件を追加した。範囲/方向/再利用/失敗/大小文字/折り返し、semicolon、move/copy先、改行と報告境界、引用した区切り、コマンド事前走査、0、offset、ファイル名解決前の検索、再開時の範囲保持と実読込を検査する。Native新コーパス149件は本文/cursor/全43register/71mark/元ファイル/保存先バイトを比較する。既存の全fieldとケースは維持し、CIへ新比較、ptyへ前方/後方検索後の複写保存と失敗中断3件を追加した。
- 初回総合検証はsearch_pattern.rsのcollapsible_ifでexit101（同-result.json/checks.log）。抑制せず結合し、再実行した。最終offset修正後の/tmp/rust-vim-search-address-complete-result.json/complete-checks.logは2026-11-06T16:18:22.255058Z（JST 2026-11-07）returncode0（session69499）。変更2crate tests451、fmt check、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests678/ignore0、全feature workspace build、regex/ex driver build、Native正規表現162件、ci.shのsh -nが成功。
- /tmp/rust-vim-search-address-native-result.json/native-verified-final.logは2026-11-06T16:19:03.249556Z returncode0（session94561）。最終コードのNative検索アドレス149件が全状態/保存バイトで一致した。編集d/m/t/yは既存の数値/mark/undo/レジスタ/操作マークに検索アドレスを加えて検証したため、該当のMVP編集チェックを完了にする。検索UI・置換・global・set全体・ファイル操作全体のチェックには流用しない。
- 回帰検証/tmp/rust-vim-search-address-verified-result.json/verified-checks.logは2026-11-06T16:22:40.134667Z returncode0（session85813）。Native移動/複写194、削除・ヤンク170、read87、部分保存27（計478）と、検索を含むEx pty66件の保存バイト/終了/端末復元が成功。この処理の開始時点は最後のoffset修正前であり、最新コードの全workspace/driver/正規表現の根拠には別のcomplete結果、検索149件にはnative結果を使う。既存ケース/fieldを縮小して通したものではない。
- Rust11ファイルは単体/全workspace/実Ex driver、Python2ファイルはNative149/pty66で実行検証し、ci.shの追加コマンドは実行とsh -nで検証した。文書4ファイルをソース/実測へ照合し、依存グラフでrv-exの通常依存がrv-engineだけ、ropeyの直接依存がcoreだけであることを確認。/tmp/rust-vim-search-address-audit.jsonへ3処理のterminal0、件数、18変更ファイルのhashとmarker検査を保存する。追加TODO/FIXME/DEFERREDは0、git diff --check成功。比較fieldは43register/71markで、以前のEx記録の41というregister件数表記は誤記だったが、今回fieldの追加/削除は行っていない。
- 次は通常モードの同期検索/前方・後方の検索入力とn/Nを実装する。共通の検索値/方向とwrapscan、Exで確認したパターンの引用・境界規則を再利用する。iskeyword変更、置換/global/マッピング、setのローカル定義/値、filename補完等の他M3・M4/M5・最新clone全条件は未達。全CI/最新性能/最終リリース条件は未検証。goal active/PARTIAL、人の確認待ちは既存4件のみ。


## 通常モードの同期検索と検索入力（2026-11-07）

- 前turnは99be720でEx検索アドレスを接続したprogress。作業指示/最新進捗を再読し、通常/Visualの/・?・n・Nを実装。coding-plan/implementの既存方針に従い、既存入力欄と検索値/方向を共有、CommandはCopyのまま検索の元文字列をChangeへ保存する。オペレータ/count/register、変更の一回undo/ドット再生、取消、大小文字、wrapscan、検索履歴/前位置マークを接続した。
- 先行単体8件はcommand_line_prompt未定義でcompile error/exit101（/tmp/rust-vim-normal-search-before.log）。Native8例のprobeでドット変更の新しい仮説を訂正し、ケースを保持したまま実装後成功（同-after.log）。入力中の:レジスタ保持、prompt/Unicode幅、Visual拡張、番号付きレジスタ、カウント途中の失敗を検査する。純粋なパターン区切り走査はExからengineへ移し、検索入力とExの両方が使う。
- 最初のNative比較は123件目の/aa→nをaaaへ実行する例で前位置マークが異なりexit1（同-native-result.json/native.log）。既定cpoptionsのcにより、現在位置の一致を飛ばす時は一致末尾から再開することを固定search.cで確認した。先行単体はexit101（同-overlap-before.log）、修正後成功（同-overlap-after.log）。重複一致のケースを削除しない。
- 文字/行offset、eによるinclusive、連結検索、Exで設定したoffsetの再利用を追加。先行3単体はexit101（同-offset-before.log）。最初の期待値のうち/s+1は初期位置からもoffsetを逆適用するNative7例（同-offset-probe.json）で訂正し、同じケースを後続n/n/Nまで拡張した。変更3crateの最初の検査は、以前は不正だったd?の既存parser期待でexit101（同-crates.log）。d?を削除せず、正確なStartSearchを検査する期待へ改めて成功（同-crates-fixed.log）。
- offset比較の131件目でe+1後のn/Nの前位置が異なりexit1（同-native-offset-result.json/log）。incl/declが空でない行末NULを飛ばすことを確認し、先行単体をexit101（同-line-offset-before.log）から修正後成功（同-line-offset-after.log）へ進めた。Native169件はこの段階で全状態一致（同-native-complete-result.json/log）。入力履歴と検索方向は最初の連結式、保存パターン/offsetは最後の式を保持し、連結の失敗はcursorを確定しない。
- 同期検索が全一致を蓄積していたため、1,000,000文字の先頭近くの/.は30秒でPython TimeoutExpired（session50435、/tmp/rust-vim-search-memory/before-state.jsonは空）となった。全配列を作らない走査へ直し、同じ入力は約0.05秒/最大RSS12,832 KiBでNative全状態と一致。空の旧stateを比較しようとした診断はJSONDecodeError/exit1（session97829）であり、成功根拠へ使わない。独立したNative oracleを取り直して一致を検証した。
- 末尾からの実入力$/.[Enter]も10秒で失敗（/tmp/rust-vim-search-memory/end-before-result.json）。regex-cursorの要求位置への初期化だけでは期限を満たさず、同種の再試行をせず処理別profileへ切り分けた（/tmp/rust-vim-normal-search-profile.log）。10k find27.3msに対し位置30k305.4ms/行取得10k129.6msのため、同じ行の位置変換へ行境界のcacheを追加。最終の1,000,000文字・末尾検索は2.53秒/最大RSS12,548 KiBでNative全状態へ一致（/tmp/rust-vim-search-memory/native-end/result.json）。診断用exampleは/tmpへ保存し、製品ファイルには残さない。いずれもM5のrelease基準の検証には流用しない。
- live Visualと保存済みlinewise領域を扱う先行単体はexit101（同-visual-before.log）。Native4例（同-visual-probe.json）を照合し、検索時のlive領域を優先、linewiseの末端を行内NULへ正規化して成功（同-visual-after.log）。Matcherの要求位置を直接初期チャンクへ渡す変更には、開始位置より前を読むアンカー/単語境界/EOFの回帰を追加し、rv-regex19件が成功（同-seek-after.log）。
- 新規Rust単体は通常検索14、view1（両promptと取消/幅）、Ex1（検索offset共有）、regex1（初期チャンクの前方文脈）の17件。既存parserのd?もケースを残して更新。Nativeコーパス175件は本文/cursor/全43register/71mark/元ファイルのバイトを比較し、二つの1,000,000文字のケースも含む。CIへ新比較を追加し、実pty11件でprompt・前後方向・n/N・count・operator・Visual・取消・連結後の編集/保存/終了と端末復元を検査する。
- /tmp/rust-vim-normal-search-verified-result.json/verified-checks.logは2026-11-06T16:57:28.647739Z（JST 2026-11-07）returncode0（session68393）。変更4crate tests、fmt check、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests695/ignore0、全feature workspace build、regex/ex/diff driver build、Native正規表現162、ci.shのsh -nが成功。同-native-final-result.json/logも2026-11-06T16:57:04.676324+00:00 returncode0（session77228）でNative175件が成功。後続の別項目のAST根の深さ回帰1件を加えた同-ready-result.json/checks.logは2026-11-06T17:12:26.850772Z returncode0（session27930）で、変更4crate tests514/全workspace696/ignore0と同じfmt/clippy/build/正規表現162を検証した。
- 横断回帰/tmp/rust-vim-normal-search-result.json/checks.logは2026-11-06T17:07:55.323837Z returncode0（session75053）。Native Ex検索149/変更反復2943/マクロ895/Visual720（計4707）、検索pty11/マクロpty8/Visual pty6/Ex pty66（計91）が成功。最初のworkspace693件の値を最後の695/696件の代用にはせず、最新の全体チェックはverified/ready結果、通常検索175にはnative-final結果を使う。全CIや最終cloneの検証とは扱わない。
- 別パターンの検索を挟んだ後もドットが元の検索入力を使う例を追加し、最終コーパスは176件。同-native-ready-result.json/logは2026-11-06T17:20:34.736964Z returncode0（session1719）で全状態一致。通常検索の同期実行のチェックを完了とし、hlsearch/incsearchのワーカー、検索スタイル、iskeyword変更、他M3とM4/M5は未完了のまま保持する。
- 通常検索の変更はRust22パス（移動元の削除1を含む）を単体/全workspace/Native/実ptyで検証し、Python2ファイルはNative176/pty11、ci.shの追加行は実行とsh -n、文書4ファイルはコード/実測へ照合した。/tmp/rust-vim-normal-search-audit.jsonへ29パスのhash/削除、終了コード、件数、依存グラフの検査を保存する。追加TODO/FIXME/DEFERREDは0、git diff --check成功。全CI/最新clone/最新release性能は未検証、goal active/PARTIAL、人の確認待ちは既存4件のみ。


## ファジングで見つかったAST根の深さ上限（2026-11-07）

- 通常検索d20931fの検証と並行して、M3のパーサファジングの準備を開始。coding-testを適用し、既存の深さ128/capture9の契約を不変条件にした。cargo-fuzz未導入/nightly未導入を確認後、cargo-fuzz0.13.2とnightly-2026-11-06（rustc1.101.0-nightly、249c1e4e3、2026-11-05）を利用可能にした。ツール導入は許可された~/.cargoと~/.rustupだけに行い、既定のstableを変更しない。
- /tmp/rust-vim-fuzz-predictions.jsonへ実行前に、seed15で根のSequenceの深さ上限が検出される予測を保存した。/tmp/rust-vim-fuzz-regex-before-result.json/logは2026-11-06T17:04:50.164592Z returncode1（内側のlibFuzzerはexit77）でAST深さ上限assertが発火し、予測hit。通常の先行回帰1件もexit101（/tmp/rust-vim-fuzz-ast-before.log）。根のpack後にもdepth<=128を検査し、同じ回帰とrv-regex全20件が成功（同-ast-after.log）。128の境界を受け入れる検査とSequence/Alternativeの超過検査を含む。
- 同じseed15を保持したまま再実行し、/tmp/rust-vim-fuzz-regex-after-result.json/logは2026-11-06T17:05:56.900727Z returncode0（session6553）。これは固定入力の再現で、30分のファジングとは数えない。最新workspace696/ignore0、fmt/clippy/build等は前節のnormal-search-ready結果で検証済み。Rust2ファイルと文書2ファイルを単体/ASan再現/全workspaceと照合し、追加marker0、git diff --check成功。上限、seed、既存テストを弱めない。
- パーサ本体の修正を単独でコミットし、fuzz target・nightly job・実行器は別項目として記録する。2targetの30分走査は別途実行中で、現時点で未達のまま。goal active/PARTIAL、人の確認待ちは既存4件のみ。


## パーサfuzz targetと夜間実行器の準備（2026-11-07）

- AST修正5d75e5eに続く独立の準備項目。fuzz/を別workspaceとし、root lockは変更せずlibfuzzer-sys0.4.13を独立lockへ記録した。正規表現/Ex target2、各16件・計32の追跡seed、README、最低30分を守るscripts/fuzz.py、2jobの夜間workflowを追加。OSのI/Oや検索実行ではなく、UTF-8 APIのパーサと不変条件を検査する。
- ツール未導入を確認した後、許可された領域へcargo-fuzz0.13.2、nightlyと固定名nightly-2026-11-06を導入。両nightlyは同じrustc1.101.0-nightly/249c1e4e3である。/tmp/rust-vim-fuzz-build.logは2targetのASan付きbuild成功（session92878）。fuzz側のfmt checkと、stableのcargo clippy --manifest-path fuzz/Cargo.toml --all-targets --locked -- -D warningsも成功（/tmp/rust-vim-fuzz-clippy.log、session59016）。
- 実行器の1秒設定は事前に拒否してexit2（/tmp/rust-vim-fuzz-minimum-before.log）。成功判定は実行器の経過時間だけでなく、libFuzzerの実行秒数1800以上/正常終了/lock不変を要求する。停止時は所有したprocess groupを回収する。既存のcorpus/seed/artifactは削除/縮小せず保持し、夜間jobも結果とcorpusをアップロードする構成にした。外部CIは実行・送信していない。
- 2026-11-06T17:11:55Z（JST 2026-11-07）から、両targetの30分実行を並行して開始した。regex_parserはsession52514、ex_parserはsession64946。実行器の子cargo PIDはそれぞれ2275443/2275442、実際のfuzzer PIDは2275566/2275567（起動後のpsでlive確認）。状態はtarget/fuzz-results/regex_parser/result.jsonとex_parser/result.json、継続ログは各run.log。ツールの一時的な観測timeoutは終了や再起動の根拠にせず、同じhandleか実プロセスを再確認する。
- regex_parserは2026-11-06T17:41:57.206891Z、ex_parserは同17:41:57.256913Zにpassed/returncode0で終了（session52514/64946のterminal0も確認）。libFuzzer自身の実行時間は各1801秒、実行回数はregex6,158,417/Ex12,307,322、最大RSS799/514 MiB、artifact各0。corpusファイルは1408/1444。sanitizer/deadly signalなし、lock不変、source48ファイル/targetのhashが最終の実体と一致した。起動時HEAD欄は99be720だが、記録したsource hashは通常検索とAST修正を含む作業ツリーのもので、5d75e5eの内容へも照合する。
- ローカル各30分の基準を満たしたため、M3通過条件のパーサファジングを完了にする。夜間workflowは未送信/未実行なのでチェックを開いたまま、許可された外部確認だけをhuman-verificationへ追加して計5件とする。内部の未完了作業を移したものではない。通常検索の後に確認したincsearchの入力途中7例（/tmp/rust-vim-incsearch-probe.json）では、検索レジスタを保持したままプレビューと描画だけが変わる。次はhlsearch/incsearchのワーカーと描画へ進む。
- 実行器は1/0/-1/非数の各設定をexit2で拒否することも実行確認。Rust target2とseed32件はASan実行、manifest/lockはbuild/metadata --locked/clippy、Python実行器は負の設定4件と実際の30分×2、gitignoreは実行時生成物が追跡対象外になることを検証した。READMEを含む文書6ファイルとworkflowはコード/実測に照合し、workflowの外部実行は未確認として残す。/tmp/rust-vim-fuzz-audit.jsonへ45パスのhashと二つの結果、sourceが5d75e5eに一致する検査、統計、seed保持の検査を保存する。
- ローカルファジングの完了はM3全体や最終リリースの完了を意味しない。hlsearch/incsearch、iskeyword変更、置換/global/マッピング、ローカル設定、他M3・M4/M5・最新clone全条件は未達。全CI/最新release性能は未検証。goal active/PARTIAL、人の確認待ちは外部夜間fuzzを加えた5件。


## 全文ハイライト走査の基礎（2026-11-07）

- 作業指示/最新進捗を再読し、9809706までの前回監査の29/45パスと、両fuzz結果のsource48パスをコミットへ照合して一致、作業ツリーcleanを確認した。goal active/PARTIALを確認し、次のhlsearch/incsearchを調査。coding-explore/plan/implementの方針で、まずI/Oのない全文走査を独立の一段階として追加する。ワーカー/要求集約/版照合/オプション/プレビュー/描画はこの変更に含めず、チェックリストの該当2項目は未完了のまま保持する。
- `Regex::highlights` はバイト位置とEOFの `HighlightMap` を返す。ビット集合は本文の約1/8で、一致数に比例するRangeのVecを作らない。Unicodeの文字全体と行末の空一致を塗り、grapheme用のintersectsと範囲外照会を提供する。取消predicateを各findの前後に検査し、取消/エラーでは途中の結果を公開しない。単一findの中断は保証せず、将来のワーカーでの世代/版照合は別に必要である。
- 先行7単体はAPI未定義でexit101（/tmp/rust-vim-highlight-scan-before.log）。最初のシェル記録はzshのreadonly変数statusへの代入でexit1になったため、別名に直してcargoのexit101を取得した。実装後は6成功/1失敗（同-after.log）。上限を試すパターンが線形matcherへ入っていたため、既存の上限テストと同じ後方参照の経路を明示し、バックトラックエラーを検証して7成功（同-fixed.log）。上限値や失敗を返す条件は弱めない。
- Native固定ソースmatch.c:next_search_hlと実画面screenattrを使って比較し、21件目の\nで最終行末の描画が欠けてexit1（同-native.log）。反例を先行単体へ追加してexit101（同-eof-before.log）。描画用Cursorにだけ仮想最終LFを加え、その後の実在しない次行は捨てる。ロープを連結せず、通常findの入力範囲は維持する。同じ反例/既存の全ケースを残して成功（同-eof-after.log/native-final.log）。
- 単体は9件へ拡張し、64bit境界をまたぐ部分一致のcontainsと全開始/終了位置のintersectsを独立に照合。100,000個の一致でも格納量が12,504 byteであること、取消とバックトラックエラーで部分結果が出ないことを検査した。Nativeは保存済みVisual範囲、Unicode、タブ、multiline、EOF、大小文字を含む79件の描画バイト位置が一致（同-native-complete.log）。通常regex-driverに明示的なhighlights入力を加え、既存の一致/capture/error比較は同じ経路/全fieldを保つ。ci.shへ新しい画面比較を追加した。
- /tmp/rust-vim-highlight-scan-result.json/checks.logは2026-11-06T18:00:19.825829Z（JST 2026-11-07）returncode0（session98772）。rv-regex全29件、fmt check、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests705/ignore0、全feature workspace build、regex/ex/diff driver build、Nativeハイライト79/正規表現162/通常検索176、検索pty11と端末復元、ci.shのsh -nが成功。最新cloneの全CI、最新release性能、最終リリース条件の検証とは扱わない。
- Rust5ファイルを単体/全workspace/Native/pty、Python1ファイルをNative実画面79件、ci.shの追加行を実行と構文検査、文書3ファイルをコード/実測に照合する。cargo tree --workspace --all-features --depth 1 --lockedで依存を確認し、製品依存の追加なし、ropeyはcoreだけ、rv-exの通常依存はengineだけ。追加TODO/FIXME/DEFERREDは0、git diff --check成功。監査を/tmp/rust-vim-highlight-scan-audit.jsonへ保存する。
- 次はこの走査結果を要求の集約と取消を持つワーカーへ渡し、版/世代照合、hlsearch/incsearchの入力と描画へ接続する。チェックリストのワーカー/検索スタイルは未完了で、人の確認待ちは5件のまま。M3全体・M4/M5・最新clone全条件は未達、goal active/PARTIAL。


## hlsearchのワーカーと検索一致の描画（2026-11-07）

- 前turnは7cf42fdで全文走査を追加し、状態変更と検証を伴うprogressだった。作業指示/最新進捗/実体のコードを再読し、今回はhlsearchをEffect/Event、所有するワーカー、view、端末まで接続した。coding-implementを適用し、既存のI/O境界に従う。incsearchの入力途中プレビューは別に残し、両方を要求するワーカーのチェックは未完了のまま保持する。
- engineの先行5単体はAPI未定義でexit101（/tmp/rust-vim-search-worker-before.log）。実装後は5成功（同-engine.log）。再読込でsnapshotの版が同じでも本文の共有が異なる例と、直接操作後/次のevent前の古いmapの非公開を追加し、最終7件が成功。要求ID、window/buffer、snapshot版とshares_text、パターン、大小文字設定、必要なVisual範囲で判定する。重複/遅い応答を無視し、エラーは同期コマンドのmessageを変更しない。通常のcursor移動は同じ結果を再利用する。
- `SearchService`は実行ファイルが1つ所有し、スレッド1本、実行中1件と待機中の最新1件へ集約する。新しい要求/取消/終了で世代を変え、走査前後のpredicateへ渡す。Mutex/Condvarの待機要求、AtomicU64の取消、Dropでのjoinを追加した。制御したscanを用いる3単体で1→2→3の2が実行されないこと、実行中の取消、待機の削除、Dropが実行中scanを取り消してjoinすることを検証。単一findの途中の中断は前の契約と同じく未保証である。
- 実ワーカーのintegration2件は先行compileで新Effectのdispatchが不足しexit101（同-runtime-before.log）。dispatchと所有を実装して2成功（同-runtime-after.log）。本文snapshotの所有と実際のcompile失敗通知を検査する。mainの新しいdispatch単体も追加。既存main単体の4呼出しが新しいservice引数を持たずcompile errorになったため、各呼出しへ追加して既存assertをすべて維持した（同-extra.log）。
- viewの先行4単体はStyle::Search未定義でexit101（同-view-before.log）。graphemeの一部、Unicode継続セル、タブ全セル、折返し、行末仮想1セルを塗り、Visualを優先して4成功（同-view-after.log）。本文の変更後はmapを隠し、古い色を残さない。TUIに黒文字/黄色背景と色のresetを追加した。
- vt100の新単体は実行環境のNO_COLORで色が抑制され、Default対Idx11でexit101（同-tui.log）。crosstermのローカル実装とNO_COLORの存在を確認し、色付き端末を検証する単体ではforce_color_output(true)、ptyの子プロセスではNO_COLOR空を明示して成功（同-tui-after.log）。製品側はNO_COLORを尊重する既存挙動を保つ。新ptyは実ワーカー着色/無効化/再有効化/編集後の再走査/不正パターンによる解除/保存/端末復元が成功（同-pty.log）。
- OPTION_DEFSへglobal Boolのhlsearch/hls・既定falseを追加。既存のBool/Int Native比較に32ケースを足して258→290件、比較する全値bagにhlsearchを追加した。古いケース・値・エラー/照会のfieldを減らさずすべて一致（同-options.log）。既存shell-option-driverのtyped出力だけを拡張し、他のshell比較の出力経路は維持する。CIへ実hlsearch ptyを追加した。
- /tmp/rust-vim-search-worker-result.json/checks.logは2026-11-06T18:12:16.015905Z（JST 2026-11-07）returncode0（session77159）。変更4crate tests488、fmt check、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests723/ignore0、全feature workspace build、regex/ex/diff driver build、Nativeハイライト79/正規表現162/通常検索176、hlsearch pty1/検索pty11/Visual pty6（計18）と端末復元、ci.shのsh -nが成功。Nativeの通常検索は全43register/71markと元ファイルbytesを維持する。
- 追加したtyped比較driverを含めた最後の/tmp/rust-vim-search-worker-final-result.json/final-checks.logは2026-11-06T18:13:50.634648Z returncode0（session26662）。fmt/clippy全target全feature、workspace/all-features tests723/ignore0、全feature build、shell-option-driver build、Native typed全290が成功。既存の比較ケースとfieldは維持する。全CI/最新clone/最新release性能の検証とは扱わない。
- 新規Rustテストはengine7/runtime worker3/runtime integration2/main1/view4/TUI1の計18件。Rust15ファイルを変更crate/全workspace/全target clippyとNative/ptyで、Python2ファイルをNative290/実pty、ci.shの追加行を実行と構文検査、文書4ファイルをコードと実測に照合する。cargo tree --workspace --all-features --depth 1 --lockedで依存追加なし/ropeyはcoreだけ/rv-exの通常依存はengineだけを確認。engineとviewへI/Oやthreadを追加していない。監査は/tmp/rust-vim-search-worker-audit.jsonへ保存する。追加TODO/FIXME/DEFERREDは0、git diff --check成功。
- 検索一致のスタイルのチェックを完了にする。hlsearch/incsearch両方のワーカーのチェックはincsearchが残るため開いたまま。次は保存パターンを入力中に変えないプレビュー、count/方向/offset、選択中の一致、取消時のcursor/viewport復元を接続する。人の確認待ちは5件のまま、M3全体・M4/M5・最新clone全条件は未達、goal active/PARTIAL。


## incsearchの入力プレビューと取消/確定（2026-11-07）

- 前turnはc94079cでhlsearchのワーカーから描画までを実装/検証/コミットしておりprogress。作業指示/最新進捗/コードとNative固定ソースを再読し、coding-plan/implementの方針でincsearchを同じワーカーへ接続した。goalはM0〜M5と最終リリース条件のままで、未達項目を人の確認待ちへ移さない。
- 先行テストはcoreのSnapshot→独立Buffer APIとengineのpreview accessorが未定義でexit101（/tmp/rust-vim-incsearch-core-before.log、同-before.log）。本文/raw byteを共有する独立の版0/undo0のBufferを作り、ワーカー内の一時Editorで同期検索の順位付けを再利用する。初回core単体はraw 0x80をU+FFFDの3byteと誤って仮定してrange外で失敗（同-core-after.log）。既存ByteTextの2byte表現を確認し、同じraw保持/共有/編集/undo/元の不変性のassertを保ってrangeを修正し成功（同-core-fixed.log）。
- 入力開始時にcursor/topline/top_screen_row/desired_columnを保存し、入力変更/取消/確定の前に復元する。ワーカーのpreview要求には元位置、方向/count/wrapscan、保存パターン、元のVisual選択を追加する。応答は現在の入力と照合し、選択領域/末尾cursorと全文bitmapを返す。Enterでは元位置から同期検索する。検索値/方向/前位置マークはpreview中に変更しない。先行engine5件は実装後成功（同-after.log）。
- 新Native比較器はtimer中のcursor/@//入力/本文とscreenattrによる全文スタイルを観測し、Rustの実出力styleと比較する。最初は観測後の終了キー列がVisual状態とpty出力に依存して待機が5秒で失敗（同-native.log）。状態保存後に同じtimerからqa!を呼び、親側でもptyをdrainしてexit0を確認する構成へ直した。正常観測103件の最初の比較は空プロンプトでexit1（同-native-fixed.log）。追加の診断を同-initial-differences.jsonへ残した。Rust driverが初期Resizeのhlsearch Effectを未配達にしていたため、初期要求も配達して設定無効時の既存強調を正しく観測するよう修正した。
- 先行境界3単体は失敗（同-boundaries-before.log）。初回の空プロンプトは保存済みhlsearchを保ち、文字の削除で空へ戻った場合は隠す状態を区別した。検索不成立でも有効な新パターンの全文強調は保つ。SEARCH_NOOFでは最後のoffsetを適用せず、e比較と文字offsetの事前補正を残す。empty_pattern/skip_regexp_exと同じ末尾の空選択肢/magic指定による強調抑制を追加し、空一致は正規化した開始位置と生の終端から領域を決める。同じ3件を含むengine8件が成功（同-boundaries-after.log）。失敗と実行エラーはSearchFailureで区別し、診断文字列で判定しない。
- NativeのEscapeが曖昧な待機中にtimerが走ることを避け、比較器のVim側はttimeout/ttimeoutlen=10を明示し、デコード済みKeyを渡すRust側と照合する。古い観測の再比較は診断用途に限定し、同-native-ready.logはVimも再実行して103件成功（session43388）。ケース/fieldは削らず、magic/連結/Visual/\%V/取消等16件を追加して119件にした。
- 追加比較は\Mによる抑制、Visual中の\%Vと取消/確定の実画面でexit1（同-native-expanded.log）。全反例を診断し、修正後の記録済み観測との再比較が不一致0件であることを同-expanded-differences.jsonへ保存した。この再比較は新しいNative実行の代用にしない。Nativeの区切り走査はm/Mでなくv/Vだけで状態を変えるため、それに合わせた。\%Vは元のVisual範囲で検索し、検索後のVisual範囲で全文強調を評価する。Visual中はcursorのNULを許し、描画範囲は報告開始位置までとする。
- 固定drawline.cのnoinvcurを確認し、論理FrameのVisualセルを変えず、ハードウェアcursor直下に反転前のstyleを出すdisplay_styleを追加。cursorだけ動く場合も旧/新セルの出力styleの変化を差分描画へ含める。既存の論理選択assertを保ち、新しいvt100テストで両方の色/反転を検査する。入力中の選択した一致には白文字/赤背景のIncSearchを追加し、他の一致はhlsearchの黄色背景を使う。hlsearch無効でも選択した一致は描く。
- clippyは候補tupleのtype_complexityとnested ifでexit101（同-clippy.log）。型aliasとlet chainへ直した。次の検査では新しいテストhelperのnested ifが残ってexit101（同-clippy-ready.log）。同じ指摘を抑制せず、helperとdriverをlet chainへ揃えて成功（同-clippy-fixed.log）。追加テストはcore1/engine9/view1/TUI2の計13件。engineには古い入力と取消後の遅い応答を捨てる回帰も含める。
- global Boolのincsearch/is・既定falseを宣言表へ追加。既存Typedオプションの全値bagを広げ、32ケース追加して290→322件をNativeへ照合する。既存ケース/値/照会/error fieldを維持する。CIは新driverのbuild、入力状態比較、実incsearch ptyを追加。新ptyは実ワーカーの選択色/全文色、offset、Enter/Escape、nohls/Ctrl-C、operator確定と保存/端末復元を検査し成功（同-pty.log）。
- /tmp/rust-vim-incsearch-result.json/checks.logは2026-11-06T18:43:48.412236Z（JST 2026-11-07）returncode0（session11218）。変更5crate tests570、fmt check、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests736/ignore0、全feature workspace build、incsearch/shell-option/regex/ex/diff driver build、Native入力119/ハイライト79/正規表現162/設定322/通常検索176（計858）、incsearch pty1/hlsearch pty1/検索pty11/Visual pty6（計19）と端末復元、ci.shのsh -nが成功。通常検索は全43register/71markと元ファイルbytesを保つ。新入力比較はcursor/保存パターン/command/本文と、本文全体のバイト位置・行末の画面styleを保つ。
- Rust17ファイルを変更crate/全workspace/全target clippy/Native/ptyで、Python3ファイルをNative119/322と実ptyで、ci.shの追加行/buildを実行と構文検査で、文書4ファイルを実装と実測に照合する。依存追加なし、ropeyはcoreだけ、engine/viewへのI/O/thread追加なし、rv-exの通常依存はengineだけ。追加TODO/FIXME/DEFERREDは0、git diff --check成功。監査を/tmp/rust-vim-incsearch-audit.jsonへ保存する。
- hlsearch/incsearchの全文走査のチェックを完了にする。次はiskeyword変更時の単語境界を進める。置換/global/マッピング/設定/ファイルMVP等の他M3、M4/M5、最新cloneの全CI/最新release性能/最終リリース条件は未達。人の確認待ちは5件のまま、goal active/PARTIAL。


## iskeyword文字表の解析と共有する文字種（2026-11-07）

- 前turnは409591aでincsearchを実装/検証/コミットしておりprogress。作業指示/最新進捗と固定Vimのcharset.c/mbyte.c/regexp_nfa.cを確認した。今回の段階は正確な文字表と分類の共有までで、境界変換のチェックは未完了のまま保持する。ローカルオプションの所有はユーザーの既定値どおりM4に残す。全goalをこの段階へ狭めない。
- coding-refactorを適用し、engineに置いていたword_classの分類表をcoreのcharacter.rsへ移した。rv-regexからも使うため逆依存や分類表の複製を避ける。既存motions5件が移動前後で成功（/tmp/rust-vim-keyword-refactor-before.log/after.log）。移動前後の全Unicode scalar1,112,064件をu32列へ出力し、各4,448,256 byteが完全一致（/tmp/rust-vim-word-classes-before.bin/after.bin、SHA256両方1a42285cd6cd39f245fdb362b5cf96d455fa522ce6d89453f6764f79e79ca934）。engineの公開APIは再公開で維持し、依存方向を保つ。
- Nativeの@展開を観測するとª/ºは含まずµは含む（/tmp/rust-vim-keyword-membership-probe.json）。既存word_classがRustのis_alphabeticを使ってª/ºもclass2にしていたため、先行回帰がexit101（同-latin-before.log）。Nativeの既定分類に合わせてその2文字だけをclass1へ修正し、回帰と移動/編集48件が成功した。全scalarの修正前後の差も170/186の2→1だけであることを同-class-audit.jsonへ保存（修正後SHA256 78619bd5871de4969b00c13faeead5fff901cb15123f32b51abe52f9030b95a3）。分類表の他の値は変えない。
- KeywordSetの先行4単体はAPI未定義でexit101（同-parser-before.log）。coreへ32 byteの256bit表を追加し、1～255の文字/10進数/範囲/除外/@展開を順に適用する。カンマも文字として読み、単純splitしない。NUL/範囲外/逆向き/末尾区切り/桁あふれ/未消費文字は項目先頭のUTF-8位置付きErrにする。256以上のUnicodeは固定分類のまま。containsとclassを分け、空白を含めてもclass0を保つ。NativeのLatin1大文字/小文字の範囲を使い、Rustの広いAlphabetic属性には置き換えない。単体4件と既存motionsを含む6件が成功（同-parser-after.log/latin-after.log）。
- 新Native比較器の最初の実行はbackslash自体のPython raw literalが不正でSyntaxError/exit1（同-native.log）。chr(92)を使って明確化して構文を確認した。続く比較は値0でNativeが失敗を返さず、受理したと誤判定してexit1（同-native-fixed.log）。try/catchを加えても同じ失敗となったため（同-native-complete.log）、再試行を止めて実測で切り分けた。let &l:iskは不正値を例外もv:errmsgも出さずに拒否して旧値を保つ一方、setlocalは失敗する（同-assignment-probe.json）。比較器は代入後のoption文字列も確認して、受理の成否を観測するようにした。
- Native比較は762リストで受理582/拒否180が一致し、受理した各リストで全Latin1とUnicode代表を合わせた269コードポイント、計156,558位置の所属と文字種が一致（同-native-readback.log、target/keyword-differential.json）。固定seed2026110703の範囲ケースも含む。既存の構文/比較項目を削って通したものではない。既定分類の反例は新しいdifferential-keyword-motions.pyで移動/edit/text object/Visual48件を全43register/71markで照合し、成功（同-motions.log）。CIへ二つの新比較とdriverのbuildを追加した。
- /tmp/rust-vim-keyword-boundary-probe.jsonの6例中5例で、既存のRust標準word-boundary写像はNativeに一致しなかった。漢→ひらがな、漢→カタカナ、ASCII→emojiの開始/終了境界が反例で、Native NFA_BOW/EOWは単語文字への所属だけでなく前後の文字種の差を見る。設計の既定値の単純写像という記述を修正し、この未対応を次の最優先として残す。既知の意図的差異にも人の確認待ちにも移さず、regexの境界のチェックは開いたままにする。
- /tmp/rust-vim-keyword-result.json/checks.logは2026-11-06T19:06:58.170649Z（JST 2026-11-07）returncode0（session56216）。変更2crate tests420、fmt check、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests741/ignore0、全feature workspace build、keyword/regex/ex/diff driver build、Native文字表762/単語動作48/正規表現162/通常検索176、検索pty11/Visual pty6（計17）と端末復元、ci.shのsh -nが成功。最新cloneの全CI/最新release性能/最終リリース条件とは扱わない。
- Rust7ファイルを単体/全workspace/Native/全scalar比較で、Python2ファイルをNative762/48で、ci.shの追加行/buildを実行と構文検査で、文書4ファイルをコードと実測に照合する。cargo tree --workspace --all-features --depth 1 --lockedで依存追加なし/ropeyはcoreだけ/rv-exの通常依存はengineだけを確認。I/O/thread/unsafeをcore/engineへ追加していない。追加TODO/FIXME/DEFERREDは0、git diff --check成功。監査を/tmp/rust-vim-keyword-audit.jsonへ保存する。
- 次はKeywordSetを使う正確な境界条件とCompileOptionsへの接続。設定パーサと共有モデルの完成を、regex/ローカルオプション全体の完成へ流用しない。M3の他残件・M4/M5・最新clone全条件は未達。人の確認待ちは5件のまま、goal active/PARTIAL。

## 正確な単語境界とCompileOptionsの文字表（2026-11-07）

- 前turnは69dd9cfでKeywordSetの解析と文字種共有まで実装。作業指示/最新進捗を再読し、coding-plan/implementで次の単語境界を実装した。M0～M5と最終検証というgoal全体を狭めず、ローカルオプションの所有/UIは既定値どおりM4に残す。
- CompileOptionsへKeywordSetを追加し、既定の単語境界と改行消費を含む境界パターンはregex-automataの公開Thompson NFAをロープ上で実行する。境界のLookだけを共有文字種へ差し替え、通常の文字遷移は公開APIを使う。単語境界を含まないmetaエンジンは保持する。変更した文字表の単一行パターンと明示的な後方参照等は生成した文字クラスの前後アサーションで実行する。明示的な後方参照等＋改行の拒否は維持し、変更した文字表＋改行を不必要に拒否しない。設計と判断記録へこの経路を反映した。
- 先行テストはkeyword field未定義でcompile101（/tmp/rust-vim-boundary-before.log）。初実装は公開Lookの名前を取り違えてcompile101（同-after.log）となり、依存ソースのWordStartUnicode/WordEndUnicodeへ修正した。同-fixed.logで先行5件が成功。Native740件の最初の比較は9件の不一致でexit1（同-native.log）。全反例は非keywordの基底に結合文字が続く場合で、結合文字だけを独立したclass2と扱ったためだった。
- 結合文字の先行回帰はexit101（同-composing-before.log）。固定Vimのreg_prev_class/utf_head_offとutf_iscomposingを調べ、290区間をcoreへ加えた。基底まで無制限に戻る規則をNFAの初期文脈へ、走査中は基底の文字種の保持へ適応する。EOFで結合状態を解除し、行頭の結合文字は自分を基底にする。fancyでは非結合基底または行頭の文字＋結合列を可変長後読みへ変換し、結合列途中の境界を抑える。同-composing-after.logで6件成功。表の290区間は固定ソースと全件一致を確認し、端点/隣接/順序のcore単体も通した。
- ケースを793件へ広げた比較は改行直後の結合文字とnullable反復でexit1（同-native-expanded.log）。前者はVimのsplit()が正規表現であり入力を意図どおり行分割しない比較器の不具合だった。PythonでLFを分けてNativeへ渡し、同-native-lines.logで境界の反例は消え、空反復captureの2件だけが残った。ケース/fieldは削っていない。NFAのepsilon閉包で探索中の祖先/保留分岐を追跡し、循環へ戻ったときに最後の空captureを保留出口へ渡して停止する。同-cycle-after.logで8単体成功。
- 結合文字表の全290区間の端点/隣接1,160件と、nullable反復96件も加えて2,049件とした。最初の比較は変更文字表のfancy経路に12件の空capture不一致（同-native-edges.log）。部分的な線形エンジンへの委譲で最後の空反復が失われるため、nullable反復内に常に真の位置条件を挿入してバックトラックVMを使わせた。先行単体を含む9件が成功（同-fancy-cycle.log）。同-native-final.logはsession45747のterminal0で、2,049件の範囲/全10capture/errorが一致。前turnの762文字表や既存regex162の削除/縮小で通したものではない。固定表とNative結果の監査を同-native-audit.jsonへ保存する。
- /tmp/rust-vim-boundary-final-result.json/final-checks.logは2026-11-06T19:40:37.942123Z（JST 2026-11-07）returncode0（session93565）。変更2crate tests113、fmt check、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests751/ignore0、全feature workspace build、regex/keyword/incsearch/ex/diff driver build、ci.shのsh -nが成功。先行の同-result.json/checks.logもterminal0だが、最終のfancy修正を含む根拠にはfinalを使う。
- /tmp/rust-vim-boundary-regressions-result.json/regressions.logは2026-11-06T19:42:46.018107Z returncode0（session93630）。Native文字表762/単語動作48/正規表現162/通常検索176/入力119（計1,267）、検索pty11/hlsearch pty1/incsearch pty1/Visual pty6（計19）と端末復元が成功。通常検索と単語動作は全43register/71mark、入力比較はcursor/保存パターン/command/本文/全文styleの既存fieldを維持した。
- Rust9ファイルを変更crate/全workspace/全target clippy/Native/ptyで、Python1ファイルをNative2,049件で、ci.shの追加行を実行と構文検査で、文書5ファイルをコードと実測に照合する。依存追加なし、ropeyはcoreだけ、rv-exの通常依存はengineだけ、I/O/thread/unsafeのcore/engineへの追加なし。生成されたPython cacheのみを削除する。追加TODO/FIXME/DEFERREDは0、git diff --check成功。16変更ファイルのhashとterminal結果を/tmp/rust-vim-boundary-audit.jsonへ保存する。
- 単語境界のチェックを完了とする。次は変換不能な構文を近似せず拒否する条件の監査/回帰を進める。置換/global/マッピング/設定/ファイルMVP等の他M3、M4/M5、最新cloneの全CI/最新release性能/最終リリース条件は未達。今回の検査を全CI/最終リリース検査の代用にはしない。人の確認待ちは5件のまま、goal active/PARTIAL。

## 文字クラスの字句規則と未対応構文の拒否（2026-11-07）

- 前turnは439de0dで単語境界を実装/検証/コミットしておりprogress。作業指示と最新進捗を再読し、coding-explore/implement/debugを適用して次の未対応構文を監査した。今回の範囲は文字クラス/引用/反復数/強制アンカーの再現と修正。M0～M5/最終検証というgoal全体を狭めず、Unicodeの結合文字を含むpatternや生の制御文字等の残る監査のため「変換できない構文は近似せずエラー」のチェックは開いたままにする。
- 先行3単体は全件失敗/exit101（/tmp/rust-vim-syntax-before.log）。[\d65]等の数値指定、等価/照合要素が普通の文字として受理され、[\q]はバックスラッシュを落とし、[\n]は改行でなくnにしていた。固定VimのREGEXP_INRANGE/REGEXP_ABBRとnfa_regatomを確認し、未実装は明示Err、未知の引用はバックスラッシュ保持、正の改行クラスは行境界追加/負では除外へ修正した。同-after.logで3件成功。改行だけ残る正のクラスはLiteral LFへ変換する。
- 文字クラスの終端は意味解析の前にskip_anyofと同じ規則で固定し、rangeが次の[を飛ばす場合、引用、最初の]・-、全19種のPOSIX名、単一scalarの等価/照合要素を区別する。一般の閉じていない[のliteral fallbackを保ち、未実装構文へ誤って入らないようにする。Nativeのa-[:digit:]は内側の]が終端となり、未完のrangeの-を所属させず外側の]が後続文字として残る。この振舞いも普通のクラスへ近似せず合わせた。
- Native1,735件の初比較は40件不一致/exit1（同-native.log）。[\n]が最終行末の仮想LFに一致するため、raw Snapshotを使うdriverへはそのLFを明示的に加え、元のNative入力とRust入力の両方をartifactへ残す。[\n-]ではNativeが行境界でなくバッファ内NULと-へ解釈することをソースから確認し、単体と実装を加えた。閉じていない[は検索が受理して置換がstrictに拒否するため、実bufferの開始位置と単一行のmatchstrpos/matchlistの開始位置/全10captureを照合する観測へ分けた。case/fieldを減らして差を隠してはいない。
- 非ASCII引用の単一scalarとの不一致は独立したNative probeと固定Cソースのnfa_do_multibyteで診断した。Nativeは一度emitしたscalarをold_regparseから再走査するため、\éはéに一致せずééに一致する。同じ2AtomへLexerを修正し、2番目だけに反復が付く場合もNativeへ照合した。最初のprobeを第二の倍文字probeで上書きしたため、/tmp/rust-vim-syntax-probe.jsonは後者の結果、単一文字の反例の根拠はNative比較artifact/logを使う。
- 上記修正後のNative比較は3件のnomagic内#だけでexit1（同-native-fixed.log）。比較器の%s#がpatternの#を再引用してクラス自体を変えたため、全patternに含まれないSOHをdelimiterとする。同-native-delimiter.logは全件成功。続く強制アンカー/反復数の先行2単体はexit101（同-anchor-before.log）。VeryNoMagicの引用した^/$を文脈によらないアンカーとし、Rustの整数parseが許す+符号をASCII数字/カンマの字句検証で拒否した。両方とも同-anchor-after.logで成功。
- POSIXをrangeの右端とするケースも追加したNative1,930件は30件不一致/exit1（同-native-expanded.log）。終端走査と未完のrangeの処理を修正し、同-native-range.logで成功した。\0が普通の0であるのに拒否していた先行回帰はexit101（同-zero-before.log）。METAに含まれない0は通常の引用へ戻した。最終8単体を含むrv-regex全46件は成功（同-final-crate.log）。
- 新比較器の最終2,045件は、対応1,765件の範囲/全10capture/errorがNativeと一致し、未対応/不正280件はRustの明示Errを検査した（同-native-final.log、session2255 terminal0）。拒否280件のうちNativeは240件を受理するため、その拒否をNativeとの一致とは数えない。5 magic状態、ASCIIの全引用spellings、Unicode引用、POSIX/range/改行、%位置指定/数値指定、option依存クラス/atomic/範囲付き後読み等を含む。既存162件や単語境界2,049件のケースと比較fieldは維持し、CIへ新比較を追加した。
- /tmp/rust-vim-syntax-result.json/checks.logは2026-11-06T19:57:24.764232Z（JST 2026-11-07）returncode0（session21484）。変更rv-regex tests46、fmt check、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests759/ignore0、全feature workspace build、regex/incsearch/ex/diff driver build、ci.shのsh -nが成功。修正後の字句規則の最終コードを検証しており、最新cloneの全CI/最新release性能/最終リリース検査の代用にはしない。
- /tmp/rust-vim-syntax-regressions-result.json/regressions.logは2026-11-06T19:59:26.015371Z returncode0（session53039）。新構文2,045（対応一致1,765/拒否280）、既存regex162/単語境界2,049/通常検索176/入力119（既存Native一致計2,506）と、検索pty11/hlsearch pty1/incsearch pty1（計13）・端末復元が成功。通常検索の全43register/71mark/元ファイルbytesと、入力119の本文全体/cursor/保存pattern/command/全文styleの比較を維持した。
- Rust2ファイルをrv-regex/全workspace/全target clippy/Native/ptyで、Python1ファイルを新構文2,045件で、ci.shの追加行を実行/構文検査で、文書4ファイルをソース/実測に照合する。8変更ファイルのhashとterminal結果、対応/拒否を別々にしたmatrix監査を/tmp/rust-vim-syntax-audit.jsonへ保存する。依存追加なし、rv-regexはcore/regex-cursor/fancy-regexのみ、I/O/thread/unsafeのcore/engineへの追加なし。生成されたPython cacheのみを削除する。追加TODO/FIXME/DEFERREDは0、git diff --check成功。
- 次はUnicode結合文字を含むpatternと生の制御文字を調べ、普通のscalar列への近似を受理していないかを確かめる。未対応構文のチェックは未完了のまま維持し、既知の意図的差異や人の確認待ちへ移さない。置換/global/マッピング/設定/ファイルMVP等の他M3、M4/M5、最新cloneの全CI/最新release性能/最終リリース条件も未達。人の確認待ちは既存5件のまま、goal active/PARTIAL。

## 生の制御文字と検索パターン中のNUL（2026-11-07）

- 前turnはc78eed5で字句規則/拒否の修正と新構文比較をコミットしておりprogress。作業指示/最新記録を再読し、前回からのcoding-explore/implement/debugの手順で制御文字を先に修正した。全goalを狭めず、結合文字のpatternの近似は独立したNativeで調べて次の未解決作業に残す。人の確認待ちへ移さず、未対応構文のチェックも開いたままにする。
- 固定Vimのpattern.txt（NL-used-for-Nul）とregexp_nfa.cを確認した。生のLFはファイル内NUL、エスケープした\nは行境界である。先行3単体は全件失敗/exit101（/tmp/rust-vim-controls-before.log）。生LFのpatternが行境界へ一致し、collectionでもNULを落とし、コード1～zの範囲にNULを含めなかった。literal/collection/未知の引用で生LFをSnapshotのNULへ変換し、同-after.logで3件成功した。
- 文字範囲はVim内部の順序（ファイルNULをNL=10に置く）で逆向きかを判断し、10をまたぐ範囲は10未満・Snapshot NUL・10超へ分ける。端点だけを0へ変えると1～9を余分に所属させるので、その近似をしない。\n-の末尾ハイフンと生の制御文字から作る集合も同じ表現へ揃えた。全34制御/空白代表、5 magic状態、range/否定/capture/反復/後方参照/前後アサーションで比較する。
- 最初のNative6,480件比較は845件不一致/exit1（同-native.log）。VimのStringはNULを直接表現できず、JSONで直接渡したNULの後続が失われる比較器の不具合だった。各行のファイルNULとpatternのNULを、JSON境界の前でNativeのNL表現へ変換し、元のRust入力とは別にNative入力もartifactへ保存した。行分割はこの変換より前に行う。全10captureはsubmatch(n,1)の行配列を保存し、各要素内NLをファイルNUL、要素間を行境界として復号する。両者を単純なjoinから推測しない。
- 入力を直した比較は10件不一致/exit1（同-native-inputs.log）。searchposのc付き探索が先頭の空行の行境界を含めず、次の行の一致を観測したためだった。先頭に空sentinel行を加え、cなしのnWでその行より後を探索し、2,$の置換で実本文の最初のcaptureを観測する。位置からsentinelの1 byteを引く。Native入力と、最終行末の仮想LFを足したraw Snapshot入力を両方保存する。このcorpusではファイル先頭/行番号/markの構文を扱わず、それらの別の検証の代用にはしない。
- 改行だけのClassをLiteral LFへ簡約した前turnの実装は、[\n]^や$[\n]のアンカーの文脈を変えることが分かった。先行回帰はexit101（同-context-before.log）。Classを保持し、Emitterで空の正の集合を常に失敗するクラスにして行境界を加える構造へ修正した。同-context-after.logで4単体成功。Native6,510件は同-native-context.log/session20059 terminal0。後方参照/前後アサーションも追加した最終6,750件は同-native-expanded.log/session39890 terminal0で全範囲/全10capture/errorが一致し、逆向き範囲等の510件のエラーも両者で一致した。ケース/fieldの削除や、未対応というラベルへの付け替えで通したものではない。
- 結合文字の独立した104件のprobeは51件不一致/exit1（/tmp/rust-vim-composing-probe.py/json/log）。aはáへ部分一致してはいけず、.と[a]と\aは結合列全体を消費し、単独の結合文字patternは基底からの一致を報告する。複数の結合文字の順序や余分な結合文字も普通のscalar列では表せない。固定NFA_MATCHは結合列途中の終端を拒否し、NFA_ANY/collectionはmb_ptr2lenの列全体を消費し、NFA_COMPOSINGは構成文字の所属を検査している。この反例を近似のまま完了扱いにせず、次は対応するASTの原子とロープ/fancy双方の実行を設計して実装する。現在のWordStart/WordEndの文字種評価だけで原子の消費規則が直ったとは扱わない。
- /tmp/rust-vim-controls-result.json/checks.logは2026-11-06T20:11:11.631096Z（JST 2026-11-07）returncode0（session14937）。変更rv-regex tests50、fmt check、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests763/ignore0、全feature workspace build、regex/incsearch/ex/diff driver build、ci.shのsh -nが成功。最新cloneの全CI/最新release性能/最終リリース条件の検証とは数えない。
- /tmp/rust-vim-controls-regressions-result.json/regressions.logは2026-11-06T20:13:15.802334Z returncode0（session22107）。新制御6,750、新構文2,045（対応一致1,765/明示拒否280）、既存regex162/単語境界2,049/通常検索176/入力119と、検索pty11/hlsearch pty1/incsearch pty1（計13）・端末復元が成功。通常検索の全43register/71mark/元ファイルbytesと、入力119の全文/cursor/保存pattern/command/画面styleを維持した。
- Rust3ファイルをrv-regex/全workspace/全target clippy/Native/ptyで、Python1ファイルを制御6,750件で、ci.shの追加行を実行/構文検査で、文書4ファイルをソース/実測に照合する。9変更ファイルのhashとterminal結果、Nativeの内部NL/外部NULの変換・range/全capture・原入力の監査を/tmp/rust-vim-controls-audit.jsonへ保存する。依存追加なし、rv-regexはcore/regex-cursor/fancy-regexのみ、I/O/thread/unsafeのcore/engineへの追加なし。生成されたPython cacheだけを削除する。追加TODO/FIXME/DEFERREDは0、git diff --check成功。
- 次は結合文字の51反例を保持して原子の消費/捕捉を実装する。未対応構文全体、他M3、M4/M5、最新clone全条件は未達。人の確認待ちは既存5件のまま、goal active/PARTIAL。

## 構成原子と線形NFAの共有ステップ（2026-11-07）

- 前turnは8896363で生の制御文字とNULを修正/検証/コミットしておりprogress。作業指示/最新記録を再読し、coding-planで方式を決め、coding-implement/debugの手順で構成原子を実装した。ASTに基底/必要な構成文字の集合を加え、公開Thompson NFAの空captureを位置条件として評価する。文字列正規化、全パターンの行単位fancy化、一致後だけのフィルタは位置/capture/同位置の再試行/改行の契約を保てないため採らない。全goalは維持し、非線形の残る8反例を次の未解決作業に残す。未対応構文のチェックは開いたままにする。
- 元の104 Nativeケースと51不一致をrepoのdifferential-regex-composing.pyへ保持して移した。先行4単体は全件失敗/exit101（/tmp/rust-vim-composition-before.log）、Nativeもexit1（同-native-before.log）。基底だけをcaptureしてdotで残りを消費する場合を保ち、dot/collectionの列全体の消費、構成文字の順序/追加の許容、原子としての反復、全体の終端条件を実装した。同-after.logで4件、同-native-after.logで104件が成功。
- NFA実行は本文を結合せずSnapshotCursorを使う。通常パターンは位置条件を無視した広い言語のmeta候補を探し、NFAで検証する。語境界は標準Lookが狭すぎるためprefilterを使わない。構成原子やnullable反復を含まず、消費候補が全ASCIIで終端も列途中でない場合はmetaのcaptureをそのまま使う。候補が構成文字やArabic結合の途中なら、要求された開始byteより前へ戻らず基底まで戻す。最初の全crate testはvirtual LF後のEOFをContext初期化が扱えずhighlight2件がpanic/exit101（同-crate.log）。virtual EOFの直前をLFとし、カーソルをsnapshot終端から作る修正で同-crate-fixed.logが成功した。
- 拡張Native3,083件は135不一致/exit1（同-native-expanded.log）。collectionの手動MB_PTR_ADVが構成文字も読み飛ばすこと、既定Arabic表示でLAM直後の4種のALEFが結合すること、通常literalが競合する状態のclenも短くすることが原因だった。collection内/閉じ括弧/\n直後の読み飛ばし、先頭6 scalarへの所属と全列の消費、Arabic結合を適応し、同-native-second.logでは35件だけになった。初回のASCII fast path追加はmatch armへのfield追加漏れでcompile101（同-second-crate.log）、fieldを含めて同-second-fixed.logで全crate成功した。
- a\|.と.\|aの独立した/tmp/rust-vim-composition-alt.vim/jsonでregexpengine=0/1/2を比較し、固定既定NFAではáの基底からでなく構成文字からの一致になることを確認した。初期単体がa\|.へ全列一致を期待したのはNativeの誤予測だった。同位置の再試行はNativeでも全列を返すa\|a.へ変更し、a\|.と.\|aとa\|[a]は別の先行回帰へ保持した。回帰はexit101（同-shared-before.log）。成功scalar状態をUnicode casefold込みで最大4 byteのmeta matcherへ照合し、最初の有効MATCHより前から共有ステップを決め、短い/長い原子の消費と次の探索位置へ渡す方式へ直した。最初は空のflag groupを生成してpanic101（同-shared-after.log）、生成を直し同-shared-fixed.logで5単体成功。テストを削除して期待を合わせたものではなく、誤った期待は独立したNativeで訂正し、元の反例も比較器へ残す。
- 共有ステップ後はmeta候補が[構成文字]へ直接飛んだ55件でexit1（同-native-shared.log）。基底へ戻して同-native-candidate.logの3,083件が成功。追加の77件のstep probeはArabicの途中へ飛ぶ4件を発見し、同じ候補巻戻しへArabic結合も含めた。77件も元の比較器へ追加し、減らしていない。引用した構成文字を2原子へ近似するとNativeと異なるケースも追加してexit1（同-native-quoted.log）。固定Cの旧ポインタの長さ計算はUTF-8 continuation byteを構成要件に含めるため成立しないことを確認し、常に満たされない構成要件を保持した。グラフから手前のscalar状態まで消すと共有ステップが変わるので、静的な枝削除にしない。同-native-quote-fixed.log/session15499 terminal0で3,247件が全範囲/全10capture/error一致。元の104件、5 magic状態、case/smartcase、先頭6個/長い列、引用、capture/反復、語境界、改行、Arabic、基本の前後アサーション/後方参照も含む。
- 非線形の競合を別の30件へ広げた/tmp/rust-vim-composition-fancy-probe.py/json/logは8件不一致。例えば\(a\|.\)\1とa\|.\@=.で、Nativeの共有ステップと通常のfancyバックトラックの結果が異なる。最終libraryでも同-fancy-probe-current.logはexit1/8件である。この30件は残る実行接続の診断であり成功corpusへ数えず、意図的差異・未対応ラベル・人の確認待ちへ移さない。次に行単位の非線形実行へ共有状態を接続する。現在の3,247件だけで正規表現全体が正確になったとは扱わない。
- 最初の総合検証/tmp/rust-vim-composition-result.json/checks.logは2026-11-06T20:46:50.156522Z returncode0（session4745）。rv-regex tests55、fmt、全target/allfeature clippy、workspace tests768/ignore0、build/driver/shell構文が成功。同-regressions-result.json/regressions.logは2026-11-06T20:49:27.375913Z returncode0（session10799）で、新構成3,247/制御6,750/構文2,045（対応1,765/拒否280）/regex162/単語境界2,049/通常検索176/入力119、検索等pty13件が成功。ただし次のengine修正前なので最終engineの根拠には使い回さない。
- 実入力も/tmp/rust-vim-composition-search-probe.pyで12件を追加観測すると、/a\|.が現在のáへ丸められて留まる反例があった（同-search-probe.log/failure.json）。先行engine回帰はexit101（同-search-before.log）。現在書記素内の報告開始位置を比較上の現在位置へ揃え、先行回帰が成功（同-search-after.log）。書記素終端はcountごとに一度だけ求め、e offsetの比較や報告rangeは変えない。同-search-probe-fixed.log/session40224 terminal0で12件一致。operator/Visual/repeatも加えた24件を既存の通常検索176件へ追加して200件とした。
- 最終総合検証/tmp/rust-vim-composition-complete-result.json/complete-checks.logは2026-11-06T21:00:27.955661Z（JST 2026-11-07）returncode0（session19739）。変更2crate tests402、fmt、全target/allfeature clippy -D warnings、workspace/allfeature tests769/ignore0、全feature workspace build、regex/incsearch/ex/diff driver build、ci.shのsh -nが成功。最新clone/全CI/最新release性能/最終リリース条件の検証の代用にはしない。
- /tmp/rust-vim-composition-complete-regressions-result.json/complete-regressions.logは2026-11-06T21:02:07.547398Z returncode0（session50459）。最新engineの通常検索200/入力119と検索pty11/hlsearch pty1/incsearch pty1（計13）・端末復元が成功。現在の書記素を除外する比較はoperator/Visual/repeatでも全43register/71mark/元ファイルbytesへ照合した。正規表現libraryは先のregressions検証後に変更しておらず、同じ3,247/6,750/2,045/162/2,049件の結果を根拠にする。
- 非線形30ケースを再開時に再現できるようscripts/probe-regex-nonlinear.pyへ保持した。/tmp/rust-vim-composition-nonlinear-repo.logはexit1、target/regex-nonlinear-probe.jsonに8不一致を含む全case/Native/Rust/原入力を残す。この失敗probeは成功CIや一致件数へ数えず、次の修正対象として記録する。元の104ケースと51反例を成功corpusへ残し、既存corpusのケース/fieldも維持している。
- Rust8ファイルを変更2crate/全workspace/全target clippy/Native/ptyで、Python3ファイルを構成3,247/通常検索200/非線形probe30（8不一致の再現）で、ci.shの追加行を実行/構文検査で、文書4ファイルをコード/実測に照合する。16変更ファイルのhash、terminal結果、成功matrixと未解決8例を別にした監査を/tmp/rust-vim-composition-audit.jsonへ保存する。依存追加なし、rv-regexはcore/regex-cursor/fancy-regexのまま、I/O/thread/unsafeのcore/engineへの追加なし。生成されたPython cacheだけを削除する。追加TODO/FIXME/DEFERREDは0、git diff --check成功。
- 次は非線形8反例の実行接続を進める。未対応構文全体、他M3、M4/M5、最新clone全条件は未達。人の確認待ちは既存5件のまま、goal active/PARTIAL。


## 非線形の結合列と遅延アサーション（2026-11-07）

- 前turnは813a3beで構成原子/線形の共有ステップを実装/検証/コミットしておりprogress。再開後に作業指示/最新記録を再読した。coding-plan/debug/implementで残る非線形30ケースの8反例を調べ、WordNfaを行単位の非線形実行へ接続した。全goalをM0〜M5と最終リリース条件のまま維持し、質問/外部送信/新しい人の確認待ちを増やさない。
- 最初の2単体は両方失敗/exit101（/tmp/rust-vim-nonlinear-tests-before.log）。既存の公開Thompson NFAを調整役にし、結合列がある行だけ後方参照/子アサーションを同じ入力ステップで実行する。行の捕捉範囲をfancyの実キャプチャへ再現して照合し、空/未設定の参照、case/smartcase、Arabic、Visualと行offsetを保つ。元の30件はdriverの再build後に成功（同-second-native.log）。最初は古いdriverを走らせていたので、その比較は最終結果の根拠にしない。
- 拡張1,506件は312不一致/exit1（同-expanded-before.log）。境界の先行3単体は失敗（同-boundaries-before.log）。未設定のcaptureはNativeのmatch_backrefどおり空へ一致し、短い参照は共有ステップの終端まで進む。実効caseを参照にも渡し、同-boundaries-after.logで5単体が成功した。既存構成3,247件も維持した。全ケースを一度にdriverへ渡した実行は60秒timeoutとなった（同-expanded-second.log）。重複状態と直前の式のキャッシュを調べ、ケース別では0.4秒未満と確認した。新比較器はケース/fieldを減らさず150件ずつ渡す。最新release性能の成功と混同しない。
- 前後アサーションを単に即時評価するだけではNativeと異なるため、固定NFAのfailure_chance/match_followsとPostponed Invisible Matchを確認した。子NFAには全体のMatchEdgeを付けない。遅延した子のcaptureコピーで外側の未設定captureを消去する順序、\zsをコピーしないこと、\zeをコピーすることを実装した。重複判定は同一状態でもsource capture/保留アサーション/捕捉offsetが異なる経路を残す。入れ子の調整役は親の残りの上限を共有する。clippyのboolean/type_complexityの2指摘は型定義とis_none_orで直し、抑制は追加しない（同-pim-clippy.log/同-pim-clippy-fixed.log）。
- sentinel空行を追加すると後読みが前行へ進み、captureが空になることを独立したNativeで確認した（/tmp/rv-nonlinear-behind-detail.vim/json）。新比較器は実本文を先頭行からそのまま渡し、全10captureはsubmatch(n,1)の行配列から復号する。元の30反例/既存の比較器を削らず、新しい非線形コーパスだけ入力を正した。正した1,506件は5不一致まで減った（同-native-real-input.log）。
- 残る\(a.\|.\)\1は先行単体が失敗（同-priority-before.log）。/tmpの既存固定ソースのコピーでNFAログを有効化し、先行する参照がclen=3でMATCHを次ステップへ置いた後、後順位のscalarがclen=1へ短くすることを確認した（/tmp/rust-vim-nfa-debug/nfa_regexp_run.log）。捕捉offsetと実際の入力位置を分け、NFA_SKIP相当の残りbyte数を各ステップで減らす。修正後11単体が成功（同-priority-after.log）、1,506件の通常Nativeも全範囲/10capture/errorが一致した（同-priority-native.log）。debug版は診断だけに使い、期待値を置き換えない。
- 後続が構成原子である外側captureの追加反例はNativeで失敗を確認し（同-composed-outer-diagnostic.log）、先行単体も失敗（同-composed-before.log）。原子の開始/終端メタデータでmatch_followsが原子の先を見るよう直し、12単体と同じNative2ケースが成功（同-composed-after.log/同-composed-outer-after.log）。magic/文字表/Visualも追加した1,698件はVisual3件で失敗（同-options-native.log）。cursor()が構成文字上の指定byteを基底へ丸めていたので、vの種類を設定してから選択マークを直接設定し、getposの同値も検査する。Nativeの入力を正すと32診断が成功（同-visual-marks.log）。行offset/範囲外/選択なしの単体も追加し、integration13件が成功（同-visual-after.log）。
- 大きい捕捉が式の展開上限へ達するという仮説は、先行の独立adapterテストで否定された（同-large-before.log、exit0）。6万scalar・NUL/構成文字を含む参照も元の式で成功したため、照合方式を推測で変更しない。この境界テスト1件は保持する。新Rustテストはintegration13/adapter1の計14件。
- 最終総合検証/tmp/rust-vim-nonlinear-final-checks-result.json/final-checks.logは2026-11-06T21:48:36.843539Z（JST 2026-11-07）returncode0。変更rv-regex tests69、fmt、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests783/ignore0、全feature build、regex/incsearch/ex/diff driver build、ci.shのsh -nが成功。最新cloneの全CI/最新release性能/最終リリース条件の代用にはしない。
- 最終非線形/tmp/rust-vim-nonlinear-final-native-result.json/final-native.logは2026-11-06T21:51:26.967082Z returncode0。元の30ケースを先頭へ維持し、5 magic状態/case/smartcase/Arabic/入れ子/空参照/文字表/Visual/構成原子を含む1,706件が全範囲/全10capture/error一致。新比較器をCIへ追加した。元のprobe-regex-nonlinear.pyの30件も同-priority-probe.logで成功した。
- 最終の既存比較/tmp/rust-vim-nonlinear-final-regressions-result.json/final-regressions.logは2026-11-06T21:53:01.830753Z returncode0。構成3,247/制御6,750/構文2,045（対応一致1,765/明示拒否280）/regex162/単語境界2,049/ハイライト79/通常検索200/入力119と、検索pty11/hlsearch pty1/incsearch pty1（計13）・端末復元が成功。通常検索の全43register/71mark/元ファイルbytes、入力119の全文/cursor/保存pattern/command/全文styleを維持する。明示拒否280をNativeとの一致へ数えない。
- Rust4ファイルをrv-regex/全workspace/全target clippy/Native/ptyで、Python1ファイルを新1,706件で、ci.shの追加行を実行とsh -nで、文書3ファイルをコード/実測へ照合する。9変更ファイルのhashとterminal結果を/tmp/rust-vim-nonlinear-audit.jsonへ保存する。依存追加なし、rv-regexはcore/regex-cursor/fancy-regexのまま、core/engineのI/O/thread/unsafeの追加なし。生成されたPython cacheだけを除去する。git diff --check成功。
- coding-reviewの差分検査で、非結合の既存fancy経路に2つのcapture反例を再確認した。aa上の\(\(.\)\@=.\)\1はNativeがa/外側capture空、Rustはaa/外側a。aaaab上の\(a\|aa\)\@<=bはNativeのcaptureがaa、Rustはaだった。空sentinelを加えない同じ本文で比較しており、入力の不具合ではない（target/regex-nonlinear-ascii-audit.json）。この失敗を意図的差異/未対応ラベル/人の確認待ちへ移さず、次の修正対象にする。今回の結合列1,706件だけで正規表現全体を完了とは扱わない。
- 未対応構文全体、置換/global/マッピング/設定/ファイルMVP等の他M3、M4/M5、最新clone全条件は未達。人の確認待ちは既存5件のまま、goal active/PARTIAL。


## 非結合行の捕捉とアサーション内の報告位置（2026-11-07）

- 同turnのde8550fで結合列の非線形共有ステップをコミット/監査した後、記録した非結合2反例を続けて修正した。先行2単体は失敗/exit101（/tmp/rust-vim-ascii-captures-before.log）。ASCII行でも捕捉または\zs/\zeを持つ非線形パターンを同じ調整役へ渡す。パーサ/VM/依存を追加せず、行単位と上限を保つ。実装後rv-regex71件が成功（同-after.log）。元1,706件を削らずASCII56件を足し、全1,762件と既存制御6,750件が成功（同-native.log/同-controls.log）。
- グループなしの報告位置も検査すると、abab上の\%(..\ze\)\@=.でNativeがa、Rustがabだった（target/regex-ascii-reporting-diagnostic.json）。先行単体も失敗（/tmp/rust-vim-ascii-reporting-before.log）。固定NFAの遅延経路はcopy_sub_offだけを呼び、即時経路だけcopy_ze_offを呼ぶため、遅延した子から\zeをコピーしないようにした。\zsをコピーしない既存挙動は維持し、消費0..1と報告範囲を別に検査する。新3単体と全rv-regex72件が成功（同-reporting-after.log）。最終80追加ケースの独立Native診断も成功した。
- 最初の全検査はclippyのnonminimal_boolでexit1（/tmp/rust-vim-ascii-final-checks-result.json/final-checks.log）。指示された等価な否定へ直し、抑制せずに再実行した。/tmp/rust-vim-ascii-final-fixed-checks-result.json/final-fixed-checks.logは2026-11-06T22:00:53.601857Z returncode0。rv-regex72、fmt、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests786/ignore0、全feature build、regex/incsearch/ex/diff driver build、ci.shのsh -nが成功した。最新cloneの全CI/最新release性能/最終リリース条件とは区別する。
- 分岐を持つ子のレビューで、aaとáá上の\(\%(\(b\)\|.\)\@=.\)\1に退行を発見した。使わなかった捕捉の宣言番号までコピー範囲にして外側の捕捉を消していた（target/regex-ascii-optional-capture-diagnostic.json）。先行単体も失敗（/tmp/rust-vim-ascii-unused-capture-before.log）。成功した子で開始または終端が設定された捕捉までをコピー範囲にし、全rv-regex73件と15 Native診断が成功（同-unused-capture-after.log）。元1,706件とASCII77/構成文字の報告3/分岐15をすべて保持し、最終比較を1,801件とした。
- 最終総合検証/tmp/rust-vim-ascii-complete-checks-result.json/complete-checks.logは2026-11-06T22:05:49.310628Z returncode0。変更rv-regex73件、fmt、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests787/ignore0、全feature build、regex/incsearch/ex/diff driver build、ci.shのsh -nが成功。前の786件の結果を最新の代用にしない。
- 最終非線形/tmp/rust-vim-ascii-complete-native-result.json/complete-native.logは2026-11-06T22:08:39.271666+00:00 returncode0。既存1,706件を先頭へ維持し、全1,801件が範囲/全10capture/error一致。元の非結合2反例も同じ入力で一致した。追加95ケースはASCII77/構成文字の報告3/分岐15で、ケースや比較fieldの削除はない。
- 最終既存比較/tmp/rust-vim-ascii-complete-regressions-result.json/complete-regressions.logは2026-11-06T22:09:45.522905+00:00 returncode0。構成3,247/制御6,750/構文2,045（対応一致1,765/明示拒否280）/regex162/単語境界2,049/ハイライト79/通常検索200/入力119、検索pty11/hlsearch pty1/incsearch pty1（計13）・端末復元が成功した。通常検索の全43register/71mark/元ファイルbytesと、入力119の全文/cursor/保存pattern/command/全文styleを維持する。明示拒否をNative一致へ数えない。
- Rust3ファイルをrv-regex/全workspace/全target clippy/Native/pty、Python1ファイルを新1,801件、文書3ファイルをコード/実測へ照合する。7変更ファイルのhashとterminal結果、維持1,706ケースと次の3反例を/tmp/rust-vim-ascii-audit.jsonへ保存する。依存追加とcore/engineの変更なし、追加TODO/FIXME/DEFERREDなし、git diff --check成功。生成したPython cacheだけを除去する。
- 追加監査は次の独立した3反例を確認した（target/regex-next-atom-audit.json）。ábc上の\(.\|a\)..と\(.\|a\).\@=..は範囲が0..4で一致しても、Nativeのcaptureが0..3のá、Rustは0..1のaとなる。*́への同じpatternはNativeが全体一致、Rustは不成立だった。前者は先行dotの捕捉offsetを後順位のscalarの短いステップへ揃えてしまい、後者はParserの先頭Star fallbackが後続構成文字をまとめていない。今回のASCII捕捉の修正で完了とせず、先行テストから次に直す。未対応ラベル/意図的差異/人の確認待ちへ移さない。
- 未対応構文全体、他M3、M4/M5、最新clone全条件は未達。人の確認待ちは5件のまま、goal active/PARTIAL。

## 原子の評価順・捕捉位置と先頭star（2026-11-07）

- 前turnの45c5f7aはprogress。作業指示と進捗を再読し、coding-debug/plan/implementで記録済み3反例を先行テストから修正した。raw starのliteral fallbackへソース直後の構成文字をまとめ、引用された有効なstarと区別する。先行2単体はexit101（/tmp/rust-vim-leading-star-before.log）、修正後成功（同-after.log）。5 magic状態のNative250件も一致した。
- dotの捕捉offsetは後順位scalarによる最終ステップ短縮と分ける必要があった。先行回帰は失敗（/tmp/rust-vim-atom-offset-before.log）。dot/文字クラス/構成原子/物理LFを状態順に評価し、その時点の長さで所属と捕捉位置を決め、既存の参照用遅延状態で最終共有ステップ後へ渡す。別VMや公開API/依存を増やさない。線形/非線形の双方へ同じ実装を使う。
- 拡張検証で範囲付き反復の終端が同一slotの最後の複製へ飛ぶ反例を確認した（同-bounded-before.log）。開始状態ごとに対応する終端を求める方式へ修正。ソース確認なしでは後続dot/引用した構成文字をliteralへ誤統合する反例も先行失敗（同-adjacency-before.log）、実ソースの隣接文字を確認して修正した。反復0回はguard名自体が除去されてpanicした（同-expanded-native.log/同-zero-before.log）。除去されたguardを登録しないよう直し、同-zero-after.logで成功。失敗ケースや比較fieldは削っていない。
- 最終総合検証/tmp/rust-vim-atom-complete-checks-result.json/complete-checks.logは2026-11-06T22:49:55.419845Z returncode0。rv-regex82、fmt、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests796/ignore0、全feature build、regex/incsearch/ex/diff driver build、ci.shのsh -nが成功した。最新clone/全CI/最新release性能の代用にはしない。
- 構成比較は既存3,247件を先頭に保ち4,178件へ拡張。/tmp/rust-vim-atom-complete-composing-result.jsonは2026-11-06T22:49:52.427430Z returncode0。非線形は既存1,801件を保ち、範囲付き反復/長い結合列/子アサーション/反復0回の12件を足した1,813件。同-complete-nonlinear-result.jsonは22:52:49.433855Z returncode0。両者とも全範囲/全10capture/error一致。
- /tmp/rust-vim-atom-complete-regressions-result.json/complete-regressions.logは2026-11-06T22:55:17.993632Z returncode0。構成4,178/制御6,750/構文2,045（対応一致1,765/明示拒否280）/regex162/単語境界2,049/ハイライト79/通常検索200/入力119、検索pty11/hlsearch pty1/incsearch pty1と端末復元が成功。通常検索の全43register/71mark/元ファイルbytesと入力比較の全文/cursor/保存pattern/command/全文styleを維持した。
- Parser変更に伴いscripts/fuzz.py regex_parserを30分で実行中（開始2026-11-06T22:52:24.291485Z、session15398、target/fuzz-results/regex_parser）。終了前なので成功とは扱わない。実行元のsource hashと旧結果は保持し、動作中のプロセスとrun.logの進捗を確認した。Parserのみのfuzzでありエンジンの検証と混同しない。
- 次の独立監査で残る反例を確認した。target/regex-posix-nul-audit.jsonは5件中2件で、バッファNULに対する[:space:]とその否定が異なる。target/regex-behind-width-audit.jsonは2件とも不一致で、aaa上の\(\(a\)\@<=.\)\1の外側captureと\(a\ze\)\@<=.の報告終端が異なる。後読みの最大幅による即時/遅延判定が次の診断対象。今回の3反例は解決したが、これらを意図的差異/未対応ラベル/人の確認待ちへ移さない。
- Rust5ファイルを変更crate/全workspace/Native/ptyで、Python2ファイルを全4,178/1,813件で、文書3ファイルをコードと実測へ照合する。10変更ファイルのhash・terminal結果・既存ケースの維持を/tmp/rust-vim-atom-audit.jsonへ保存する。依存追加とcore/engine変更なし。M3の他残件・M4/M5・最新clone全条件は未達、人の確認待ちは5件のまま、goal active/PARTIAL。

## POSIX空白クラスのバッファ内NUL（2026-11-07）

- 構成原子の修正は4ee5522d96d8d6b40a7c6ac51407569f50118dd7でコミット/10ファイルのhash照合を完了した。goal全体は未達のまま、続いて記録済みPOSIXの2反例へcoding-debug/implementを適用した。
- 先行2単体は実行失敗（/tmp/rust-vim-posix-nul-before.log、exit101）。[[:space:]]がNULを飛ばしてtabへ一致し、後方参照の同じクラスは不成立になった。固定Nativeのregexp_nfa.c nfa_classcodes()はSPACEへ内部コード9〜13と32を含める。バッファNULは内部コード10なので、Snapshot NULをspaceの所属へ足してから否定/unionを組み立てる。Namedの生成箇所は1か所で、全経路へ共通。パーサとASTは変更しない。修正後のrv-regex84件が成功（同-after.log）。
- /tmp/rust-vim-posix-checks-result.json/checks.logは2026-11-06T23:05:26.287768Z returncode0。rv-regex84、fmt、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests798/ignore0、全feature build、regex/incsearch/ex/diff driver build、ci.shのsh -nが成功。先行のソース生成で一時的な実NUL byteが入ったため、Rustの明示的なエスケープへ直してからこの最終検証を実行した。
- 制御文字コーパスの既存6,750件を保持し、全12 POSIXクラスの肯定/否定/union/captureと5 magic状態を960件追加して7,710件とした。比較器と最終Native/pty結果は後続の記録へ確定値を残す。対応外のUnicodeクラス全体の成功と読み替えない。
- Parser fuzzは引き続きsession15398で実行中。現在のsource manifestとの差はEmitterを含むlib.rsだけで、ast.rs、composition.rs、coreの文字表、fuzz targetとlockは実行開始時のhashを保つ。対象はparseとASTの上限だけであり、今回のEmitter修正をfuzzしたとは扱わない。結果は終了後に確認する。
- 次の修正対象はtarget/regex-behind-width-audit.jsonの2反例。固定Vimのnfa_postprocess()は最大幅が正の後読みでfollows*10 < insideを即時評価の条件にするが、現在は幅を常に未知として扱う。幅推定はsplitの深さ4までであり、単に有限反復なら即時にする置換はしない。先行テストとNativeの境界比較から進める。M3の他残件・M4/M5・最新clone全条件は未達、人の確認待ちは5件のまま、goal active/PARTIAL。
- 最終Nativeの/tmp/rust-vim-posix-nonlinear-result.jsonは2026-11-06T23:08:56.522216Z returncode0で1,813件が全範囲/全10capture/error一致。同-regressions-result.jsonは23:09:08.972021Z returncode0で構成4,178/制御7,710/構文2,045（対応一致1,765/明示拒否280）/regex162/単語境界2,049/ハイライト79/通常検索200/入力119と検索pty11/hlsearch pty1/incsearch pty1・端末復元が成功した。元の制御6,750件と比較fieldを維持したこともプログラムで照合した。
- Rust2ファイルを変更crate/全workspace/Native/pty、Python1ファイルを制御7,710件、文書3ファイルをコード/実測と照合した。6変更ファイルのhashとterminal結果を/tmp/rust-vim-posix-audit.jsonへ保存する。依存/core/engine変更なし、実NUL byte/追加TODO/FIXME/DEFERREDなし、git diff --check成功。Parser fuzzは実行を維持し、成功へ数えない。
- 後読みの幅境界を含む独立96診断は26不一致（/tmp/rust-vim-behind-bounds-before.log、target/regex-behind-bounds-probe.json）。元の2反例に加え、有限の子/optional/alternation/構成文字/文字クラスの観測を保持した。現段階では成功コーパスへ数えず、次の修正で先行テストとNative再比較へ使う。

## 後読みの有限幅・不可視終端・分岐確率（2026-11-07）

- 同turnで構成原子4ee5522とPOSIX空白2839c33をコミット/監査した後、記録済み後読み2反例へcoding-debug/plan/implementを適用した。先行2単体はexit101（/tmp/rust-vim-behind-bounds-tests-before.log）。幅の正/未知を既存ASTの消費有無とsplit深さから求め、正と分かる後読みはNativeのfollows*10 < insideで即時評価する。最大幅の具体値によって走査開始位置を狭める変更は含めない。
- 独立96診断は26不一致から10不一致へ減った（同-bounds-after.log）。固定Cのfailure_chance()を読み、子終端が全体MATCHの0ではなく50であること、隣接splitは1とすることを確認した。先行追加単体はexit101（同-chance-before.log）、修正後rv-regex成功（同-chance-after.log）。Nativeは6不一致まで減った（同-chance-native.log）。
- 残る6例はZSTART/ZENDを空captureとして通過していたことと、a{0,4}のNative a?a?a?a?と公開NFAの形の違いが原因。先行追加単体もexit101（同-metadata-before.log）。報告位置の50と連続optionalの1をguardへ保存する。guardは消費/制約を追加せず、探索順の判定だけへ使う。修正後rv-regex88件が成功（同-metadata-after.log）。独立96診断は同-metadata-native.logで全範囲/全10capture/error一致した。失敗ケース/fieldを削っていない。
- 最終総合検証/tmp/rust-vim-behind-checks-result.json/checks.logは2026-11-06T23:14:15.221133Z returncode0。rv-regex88、fmt、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests802/ignore0、全feature build、regex/incsearch/ex/diff driver build、ci.shのsh -nが成功。既存非線形1,813件を保持して96件を加えた1,909件と既存Native/ptyを実行中であり、terminalを確認して確定する。
- 走査窓の独立6診断は1不一致（/tmp/rust-vim-behind-window-probe.log、target/regex-behind-window-probe.json）。aとbへそれぞれ構成文字40個を付け、その後のcに対する\(.\{2}\)\@<=cで、Nativeは不成立、Rustは162..163のcへ一致する。Nativeはdot2個の推定最大幅42 byteだけ戻って基底へ巻き戻すが、現在は常に行頭から調べるためだった。今回の判定修正だけで後読み全体を完了とは扱わず、次に具体的な最大幅と走査窓を先行テストから直す。意図的差異/未対応ラベル/人の確認待ちへ移さない。
- Parser fuzzは実行を維持している。ast.rsとfuzz targetは開始時のhashのまま、今回のlib.rs/composition.rs/word_nfa.rs変更は実行中のParser fuzzの対象拡張には含めない。parseが使うjoins/arabic_pairとcore文字表は変わらず、全source manifest一致とは報告しない。
- M3の未対応構文監査/他残件・M4/M5・最新clone全条件は未達。人の確認待ちは5件のまま、goal active/PARTIAL。
- 最終非線形/tmp/rust-vim-behind-nonlinear-result.jsonは2026-11-06T23:17:50.628054Z returncode0。既存1,813件の先頭を保つ1,909件が全範囲/全10capture/error一致。Pythonの追加ブロックの字下げを整えた後も全96入力が同一で、保存artifactの1,909入力が現在のscriptと同一であることを照合した。
- 最終既存比較/tmp/rust-vim-behind-regressions-result.json/regressions.logは2026-11-06T23:17:58.728811Z returncode0。構成4,178/制御7,710/構文2,045（対応一致1,765/明示拒否280）/regex162/単語境界2,049/ハイライト79/通常検索200/入力119、検索pty11/hlsearch pty1/incsearch pty1・端末復元が成功。通常検索の全43register/71mark/元ファイルbytesと入力比較の全文/cursor/保存pattern/command/全文styleを維持した。明示拒否280はNative一致に含めない。
- Rust4ファイルを変更crate/全workspace/Native/pty、Python1ファイルを非線形1,909件、文書3ファイルをコードと実測へ照合する。8変更ファイルのhash・terminal結果・維持した1,813入力を/tmp/rust-vim-behind-audit.jsonへ保存する。依存追加/core/engine変更/実NUL byte/追加TODO/FIXME/DEFERREDなし、git diff --check成功。Parser fuzzは動作中のまま維持する。最新cloneの全CI/最新release性能の代用にはしない。

## 後読みの走査窓とクラス認識の改行（2026-11-07）

- 前turnは704c93dで捕捉/クラス/後読み評価順をコミットしておりprogress。再開後に作業指示/最新進捗を再読し、coding-debug/plan/implementを適用。goal全体をM0〜M5と最終リリース条件のまま維持した。記録済みの走査窓の先行単体はexit101（/tmp/rust-vim-window-before.log）。
- Nativeは推定最大byte幅からUTF-8/結合列の基底へ戻すが、従来は常に行頭から走査していた。既存の幅の正/未知判定を具体的な最大幅へ置き換え、保留した子にも同じ幅を渡す。Composedの正規化前の重複byte数、Classの元の表記から認識するNative幅をASTに保持する。未知/0とsplit深さ4超過は従来どおり行頭から、正の幅はbyte境界と既存candidate_startの基底へ戻す。新NFA/VM/依存や本文の全体正規化は追加しない。
- 先行単体を含むrv-regex89件は成功（同-after.log）。元のNative6診断が同-native-six.logで成功。Unicode/Arabic/長い列/反復/否定/クラス/重複構成文字の独立646件は同-expanded-native.logで成功。引用とcollection内の構成文字の14診断は初回Python raw literalの末尾引用が不正でSyntaxError（同-source-native.logの初回）。chr(92)で修正し、14件とも成功した。重複構成文字のソース幅とクラスの認識幅の2単体も追加した。
- 関連するクラス認識の16診断は9不一致（同-class-nl-native.log/target/regex-window-class-nl-probe.json）。固定Cは一般collectionより先に[0-9]等を組み込みへ認識し、このとき生LF/NULを行境界へ昇格する。先行単体がexit101（同-class-nl-before.log）。認識された改行ありのクラスだけnewlineを設定して文字NULの所属を外し、一般collectionは維持する。修正後全crateが成功（同-class-nl-after.log）、16診断も成功（同-class-nl-fixed.log）。5 magic/12クラス表記/3改行表記/肯定否定/前後位置/6入力の4,320件を既存制御7,710件へ追加した。
- 最初の/tmp/rust-vim-window-checks-result.jsonは23:25:51.999931Z returncode0、同-final-checks-result.jsonは23:27:41.423757Z returncode0だが、後続のクラス改行修正を含まないので最新の代用にしない。最終同-complete-checks-result.json/complete-checks.logは2026-11-06T23:30:04.966012Z returncode0。rv-regex92、fmt、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests806/ignore0、全feature build、regex/incsearch/ex/diff driver build、ci.shのsh -nが成功。
- 同-controls-result.json/controls.logは2026-11-06T23:30:16.963782Z returncode0で12,030件の全範囲/全10capture/errorが一致。既存7,710件は先頭へ保つ。非線形は既存1,909件を保ち660件追加の2,569件。全件と既存Native/ptyのterminalを確認して続けて記録する。最新clone全CI/最新release性能の代用にはしない。
- 前Parser fuzz session15398は2026-11-06T23:22:36.689370Z returncode0/status passed、Done 6,907,940 runs in 1,801 seconds、wall1812.364秒、peakRSS518MB、artifact0、corpus5,140で終了した。lockと対象ast.rs/coreの文字表のhash不変を確認し、result/run.logを/tmp/rust-vim-atom-fuzz-complete-result.json/run.logへ保存した。Emitter等は開始時manifestと異なるので全source一致とは扱わず、Parserだけの証拠にする。
- 今回のParser変更は前fuzzの終了後に実施した。全検査の後に新たにscripts/fuzz.py regex_parserを30分で起動（開始2026-11-06T23:30:41.992155Z、session56887、child2713263）。固定nightly2026-11-06、cargo-fuzz0.13.2、seed2026110701、ASan、最大16,384 byte、RSS1024MBと従来のcorpus/seedsを維持する。現在のsource hashを記録し、実行中のプロセスを確認した。成功は終了後に判定する。
- 次の独立POSIX Unicode576診断でlower/upper/printと否定に74不一致（/tmp/rust-vim-posix-unicode-before.log、target/regex-posix-unicode-probe.json）。lower8/upper8/print21が各肯定否定で異なる。Vimのcasemap=internal,keepascii、isprint=@,161-255を実際に読み出し、固定Cのutf_islower/utf_isupper/utf_printable/vim_isprintcまで原因を絞った。RustのASCII POSIXへ直接写像していたためで、今回の走査窓とは別の既存不具合。未対応ラベル/意図的差異/人の確認待ちへ移さず次に直す。
- M3の他残件・M4/M5・最新clone全条件は未達。人の確認待ちは5件のまま、goal active/PARTIAL。
- 最終非線形/tmp/rust-vim-window-complete-nonlinear-result.json/complete-nonlinear.logは2026-11-06T23:34:23.741475Z returncode0。2,569件の全範囲/全10capture/errorが一致し、現在scriptの入力とartifact入力が同じこと、既存1,909件の先頭を保つことも照合した。
- 最終既存比較/tmp/rust-vim-window-complete-regressions-result.json/complete-regressions.logは2026-11-06T23:34:42.889025Z returncode0。構成4,178/制御12,030/構文2,045（対応一致1,765/明示拒否280）/regex162/単語境界2,049/ハイライト79/通常検索200/入力119、検索pty11/hlsearch pty1/incsearch pty1と端末復元が成功。通常検索の全43register/71mark/元ファイルbytes、入力比較の全文/cursor/保存pattern/command/全文styleを維持した。明示拒否をNative一致へ数えない。
- Rust6ファイルを変更crate/全workspace/Native/pty、Python2ファイルを制御12,030/非線形2,569、文書3ファイルをコードと実測へ照合した。既存制御7,710件も先頭に残る。11変更ファイルのhash、terminal結果、維持入力、未解決POSIX74件を/tmp/rust-vim-window-audit.jsonへ保存する。依存追加/core/engine変更/実NUL byte/追加TODO/FIXME/DEFERREDなし、git diff --check成功。Parser fuzzは現在のsource manifestと一致するまま実行中。成功はまだ計上しない。

## POSIX lower/upper/printの固定Unicode所属（2026-11-07）

- 前turnは6d6036bで後読み走査窓/クラス改行をコミットしprogress。作業指示と最新記録を再読し、coding-debug/implementでPOSIX74反例を修正した。先行3単体はすべて失敗/exit101（/tmp/rust-vim-posix-unicode-tests-before.log）。Rust POSIXがASCIIだけだったのが原因で、Nativeのlower/upperはUnicodeの単純な変換、printは既定の文字表とutf_printableを使う。
- 固定CのtoUpper/toLower、German sharp s例外、ª/ºの除外、非表示9区間、UTF-8で160以降を印刷可能にする初期化を確認した。scripts/generate-posix-classes.pyでローカルCソースからposix.rsを生成し、元ソースのSHA256を記録する。--checkも成功。lower1,411/619区間、upper1,393/601区間、print1,111,962/11区間。Namedの3種類だけを置き換え、Raw literal/rangeのcase変換後へ追加する。パーサ/core/engine/依存は変えない。
- 修正後rv-regex95件が成功（同-tests-after.log）。元の独立576ケースも74不一致から0へ変わった（同-native-after.log）。ケースや比較fieldを減らしていない。
- 同-all-scalars-result.json/all-scalars.logは2026-11-06T23:42:32.967758Z returncode0。独立Nativeと実際のRegex APIで全1,112,064 Unicode scalar・3,336,192所属が完全一致。lower1,411、upper1,393、nonprint102が一致し、Rust側は各一致の範囲とgroup0も全件検査した。Nativeの単一文字に対するアンカー付きPOSIX式の観測であり、Cデータから同じ期待値を再計算しただけのテストではない。artifactはtarget/posix-unicode-differential.json。CIへposix-driverのbuildと全scalar比較を追加した。完走後にログの末尾表記をNative所属とRust範囲/group0の区別が明確になるよう直したが、入力/検査/実装は変えていない。
- 同-checks-result.json/checks.logは2026-11-06T23:45:29.854701Z returncode0。変更rv-regex95、fmt、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests809/ignore0、全feature build、既存driverと新posix-driverのbuild、生成データの--check、ci.shのsh -nが成功。
- 同-native-result.json/native.logは2026-11-06T23:47:25.210034Z returncode0。既存2,569件を先頭へ保ち、全12 POSIX/Unicode/肯定否定/5 magic、case指定/ignorecase/smartcaseと後方参照/前後アサーションの5,760件を加え、8,329件が全範囲/全10capture/error一致。現在scriptの全入力とartifactの入力が同じこと、旧2,569入力の維持もプログラムで検査した。
- 同-regressions-result.json/regressions.logは2026-11-06T23:51:21.564939Z returncode0。構成4,178/制御12,030/構文2,045（対応一致1,765/明示拒否280）/regex162/単語境界2,049/ハイライト79/通常検索200/入力119、検索pty11/hlsearch pty1/incsearch pty1と端末復元が成功。通常検索の全43register/71mark/元ファイルbytes、入力比較の全文/cursor/保存pattern/command/全文styleを維持する。明示拒否はNative一致へ数えない。
- Parser fuzz session56887は同じプロセスで実行を維持しており、終了前なので成功としない。開始manifestから変わった既存Rust sourceはEmitterを含むlib.rsだけで、新posix.rsもparseからは呼ばない。ast.rs、composition.rsのjoins/arabic_pair、core文字表とfuzz targetは開始時のまま。全source一致/エンジンfuzzの証拠とは扱わない。
- 別のcasefold監査32件は3不一致（/tmp/rust-vim-casefold-before.log、target/regex-casefold-probe.json）。[a-z]\cはNativeでKelvin記号/long sへ一致しないがRustは一致する。U+1C89\cもNativeでU+1C8Aへ一致しない一方Rustは一致する。POSIXのNamed所属とは別の既存不具合なので、今回の成功で閉じず次の修正対象にする。意図的差異/未対応ラベル/人の確認待ちへ移さない。
- 最新cloneの全CI/最新release性能/最終条件は未達。M3の他残件・M4/M5も保持し、人の確認待ちは5件のまま、goal active/PARTIAL。
- Rust4ファイルを変更crate/全workspace/全scalar/Native/pty、Python3ファイルを--check/全scalar/8,329件、ci.shの追加build/比較を個別実行とsh -n、文書3ファイルをコードと実測へ照合した。11変更ファイルのhash、terminal結果、維持した2,569入力、全scalarの集合一致と未解決casefold3件を/tmp/rust-vim-posix-unicode-audit.jsonへ保存する。依存/core/engine変更/実NUL byte/追加TODO/FIXME/DEFERREDなし、git diff --check成功。生成されたPython cacheだけを除去し、fuzzのseeds/corpus/artifactsは維持する。

## 固定casefold・ASCIIクラス・smartcase（2026-11-07）

- 前turnは17bae66でPOSIXのUnicode所属をコミット/全scalar検証したprogress。作業指示/最新記録を再読し、coding-debug/plan/implementでcasefoldの3反例から修正を進めた。先行2単体が失敗（/tmp/rust-vim-casefold-tests-before.log）、追加の後方参照/smartcaseも含む4単体がすべて失敗（同-all-tests-before.log）。独立32ケースの3不一致と、追加10ケースの4不一致が根拠。
- 固定Cは認識された組み込みクラスをASCIIで扱い、一般literal/collectionのChar/RangeはMB_CASEFOLDの同値で比較する。foldCaseから1,414変換/1,384同値類を生成し、literalをNative同値類の局所case無効クラスへ、一般collectionを元の所属と交差する同値類へ展開する。組み込みと認識されたクラスはASCIIメンバーだけを足す。Namedは別に追加する既存規則を保つ。固定CのSHAと生成器--checkを残す。
- 後方参照はfancyの候補をNative foldで再検査する。同byte長の各Native同値類をfancyが比較できることも単体で確認した。k/K、s/ſ、ß/ẞのbyte長が異なる1文字参照はNativeも不成立だった。固定cstrncmp/utf_strnicmpとfancyのbyte長制約を維持し、文字列を正規化してその制約を消す案は採らない。異なるbyte長を2文字で相殺する4ケースはNativeと一致（同-mixed.log）。
- smartcaseの大文字判定はRustのis_uppercaseではtitlecase/新しいUnicodeに差が出る。POSIX生成器へNative upperの601区間と純粋な二分探索を追加し、Lexerの4か所から使う。前Parser fuzzの終了後に変更した。元の32ケースと追加10ケースはどちらも不一致0（同-native-after.log/同-paths-after.log）。生成器--checkの初回は追加関数のrustfmt改行と不一致になったが、出力行を直してcanonical一致を回復した。データ/検査を弱めていない。
- /tmp/rust-vim-casefold-checks-result.json/checks.logは2026-11-07T00:17:54.565711Z returncode0。rv-regex100、fmt、全target/allfeature clippy -D warnings、workspace/allfeature tests814/ignore0、全feature build、既存/posix driver build、両生成器--checkとci.shのsh -nが成功。ただし次の内部照合式の改善前の結果なので、最終検査を別に実行する。
- 同-all-scalars-result.json/all-scalars.logは00:17:56.658257Z returncode0。独立Nativeと実際のRegex APIで全1,112,064 scalar/3,336,192 POSIX所属が一致。今回は単一文字をparseしたhas_uppercaseもNative upperに全件照合し、一致時の範囲/group0も検査した。後方参照用式の変更はこの比較経路では使わず、パーサ/クラスの実装とデータは以降変えていない。
- 前Parser fuzz session56887は2026-11-07T00:00:53.948804Z status passed/returncode0、1,801秒・5,390,141回、wall1811.927秒、artifact0/corpus9,857で終了。対象ast.rs/composition.rs/core文字表のhash不変を確認し、result/run.logを/tmp/rust-vim-window-fuzz-complete-result.json/run.logへ保存した。Emitter等の全source一致とは扱わない。今回のLexer変更後のfuzzはsession63308、開始00:20:30.954017Z、child2747331で実行中。終了前なので成功へ数えない。
- 既存8,329件を保ち、旧3反例/追加10診断、全1,384同値類の全member pairをclass/literal/参照で、ASCII認識/一般range/否定/5 magic/case指定で検査する28,747件へ拡張。最初の同-native-result.json（session81695）は実行を維持していたが、実際の2文字参照10件に3.559秒かかることが分かった。分離測定ではcompile5.537ms/find340.915ms（同-profile-before.log）。旧lookup全体のcaseフラグが全Unicodeのprefixへも適用されるのが原因だった。
- 一時テストで同じcapture再現式のcaseフラグをbackrefだけへ限定すると、compile1.014ms、match66.814µs、6万文字もcompile356µs/match8.243ms（同-scoped-original-profile.log）。比較する2範囲を複製する案も試したが、既存式のcaseスコープだけを狭めれば本文/capture/byte長を変えずに済むため採らない。一時profile用Rustファイルは除去し、通常の大きい参照テストを維持した。
- 既存式のcaseフラグだけをbackrefへ限定し、rv-regex100件が成功（同-scoped-tests.log）。実際のdriverでも同じ10件が0.170秒へ短縮した。旧版Native比較は/tmp/rust-vim-casefold-native-superseded.jsonへ理由/時刻/対象PIDを記録し、script2737208とそのregex-driver2752089をcmdline確認の上でSIGTERMにした。同-native-result.jsonは00:34:26.507431Z returncode -15/session81695 exit241で終了を確認し、成功とは数えない。観測timeoutによる再開ではなく、測定で改善した実装を全同一入力で再検証するためである。
- 最終検証は同-final-checks-result.json（session8345）、同-final-native-result.json（session51410、全28,747件）、同-final-regressions-result.json（session85965）で実行中。ケース/field/150件batch/60秒の制限を変えていない。非線形比較器へ1,500件ごとの進捗出力だけを追加した。
- M3の未対応構文監査/他残件・M4/M5・最新clone全条件は未達。人の確認待ちは5件のまま、goal active/PARTIAL。

- 全28,747件の同-final-native-result.jsonは00:37:47.589696Z returncode1、49不一致で終了。成功とは扱わない。元artifactを/tmp/rust-vim-casefold-49-before.jsonへ保存した。全てbare literalのcase無視で、追加32/10診断だけでは見つからなかった別経路である。最終既存比較同-final-regressions-result.jsonは00:38:47.991881Z returncode0で、元の全Native/ptyが成功した。
- 独立matchstrpos/searchpos/strpart byte観測により、Native find_match_textは先頭だけパターンのbyte長を使い、ß\c対ẞは0..2/bytes[e1,ba]、ſ\c対Sは0..2/capture1 byteだった。従来比較器はJSON化された不正byteをUTF-8へ再エンコードして終端を求め、前者を誤って0..4としていた。比較を弱めず、Nativeの生byte・実byte長・一致するstring APIの終端を併せて採取し、Rust側にも全10捕捉のbyte列比較を加えた。元の28,747入力は保つ。
- Ã対Ãの2不一致は別要因。インストール済みUbuntu 2:8.2.3995-1ubuntu2.36のCVE-2022-2581.patchはcstrchrへuc!=*p条件を加え、U+00C3の正しいUTF-8まで拒否する。元の固定8.2.3995ソース/ビルドでは一致することを独立観測した。Dockerfileで固定したパッチ1..3995を正とし、追加Ubuntuパッチの不具合を本体へ移植しない。比較器はRV_REGEX_VIMで実行ファイルを指定でき、実際のversion/pathをartifactへ保存する。今回の同-literal-native-result.jsonは、既存の固定8.2.3995 normalビルドを指定して全同一入力を実行中。Ubuntu側の49失敗は履歴へ残し、成功へ読み替えない。
- 先行literal_fast_path_preserves_native_byte_endsはß/ẞの0..3対0..2でexit101。専用literal高速走査は既存ロープのchunk上で動き、ASCII先頭候補のbyte比較、先頭のパターン幅、後続の入力幅、終端の構成文字条件を固定Cへ合わせる。不完全なUTF-8範囲の捕捉はMatch::captureで既存ByteTextへ取り出し、バッファUTF-8/編集の境界検査を保つ。next_startはscalar境界/次行へ進み、ハイライトと通常検索から使う。追加の捕捉byte/連続ハイライト単体も成功した。実装後の変更crate全体も成功、最終workspace/Native/通常検索は終了後に確定する。
- Lexer変更後のParser fuzz session63308は00:50:42.768524Z status passed/returncode0、1,801秒・7,346,353回、wall1811.786秒、peakRSS667MB、artifact0/corpus14,687で終了した。ast.rs/posix.rsとcore文字表のhash不変を確認し、同-parser-fuzz-complete-result.json/run.logへ保存した。Emitter/後方参照/今回のliteral実行経路は開始時manifestと異なり、このParser fuzzをそれらの実行証拠にはしない。

- 固定normalビルドでの全28,747比較（同-literal-native-result.json）は00:57:32.456860Z returncode1、65不一致で終了した。全65件がArabicで、literal/casefoldの残りは一致。versionの-arabicとfeature.hのFEAT_BIG条件により、従来Dockerfileのnormal設定が設計/既存コーパスのArabic結合要件を満たしていなかったと判明した。失敗artifactは同-literal-normal-before.jsonへ保存し、成功へ数えない。Dockerfileの固定tag/SHAは変えず機能だけbigへ変更した。固定ソースを一時領域で同じbig/--with-xへbuildした同-reference-build-result.jsonは00:58:43.249798Z returncode0、version patches1..3995/+arabic/+clipboard/+X11を確認済み。非線形比較器も+arabicを事前検査し、欠けた参照で誤った判定をしない。
- 通常検索の追加24件を含む最初の同-literal-search-result.jsonはcase205のſ\c/eで不一致になった。行外終端を捕捉末尾へ丸めて検索順位を決めていたためで、固定search.cは同じ行のendpos.col-1で比較する。行内捕捉と報告列を区別すると、追加24件は同-literal-search-extra-result.jsonで00:57:13.026904Z returncode0。元200件を削らず、全224件と既存Native/ptyを改めて比較する。
- 元の全28,747件を先頭に保ち、6種類のbyte幅不一致/7入力形/3tail/5 magic/3case指定の1,890件を足し、全30,637件へ拡張した。生byteを含む全10捕捉/範囲/errorを比較する。固定bigの同-complete-native-result.json（session67815）と同-fixed-regressions-result.json（session71770）、ローカル追加パッチ側の同-literal-regressions-result.json（session78412）、最終検査同-literal-complete-checks-result.json（session95493）を実行中。直近の同-literal-final-checks-result.jsonは00:56:00.972034Z returncode0だが、検索/eの後続修正を含まない。

- 最終同-literal-complete-checks-result.jsonは00:59:26.800684Z returncode0。rv-regex103、fmt、workspace/all-targets/all-features clippy -D warnings、workspace/all-features tests817/ignore0、全feature build、各driver build、両生成器--check、ci.shのsh -nが成功した。以降のRust変更はMatchのdocコメントだけで、cargo fmt --all --checkも再確認した。
- 同-complete-native-result.jsonは01:02:22.430975Z returncode0。固定Vim8.2.3995 bigで全30,637件が範囲/全10capture/errorに加え全捕捉の生byteも一致。元8,329件と拡張前28,747件を先頭へ保つ。現在scriptとartifactの全入力も照合する。同-fixed-all-scalars-result.jsonは01:02:15.532704Z returncode0で、同じ固定bigの全1,112,064 scalar/3,336,192 POSIX所属、Rust範囲/group0とparseのhas_uppercaseも一致した。
- 追加パッチ付きローカルの同-literal-regressions-result.jsonは01:03:05.712576Z returncode0。構成4,178/制御12,030/構文2,045（対応一致1,765/明示拒否280）/regex162/単語境界2,049/ハイライト79/通常検索224/入力119、検索pty11/hlsearch pty1/incsearch pty1と端末復元が成功。通常検索は全43register/71mark/元ファイルbytesを維持する。
- 固定bigの同-fixed-regressions-result.jsonは01:03:19.513412Z returncode1。構成/制御/構文/regex/単語/ハイライト/通常検索224は全件成功したが、incsearch119件の比較は33不一致。全入力と全fieldを同-fixed-incsearch-before.jsonへ保存した。今回変更していないpreviewの既存問題で、29件cursorのみ、3件cursor+painted、1件paintedのみだった。固定ex_getln.cがmatch_endへ動かす位置と、現preview_searchがnormal_search_positionへ丸める位置が異なる。失敗を未対応/意図的差異へ移さず、次の作業に保持する。wrapper停止後のpty3コマンドはこの固定wrapperでは未実行であり、ローカル成功だけを記録する。
- 同-docker-build-result.jsonは01:02:41.734065Z returncode0、rust-vim-casefold-ci image SHA256=76b6868bb255ee44cf0b24465b741d0a8c39287a8b35eb3f1d48b4a6eef61652。Dockerfileのbig構成が実際にbuildできた。同-docker-reference-check-result.jsonは01:03:20.113904Z returncode0。networkなしのcontainerでpatches1..3995/+arabic/+clipboard/+X11を検査し、Ã一致/ß対ẞの生byte終端/k対Kelvin不一致/dotのArabic結合を独立観測した。これはDocker全CIや最新cloneの最終条件の代用ではない。

- 変更の監査では、全30,637入力のartifact一致と旧8,329/28,747入力の先頭維持をプログラムで確認した。Rust各ファイルは変更crate/817 workspace/Native/全scalar/捕捉byte/ハイライト/検索の該当証拠へ、生成器は--checkへ、Dockerfileは実build/container観測へ対応させる。固定incsearch33不一致は別の未解決項目として全件保持する。依存/core変更/追加TODO/FIXME/DEFERRED/ignore/allow抑制なし、git diff --check成功。生成Python cacheと一時NFA debugログだけを一時領域へ整理し、fuzzのseeds/corpus/artifactsを残した。23変更ファイルのhashとterminal結果を/tmp/rust-vim-casefold-audit.jsonへ保存する。最新cloneの全CI/リリース条件は未達、人の確認待ちは5件のまま、今回もprogress/goal active/PARTIAL。


## 固定基準のincsearch終端・空一致・byte幅（2026-11-07）

- 前turnはe88265cでcasefold/literal byte終端/基準bigをコミットしたprogress。作業指示と現在/末尾の記録を再読し、coding-debug/implementで固定incsearch33反例へ戻った。ゴール全体と人の確認待ち5件を保ち、質問/外部送信/agent委譲なしで進める。
- 先行同-incsearch-tests-before-result.jsonは01:08:23.474932Z returncode101。固定Vimの行末位置へ既存3期待値を訂正し、Unicodeの行末/確定/取消を追加すると4テストが失敗した。固定ex_getln.cはmatch_endの行末を保持し、RustはNormal用の正規化で1文字戻していた。プレビュー開始/終端のNormal補正を除くと、同-incsearch-tests-after-result.jsonが01:08:35.716324Z returncode0、保存済み同一119入力/全fieldの比較も不一致0となった。
- 独立固定Native4観測（/tmp/rust-vim-fixed-incsearch-partial-native-observed.json）で、ß\c対ẞのプレビュー終端はUTF-8途中、ſ/K対ASCIIの行外終端は表示cursorだけ行末に制限されることを確認した。先行同-incsearch-byte-tests-before-result.jsonは01:10:24.187963Z returncode101で旧byte_to_posのpanicを再現。同期検索の内部結果へ実捕捉と報告終端を分けて持たせると、入力/確定/取消を含む単体が成功した（同-incsearch-byte-tests-after-result.json）。本文UTF-8/Transaction検査は維持し、入力中のpreview位置だけの例外を設計へ記録した。
- 元119件を先頭へ保ち、4 byte幅ケースの入力/Enter/Escape/Ctrl-C/e/e確定の24件を追加した143件を比較。同-incsearch-native-result.jsonは01:13:01.770629Z returncode1、6不一致（/tmp/rust-vim-incsearch-byte-after-first.json）。/eではNativeが開始文字の全byte幅をextra_colへ使うため、raw終端を単純に現在位置+1へ比べる実装が誤っていた。先行同-incsearch-offset-tests-before-result.jsonは01:14:43.399717Z returncode101。開始文字幅で比較すると同-incsearch-offset-tests-after-result.jsonは01:15:00.478971Z returncode0となった。
- 結合文字のpainted差はdriver側でchar_indicesを別セルとして読んでいたためだった。Native split(,'\zs')は構成文字を含む書記素を返す。Rust driverも同じ書記素とFrameの表示スタイルを読み、旧入力と全byteの比較を維持する。最新版driverと保存済み143 Native観測は/tmp/rust-vim-incsearch-byte-after-second.jsonで不一致0。Live最終検証は別途行う。
- UTF-8途中のpreview位置でindexed rendererが字形の次へスクロールすることも先行単体で再現した。同-incsearch-view-before-result.jsonは01:16:36.562573Z returncode101（折り返し境界でtop_screen_row1対0）。描画と索引計測だけbyteを含む書記素へ写し、表示cursorの報告値自体を変えない。同-incsearch-view-after-result.jsonは01:16:48.326358Z returncode0でrv-viewの検索表示6件が成功。元の本文/編集位置は維持する。
- 同-incsearch-checks-result.jsonは01:12:42.266887Z returncode0だったが、後続の/e/driver/表示修正を含まない。最終同-incsearch-complete-checks-result.json（session72487）を変更crateと全workspace/fmt/clippy/buildで実行中。追加の通常検索24件を元224件へ足した248件、入力143件、既存ハイライト79/pty13も固定基準で実行し、終了後に確定する。M3他残件/M4/M5/最新clone全条件は未達、goal active/PARTIAL。

- 同-incsearch-complete-checks-result.jsonは01:17:44.601883Z returncode0。変更engine/view、fmt、workspace/all-targets/all-features clippy -D warnings、workspace/all-features 821 tests/ignore0、全feature build、各driver build、ci.shのsh -nが成功。最終固定Native/ptyはsession42068（同-incsearch-complete-native-result.json）で継続しており、終了前に成功へ数えない。
- 次の正規表現監査を独立read-onlyで進め、/tmp/rust-vim-regstart-probe.jsonの60入力で先頭候補最適化の不一致を再現した（同-regstart-probe-result.json、01:19:20.464947Z returncode1）。bare literalではなく捕捉/反復/選択肢で、\(k\)\c対Kelvin等がRustだけで一致する。不一致は22件。固定nfa_get_regstart/cstrchrと既存NFAの先頭候補条件を次に切り分ける。今回のincsearch修正で正規表現全体を完了とは扱わず、元入力/全捕捉byte/errorを残す。

- 同-incsearch-complete-native-result.jsonは01:19:41.461454Z returncode1。通常検索の追加case227（日日、/日/e+1後nN）で、cursorは一致したが前位置マークが異なった。固定nv_next/normal_searchは同位置の成功を2回実行し、その都度setpcmarkする。一方Rustは最後だけcommitしていた。先行同-incsearch-marks-before-result.jsonが01:21:05.352124Z returncode101、初回成功のマーク更新を残すと同-incsearch-marks-after-result.jsonは01:21:11.590767Z returncode0。失敗入力/全fieldは/tmp/rust-vim-incsearch-offset-marks-before.jsonへ保持した。
- 追加通常検索24件の同-incsearch-search-extra-result.jsonは01:21:34.953448Z returncode1で、結合文字付き/e+1のcursor差を再現した。固定inc/incl/declとutfc_ptr2lenでは構成文字をまとめて進むが、Rustのoffsetはchar_indicesで分けていた。先行同-incsearch-compose-offset-before-result.jsonは01:23:17.292067Z returncode101。既定カーソルと同じ書記素単位でoffsetを進め、開始文字幅も構成文字を含めて比較すると同-incsearch-compose-offset-after-result.jsonは01:23:26.014251Z returncode0。元24件を同-incsearch-search-extra-final-result.jsonで再検証した。最終の検査/248通常検索/143入力/79表示/pty13は後続の同-incsearch-verified-checks-result.jsonと同-incsearch-final-native-result.jsonを正とする。

- 同-incsearch-search-extra-final-result.jsonは01:23:52.539408Z returncode0で追加通常検索24件が全state/元file bytes一致。最終同-incsearch-verified-checks-result.jsonは01:24:19.250519Z returncode0、変更engine/view、fmt、全target/allfeature clippy -D warnings、workspace823 tests/ignore0、全feature/driver build、ci.sh sh -n成功。以降のRust変更はSearchPreviewMatchのdocコメントだけで、fmtを再確認する。元の通常224/入力119が現在248/143の先頭へ同じ順序/入力で残ることもプログラムで検査した。

- 最終同-incsearch-final-native-result.jsonは01:27:37.879384Z returncode0。固定Vim8.2.3995 bigで通常検索248（全文/cursor/全43register/71mark/元file bytes）、入力143（pending/commit/cancel/全文/cursor/保存pattern/command/全byte style）、ハイライト79、検索pty11/hlsearch pty1/incsearch pty1と端末復元が成功した。元の33反例と追加byte終端/offset/マークのケースを除いていない。入力143のartifactは実際の参照version/pathも保存する。通常検索/入力の既存224/119を同じ先頭に保つことも照合した。
- 今回の変更はengineの内部検索結果/preview/offset/マーク、viewの表示位置変換、driverと差分script、先行単体、文書。変更crateと823 workspace、固定Native/ptyを該当ファイルの証拠へ対応させる。rv-regex/core/依存/Parserは変更しておらず、この修正でParser fuzzや正規表現30,637の全source一致を新たに主張しない。次の先頭候補22反例は別の未解決項目へ保持する。最新clone全CI/リリース検証は未達、人の確認待ちは5件のまま、今回もprogress/goal active/PARTIAL。
- 14変更ファイルを変更crate/全workspace/固定Native/pty、または文書の実測照合へ対応させた。元224/119入力の維持と現在143入力のartifact一致、全field等価を監査し、/tmp/rust-vim-incsearch-audit.jsonへterminal結果とsource hashを保存した。依存/core/regex/Parser変更、追加TODO/FIXME/DEFERRED/ignore/allow抑制なし、git diff --check成功。生成Python cacheだけを除去し、fuzz corpus/seeds/artifactsは維持した。次のregstart22反例とM3〜M5/最終clone条件は開いたまま、goal active/PARTIAL。


## NFAの先頭候補と進行中の状態（2026-11-07）

- 前turnは01197d3でincsearch/offset/前位置マークをコミットしたprogress。作業指示と現在/末尾の記録を再読し、coding-debug/plan/implementで先頭候補60件/22不一致へ進んだ。全体ゴール/人の確認待ち5件を維持し、質問/外部送信/agent委譲なしで進める。
- 固定nfa_get_regstartはzero-widthの一部と開きgroupを通過し、閉じgroupで止まり、split深さ4まで同じ先頭を探す。cstrchrはASCII先頭をbyteで比較するが、NFAのnextlistに状態がある場合はfold比較で開始状態を足す。先行同-regstart-tests-before-result.jsonは01:36:39.576106Z returncode101（4単体中3失敗）。fold同値類を狭めず、必要なASCII同値類の候補条件を既存NFAへ保持する方針にした。
- 最初の同-regstart-tests-after-result.jsonは01:38:01.019783Z returncode101でkKYの正しい一致を失った。Scalar guardが次のX/Yを先行検査して空にする一方、Nativeは評価前の状態をnextlistへ残すため。生存情報を別に残すと同-regstart-live-after-result.jsonは01:39:24.802909Z returncode0。元の22不一致は同-regstart-probe-after-result.jsonで01:41:20.489819Z returncode0、追加9経路も同-regstart-paths-after-result.jsonで01:41:20.767231Z returncode0。beforeの22観測は旧同-regstart-probe.logから全fieldを/tmp/rust-vim-regstart-22-before-from-log.jsonへ保存した。再実行helperは同じtemp artifactを上書きしたため、beforeの証拠はこの旧ログと抽出22件を使い、after artifactをbeforeとして扱わない。
- Scalar以外にも後方参照/アサーションが評価前キューへ入る。独立4例は同-regstart-pending-before-result.jsonが01:43:16.308151Z returncode1、先行単体も同-regstart-pending-tests-before-result.jsonが01:43:32.319988Z returncode101。対象guardの生存位置も保持すると、同-regstart-pending-tests-after-result.jsonは01:43:33.415253Z returncode0。親だけへ条件を設定し、子アサーションの探索を初期byte lookupで狭めない。
- 状態の生存位置は同じ行だけで判定する。元の開始位置からNFAを実行し、先行する不成立途中の状態をprefilterで捨てない。clen/捕捉/branchの照合は既存の処理を保つ。Nativeの開閉group/反復/splitの意味をメタデータへ保持し、パーサ/core/依存/同値類データを変更していない。
- 元の30,637入力を先頭へ保ち、旧60/追加9/評価前4と、2同値類・12文脈・18構文・5 magic、大小指定36件を足し、全32,906件へ拡張した。追加2,269件だけの同-regstart-expanded-result.jsonは01:46:11.851095Z returncode0（全範囲/全10capture/生byte/error一致）。入力/fieldを減らしていない。
- 最終同-regstart-complete-checks-result.json（session30914）、同-regstart-complete-native-result.json（session96890、全32,906）、同-regstart-regressions-result.json（session57341、固定bigの既存Native/pty）は実行中。terminalを確認してから確定する。Parser fuzzはparseだけを呼び、今回追加する候補メタデータ/実行は対象外。AST/既存Parser/文字表/fuzz targetは変えていないため、今回の実行経路を過去のParser fuzzで検証したとは扱わない。M3他残件/M4/M5/最新clone全条件は未達、goal active/PARTIAL。

- 同-regstart-complete-checks-result.jsonは01:48:33.639450Z returncode0、同-regstart-complete-native-result.jsonは01:51:09.831862Z returncode0で32,906件が全field一致、同-regstart-regressions-result.jsonは01:52:32.495310Z returncode0で既存Native/ptyが成功した。ただし後続の境界述語の生存情報を含まないので最終の代用にはしない。
- 固定nfa_regmatchの述語一覧へ戻り、行末/単語末/Visualも評価前キューへ入ることを確認した。独立4観測の同-regstart-zero-before-result.jsonは01:52:30.597802Z returncode1で3不一致（/tmp/rust-vim-regstart-zero-before.json）、先行同-regstart-zero-tests-before-result.jsonは01:53:58.300218Z returncode101。公開NFAのLook状態とVisual/MatchEdge guardにも同じ生存情報を持たせると、同-regstart-zero-tests-after-result.jsonは01:54:17.523562Z returncode0。Scalar/参照/アサーションだけで完了とは扱わなかった。
- 元32,906件の後ろへ4観測と、2同値類/5 magic/6文脈/2境界/3 iskeywordの360件を加え、全33,270件へ拡張。追加364件の同-regstart-boundary-after-result.jsonは01:56:48.298421Z returncode0、範囲/全10capture/生byte/errorが一致した。初回のapply_patchはrustfmt後の対象行に一致せず未適用のまま失敗したため、正しい行を読み直して適用した。検査/入力は変更していない。
- 最終同-regstart-final-checks-result.json（session20017）、同-regstart-final-native-result.json（session17853、全33,270）、同-regstart-final-regressions-result.json（session91876）を実行中。以前の成功/失敗を上書きせず別slugへ記録し、端末の終了を確認してから確定する。

- 最終同-regstart-final-checks-result.jsonは01:59:01.161168Z returncode0。変更rv-regex109、fmt、workspace/all-targets/all-features clippy -D warnings、workspace/all-features829 tests/ignore0、全feature/driver build、両生成器--check、ci.sh sh -n成功。最終同-regstart-final-native-result.jsonは02:01:44.586871Z returncode0で、全33,270件が範囲/全10capture/生byte/error一致した。元30,637件と初回拡張32,906件を並べ替えず先頭へ保つ。
- 最終同-regstart-final-regressions-result.jsonは02:03:01.166134Z returncode0。固定bigで構成4,178/制御12,030/構文2,045（対応一致1,765/明示拒否280）/regex162/単語2,049/ハイライト79/通常検索248/入力143、検索pty11/hlsearch pty1/incsearch pty1と端末復元が成功。通常検索の全43register/71mark/元file bytesと、入力の全文/cursor/保存pattern/command/全byte styleを維持した。本文の正規化や期待値への置換、field/入力の除外は追加していない。
- 変更Rust5ファイル（うち新規2）を109 crate/829 workspace/固定Native/pty、Pythonを全入力/全field一致、文書3ファイルをコードと実測へ対応させた。9変更ファイルのhash/terminal/元22反例のbefore→after/30,637と32,906の先頭維持を/tmp/rust-vim-regstart-audit.jsonへ保存した。AST/core/依存/生成データ/fuzz target変更、追加TODO/FIXME/DEFERRED/ignore/allow抑制なし。git diff --check成功。生成Python cacheだけを除去し、fuzzのcorpus/seeds/artifactsを残す。未対応構文監査とM3他残件/M4/M5/最新clone全条件は未達、人の確認待ちは5件のまま、今回もprogress/goal active/PARTIAL。


## 未対応構文と要件別コーパスの監査（2026-11-07）

- 作業指示/現在/次の作業を読み、coding-exploreとcoding-testで固定Nativeの認識する構文をLexer/Parserへ対応させた。対象は未対応をliteralへ近似する経路の有無と、対応表各5件以上/合計100件以上の実測根拠。runtime/Parser/依存/既存の入力は変えず、監査表をdocs/regex-coverage.mdへ残す。全体ゴール/人の確認待ち5件は維持し、質問/外部送信/agent委譲なし。
- 先行同-regex-requirement-gate-before-result.jsonは02:12:19.296916Z returncode1。ラベルなしの入力では全要求の件数0で失敗し、下限を測らずに通らないことを確認した。元33,270件の後ろへ要件別120件を追加し、正常解析の条件も加えた。
- 追加単独120件の同-regex-audit-requirements-result.jsonは02:16:15.950286Z returncode1。a\\+\\@=aが双方エラーとなり、正常な対応の証拠にできないことをゲートが検出した。固定nfa_regpieceはmultiの直後のmultiをE871で拒否する。元入力は未ラベルのエラー検査へ保持し、groupで囲った正常な先読みを加えた。追加121件の同-regex-audit-requirements-after-result.jsonは02:16:45.395840Z returncode0（全field一致、ラベル付き120件は双方エラーなし）。正常解析を数える予測は初回miss、その原因を確認して是正した。
- 同-regex-audit-syntax-result.jsonは02:14:46.152479Z returncode0。元2,045件へ現在位置/mark比較/外部捕捉/大文字の未対応クラス/数値付き後読み100件を加え、計2,145件（対応一致1,765、明示拒否380）が成功。拒否380のうちNativeエラー47、Nativeでエラーなし333であり、380件をNative一致へ含めない。実際の参照path/versionをartifactへ保存する。
- 同-regex-audit-checks-result.jsonは02:15:18.489106Z returncode0。rv-regex109、fmt、全target/allfeature clippy -D warnings、workspace/allfeatures829 tests/ignore0、全feature/driver build、両生成器--check、ci.sh sh -n成功。Rustの実装は変更していない。
- 元33,270/2,045件の入力と順序が先頭に残ることを/tmp/rust-vim-regex-coverage-prefix-audit.jsonへ保存した。全コーパスと最終hashの確認後にチェック項目を確定する。最新clone全CI/リリース検証とM3他残件/M4/M5は未達、goal active/PARTIAL。

- 初回全33,390件の同-regex-audit-nonlinear-result.jsonは02:18:01.261943Z returncode1。全結果はNativeと一致したが、単独検査と同じa\\+\\@=aの正常解析条件で失敗した。新たなruntime反例ではなく同じfixture選定の問題である。全入力を走査した結果と該当全fieldを/tmp/rust-vim-regex-requirements-full-before.jsonへ保持した。修正後全33,391件は別の同-regex-audit-final-native-result.jsonで継続し、観測待ちで再起動しない。

- 最終同-regex-audit-final-native-result.jsonは2026-11-07T02:20:40.744643+00:00 returncode0。全33,391件で範囲/全10capture/生byte/errorが一致し、ラベル付き120件の正常解析と各要求5件以上/合計100件以上が成功した。監査表と入力の根拠を対応させ、未対応構文拒否と正規表現差分コーパスの2項目を完了にした。
- 変更はPython2/文書3ファイル。Rust/runtime/Parser/core/依存/fuzz targetは変更していない。変更scriptは固定Nativeの全入力/全field、文書はコード分岐と実測へ照合する。元33,270/2,045件の先頭維持、正常解析ラベル数、拒否の内訳、terminal結果とsource hashを/tmp/rust-vim-regex-coverage-audit.jsonへ保存する。fmt/clippy/workspace/buildは成功済みで、今回の変更による実行エンジンfuzz/全scalar/ptyの再実行とは扱わない。M3他残件/M4/M5/最新clone全CI・リリース条件は未達、人の確認待ちは5件のまま、今回もprogress/goal active/PARTIAL。

## 置換文字列と:sの実装（2026-11-07、継続中）

- 前turnは0db432fで正規表現の拒否/コーパス監査2項目を完了したprogress。作業指示/現在/次の項目を再読し、coding-plan/implement/testの順で置換へ進む。全体M0〜M5/最終clone条件と人の確認待ち5件を維持し、質問/agent委譲/外部送信なし。
- 既存構造に合わせ、rv-exでrange/区切り/フラグを解釈し、engineの同期APIへ渡す。前回pattern/元replacement/tilde展開済みreplacementをengineで分ける。rv-exへの逆依存を足さず、本文/undo/markもengineの既存Transactionへ統合する。現在の1段階目は行内matchと改行を含むreplacement。複数行match・確認フラグ・前回flagsの再利用・大小文字変換などの残りを、単なるliteralへ近似せず未実装エラーとして保ち、:s全体の完了はまだ主張しない。
- baselineの同-substitute-baseline-result.jsonは02:22:02.757544Z returncode0（rv-engine/rv-ex）。先行同-substitute-before-result.jsonは02:23:00.767554Z returncode101、追加8件が実行未対応で失敗した。固定ex_substitute/vim_regsub_both/regtildeの分岐を読み、/tmp/rust-vim-substitute-semantics.jsonへ実際の本文/cursor/markを観測した。
- 空一致に対する当初の期待XaXbXはNativeでXaXbと判明したため、実装前に独立観測に合わせた。再観測ではa*対abもXb、$ならabXとなる。Nativeのprev_matchcolで直前と同位置の空一致を飛ばし、進めた位置が行末なら再探索しないことを再現する。ほかの入力/捕捉/fieldは除外しない。
- 初回同-substitute-after-result.jsonは02:25:51.777248Z returncode0、追加8件成功。ただしNative全state比較114件とworkspace検査は継続中で、成功へ数えない。単独case0は本文/レジスタ/cursorが一致したが変更位置mark(.)が未定義だった。/tmp/rust-vim-substitute-first-case.jsonに全fieldを保持し、全体の終了後に先行単体と修正へ進む。同じバイナリを観測する間はビルドし直さない。

- 同-substitute-native-before-result.jsonは02:27:26.196742Z returncode1、全114件のうち108不一致。case0は変更位置(.)だけが未定義で、ほかはcount-onlyの操作範囲、undo cursor、#区切りと引用したslashの履歴だった。全fieldを/tmp/rust-vim-substitute-native-before.jsonへ保持した。先行同-substitute-marks-before-result.jsonは02:28:09.465276Z returncode101、修正後同-substitute-marks-after-result.jsonは02:28:24.278395Z returncode0。
- 同-substitute-native-after-result.jsonは02:29:14.405817Z returncode0で元114件が全state/元file bytes一致。先行同-substitute-spaces-before-result.jsonは02:29:51.478677Z returncode101、閉じていないreplacementの末尾空白と、collection内の区切りを保つ修正後同-substitute-spaces-after-result.jsonは02:30:04.049645Z returncode0。元のparser/barの入力を除外せず、正常な9捕捉も追加した。
- 追加byte診断44件の最初の実行は、固定Native自体のE43で停止した（同-substitute-bytes-before-result.json）。全件採取に変更した同-substitute-bytes-observe-result.jsonと、raw bytesのroundtrip警告に対して両実装の保存を明示的w!にした同-substitute-bytes-force-result.jsonはともにreturncode1。後者の物理byte差は10件であり、同じNative入力を2回観測すると同じ10件だけNativeの出力byteが変わった。残る34件は保存byteが一致している。E486の正常な不一致では双方元ファイルが保たれるため、Nativeの非0をそれだけでbyte差とする検査は誤りだった。失敗条件を実際の保存byte差へ直し、Native errorは別fieldへ保持した。
- Nativeの不安定10件はcase0〜3/8〜11/17/18。長いUnicode literalのfold一致による行外終端、またはUTF-8途中の終端を置換が使うと、固定find_match_textのパターン幅とex_substituteのcopycol/捕捉コピーが衝突する。実行ごとに異なるbyteが出ることと、一部がE43: Damaged match stringになることを/tmp/rust-vim-substitute-native-instability.jsonへ同一入力/参照binary/source hash付きで保持した。これをRustが一致すべき決定的な期待値とは扱わず、全44入力をscripts/probe-substitute-bytes.pyへ保持して未解決差を非0で報告する。既知の差異へ移さず、通常133件の一致や:s全体の完了へ混ぜない。Nativeのメモリ内容を模倣する変更は加えない。
- 同-substitute-expanded-native-result.jsonは02:36:15.579974Z returncode1。元114件を先頭へ維持した133件のうち、追加の改行→undo→redoだけで前位置と操作開始マークが異なった。全fieldは/tmp/rust-vim-substitute-expanded-before.json。先行単体は最初Keyの綴りをControlと誤ってコンパイル失敗し、実際のKey::Char(control scalar)へ直した同-substitute-redo-test-before-result.jsonは02:37:34.870978Z returncode101で操作開始の差を再現した。
- 通常Textの行履歴へ変えると操作範囲は直ったが、同-substitute-redo-after-result.jsonは02:37:41.671969Z returncode101で前位置が残った。繰り返さずNativeのundo前/undo後/redo後を独立採取した（/tmp/rust-vim-substitute-context-native.json）。u_inssubは元行の前への挿入、u_savesubは残った元行の置換を別々に保存する。一つの行置換として保存するのは等価ではなく、前位置が消されて古い位置へ戻っていた。MarkPolicy::Substituteで実本文の編集とこの行保存順を分けると、同-substitute-redo-metadata-after-result.jsonは02:40:17.979194Z returncode0（core/engine/ex）。中間のdebug表示は除き、単体の入力/assertは維持した。最終Native/全workspace/ptyはこれから確定する。

- 最終同-substitute-verified-checks-result.jsonは02:43:34.732291Z returncode0。fmt、workspace/all-targets/all-features clippy -D warnings、workspace/all-features844 tests/ignore0、全feature/driver build、両生成器--check、ci.sh sh -n成功。変更core/engine/exは同-substitute-redo-metadata-after-result.jsonでも個別に成功済み。新しいMarkPolicyで元のText/Linewise/Moveの分岐を変えず、置換のundo範囲だけを追加した。
- 最終同-substitute-final-native-result.jsonは02:44:51.655395Z returncode0、全133件が全文/cursor/全43register/71mark/元file bytes一致。元114件を先頭に残し、失敗した追加case131も同じ入力で成功した。全133件の両結果をtarget/substitute-differential.jsonへ保持し、scripts/ci.shへ追加した。
- 最終同-substitute-final-pty-result.jsonは02:47:14.936678Z returncode0。元65件と相対名1件を保ち、置換/改行/後続置換/不一致時の保存取消の4件を加えた全70件が、Nativeと実アプリの保存byte/失敗時の後続停止/termios復元で一致。
- 同-substitute-final-byte-probe-result.jsonは02:43:59.727610Z returncode1。改めて全44入力を保持し、34件の実保存byteが一致、同じ10件のNative不安定なbyte差が残った。診断を成功するCIゲートとしては追加しない。明示拒否とNative一致を混同しない規則と同じく、実測の差は差のまま記録する。:s全体と置換文字列のチェックは開いたまま、式置換\=の拒否だけを完了にした。
- 旧同-substitute-regressions-result.jsonは02:42:16.951759Z returncode0で、Ex行操作170/転送194/検索アドレス149/通常検索248/入力143、検索pty11/hlsearch1/incsearch1が成功。ただしこの実行のバイナリは最後の置換undoメタデータ追加前で、変更のない経路の回帰証拠として区別する。最新ソースに対する:sのundo/redoは上の133件と全workspace/70ptyで検証した。
- Ex Parser fuzzは最新の区切り走査へ8seedを加え、既存16seed/既存corpusを維持して再開した。起動2026-11-07T02:45:47.521522Z、固定nightly2026-11-06/cargo-fuzz0.13.2、seed2026110702、ASan/最大16,384 byte/RSS1024MB/要求1800秒。session54980、cargo-fuzz PID2970315/実fuzzer PID2970483をpsでlive確認した。まだ実行中なので通過条件のチェックを再び開き、30分を省略しない。人の確認待ちは既存5件のまま、M3他残件/M4/M5/最新clone全条件は未達、今回もprogress/goal active/PARTIAL。

- 23変更ファイルの対応を監査した。Rust8ファイル（新規3）はcore/engine/exの変更crate・844 workspace・133 Native・70ptyへ、Python2は133状態比較と44byte診断の実測へ、既存pty/ci.shは70ptyと追加コマンドの実測/sh -nへ、seed8は元16件の不変と実行中ASanの入力へ、文書3はコード分岐/terminal/未完了項目へ対応させた。全hash/終了値/元114件の先頭維持/133件の全field/未解決10件/実行中fuzzのsource hashを/tmp/rust-vim-substitute-audit.jsonへ保存した。依存変更、engineのI/O、regex Parser変更、既知差異の追加、ignore/allow/TODO等の抑制なし。生成Python cacheだけを除き、fuzz corpus/seeds/artifactsは保持する。

## 置換フラグと失敗時の履歴（2026-11-07、継続中）

- 前turnはe202ab8で行内置換/置換履歴と133状態/844 workspace/70ptyをコミットしたprogress。作業指示/現在/次を再読し、同じsession54980をpollしてEx fuzzのliveを確認した。外部送信/質問/agent委譲なし、全体M0〜M5/最終clone条件と人の確認待ち5件を維持する。
- 次は前回flagsの再利用とr指定、失敗したコマンドが残すraw replacement/flagsの順序を実装する。先行同-substitute-flags-before-result.jsonは02:53:17.598797Z returncode101。固定Nativeのex_substitute/search_regcompを読み、独立した/tmp/rust-vim-substitute-flags-native-semantics.jsonで4件の最終本文を観測して期待値を照合した。
- 実行中fuzzのバイナリは起動時に固定したe202ab8相当のsourceであり、後から実行状態のコードを変えても再コンパイル/再起動しない。targetが呼ぶparse_line/parse_addressの実装はrv-ex/src/lib.rs、外部呼出しはrv-engine/src/search_pattern.rsの純粋な区切り走査だけであることを読んだ。この2ファイルとtargetを固定し、/tmp/rust-vim-substitute-ex-fuzz-parser-scope.jsonへhash/初回全sourceとe202ab8の一致を保存した。今後変更する置換実行のソースを含む全manifestが最新と一致するという主張はしない。30分の成功判定も対象をパーサに限定し、置換実行のfuzzへ振り替えない。

- 先行4件は同-substitute-flags-after-result.jsonで02:54:26.521957Z returncode0。raw replacementを持つがまだpatternがない状態を保持できるよう、置換patternをOptionへ分けた。prepare APIは末尾検証より前にsource/flagsを保存し、rの選択は保存flagsへ混ぜない。
- 独立した/tmp/rust-vim-substitute-zero-native.jsonでe 0が本文を訪問せずpattern/sourceの状態だけ更新することを確認した。同-substitute-zero-before-result.jsonは02:55:42.874991Z returncode101、空範囲をsuppress_errorの場合だけ受け付けると同-substitute-zero-after-result.jsonは02:56:06.598213Z returncode0。
- 元133入力を先頭に保った最初の190件は同-substitute-flags-native-result.jsonが02:56:32.768253Z returncode1。本文は全件一致し、30件の前位置マークと1件の検索レジスタが異なった。/tmp/rust-vim-substitute-flags-before.jsonへ全fieldを保持した。固定save_re_patのslot同一性とcheck_pcmarkへ照合し、同位置の置換で古い前位置を保つこと、bare:sが新しい検索レジスタを上書きしないことを先行単体へ追加した。同-substitute-repeat-context-before-result.jsonは02:57:41.886195Z returncode101、修正後同-substitute-repeat-context-after-result.jsonは02:58:08.508657Z returncode0（置換21件）。
- 最終同-substitute-flags-final-native-result.jsonは03:00:02.655402Z returncode0。全198件（元133/最初の190を先頭に保持）が全文/cursor/全43register/71mark/元file bytes一致。flagsの組合せ、raw source/flagsを保存した後の失敗、件数0の抑制、rの一時的なpattern選択を足し、元の入力/fieldは除外していない。
- 同-substitute-flags-checks-result.jsonは03:00:11.463114Z returncode0。fmt、全target/allfeature clippy -D warnings、workspace/allfeatures851 tests/ignore0、全feature/driver build、両生成器--check、ci.sh sh -n成功。追加の実端末検査は同-substitute-flags-pty-result.jsonで実行中。終わる前に成功へ数えない。

- 同-substitute-flags-pty-result.jsonは03:04:51.694900Z returncode1。追加したs/日/Y/e 0 | s | wqで、Rustだけがbare:s後の先頭barをreplacementの区切りと誤認し、後続を実行しなかった。待機時間ではなく画面の「置換に余分な引数」から診断した。/tmp/rust-vim-substitute-bar-native.jsonでNativeのs|set nu等が既存:sの実行→後続コマンドになることを独立観測した。
- Parserの既存テストにも、s|a|b||set nuの先頭barをdelimiterとする誤った期待値があった。入力を削除せずparse_nextの空引数/残りa|b||set nuへ直し、範囲内のpattern/replacementにあるbarを保つ他の入力/assertは維持した。これはNativeの先頭bar解釈を修正するもので、未知のappendコマンドをMVPの対応表へ足すものではない。
- 追加単体は最初OptionValueの参照型を誤ってコンパイル失敗し、型を直した後に先頭barの修正だけを旧ソースへ戻して先行失敗を取り直した。同-substitute-bar-functional-before-result.jsonは03:07:37.510351Z returncode101、同-substitute-bar-parser-before-result.jsonは03:07:37.739462Z returncode101。try/finallyで修正版を復元し、履歴/テスト入力を削除しなかった。
- 修正後は別の追加assertが未実装のnumberオプションを前提としていたため失敗した。nu付きの元入力と本文のassertを残し、後続実行のassertは実装済みicを使う追加入力で確認する。置換のbar分割とは別のset/ローカル定義の未完了項目は閉じない。最初の文字列編集がrustfmt後の複数行へ一致しなかったため実ファイルを読んでapply_patchで修正した。同-substitute-bar-complete-unit-result.jsonは03:09:53.176719Z returncode0（Parserと置換）。途中同-substitute-flags-bar-checks-result.jsonはテストの誤ったnu assertでreturncode1となったため、全検査の成功へ流用しない。
- 先頭bar修正はrv-ex/src/lib.rsを変更する。これで現在のparser closureは実行中fuzzのコンパイル元e202ab8と異なるため、進行中の結果を最新parserの成功へ数えない。元のseed24件とcorpusを保ち、bare:sの後続を含むseed24.txt（25番目）を追加した。旧runの完走/失敗を同じhandleで確認した後、修正版で最低30分を再実行する。観測timeoutを理由とした再起動ではない。

- bar修正と正しいtail assertを含む最終同-substitute-flags-verified-checks-result.jsonは03:12:18.244668Z returncode0。fmt、全target/allfeature clippy -D warnings、全workspace、全feature/driver build、両生成器--check、ci.sh sh -nが成功。元198件の後ろへbare:sとbarの6入力を追加した204件、実端末75件を最終ソースで再検証中。前の198件の成功artifactも/tmp/rust-vim-substitute-flags-198-passed.jsonへ保持し、成功/失敗を上書きして隠さない。

- 最終同-substitute-flags-bar-native-result.jsonは03:15:38.021768Z returncode0。全204件が比較対象の全文/cursor/43register/71mark/元file bytesで一致し、元133/190/198入力も同じ順序で先頭へ残る。nuの実装やオプションの値すべてをこの比較で検査したという主張はしない。後続実行の値は実装済みicの単体でも確認し、nuは既存の設定項目に残す。
- 最終同-substitute-flags-bar-pty-result.jsonは03:17:34.976596Z returncode0。元70件にflags再利用、失敗後の保存停止、反転、e 0後のbare:sと保存、count-onlyを追加した全75件が、Nativeと実アプリの保存byte/後続停止/termios復元で一致した。最新ソースの全検査は上の同-flags-verified-checksの853件/ignore0とfmt/clippy/build成功を正とする。
- 旧Ex fuzzは同-substitute-ex-parser-fuzz-result.jsonが03:15:59.939458Z returncode0、実fuzz1,801秒/16,671,552回/elapsed1812.361631秒/RSS474MiB/artifact0/corpus4078/lock不変で完走した。対象sourceはe202相当で、後から変えた置換実行や先頭bar修正とは別の証拠。旧結果JSONとログは/tmp/rust-vim-substitute-flags-ex-fuzz-e202-result.jsonと同-e202-run.logへ保持した。
- 旧runがterminalになった後に修正版の新runを開始した。session91373、固定nightly2026-11-06/cargo-fuzz0.13.2、seed2026110702、ASan/最大16,384 byte/RSS1024MB/要求1800秒。元seed24件とcorpus/artifactを減らさず25番目を加えた。最新parserの30分条件は開いたまま。Native不安定10件、M3他残件/M4/M5/最新clone全CI・リリース条件も未達、人の確認待ちは既存5件のまま、progress/goal active/PARTIAL。

- 10変更ファイルを監査した。Rust5は変更Ex/全853 workspace/204 Native/75ptyへ、Python2は全204入力/75ptyへ、seed1は元24件の不変と新ASan起動へ、文書2はNative分岐/終了値/未完了項目へ対応させた。元133/190/198の先頭維持、各204件の全比較field、誤っていたbar入力とnu付き入力の維持、source hashとterminal結果を/tmp/rust-vim-substitute-flags-audit.jsonへ保存した。監査helper初回はPYTHONPATH不足でimportに失敗し、scriptsを指定して実行した結果で確定した。新しいfuzzのコンパイル元は最新の全source hashと一致し、cargo-fuzz PID3001861/実fuzzer PID3001969のliveを確認した。依存/core/regex変更、既知差異の追加、ignore/allow/TODO等の抑制なし。生成Python cacheだけを除き、fuzz corpus/seeds/artifactsは維持した。


## 複数行置換の走査と末尾改行（2026-11-07、継続中）

- 作業指示/進捗を再読し、前turnの8ebdf66から継続した。固定Vim 8.2.3995 bigのex_substitute/do_joinと独立した37観測を/tmp/rust-vim-substitute-multiline-native-semantics.jsonに保持した。改行を削除した行はgなしでも結合後の残りを再検索する。範囲外まで伸びる一致、zs/zeによる報告範囲、末尾の仮想LFを区別する。fast join（明示patternが\nで空replacement、特定のflagsだけ）の履歴/カーソルは一般の置換と異なるため、今回の一般経路の証拠へ混ぜず未完了として残す。
- 先行cargo test -p rv-ex --test substitute multiline_substitutionはreturncode101で「複数行にまたがる置換は未実装」を再現した。Regexに明示的なfind_in_buffer/capture_in_bufferを追加し、通常find/captureの契約を保った。may_match_newlineで既存の行内置換と分岐する。Matchの報告範囲だけを編集し、元行内の複数一致は同じsnapshotを参照し、行を跨いだら更新した行で再検索する。成長する結合済みprefixは編集/逆編集へ複写しない。
- coreのSubstituteSpanは元のSubstituteの単一行条件を保ち、部分列から末尾行までの置換に対して、改行挿入→元行置換→後続行削除のundo範囲を記録する。削除行の小文字/context markを無効化し、大文字/Visual等は削除開始行へ移す。置換範囲の末尾が0以下になると操作終了markだけを未設定へ戻す。
- 同-substitute-multiline-changed-result.jsonは03:45:57.947426Z returncode0、変更core/regex/engine/exの全feature tests成功。最初の同-substitute-multiline-native-before-result.jsonは03:48:09.871752Z returncode0、元204件を先頭に保った321件が全文/cursor/43register/71mark/元file bytesで一致（undo/redo/countを含む）。結果は/tmp/rust-vim-substitute-multiline-321-passed.jsonへ保持した。
- 追加36件の同-substitute-multiline-boundaries-result.jsonは03:48:18.448385Z returncode1。6件のzs行飛ばしと、仮想EOFより後ろの報告開始位置による範囲外panicを検出した。診断同-boundary-diagnosisは同じ症状を切り分け、単体へ元の入力とassertを追加して03:49頃の先行失敗を確認した。前の通過321件を弱めず、新しい反例を残す。独立した同-multiline-after-eof-native.jsonは仮想EOF後のzsがエラーなく無編集であることを示す。
- 報告開始行へ進んだ後も同じ行から再検索し、結合後の空一致終端を次の検索へ引き継ぐことで、行飛ばし/重複emptyを修正した。Nativeと同じく、検索が成功しても仮想EOF後の報告行は編集しない。修正後同-substitute-multiline-boundaries-after-result.jsonは03:50:17.394994Z returncode0、追加36入力の全field一致。これは単独36件の診断であり、表示上の全357件がこのrunで実行されたとは数えない。
- 同-substitute-multiline-seeded-marks-result.jsonは03:51:14.631808Z returncode0。さらに小文字/大文字/Visual markを設定した追加24入力で全field一致（元357件の後ろへ追加した381件の末尾だけを独立検査）。全381件と最新sourceの全検査/ptyを確定してから最終結果を記す。M3他残件/M4/M5/最新clone全条件は未達、質問/外部送信/agent委譲なし、人の確認待ちは既存5件、goal active/PARTIAL。


- 最終同-substitute-multiline-final-checks-result.jsonは03:52:52.927721Z returncode0。変更crateを含むworkspace/all-features857 tests/ignore0、fmt、all-targets/all-features clippy -D warnings、全feature/driver build、両生成器--check、ci.sh sh -n成功。途中の同-multiline-checks/verified-checksも成功したが、後のempty/範囲外修正と既存Substituteの単一行assert維持を含む、この最後のrunを最新の証拠とする。最初のdriver buildは所属crateをrv-exと誤って指定して失敗し、実際のrust-vim exampleでビルドし直した。
- 最終同-substitute-multiline-381-native-result.jsonは03:56:37.204968Z returncode0。全381件が全文/cursor/全43register/71mark/元file bytesで一致し、元204/321/357入力も同じ順序で先頭に残る。同-substitute-multiline-final-native-result.jsonはその直前の全357件で03:53:18.264633Z returncode0。部分診断の表示件数を全件実行へ読み替えず、正式な381件の全observations/failuresで成功を確定した。
- 最終同-substitute-multiline-final-pty-result.jsonは03:56:44.146484Z returncode0。元75件を保った全79件が、固定Nativeと最新実アプリの保存byte/失敗時の後続停止/termios復元で一致した。追加は結合後の複数行置換、仮想LFの捕捉による空行追加、範囲外終端、件数のみ。先の同-multiline-pty-result.jsonは03:52:05.066032Z成功だが、最後のzs/empty修正前の実行として区別する。
- 11変更ファイルを監査した。全hash/terminal/381全field/321・357の先頭維持/Parser closureを/tmp/rust-vim-substitute-multiline-audit.jsonへ保存した。Rust7は変更crate/857 workspace/381 Native/79ptyへ、Python2は全381入力と79ptyへ、文書2は最終terminal値/Parser closureの一致/未完了の特別join経路へ対応する。Native不安定10件と:s全体/置換文字列のチェックは開いたまま、既知差異の追加やテスト/コーパス削除、ignore/allowによる抑制はない。生成Python cacheだけを除き、fuzz seed/corpus/artifactを保持する。全体M3/M4/M5/最新cloneリリース条件は未達、人の確認待ちは既存5件、goal active/PARTIAL。


## 空置換の改行結合と引数末尾の保持（2026-11-07、継続中）

- 前turnの6a790c6は一般の複数行置換/381 Native/79pty/857 workspaceを実装・コミットできたためprogressと分類した。作業指示と現在/次の作業を再読し、空replacementの特別join経路へ進む。coding-implementの既存core Join/undo予約を再確認した。外部送信/質問/agent委譲なし、M0〜M5の全体目標と既存の人の確認待ち5件を維持する。
- 先行cargo test -p rv-ex --test substitute newline_substitutionは、結合後cursorが(0,2)でなく(0,0)、Parserの引数が末尾空白を失う2件でreturncode101。固定Nativeのex_substituteがflags処理前に特別joinへ入る条件と、do_joinのundo保存/mark_col_adjust/最後の結合列を再読した。末尾空白を足すと一般経路になるので、Parserは閉じたfieldsも含めて:sの生の末尾を保持する。元のParser入力を残して、4つの期待値だけを空白保持へ直した。
- Engineは既存MarkPolicy::Joinで各改行だけを削除し、全対象行のundo範囲を先に予約する。操作開始は元の先頭行長、操作終了は結合後の行長、cursorは最後の結合列、変更markは削除開始行とする。直前flagsと展開済みreplacementを保ち、raw replacementと置換pattern/検索patternだけを更新する。対象が1行で結合がなくても履歴の更新は残す。
- 最初の実装で存在しないclamp_cursor/prev_boundaryを呼んでコンパイルに失敗した。Lineの実APIを読み直し、previous_boundaryで行末NULのcursorを補正した。先行テスト2件は成功。変更crate全検査の同-substitute-join-changed-result.jsonは03:59:18.389534Z returncode101で、残っていたbang delimiterのParser期待値に末尾空白がなかった。元入力は維持して直した。同-substitute-join-unit-result.jsonは03:59:40.382213Z returncode0（engine/ex全feature）。
- 同-substitute-join-checks-result.jsonは04:00:11.965293Z returncode0。fmt、workspace/all-targets/all-features clippy -D warnings、workspace/all-features859 tests/ignore0、全feature/driver build、両生成器--check、ci.sh sh -n成功。Nativeは元381件を先頭に保ち、特別join/一般経路/flagsとtilde履歴/列の差を追加し606件へ拡張中。部分検査は全件の証拠へ混ぜず、正式な全606件の終了後に数える。
- Parserの末尾保持はrv-ex/src/lib.rsを変えるため、旧1,801秒/17,291,594回は変更前の証拠として保持する。元25seedと既存corpus/artifactを減らさず、seed25.txt（26番目）を追加して新runを開始した。recorder同-substitute-join-ex-parser-fuzz-result.json、session56703、cargo-fuzz PID3062240/実fuzzer PID3064288をpsでlive確認。固定nightly-2026-11-06/cargo-fuzz0.13.2、ASan/seed2026110702/max16,384 byte/RSS1024MB/要求1800秒。最新parserの通過条件は開き、まだ成功を数えない。観測timeoutでは再起動しない。

- 結合条件を追加監査し、空白なしのbar/commentもNativeでは特別joinを選ばないことをex_cmds.h（EX_TRLBARなし）/ex_substituteへ照合した。先行a_bar_or_commentテストはcursor(0,2)と(0,0)の差でreturncode101。ParsedCommandへ引数を分離した終端文字を保持し、bar/commentがある場合は一般経路を選ぶ。パーサの引数や残りのコマンド本文へ疑似文字を混ぜない。修正後単体/Parser16件が成功、終端付き24入力の独立Native検査同-substitute-join-terminators-result.jsonも04:03:22.600208Z returncode0。これは追加24件の検査であり、表示の630件全部をそのrunで実行したとは数えない。
- 終端文字の追加は実行中fuzzのコンパイル後にrv-ex/src/lib.rsを変えた。session56703/実fuzzer PID3064288のliveを再確認し、終了前に止めたり再起動したりしない。このrunは末尾保持版までのParserの証拠で、最新の終端保持版の成功には数えない。seed26.txt（27番目）も追加し、現在runがterminalになった後、元のcorpus/seeds/artifactsを維持して終端保持版で最低30分を再実行する。通過条件は開いたまま。

- 結合先のない最終行を、長い行の列から指定する2入力ではcursorがNative [2,1]に対してRust [2,2]/[2,4]となった。同-substitute-join-noop-column-result.jsonは04:04:20.211492Z returncode1、全fieldを/tmp/rust-vim-substitute-join-noop-column-before.jsonへ保持した。先行a_join_with_no_following単体もreturncode101で再現。結合なしでも行末NULへ置かず直前の文字へ補正すると、同-noop-column-after-result.jsonは04:05:30.459340Z returncode0。同じ入力を正式なコーパス末尾へ追加して全632件にした。
- 初回全579件の同-substitute-join-native-before-result.jsonは04:03:57.477842Z returncode0。ただし実行中に終端文字の保持を追加してdriverをビルドし直したため、このrunの全ソース不変を主張しない。579件の入力は終端文字の追加で挙動が変わる24件を含まないが、厳密な最終証拠は修正済みソースを固定した全632件へ委ねる。元381件とこの579件の結果も/tmp/rust-vim-substitute-join-original-381.jsonと同-579-passed.jsonへ保持した。
- 同-substitute-join-pty-result.jsonは04:03:58.760186Z returncode0で元79件と追加3件の82ptyが成功。終端/結合なし補正前の実行なので、最新ソースの同-final-ptyで再確認中。途中同-join-verified-checks-result.jsonも04:03:43.046859Z成功だが、最後の結合なし補正を含む同-final-checksを最終の証拠にする。

- 最終同-substitute-join-final-unit-result.jsonは04:04:54.662720Z returncode0（変更engine/ex全feature）。同-substitute-join-final-checks-result.jsonは04:05:24.569421Z returncode0、workspace/all-features861 tests/ignore0、fmt、workspace/all-targets/all-features clippy -D warnings、全feature/driver build、両生成器--check、ci.sh sh -n成功。終端文字と結合なしの列補正を含む最新ソースの証拠として確定する。
- 最終同-substitute-join-final-native-result.jsonは04:10:02.805085Z returncode0。ソース固定後の全632件が全文/cursor/43register/71mark/元file bytes一致し、元381/579入力を同順序で先頭に維持した。終端を追加した24件や結合なし2件を含み、途中の部分検査やdriver混在runへ依存せず成功を確定する。最終同-substitute-join-final-pty-result.jsonも04:09:27.671867Z returncode0。元79件を残した全82件が、固定Nativeと最新実アプリの保存byte/後続停止/termios復元で一致した。
- 11変更ファイルを監査した。Rust5は変更crate/861 workspace/632 Native/82ptyへ、Python2は全632入力と82ptyへ、seed2は元25件の不変と現在run/次のrunの入力へ、文書2は最終terminal値と未達の最新版Parser fuzzへ対応する。全hash/terminal/全632件のfield/381・579の先頭維持/旧seed不変/現在fuzzerのliveとコンパイル元の差を/tmp/rust-vim-substitute-join-audit.jsonへ保存した。依存/core/Regex Parser変更、既知差異の追加、ignore/allowによる抑制や元の入力・fieldの削除はない。生成Python cacheだけを除き、fuzz seeds/corpus/artifactsを保持する。最新Parserの30分条件、:s残件とM3他/M4/M5/最新clone全リリース条件は未達、人の確認待ちは既存5件、goal active/PARTIAL。


## 置換の大小文字変換と固定Unicode表（2026-11-07、継続中）

- 前turnはd4e5cd0で特別join/632 Native/82pty/861 workspaceを実装・コミットしたためprogressと分類した。作業指示/現在/次を再読し、同じsession56703のfuzz継続と実fuzzer PID3064288のliveを確認した。今回の実装はParser closureを変えず、Engineの置換実行へu/U/l/L/e/Eを加える。全体M0〜M5/リリース条件、人の確認待ち5件を維持し、質問/外部送信/agent委譲なし。
- 先行replacement_case_controlsテストはreturncode101で「置換内の大小文字変換は未対応」を再現した。固定Vimのregexp.c（vim_regsub_both/do_upper/do_Upper/do_lower/do_Lower）とmbyte.c（toUpper/toLower/utfc_ptr2len）を読み、独立した9入力を/tmp/rust-vim-substitute-case-native-semantics.jsonへ保存した。全9件が先行assertの期待本文と一致し、Native errorは空だった。一文字のmodeと継続modeは独立し、e/Eが両方を解除する。未設定のcaptureは一文字modeを消費せず、captureのLF/CR/backslashもmodeを消費しない。直接書いた結合列は先頭だけを変換し、captureは構成scalarごとに変換する。
- scripts/generate-substitute-case.pyで固定toUpper/toLowerの非重複区間/step/offsetを抽出し、全変換先がUnicode scalarであることを検証する。生成物case_data.rsにmbyte.c SHA256を保持し、case.rsで区間を二分探索する。上変換1,410/下変換1,393 scalarを表し、ßの複数文字展開や新しいUnicodeへの置換を行わない。source/ライセンスと再生成手順をdocs/third-party.mdへ記した。dataの全member/隙間/区間外端を含む文字列をNativeの実変換へ照合する2入力も正式コーパスへ追加した。
- 置換tokenへCase controlを追加し、renderごとに一文字/継続の状態を初期化する。LiteralとCaptureの扱いを分け、既存のByteText/Match capture APIを使う。先行9例を含む単体は通った。生成表--checkの同-substitute-case-generated-result.jsonは04:22:49.497440Z returncode0。新generatorのcheckは別途実行しており、既存の全検査helperがこの新generatorまで呼ぶという主張はしない。
- 追加境界の同-substitute-case-boundaries-result.jsonは04:16:15.056708Z returncode1。引用した非ASCIIに対するNativeのUTF-8先頭byteの変換とRustのscalar変換が異なり、2件がÃ/Éとî/αになった。元の入力を先行単体へ追加しreturncode101を確認した。固定regsubは引用対象の先頭byteを文字として変換してから元のscalar分だけ進む。Compilerでこの規則へ合わせると単体が通り、正式な6境界入力の同-substitute-case-boundaries-after-result.jsonも04:18:17.890376Z returncode0（6件だけの部分検査）。元の状態/入力を除外していない。
- 最初の追加325件だけの同-substitute-case-added-result.jsonは04:18:25.971886Z returncode0。表示の957件全体をこのrunで実行したとは数えない。また、実行中に引用非ASCIIの修正後driverへ更新したため、全ソース固定の正式な証拠は後の全963件へ委ねる。元632件を先頭に保持し、制御の組合せ/Unicode/結合列/line capture/tilde履歴と元の反例を追加した。
- 保存byteの独立診断12件は同-substitute-case-bytes-result.jsonが04:18:15.955953Z returncode1、4件の差を保持する。Native getline内NLをNULへ戻す既存の表現規則を使った同-case-byte-buffers-decoded-result.jsonも04:20:39.619088Z returncode1。全12件の変換後バッファ本文は一致し、保存差4件はそのまま/tmp/rust-vim-substitute-case-byte-buffers.jsonへ保持した（Native/Rust本文/保存byte/元byteすべてを記録）。初回body比較はNULの表現を変換していなかったため9件目で失敗し、表現規則を直して全件を測り直した。保存の差を成功へ振り替えていない。
- 読込候補を設計既定utf-8,cp932,euc-jp,latin1へ合わせた追加診断同-substitute-case-byte-encoding-result.jsonも04:21:05.402860Z returncode1。同じ4件が残った。FFを含む2件はNative fenc=latin1で変換後Ÿを0xbfへ書くが、Rustは設計のファイルI/O節の「w!でも文字コードによる表現不可は上書きしない」に従い元byteを保つ。80を含む2件はNative fenc=euc-jpでA/80/Bを書けるが、RustはCP932候補でU+0080へ復号して保存を拒む。後者はNativeとencoding_rsでCP932の受理範囲が異なる既存I/O経路の具体的な反例であり、次のファイルMVP作業へ残す。これら4件を元のNative不安定10件と混ぜず、今回の全状態一致数にも含めない。難しいという理由で既知差異リストへ追加する変更はしない。

- 最終同-substitute-case-final-unit-result.jsonは04:20:20.024708Z returncode0（変更engine/ex全feature）。同-substitute-case-verified-checks-result.jsonは04:21:12.232582Z returncode0、workspace/all-features862 tests/ignore0、fmt、workspace/all-targets/all-features clippy -D warnings、全feature/driver build、既存両生成器--check、ci.sh sh -n成功。最初の同-case-checksも成功したが引用byte修正前として区別する。
- 最終同-substitute-case-final-native-result.jsonは04:28:07.156381Zに全963件が完走、returncode0。元632入力を同順序で先頭へ維持し、全件の本文/cursor/43register/71mark/元file bytesが一致した。異なるI/O条件で保存byteの差が出る12件の診断を、こちらの963件に混ぜていない。最終同-substitute-case-final-pty-result.jsonは04:26:52.043566Z returncode0、元82件と新規5件の全87件が、固定Nativeと最新実アプリの保存byte/後続停止/termios復元で一致した。

- 旧Ex fuzzは同-substitute-join-ex-parser-fuzz-result.jsonが04:29:28.080654Z returncode0。純粋なParserの証拠に限定し、置換実行や最新終端保持の成功へ数えない。終わる前には再起動せず、terminal確認/結果保存後に最新runを開始した。new session27255と実fuzzer PID3135052のliveを確認し、上記source manifestの一致を記録した。latest parserの通過条件は未達のまま。
- 10変更ファイルを監査した。Rust4（生成表を含む）は変更crate/862 workspace/963 Native/87ptyへ、Python3は963状態・87ptyと新生成器--checkへ、文書3は元license/各terminal値/新fuzzのsource一致と未達条件へ対応する。全hash/terminal/元632件の先頭維持/963全field/12 byte診断のbuffer一致と4保存差を/tmp/rust-vim-substitute-case-audit.jsonへ保存した。文書追記のパッチは存在しない見出しを参照して2回適用失敗したため、実際の末尾へ追記しコードの変更とは分けて確認した。依存/Core/Regex Parser/Ex Parserの変更、旧入力/fieldの削除、ignore/allowでの抑制、未実装を逃がす既知差異の追加はない。生成Python cacheだけを除き、fuzz seeds/corpus/artifactsを保持する。新Parser30分条件とI/O診断4件、:s残件/M3他/M4/M5/最新clone全リリース条件は未達、人の確認待ちは既存5件、goal active/PARTIAL。


## 文字コード候補と不完全UTF-8末尾の修正（2026-11-07、継続中）

- 前turnは7194af0で大小変換/963 Native/87pty/862 workspaceを実装・コミットしたためprogressと分類した。作業指示と現在/次を再読し、同じsession27255で最新版Parser fuzzの継続を確認した。coding-debugで保存差の入力80に対するcharset候補を追い、設計のutf-8,cp932,euc-jp,latin1へ揃えた固定Nativeを基準にする。全体目標と人の確認待ち5件を維持し、質問/外部送信/agent委譲なし。
- 単独80〜ffの128入力を固定NativeとRustへ独立に与えた/tmp/rust-vim-codec-single-byte-before.jsonは、C1の30値で候補選択の差を示した。NativeはEUC-JP、Rustは80でCP932、他29値でLatin1を選んだ。8e/8fはSS2/SS3なので両者Latin1へfallbackする。先行codecテスト2件は80の候補とa4/80の不正なEUC-JPに対してreturncode101で再現した。
- CP932からU+0080への復号を受理せず、EUC-JPではC1の30値を保持する。一つのC1 byteを単純に除去せず、SS2/SS3と2byte単位を検証するため、不完全な多byte文字は修復したとみなさない。元のcodec全1/2byte往復テストを削らず維持する。
- 新しいcodec-driverとscripts/differential-codec.pyで全1/2byte入力65,792件を比較した。同-codec-c1-native-result.jsonは04:36:34.201416Z returncode1、8,193差が残った。全入力/順序/metadata/本文は/tmp/rust-vim-codec-c1-initial-full.jsonへ保持した。これはC1以外のUTF8末尾とWindows互換EUC-JPの差も含むため、全体成功とは扱わない。
- JSON文字列が不正UTF8を置き換えている可能性を疑い、文字APIによる内部byteの取得も追加した。同-codec-c1-byte-reference-result.jsonは04:39:38.197902Z returncode1、同じ8,193件。さらに内部行を直接writefileで書いた/tmp/rust-vim-codec-tail-physical.jsonは、Nativeが接頭部付き不完全UTF8末尾を実際に?へ置換することを示した。単独c0ではCP932だが61/c0ではUTF8の61/3fになる。最初のJSON由来という仮説はこの観測で否定された。期待本文はNativeの実際の行文字列を維持し、内部byteも別fieldで厳密比較する。非正規列をLatin1風へ変換して一致へ近づける処理は採用しない。
- 固定fileio.cのconv_rest/incomplete_tailを読み、接頭部が有効で末尾だけ不完全なときは各残留byteを?へ置換する。元byteへ戻らない場合は既存roundtrip_warningで上書きを保護する。Nativeもreadonlyを立て、forceなしのwはE45で元61/c0を保持した（/tmp/rust-vim-codec-tail-write-native.json）。既存の全1/2byte往復テストを通すために警告を外すことはしない。
- EUC-JPでは2byteの拡張領域127入力と、¢/£の2入力にNativeとの差があった。Nativeが受理しないWindows拡張を候補から除き、a1/f1とa1/f2を標準の¢/£へ復号・符号化する。Native encoder9観測/tmp/rust-vim-euc-encode-native.jsonは、全角￠/￡/￢の保存をE513で拒否し、元UTF8byteを保持した。この拒否も合わせる。先行通貨/拡張とUTF8末尾の2テストは失敗し、修正後codec13件は成功した。最初は通貨の復号だけ直して再符号化が失敗し、警告が残ったため、Nativeの実保存byteを確認して符号化も直した。
- 同-codec-native-retained-result.jsonは全65,792件を再実行してreturncode1。65,664件が全field一致し、128件はc0/c1と80〜bfの非正規UTF8だけに絞られた。全入力/field/未解決結果をtarget/codec-differential.jsonへ保持する。この診断は非0のままで、成功するCIゲートへ追加していない。入力の縮小や128件の期待値の差し替え、既知差異への振り替えはしない。次はLoaded/DecodedのStringとbyte由来の保持、Nativeの非正規UTF8の文字/byte位置の扱いを調べる。
- 再符号化の追加観測で№はNativeが8f/a2/f1を出す一方、現Rustはad/e2を出すことも確認した。これも未解決のJIS X0212/標準EUC-JPの経路として次へ残す。C1や通貨記号が直ったことをEUC-JP全体の完成へ広げない。
- 新しいscripts/differential-substitute-case-bytes.pyは前turnと同じ12入力をすべて保ち、全12の変換後本文と10保存byteの厳密一致を要求する。残るLatin1の2件は設計が明記する「w!でも表現不可は元fileを変更しない」による指定差異として、元ff/61/0a、Nativeの本文ŸAとbf/41/0a、本実装の本文ŸAと元byte保持を個別に固定する。docs/known-differences.mdへ再現キーと設計の根拠を追加し、CIへこの検証を登録した。非正規UTF8の128件や旧Native不安定10件をこの差へ含めない。同-codec-case-bytes-result.jsonはreturncode0。
- 実端末では元87入力を保ち、C1を含むfileのforceなし保存、¢から£への変換保存、設計上のLatin1保存拒否の3入力を加えた。最初の同-codec-native-pty-result.jsonは05:00:52.144996Z returncode1。元87件は通った後、RustがASCII文字間にも制御列を出すためCODEC_SOURCE_という句の生byte待機で失敗した。画面に本文が既に描画されていることをtraceで確認し、C1の<80>/Latin1のÿという本文固有の一文字を待つ条件へ直した。同-codec-pty-new-only-result.jsonは05:02:59.425483Z returncode0、追加3入力のみが成功（stdoutの87は既存の表示書式であり、部分runで元87を実行したとは数えない）。全90入力の正式runは別の同-codec-native-final-ptyで確認する。

- 最終同-codec-native-final-checks-result.jsonは04:57:02.590881Z returncode0。workspace/all-features866 tests/ignore0、fmt、all-targets/all-features clippy -D warnings、全feature/driver build、既存両生成器--check、ci.sh sh -n成功。変更root crate全featureも同-codec-native-unit-result.jsonで成功した。新codec-driverは別途cargo build --example codec-driverでビルドした。helperがこの新exampleまで明示的に列挙するとは主張しない。
- 最終同-codec-native-final-pty-result.jsonは05:08:44.324281Z returncode0。元87件に新3件を加えた全90比較で、89件は保存結果が一致し、残り1件はNativeの変換出力と本実装の設計上の拒否を個別に固定した。全ケースでtermios復元と失敗時の後続停止を検証した。
- Parserの最新30分条件は完了したが、全体M3/M4/M5と最新clone全CI/リリース条件は未達。65,792件の診断は128件を残してreturncode1のまま保持する。いま通る65,664件だけへコーパスを縮小したり、失敗128件を指定差異へ加えたりしていない。指定差異にしたLatin1の2入力は元から設計の表現不可拒否に従うもので、Nativeと同じ本文/異なる保存byteをどちらも固定した別の検証である。

- 12変更ファイルを監査した。Rust3（fileio/codec test/codec-driver）は変更crate/866 workspaceと65,792診断へ、Python3とci.shは全65,792入力の保持・12保存結果と指定差異2件・90pty/sh -nへ、文書5は設計/原典/終了値/未達と指定差異の根拠へ対応する。初回65,792件と最新の入力/順序/Nativeの元field/元期待値が厳密一致し、新しい内部byte fieldを加えたことも確認した。全hash/terminal/866 tests/90pty/最新Parser fuzz/65,664一致と128残件を/tmp/rust-vim-codec-audit.jsonへ保存した。追加実装途中にtestのパスをtests/codec.rsと誤記してパッチが1回失敗し、実際のcrates/rust-vim/tests/codec.rsへ直した。Core/Engine/Regex/Ex Parser/依存/seedの変更、元コーパスの削除や数値下限の緩和、ignore/allow抑制はない。生成Python cacheだけを除き、fuzz corpus/seeds/artifactsを保持する。全体M3他/M4/M5/最新clone全CI・リリース条件は未達、人の確認待ちは既存5件、goal active/PARTIAL。


## 標準EUC-JPとJIS X0212の再符号化（2026-11-07、継続中）

- 前turnは5976f26でC1候補/UTF8末尾/保存指定差異と最新Parser fuzzを実装・検証・コミットしたためprogressと分類した。作業指示/現在/次を再読し、未解決の128件を維持しながら、独立したJIS X0212の保存差を先に直す。Root fileioとexample/testだけが対象でCore/Engine/Parserを変えず、全体目標/人の確認待ち5件を維持する。質問/外部送信/agent委譲なし。
- 先行jis_x0212テストはreturncode101で、Nativeの8f/a2/f1へ対してRustがad/e2を出す差を再現した。固定Nativeの独立観測/tmp/rust-vim-jis-alias-native.jsonは、C1接頭部でEUC-JPを選ばせ、a1/c1=〜、a1/c2=‖、a1/dd=−、a1/f1=¢、a1/f2=£、a2/cc=¬を示した。復号と逆方向を同じ6値へ揃える先行assertも追加した。
- encoding_rsの既存符号化結果が標準のdecoderで元の文字列へ戻る場合は一括経路を使う。戻らない場合は文字ごとに標準領域を選び、JIS X0212は公開decoderの全94×94区点から逆引きをOnceLockへ一度だけ構築する。Windows拡張を標準EUC-JPとみなさず、¥/‾とC1の既存Native規則、表現不可拒否も保つ。新経路で不要になったprivate encode_segmentだけを除去し、dead_codeのallowを付けて通す変更はしない。
- 新しいscripts/differential-euc-jp.pyは94×94のJIS X0208領域と94×94のJIS X0212領域へそれぞれC1接頭部を付けた全17,672入力を使う。設計の読込候補順を変えずCP932を除外し、未割当領域のLatin1 fallbackも比較する。Nativeのnofsync/nofixeol/nobackup設定はcodecの実保存byteとFileOptionsのEOFを比較するためで、保存の耐障害性をこの検査で証明したとは扱わない。既存の耐障害検査を置き換えない。
- codec-driverは--roundtrip指定時だけ再符号化結果を追加し、既存65,792入力のdefault出力fieldは保つ。同-euc-jis-native-result.jsonは05:15:17.147774Z returncode0。Nativeの復号本文/内部UTF8 byte/候補/format/eol/bomと実保存byteまで、全17,672件が一致した。内訳は標準6,879点、補助6,067点、未割当Latin1 fallbackは各1,957/2,769点で、失敗入力を除いて数えたものではない。新exampleの明示buildとこのコーパスをci.shへ追加した。
- 同-euc-jis-checks-result.jsonは05:15:43.383044Z returncode0。変更rootを含むworkspace/all-features868 tests/ignore0、fmt、all-targets/all-features clippy -D warnings、全feature/既存driver build、生成器checks、ci.sh sh -n成功。codec15件も成功した。CIの登録行追加後にsh -nと新exampleのbuildも別途確認する。
- 旧全65,792入力をそのまま再検査した同-euc-jis-codec-regression-result.jsonは05:18:14.486036Z returncode1で、非正規UTF8の同じ128件だけが残った。元の入力/順序/Nativeの文字列/内部byteを保持し、新しいJIS成功へ含めない。同-euc-jis-case-bytes-result.jsonは05:18:05.171164Z returncode0で、12の変換本文と10の保存一致、設計上のLatin1拒否2件を維持した。
- 実端末は元90比較を保ち、№を含むファイルのforceなし保存と、波ダッシュからマイナスへの変換保存を追加した全92比較で確認中。最新Parser fuzzの67 source/targetは今回も変わらず、既完走のParser条件を不用意に開き直さない。文字コードや置換実行をfuzz済みという主張へは広げない。:s/M3他/M4/M5/最新cloneの全条件は未達、goal active/PARTIAL。

- 最終同-euc-jis-pty-result.jsonは05:22:22.203415Z returncode0。元90比較を保持して新2入力を足した全92比較が成功し、91件の保存一致と既存の設計上のLatin1拒否1件、全termios復元を検証した。新2件はforceなしのwqで成功し、以前の誤った再符号化によるroundtrip警告/保存拒否も解消した。¥は既存Native観測、‾は/tmp/rust-vim-euc-overline-native.jsonで7eへの実保存を独立確認した。
- 9変更ファイルを監査した。全hash/terminal/17,672全field/868 tests/92ptyと残る128件を/tmp/rust-vim-euc-jis-audit.jsonへ保存した。Rust3は先行失敗/codec15件/868 workspace/17,672 Native/92ptyへ、Python2とci.shは全区点の保存比較/元入力保持/新example build/sh -nへ、文書3は設計/原典/実測と未達の128件へ対応する。既存65,792診断の128件、保存診断の設計上の2件、旧Native不安定10件を互いに混ぜず、失敗した入力を縮小したり期待値へ置き換えたりしない。依存/Core/Engine/Regex/Ex Parser/fuzz seedの変更、ignore/allow抑制や新しい既知差異の追加はない。全体M3他/M4/M5/最新clone全CI・リリース条件は未達、人の確認待ちは既存5件、goal active/PARTIAL。


## 読込通知の原バイト保持（2026-11-07、継続中）

- 作業指示/現在/次を再読し、残る非正規UTF8の128入力を調査した。全体M0〜M5/リリース条件、人の確認待ち5件を維持し、質問/外部送信/agent委譲なし。既存のByteTextとraw位置集合を読込まで通す段階を選び、復号のlabelだけを変更して128件を閉じない。
- /tmp/rust-vim-overlong-semantics.jsonの固定Native全128観測は、2byteを1文字として左右移動/x削除すること、捕捉置換が通常の符号化へ変わることを示す。NUL相当c080はdot置換の走査を止める。追加の7入力/tmp/rust-vim-overlong-search.jsonは、yankが元byteを保つことと、c080の後のBもliteralなら検索・置換できるが、.*Bは失敗すること、c180をdotは消費できるのにliteral @では検索できないことを示した。単純に論理文字列へ正規化してすべて検索する案も、NUL以降を一律切り捨てる案もこの観測と合わない。次はNativeのregstartによるbyte探索と文字を消費する経路を区別して調べる。
- 先行Core/Engine/Exの追加テストは、ByteTextを受けない型で各returncode101となった。型を通して既存のString連結/文字だけの比較を残すと、readでは元80がc280へ変わり、reloadのundo cursorでは変更した先頭行を見落として(1,0)になる失敗を実際に再現した（同-loaded-migration-runtime.log、同-loaded-red-read-runtime.log）。期待はそれぞれ元80保持と(0,0)。両経路をByteTextへ直すと変更3crate/all-featuresは同-loaded-green.logでreturncode0。
- Loaded::textをByteTextへ変え、Buffer::with_empty_bufferはInto<ByteText>を受け、初期undo entryを作らずraw位置集合を保持する。readはByteTextで改行を連結し、reloadの変更行は原バイトの由来込みで比較する。公開encodeもInto<ByteText>を受ける。借用ByteTextを通常の文字列へ落とすmutationでは、追加のDOS保存テストが80→c280の差で失敗した（同-loaded-red-encode-runtime.log）。mutationを戻し、所有/借用の保存byteと元値不変を検証した。DecodedはまだStringで、Root load_fileの境界だけ.into()する。
- 最初の同-loaded-provenance-final-checksはRoot mainの既存assertの型変更漏れで05:34:13Z returncode1。Mainとloadテストの元assertをByteTextの完全比較へ移し、文字列だけの比較へ弱めず、同-loaded-provenance-verified-checksが05:35:07.156794Z returncode0。workspace/all-features873 tests/failed0/ignore0、fmt、all-targets/all-features clippy -D warnings、全feature/既存driver build、両生成器--check、ci.sh sh -n成功。新codec-driverは別途明示buildして成功した。
- 同-loaded-provenance-eucは05:35:21.786931Z returncode0で全17,672区点の復号/metadata/実保存byte一致。同-loaded-provenance-case-bytesは05:35:34.994378Z returncode0で12本文/10保存一致と設計によるLatin1拒否2件を維持した。同-loaded-provenance-codecは05:35:44.479255Z returncode1で、全65,792入力中65,664一致、未解決は同じ128件。最初の8,193差を記録した全コーパスと入力/順序/Native元field/期待元fieldが同一であることを/tmp/rust-vim-loaded-codec-retention.jsonへ保存し、失敗を除外していない。
- 同-loaded-provenance-nativeは同じsession71952で05:43:07.228585Z returncode0を確認した。元入力の生成scriptは前回963成功時とhash一致し、全963件の本文/cursor/43register/71mark/元file bytesが一致した。同-loaded-provenance-ptyも同じsession14897で05:39:34.188876Z returncode0。元の全92比較を保ち、91保存一致と設計上のLatin1拒否1件、全termios復元を検証した。純粋Ex Parserのfuzz scopeは「次の作業」のとおり。非正規UTF8の復号/文字境界/描画/検索/捕捉、旧Native不安定10件、:s残件/M3他/M4/M5/最新clone全CI・リリース条件は未達。goal active/PARTIAL。

- 15変更ファイルを監査した。Rust12は先行失敗/5追加テストと873 workspace/963 Native/92pty/17,672区点へ、文書3は設計/Native観測/terminal実測/未解決scopeへ対応する。全hash、完了report、873/963/92/17,672と残る128件、元65,792入力/field保持、Parser closureの限定を/tmp/rust-vim-loaded-provenance-audit.jsonへ保存する。全Rust変更は検証開始前のもので、途中の再編集はない。依存・Parser呼出経路・seed/corpus/artifacts・既存差分入力/fieldの変更、ignore/allow抑制、新たな既知差異の追加はない。Python実行で生成したcacheだけ除去した。今回の読込経路の修正を非正規UTF8の復号対応の完了へ広げず、全体M3他/M4/M5/最新clone全CI・リリース条件は未達、人の確認待ちは既存5件、goal active/PARTIAL。


## 非正規ASCII列の文字境界（2026-11-07、継続中）

- 前turnは3bffd7dでLoadedの原バイト保持を実装・検証・コミットしたためprogress。作業指示/現在/次を再読し、Coreの文字境界とengineの基本編集を進めた。全体M0〜M5/リリース条件、質問/外部送信/agent委譲なし、人の確認待ち5件を維持する。RootのDecodedはStringのままで、codecの残る128件を今回の成功へ読み替えない。
- Coreの先行overlongテストは/tmp/rust-vim-overlong-boundary-red.logで、1文字の終端5に対して3を返しreturncode101。Lineのchars/char_indicesと境界用cache/疎な座標変換を加えた。Core全featureは同-overlong-core-green.logで成功。全128にacuteを付けたNative観測は同-overlong-combining.jsonへ保持し、制御文字相当にも結合する。追加テストの同-overlong-combining-red.logは先行returncode101、制御文字の境界投影を修正後の同-overlong-combining-green.logはreturncode0。
- Engineの全128の左右移動/x/yank/undo/redoは、cache適用を外したmutationで同-overlong-motion-red.logがreturncode101、修復後は通過した。単語移動は同-overlong-word-red.logで(0,7)の期待に対して(0,1)になる差を再現し、Lineで分類すると通過。Nativeの同-overlong-word.jsonでも物理col=6/1のw/bを観測した。最初のEngine testはregistersの観測APIを誤用してコンパイル失敗したため、元byteを返すregister APIへ直した。
- 新しいscripts/differential-overlong-motions.pyとbyte-motion-driverは、Loadedへ原バイトのByteTextを渡す経路を比較する。最初の3,076件は05:53:15Z returncode1、D未実装256件とNUL相当へのput cursor2件を検出。元全入力を残して貼付け後の履歴等を追加した3,844件の同-overlong-boundaries-expanded-redもreturncode1（260差）。Dをd$へ接続し、putの開始/終端と非正規NUL補正を修正した。count/registerのD parser先行テストも同-overlong-D-red.logでreturncode101。変更Engine全featureは同-overlong-engine-green.logで成功。
- 同-overlong-boundaries-expanded-greenは05:55:35.038440Z returncode0、3,844件が全byte/cursor/unnamed register/type一致。長い行の3,072件を末尾へ追加した同-overlong-boundaries-wide-nativeは05:58:47.395663Z returncode0、全6,916件が一致した。前3,844入力/順序/全fieldがそのまま先頭に残ったことを比較した。Nativeの通常の読込は通すが、Rust driverはcodecを通さない。6,916件のgateと明示driver buildをci.shへ追加し、全65,792codec診断の失敗を除外してCIを通す変更はしていない。
- 画面の追加観測同-overlong-screen.jsonは全128結果を保持する。制御文字相当は<xx>の4セル表示になる一方、NUL以外のカーソル幅は2セルで、strdisplaywidthだけでは描画を再現できない。probeの初回はtimeoutとなり、2回目のtraceでwincolの引数誤りのE118とhit-enter待機の原因を特定した。残存プロセスなしを確認し、引数を外した後に全128結果を検査した。これは表示対応を完了した証拠ではない。
- 同-overlong-boundaries-final-checksは05:56:59.398456Z returncode1。今回変更していないRoot filename_pathsのshell_option_parses_quoted_executable_and_extra_argumentsがNoneで失敗した。単独実行は同-overlong-filename-isolated.logで成功し、process/file syscallのstrace付き全25件も成功、さらに同-overlong-filename-stress-results.jsonは50回すべてreturncode0。元失敗を保持し、原因が確定した、またはflakyを直したとは記さない。Root実装/既存assert/timeout/並列設定は変えず、ignoreやretryで通す変更もない。
- 同じRust sourceの同-overlong-boundaries-verified-checksは05:59:21.213436Z returncode0。workspace/all-features880 tests/failed0/ignore0、fmt、all-targets/all-features clippy -D warnings、全feature/既存driver build、両生成器--check、ci.sh sh -n成功。新byte-motion-driverとcodec-driverも別途明示build成功。Core cacheはapply_raw確定で破棄し、失敗transaction/undo/redoとliteral proxyの区別を追加テストで検証した。
- 同-overlong-boundaries-eucは06:00:19.777699Z returncode0、17,672全区点の復号/metadata/実保存byte一致。同-overlong-boundaries-case-bytesは06:00:16.650158Z returncode0、12本文/10保存一致と設計上のLatin1拒否2件を維持。同-overlong-boundaries-codecは06:00:25.952879Z returncode1で、全65,792中65,664一致/残る128件を保持する。今回もNative/期待文字列を代理文字へ変更していない。
- 既存の置換963は同-overlong-boundaries-substituteの同じsession91809で06:07:28.966244Z returncode0。本文/cursor/43register/71mark/元file bytesが全件一致した。端末92比較も同-overlong-boundaries-ptyの同じsession54731で06:03:56.633342Z returncode0。91保存一致/設計上のLatin1拒否1件/全termios復元を維持した。Parser targetと純粋な呼出経路2ファイルはhash一致し、全manifestの8変更と区別する（同-overlong-boundaries-parser-scope.json）。非正規UTF8のRoot復号/表示/検索、旧Native不安定10件、シェルテストの一過性失敗の原因、:s残件/M3他/M4/M5/最新clone全CI・リリース条件は未達。goal active/PARTIAL。

- 新しいNative差分ツールの行結合を、先頭が空行でも区切りLFを保持し、行内NLはNULへ戻す形に直した。元6,916件を先頭に保ち、複数行の2D/undo/redoと空の先頭行のDを追加した6,920件の同-overlong-boundaries-final-nativeは先行returncode1。固定NativeのExモードのread後はcursorが最終行だったため、Rustとの初期状態が異なっていた。独立の同-overlong-D-count.jsonでbefore=[3,1]と、先頭へ移った2Dの本文c/register=a NL b NL/typeVを確認した。Nativeをcursor(1,1)から開始させた同-overlong-boundaries-positioned-nativeは06:06:29.685260Z returncode0、全6,920件一致。元6,916件の入力/順序/NativeとRustの全fieldも厳密一致し、同-overlong-motion-retention.jsonへ保存した。型とfieldを削って比較を弱めていない。

- 14変更ファイルを監査する。Rust9は7追加テストの先行失敗/880 workspace/6,920 byte motion/963全状態/92ptyへ、Pythonとci.shは6,920全field/driver明示build/元コーパス保持/sh -nへ、文書3は境界契約/Native画面観測/全terminal値と残件へ対応する。全hash・report・Parser closureの限定・128codec残件・シェルテストの未再現失敗を/tmp/rust-vim-overlong-boundaries-audit.jsonへ保存する。依存、Parser呼出経路、seed/corpus/artifacts、既存比較入力/field、既知差異リストは変更せず、ignore/allowやtimeout緩和で通す変更はない。Python cacheだけを除去する。全体M3他/M4/M5/最新clone全CI・リリース条件は未達、人の確認待ちは既存5件、goal active/PARTIAL。


## 非正規ASCII列の描画とカーソル幅（2026-11-07、継続中）

- 前turnは9c8916bで文字境界と基本編集を実装・検証・コミットしたためprogress。作業指示/現在/次を再読し、Loaded以降の描画・希望桁・表示索引を進めた。全体M0〜M5/リリース条件、質問/外部送信/agent委譲なし、人の確認待ち5件を維持する。RootのDecodedはStringのままで、非正規UTF8の復号/検索は未実装として残す。
- Viewの変更前の全testは/tmp/rust-vim-overlong-view-baseline.logで成功。全128列の先行表示テストは同-overlong-view-red.logで、A<00>Bに対してA<c0>と代理文字を描く差でreturncode101。折返しを含む希望桁の先行テストも同-overlong-view-motion-red.logでreturncode101となった。共有TextCellsと先行セルを加えると同-overlong-view-motion-green.logは成功した。View初回実装はmeasure側のPainter初期化への新field追加漏れでコンパイル失敗したため、同じfieldを初期化して修正した。
- byte-view-driverはLoadedへ原バイトを渡し、実Renderer/rv-tui::drawの出力をvt100へ与える。全描画とキーごとの差分描画を両方検査し、Nativeはptyのscreenstring/winline/wincolと編集cursorを取得する。最終status行・色はこの比較に含めず、Rootのcodecも通さない。既存vt100 packageへのRoot dev辺だけをCargo.lockへ追加した。
- 代表432件の同-overlong-view-first-nativeは06:14:26Z returncode1、全件の差を保持した。20桁/80桁、行末の17/18/19文字境界、結合文字/タブ/上下移動と長い行の504件も先行returncode1。描画とカーソルの座標を分けた同-overlong-view-first-fixedは全504件で成功。元504件を先頭へ保持し、全128列と日を含む2セル文字を加えた同-overlong-view-all-nativeは06:27:33.700918Z returncode0、10,368全本文グリッド/画面cursor/編集cursor一致と全再描画/差分描画の同一性を確認した。
- Viewの既存Visualテストのtab cursor期待2が新実装の7と食い違った。固定Nativeの独立観測同-visual-tab-forward.jsonはcol8、同-visual-tab.jsonの後ろ向き選択はcol3だった。Insertも実打鍵とtimer観測の同-insert-tab.jsonでmode=i/col3を確認した。元の選択セルのassertは維持し、前向き期待を7へ修正して後ろ向き/Insertの回帰テストを加えた。同-overlong-view-mode-green.logはView全test成功。
- Normal/Visualタブ3件を加えた10,371件の同-overlong-view-final-nativeは06:34:51.598833Z returncode1。Visual2件だけで、12桁のshowmodeメッセージが本文をスクロールさせた。元の全失敗を同-overlong-view-mode-banner-failure.jsonへ保存した。本文領域を固定するnoshowmodeをfixtureへ明示し、同じ入力を再測定した同-overlong-view-body-nativeは06:38:04.011342Z returncode0、10,371全件一致。元10,368入力/順序/全Native/Rust fieldが厳密一致し、同-overlong-view-retention.jsonへ保持した。Nativeの期待値をRustに合わせて変換する処理はない。
- 同-overlong-view-checksは06:31:11.730525Z returncode0。workspace/all-features883 tests/failed0/ignore0、fmt、workspace/all-targets/all-features clippy -D warnings、全feature/既存driver build、両生成器--check、ci.sh sh -n成功。新byte-view-driver、byte-motion-driverとcodec-driverも明示build成功し、新しい描画gateをci.shへ登録した。Rootのシェルtestの以前の一過性失敗は今回は再現していないが、原因を解決したとは扱わない。
- 同-overlong-view-motionsは06:32:40.524886Z returncode0、元の全6,920 byte編集状態を保持。同-overlong-view-eucは06:34:11.858747Z returncode0、17,672全区点の復号/metadata/実保存byte一致。同-overlong-view-case-bytesは06:34:08.676122Z returncode0、12本文/10保存一致と設計上のLatin1拒否2件を維持。同-overlong-view-codecは06:34:18.397949Z returncode1で、元65,792入力/順序/Native元field/期待元fieldを維持し、65,664一致/同じ128件未解決を確認した。
- 同-overlong-view-benchは06:35:13.712166Z returncode0。cargo bench --workspace --all-features --lockedを完走した。Criterionは古い保存base比のlong-line/endに+18.7%を報告したが、そのbaseの対象版を固定できないため今回変更だけの因果とは判断しない。正式な同-overlong-view-performanceは06:38:23.824303Z returncode0。100,000,000 bytes/80×24/warm cache、全10条件×100 samplesで起動max2.616021ms/p99 2.548000ms、読込max ASCII182.659131/Unicode215.777557/単一行205.000267ms、入力p99最大0.697054ms/sample最大0.736455msと、既定の絶対値を全て満たした。原データはtarget/overlong-view-performance.json、release SHA256=736f6b43fbb18ee93b37add6ce3cc8b627483d150a74d085731920b0ddc241de。これは通常入力の挿入/Backspaceの条件で、任意のコマンドの最大時間や最新cloneの最終性能を証明しない。
- 置換963は同-overlong-view-substituteの同じsession87916で06:40:02.976759Z returncode0。本文/cursor/43register/71mark/元file bytesが全件一致した。端末92比較も同-overlong-view-ptyの同じsession69975で06:36:28.009225Z returncode0、91保存一致と設計上のLatin1拒否1件、全termios復元を維持した。Parserの純粋な呼出経路2ファイルとtarget/re-export/fuzz lockは同-overlong-view-parser-scope.jsonで保持を確認し、全manifestの12変更/新1ファイルと区別する。全体のfuzzを最新に実行したとは扱わない。
- 非正規UTF8のRoot復号/検索、追加の文字列/表示条件、Native byte不安定10件、シェルtestの一過性失敗の原因、:s残件/M3他/M4/M5/最新clone全CI・リリース条件は未達。goal active/PARTIAL。

- 20変更ファイルを監査する。Rust12は先行失敗/883 workspace/10,371本文grid/6,920 byte編集/963全状態/92pty/性能へ、Cargo2は既存vt100のdev辺だけの追加とlocked buildへ、Pythonとci.shは全入力/field保持・実端末出力・Native termios復元・CI構文へ、文書4は設計/原典/実測と残件へ対応する。全hashとterminal値、Native設定/比較範囲、Parser closure、性能全1,000 sampleの再計算を/tmp/rust-vim-overlong-view-audit.jsonへ保存する。性能raw JSONは同-overlong-view-performance.json、release実行ファイルは同-overlong-view-releaseへも保持する。全Rust sourceは正式checksの開始前から不変。追加のignore/allow、既存fixture/field/seed/corpus/artifactsの削除、文字コードの期待値の差替え、難しさによる既知差異の追加はない。Python cacheだけ除去した。全体M3他/M4/M5/最新clone全CI・リリース条件は未達、人の確認待ちは既存5件、goal active/PARTIAL。


## 非正規ASCII列の復号・BOM・空ファイル（2026-11-07、継続中）

- 前turnは5a746ccで描画とカーソル幅を実装・検証・コミットしたためprogress。作業指示/現在/次を再読し、残る128件のRoot復号を進めた。全体M0〜M5/リリース条件、質問/外部送信/agent委譲なし、人の確認待ち5件を維持する。
- 元codec15テストのbaseline成功後、全128列の先行テストは/tmp/rust-vim-overlong-decode-red.logでUtf8の期待に対しCp932を返しreturncode101。Core本文観測の先行テストも同-overlong-buffer-text-red.logでAPI未実装のコンパイル失敗になった。DecodedをByteTextへ変え、完全なc0/c1+continuationを原byteで保持し、構造上のCRLFだけを正規化すると追加テストが通過した。既存codecの文字列assertは由来も比較するByteText完全比較へ移した。
- BOM候補を棄却した後もヘッダを捨てるmutationは同-overlong-bom-red.logで失敗。元入力へ戻すとBOM FF→Latin1/BOM C0 x→EUC-JPの全byteを保持した。Nativeの独立14観測は同-overlong-decode-native.jsonへ残す。BOMだけの実loadと:readの先行テストは同-overlong-bom-empty-red.logと同-overlong-bom-read-red.logで失敗し、Loadedの空判定と読込既定EOLを修正した同-overlong-bom-empty-green.logはreturncode0。
- 同-overlong-decode-codecは07:01:14.422716Z returncode0。元の全65,792入力/順序/Native/期待fieldを保持したまま全件一致し、同-overlong-decode-retention.jsonへ監査を残した。未達128件を除外した成功ではない。scripts/differential-codec.pyの元入力・期待値生成処理は変更していない。
- 同-overlong-decode-mixedは07:02:32.400785Z returncode0。全128×10条件と14境界の1,294件で、実load_file→Editor通知の本文/原byte/encoding/format/EOL/BOM/警告/空状態が一致し、再符号化はNativeの実write!保存byteへ一致した。これはRustのfilesystem保存まで通すdriverではなく、実保存は単体テストとptyで別に検証する。
- 同-overlong-decode-checksは07:05:15.224717Z returncode0。workspace/all-features889 tests/failed0/ignore0、fmt、workspace/all-targets/all-features clippy -D warnings、全feature/既存driver build、両生成器--check、ci.sh sh -nが成功。codec-driver/byte-view-driverとrv-engineのbyte-motion-driverも明示build成功。最初の明示buildはbyte-motion-driverのpackage指定をRootへ誤りexit101だったため、所有package rv-engineへ訂正した。
- 同-overlong-decode-eucは07:07:17.432973Z returncode0、17,672全区点の復号/metadata/実保存byte一致。同-overlong-decode-case-bytesは07:07:15.314006Z returncode0、12本文/10保存一致と設計上のLatin1拒否2件を維持した。同-overlong-decode-motionsは07:07:26.655670Z returncode0で6,920全件、同-overlong-decode-viewは07:07:54.823199Z returncode0で10,371全本文grid/両cursorと差分描画/全描画一致を確認した。
- 全65,792codec完走後にdriverの実load入口を追加したため、凍結した最新版driverで同-overlong-decode-frozen-codecを実行し、07:12:03.668640Z returncode0で全件一致を再確認した。同-overlong-decode-ptyは同じsession57946で07:11:34.781248Z returncode0。元92比較のfixture/実行順を一字も変えず、非正規NUL/LF/CR/printable、BOM+DOS、不完全末尾、BOMだけの7件を追加した全99比較を検証した。97保存一致/readonly保持1件/設計上のLatin1拒否1件、全termios復元が成功した。
- 同-overlong-decode-substituteは同じsession93933で07:14:48.840769Z returncode0を確認した。元963全件の本文/cursor/43register/71mark/元file bytesが一致した。同-overlong-decode-benchも07:14:09.691319Z returncode0でcargo bench --workspace --all-features --lockedを完走した。正式な判定は100 MB/全10条件×100 samplesの絶対値gateで行う。
- 同-overlong-decode-performanceは07:15:35.344031Z returncode0。100,000,000 bytes/80×24/warm cache、全10条件×100 samplesで起動max2.663553ms/p99 2.601716ms、読込max ASCII176.683426/Unicode223.614352/単一行204.782705ms、入力p99最大1.029499ms/sample最大1.108237msと全絶対目標を満たした。原データはtarget/overlong-decode-performance.jsonと/tmp/rust-vim-overlong-decode-performance.json、releaseは同-overlong-decode-releaseへ保持し、SHA256=e15f60eb7506063b1fd11c1340451221c47c645a71b097a9e61e87d31502f091。通常の挿入/Backspaceの条件で、任意のコマンドや最新cloneの最終性能を証明しない。
- 純粋Ex Parserのtarget/呼出経路2ファイル/re-export/fuzz lockは/tmp/rust-vim-overlong-decode-parser-scope.jsonでhash不変。旧67 source manifestの12変更と新cells.rsを区別し、30分fuzzの証拠は純粋Parser closureに限定する。今回の復号/実保存/検索をfuzzしたとは扱わない。Rootシェルtestの以前の一過性失敗は再現せず、原因解決とは扱わない。
- 16変更ファイルを監査する。Rust9は先行失敗/889 workspace/65,792 codec/1,294実load/6,920 motion/10,371画面/963全状態/99pty/性能へ、Python2とci.shは追加gate/元fixtureと順序保持/sh -nへ、文書4は契約/原典/実測と残件へ対応する。全hash/report/全1,000 performance samplesの再計算/Parser scopeを/tmp/rust-vim-overlong-decode-audit.jsonへ記録する。全Rust sourceは正式checks開始前から不変。依存/元fixture/field/seed/corpus/artifacts、既知差異リスト、ignore/allow、timeoutは変更していない。Pythonの生成cacheだけを除去した。非正規UTF8の検索/捕捉、Native不安定10件、:s/ファイルMVP残件/M3他/M4/M5/最新clone全CI・リリース条件は未達。人の確認待ちは既存5件、goal active/PARTIAL。


## 非正規ASCII列のNFA検索（2026-11-07、継続中）

- 前turnは24bc570でRoot復号/BOM/空ファイルを実装・検証・コミットしたためprogress。作業指示/現在/次を再読し、検索器の文字値/元byte範囲へ進めた。全体M0〜M5/リリース条件、質問/外部送信/agent委譲なし、人の確認待ち5件を維持する。
- 全128列のdot/先頭hintを含む先行テストは/tmp/rust-vim-overlong-regex-red.logでreturncode101。NativeがNUL相当を消費しない期待に対してproxyの1文字を返し、A@BではNoneとなった。固定Nativeの同-overlong-regex-atoms-native.jsonでも単独@なし/A@Bありを観測した。Contextに文字値と格納範囲を持たせ、rawのあるSnapshotでprefilterを使わない修正後、同-overlong-regex-first-green.logは通過。
- 新しいNative比較の最初の2実行はharnessの不備で失敗した。Rootに直接serde依存がないためValueから読むdriverへ直し、未buildのdriverを起動したFileNotFoundと、既定の明示拒否対象である数値文字構文のunwrap panicをそれぞれ同-overlong-regex-first-native/ready-native-result.jsonとlogへ残した。数値文字はdocs/regex-coverage.mdの方針を保持してNative結果も保存し、Rustの拒否を検査する。対応一致件数には含めない。
- 完全な11,520入力の同-overlong-regex-complete-nativeは07:21:50Z returncode1で640差。非線形の行SnapshotをStringから作り直していたためlookahead512件/backreference127件が由来を失っていた。ByteTextの範囲で初期化し、先行状態が動いている間の候補追加も保持すると、同-overlong-regex-preserved-nativeは07:22:43.370108Z returncode0、10,752一致/768明示拒否になった。
- 非正規NULを含む複数行の先行テストは同-overlong-regex-nul-line-red.logでreturncode101。固定Nativeの同-overlong-nul-lines-native.jsonは、NULを行終端とし、dotは次行へ進み、改行atomは残る元byteを跨いで次行へ進むことを示した。専用の次行位置と元bytehintの走査を分けると同-overlong-regex-nul-line-green.logは通過。直後から検索する単語種も同-overlong-regex-before-class-red.logで先行失敗し、直前の非正規列を1文字として評価した同-before-class-green.logは成功。
- 新しい19,328入力の同-overlong-regex-lines-nativeは07:26:24Z returncode1で128差。指定列からのRegex.findと、行頭での一致選択を経る通常のsearchposを比較したことが原因だった。search.cのSEARCH_COLとevalfunc.cのzフラグを確認し、指定列のNFA入口と条件を揃えた同-overlong-regex-start-column-nativeは07:27:15.867020Z returncode0。元の128差は同-overlong-regex-buffer-search-origin-failures.jsonへ保持する。通常検索のEngine経路を成功扱いに置き換える変更ではない。
- 長い行に2,000文字の末尾を付け、非正規列/結合列が実際のrope chunkを跨ぐ条件を追加した。走査を旧chunk終端の等値条件へ戻すmutationは同-overlong-regex-chunk-mutation-red.logで境界外byte985のpanic/returncode101となった。元の正しいsourceへ戻した後、同-overlong-regex-checksは07:29:31.572297Z returncode0。workspace/all-features895 tests/failed0/ignore0、fmt、workspace/all-targets/all-features clippy -D warnings、全feature/driver build、両生成器--check、ci.sh sh -nが成功。byte-regex-driverも明示buildし、CIへgateとbuildを登録した。
- 最終scriptの同-overlong-regex-final-nativeは07:30:53.665486Z returncode0。全23,168入力は範囲/捕捉の元byte14,592件、指定列からの複数行等の開始位置7,424件が一致し、数値文字構文1,152件を明示拒否した。元11,520入力/順序/全Native/Rust fieldが先頭で完全同一であることを同-overlong-regex-retention.jsonへ記録した。
- 既存の同-overlong-regex-existing-nativeは07:32:08.842435Z returncode0、元33,391の範囲/全capture/byte/errorが一致し、要件別120件も維持した。同-overlong-regex-controlsは07:31:24.578092Z returncode0で12,030全件一致。同-overlong-regex-normal-searchは07:32:19.162525Z returncode0で既存248全状態/元file byteが一致した。
- 実load_fileからNormalの/・?・nを通す追加診断は同-overlong-regex-normal-probeで07:34:43.301573Z returncode0。全128×8の1,024件でcursor/元file保持が一致した。全Native/Rust出力は同-overlong-normal-search-probe.jsonへ保持するが、cursorだけの比較を全register/mark/本文の一致とは扱わない。検索開始のproxy単位更新も、この実測から欠陥だと断定せず追加の全状態検証で切り分ける。
- 同-overlong-regex-ptyは同じsession1707で07:34:29.519450Z returncode0。既存99比較を維持し、97保存一致/readonly保持1件/設計上のLatin1拒否1件、全termios復元を確認した。
- 純粋Parserの監査は同-overlong-regex-parser-scope.jsonへ保持した。Exのtarget/呼出先2ファイル/re-export/fuzz lockは不変。Regexも最新の同-casefold-parser-fuzz-complete-result.json（1,801秒/7,346,353回）に対し、target、ast.rs/composition.rs/posix.rs/固定表とCoreのis_composing実装/re-export、parseの再export/Error型が一致する。旧67 source manifestの15変更と新cells.rsを区別し、変更したNFA/Emitter/後方参照/置換のruntimeをfuzzしたとは扱わない。新しいruntimeの性能/最新clone全CI・リリース検証も今回の成功へ含めない。
- 13変更ファイルを監査する。Rust7は7追加テストの先行失敗/896 workspace/24,192非正規入力/33,391既存regex/12,030制御文字/248通常検索/963全状態/99ptyへ、Pythonとci.shは元11,520全field保持/全23168件/build/gate/sh -nへ、文書4は文字値と範囲/Native APIの対応/実測と残件へ対応する。全source hash・terminal report・Parser closure・比較範囲を/tmp/rust-vim-overlong-regex-audit.jsonへ残す。依存/元fixture/field/seed/corpus/artifacts、既知差異リスト、ignore/allow、timeoutは変更していない。Python生成cacheだけを除去した。非正規UTF8の通常検索の全状態/offset/演算とExアドレス、置換捕捉のcanonical化、異なる原byteとcanonical文字のbackreference、旧Native不安定10件、シェルtest一過性失敗の原因、M3残件/M4/M5/最新cloneリリース条件は未達。人の確認待ちは既存5件、goal active/PARTIAL。
- 追加の4境界診断/tmp/rust-vim-overlong-next-regex-probe.jsonで、A@B\c/AAB\cのNative一致に対してRustがNoneとなる未達2件を検出した。同じ非正規列の修正に含め、先行同-overlong-regex-ignore-literal-red.logはreturncode101、literal高速経路の先頭候補を変えず後続scalarだけ文字値/元幅へ揃えた同-ignore-literal-green.logはreturncode0。raw/canonical混在のbackreference2件はNative/Rustとも不一致であり、この観測を対応一致の追加件数へ加えない。
- 全24,192入力を保持した同-overlong-regex-ignore-nativeは07:39:24.984092Z returncode0。先行23,168入力を維持し、大小文字無視の1,024入力を追加した。内訳は範囲/原byte捕捉15,616件と複数行等の開始位置7,424件の計23,040一致、既定の数値文字構文1,152明示拒否である。
- literal経路修正後の同-overlong-regex-verified-checksは07:39:47.406786Z returncode0。workspace896 tests/failed0/ignore0、fmt、workspace/all-targets/all-features clippy -D warnings、全feature/driver build、生成器--check、ci.sh sh -nが成功。旧895件の正式runと区別する。追加のNormal実入力もl/A@B\c・l/AAB\cを加えた同-verified-normal-probeが07:40:51.953735Z returncode0、1,280 cursor/元file保持比較/差0。同-overlong-normal-ignore-search-probe.jsonへ全fieldを保持する。
- literal修正後の既存差分も、同-overlong-regex-verified-existingが07:42:32.544265Z returncode0で33,391全件/要件120件、同-verified-controlsが07:42:17.988343Z returncode0で12,030全件、同-verified-normalが07:43:11.939069Z returncode0で248全状態、同-verified-ptyが07:43:52.144036Z returncode0で99比較/97保存/readonly保持1/設計上の拒否1/全termios復元に成功した。旧runとは別のterminal reportである。純粋Parserの全manifest差分はliteral_search.rsを含む16ファイルへ増えたが、純粋Parser closureのhashは不変のまま。
- 最終literal修正後の同-overlong-regex-verified-substituteは、同じsession63298で07:47:03.746718Z returncode0。元963全件の本文/cursor/43register/71mark/元file bytesが一致した。最終監査はRust7/文書4/PythonとCI2の計13ファイル、896 workspace、24,192新入力、33,391既存regex、12,030制御文字、248通常検索、963全状態、99pty、1,280 cursor限定診断をそれぞれ分けて記録する。全Rust sourceは最新の正式checks開始前から不変。全体M3/M4/M5/最新clone全CI・リリース条件は未達、人の確認待ち5件、goal active/PARTIAL。


## 非正規ASCIIの置換捕捉の再符号化（2026-11-07、継続中）

- 前turnは2251254で検索器の文字値/元範囲を実装・検証・コミットしたためprogress。作業指示/現在/次を再読し、置換捕捉を進めた。全体M0〜M5/リリース条件、質問/外部送信/agent委譲なし、人の確認待ち5件を維持する。
- 全128組の[&]とundo/redo、case制御とバックスラッシュの先行単体は/tmp/rust-vim-overlong-replacement-red.logでreturncode101。value1で元c081を返し、canonical01を期待する差を再現した。regexp.cのvim_regsub_bothは捕捉元の最初の物理byteだけを引用判定した後で文字値を再符号化し、ex_cmds.cはその中間文字列のCRとバックスラッシュを処理する。単にcaptureのas_strを通常文字列へ置き換える方法では、この二段階を再現できない。
- 中間文字列とfinishを分けた最初の実装では全128組は通過したが、追加の引用fixtureだけが同-overlong-replacement-first-green.logで失敗した。入力c1 bcは124の縦棒で、バックスラッシュ92のc1 9cとは異なっていた。固定Nativeの同-overlong-replacement-quote-native.jsonの6件から確認し、元の縦棒3入力も期待をNativeへ合わせて保持し、正しいバックスラッシュ3入力を追加した。同-overlong-replacement-green.logは2追加test成功、既存29testも同-existing-unit.logで成功。Engine/Ex全featureは同-replacement-crates.logで成功した。
- 通常のCR/バックスラッシュは中間文字列へ引用して出し、構造上のLFをCAR、行内NULをNLとして扱う。非正規ASCII捕捉は一つの文字値としてcase制御を消費して再符号化する。最後に引用と行分割を解釈し、非正規NUL由来の中間NULでは出力を止める。未一致の元byteや検索captureは変更しない。
- 同-overlong-replacement-checksは07:57:55.972755Z returncode0。workspace/all-features898 tests/failed0/ignore0、fmt、workspace/all-targets/all-features clippy -D warnings、全feature/driver build、両生成器--check、ci.sh sh -nが成功した。Rootに新依存やI/O以外の副経路は追加していない。
- 新しい同-overlong-replacement-first-nativeは同じsession68095で08:04:10.290228Z returncode0。全128×3本文×10置換と、NUL/LF/CR/バックスラッシュのundo/redo80件の計3,920件で、実load_file→Editor→:s→実:w!保存の全保存byte/cursorが一致し、Native側のエラーも0件だった。全Native/Rust fieldをtarget/overlong-substitute-differential.jsonへ保存するが、新しいgateの比較範囲を全register/markへ広げない。
- 旧963全状態の同-overlong-replacement-existing-nativeも同じsession7209で08:05:13.580815Z returncode0、本文/cursor/43register/71mark/元file bytesが全件一致。同-overlong-replacement-case-bytesは07:57:24.484153Z returncode0、12本文/10保存一致と設計上のLatin1拒否2件を維持した。
- 最初の同-overlong-replacement-ptyは新しいRoot binaryのbuild前に起動してしまい、そのrun中のbinary更新をmtimeで確認した。観測timeoutで再試行したのではなく、対象版が混在することを証明してPython子PID3357229へSIGINTを送り、finallyでchildを終了した。同runは07:58:16.429178Z returncode-2となり、成功へ数えない。理由/PIDは同-overlong-replacement-pty-superseded.json、旧PID消滅も同-retention.jsonへ保存した。正式build完了後の同-overlong-replacement-built-ptyは08:02:54.202988Z returncode0で元99比較/97保存/readonly保持1/設計上の拒否1/全termios復元を確認した。
- 純粋Parserのtarget/呼出経路/再export/fuzz lockとRegexのAST/固定文字表は同-overlong-replacement-parser-scope.jsonでhash不変を確認した。旧67 source manifestは18変更と新cells.rsを含むため、全manifestが同一とは扱わない。今回の引用/置換runtimeのfuzzや、最新cloneの全CI/リリース性能を実行したとは扱わない。
- 最終の同-overlong-replacement-expanded-ptyは同じsession55113で08:07:50.695831Z returncode0。元99比較を一字も変更せず先頭に保ち、捕捉/行内NUL/CR改行/バックスラッシュの引用/case変換/未一致NUL保持の7保存を追加した全106比較が成功した。104保存一致/readonly保持1/設計上の拒否1、全termios復元を確認した。
- 10変更ファイルを監査する。Rust3は2先行テスト/898 workspace/3,920実保存とcursor/963全状態/106ptyへ、Python2とci.shは元99 fixture/元CI順序保持/全3,920件/新106/sh -nへ、文書4は中間表現/原典/fixture訂正/terminal値と残件へ対応する。全hashとreport、Parser closure、旧pty中止理由を/tmp/rust-vim-overlong-replacement-audit.jsonへ保持する。全Rust sourceは正式checks開始前から不変。依存、既存99pty/963差分の入力とfield、seed/corpus/artifacts、既知差異リスト、ignore/allow、timeoutは変更していない。新設単体の入力訂正はNativeの6観測と全6ケースで別途保持した。Python生成cacheだけ除去する。通常検索/置換の追加の全状態/境界、:s確認/区切り、Native不安定10件、シェルテストの一過性失敗の原因、M3他/M4/M5/最新clone全CI・リリース条件は未達。人の確認待ち5件、goal active/PARTIAL。


## M3 :normalの入力キューと完了処理（2026-11-07、継続中）

- 前turnは23bf17bで置換捕捉を実装・検証・コミットしたためprogress。作業指示/現在/次を再読した。:sの対話確認には実行の入力待ちとEx継続の変更が必要なため、独立したM3未完了項目の:normalへ進めた。全体M0〜M5/リリース条件、質問/外部送信/agent委譲なし、人の確認待ち5件を維持する。
- 固定Nativeの/tmp/rust-vim-normal-contract-native.jsonの8観測で、現在列、明示rangeだけの行頭位置、削除後も元の反復数、未完Insert/演算子の終了、完了したVisualの維持を確認した。先行単体4件は同-ex-normal-red.logでreturncode101（未完normal後にtyped xを送るケースだけは元から成功）。InputQueueへ内部完了アクションとNormalFrameを追加した。最初は存在しないactive_buffer/execute_normal_escape呼出しでコンパイル失敗し、既存のwindow buffer/consume_keyへ接続した同-compiled-green.logは成功した。
- 追加単体は型付き後続キーの隔離、保存待ちからの再開、空/範囲外API拒否、1,000行での量子単位のyield/実Ctrl-C/単一undoを検証した。Engine/Ex全featureも成功。Rootのex-driverへ任意のEx文字列と準備registerを渡す--commandsを追加したが、元のキー入力方式と出力fieldは保持する。
- 最初の全1,200入力の同-ex-normal-first-nativeは08:27:20.805498Z returncode1、1差だけだった。参照ツールのnr2char(0)は空文字で、Nativeにはxxだけ、RustにはNUL xxが配送されていた。同-ex-normal-string-contract.jsonで長さ0/引数normal! xxを独立確認し、keymap.hの80 ff 58と同-keyzero-native.jsonの独立入力で正しいNULキーの挙動を確認した。differential.pyのNUL配送だけをK_ZEROへ修正した同-ex-normal-keyzero-nativeは08:37:19.362284Z returncode0、全1,200の本文/cursor/43register/71mark/元file bytesが一致した。入力や期待fieldは除去していない。
- 40境界を加えた同-ex-normal-final-nativeは08:46:34.074284Z returncode1。空文字のケースでNativeは0byteなのにRoot側のfixtureがLF一つを作っていた。元の差は同-ex-normal-empty-fixture-failures.jsonへ保持し、入力側のファイル生成を同じ0byteへ修正した。Nativeの期待本文やmarkをRustへ合わせる変更ではない。
- 実装の追加点検で、暗黙のEscapeが回数付きInsertの再入力をprependする前にNormalを完了させる欠陥を見つけた。同-ex-normal-count-red.logは%normal 3iXで期待XXXabc/XXXdef/XXXghiに対しXabc/3iXdef/Xghi、returncode101。Insertを閉じる前に次の完了アクションを置き、生成された再入力が尽きるまで待つ同-count-green.logは9単体すべて成功し、undo/redoも一致した。
- 修正前の同-ex-normal-checksは08:37:02Z returncode0で906 Rust。修正後の正式な同-ex-normal-verified-checksは08:49:38.085300Z returncode0で907 tests/failed0/ignore0、fmt、workspace/all-targets/all-features clippy -D warnings、全feature/driver build、両生成器--check、ci.sh sh -nが成功した。
- 先行する既存回帰は、同-ex-normal-existing-substituteが08:48:57.425350Z returncode0で963全状態、同-macroが08:45:21.063463Z returncode0で895全状態、同-undoが08:44:29.813470Z returncode0で809全状態、同-ptyが08:46:16.701566Z returncode0で112比較に成功した。これらは回数付きInsert修正前のrunであり、最新版全sourceで再実行したという証拠へ読み替えない。907件の正式runと最終のNormal/pty/性能は修正後のsourceへ分ける。

- 最終の同-ex-normal-verified-nativeは同じsession32036で08:56:04.759769Z returncode0。元1,200入力を先頭へ保持し、40境界と回数付きInsert等48件を追加した全1,288件で、本文/cursor/43register/71mark/元file bytesが一致した。NUL配送と空ファイルfixtureの訂正は独立したNative証拠へ対応し、比較fieldや元の入力を削除していない。
- 同-ex-normal-verified-ptyは同じsession29368で08:55:41.698018Z returncode0。元106比較を保持し、後続Ex入力をまとめて配送する6件と回数付きInsert/単一undoの3件を追加した全115比較に成功した。113保存一致/readonly保持1/設計上のLatin1拒否1、全termios復元を確認した。
- 同-ex-normal-verified-benchは08:53:17.640298Z returncode0、cargo bench --workspace --all-features --lockedを完走。同-ex-normal-performanceも同じsession43657で08:55:33.083805Z returncode0。100,000,000 bytes/80×24/warm cache、全10条件×100 samplesで起動max2.770847ms/p99 2.438299ms、読込max ASCII177.523781/Unicode233.210098/単一行218.070149ms、入力p99最大0.916854ms/sample最大0.938464msと全絶対目標を満たした。通常挿入/Backspaceの測定であり、任意のNormalコマンドや最新cloneの最終性能を証明しない。raw JSONとreleaseは/tmp/rust-vim-ex-normal-performance.json、同-ex-normal-releaseへ保持する。
- 16変更ファイルを監査する。Rust7は先行失敗/907 workspace/1,288全状態/115pty/性能へ、Python3とci.shはNULの独立検証/元106 fixture保持/追加gate/sh -nへ、文書5は実装契約/原典/実測と残件へ対応する。全hash、terminal report、全1,000性能samplesの再計算、純粋Parser closure、回数付きInsert修正前の既存回帰の範囲を/tmp/rust-vim-ex-normal-audit.jsonへ記録する。Rust sourceは正式checks開始前から不変。依存、既存corpus/seed/field/artifacts、既知差異、ignore/allow、目標/timeoutは変更しない。生成Python cacheだけ除去する。:normal項目だけを完了し、M3残件/M4/M5/最新clone全CI・リリース条件は未達、人の確認待ちは既存5件、goal active/PARTIAL。


## M3 global/vの2パス実行（2026-11-07、継続中）

- 前turnは82ac594で:normalを実装・検証・コミットしたためprogress。作業指示/現在/次を再読し、依存するglobal/vの2パス・行印追従・一回undoへ進む。全体M0〜M5/リリース条件、質問/外部送信/agent委譲なし、人の確認待ち5件を維持する。
- 先行5単体は/tmp/rust-vim-global-red.logでreturncode101、未実装globalにより全件失敗。固定Nativeの同-global-contract-native.jsonと同-global-errors-native.jsonで:v!のE477拒否、範囲付き再帰のE147、削除・移動・挿入、global内の置換一致なしを確認した。初めの.,+1dの期待と:v!の成功期待はNativeを誤解していたため、元入力は保持して削除結果と拒否テストへ訂正した。
- coreの一時行印は名前付きマーク/undo保存から分離し、Transactionの行変更規則で移動/挿入/削除へ追従する。engineはGlobalStepをキューへ置き、normal/マクロ/非同期Ex完了後に次の印へ進む。global内では前位置マークを繰り返し保存せず、Normalの完了でundoを閉じない。先行8単体はI/O成功/失敗/実Ctrl-C後の遅い応答/後続Typedキーも通過。初回はPreviousSubstituteのprivate field参照でコンパイル失敗し、検索式スロットと置換文字列/flagsを分離して接続した。追加のI/O失敗テストも実在しないIoError::ReadOnlyでコンパイル失敗したため既存のIoError(String)へ訂正した。
- 同-global-first-checksは09:06:11.205942Z returncode0、当時913 Rust/ignore0、fmt/clippy/build/生成器--check/sh -n成功。追加2テスト後の正式checksとNative/pty/性能は別途追跡する。
- 最初の全840件の同-global-first-nativeは09:09:07.044706Z returncode1、837一致/3差。3件は同じ「:s/x/X/の後に:g/y/ | s」のundo/redo違いで、省略printを先頭barへ接続できないことが原因だった。全結果を/tmp/rust-vim-global-first-differential.jsonへ保持した。先行同-global-bar-red.logで再現し、print→後続Exを既存Executorで順に実行する同-bar-ready-green.logは9単体成功。最初の接続はrv-exに直接依存のないrv_core::Posを参照してコンパイル失敗したため、既存Window.cursorの公開型を使う形へ訂正し、依存は増やさない。
- 初期行選択はRegex.findが後方の一致行まで走査する結果を保持し、一致なしの各行で残り全文を再走査しない。元840入力を先頭へ維持し、空print継続/途中undo/複数行/移動/コピー等48境界を追加した888件で正式検証する。比較は全43register/71mark/本文/cursor/元file bytesを維持する。
- 888件へ拡張した同-global-second-nativeは09:14:43.088740Z returncode1、Native観測のstate.json待機timeoutで終了。同-global-third-nativeも09:22:28.522774Z returncode1、追加したcheckpointにより864（normal Vjdの末尾Visual）と特定した。単なる観測時間切れで動作中のプロセスを再起動したのではなく、どちらも同じハンドルのterminal1を確認した。部分結果は同-global-partial-differential.json、入力は同-global-current-case.jsonへ保持した。初期の独立診断は/tmp/rust-vim-global-boundary-probe.jsonと各logへ残す。
- Nativeの独立同-global-late-contract-native.jsonでは864の最終modeはVで本文は空。状態採取のコロンにVisualの範囲が入ってletが拒否されていたため、新しいglobal比較だけはCtrl-Uで観測用範囲を消す。Rootも同じ観測開始に相当するVisual終了を行う。元の入力と43register/71mark/本文/cursor/file bytesは維持する。既存の参照呼出しとRoot出力はオプション未指定時に変えない。
- 追加の実装の欠陥も独立の同-global-late-red.logで再現した。未処理行をMoveしたときの一時印消滅、全行削除後の最後の印の保持、置換後のglobal終了時の行頭補正を直すと同-late-green.logは13単体成功。明示Script EscapeはExを実行し、入力終端の暗黙Escapeは破棄することも同-global-escape-contract-native.jsonで確認した。Ex中Ctrl-Rでレジスタ名を待つ処理も同-command-register-ready-red.logで再現後に接続した。
- 完了Visualのuをundoとして流さず小文字化する経路を接続した。独立72観測では初回に、replacement中間引用文字列を最終化せずLFを失うpanic（同-visual-lower-observed-probe.log）、その後37件の操作マーク/undo予約差を検出。行ごとにSubstituteポリシーと事前undo予約を使い、変換前の末尾byte列を操作マークへ保持すると、同-visual-lower-third-probe.logは全72状態一致。全入力と観測を同-visual-lower-probe.jsonへ保持する。ドット反復も既存の変更記録へ接続し、単体を追加した。元888入力に72小文字化と9ドット反復を追加した全969入力を正式gateとする。
- 同-global-boundary-final-probe.logは追加48境界の全状態/file bytesが一致し、同-global-lower-repeat-unit.logは16単体成功。元840/追加48/小文字化72/反復9のいずれも削除しない。同-global-final-frozen-source.jsonに19 Rust sourceのhashを固定し、正式checks/969全状態/既存normal1,288/置換963をそれぞれ同-global-final-*で追跡する。それ以前の913/916/917 Rust、124pty、bench、normal1,288/置換963の成功は最新版の全sourceの証拠へ読み替えない。
- 同-global-observed-nativeは同じsession27756で09:32:20.525874Z returncode0、888全状態/file bytes一致。ただし独立の小文字化診断中にdriverの版が変わったため、最新版全sourceを固定した正式gateへ流用しない。固定ソースで969件を同-global-final-nativeとして新たに実行した。
- 小文字化の行区切りを最終化した後も操作マーク等37差があったため、先行の72入力を保持して原因を診断した。行単位の原byte保持、変換前の末尾byte列、変更なしでもundo予約する修正後、同-visual-lower-third-probe.logは72全状態一致。小文字化はドット反復の既存記録へも接続し、全16単体が成功した。
- 正式同-global-final-checksは09:32:55.188046Z returncode1、clippyのcollapsible_ifで停止した。入力条件も本体も同じままifを一つへまとめた同-global-verified-checksは09:34:52.017066Z returncode0、workspace923 tests/failed0/ignore0、fmt、全target/全feature clippy -D warnings、build、sh -n成功。969/normal1,288/置換963の比較は同じハンドルを追跡中で、この構文整理前に開始したことを同-global-lint-only-scope.jsonへ明記する。Native入力/field/期待値や挙動の変更はない。
- 正式同-global-final-nativeは同じsession76224で09:37:08.763602Z returncode0。元840入力、追加48境界、小文字化72と反復9の全969件で本文/cursor/43register/71mark/元file bytesが一致した。同-global-verified-benchも同じsession4576で09:37:59.317758Z returncode0、cargo bench --workspace --all-features --lockedを完走した。正式な絶対値判定は100 MB/全10条件×100 samplesの別gateで行う。
- 原byteの追加点検/tmp/rust-vim-raw-visual-lower-probe.logは128実保存中128差を再現した。case変換に渡したraw proxyを通常のUTF8文字として出力していた。17番目の先行同-global-raw-lower-red.logでもvalue0で原byte消失を確認した。swapcharsは変更前の文字幅を残りbyte数から引き、swapcharのASCII経路は先頭byteだけを上書きする。非正規uppercase ASCIIでは後続のcontinuationが残り、その反復では末尾Bが小文字化されないこともNativeから確認した。
- 元byte列のままVimのscalar/構成文字幅を走査する専用の小文字化へ変更した。同-global-raw-lower-green.logは17単体成功。同-raw-visual-lower-fixed-probe.logは全128保存差0、同-visual-lower-final-probe.logも元72全状態差0。同-global-raw-case-nativeは09:46:08.781239Z returncode0、正式scripts/differential-visual-case-bytes.pyで元128入力すべての実load/実保存byteとcursorが一致した。CIにも追加し、元124ptyへraw2保存を追加した全126比較を登録した。
- 修正前の正式な既存回帰も同じハンドルで終了を確認した。同-global-final-normalは09:38:32.817472Z returncode0で1,288全状態、同-global-final-substituteは09:40:40.786961Z returncode0で963全状態、同-global-verified-ptyは09:40:46.645344Z returncode0で124比較/122保存/readonly保持1/設計上のLatin1拒否1/全termios復元。raw専用小文字化以外の実行経路は変更しないが、これらを修正後の全sourceで再実行したという証拠へは読み替えない。
- 修正前の同-global-performanceは09:39:26.735242Z returncode0、100 MB/80×24/warm cache/全10条件×100samplesが全目標を満たした。このrelease版はraw小文字化修正前のため、最新版性能の値へ流用しない。修正後の正式gateを別に実行する。
- 原byte修正後の正式同-global-raw-verified-checksは09:47:21.854524Z returncode0。workspace924 tests/failed0/ignore0、fmt、workspace/all-targets/all-features clippy -D warnings、全feature/driver build、両生成器--check、ci.sh sh -n成功。19 Rust sourceはこの正式checksの開始前から固定し、修正後の969 Native/126pty/release benchも同じ版で進める。
- 原byte修正後の同-global-raw-verified-nativeは同じsession7693で09:51:05.376018Z returncode0、969全状態/file bytes一致。同-global-raw-verified-ptyも同じsession10494で09:52:33.331659Z returncode0、元115比較を保持したglobal9/raw2追加の全126比較が成功した。124保存一致/readonly保持1/設計上のLatin1拒否1、全termios復元を確認した。
- 同-global-raw-verified-benchは同じsession82611で09:49:43.194561Z returncode0。正式同-global-raw-performanceは同じsession94367で09:51:38.347491Z returncode0。100,000,000 bytes/80×24/warm cache、全10条件×100samplesで起動max2.775844ms/p99 2.672352ms、読込max ASCII167.081559/Unicode208.953384/単一行203.512298ms、入力p99最大1.018301ms/sample最大1.040322msと全絶対目標を満たした。通常挿入/Backspaceの測定であり、任意のglobalコマンドや最新cloneの最終性能の証明ではない。raw JSONとreleaseは/tmp/rust-vim-global-raw-performance.json、同-global-raw-releaseへ保持し、SHA256=1fa9cb7a7ad1f5a1487c481168f282ccb510a06f8acc102cd191a11cb0bf9194。
- 29変更ファイルを監査する。Rust19は先行失敗/924 workspace/969全状態/128実保存とcursor/126pty/性能へ、Python4とci.shは元840入力/115pty/既存CI順序/field保持/Nativeモードの独立観測/新gate/sh -nへ、文書5は契約/原典/実測と残件へ対応する。最新19 Rust sourceは正式checks開始前から不変である。全hash・terminal値・比較field・1,000性能sample再計算・純粋Parser closure・修正前の既存回帰の範囲を/tmp/rust-vim-global-audit.jsonへ保持する。依存、既存corpus/seed/field、fuzz lock、既知差異、ignore/allow、目標/timeoutは変更しない。Python生成cacheだけ除去する。global/v項目だけを完了し、M3残件/M4/M5/最新clone全CI・リリース条件は未達、人の確認待ちは既存5件、goal active/PARTIAL。


## M3 確認付き置換（2026-11-07、継続中）

- cf6529cの次として`:s`のc flagを実装中。y/n/a/q/l、Escape/実Ctrl-C、元行を保持した同一行の再検索、改行replacement、表示用preview、後続Ex/global/normalの継続を接続した。全体M0〜M5、残件と人の確認待ち5件は維持し、:s/置換文字列のチェックはまだ閉じない。
- 固定Native独立27観測でTyped確認のundoは確定した行ごとに分かれ、a以降は同じgroupになることを確認した。global内でも対話的確認は単一undoの例外である。Native原典ex_cmds.cとundo同期の契約に合わせる。独立screen観測では受理済みprefixを暫定表示し、行頭の空一致は反転せず、EOLの空一致は仮想cellを反転する。
- 最初の186全状態は28差、操作mark修正後は11差、EOL cursor/空一致/改行prefixのmark修正後は1差だった。元入力/全43register/71mark/本文/cursor/file bytesは保持し、全観測を/tmp/rust-vim-confirm-{first,marks,boundaries}-differential.jsonへ保存した。最後の差はlで改行を挿入した際の変更markの行で、確定した最終行へ更新する修正後に同じ186をconfirm-scroll-native/session35988で実行中。
- 先行Ex単体は段階ごとに失敗を記録し、最新/tmp/rust-vim-confirm-scroll-unit.logは9成功/ignore0。表示3単体中、折り返し行のCtrl-Y制限1件が失敗した。原因はmeasure(cursorあり)がカーソルで計測を止めること。Native独立/tmp/rust-vim-confirm-scroll-native-proof.jsonで高さ5/幅80/240文字の行全体が収まらない場合はtopline4を保ち、topline5からは4へ動くことを確認した。行全体の計測へ修正し同じテストを再実行する。非同期scroll応答のrequest照合、回答の待機、Ctrl-C後の遅い応答拒否の単体は成功した。
- 最新workspace/clippy/既存置換963/global969/normal1288/pty/性能はまだ未実行。旧crateテスト成功や過去性能を今回の全sourceの証拠へ流用しない。既存のNative不安定10件とシェルtest一過性失敗の原因も維持し、goal active/PARTIAL。

- confirm-scroll-native/session35988は10:36:15.358814Z returncode0、元186の全状態/file bytes一致。表示スクロール修正後3単体も成功。confirm-first-workspace/session77807は10:37:14.811116Z returncode0、936 Rust/ignore0、fmt/clippy/build/生成器--check/sh -n成功。以後のCtrl-C等の修正前の証拠であり最新版の正式gateには流用しない。
- 371へ拡張した最初のrunは198でNativeのqのregister待ちに入り状態採取できず、terminal1を確認。元入力と部分観測を/tmp/rust-vim-confirm-expanded-partial-differential.jsonへ保持した。追加ケースだけ観測用Escapeを両実装へ等しく配送し、元186は変更しない。観測修正版は371全件を採取し9差を検出した。本文/fieldは削除しない。/tmp/rust-vim-confirm-expanded-observed-differential.jsonへ保持。修正中にdriverを更新したため、このrunは診断であって最終版の正式gateではない。
- 実Ctrl-Cではu_savesubがgot_intで行保存に失敗し、同一元行の未確定prefixは捨てる。空のundo headerだけ残し、既に挿入した改行prefixや確定済み行は残る。独立Native12観測は/tmp/rust-vim-confirm-interrupt-native.json。先行単体の同-interrupt-red.logから再現し、取消時の未確定row commitを除去した。空headerのcore単体は同-empty-header-red.logでAPI不在の失敗後、同-empty-header-green.logで成功。
- 混在回答の複数行newlineで元行の未変更prefixを挿入行へ含めない欠陥、確認後に続くnormalがundoを早く閉じる欠陥、:&/:~が未実装だった点を同-expanded-red.logで再現した。元行prefixを含めてから保持元行の先頭へ削除範囲を広げ、normal開始時の無条件closeを除去し、Typed開始キーの既存同期を使う。:&/:~はparser/executorへ登録し、前回replacementと既定flagsを使い、~は検索patternを選ぶ。初回command.definitionの誤参照はcommand.commandへ訂正し、preliminary scannerも記号を受理する。同-expanded-scanner-green.logは13単体成功。
- 現在185追加境界をconfirm-expanded-boundary-probe/session61326、17実端末確認をconfirm-pty-boundary-fixed/session24309で診断中。旧ptyはANSIがcell間に入る採取と、回答同期不足、Ctrl-Eで画面不変時に出力を待つ採取の欠陥を分けて記録し、timeoutを緩めずに観測方法を修正した。NativeのCtrl-C差は期待をRustへ寄せず、独立Nativeと先行失敗テストに基づいて修正した。
- 既存global969は10:44:27Z成功したがrun中にdriverが変わったため正式gateにしない。既存normalと置換はdriver再build中の一時的なファイル不在でterminal1。これらの診断ログを保持し、正式runではdriverを固定して再実行する。旧126pty/session64212は同ハンドルを追跡する。
- :&/:~で純粋parse closureを変更したため、古い30分証拠の最新版への流用を止め、confirm-alias-ex-parser-fuzzで新たな30分runを開始した。既存corpus/seed/artifact/lock、1800秒下限、各timeout/RSS/件数、比較fieldは維持する。

- confirm-expanded-boundary-probe/session61326は10:46:33.719890Z returncode0、追加185全状態が一致。confirm-alias-mark-probe/session10556は10:47:11.252424Z returncode0、別の追加51全状態が一致した（診断scriptの末尾表示422は生成全体数、実観測は51）。正式gateは元186+追加185+alias/mark51の422全件を別に実行する。
- confirm-pty-boundary-fixed/session24309は10:45:17.939721Z returncode0、17保存が一致。元17を保持し原byte全128列を追加したconfirm-pty-raw/session14649は10:47:28.382138Z returncode0、全145保存/確認待ち/termios復元が一致した。Native Ctrl-Cの期待訂正は独立12観測とu_savesubのgot_int経路に対応し、同-inputの旧期待も/tmp/rust-vim-confirm-pty-unsynchronized.pyへ保持する。
- confirm-boundary-workspace/session35649は10:46:56.848589Z returncode0、941 tests/failed0/ignore0、fmt、workspace/all-targets/all-features clippy -D warnings、全feature/driver build、生成器2種--check、sh -n成功。以後Rust source118ファイルを/tmp/rust-vim-confirm-frozen-source.jsonへ固定し、正式確認422/session79125、既存normal1288/session91244、置換963/session81646、global969/session14548、旧126pty/session51739を実行中。先行した旧126pty/session64212は10:45:58.297939Z成功したがdriver/binary更新中の診断であり正式gateへ流用しない。
- 独立confirm-interrupt-full-state-probe/session8011は12全状態が一致した。実Ctrl-Cで空header/挿入prefix/確定行を分け、undo/redoを含めて観測した。正式release benchはsession97196で実行中、絶対性能の別gateはbench後に最新版releaseへ行う。
- 未解決のNative byte10件の原因をさらに切り分けるため、固定参照sourceを/tmp/rust-vim-confirm-native-asanへコピーし、同じbig機能のASan版を新規構築中（confirm-build-native-asan/session90979）。通常の基準binary/source/corpusは変更しない。新規aliasで変更した純粋Ex Parserの30分fuzzはsession25264で進行中。いずれも同ハンドルをterminalまで追跡する。

- 正式confirm-final-native/session79125は10:50:36.589644Z returncode0、元186/追加185/alias・mark51の422全状態と元file bytesがすべて一致。Rust sourceは正式941件のchecks開始前から固定し、最新118ファイルのhashを維持する。正式release bench/session97196は10:50:33.049241Z returncode0。release build/session14271も10:51:01.092491Z成功し、100MB/全10条件×100samplesの絶対性能はsession22615で実行中。
- Native ASan build/session90979は10:50:24.052381Z returncode0、別buildはbig/GUIなし/Xなし/ASanで構築した。通常参照のregex/ex_cmds/mbyteの4原典hashは完全一致する。全44元入力を保持し、通常固定binary3回ずつ132観測+ASan44観測の計176を行った同-native-asan-probe/session94294は10:51:02.530112Z returncode0。元の不安定10ケース0/1/2/3/8/9/10/11/17/18すべてでASan heap-buffer-overflowを検出した。前8件はfind_match_text→utf_ptr2charの行外読み、後2件はex_substitute:4551のreplacement中間出力の行外読みである。全stderr/入力/実保存byte/返値/binary hashは/tmp/rust-vim-confirm-native-asan-probe.json、4source一致とfault集合は同-summary.jsonへ保持した。これはNative未定義動作の原因の証拠であり、10件を一致/許可差へ振り替えない。元の44件診断も非0を維持する。

- confirm-final-normal/session91244は10:53:17.462910Z returncode0で1,288全状態一致、同-global/session14548は10:51:53.247342Z returncode0で969全状態一致、同-substitute/session81646は10:55:26.008583Z returncode0で963全状態一致、同-pty/session51739は10:53:21.636244Z returncode0で元126比較/124保存/readonly保持1/設計上のLatin1拒否1/全termios復元を通過した。
- confirm-performance/session22615は10:52:48.855174Z returncode0。100,000,000 bytes/80×24/warm cache、全10条件×100samplesで起動max2.804612ms/p99 2.793553ms、読込max ASCII166.416496/Unicode219.463318/単一行204.709586ms、入力p99最大0.613639ms/sample最大0.835571msと全目標内。raw JSONとreleaseは/tmp/rust-vim-confirm-performance.json、同-confirm-release（SHA256 bcac91e94d6d1e56f53027427ab633b77eee33b62832e2eeee3811c60b18a291）へ保持する。確認処理の任意の巨大入力や最終clone性能の証明ではない。以下の1行mark修正前のreleaseである。
- 追加のマクロ診断16入力の先行runはcase14でNativeが末尾Insertのままになり観測できずterminal1。元入力と先頭14観測を/tmp/rust-vim-confirm-macro-partial-differential.jsonへ保持した。case5/8はすべての本文/他fieldが一致し、前位置markだけが異なった。確認終了時に既存のcheck_pcmarkを呼ばず、開始位置へ戻ったときの以前のmarkを復元していなかった。先行同-macro-red.logでyqのbyte1対0を再現し、finishへ同じ1行を接続した。観測用Escapeは両実装へ等しく付け、16の元入力と全fieldを保持する。既存422へ16を末尾追加した438件で正式確認を更新する。
- 1行mark修正前の118 runtime hashは/tmp/rust-vim-confirm-before-macro-frozen-source.jsonへ保持し、最新同-confirm-frozen-source.jsonとはconfirm.rsの1ファイルだけ異なる。追加単体1件も加え、正式checksをconfirm-macro-verified-checks/session85091で実行中。先行941件/422/145pty/126pty/既存回帰/性能を、修正後の全sourceで実行したと読み替えない。30分Ex Parser fuzzは純粋parse closureがこのruntime mark修正で変わらないため、同じsession25264を追跡する。

- マクロのmark修正後、confirm-macro-observed-probe/session11444は10:57:21.985575Z returncode0、元16入力の全状態一致。confirm-macro-verified-checks/session85091は942 tests/failed0/ignore0とfmt/clippy/buildを通過した。ただし追加のglobal前位置診断18件中9件が失敗した（/tmp/rust-vim-confirm-global-mark-probe.json）。Gggで以前のmarkを持ってglobalを開始すると、最初の確認行でcheck_pcmarkを呼ぶことが早すぎ、開始位置のmarkが以前の末尾行へ戻っていた。先行単体同-global-context-red.logでrow0対row2を再現した。
- Nativeのglobal_busy下ではnormal_cmdの外側の完了までcheckpcmarkを行わない。engineでは各内部コマンドも同じcheck_pcmarkを呼ぶため、共有helperをglobal有効中は保留し、cancel_globalでglobalをtakeして最終行頭補正した後に一度だけ呼ぶ。確認だけの局所条件へ閉じず、同じ原因を持つ同期置換/Normal/行操作の内部呼出しも同じ規則にする。単一対象行で開始位置へ戻る場合の別18観測は同-global-single-mark-probe/session52039で10:58:14.264642Z returncode0、Nativeが以前のmarkを復元することを確認した。
- 元438入力の後ろへ複数対象行/単一対象行の前位置36ケースを追加し全474件にした。最新Rust sourceはconfirm.rsのmark確定、marks.rsのglobal保留、ex_global.rsの完了時確定を含み、固定manifestは同-confirm-frozen-source.jsonへ更新、直前版は同-confirm-macro-frozen-source.jsonへ保持した。追加単体を含む正式checksはconfirm-context-verified-checks/session34032で実行中。合格後は474全状態/元969global/元1288normal/元963置換/元126pty/145確認pty/release性能を最新版で行う。入力/field/既存corpus/seed/artifacts、既知差異、各目標とtimeoutは削らない。Ex Parserの純粋closureは変わらずsession25264を継続する。

- confirm-context-verified-checks/session34032は10:59:21.222376Z returncode0、943 Rust/failed0/ignore0とfmt/clippy/build/生成器--check/sh -n成功。共有global mark修正後の正式confirm-context-native/session53774は11:03:03.275523Z returncode0で474全状態、同-global/session2930は11:03:55.431073Z returncode0で969全状態、同-normal/session44656は11:05:19.758113Z returncode0で1,288全状態、同-substitute/session23624は11:07:28.853854Z returncode0で963全状態、同-pty/session46408は11:05:24.306565Z returncode0で元126比較、同-confirm-pty/session43433は11:00:46.095990Z returncode0で145実保存が一致した。いずれも全比較field/termios復元を維持する。
- 同-context-bench/session49760は11:02:33.653044Z returncode0、同-context-performance/session93109は11:05:04.494017Z returncode0。100 MB/全10条件×100samplesで起動max2.640774ms/p99 2.636736ms、読込max ASCII173.041962/Unicode212.078790/単一行206.526499ms、入力p99最大0.880130ms/sample最大1.084681msと全絶対目標を満たした。raw JSON/releaseは/tmp/rust-vim-confirm-context-performance.json、同-context-release（SHA256 d096a9b5899ec9096bf384f8d17028e3291892b72660c9eab8c5c0d4dde8ac63）へ保持する。
- 最終レビューで:&!/:~!を拒否しない漏れを見つけ、独立Native4観測の同-alias-force-native.jsonでE477を確認し、同-alias-force-red.logで本文が変更される失敗を再現した。実行入口でforceを拒否し前回flagsや本文を保持する。変更はrv-ex/src/substitute.rsの3行だけで、従来の:sはparse時にforce=false（!は区切り文字）なので旧経路へ入る。以前の証拠を最新版の全sourceと読み替えず、同-force-verified-checks/session50623で944 Rust/ignore0、fmt/clippy/build/生成器--check/sh -nを再実行し11:07:58.511719Z returncode0で完走した。
- 元474入力へこの強制指定6ケースを末尾追加した480件を最終確認とする。最新runtime118 hashは/tmp/rust-vim-confirm-frozen-source.json、直前版は同-confirm-context-frozen-source.jsonへ保持。confirm-verified-{native,substitute,global,normal,pty,confirm-pty,bench}として最新版の正式gateを開始した。純粋Ex Parserのclosureは変わらずsession25264を追跡する。
- 次項のマッピングは読むだけの計画を/tmp/rust-vim-mapping-implementation-plan.jsonへ保持した。新しいNative28入力の先行契約診断は14でmap!により観測用Ex文字列までマッピングされ、状態採取できずterminal1。先頭14の観測は同-mapping-native-contract.jsonへ保持する。この観測方式の制約を解消してからmappingを実装し、未完成のテストを成功扱いしない。repoのmapping実装はまだ変更していない。

- 最終confirm-force-verified-checksは11:07:58.511719Z returncode0、944 Rust/ignore0、fmt、workspace/all-targets/all-features clippy -D warnings、全feature/driver build、両生成器--check、ci.sh sh -n成功。以後Rust source118ファイルは固定し、3行のforce guard以外の最新mark修正をすべて含む。
- 最終confirm-verified-native/session90566は11:12:58.615432Z returncode0。元186/追加185/alias・mark51/マクロ16/global前位置36/強制指定6の480件で本文/cursor/43register/71mark/元file bytesが一致した。同-global/session15964は11:13:48.410173Z returncode0で969件、同-normal/session60701は11:15:12.752998Z returncode0で1,288件、同-pty/session86295は11:15:17.227436Z returncode0で元126比較を通過した。同-confirm-pty/session8364も11:10:39.054158Z returncode0、元17+非正規全128列の145実保存/確認待ち/端末復元が一致した。既存置換963/session70045だけを最終追跡中。
- 最終同-verified-bench/session56758は11:12:24.107126Z returncode0。同-verified-performance/session6926も11:14:52.801999Z returncode0。最新releaseの100,000,000 bytes/80×24/warm cache/全10条件×100samplesで起動max2.639894ms/p99 2.536750ms、読込max ASCII171.730194/Unicode218.079696/単一行206.414581ms、入力p99最大0.824101ms/sample最大1.022285msと全絶対目標を満たした。raw JSON/releaseは監査で/tmp/rust-vim-confirm-verified-performance.jsonと同-verified-releaseへ保存する。一般の挿入/Backspaceの計測で、巨大な確認付き置換や最終cloneの成功を証明するものではない。
- 新しい:&/:~を含む純粋Ex Parserの30分runも同じsession25264で11:15:47.891688Z returncode0、1,801秒/34,191,494回/artifact0/lock不変を確認した。開始後の4 runtime変更は上部「次の作業」に分離し、純粋Parser closureのhashを監査する。古い1,801秒/38,025,058回を最新全sourceの証拠へ流用しない。
- 次項のNative mapper観測はtimerによる採取を/tmp/rust-vim-mapping-timer-observer.pyで試作した。最初はtermios import不在でNative起動前に失敗した。修正後は元先頭14件と全fieldが一致し、map!のある14〜18も採取できたが、case19のQがExモードへ入り、feedkeysでの終了が処理されずterminal1となった。元28入力/先頭19結果/旧helperを保持し、終了だけ直接qa!へ変える独立診断はすぐ終了したがreturncode1を得た。固定Nativeのmain.c:1548とmessage.c:727ではExモード中の過去エラーをex_exitvalへ加えるため、次の作業でmode/error/終了コードを独立に保存して扱う。確認付き置換のrepo/test/corpusはこの観測試作では変えない。

- 最後の同-confirm-verified-substitute/session70045も11:17:20.591857Z returncode0、元963の全状態/file bytesが一致した。30分fuzz/全正式gateはすべて元のハンドルでterminal0を確認し、途中のtimeoutや誤った参照採取も別ログへ保持した。
- 29変更ファイルを監査した。Rust21は先行失敗/944 workspace/480確認全状態/既存963・969・1,288/145確認保存・既存126pty/性能へ、Python2とci.shは元186入力の先頭保持/全43register・71mark・本文・cursor・file bytes/新gate/sh -nへ、文書5は契約/原典/実測/残件へ対応する。既存のNative比較script/pty126 fixture/依存/lock/known-differences/human-verificationは変更していない。生成Python cacheだけ除去し、seed/corpus/artifactと失敗時の元観測は保持する。全hash・terminal report・全1,000性能sampleの再計算・純粋Parser closure・Native10件未達を/tmp/rust-vim-confirm-audit.jsonへ残した。最新release SHA256=36e29e7e9d940afdf594e31979432db32ce439c08ac820eaed965f1597464372。新しいignore/allowや目標/timeout緩和、Native期待のRustへの置換はない。
- :sと置換文字列の全体行は閉じない。全体M3他/M4/M5/最新clone全CI・リリース条件は未達、人の確認待ちは既存5件、goal active/PARTIAL。次はmappingの観測方式を確定してから、モード別trie・timeoutlen・noremapの先行失敗テストへ進む。


## M3 マッピング（2026-11-07、着手）

- 前の8badc07b43155bdcd2d0b2a66055feef2acc2528は944 Rust/480確認全状態/963置換/969global/1,288normal/145確認保存/126pty/最新release性能/30分Ex Parser fuzzと29file hash監査を通過し、clean worktreeでコミットした。全体M3/M4/M5と最新clone条件は未達、goal active/PARTIAL。次はtrie/timeoutlen/noremapへ進む。
- 調査範囲は既存InputQueue/drain_input/Timer/Parser/Ex command tableと、固定Nativeのnormal.c/getchar.c/map.c。Ex command tableにmap族は既に登録されており、parse closureを変えずExecutor内の実行helperへ接続する。計画はdocs/decisions.mdと/tmp/rust-vim-mapping-implementation-plan.jsonへ保持した。質問/外部送信/agent委譲なし、人の確認待ちは既存5件。
- 既存Native observerではmap!が観測コマンドを変えるため28入力の14で採取不能となった。timer callbackで全状態を採る方法では先頭14件が元と全field一致し、全28件を保持して観測できた。同-mapping-timer-calibrated-contract/session41603は11:20:42.845500Z returncode0。case19はQのExモードと前のE31でexit1になるため、その1件だけ独立観測・固定source根拠に合わせた。元入力/途中失敗/全fieldは保持する。
- 次は先行失敗テストを書き、既存キュー先読みにモード別trieと待機Timerを接続する。通常モードのg等の第2文字はno_mapping、自己prefixのRHSは最初の1文字だけnoremap、RHSのbar前空白は保持、unmapのRHS fallbackはモード集合全体でLHS不在のときだけであることをNative/sourceで確認した。

- 先行Ex5単体は最初RegisterNameの型参照を誤ってコンパイル失敗し、同じ入力/期待のまま既存RegisterName::newへ接続した同-mapping-runtime-red.logで5件すべてruntime失敗を確認した。Engine4単体は同-mapping-timer-red.logでAPI不在の失敗を確認した。trie/先読み/Typed LHS記録・undo/RHS Mapped再投入、prefix待ち・TimerId照合・literal fallback・最長一致・NormalEnd終端・Ctrl-C・再帰量子を接続した。最初のEngine lib宣言位置は//!より前でE0753となり、crate doc直後へ移して修正した。
- 同-mapping-engine-ready-green.logはEngine4単体成功。続けてExecutor内のprivate mapping helperからmap/noremap/unmap/mapclear各モード族と基本キー表記を接続し、同-mapping-ex-green.logはEx5単体、同-mapping-engine-connected.logはEngine4単体が成功した。query/属性/長さ/特殊キー/再帰・境界と実Native差分はまだ未達で、チェックは閉じない。
- 既存parse_nextはliteral属性のmap族もtrim_argumentで末尾空白を削っていた。NativeはRHSのbar直前空白を保持するため、同-mapping-parser-space-red.logで期待a b空白対a bを再現し、literal引数のraw保持条件を1行追加した同-green.logで成功した。parse closureが変わるため新seed mapping-trailing-spaceを追加し、旧seed/corpus/artifact/lockは減らさない。新しい30分Ex Parser fuzzは同-mapping-ex-parser-fuzz/session82106で11:33:04Z開始し、同じハンドルで追跡中。前コミットの同-confirm-ex-parser-result.json/run.logと区別し、現Parserの30分条件はこのrunの終了待ちである。
- 現在の未コミット実装はglobal mappingsの基本接続で、Engineのset_mappingは暫定的に50キー上限、CLIのNative byte長/属性/キーノーテーション境界はこれから厳密化する。属性は未対応を明示して黙って無視しない。全workspace/fmt/clippy/Native差分/pty/性能はこの変更後まだ実行していない。残るNative10件、M3他/M4/M5/最終clone条件は未達、人の確認待ち5件、goal active/PARTIAL。

- 第一回workspaceはfmt/clippyを通過したが既存parser単体の期待が末尾空白を除去しており失敗した。元の入力nmap x "ap | set nu " comment | q!は変えず、固定Nativeのmaparg('x','n',0,1)がrhs="ap空白を保持することを/tmp/rust-vim-mapping-original-space-native.jsonで独立確認した。元の期待ファイルも同-original-parser-expectation.rsへコピーし、期待文字列だけをNativeの通り訂正した。既存の個数/引用/後続comment検査は維持する。
- 最初の28全状態比較はcase25（default mapのVisual x）だけ失敗した。Visual parserがxを拒否していたため、同-mapping-visual-x-red.logで先行失敗を確認し、既存のVisual dオペレータへの別名として接続した。同-mapping-boundaries-green.logはmapping6/parser17単体が成功。同-mapping-boundaries-nativeは11:43:31Z returncode0で全28の本文/cursor/43register/71mark/file bytesが一致した。
- 初回Root比較JSONの保存先を再利用してしまい、完全な初回Root観測は上書きされた。これは保存手順の誤りであり原観測が残っているとは扱わない。Nativeの元28全状態、元入力/全差分を出した記録（同-visual-x-recorded-difference.json）、先行失敗unit/log、最初のterminal1は保持する。修正後の全28は同-mapping-boundaries-differential.jsonへ別名保存した。以後はRV_MAPPING_OBSERVATIONSでrunごとに保存先を必須指定する。比較field/元入力は除去しない。
- ex-driverはSetTimerを即時発火させず、任意のkey_delay_ms/finish_wait_msで仮想時刻を進めるよう接続した。既存呼出しの既定値は0で、出力fieldは変えない。新しいMode別map族×5、generic !族、マクロ境界を末尾へ足した196件をmapping-expanded-first-nativeで実行中。Pure Ex Parserの30分fuzzはsession82106を継続し、Visual parserとdriverのruntime変更を純粋parse closureへ混ぜない。

- 拡張196件の初回は記録停止Q/QQをmacroへ残す2差（同-expanded-first-differential.json）を検出し、最初に返すRHSキーまでの原打鍵を除去するよう修正して196件一致を得た。追加6件の同-record-chain-red-differential.jsonはNop/多段prefix記録3件とmmd境界2件の差を保持する。Nativeのlast_recorded_lenはNopを越えて累積し、mapdepthはキーが返るまで継続して++depth>=maxmapdepthで失敗する。先行同-chain-unit-red.logを経て最小開始offset/実キー消費時depth resetへ修正し、同-record-chain-green/session85451は12:32:47Z returncode0で6全状態一致。最新の幅修正後の同-expanded-width-fixed-native/session43593も12:33:27Z returncode0、元196全状態/file bytes一致。
- 左辺50キーという暫定検査をNative内部符号化50byteへ訂正した。固定Nativeの同-key-width-native.jsonとterm.c/map.cによりUTF8内0x80は3byteへescapeし、λ25/日16/😀8/U0080 12までを許すことを確認した。先行同-width-red.logはλ26で失敗、修正後同-width-green.logはEngine5成功。unmapのRHS fallbackにも先に長さ検査を適用し、長すぎる指定で元の定義を消さない。
- 実端末の入力入口がCtrl-r/h/j/c以外を捨てることを同-terminal-control-runtime-red.logと同-control-pty-red.log（Ctrl-Xでabcdefのまま）で再現した。helperの機械的抽出で一度key.modifiers参照を残しコンパイル失敗し、従来挙動のまま修正してruntime失敗を得た。crossterm0.29.0のraw1..26/0x1c..1f/NUL通知に合わせてControl正規化を拡張し、Ctrl-4..7は28..31へ戻す。修正後同-terminal-control-green.logはroot10単体、同-control-pty-green.logはbcdef保存とtermios復元に成功した。
- 同-error-boundary-first.jsonは追加6入力中3差を保存する。演算子待機を再帰失敗時にresetしていたこと、Visual text-object引数中Escapeで選択まで終了していたこと、Visualの:を拒否していたことが原因だった。先行同-error-boundary-unit-red.log/同-visual-ex-unit-red.logを経て、失敗時Parser維持、prefix待ちEscapeだけ引数取消し、Visual :で選択markと範囲をExへ渡すよう修正した。同-error-boundary-second/session25230は12:35:44Z returncode0、元6全状態一致。以後の元Normal/Visual等の正式回帰も必要である。
- 同-boundary-workspace/session50454は12:37:09Z returncode0、fmt/clippy/workspace全feature tests/build/生成器/sh -nを通過。ただし以下のControl/Meta表記とdriver変更前の証拠であり、最新全sourceへ読み替えない。
- 同-special-control-first.jsonは<C-8>をCtrl-Xへ誤簡約した差、driverのDELをChar127として配送した差、MetaのUnicode alias未登録を保持する。Native sourceと同-meta-alias-first.jsonから、Control未簡約文字を別Keyとして保持し、Meta ASCIIの簡約文字と物理Altを別定義へ登録した。左辺は簡約版→未簡約版の順で検査/登録するため、後者が50byteを越すと前者の定義だけが残るNative規則も保持する。右辺は簡約版を使い、listingでは内部の簡約aliasを隠す。先行同-control-digit-red.log/同-meta-alias-unit-red.logの後、同-meta-alias-unit-green.logはEx14成功、同-meta-alias-second/session81321は12:39:21Z returncode0で元7全状態一致。
- 新scripts/mapping_reference.pyはtimer callbackから全43register/71mark/本文/cursorを採り、cmapで観測用Exが変わる問題を回避する。原28/拡張196の全入力を同じ順にscripts/differential-mapping.pyへ埋め込み、記録6/エラー6/Meta7/Control8を末尾追加した。driverのphysical_keysは新gateだけが有効にし、DEL→Backspace/LF→Ctrl-Jを端末と合わせ、従来既定値と出力fieldは変更しない。同-production-first/session97229は12:40:58Z returncode0、全223の本文/cursor/43register/71mark/元file bytesとNative termios復元が一致した。旧DELの失敗を実装の成功へ読み替えず、元観測も保持する。
- 同-pty-first/session56716で17入力を実端末へ配送し、timeout literal/best・Ctrl-C取消し・noremap・undo・Ctrl-X/28/NUL/未簡約Ctrl8/Alt・Insert/cmap/normal!をNativeと保存byte/termiosへ比較中。属性/global-local/queryの残境界、最新workspace/元回帰/性能を完走するまでmapping各チェックを閉じない。
- Ex Parser fuzz/session82106は12:03:15Z returncode0、1,801秒/42,275,422回/corpus14,821/artifact0/lock不変。結果とlogを/tmp/rust-vim-mapping-ex-parser-result.json、同-ex-parser-run.logへコピーした。末尾空白を保持するpure parse closureの証拠で、途中で変えたEngine/Executor/driver/runtimeをfuzzした証拠ではない。前34,191,494回のconfirm版は別名で保持する。Native不安定10件/M3他/M4/M5/最新cloneは未達、人の確認待ち5件、goal active/PARTIAL。

- 同-pty-first/session56716は12:41:33Z returncode1、先頭12件一致の後、case12のNativeがESC+aを既定ではAlt-aと認識せずInsertへ入り保存待機で止まった。元fixture/script/log/途中12観測を保持した。固定Nativeへ端末コード`set <M-a>=ESC a`を設定した独立同-meta-termcode-probeは12:42:42Z returncode0、同じESC+aでbcdef保存/termios復元を得た。設計のESC形式AltプロトコルをNative側へ明示する設定だけを追加し、元17入力/期待byteは変えていない。
- 次の同-pty-terminal-configured/session1492も12:43:24Z returncode1、case13のRoot Escapeが設定した20msで確定しなかった。set_optionが値表だけを書き換え、端末/mapperが別fieldの旧1000msを読んでいた。先行同-timer-modifier-red.logでtm80/ttm20に対するTimerの1000msを再現した。set_optionと公開Duration setterを同じ格納へ接続し、不正tmの下限補正/resetにも反映する。待機上限やfixtureのdelayは緩和していない。
- Native同-width-alias-first.jsonの21入力は未簡約RHSのInsertで4差を検出し、同じ先行unitを経てControlの文字/非ASCII Metaの文字をInsertへ渡した。同-width-alias-second/session13877は12:46:22Z returncode0で元21全状態一致。同-pty-timer-fixed/session24874も12:46:43Z returncode0、元17保存byteと両実装のtermiosが全一致した。
- 原223の後ろへ幅/alias21を追加した244全状態は同-production-width-verified/session39317で12:47:41Z returncode0。正式同-timer-verified-checks/session9653は12:47:20Z returncode0、967 Rust/ignore0、fmt/clippy/build/生成器/sh -n成功。このruntimeを同-mapping-timer-frozen-source.jsonへ固定した。
- 固定した版の既存回帰も同-verified-confirm/session38110は12:51:07Z returncode0で480全状態、同-global/session25551は12:51:55Z returncode0で969、同-normal/session70598は12:53:19Z returncode0で1,288、同-substitute/session85085は12:55:28Z returncode0で963全状態/file bytesが一致した。同-existing-pty/session44653は12:53:38Z returncode0で元126比較、同-confirm-pty/session83129は12:49:00Z returncode0で145保存/端末復元を通過。全て同じハンドルでterminal0を確認した。
- 同-verified-bench/session35198は12:53:02Z returncode0。固定版同-verified-performance/session81464も12:49:09Z returncode0、100 MB/80×24/warm cache/全10条件×100samplesで起動max3.805074ms/p99 2.525860ms、読込max ASCII173.072149/Unicode215.408671/単一行203.545016ms、入力p99最大1.067413ms/sample最大1.133726ms。raw JSONとreleaseは/tmp/rust-vim-mapping-performance.json、同-mapping-releaseに保持する。以後のmodifier/照会修正前の結果として分ける。
- Native同-query-native.jsonで`nmap a x`の後の`nmap ab`も短いaを表示することを確認した。新helperは長い定義だけ表示していた。加えて同-modifier-mode-first.jsonは16入力中8差、同-modifier-record-first.jsonは2差を保持する。Normalの<C-8>は8のcount、Commandlineでは文字8、<C-Space>はNormal/Visual/OperatorでWORD前進、Insert/Commandでは空白、記録register引数では文字8になる。モード別の未簡約modifier配送を直し、先行同-modifier-query-red.log/同-modifier-record-red.logの後、最新Ex19単体が成功した。
- WORD前進は通常のword分類を共用し、非空白クラスを統合するflagだけをwalkerへ持たせた。Ctrl-Spaceをwへ変換すると句読点で違うため採らない。新Motionをcount/Visual/operator/change/dotへ接続し、dotの既存文字列化にはWを使う。最初repeat.rsのexhaustive armを漏らしてコンパイル失敗し、同じMotionをWとして再生する経路とParserのWを追加した。元のw/b/eはflag=falseで維持し、既存のWord/全状態回帰も最新版で再検証する。
- 旧regressionのdriverは全runが終わる12:55:28Zまで固定しており、その途中のsource修正を旧driverの結果と混同しない。12:56以後に新driverへbuildした。元244の後ろへmodifier16/記録2/WORD56を追加した318入力を同-word-boundaries-first/session91108で比較中、単独の元modifier16も同-modifier-mode-second/session79513で追跡する。最新版の全checksは同-modifier-workspace/session8404。これらの完走と新しい既存回帰・性能まで、967/244/旧性能を最新版全sourceの証拠へ読み替えない。

- 同-modifier-mode-second/session79513は12:56:15Z returncode0で元16全状態一致。同-modifier-workspace/session8404は12:56:51Z returncode0、970 Rust/ignore0とfmt/clippy/build/生成器成功。ただし同-word-boundaries-first/session91108は12:57:27Z returncode1、原244+modifier16+記録2+WORD56の318中9差を/tmp/rust-vim-mapping-word-boundaries-first.jsonに保持した。
- 9差中7件はCtrl-Space由来のoperatorをWとしてdotへ保存した誤りだった。Native redoはmodifierを残さず普通の空白motionを保存する。先行同-modifier-dot-red.logを経て、実行用MotionはWORDを保ちながら、Change保存時だけ該当するcurrent_inputを見てSpaceRightへ戻す。同-modifier-dot-green.logはEx20成功。残り2差はRootのsetup直接ExとNativeのnormal! :setupでcheck_pcmarkの境界が違ったためだった。新mapping gateだけsetup_as_keys=trueで同じ既存execute_normal経路を使い、Native/Root両方でScript/no-remapの設定キーを実行する。元入力/Nativeの方法/比較fieldを保ち、既存driver利用の既定値は変えない。
- 同-word-boundaries-second/session56408は13:01:24Z returncode1、先の9差は解消したが元の幅case234（U0080×12左辺）の1差を検出。typed setupを揃えたことでcommandlineがUnicode C1をis_controlで捨てる製品の欠陥が露見した。先行同-c1-command-red.logで本文abc対bcを再現し、ASCII制御だけを除くよう1行訂正した。同-c1-command-green.logはEx21成功。元318入力を先頭へ保持してC1全32文字を末尾追加した350入力を同-c1-verified-native/session72321で、全checksを同-c1-verified-checks/session67185で実行中。最新sourceは同-mapping-c1-frozen-source.json、修正前は同-mapping-dot-frozen-source.jsonへ分離する。
- 同-dot-verified-checks/session94824は13:01:25Z returncode0で971 Rust/ignore0、同-dot-pty/session82814は13:01:16Z returncode0で元17保存/termios一致だった。これらはC1の1行変更前の結果であり、972テストの最新全sourceへ読み替えない。旧967/244の既存480/963/969/1288/126pty/145確認保存/性能はすべて完走・元ハンドルterminal0を確認済みだが、WORD/modifier/照会/C1変更前の歴史的証拠へ分ける。
- 次の属性実装の独立Native18入力は同-attributes-contract/session87128で13:01:39Z returncode0、同-attributes-native.jsonへ全状態とmode/errorを保存した。nowaitは短い定義を最後に作ったときだけ即時確定し、後から作った長いprefixが先に見つかる場合は待つ。buffer-localの短い完全一致もglobalの長いprefixで待つが、local nowaitなら即時確定する。localは同じ長さのglobalより優先し、mapclearのlocal/global範囲、uniqueのglobal衝突、scriptの通常キーnoremapも観測した。まだRootへ実装せず、現在の350/既存回帰のgate中にruntimeを変更しない。

- 同-c1-verified-checks/session67185は13:03:25Z returncode0、972 Rust/ignore0とfmt/clippy/build/生成器/sh -n成功。同-c1-verified-native/session72321も13:04:09Z returncode0、元196/追加154を維持した全350で本文/cursor/43register/71mark/元file bytesとNative termiosが一致した。比較fieldと元入力は削っていない。
- 同じ固定runtimeでnotimeoutの未検証分岐を追加確認した。新Engine単体はtimeoutlen0でもTimerを出さず、prefixがキューへ残り、次のqで初めて展開することを通過した。元17の後ろへ80msを越えて待つ1入力だけを追加した同-notimeout-pty/session49534は13:09:24Z returncode0、18保存byte/両端末復元が一致。実装変更はなく、同-c1-frozen-source.jsonの全runtime hashも一致した。最新同-final-checks/session16380は13:09:45Z returncode0、973 Rust/ignore0、fmt/clippy/build/生成器/sh -nを通過した。
- 固定runtimeの最新releaseは/tmp/rust-vim-mapping-c1-release、SHA256=036772ebfe4a4092faf848ca10b564940da1b45ff6e7d0365c65702fe1ff7b3d。全10条件×100samples/100 MB/80×24/warm cacheで起動max2.250931ms/p99 2.213872ms、読込max ASCII186.862554/Unicode237.665384/単一行234.084090ms、入力p99最大1.011644ms/sample最大1.133440msと全目標内。同-c1-performance.jsonへ全原sampleを保持する。一般の挿入/Backspaceの性能であり、任意のWORD/巨大map/最終cloneの性能を証明しない。

- 最新固定版の同-c1-confirm/session11416は13:08:11Z returncode0で480全状態、同-c1-global/session87962は13:09:00Z returncode0で969、同-c1-normal/session38834は13:10:24Z returncode0で1,288、同-c1-substitute/session91149も13:12:32Z returncode0で元963の全状態/file bytesが一致した。同-c1-existing-pty/session3599は13:10:30Z returncode0で元126比較/124保存/readonly保持1/設計上Latin1拒否1と端末復元、同-c1-confirm-pty/session34092は13:05:51Z returncode0で145保存/復元成功。同-c1-mapping-pty/session25951の元17は13:05:07Z returncode0、追加notimeoutを含む18は前述session49534で成功。全ての元ハンドルでterminal0を確認した。
- 同-c1-performance/session43148は13:06:08Z returncode0、同-c1-bench/session67149は13:07:37Z returncode0でcargo bench --workspace --all-features --lockedを完走した。最新release/全1,000sampleとpure parser closureのhashを最終監査へ対応する。
- マッピングcoreの3項目だけを完了する。globalの5モードtrie、prefix保持とtimer/timeout無し/最長一致/終端/割込、noremap/normal!は350全状態と18ptyで実行して確かめた。<buffer>/<silent>/<nowait>/<unique>/<special>/<script>/<expr>の属性とローカル定義・照会の追加境界は未完了で明示拒否を維持し、`:set`, `:map`系全体の行とM3通過条件は閉じない。通常の未割当Alt、Native不安定10件、その他M3/M4/M5/最新clone条件も未達、人の確認待ちは既存5件、goal active/PARTIAL。

- 30変更ファイルの監査は/tmp/rust-vim-mapping-audit.jsonへ保存した。Rust21（runtime18/新tests2/既存parser test1）の変更は973 Rust/350全状態/18pty/既存回帰/性能へ、Python3とci.shは元196入力の先頭保持・全field・Native観測/端末復元/sh -nへ、seedは30分pure Parser fuzzへ、文書4は契約/既定値/残件/証拠へ対応する。最初の監査scriptは既存置換JSONだけNativeのfield名がvimである点を誤りKeyErrorで停止し、同じ全state/field検査のまま実在schemaへ対応して成功した。全runtime hashと1,000性能sampleの再計算、原入力196件・旧pty12完走分の保持、ignore/allow/依存/既知差異/人の確認待ちの不変を検査した。監査はwhole_ci_succeeded=false/goal_complete=falseを保持し、最新clone全CI成功へ読み替えない。新たな既知差異や目標/timeout緩和、Native期待のRustへの置換、corpus/seed/artifact削除はない。


## M3 マッピング属性とbuffer-local（2026-11-07、継続）

- coreは21ac19ade22b767d2146a00d1ffea66753a363ecに30ファイルをコミットし、clean worktreeを確認した。973 Rust/350全状態/18マッピングpty/480確認/963置換/969global/1,288normal/元126pty/145確認保存/最新release性能/30分pure Parser fuzzの監査は/tmp/rust-vim-mapping-audit.json（COMMITTED_CORE_COMPONENT_GATES）へ保持する。全体goalはactive/PARTIAL、M3設定コマンド行/M4/M5/最新cloneは未達。
- 次の実装は既存trieへ属性とbuffer-localを接続する。まずglobalのnowait/unique/specialを小さな段階として実装する。公開bool-remap APIは保ち、MappingOptionsへ委譲する。Native18契約に続くnowait順序6観測も同-nowait-order-contract/session97442で13:20:22Z returncode0、同-nowait-order-native.jsonへ保存した。
- Nativeは同じnmap定義の再設定なら古い探索順を保ち、generic mapの一部モードをnmapへ切り分ける場合は新しいentryを作る。単に設定するたびepochを更新する案や、nowaitなら常に長いprefixを無視する案は元観測へ反するため採らない。モード共有entryのorderをtrie上の定義へ持たせ、全remaining modeを上書きする場合だけ既存orderを再利用する。候補をlocal→global/entry順に扱い、部分一致に遭遇した時点の最長完全一致がnowaitかを判定する。timeout/完了終端では部分一致を除外して最長完全一致へ戻す。
- 計画は/tmp/rust-vim-mapping-attributes-plan.jsonへ保持した。load-bearing仮説は固定Native getchar.c:2478〜2599とmap.c:365〜460/760〜810、原18+6の実行で確認した。反例が出た場合はheuristicを足さず診断する。質問/外部送信/agent委譲は行わない。現在はAPI/実装を変更せずExの先行4テストを追加し、同-attributes-red.logのruntime失敗を確認した。元21テストと350/18の入力・全fieldは削らない。次はこの失敗内容を確認してnowait/unique/specialを実装する。

- 属性の先行同-attributes-red.logは元21+追加4の25中3失敗（nowait順序/unique新規/special認識）を確認した。既存entryのremaining mode maskを5つのtrieから求め、全modeを上書きするときだけorderを再利用する。nowait完全一致がある曖昧なprefixだけ候補をentry順で走査し、最初の部分一致に遭遇した時点の最長完全一致を確認する。timeout/終端では部分一致を無視する。bool-remapの旧APIはMappingOptionsのwrapperとして保つ。実装後同-nowait-first-green.logはEx25、同-nowait-engine.logはEngine6成功。
- 元350の先頭を保持してnowait/unique/specialの独立Native17件を追加した367入力は同-nowait-first-native/session82762で13:31:32Z returncode0、全field/file bytes一致。同-nowait-first-checks/session64379も13:30:47Z returncode0、977 Rust/ignore0とfmt/clippy/build/生成器/sh -n成功。pure parse closureは変更せず、最新Parser fuzzのhashが対応する。Buffer/silent/script/exprはこの時点では明示拒否したまま。
- 次のbuffer-localは先行同-buffer-red.logで元25+追加5の30中5 runtime失敗を確認した。MappingScope::{Global,Buffer}とBufferId別のlocal_mappingsを追加し、scopeごとの定義/削除/clear/照会を接続した。queryの既定はlocal→global、<buffer>指定はlocalだけ。local uniqueはglobal同名も検査し、global uniqueはlocalとの共存を許す。local/global候補はscopeを先に並べ、長い完全一致を選び、同長ならlocalを保持する。短いlocal完全一致だけで長いglobalのprefixを切り捨てず、nowaitも同じ候補走査に従う。
- 同-buffer-first-green.logはEx30、同-buffer-engine.logはEngine6が成功した。元367へ独立Nativeのlocal10/5モード×4族×undo3の60/ファイル切替・戻り・再読込5を追加した442入力も全状態と元file bytesが一致した（同-buffer-first-native/session67392）。補助ファイルを使う5件はそのNative/Rootの保存byteも追加比較し、従来の43register/71mark/本文/cursor/元file fieldは保持した。旧367の入力は一切変更しない。同-buffer-first-checks/session11379は982 Rust/ignore0、fmt/clippy/build/生成器/sh -nを通過。正式時刻はresult JSONへ保持する。
- 元18ptyの後ろへnowait順序/共有mode切分け/localとglobalprefix/unique拒否/special/buffer map!/local noremapの13入力を追加し、31ptyを同-buffer-first-ptyで比較中。最新版のruntimeはまだ未コミットであり、core commit 21ac19aの性能や旧回帰を現属性版の正式成功へ読み替えない。次は31ptyの終了追跡と<silent>のNative実画面観測へ進む。<script>/<expr>、未割当Alt、その他M3/M4/M5と最新cloneは引き続き未達。

## M3 silentマッピングの途中診断（2026-11-07）

- buffer版31ptyはmapping-buffer-first-pty/session78720で13:57:07Z returncode0。nowait/unique/special/buffer版の982 Rustと442全状態は成功済みだが、以後のsilent未コミット版の証拠とは分ける。
- silentのlogical先行失敗、View先行失敗、macro-tail先行失敗を保持した。Queue Segmentへsilentを持たせ、Native ins_typebufの既存silent tail継承とmapping flag、macro空tailの非継承を接続した。論理command_lineと表示済みechoセルを分け、silent編集では既存表示/表示位置を保持する。View2単体とEx31、Engine関連単体は成功したが、workspace全体はまだ実行していない。
- Nativeのtimer callbackはcmd_silent/再描画へ影響するため、logical観測とUI観測を分離した。/tmp/rust-vim-mapping-silent-pure-ui.jsonのcallback無し12観測とmacroの独立観測を正とする。元のSILENTX一括表示期待はNativeにも反する観測誤りとして元script/logを保持し、製品の先行失敗へ数えない。
- /tmp/rust-vim-mapping-silent-screen-first.jsonは9入力×6段階の全80セル/cursor/raw ANSIを保持し、失敗した。Nativeの設定Ex行が画面に残る事前状態、vt100未描画空白と明示空白の表現差、C1表示幅の製品欠陥を分けた。空白の正規化はwide continuationを保持し80セルを比較する。Escapeでfooterを消す追加観測はmapping-silent-screen-cleared-first/session31276で14:46:14Z returncode1、最初のNative baseline assertionで失敗し、成功へ読み替えない。次はCtrl-Lの独立baselineを観測する。
- C1の先行View単体は/tmp/rust-vim-mapping-silent-c1-red.logでexit101、期待4空白+Xに対し1空白+X。Native C1は<80>の4セルであり、echoと通常commandlineの文字幅/表示を揃える必要がある。silentのincsearch、割込、resize、Unicode追加境界も未検証。script/exprその他M3/M4/M5/最新clone、人の確認待ち5件は維持し、goal active/PARTIAL。

- silentの正式初回checks/session99263は14:55:20Z returncode0、workspace987 Rust/ignore0、fmt/clippy/build/生成器/sh -nを通過した。元982との差はEx1/View3/incsearch1である。先行regex118を重複加算した1105をworkspace件数へ用いない。incsearchのsilent先行失敗は/tmp/rust-vim-mapping-silent-search-red.log、修正後13単体は同-first-green.log。Native独立5観測とキー間待機を分けた追加5観測は同-search-native.json/同-search-separated-native.jsonへ保持し、silent開始/編集ではプレビューを終了し原点へ戻す事実を確認した。凍結するという当初仮説は棄却し、input判定1行へsilent条件を加えた。
- /tmp/rust-vim-mapping-silent-screen-redrawn-first.jsonの元9入力はCtrl-Lで事前footerを揃えるとC1以外の8入力が一致した。C1先行単体を修正し、同-redrawn-c1/session20298は14:52:47Z returncode0で全9入力×6段階の80セル/cursor一致。ANSI→vt100のcommand-screen exampleと同じ入力のscripts/pty-silent-mapping.pyを正式CIへ接続し、同-formal-screen-first/session28811も14:56:27Z returncode0。元のsetup行残存差を含む9失敗は消さず、Ctrl-L後の限定した事前状態での一致として扱う。
- 元31ptyへsilent実編集/入れ子/Ex/undo/Insert/Command/search確定/実Ctrl-C/Escapeの9入力を末尾追加した40ptyは同-silent-pty-first/session49671で14:56:55Z returncode0、保存byte/termios全一致。元442の全状態へ5モード×remap/noremap×scope×undo/redoの60と追加10境界を末尾追加した512入力の初回session68781は14:57:47Z returncode1。原508観測/全fieldを同-silent-states-first.jsonへ保持した。case505の:undo未実装は通常/ silent両方で先行同-mapped-ex-undo-red.logのruntime失敗を確認し、既存undo_changesへのEx入口で同-first-green.log成功。番号付きundo/forceとearlier/later/undolistは未完了のままであり、チェックを閉じない。case508のSearchHighlights未処理によるdriver panicは、実際にrequest.runして応答/取消通知を処理することで修正し、比較fieldを省略しない。元512の再比較はsession52216。
- :undoのコマンド表追加によりpure Parser closureが変わるため、seedを1件追加し、mapping-attributes-ex-parser-fuzz/session16394で新しい30分runを開始した。元14,821 corpus/seed/artifactは減らさず、旧mapping42,275,422回は旧closureの証拠へ分ける。runtime/Executorをfuzzした証拠とは扱わない。
- silentのSIGWINCH追加観測同-same-size-winch-first/session15388は14:57:45Z returncode1、原9×7段階/全80セル/cursor/ANSIを保持した。silent入力直後のresizeでNativeはfooterを消しredrawcmdlineを省略する一方、Rootは古いechoを残した。通常入力直後へresizeを移した独立同-visible-winch-first/session77037は15:00:31Z returncode0で全9一致し、条件を切り分けた。先行View同-resize-footer-red.logを失敗させ、resizeでsilent cacheのcells/cursorを消し保存append位置だけを保持する修正後、View4件が成功した。Nativeの直後cursorは[80,22]という画面終端状態になる追加差が残り、全比較成功やsilent全体の完了へ読み替えない。元setup行の残存とresize直後のカーソル配置は未解決事項として保持する。

- 元512入力の再比較はmapping-silent-states-second/session52216で15:01:58Z returncode0、全本文/cursor/43register/71mark/元file/aux files一致。これはscript/Alt追加前のdriver固定版の結果として保持する。script属性の先行同-script-red.logから通常キー再マップ制限とlisting &を接続し、同-script-first-green.logはEx33成功。元512の後ろへscriptの5モード×2verb×2scope×undo/redo60を追加し572入力とした。
- Altの独立物理端末は同-unassigned-alt-first/session6962、同-alt-macro-first/session92388、同-alt-macro-x-prefix-first/session64251でNative byteを確認しRootの欠落を再現した。Nativeのregister iøQ<Esc>は/tmp/rust-vim-alt-register-native.jsonへ別採取し、getregの本文も正した。旧macros.rsは同-mapping-alt-original-macro-tests.rsへ保持した。runtime修正後の元25単体中2失敗は同-alt-original-expectations-red.logへ保持し、Nativeに反する期待だけを訂正した。入力/assertを削らず、registerのassertを追加した。新しいInsert先行同-unassigned-alt-red.logはNativeのá期待でruntime失敗し、修正後に成功した。
- attributes-complete-checks/session96188は15:06:13Z returncode1。全体escape単体にもAlt無視の期待が残っており2件失敗した。旧escape.rsも同-alt-original-escape-tests.rsへ保持する。独立Nativeの/tmp/rust-vim-alt-controls-native.jsonでAltCR=U008D/AltTab=U0089/AltBS=無視を確認した。Insert/CommandのAltASCII簡約からDEL由来Backspaceを除外し、記録registerでも同じ区別を保つ。元6 Escape/25 Macro/Insert各単体は同-alt-controls-first-green.logへ成功を保存した。以前の全体失敗を成功へ読み替えず、新しい全checksをsession49696で追跡する。元40ptyへAltASCII/2macro/Command/3controlsを末尾追加した47件を次の正式比較で確かめる。

- attributes-final-checks/session49696は15:08:48Z returncode1。:undo追加後の:unを旧Parser単体が未対応と期待していた。固定Nativeの独立4全状態を/tmp/rust-vim-mapping-undo-abbreviations-native.jsonへ保存し、u/un/und/undoの全てがundoであると実行確認した。旧parser.rsを同-undo-original-parser-tests.rsへ保持し、unのcaseを肯定assertへ移しu/undも追加した。元572へ4Native契約を末尾追加して576入力とした。Parser実装は変えておらず、新しいfuzzのclosureは維持する。
- attributes-verified-checks/session16837は15:10:51Z returncode0、workspace991 Rust/ignore0、fmt/clippy/build/生成器/sh -nを通過した。全runtime/scripts/seeds/Cargoのhashを/tmp/rust-vim-mapping-attributes-frozen-source.jsonへ固定し、command-screen exampleのbuildも成功。現在は実装/driverを凍結して正式gateを並列実行している。
- 正式runはmapping-attributes-states/session2018（576全状態）、同-pty/session37021（47保存）、同-screen/session99956（9×6段階画面）、同-confirm/session84795（480）、同-substitute/session70008（963）、同-global/session55744（969）、同-normal/session10184（1,288）、同-existing-pty/session76318（元126比較）、同-confirm-pty/session8895（145保存）、同-performance/session40148。全て/tmp/rust-vim-record-casefold.pyで元ハンドルを追跡し、原データは固有名へ保存する。pure Parser fuzzはsession16394で継続中。これらの未完走runを成功へ数えない。

- attributes-screen/session99956は15:11:50Z returncode0、元9×6段階の全80セル/cursor一致。silent-resize-footer-fixed/session24157は15:12:31Z returncode1を維持し、全9入力の差はresize直後のcursorだけへ縮小した。全段階のfooterと次のZ入力のcursorも一致するが、resizeのcursor fieldを削って成功へ変更しない。
- attributes-states/session2018は15:13:38Z returncode0で576全状態/元file/aux files一致。attributes-confirm/session84795は15:14:47Z returncode0で480、global/session55744は15:15:37Z returncode0で969、normal/session10184は15:17:01Z returncode0で1,288全状態/元file一致。existing-pty/session76318は15:17:06Z returncode0で元126比較/端末復元、confirm-pty/session8895は15:12:28Z returncode0で145保存/復元。各元ハンドルのterminal0を確認した。
- attributes-performance/session40148は15:12:40Z returncode0、同-performance.jsonの全10条件×100sample/100MB/80×24/warm cacheは起動max2.608003/p99 2.395284ms、open max ASCII180.550613/Unicode233.982415/単一行212.607185ms、input p99最大0.711124ms/sample最大0.941186ms。releaseは同-releaseへ保存。これはAltDEL修正前の固定版の証拠として分ける。
- attributes-pty/session37021は15:12:45Z returncode1。case0〜44の保存/端末復元は一致し、case45のNative起動時にE518（set <M-BS>）で停止した。元45結果とlogを同-pty.jsonへ保持し、47成功へ数えない。<M-BS>特殊キーと、現在のESC形式プロトコルで配送するEscape+DELを同一視した観測誤りだった。独立した次のprobeもNativeへM-Char-255を指定してmodifierを残す誤りで起動失敗したため再試行を止め、option.c:4457〜4478/misc2.c:1538〜1600を診断した。ASCII DELへAltを付ける正しいM-Char-127を使う同-alt-del-physical-correct-key/session73206は15:15:42Z returncode1、Nativeがÿabcdef、Rootがabcdefを保存して実行差を確認した。全元キー列を保持する。
- /tmp/rust-vim-alt-del-register-native.jsonの独立feedkeysでもregister iÿQ<Esc>/本文ÿQを確認した。以前のalt-controls-native.jsonのM-BS=空は別の特殊キーに対する正しい観測であり、削除せずESC+DELの期待へ流用しない。既存凍結runが全て終わってから、DELだけをAlt簡約から除外した3箇所を修正し、同じ47入力と元回帰/性能を再実行する。

- attributes-substitute/session70008も15:19:11Z returncode0、元963全状態/file bytesが一致した。これでAltDEL修正前の全凍結runを終了まで追跡した。case45の別のキーを根拠にした期待を改め、物理ESC+DELをM-Char-127へ設定しNativeがÿを挿入する同じ原byteを保持する。Native registerの別観測もiÿQ<Esc>で一致する。新しいInsert先行同-alt-del-red.logはruntime失敗、修正後同-alt-del-first-green.logはInsert/Escape/Macroが成功した。入力/記録の3箇所にあったDEL除外条件だけを外し、Escape単体の当該期待とcase45の期待を独立Native実測へ訂正した。M-BS特殊キーの元観測は保持し、現在のESC形式DELとは区別する。
- mapping-alt-del-verified-checks/session62439は15:20:40Z returncode0、workspace992 Rust/ignore0、fmt/clippy/build/生成器/sh -n成功。最新runtime/scripts/seeds/Cargoを/tmp/rust-vim-mapping-alt-del-frozen-source.jsonへ固定し、command-screenも再buildした。
- 最新の正式runはmapping-alt-del-states/session69023（576）、同-pty/session33380（47）、同-screen/session26766（9×6）、同-confirm/session24805（480）、同-substitute/session67088（963）、同-global/session57687（969）、同-normal/session92972（1288）、同-existing-pty/session42737（元126）、同-confirm-pty/session76773（145）、同-performance/session7125、同-bench/session48065。pure Ex Parser fuzzは引き続きsession16394であり、Parser実装はundo表追加後から不変である。未終了runの成否を推測せず元ハンドルで追跡する。

## マッピング属性の正式gate完了（2026-11-08、全体は未達）

- 最新のalt-del-states/session69023は15:23:40Z returncode0、576の本文/cursor/43register/71mark/元file/aux filesがすべて一致した。元512入力を同順で保持しており、残りはscript60とundo省略4。screen/session26766は15:21:51Z returncode0、元9×6段階の80セル/cursor一致。991→992は物理ESC+DELの先行回帰1件追加による。
- 最新のconfirm/session24805は15:24:50Z returncode0で480、global/session57687は15:25:41Z returncode0で969、normal/session92972は15:27:05Z returncode0で1288、substitute/session67088は15:29:14Z returncode0で963全状態/元file一致。existing-pty/session42737は15:27:07Z returncode0で元126比較、confirm-pty/session76773は15:22:29Z returncode0で145保存/復元。全元ハンドルでterminal0を確認した。
- 最新47ptyの最初のrun/session33380は15:22:39Z returncode1を保持した。0〜45は一致し、46のNativeにはU0089に加えてTabが余分に挿入された。Nativeの:setはTabで端末コード引数を終えるため、コードがEscapeまでになっていた。元47入力/期待/失敗を同-alt-del-pty.jsonへ保持し、Native設定だけを診断した。
- option.c:4315〜4350/keymap.h:99に基づく生端末コードAPIの独立probeも最初は失敗した。setbufvar(0)の0は代替bufferであり現在bufferではないことをtypval.c:2275〜2315/buffer.c:2889〜2904で確認した。getbufvarのterminal option照会もstrict getterでは対象外なので、空文字を設定成功の証拠にしない。元のraw ANSIとvalue/logは/tmp/rust-vim-mapping-alt-tab-option-inspect.json等に保持する。bufnr('%')を明示した独立同-alt-tab-current-buffer/session21210は15:28:26Z returncode0、元ESC+Tabで双方U0089の保存/端末復元が一致した。
- 正式scriptのNative設定だけへsetbufvar(bufnr('%'), '&t_\xf2\x89', ESC+Tab)を接続した。KS_KEY=242/MetaTab=137は固定Nativeソースから得た値で、Rustへ特別なmappingを追加しない。全47fixtureの完全一致と、前frozenからの変更がscripts/pty-mapping.pyだけであることを検査し、同-alt-del-native-tab-frozen-source.jsonへ保持した。runtime/driverは前manifestと同一である。正式terminal-verified-pty/session19249は15:30:19Z returncode0、47保存byte/termios全一致。元40入力/期待も末尾追加前と同じである。
- 最新releaseは/tmp/rust-vim-mapping-alt-del-release、SHA256=b2362d5da384f6533620422f087c840fed9b11b038d570bd4fe572c98e15548c。performance/session7125は15:22:50Z returncode0、100MB/80×24/warm cache/全10条件×100sampleで起動max2.638360/p99 2.487321ms、open max ASCII207.101787/Unicode250.982565/単一行240.706952ms、input p99最大0.835216ms/sample最大0.887393ms。同-performance.jsonへ全原sampleを保持し、全目標を満たす。bench/session48065も15:24:19Z returncode0でcargo bench --workspace --all-features --lockedを完走した。
- mapping-attributes-ex-parser-fuzz/session16394は15:29:59Z returncode0、1,801秒/13,524,958回/elapsed1812.550136秒/corpus16,211/artifact0/lock不変/RSS522MiB。結果/logを同-mapping-attributes-ex-parser-result.json/run.logへ固有名で保存した。pure target/rv-ex lib/search_pattern/Regex ASTと文字表のhashを監査し、途中で変更したEngine/Executorの実行処理をfuzzした証拠とは扱わない。旧mapping42,275,422回は旧libのまま保持する。
- 全体のM3設定コマンド行、M4/M5/最新clone全CI・リリース条件は未達である。設定Ex行の残存、silentリサイズ直後のNative [80,22]という画面終端cursor、照会のmode統合/特殊キーの残境界、set/ファイルMVP/undo Ex/シェル、Native不安定10件を次へ持ち越す。再描画後cursorの9失敗と元setup footerの9失敗を削らず、既知差異や許容一致へ振り替えない。人の確認待ちは既存5件のまま、goal active/PARTIAL。

- /tmp/rust-vim-audit-mapping-attributes.pyの監査はPASSED_MAPPING_ATTRIBUTE_COMPONENT_GATES_BEFORE_COMMIT、992 Rust/ignore0、33変更ファイル、576/480/963/969/1288全状態とfile bytes、元512入力・元40ptyの保持、47保存/9×6画面全field、全1,000性能sample、pure Parser closure、seed、ignore/allow/既存test名/依存/人の確認待ちの不変を検査した。唯一の既知差異追加は設計で対象外のVimL式<expr>の明示拒否であり、元項目を削っていない。監査JSONは同-mapping-attributes-audit.jsonへ保存し、whole_ci_succeeded=false/goal_complete=falseを維持する。追加のresize cursor等の失敗も監査に残し、全体成功へ数えない。

## 完了Ex行の表示残存（2026-11-08、継続）

- 属性段階は6e61b46bd0c49bbd474064e5fe1cf04b21ae2115に33ファイルをコミットし、clean worktreeを確認した。監査は/tmp/rust-vim-mapping-attributes-audit.jsonをCOMMITTED_MAPPING_ATTRIBUTE_COMPONENT_GATESへ更新し、元のコミット前監査も別名で保持した。992 Rust/576全状態/47pty/9×6画面/元回帰/性能/30分pure Parser fuzzの証拠であり、全体goalはactive/PARTIALのまま。
- 次の残件について、callback無しNative/Rustの6独立traceを/tmp/rust-vim-command-footer-contract.jsonへ保存した（session87787は15:35:15Z returncode0、観測収集の成功で全比較成功ではない）。Nativeは成功Ex行を通常Escape/移動/削除の後も残し、空の:Enterなら:を残す。コマンドライン取消しとCtrl-Lで消す。silent promptは旧Ex行を維持し、Typed Xだけが旧セルの列6を上書きする。Nativeのundo報告messageは別の既存status差として全raw/cursorとともに保持する。
- /tmp/rust-vim-command-footer-plan.jsonへ、既存echoセルを完了後も再利用し論理command_lineを重複しない計画を保存した。Rootの新3単体は同-footer-red.logで全てruntime失敗し、完了Ex/空Exが空表示になる欠陥を確認した。
- echoに完了時の保存/完了表示getterを加え、silent開始時は既存表示セルを引き継ぎ表示位置だけを初期化する。Enterで論理本文を取り出す前に表示を保存し、取消し/Ctrl-L/resize/message/モード表示で無効化する。Viewでは既存message/Visual/recordingより後のfallbackにだけ完了表示を使い、hardware cursorは本文へ残す。既存echo描画をprivate helperへ共用し、rv-viewからrv-exへの依存や新I/Oは追加しない。
- 同-footer-first-green.logで新3単体は成功した。現在5 runtimeファイルと新root integration testの未コミット変更で、全checksはcommand-footer-first-checksで追跡中。元のsetupを消さない9画面入力と80セル/cursorを再比較し、resize直後cursor等の元失敗も保持する。6e61b46の性能/回帰を今回の全source成功へ読み替えない。

- command-footer-first-checks/session85415は15:43:43Z returncode0、workspace995 Rust/ignore0、fmt/clippy/build/生成器/sh -n成功。元setupを消さない9入力は同-original-nine-first/session98817で15:44:29Z returncode0、Ctrl-Lで消す旧9入力も同-cleared-nine-first/session99057で15:44:32Z returncode0。双方とも元の6段階/80セル/cursorをすべて比較し、初回の失敗JSONを上書きしない。
- 6独立traceの再比較は同-contract-second/session68531で15:44:15Z returncode0（観測収集）となり、26段階のうち差は既存undo報告のfooterだけへ縮小した。Nativeの英語の件数/経過秒報告に対しRootは先のEx行を保持する。26全一致とは数えず、元全ANSI/80セル/cursorとともに未解決status差として残す。
- scripts/pty-silent-mapping.pyは元のCASES9/STEPS6を維持し、先頭のCtrl-Lあり9入力の後ろにCtrl-Lなし9入力を追加して18入力/108画面とした。既存run APIの既定値もTrueのまま。正式command-footer-formal-eighteen-first/session15978で追跡する。最新sourceは/tmp/rust-vim-command-footer-frozen-source.jsonへ固定し、runtime/driverを検証中に変更しない。
- 最新正式gateはcommand-footer-states/session86030（576）、同-pty/session56920（47）、同-confirm/session65152（480）、同-substitute/session61248（963）、同-global/session92159（969）、同-normal/session70408（1288）、同-existing-pty/session5487（元126）、同-confirm-pty/session62914（145）、同-performance/session65608、同-bench/session94745。全ハンドルを終了まで追跡し、旧6e61b46の証拠と区別する。pure Parser closureは変えておらず、直近1,801秒/13,524,958回のhash対応を再監査する。

- 正式18入力/108画面はcommand-footer-formal-eighteen-first/session15978で15:46:18Z returncode0、全80セル/cursor一致。固定版の576/47pty/480確認/969global/1288normal/元126pty/145確認保存/性能/benchも成功し、各元ハンドルでterminal0を確認した。置換963/session61248だけは終了追跡中で、このrun中にruntimeを変えない。
- 表示優先順位の追加Native観測command-footer-recording-first/session58010は15:50:11Z returncode0（観測収集）、同-recording-first.jsonへ全5段階/80セル/cursor/ANSIを保存した。記録開始のrecording @aは一致するが、停止と次の移動でRootが先のEx行を復活させ、Nativeは空になる。register.c:366〜400は停止時にmsg(空)で消す。新しい完了cacheによる回帰なので、全固定run終了後に先行単体→停止時cache破棄の最小修正を行う。

- 記録停止修正前の最後の固定run（command-footer-substitute/session61248）は15:54:05Z returncode0、963全状態/元file一致を完走した。全先行runをterminalまで追跡してから、新しい記録停止先行単体同-recording-red.logをruntime失敗させた。macros.rsの停止分岐へecho破棄を1行追加し、同-recording-first-green.logで新4単体すべて成功した。
- command-footer-recording-checks/session13302は15:55:35Z returncode0、workspace996 Rust/ignore0、fmt/clippy/build/生成器/sh -n成功。最新sourceを同-command-footer-recording-frozen-source.jsonへ固定した。記録停止のNative再観測は同-recording-second/session27416、正式18画面は同-recording-screen/session86561で追跡する。
- 最新の固定gateはcommand-footer-recording-states/session73120（576）、同-pty/session79514（47）、同-confirm/session28978（480）、同-substitute/session20227（963）、同-global/session52718（969）、同-normal/session36164（1288）、同-existing-pty/session4952（元126）、同-confirm-pty/session27852（145）、同-performance/session92630、同-bench/session99457。これらが終了するまではruntime/driverを変更せず、元995版の成功を996版へ読み替えない。

- 次の境界はNativeのvmapとxmapの共有entryである。実行中のsourceを変更せず、mapping-visual-entry-contract/session79178で15:58:02Z returncode0、Native6独立予測がすべて的中した。結果は/tmp/rust-vim-mapping-visual-entry-contract.jsonへ43register/71mark/本文/cursor/元file/observer metadataを保持した。vmap Q l→xmap QQ 3l→xmap <nowait> Q lの後のvQQdはNativeがdef/Rootがefになり、同様にvmap QQを使うcase2も不一致。他4入力は一致した。vmapがSelectにも共有するentryをxmapで切り分ける順序が原因と考えられ、map.cのmode maskと探索順を次段で診断する。これを許容差へせず、設定コマンド行は開いたままにする。現在の996表示修正版のgate中にmapperを変更しない。

## 完了Ex表示保持の正式gate（2026-11-08、全体は未達）

- 記録停止修正後のcommand-footer-recording-second/session27416は15:57:22Z returncode0、独立Nativeの全5段階/80セル/cursorが一致した。screen/session86561は15:58:21Z returncode0、元のCtrl-Lあり9入力を先頭に保持し、旧setupを残す9入力を後ろへ追加した18入力/108画面の全80セル/cursor一致。初回の全失敗と995版の追加recording失敗も保持した。
- states/session73120は15:59:41Z returncode0で576全状態/元file/aux files、pty/session79514は15:58:41Z returncode0で47保存byte/端末復元が一致した。元576入力と元47保存の入力/期待も不変。confirm/session28978は16:00:50Z returncode0で480、global/session52718は16:01:39Z returncode0で969、normal/session36164は16:03:03Z returncode0で1288、substitute/session20227は16:05:11Z returncode0で963全状態/元fileが一致した。existing-pty/session4952は16:03:08Z returncode0で元126比較、confirm-pty/session27852は15:58:31Z returncode0で145保存/復元。全元ハンドルでterminal0を確認した。
- releaseは/tmp/rust-vim-command-footer-recording-release、SHA256=667d35b68f0942b4d15c779c503e01fe1796ddb8aa44b5c75aece0d023402a15。performance/session92630は15:58:44Z returncode0、100MB/80×24/warm cache/全10条件×100sampleで起動max2.520085/p99 2.416592ms、open max ASCII191.429849/Unicode230.760094/単一行212.549801ms、input p99最大0.896293ms/sample最大1.189861msで全目標内。同-recording-performance.jsonへ全原sampleを保持した。bench/session99457も16:00:15Z returncode0でcargo bench --workspace --all-features --lockedを完走した。
- /tmp/rust-vim-audit-command-footer.pyはPASSED_COMMAND_FOOTER_COMPONENT_GATES_BEFORE_COMMIT、996 Rust/ignore0と11変更ファイル、全比較/旧corpus保持/全1,000性能sample/seed/パーサclosure/ignore・allow・既存test名/依存/人の確認待ちの不変を検査した。元の消去9画面と未消去9画面、独立recording5段階も全fieldで監査する。pure Parserは直近1,801秒/13,524,958回のclosureとhashが不変であり、runtimeのfuzz成功へ読み替えない。監査は同-command-footer-audit.jsonへ保存し、whole_ci_succeeded=false/goal_complete=falseを維持する。
- 次段のmembership観測はmapping-visual-membership-contract/session19122で16:05:38Z returncode0、Native15予測が全的中した。原6入力を先頭へ保ち、unique/clear/unmap fallback/global-localの9を追加した。全43register/71mark/本文/cursor/元fileでRootの不一致はcase0/2/6/7/8/11/13/14の8件。他7件は全状態一致。map.c:304〜312/715〜777/863〜899がvmap=VISUAL+SELECTMODE、xmap=VISUALと、残modeがある場合は新しいentryになることを示す。結果を/tmp/rust-vim-mapping-visual-membership-contract.jsonへ保持した。Select編集UIを追加せず、共有modeの所属をマッピングのデータとして保持する計画は同-vmap-select-membership-plan.jsonへ保存した。実装はまだ変更していない。
- 解消したのは完了Ex表示の残存である。silent resize直後cursor、既存Native undo報告、共有Select mode、照会/特殊キー、set/ファイルMVP/シェル/undo Ex、Native不安定10件、M3全体/M4/M5/最新clone条件は未達。人の確認待ちは既存5件、goal active/PARTIALを維持する。

## vmapの共有mode所属（2026-11-08、継続）

- 完了Ex表示保持は812ae824b4056d2e4e50fa6092f2859cabf89a13へ11ファイルをコミットし、clean worktreeを確認した。監査は/tmp/rust-vim-command-footer-audit.jsonをCOMMITTED_COMMAND_FOOTER_COMPONENT_GATESへ更新し、コミット前監査も別名で保持する。996 Rust/576全状態/47pty/18入力108画面/元回帰/最新性能の証拠で、全体goalはactive/PARTIALのまま。
- 次のSelect共有所属は、前節の独立Native15予測/8反例に基づく。Native map.c:304〜312/715〜777/863〜899で、vmap=VISUAL+SELECTMODE、xmap=VISUAL、残modeがあれば旧entryを再利用しないことを確認した。通常キーの探索順だけでなく、uniqueの衝突とgeneric unmapの左辺優先/fallbackにもSelect所属が影響する。
- Native照会の独立6観測も/tmp/rust-vim-mapping-mode-query-native.jsonへ保存した。vmapの共有entryはv、xunmap後に残ったSelectだけならs、mapは空mode、map!は!で1行となる。同じRHSでもnmapとvmapを別々に定義したentryは別行であり、本文の一致だけでまとめない。照会順序/整列等の残境界は保持する。
- 先行Ex4単体を追加した同-select-membership-red.logは37件中33成功/追加4 runtime失敗。旧原33単体の入力/assertは削らない。Mode registryへSelectの所属だけを保持し、編集UIのModeやParserの遷移は追加しない。vmap/mapのmode集合へSelectを含め、xmapはVisualだけのままにする。6 rootの残modeから既存order再利用を判定し、同じorderの所属を照会して共有entryを1行にする。別entryの同じRHSは合併しない。
- 同-select-membership-first-green.logでEx37すべて成功した。元576入力を先頭へ保持し、独立Native15入力を同じsetup/keys/initial/全比較fieldで末尾追加して591入力とした。現在はmapping-select-membership-first-checksで全workspace/ドライバを検証中であり、591 Native差分はそのbuild後に実行する。runtimeのpure Parser closureは変更せず、新しい許容差やSelect編集UIの機能追加も行っていない。

- mapping-select-membership-first-checks/session64088は16:26:44Z returncode0、workspace1000 Rust/ignore0、fmt/clippy/build/生成器/sh -nが成功した。最新sourceを/tmp/rust-vim-mapping-select-frozen-source.jsonへ固定した。
- 現在の固定gateはmapping-select-states/session32194（591）、同-pty/session92917（47）、同-screen/session66543（18入力108画面）、同-confirm/session18517（480）、同-substitute/session73711（963）、同-global/session70803（969）、同-normal/session29702（1288）、同-existing-pty/session17373（元126）、同-confirm-pty/session98805（145）、同-performance/session46514、同-bench/session97337。全ハンドルを同じままterminalまで追跡し、runtime/driverを変更しない。

## Select共有所属の正式gate（2026-11-08、全体は未達）

- mapping-select-states/session32194は16:30:51Z returncode0、591の本文/cursor/43register/71mark/元file/aux filesがすべて一致した。元576を同順で保持し、追加15の独立Native入力も同じsetup/keysで通過した。過去の8不一致は/tmp/rust-vim-mapping-visual-membership-contract.jsonへ原状態のまま保持し、成功結果へ書き換えない。pty/session92917は16:29:48Z returncode0で元47保存byte/termios、screen/session66543は16:29:29Z returncode0で元18入力/108画面の80セル/cursorが全一致した。
- confirm/session18517は16:31:57Z returncode0で480、global/session70803は16:32:46Z returncode0で969、normal/session29702は16:34:09Z returncode0で1288、substitute/session73711は16:36:18Z returncode0で963全状態/元file一致。existing-pty/session17373は16:34:16Z returncode0で元126比較、confirm-pty/session98805は16:29:37Z returncode0で145保存/復元。全元ハンドルでterminal0を確認した。
- 最新releaseは/tmp/rust-vim-mapping-select-release、SHA256=2cb20c74f16ed167bb78e3ecbf7845efb4a2fb52d88136c8e8c26db03ea30a4b。performance/session46514は16:29:55Z returncode0、100MB/80×24/warm cache/全10条件×100sampleで起動max2.414215/p99 2.252382ms、open max ASCII195.543111/Unicode245.069628/単一行221.356872ms、input p99最大0.987521ms/sample最大0.999733msと全目標内。同-performance.jsonへ全原sampleを保持する。bench/session97337も16:31:24Z returncode0でcargo bench --workspace --all-features --lockedを完走した。
- /tmp/rust-vim-audit-mapping-select.pyはPASSED_SELECT_MEMBERSHIP_COMPONENT_GATES_BEFORE_COMMIT、workspace1000 Rust/ignore0、7変更ファイル、全state/file bytesと旧corpus保持/15Native契約/47保存/108画面/全1,000性能sample/パーサclosure/既存test名・ignore・allow/依存・既知差異・人の確認待ちの不変を検査した。pure Parserは1,801秒/13,524,958回のclosureとhashが不変であり、今回のruntimeをfuzzした証拠とは扱わない。監査JSONは同-mapping-select-audit.jsonへ保持し、whole_ci_succeeded=false/goal_complete=falseを維持する。
- 解消したのは共有mode所属とそれによる探索順/unique/clear/unmap/共有mode表示の8反例である。照会順序/整列/特殊キー、silent resize直後cursor、Native undo報告、set/ファイルMVP/シェル/undo Ex、Native不安定10件、その他M3/M4/M5/最新cloneは未達。Selectの編集UI、許容差、fieldの削減、corpusやthresholdの緩和は追加していない。人の確認待ちは既存5件、goal active/PARTIAL。

## M3 undo Exの接続（2026-11-08、調査開始）

- 共有Select所属は2ec0dcab61ca21595abfaa331550a4892ee95ac8へ7ファイルをコミットし、clean worktreeを確認した。監査は/tmp/rust-vim-mapping-select-audit.jsonをCOMMITTED_SELECT_MEMBERSHIP_COMPONENT_GATESへ更新し、コミット前監査も保存した。1000 Rust/591全状態/47pty/108画面/元回帰/最新release性能の証拠で、全体goalはactive/PARTIAL。
- 次はチェックリストの未実装undo Ex（earlier/later/undolist）を接続する。coreは親・選択子・差分・cursor/marks・sequenceを持ち、engineのg-/g+はmove_historyを使っている。時刻と保存回数の履歴metadataはまだない。最初に数字の変更数を指定するearlier/laterをNativeへ観測し、既存の一段ずつの履歴移動へ接続する。秒/分/時/日/保存数suffixとundolistは残件として保持し、数字だけでundo Ex行を完了にしない。
- Native ex_docmd.c:8018〜8052は、空引数=1、ASCII数字を十進で読み、s/m/h/d/f suffixを判定してundo_timeへ渡す。undo.c:2312以後は時刻/保存数/変更番号を区別する。coreの現状に時刻やsave_nrを偽って追加せず、必要なmetadata/APIの形を別途決める。
- 現在は実装を変更せず、独立Numeric15予測をex-history-numeric-contractで観測中。原全状態/元file/observer情報を/tmp/rust-vim-ex-history-numeric-contract.jsonへ保存し、予測が外れれば実装前に診断する。

- ex-history-numeric-contract/session66666は16:44:31Z returncode0、Native15の予測が全的中した。変更数/既定1/0/端のclamp/枝移動/十進01/不正引数について原43register/71mark/本文/cursor/元file/observer情報を保持した。新Ex4単体は同-numeric-red.logで3 runtime失敗/1成功、修正後同-numeric-first-green.logで4成功。
- engineの既存move_historyから、usizeの変更数を受けるexecute_ex_historyへ共用し、Normal g-/g+の呼出しは元のu32変換を保つ。Exのearlier/laterは空引数1/ASCII十進/0を受け、範囲/!や不正引数を拒否し、正常時だけ既存履歴移動を呼んで後続barへ進む。秒/分/時/日/保存数suffixとundolistは未実装で、undo Exのチェックは閉じない。
- 元15を先頭へ保持し、4本文×5編集列×12履歴列の240、不正引数16、bar/force/range/省略9を末尾追加した280全状態をscripts/differential-ex-history.pyへ作成した。Native/Rustの本文/cursor/43register/71mark/元fileと終了metadataを保持し、fieldを削らない。現在ex-history-numeric-first-checksで全workspace/driverをbuildしてから280比較へ進む。純粋Parserは変更していない。

- numeric-first-checks/session99408は16:52:00Z returncode0、workspace1004 Rust/ignore0、fmt/clippy/build/生成器/sh -n成功。numeric-pty-first/session20977は16:54:06Z returncode0、15保存byte/termios一致。numeric-first/session58114は16:55:23Z returncode1、280中61差。空本文60件はNativeが0byte、Root fixtureがLFだった準備の誤りであり、元スクリプトを/tmp/rust-vim-ex-history-original-empty-fixture.pyへ保持し、元280入力と全fieldを残したまま同じ空fileへ揃えた。empty-alignedは17:01:19Z returncode1で280中279一致、残差はcase272のcolon registerだけ。元両JSONを保存する。
- colonの独立Native10観測を同-ex-history-colon-native-contract.jsonへ保存した。ex_docmd.c:1006〜1021はdo_one_cmdの返すnext_cmdlineがNULLのときだけlast_cmdlineを更新する。数値引数エラーに後続コマンドが残る場合は以前のregisterを保持するが、末尾barだけ/未知command/範囲/!の先行検査では更新する。新単体は同-colon-runtime-red.logで実行時失敗を先に確認した。数値引数のErrかつremainingありに限りengineへ保持を通知する最小修正を追加した。
- 初回追加単体の複合setupに用いたset numberはRoot未対応だったため、実装の追加失敗と混同せず診断した。旧単体を同-colon-test-unsupported-number.rsへ保存し、全入力数/assertを保持して対応済みignorecaseへsetupを変更した。独立Native10件を同-colon-supported-native-contract.jsonへ再観測し、元と同じ分岐予測が全的中した。未対応numberを実装済みとしない。正式280の入力/比較fieldは変更しない。数字だけの履歴移動でundo Ex全体を閉じない。

- colon-checks/session48528は17:04:12Z returncode0、workspace1005 Rust/ignore0、fmt/clippy/build/全生成器/sh -n成功。新history5単体も成功した。正式280はnumeric-colon-fixed/session59350、15ptyはnumeric-colon-pty/session35786。最新sourceの全hashを/tmp/rust-vim-ex-history-frozen-source.jsonへ固定し、比較完走までruntime/driverを変更しない。
- 最新固定版のgateはex-history-regression-confirm/session35507（480）、substitute/session87279（963）、global/session10845（969）、normal/session76914（1288）、states/session73808（591）、mapping-pty/session81537（47）、screen/session11041（18入力108画面）、existing-pty/session82287（元126）、confirm-pty/session14511（145）、performance/session52279、bench/session37914。全元ハンドルをterminalまで追跡する。元の回帰corpus/field/閾値を維持し、元コミットの成功を新runtimeへ読み替えない。数字のhistory/ptyをscripts/ci.shへ追加した。

- numeric-colon-fixed/session59350は17:06:08Z returncode0で元280入力の全状態/元file一致。numeric-colon-pty/session35786は17:04:51Z returncode0で元15保存byte/termios一致。colon-full-state/session1962は17:06:31Z returncode0、追加9境界も43register/71mark/本文/cursor/元file一致。初回61差と空file修正後1差は元JSONを保持したままである。
- 固定版states/session73808は17:07:22Z returncode0、591全状態/元file/aux files一致。mapping-pty/session81537は17:06:17Z returncode0で47保存/termios、screen/session11041は17:05:59Z returncode0で18入力108画面の80セル/cursor一致。confirm-pty/session14511は17:06:24Z returncode0で145保存/復元。performance/session52279は17:06:21Z returncode0、100MB/80×24/warm/10条件×100sampleで起動max2.651602/p99 2.625464ms、open max ASCII439.478846/Unicode240.987543/単一行224.264017ms、input p99最大0.661261/sample最大0.761306msで全目標内。全原sampleを同-ex-history-performance.jsonへ保持する。
- 次の保存回数境界はsave-contract/session58787で17:07:29Z returncode0、独立Native6予測が全的中した。編集後保存/複数保存/保存後の未保存変更/未保存だけ/後方から最新へのlaterを同-ex-history-save-contract.jsonへ全状態/保存byte/observer情報付きで残した。数字版の検証中にcoreや保存経路は変更していない。今後のmetadataは成功した保存の対象sequenceと結び付け、非同期保存中の追加編集、部分保存/別名保存/失敗保存、root/resetもNativeへ観測してから設計する。

- confirm/session35507は17:08:10Z returncode0で480、global/session10845は17:09:00Z returncode0で969、normal/session76914は17:10:24Z returncode0で1288全状態/元file一致。bench/session37914も17:08:09Z returncode0で全workspace/all-features/lockedを完走した。残る置換963と元126ptyを同じハンドルで追跡し、その間runtimeを変えない。
- 次の保存metadata調査は最初observerへhistoryを追加できずKeyErrorで観測不能だった（save-metadata-contract returncode1、元log/スクリプト保持）。観測器だけを直したsave-metadata-corrected/session40172は17:09:46Z returncode0、8予測全的中。同状態再保存はsave_lastを増やすが、部分/別名/失敗保存は増やさない。undo/redoのsave_cur遷移も得た。元の失敗を成功へ書き換えない。
- 保存前後を同じmappingで編集する3観測は最初の本文予測ABが誤りで、実際のiBは既存Aの前へ入りBAになる（元save-group-contract returncode1/JSONを保持）。順序だけを独立した入力解釈に従って直したsave-group-correctedは17:10:44Z returncode0で3予測的中。全状態/undotree/保存byteを別JSONへ保存した。重要な設計証拠は、保存前後の編集がseq1の同一groupに残りsave_nrもそのheaderへ残ること。保存を理由にundo groupを分割してはいけない。

## 数字指定undo Exの正式gate（2026-11-08、全体は未達）

- 最後のsubstitute/session87279は17:12:32Z returncode0、963全状態/元file一致。existing-pty/session82287は17:11:02Z returncode0で元126比較（124保存一致/readonly保持1/設計上の拒否1）と全端末復元を完走した。その他の全元ハンドルもterminal0を確認し、固定中のruntime/driver401ファイルのhashは不変だった。
- /tmp/rust-vim-audit-ex-history.pyはPASSED_NUMERIC_EX_HISTORY_COMPONENT_GATES_BEFORE_COMMIT、workspace1005 Rust/ignore0と10変更ファイル、280history/591mapping/480確認/963置換/969global/1288normalの全state/file、追加colon9全状態、15履歴pty/47mappingpty/108画面/元回帰pty、全1,000性能sample/旧corpus保持/既存test名・ignore・allow/依存・既知差異・人の確認待ちの不変を監査した。最新release SHA256=ebfd6b1d69e072f945c03b325a5b6ad7515a17b1e3ec534166d9e5fbf2040663。pure Parserは直近1,801秒/13,524,958回のclosureとhashが不変であり、新runtimeをfuzzした証拠とは扱わない。監査JSONは同-ex-history-audit.jsonへ保存し、whole_ci_succeeded=false/goal_complete=falseを維持する。
- 実装したのは数字指定のearlier/later（既定1/0/十進/端/枝/後続bar）と、不正数値引数で後続barを中断した場合のcolon register保持である。時刻/保存回数指定とundolistは未実装のため、チェックリストのundo Ex行は開いたまま。set badoption等の一般の途中エラーのregister保持も今回の狭い修正だけで対応済みとしない。その他M3/M4/M5/最新clone全CI・リリース条件は未達。人の確認待ちは既存5件、goal active/PARTIAL。
- 保存数の追加zero-contract/session14482は17:11:53Z returncode0で6予測全的中。0f、同一headerへの再保存で失われる古い保存番号、最寄り保存から後退時にheaderの前へ止める挙動を全観測付きで同-ex-history-save-zero-contract.jsonへ保持した。保存によるundo groupの分割はNativeに反するため導入しない。次段の計画/未確定点は/tmp/rust-vim-history-save-metadata-plan.jsonと同-save-target-plan.mdへ記録した。

## 保存回数指定undo Ex（2026-11-08、実装中）

- 数字接続はb5b3aec0c0207634abf2335f3cb3970f35f54a2fへ10ファイルをコミットし、clean worktreeを確認した。監査JSONをCOMMITTED_NUMERIC_EX_HISTORY_COMPONENT_GATESへ更新し、コミット前も別保存した。全体goalはactive/PARTIALのまま。
- Nativeの保存数12予測/保存metadata8予測/同group3観測を基に、coreへheaderのsave_numberとtreeのsave_last/save_currentを追加した。保存番号は履歴sequenceへ結び付け、undo/redoで更新する。先行core4単体は未定義APIで失敗し、実装後4成功。追加target3単体も先行API失敗後に成功した。
- engineの先行保存4単体は2成功/2 runtime失敗で、全体保存だけの成功通知をPendingSaveが捕捉したsequenceへ記録する接続を追加した。最初のbuildはrecover分岐の未定義idで失敗したため、保存番号を記録しないrecoverの値を0へ直し、core/engine全テストが成功した。元失敗logは保持する。別の枝へ保存成功が遅れて返ったときは保存対象をその枝のheaderに残し、現在へ適用済みとはしない。Nativeに並行保存がないため、この非同期規則は独立した単体で検証し、Native観測済みとはしない。
- f指定の先行Ex3単体はすべてruntime失敗、接続後history全8単体が成功した。0fはsigned step0の正方向分岐で保存番号へ移る。保存番号が上書きされた場合は最寄りheaderの前へ戻る。時刻suffix/undolistは残件として保持する。
- 元280入力を同順/同fieldで先頭へ維持し、独立12保存境界/4本文×4保存列×8移動列128/不正16/同group3/枝4の計163を末尾追加し443とした。元15ptyも先頭へ保ち、独立保存境界12を追加した27へ拡張する。閾値/timeout/比較fieldは削らず、これから全workspaceと正式Native比較を行う。

- file-first-checks/session23911は17:19:55Z returncode0、workspace1019 Rust/ignore0、fmt/clippy/build/生成器/sh -n成功。runtime/driver402ファイルを同-ex-history-file-frozen-source.jsonへ固定した。file-first/session19675で443全状態、file-pty-first/session1111で27実端末保存を開始した。27ptyは17:20:52Z returncode0で全保存byte/端末復元一致。
- 追加の独立gap8観測はfile-gap-contract/session54361で17:20:54Z returncode1。予測7的中/1外れで、同距離の保存番号1/3に対するlater2fがNativeはseq1、Rootはseq2を選ぶ。元全JSONを同-file-gap-contract.jsonへ保持した。Source undo.c:2430〜2535は同距離候補を再訪時にも更新するため、単純な番号大小のtie-breakでは再現できない。undo.c:2595〜2627は使用した枝を先頭へ移す。現coreはselectedだけで兄弟の順序を持たないため、順序情報を保持し、Nativeと同じ前進/兄弟/後退の巡回で最寄りを選ぶ修正が必要である。実行中443の完走まではruntimeを変えない。

- file-first/session19675は17:23:06Z returncode0、443の本文/cursor/43register/71mark/元fileが全一致。元280入力と追加163は保持したまま、独立gapの1反例も回帰へ加える。実行中のsourceを変えず、全元ハンドルのterminalを確認してから修正した。
- equal-distance先行core単体は同-undo-file-equal-distance-red.logで2対1のruntime失敗を確認した。Nodeへ兄弟順序を追加し、使用した枝を先頭へ移す。Nativeの前進/兄弟/親の巡回では戻り時も候補を再訪するため、その順序をそのまま記録して等距離なら後の訪問で更新する。番号の大小だけのtie-breakを廃止する。
- 別途、枝を跨いだ後のseq_curに関するvirtual-sequence3予測も実測したが、後続数字earlier/laterの2予測が外れた。結果はseq_curが実際の親seq1に戻り、Native本文は先頭bcdef、earlier1でabcdef、later1でcdefである。元予測/log/全undotreeを同-history-file-virtual-sequence.jsonへ保持し、予測外れをproductの欠陥として扱わない。新しい仮想sequence fieldは導入しない。
- 元443を先頭へ保ち、gap8/上記3入力/4枝列×8移動列32を末尾へ追加して486とした。旧予測と独立Nativeの元状態は別保存し、正式driverは全43register/71mark/本文/cursor/元fileを引き続き比較する。

- walk-checks/session1036は17:25:59Z returncode0、workspace1021 Rust/ignore0、fmt/clippy/build/生成器/sh -nが成功した。walk-first/session40637で486全状態、walk-pty/session55367で27保存を比較中。最新sourceを同-ex-history-file-walk-frozen-source.jsonへ固定し、元443版の成功と区別する。
- 独立gapの再比較gap-corrected/session53365は17:26:26Z returncode0、元8入力を同順で保ち、Nativeの実測に従って1期待だけをbcdefへ訂正した別スクリプト/JSONで、全8の43register/71mark/本文/cursor/保存byteが一致した。元の予測外れとRootの不一致は同-gap-contract.jsonへ保持する。巡回順の追加先行core1/Ex1も含め、変更したcrateの全テストが成功した。

- file-walk-first/session40637は17:29:52Z returncode0、486全状態/元file一致。元280/初回443を同順で先頭へ残し、gap8/追加3/枝32も全fieldで通過した。walk-pty/session55367は17:27:05Z returncode0で27保存byte/termios一致。元15保存入力/期待を先頭へ維持した。
- 固定gateはex-history-file-confirm/session90315（480）、substitute/session4132（963）、global/session91242（969）、normal/session4119（1288）、states/session75873（591）、mapping-pty/session84991（47）、screen/session52933（18入力108画面）、existing-pty/session38699（元126）、confirm-pty/session76141（145）、performance/session22251、bench/session63607。全ハンドルを同じままterminalまで追跡し、完走前にruntime/driverを変えない。
- 次の時刻suffixの独立Native観測はtime-contract/session32197で17:29:44Z returncode0、12予測全的中。固定Nativeのvim_time()はtest_settime()を提供し、timer callbackから観測用clock requestを受けて編集前に時刻だけを設定した。Vimのbinary/parser/undo logicや元Native observerは変えておらず、専用helperを/tmp/rust-vim-history-timed-reference.pyへ別保存する。3編集を1000/1010/1020秒に置いた秒/分/時/日指定、0s、undo後のlater、同一秒内の全変更を観測し、全本文/cursor/register/mark/保存byte/undotreeとtime_stepsを同-history-time-contract.jsonへ保持した。これは制御clockでのNative観測であり、実時間のpty検証やRoot時刻機能の成功とは混同しない。Rootの時刻suffix/undolistは未実装。

- file固定版のconfirm/session90315は17:31:33Z returncode0で480、global/session91242は17:32:22Z returncode0で969、normal/session4119は17:33:45Z returncode0で1288全状態/元file一致。states/session75873は17:30:28Z returncode0で591、mapping-pty/session84991は17:29:23Z returncode0で47保存、screen/session52933は17:29:04Z returncode0で108画面、confirm-pty/session76141は17:29:13Z returncode0で145保存を完走した。bench/session63607は17:30:59Z returncode0。
- performance/session22251は17:29:28Z returncode0、100MB/80×24/warm/全10条件×100sampleで起動max2.805178/p99 2.403595ms、open max ASCII176.755449/Unicode227.792230/単一行215.695571ms、input p99最大0.729772/sample最大1.463993msで全目標内。release SHA256=ddbbb74ab219939835849a8dd0041d03e47e1183132e637b57303002e0374bb6。元126pty/session38699も17:33:51Z returncode0で完走し、元ハンドルのterminalを確認する。
- 大きなcountの境界は、事前にSourceのLinux long算術から予測を登録した独立4件をlarge-count-contract/session18299で17:33:49Z returncode0（観測収集）、全Native予測的中で確認した。数字laterとf laterで、LONG_MAXを現在sequence/save_curへ足すと負側へwrapし、Nativeは最初の将来headerまたは現状を選ぶ。Rootのusize飽和/clampは最新へ進み、4件とも本文だけが異なる。atolの上限を超える十進列もLONG_MAXへclampされる。元全状態を同-ex-history-large-count-contract.jsonへ保存した。通常countの486成功をこの4境界の成功へ読み替えず、最後の置換963の完走後に先行テスト→符号付きlongと同じ算術の修正を行う。既知差異には移さない。

- 最後のfile-substitute/session4132は17:35:53Z returncode0、963全状態/元file一致。全固定runを元ハンドルでterminalまで追跡し、runtimeを変える前に402ファイルhashの不変を監査した。/tmp/rust-vim-audit-ex-history-file-walk-baseline.pyはVERIFIED_FILE_HISTORY_BASELINE_WITH_FOUR_KNOWN_LARGE_COUNT_FAILURES、1021 Rust/10変更ファイル/元全回帰/性能の証拠を同-file-walk-baseline-audit.jsonへ保存した。既知の4未解消を明記し、f指定全体の成功とはしない。
- NativeのLinux longのwrapは、getdigitsのclampとは別に、現在値への加算と距離計算にも適用される。large-count先行Ex1とcore1はともにruntime失敗した。coreのforward数字targetは符号付き和が負なら最初の将来sequenceを選び、f target/距離はisizeのwrapping加減算を使う。通常の正範囲とNormalのu32 countは維持する。
- 元486入力を同順/全fieldで残し、独立Native4予測を末尾へ追加して490全状態とした。元27保存も同順/期待で残し、整数上限4件を追加して31ptyへ拡張する。既存失敗/予測/raw dataは上書きしない。
- 次の時刻指定のoverflowもtime-large-contract/session22003で17:35:54Z returncode0、制御clockの8予測が全的中した。LONG_MAX×m/h/dはLinux longで負へwrapしてコマンド名と逆方向へ動く。これは未実装の時刻suffix用の独立Native資料として同-history-time-large-contract.jsonへ全状態/undotree/clock条件と保存byteを残し、今回のRoot成功へ数えない。

- large-count修正後のcore/engine/Ex全テストは同-ex-history-large-count-first-green.logで成功。file-large-checks/session22176は17:38:54Z returncode0、workspace1023 Rust/ignore0、fmt/clippy/build/生成器/sh -n成功。最新sourceを同-ex-history-file-large-frozen-source.jsonへ固定した。
- large-count-fixed/session48751は17:39:15Z returncode0、元の独立4入力を同順で再実行し、全43register/71mark/本文/cursor/元fileが一致した。元4不一致JSONは保持する。数字の符号付き和が負なら最初の将来sequenceを選ぶこと、fの負側targetと距離のwrapはこの独立観測でも確認した。
- 正式490状態はfile-large-first/session22983、31保存はfile-large-pty/session46881。元280/443/486と元15/27を先頭へ維持し、全field/閾値/timeoutを残す。同じsourceで既存全回帰/性能/benchの最新gateも開始し、全ハンドルの終了前にruntime/driverを変更しない。

- file-large-first/session22983は17:42:42Z returncode0、490全状態/元fileが全一致した。元280/443/486を同順で保持し、追加4の独立Native予測も全fieldで通過した。file-large-pty/session46881は17:40:03Z returncode0、元15/27を先頭へ保持した31保存byte/termios一致。
- 最新固定版states/session25331は17:41:59Z returncode0で591、mapping-pty/session89445は17:40:54Z returncode0で47、screen/session22039は17:40:36Z returncode0で108画面、confirm-pty/session50876は17:40:44Z returncode0で145保存、confirm/session99624は17:43:04Z returncode0で480、global/session86319は17:43:53Z returncode0で969全状態/元file一致。bench/session78967は17:42:31Z returncode0で全workspace/all-features/lockedを完走した。
- performance/session51484は17:40:59Z returncode0、100MB/80×24/warm/全10条件×100sampleで起動max2.765276/p99 2.389994ms、open max ASCII180.447344/Unicode243.467849/単一行215.553424ms、input p99最大0.639588/sample最大0.806512msで全目標内。latest release SHA256=fc1094aca03d13ca11ba90bbc69396678c6215d5f012c2b666951bc3d05ce133。純粋Parser closureは変更していない。
- 次の時刻機能用の先行テスト案を/tmp/rust-vim-undo-times-test-draft.rs（core6件）と同-ex-history-times-test-draft.rs（Ex4件）へ準備した。独立Native12+8から本文/cursor/time_curを取り、時計の取得はRootだけとする計画である。まだrepoへ追加・実行していないので、時刻機能の成功や先行失敗の証拠へ数えない。現f版の全固定gateが終わるまではruntime/driverを変えない。

## 保存回数指定undo Exの正式gate（2026-11-08、全体は未達）

- 最後のfile-large-substitute/session31758は17:47:25Z returncode0で963全状態/元file一致。normal/session3302は17:45:16Z returncode0で1288全状態/元file、existing-pty/session25723は17:45:22Z returncode0で元126比較（124保存一致/readonly保持1/設計上の拒否1）と全端末復元を完走した。全元ハンドルでterminal0を確認し、402 runtime/driverファイルのhashは全固定run中不変だった。
- /tmp/rust-vim-audit-ex-history-file-large.pyはPASSED_FILE_EX_HISTORY_COMPONENT_GATES_BEFORE_COMMIT、workspace1023 Rust/ignore0と10変更ファイル、490history/591mapping/480確認/963置換/969global/1288normalの全state/file、元280/443/486入力と元15/27保存の保持、31履歴pty/47mappingpty/108画面/元回帰pty、全1,000性能sample/既存test名・ignore・allow/依存・既知差異・人の確認待ちの不変を監査した。gap元1失敗と整数上限元4失敗を削らず、修正後の全field一致と独立Native予測も確認した。監査JSONは同-ex-history-file-large-audit.jsonへ保存し、whole_ci_succeeded=false/goal_complete=falseを維持する。
- pure Parser target/lib/search_pattern/Regex AST・表は直近1,801秒/13,524,958回のclosureとhash不変である。今回のcore/engine/executorをfuzzした証拠へ流用しない。最新release SHA256=fc1094aca03d13ca11ba90bbc69396678c6215d5f012c2b666951bc3d05ce133。1021版の中間gateは4未解消付きのbaseline監査へ分け、1023版と混同しない。
- 実装したのは成功した保存とundo headerの結び付け、保存数f指定の最寄り/枝/0f/再保存/未保存変更の移動と、数字/f countのLinux long境界である。時刻suffix/undolistは未実装のためundo Exチェックは開いたまま。set badoption等の一般のbar中断のregister保持、silent resize cursor/Native undo status/map照会/他M3/M4/M5/最新clone全CI・リリース条件も未達。人の確認待ちは既存5件、goal active/PARTIALを維持する。

## 時刻指定undo Ex（2026-11-08、実装中）

- 保存回数版は91d4d35aa44d82c8b9f2c071fdd0aa69fe9f271cへ10ファイルをコミットし、clean worktreeを確認した。監査をCOMMITTED_FILE_EX_HISTORY_COMPONENT_GATESへ更新し、コミット前も保存した。全体goalはactive/PARTIALのまま。
- 準備済みcore6件/Ex4件をrepoへ追加し、同-history-time-core-api-red.log/同-ex-api-red.logで未実装APIによる失敗を先に確認した。coreへheader timestamp/clock/time_current、秒数指定targetを追加し、編集初回はtime_current=timestamp+1、undo/redoは通過headerの時刻へ戻す。Exへs/m/h/dとNative Linux longに従うunit乗算/符号反転のwrapを接続し、独立Native20条件の本文/cursor/time_curを含む6+4単体が成功した。
- 時計が戻る2境界もclock-back-contract/session82319で17:53:24Z returncode0、独立Native2予測が全的中した。closest_startと同値のheaderがある場合は、単なるOptionの最小距離ではNativeと異なる。core先行1件をruntime失敗させ、Nativeのsentinelと同値timestampのsequence選択をそのまま再現した。追加Ex1件も含むcore7/Ex5が同-clock-back-first-green.logで成功した。元のred/全Native undotreeを保持する。
- 時計の取得はRootのunix_timeだけで行い、mainは各Event前にEditor.set_timeへ秒を注入する。epoch前の端数も負側へfloorする変換をRootの独立5値の単体で検証した。engineは提供されたclockを各bufferへ設定し、load後や生成入力でactive bufferを同期する。std::time::SystemTimeをcore/engineへ持ち込まない。
- Ex driverへoptional time_steps（打鍵index→秒）と履歴5値の出力を追加した。従来入力は同じJSON schemaを維持する。Native helperはtime_stepsが指定された場合だけtest_settime制御と全undotree観測を追加し、既存の43register/71mark/本文/cursorは維持する。正式time比較は398入力を作成し、元の独立22を先頭に置いた。Native全undotreeはrawで保持し、共通のseq_cur/seq_last/save_cur/save_last/time_curの5値を追加比較する。未比較のNative entries全体が一致したとは主張しない。
- 元31履歴ptyを同順/期待で残し、実時間の秒移動（編集間2.1秒）、分/時/日、0s、unit overflow、mapping内保存、後続barの13を追加して44とした。待ち時間や既存timeoutは緩和しない。時刻比較をCIへ追加し、これから全checksとNative398/元490/44ptyを検証する。undolistは未実装のためundo Ex行をまだ閉じない。

- time-first-checks/session32126は18:03:12Z returncode0、workspace1036 Rust/ignore0、fmt/clippy/build/生成器/sh -n成功。time-first/session39715は18:07:25Z returncode0で398の全基準state/fileと履歴5値一致、numeric-file-first/session53675は18:07:59Z returncode0で元490全状態/元file一致、pty-first/session94391は18:06:04Z returncode0で44保存/termios一致。全元ハンドルのterminalを確認した。
- observer-default-contract/session37483は18:05:26Z returncode0で、コミット済みNative helperと追加後helperの4入力の全状態/保存byte/生成observer.vimの全文bytesが一致した。time_stepsを指定しない既存Native比較は観測コードも不変である。
- 第三の枝を作る追加観測third-branch-contract/session39699は18:08:12Z returncode0、独立Native4予測が全的中した。別の枝のheader3の直前へ時刻指定で止まると本文はheader1の状態だが、次のredo先が3、報告seq_curは2に保たれる。その後のCtrl-R/later1/earlier1も実測した。旧Rootは本文header番号と報告番号を同一視し、先行Ex1がseq1対2のruntime失敗、core1が未実装APIで失敗した。元全undotreeと予測/logを保持する。
- HistoryTargetで本文の移動先と直後のredo先を保持し、coreへ適用済みundo_positionと報告undo_sequenceを分けた。最寄りのheaderが開始位置の祖先なら実際にundoし、それ以外の枝の直前なら選択子を予約してheader番号-1を報告する。実際のundo/redo/新headerで報告番号を更新し、移動しない数字コマンドでは保持する。core/engineの移動終了判定と保存要求が捕捉するsequenceは本文位置を使う。元のtarget projection API/assertを残し、core/engine/Ex全テストは同-third-branch-first-green.logで成功した。次は元398を保ってこの境界も正式比較へ追加する。

- 追加保存境界の最初の8観測はposition-integration-contract/session33206で18:14:46Z returncode1、clock-ack待ちのtimeoutで観測不能となりJSONは未生成だった。元logを保持し、データ生成が成功したとはしない。同じ最初の入力の診断用再実行はNative本文/全undotreeを正常に得た。元一過性のANSIはなく原因を断定しない。
- 時計要求の内容を最終pathへ直接書くと空fileが一時的に可視になる弱点を切り分けた。旧protocolへ書込途中の120ms停止を注入した/tmp/rust-vim-history-clock-publication-fault-oldではNative E684とclock-ack欠落が再現し、元timeoutと同じ待機失敗になった。JSON/ANSI/clock indexを保存した。通知を同dirのpending fileへ書き終えてからrenameする方式へ直し、同じ120ms停止のfault-atomicはtime_cur1001/本文bcdef/E684なし/正常終了となった。timeout/待ち時間の閾値や比較fieldは緩和していない。
- atomic protocol後のposition-integration-atomic/session37982で、同じ8予測を再観測した。元4の第三枝境界と合わせ12入力を元398の後ろへ追加し、410状態とした。wでの本文位置の保存、Ctrl-R、数字の0/1/2、保存回数からの別枝の直前も含め、Native全undotreeと基準全stateを保持する。

## 時刻指定undo Exの正式gate（2026-11-08、全体は未達）

- position-atomic-checks/session41352は18:19:53Z returncode0、workspace1038 Rust/ignore0、fmt/clippy/build/生成器/sh -n成功。position-atomic/session18632は18:24:27Z returncode0、元398を先頭に保持した410入力で本文/cursor/43register/71mark/元fileとseq_cur/seq_last/save_cur/save_last/time_curの5値が全一致した。Native全undotreeをrawのまま保持するが、entries全体を一致判定したとはしない。position-numeric-file/session72235は18:24:54Z returncode0で元490全状態/元file一致、position-pty/session46984は18:23:00Z returncode0で元31と初回44を保った44保存/termios一致。
- 最新固定版はstates/session79999が18:24:29Z returncode0で591、mapping-pty/session62039が18:23:25Z returncode0で47、screen/session95937が18:23:06Z returncode0で108画面、confirm-pty/session88847が18:23:15Z returncode0で145保存。confirm/session65872は18:25:35Z returncode0で480、global/session25389は18:26:24Z returncode0で969、normal/session31599は18:27:47Z returncode0で1288、substitute/session87885は18:29:55Z returncode0で963全状態/元file一致。existing-pty/session17926は18:27:53Z returncode0で元126比較と全端末復元を完走した。全元ハンドルでterminal0を確認した。
- performance/session7633は18:23:29Z returncode0、100MB/80×24/warm/全10条件×100sampleで起動max2.561551/p99 2.409815ms、open max ASCII183.436730/Unicode223.395255/単一行212.351546ms、input p99最大0.527845/sample最大0.592838msで全目標内。latest release SHA256=60a38754b8d5dd57c5961ff9cb600a54b4815b93dc4d37c15000a85b973367ae。bench/session26979も18:25:02Z returncode0で全workspace/all-features/lockedを完走した。
- /tmp/rust-vim-audit-ex-history-time-position.pyはPASSED_TIMED_EX_HISTORY_COMPONENT_GATES_BEFORE_COMMIT、1038 Rust/18変更ファイル、全state/file/履歴5値/元corpus/44履歴pty/47mappingpty/108画面/元回帰pty/全1,000性能sample/既存test名・ignore・allow/依存・既知差異・人の確認待ちの不変を監査した。clock通知の故障注入とatomic対策も確認した。追加後のNative default helperはobserver-default-atomic-contract/session30879で18:25:11Z returncode0、元4入力の全state/bytes/生成observer全文bytesが再び不変だった。監査JSONは同-time-position-audit.jsonへ保存し、whole_ci_succeeded=false/goal_complete=falseを維持する。
- pure Parser target/lib/search_pattern/Regex AST・表は直近1,801秒/13,524,958回のclosureとhash不変であり、新しいundo runtimeをfuzzした証拠へ流用しない。時刻の取得はRootだけに残し、core/engineへSystemTimeの読取を追加していない。
- 解消したのは時刻suffixと、その移動で別の枝の直前に止まったときの本文位置/報告番号/redo先の保持である。undolist、Native undo表示、silent resize cursor/map照会、その他M3/M4/M5/最新clone全CI・リリース条件は未達。undo Ex行をまだ閉じず、人の確認待ちは既存5件、goal active/PARTIALを維持する。
- 次のundolist表示のNative観測はundolist-screen-contract/session62208で18:32:32Z returncode0。9入力（empty/single/linear/branches/saved/100秒/12時間超/silent/30枝page）の全24×80セル/footer80/cursor/原ANSIと保存byte/termiosを同-undolist-screen-contract.jsonへ保存した。emptyはNothing to undoをfooterへ出すがcursorは本文へ戻りEnter待ちなし。一覧はheader/leaf行とPress ENTERのprompt、30枝では-- More --になる。silent mappingからの明示undolistも表示される。時刻1000のlocal表示は09:16:40（Asia/Tokyo）である。これは独立Native観測であり、未実装のRoot表示を成功としない。

## undolistの実装と先行検証（2026-11-08、未コミット・全体未達）

- coreにleafのsequence/根からのchanges/timestamp/save_numberを読むUndoBranchを追加し、先行API失敗後4単体とcore全体が成功した。Rootにlocaltime_r/strftime/tzsetによる時刻整形を隔離し、libc=0.2.191を直接依存へ追加した。既存lockのpackage版は変更せずRootの依存一覧だけを追加した。理由をdesign/decisionsへ記録した。Root先行API失敗後3単体、UTC/JST/US DSTの境界33条件が固定Nativeへ一致した。正式scriptはscripts/differential-history-time-format.py、原データは/tmp/rust-vim-undolist-format-formal-first.json、recorderはundolist-format-formal-firstで19:26:00Z returncode0。
- Engineに非同期FormatHistoryTimes/HistoryTimesFormatted、一覧/Enter待ち/Moreページと中断・保留入力を追加した。先行失敗後Engine6、Ex3、View4単体が成功した。Root main/Ex driverとRendererへ接続した。初回37画面比較はcached Rendererへの接続漏れで9入力中8不一致となった。元JSON/logを保持し、cached Renderer先行テストの失敗後に接続を修正した。正式scripts/pty-undolist-screen.pyは9入力37画面の全24×80セル/footer80/cursorがNativeへ一致し、/tmp/rust-vim-undolist-screen-formal-first.jsonへ原ANSIも保持した。recorderはundolist-screen-formal-firstで19:26:12Z returncode0。
- 実ptyの最初の5入力は3番目のbulk iA<Esc>uでRootがInsertのままとなりtimeoutした。元入力とlogは/tmp/rust-vim-undolist-pty-original-bulk-esc.py、undolist-pty-first recorderへ保持する。既存pty fixtureと同じ物理Escapeの160ms区切りを置いた別script（timeoutlen80/ttimeoutlen20/process10sは不変）では5入力のNative/Root/期待保存byteとtermiosが全一致した。/tmp/rust-vim-undolist-pty-settled-esc.py/.json、recorder undolist-pty-settled-escは19:30:35Z returncode0。元の曖昧なbulk Escape入力を製品修正済みとは扱わない。正式corpusへの収録は残件。
- 継続bar付きundolist|dのNative画面では、Enter後に一部の本文行が重複して残る。Native内部screenstringとvt100のどちらによるか未診断。/tmp/rust-vim-undolist-screen-bar-contract.py/.jsonへ原画面を保持し、既知差異にも成功にも振り替えない。
- mapped-ack-contractは19:37:28Z returncode0で3入力の観測を完走した。:nmap x l後のundolist待ちへtyped xとmapping生成xを入れる2入力では、Nativeは本文Aabcdefを保持してcursor列2へ進むがRootはAを削除して列1となる。CRをxへmapしてもCR待ち解除では本文を変更しない3番目は一致した。全state/履歴/元fileは/tmp/rust-vim-undolist-mapped-ack-contract.jsonへ保持。原因は待ち解除の通常キーをconsume_keyへ直接渡してmapping解決を飛ばす経路である。Native message.cのwait_returnはins_char_typebufで通常入力へ戻す。先行回帰テストとqueueへの復帰修正を次に実行する。
- 未実行は新実装の全workspace fmt/clippy/test/build、正式undolist state corpus/pty、追加pager/global/continuation境界、性能・監査・コミット。undo Exチェックは未完了のまま、人の確認待ちは既存5件。goal active/PARTIAL。

- mapped-ack先行テストは型名の誤りによるcompile失敗を保持した後、runtimeでTypedの本文A削除を再現した。通常キーをsource/remap/silent付きで入力キューへ戻し、記録も通常経路で1回だけ行うよう修正した。Engine8単体と独立Native元3入力の全state/履歴5値/元fileが一致した（undolist-mapped-ack-fixed、19:41:04Z returncode0）。同じ直接consumeの形は既存の警告ackにもあり、undo以外の残件として保持する。
- undolist-workspace-firstは19:41:47Z returncode0でfmt/clippy/workspace全test/build/生成器/sh-n成功。続く変更後の最終gateとは区別する。正式undolist143状態の初回は142一致/1不一致（case124、空履歴のundolist|undolist後EnterでRootだけ行移動）。元JSONを/tmp/rust-vim-undolist-state-first.jsonへ保持した。Native内部screenstring/全端末セルからNothing to undoの2行とEnter待ちを独立確認し、Ex先行1失敗後、同じ同期継続内だけ空報告を集約する修正でEngine8/Ex4が成功した。正式143の再比較を実行中。
- bar後の重複行は/tmp/rust-vim-undolist-screen-bar-internal-atomic.jsonの全8時点でNative内部screenstringとvt100全セルが一致した。したがってparser由来ではなくNative自身の画面に残る挙動であり、Rootの一致は未達。最初の内部画面観測は書込途中JSONを読んで失敗したため原logを保持し、観測fileをpendingへ書いてrenameしてから読む方式で収集した。元不一致やtimeoutを消してはいない。
- 正式画面corpusは元9入力/37画面を先頭へ残し、空報告2/3回と55枝でのj/d/f/Gを追加して15入力へ拡張し、先に比較中。Native message.cからMoreはf/pageup/pagedown/矢印を受け付け、d/uはRows/2であることも確認した。現在のCtrl系aliasには未検証があり、成功したとは扱わない。

- undolist-state-empty-fixedは19:45:19Z returncode0で元143状態/履歴5値/元fileが全一致した。追加の独立integration16（global、bar、空報告3回）は19:46:17Z returncode0で全field一致し、元143を先頭へ残して正式corpusへ収録した。さらにmacro記録3/noremap1も追加して163状態を検証中。
- 元44入力を同順/期待で先頭へ残した正式49履歴ptyは19:44:09Z returncode0で全保存byte/termios一致。途中で空報告2回のruntimeを修正しているため、この結果は中間検証として保存し、最終固定sourceで再実行する。今回の49入力に空報告2回の入力は含まれない。
- 15入力69画面の先行比較ではd/fだけが不一致となり、Nativeの55枝に対するd=12行/f=23行を確認した。Engine先行9番目のtestはfでruntime失敗し、d/fの修正後全9が成功した。特殊キーのenumを誤って仮定した中間compile失敗も保持し、存在しないvariantは除いた。既存KeyはChar/Alt/Control/Escape/Enter/Backspaceであり、矢印/PageUp等の拡張は未検証の残件である。
- 元15を先頭へ残した21入力109画面ではb/u/k/gの戻りスクロールが全一致し、無効なx/Ctrl-Dだけfooter/cursorが不一致となった。Nativeは詳細helpとcursor64を出す。View先行testのruntime失敗後、Moreのhelp状態を追加してEngine9/View5が成功した。原JSONは/tmp/rust-vim-undolist-screen-pager-controls-first.jsonへ保持する。新しい全21入力と163状態、33時刻、workspaceの固定gateを実行中。

## undolist固定版のgate（2026-11-08、全体未達）

- workspace-controls/session3574は19:48:51Z returncode0、1063 Rust/ignore0、fmt/clippy/all-features build/生成器/sh-n成功。state-recording-first/session3167は19:48:51Z returncode0、元143と独立integration16を先頭へ残した163入力で本文/cursor/43register/71mark/履歴5値/元fileが全一致した。macro記録3/noremap1も含む。screen-controls-fixed/session65138は19:48:37Z returncode0、元9/15を同順に保った21入力109画面の全24×80セル/footer/cursorと端末復元が一致した。format-controlsは19:48:10Z returncode0で3TZ/DST境界33件一致。
- 366 runtime/driver/scriptとCargoファイルのhashを/tmp/rust-vim-undolist-frozen-source.jsonへ固定した。既存gateのhandleはconfirm40576/substitute75309/global34767/normal54329/mapping67323/time40815/number77136/history-pty27738/mapping-pty80692/mapping-screen48823/confirm-pty22362/existing-pty67761/bench95530/performance87613。全終了前にruntime/driverを変更せず、同じhandleをterminalまで追う。
- mapping/session67323は19:51:06Z returncode0で591全状態/元file/aux file一致。mapping-pty/session80692は19:50:31Z returncode0で47保存/termios、mapping-screen/session48823は19:50:13Z returncode0で18入力108画面、confirm-pty/session22362は19:50:22Z returncode0で145保存/端末復元が成功した。元handleのterminal0を確認した。
- performance/session87613は19:50:44Z returncode0。100MB/80×24/warm/全10条件×100sampleで起動max2.754746/p99 2.454654ms、open max ASCII205.094499/Unicode258.384797/単一行235.631947ms、input p99最大0.960106/sample最大0.984281msで全目標内。release SHA256=cb4fb149da7971a151cfc40756778ff0b1d9214fd089ef3d3bed3ac17c2ad2eb。性能は成功したが最新clone全CIの結果ではない。

- history-pty/session27738は19:51:18Z returncode0、固定sourceで49保存byte/termios一致を完走した。history-time/session40815は19:51:42Z returncode0で410全状態/履歴5値/元file一致、history-number/session77136は19:52:09Z returncode0で490全状態/元file一致。confirm/session40576は19:52:10Z returncode0で480全状態/元file一致。いずれも元handleのterminalを確認した。
- 次のbar再描画の調査ではNative drawscreen.cのmsg_scrolled処理を読む。スクロールが少ない場合はscreen_ins_linesで戻し、w_upd_rowsに上端の復元行数を設定する。元2観測の重複位置が一覧2/3行の境界と合うため、Rootの全面再生成とNativeの部分更新の差が仮説である。後続編集の範囲/折返し/移動/再編集/強制再描画での独立観測がまだ必要であり、この仮説からruntimeは変更しない。

- global/session34767は19:53:01Z returncode0で969全状態/元file一致、bench/session95530は19:52:14Z returncode0でworkspace/all-features/lockedを完走した。元handleをterminal0まで確認した。
- 追加の独立Native bar観測8入力48画面はscreen-bar-variants-native/session52767で19:53:12Z returncode0。内部screenstringとvt100が全時点で一致した。delete-first/secondはEnterとj後に重複が残るが、次のxで解消した。3行の枝一覧後のdeleteは次のx後も4行目の重複が残り、Ctrl-Lで解消する。末尾行削除・同じ行数の置換・yank・normal xの結果も原ANSI/内部全セルとともに/tmp/rust-vim-undolist-screen-bar-variants-native.jsonへ保存した。単純な本文snapshotの混合で一律に再現できると断定せず、部分描画の追加残件とする。
- Source確認で、最後のページのEnter待ちはj/d/fを通常操作へ流さず待ち続ける経路、BackspaceはMoreのときだけスクロールで通常Enter待ちでは入力へ戻す経路がある。現在の実装と異なる可能性があるため、追加6画面入力の独立比較を/tmpで実行中。既存の正式21成功をこの境界の成功へ流用しない。

- normal/session54329は19:54:25Z returncode0で1288全状態/元file一致。追加ack-screen-contract/session3832は19:54:34Z returncode1、全6入力の観測は完走し、j/d/f/Ctrl-Fの4画面不一致を保持した。j/d/fはNativeがEnter待ちを維持するのにRootだけ通常操作へ戻る。Ctrl-B/Uは全画面一致、Ctrl-FはEnter待ちを解除した時点のcursorは同じでも、その後の本文viewport/Enter移動が異なる。Normalページ移動の別境界として切り分けが必要であり、単にackの3キー修正で全6が解消するとはしない。原データは/tmp/rust-vim-undolist-ack-screen-contract.json。先行Engineテスト案だけを/tmpへ準備し、残る固定gate完走前にruntimeは変更しない。

- 最後のsubstitute/session75309は19:56:33Z returncode0、963全状態/元file一致。existing-pty/session67761も19:54:59Z returncode0で元126比較（124保存一致/readonly保持1/設計上の拒否1）と全端末復元を完走した。全14の元handleをterminal0まで追跡し、366固定sourceは全run中不変だった。
- /tmp/rust-vim-audit-undolist.pyはPASSED_UNDOLIST_COMPONENT_GATES_WITH_OPEN_SCREEN_BOUNDARIES、1063 Rust/ignore0、31変更ファイル、163新全状態/490履歴/410時刻/591mapping/480確認/963置換/969global/1288normalと元file、49履歴pty/47mappingpty/109新画面/108元画面/33TZ/元回帰pty、全1,000性能sampleを監査した。元143中の1失敗、元画面のd/fとhelp失敗、曖昧なbulk Escape入力、bar重複とack6中4不一致を残している。依存の差分はRootのlibc固定直接依存のみでlock内package版は不変。既存test名/ignore/allow・既知差異・人の確認待ちの不変も確認した。監査JSONは/tmp/rust-vim-undolist-audit.jsonへ保持する。
- pure Parser target/lib/search_pattern/Regex AST・表は直近1,801秒/13,524,958回のclosureとhash不変。undo実行や表示処理のfuzzと混同しない。一覧機能のcomponent gateは成功したが、bar部分再描画、最終ページj/d/f、Ctrl-F viewport等を未達として明記する。undo Exチェックを閉じず、whole_ci_succeeded=false/goal_complete=false、人の確認待ち5件を維持する。

## undolistの最終ページ待機境界（2026-11-08、実装中）

- 一覧のcomponent gateを1e013923e95f82975fc4f9b71d05cf59ed343fcdへ31ファイルでコミットし、clean worktreeを確認した。監査をCOMMITTED_UNDOLIST_COMPONENT_GATES_WITH_OPEN_SCREEN_BOUNDARIESへ更新し、コミット前JSONも別保存した。undo Ex全体とgoalは未完了のまま。
- Native6観測から用意したEngine先行テストはjでruntime失敗した。表示済み行数がrows-2を超えた最後のEnter待ちではj/d/fを消費し、一覧を保持するよう修正した。Engine10が成功した。元21入力109画面を同順/全fieldで残し、j/d/f3件と高さ21/22枝の2境界を追加した26入力137画面はlast-page-screen-first/session99634で19:59:09Z returncode0、全一致した。
- BackspaceはSourceではMoreだけのスクロールであり、短いEnter待ちでは通常mappingへ戻す。独立Nativeのnmap <BS> lは本文Aabcdef/cursor列2、旧Rootは列1のままであることを確認し、Engine先行testもruntime失敗した。BackspaceのスクロールをMoreだけへ限定し、Engine11が成功した。元163状態を同順に残して独立NativeのBS mappingを追加し164状態へ拡張した。
- 無割当Backspaceの実ptyはNative cdef対Root bdefで不一致となり、元保存byte/termiosを/tmp/rust-vim-undolist-ack-backspace-contract.jsonへ保持した。Normal parser自体がBackspaceを受理しない別の境界であり、今回のmapping復帰修正で解消したとは扱わない。Ctrl-F viewportも別の未解消観測のまま。
- Escape mappingの追加Native予測（2回lでcursor列3）は外れ、実測はNative列1/Root列2となった。原全stateは/tmp/rust-vim-undolist-ack-escape-map-contract.jsonへ保持する。終端の観測用Escapeとprefix待ちの影響も未診断であり、推測からEscapeのruntimeは変更していない。
- 親gateから変えたruntimeはhistory_output.rsの2条件だけであり、追加単体と2比較scriptを除く362 source/driver/Cargoは不変。既存のsubstitute/global/normal/mapping/history差分scriptにはundolistの入力がなく、新条件には入らないこともrgで確認した。親の全回帰の証拠と今回の追加gateを分ける。新sourceを/tmp/rust-vim-undolist-ack-frozen-source.jsonへ固定し、checks79307/states26080/screen98019/pty14265/performance72808/bench19134を実行中。元handleの完走前にruntime/driverを変えない。

- ack-checks/session79307は20:01:05Z returncode0で1065 Rust/ignore0、fmt/clippy/build/生成器/sh-n成功。ack-states/session26080は20:01:29Z returncode0、元163を同順に残した164全状態/履歴5値/元file一致。ack-screen/session98019は20:01:27Z returncode0、元21を同順/全セルで残した26入力137画面が一致した。j/d/fと21/22枝の高さ境界も通過した。元handleのterminal0を確認した。独立実ptyのBS mappingも20:00:59Z returncode0、Native/Root/期待bdef保存と端末復元が一致した（/tmp/rust-vim-undolist-ack-backspace-map-pty.json）。

- ack-pty/session14265は20:02:32Z returncode0、元49入力/期待/timeoutを保持し、全保存byte/termios一致。ack-performance/session72808は20:01:56Z returncode0、100MB/80×24/warm/全10条件×100sampleで起動max26.391101/p99 16.501655ms、open max ASCII391.610216/Unicode239.369679/単一行218.850124ms、input p99最大1.003493/sample最大3.333811msで全目標内。前回より大きい測定値もそのまま残し、再試行で良い値へ置換しない。release SHA256=80251e031498d7f6f0fbd5f2bba7ac3068441de77cc09511c978d385e8697815。
- 最後のack-bench/session19134は20:03:23Z returncode0でworkspace/all-features/lockedを完走した。全6元handleと追加BS実ptyのterminal0を確認し、366固定sourceは全run中不変だった。今回の新条件に入らない旧全状態回帰は親1e013923の固定gateへ明確に分け、新版で再実行したとは言わない。
- 解消したのは一覧の最終ページのj/d/f消費と、短い待機のBackspaceを通常mappingへ戻す点である。bar部分再描画、Normalの無割当BS/Ctrl-F、Escape mapping観測の診断、特殊キー/resize等の残件は保持し、undo ExチェックとM3全体/M4/M5/最新clone全CI・リリース条件を未完了のまま残す。人の確認待ちは既存5件、goal active/PARTIAL。

## undolistの後続編集と表示背景（2026-11-08、未コミット）

- ack境界の5ファイルは6f1dc38d1a720549c6dee083302a02383735a860へコミットし、clean worktreeを確認した。監査はCOMMITTED_UNDOLIST_ACK_BOUNDARIES_COMPONENT_GATESへ更新し、コミット前JSONも保持した。
- bar後の背景のRoot先行テストをEngine/Viewへ1件ずつ追加した。両方がruntime失敗し、Engineのpresentation_bufferは編集後本文を返し、Viewの先頭はNative thirdに対してfourthとなった。原logは/tmp/rust-vim-undolist-background-first-red.logと同-background-view-red.log。
- 履歴表示の開始時にBuffer::from_snapshotで本文/raw bytesを共有し、表示用cursor/viewportも保持するHistoryBackgroundを追加した。既存presentation_bufferへ接続し、Viewはpresentation_cursor/viewportで背景を描く。一覧中は実本文cursorに追従してviewportを動かさず、highlightのoffsetも実際に描いたpresentation_bufferを使う。後続編集は実Bufferへ直ちに反映したままにし、一覧を閉じると表示用snapshotを外す。Engine12/View6の先行テストは成功した。
- 独立Nativeでundolist後に1行コピーを50回続けた1入力4全画面を取得し、内部screenstringとvt100の一致を確認した（background-grow-native/session92304、20:07:30Z returncode0、/tmp/rust-vim-undolist-background-grow-native.json）。一覧中は元のthird/fourth/fifthが背景に残り、Enter後は末尾行が画面22へ表示される。長いEx commandの残りが一覧行の右側に残る別のNative表示も観測した。元データを保持し、この右側残存までRoot一致したとは扱わない。
- 50コピーの追加Viewテストは背景保持を通過したが、Enter後のNative cursor22に対しRoot cursor0でruntime失敗した。M1の既存design/decisionsは遠いジャンプ先を画面先頭へ置く意図的な規則で、元17 viewport testもこれを固定している。元期待は変更せず、一覧終了直後だけ旧viewportから下端へ収める一度限りの復元要求を追加した。追加7 Viewと元17 renderは同-background-growth-second-green.log/同-background-original-viewport-tests.logで成功した。通常の遠いジャンプの期待を弱めていない。
- Nativeのbar後のstale行、長いEx commandの右側残存、Normal無割当BS/Ctrl-FとEscape mappingの診断、特殊キー/resize等はまだ残る。新background版のfull workspace/全画面/状態/pty/性能/監査はこれからであり、undo Exチェックもgoalも閉じない。

- 背景の追加8入力32全画面はbackground-bar-first/session94306で20:13:04Z returncode1。観測自体は全8完走し、delete-first/second/branch-deleteはlistedが一致してEnter/motionの古い行だけが不一致となった。delete-last/replace-first/replace-second/yankは全4画面一致した。normal-deleteはlistedから不一致で、Rootの:normal生成キーが一覧待機への回答として流れ、一覧自体を閉じる別の入力コンテキスト問題だった。予測した5完全一致に対し4完全一致であり、この外れを保持する。全Native/Rootセル/footer/cursor/原ANSIは/tmp/rust-vim-undolist-background-bar-first.jsonへ残し、fieldや観測段階を省いて成功へ振り替えない。
- Engine/Viewの変更crate全テストは/tmp/rust-vim-undolist-background-changed-crates.logで成功した。新しいCore Snapshotの用途は一時的な表示だけであり、undoノードは従来の差分のまま。背景共有と一覧終了時の復元要求の判断をdecisionsへ記録した。正式26画面/164状態とfull workspace/保存/性能のgateを次に実行する。

- 背景版の366 source/driver/script/Cargoを/tmp/rust-vim-undolist-background-frozen-source.jsonへ固定した。親gateからの変更は6ファイルで、undo/parser/Cargo/Root I/Oは不変。正式handleはchecks46545/states74649/screen92996/pty48425/confirm-pty8824/mapping-screen32109/performance82495/bench22139。
- background-checks/session46545は20:16:51Z returncode0、1068 Rust/ignore0とfmt/clippy/build/生成器/sh-n成功。states/session74649は20:17:13Z returncode0で164全状態/履歴5値/元file一致。screen/session92996は20:17:12Z returncode0で26入力137全画面、mapping-screen/session32109は20:17:11Z returncode0で既存18入力108画面、confirm-pty/session8824は20:17:21Z returncode0で145保存/端末復元が成功した。元handleのterminal0を確認した。

- background-pty/session48425は20:18:17Z returncode0、元49保存/期待/timeoutを保持して全byte/termios一致。background-performance/session82495は20:17:41Z returncode0、100MB/80×24/warm/全10条件×100sampleで起動max19.607550/p99 12.310108ms、open max ASCII424.395312/Unicode242.080478/単一行229.537230ms、input p99最大1.043919/sample最大1.064506msで全目標内。release SHA256=19b15ed491c72e47198a379f6f622a3402e10863a1ed8288f1d58bcc5bdbc331。
- 最後のbackground-bench/session22139は20:19:06Z returncode0、workspace/all-features/lockedを完走した。全8正式handleのterminal0を同じhandleで確認し、366 sourceは全run中不変だった。
- 次のnormal-screen-contract/session81110は20:17:45Z returncode1、6入力24画面の全観測を完走した。normal x/normal! x/normal mapped Q/normal @a/normal内のundolist mappingの5入力でRootが一覧を閉じる不一致が出た。normal! Qは全画面一致した。後者は非再マップのQという別コマンドの挙動も含むため、単に全generated入力を一覧の回答から外せば6件とも一致すると断定しない。原データは/tmp/rust-vim-undolist-normal-screen-contract.json、先行Engine案は/tmp/rust-vim-undolist-normal-output-test-draft.rs。固定gate中のruntimeは変更していない。

## undolistとnormal生成入力（2026-11-08、未コミット）

- 表示背景の8ファイルは60c3e84bac4f5c52bb077cf4d2a41872f95f1b66へコミットし、clean worktreeを確認した。監査をCOMMITTED_UNDOLIST_BACKGROUND_COMPONENT_GATES_WITH_OPEN_RENDER_AND_INPUT_BOUNDARIESへ更新し、コミット前も保持した。
- 用意済みのEngine先行testを追加し、normal本体xは編集されるが一覧が消えるruntime失敗を同-normal-context-red.logへ保存した。通常のEnter待ち中に有効なnormal frameのgenerated keyがある場合だけ、mapping解決と通常編集へ送り、一覧回答として消費しないようにした。TypedとMoreは従来の待機経路を保つ。Engine13は同-normal-context-first-green.logで成功した。
- 独立Native元6画面の再比較では元5不一致が全て解消したが、前は一致したnormal! Qだけが不一致になった（normal-screen-first-fix/session48063、20:21:21Z returncode1）。元の対照入力を削除せず、Source normal.c:nv_exmodeとex_docmd.c:do_exmodeを確認した。末尾Qは一度Ex modeへ入り、normalの残入力がなければ即座に戻ってupdate_screen(CLEAR)とneed_wait_return=falseで一覧を消す。
- 2Q/dQを追加した独立8入力32画面はnormal-q-context-contract/session42727で20:23:07Z returncode1、全観測を保持した。Native Q/2Qはfooter空、dQはPress ENTERのままで、登録した予測は全て的中した。RootはQ/2Qだけが未一致だった。Engine先行14番目もQでruntime失敗した。
- parserのmapping許可/operator待ちとqueue先頭のNormalEndを使い、通常frame末尾のQによる全再描画だけを処理した。Q全般のEx modeや後続Ex mode入力を実装したとは扱わない。Operator待ちdQやrQの文字置換をこの表示処理へ入れない。Engine14は同-normal-q-first-green.logで成功した。8画面入力の全field比較を再実行中であり、元6の不一致/対照と全raw dataを保持する。
- Moreの途中でbar後続を進める時機、Nativeの部分再描画、長いExの右側残存、未割当BS/Ctrl-FとEscape probe、特殊キー/resize等は残す。まだ新normal版の全workspace/正式corpus/pty/性能を検証しておらず、undo Exもgoalも未完了。

- normal-q-context-fixed/session34563は20:24:42Z returncode0、元6と追加2を同順/全fieldで残した8入力32画面が全一致した。rQの置換を誤って消去と判定しないケースもEngineへ追加し、14単体が成功した。元26を先頭へ保ち、normal x/normal! x/remap/noremap/macro/normal内undolist/2Q/dQ/rQの9を追加して正式35入力173画面とした。元164全状態へ同じ9を追加して173状態、元49ptyの後ろへNormal Enter mappingの1保存を追加して50とした。既存入力/期待/閾値を変更しない。
- Engine全テストは同-normal-engine-all.logで成功。366 sourceを/tmp/rust-vim-undolist-normal-frozen-source.jsonへ固定した。変更はruntime3（history_output/input/input_queue）、単体1、script3の計7ファイル。正式handleはchecks35672/states17018/screen3576/pty85578/performance19965/bench29569。全run中runtime/driverを変更しない。
- normal-checks/session35672は20:27:18Z returncode0、1070 Rust/ignore0、fmt/clippy/build/生成器/sh-n成功。states/session17018は20:27:45Z returncode0で173全状態/履歴5値/元file一致。screen/session3576は20:27:51Z returncode0で35入力173全画面と端末復元が一致した。元handleのterminal0を確認した。
- More中のbar実行時機を独立6入力（d/normal! xと、Escape/q/Space完走）で調査中。Native予測は中断なら本文不変、Space完走ならdが先頭行を削除しnormal xが先頭文字を削除する。予測と全fieldを/tmp/rust-vim-undolist-more-continuation-contract.py/.jsonへ保持し、正式normal gateの成功へ流用しない。

- normal-pty/session85578は20:28:46Z returncode0、元49を同順/期待で先頭に残した50保存byte/termiosが一致した。normal-performance/session19965は20:28:09Z returncode0、100MB/80×24/warm/全10条件×100sampleで起動max18.335990/p99 16.586894ms、open max ASCII447.080242/Unicode246.649329/単一行217.274206ms、input p99最大0.584855/sample最大0.585036msで全目標内。release SHA256=9e4d657a2ac2a21c9ca2828b477176167da16ee71910dbb9b457bf073c0d42d0。
- 最後のnormal-bench/session29569は20:29:34Z returncode0、workspace/all-features/lockedを完走した。全6正式handleを同じhandleでterminal0まで追跡し、366 sourceは全run中不変だった。
- Moreの独立6入力はmore-continuation-contract/session57173で観測を完走し、比較はreturncode1で5不一致（0/1/3/4/5）。Native本文の事前予測6件はすべて的中した。dはRootだけがEscape/q中断前に実行され、normal xはSpace完走後にNativeだけが実行された。normal xの中断2件は本文が同じでもregister/mark/historyのいずれかで異なっており、本文一致へ省略しない。全fieldと履歴5値/元fileを/tmp/rust-vim-undolist-more-continuation-contract.jsonへ保持し、次の先行テストとする。
- normalのcomponent gateは成功したが、Moreの継続時機/中断、Native部分再描画、長いEx右側残存、未割当NormalキーとEscape probe、特殊キー/resize等は未達。undo ExチェックとM3/M4/M5/最新cloneの完了条件を閉じず、人の確認待ち5件、goal active/PARTIALを維持する。

## Moreの後続barと中断（2026-11-08、未コミット）

- normal入力の8ファイルは5cdc172a726b24fa8f727bd6682da6c3834d9e22へコミットし、clean worktreeを確認した。監査はCOMMITTED_UNDOLIST_NORMAL_CONTEXT_COMPONENT_GATES_WITH_OPEN_MORE_AND_RENDER_BOUNDARIESへ更新し、コミット前も保持した。
- Engineにページ完了前のbody不変/Spaceでのd実行/q・Escapeでの取消を追加し、runtimeで先行失敗した（同-more-bar-red.log）。Exの:y後More/normal末尾をqで止めるtestも、本文は不変だがコロンregisterが新しいままというruntime失敗を記録した（同-more-register-red.log）。
- Moreが終わるまでHistoryContinuationへ後続Ex/input source/silent/以前のcolon registerを保留し、最後の出力行を表示した後に1回だけ再開するようにした。q/Escape/Ctrl-C/新しい:で後続とnormal/globalの生成入力を取り消し、未実行barがある場合だけ以前のcolonへ戻す。元6観測の全state/履歴5値/元fileはmore-continuation-fixed/session60528で20:37:04Z returncode0、全一致した。
- Moreの応答はTypedだけを取得する。混在/反復segmentからその1キーだけを取り出し、前後のgenerated tapeと未展開反復を元順で保持する。展開済みVecDequeの独立oracleに対する全offset/反復の先行失敗後に成功し、u32::MAX回のgeneratedだけのtapeは走査展開せず応答なしと判定した（同-more-typed-queue-red.log/同-first-green.log）。Macro/mappingの残りがMoreのhelp入力として消費されるのを防ぐ。
- 独立More-mapped-tailの5全画面はsession17915で20:36:58Z returncode0、Native/Rootの全セル/footer/cursorと端末復元が一致した。Engineでもgenerated xを保留してpromptを変えず、Typed Space後に1回実行する追加testが成功した。
- 先頭に:yを置いた4観測では、barなしのundolist中断はcolonをundolistへ更新し、barありの中断だけyへ戻す。最初の全4をyとする予測は2件外れた。旧script/log/原JSONを保持する。修正後Root比較自体は全4一致したが、同じ未訂正の予測で2回目のscriptも失敗したため、原因を旧oracleと明記した。独立Native結果に基づく別scriptを同じ4入力/全fieldで作り、more-cancel-register-corrected/session40656は20:40:28Z returncode0で成功した。元2失敗を上書きしない。
- formatter待ちでCtrl-Cを受ける先行Ex testもcolonが新しいままでruntime失敗した。保留formatterと出力継続をまとめて取消し、未実行barだけ以前のcolonへ戻すように修正し、遅いformat結果によるd実行/一覧復活を防いだ。Engine15/Ex6は同-format-bar-interrupt-first-green.logで成功し、mapped tail追加後Engine16も成功した。
- 元173全状態へ6+4の元観測とCtrl-C/新しい:の4を追加して187、元35入力173画面へMore bar6/mapped tail1を追加して42入力208画面、元50保存へ4を追加して54とした。元input/期待/field/timeoutはすべて先頭に残す。Engine/Exの全変更crate testは同-more-changed-crates.logで成功したが、この段階のfull workspace/正式corpus/性能は未実行。globalとMoreのundo同期も独立2観測で調査中。
- Nativeの部分再描画、長いEx行の右側残存、未割当Normalキー/Escape probe、pager特殊キーとresize等は残す。undo Ex/checklist/goalは閉じない。

- more-global-contract/session5720は20:42:14Z returncode1、2つのNative予測が的中したがRootは2件とも未一致だった。完了時はNative seq_last31対Root32、u後はNativeが2行を戻すのにRootはnextだけだった。先行Ex testはAPI名の誤りによるcompile失敗を保持し、latest_undo_sequenceへ直した後にruntimeで同じ本文不一致を再現した（同-more-global-runtime-red.log）。一覧へのTyped回答でundo groupを閉じないようにし、通常キーを再queueした後だけ既存Typed同期へ流す。Engine16/Ex7は同-more-global-first-green.logで成功した。
- more-global-fixed/session36395は20:44:12Z returncode0、元2入力の全state/履歴5値/元fileが一致した。seq_last31とuによる元2行の復元も一致した。Engine/Exの変更crate全testも同-more-final-changed-crates.logで成功した。元187へこの2を残して189、ページを待つ間に時計を1000→1100へ進めるd/normal xの2予測を追加して191状態にした。後続の新headerのtime_curは1101になると登録した。
- 正式画面は42入力208画面、実pty保存は元50を先頭へ保持した54。Moreの部分再描画以外の境界は元173の全状態/全入力・既存35の全セル・元50の期待/timeoutを変えない。新しいfull workspace/191状態/208画面/54pty/最新release性能の固定gateを次に行う。

- More版の366 source/driver/script/Cargoを/tmp/rust-vim-undolist-more-frozen-source.jsonへ固定した。変更は9 source/test/scriptとdecision/progressの計11ファイルで、Root I/O/Parser/Coreの履歴実装/Cargoは不変。正式handleはchecks44762/states82477/screen55104/pty28043/performance66017/bench59175。全run中runtime/driverを変更せず、同じhandleで終了を追跡する。

- more-checks/session44762は20:48:10Z returncode0、1076 Rust/ignore0、fmt/clippy/build/生成器/sh-n成功。more-states/session82477は20:49:05Z returncode0で191全状態/履歴5値/元file一致、more-screen/session55104は20:48:59Z returncode0で42入力208全画面/端末復元一致。元173状態/35画面入力を先頭へ残した。時計1000→1100の2予測もNative time_cur1101が的中し、Rootと一致した。元handleのterminal0を確認した。

- more-performance/session66017は20:49:01Z returncode0、100MB/80×24/warm/全10条件×100sampleで起動max13.470812/p99 13.390741ms、open max ASCII407.357872/Unicode240.922644/単一行220.500245ms、input p99最大0.733620/sample最大0.748127msで全目標内。release SHA256=5224c0681e3fa548a6ff52e0192bf548e60256ce185eea589a9e0e6a5f93c3e2。
- 最後のmore-bench/session59175は20:50:27Z returncode0でworkspace/all-features/lockedを完走し、more-pty/session28043も20:50:31Z returncode0、元50を先頭に保持した54保存byte/termiosが一致した。全6正式handleを同じhandleでterminal0まで追跡し、366 sourceは全run中不変だった。
- /tmp/rust-vim-audit-undolist-more.pyはPASSED_UNDOLIST_MORE_CONTINUATION_COMPONENT_GATES_WITH_OPEN_RENDER_AND_RESIZE_BOUNDARIES、1076 Rust/ignore0、11変更ファイル、191全状態/208全画面/54保存/全1,000性能sample、元173状態/35画面入力/50保存の保持と旧失敗/誤予測の保存、旧test名・ignore・allowの不変を監査した。元More6の5不一致とglobal2の2不一致は消さず、修正後の全field一致を別証拠へ分ける。正しいNoBar colon期待に直した4観測も元入力・全fieldを保持した。pure Parser closureは直近1,801秒/13,524,958回のhashと不変であり、今回の実行時状態機械をfuzzしたとは言わない。
- 解消したのはMoreのTyped応答/保留barの再開と取消/colon履歴復元/global1undoである。Nativeの部分再描画、長いEx行の右側残存、resizeと特殊キー、未割当NormalキーやEscape probeの診断は残る。undo Ex/checklist/M3全体/M4/M5/最新clone全CI・リリース条件は未達、人の確認待ち5件、goal active/PARTIALを維持する。

## M3設定ファイルの読取（2026-11-08、未コミット）

- More版の11ファイルは5c7075b7b1247df6fcc84b57bb5e08bcd450b8b2へコミットし、clean worktreeを確認した。監査をCOMMITTED_UNDOLIST_MORE_CONTINUATION_COMPONENT_GATES_WITH_OPEN_RENDER_AND_RESIZE_BOUNDARIESへ更新し、コミット前も保持した。undo表示/resize等の残件は維持し、依存しないM3のinit.vim読込を進める。
- Root mainは現在startup filenameのLoadFileとEvent loopだけで、設定読込はない。実際の/home/signity/.config/rust-vim/init.vimは存在しないことだけをmetadataで確認し、内容は読んでいない。まずRoot config readerを独立実装し、起動順序と非同期Ex待ちを扱うcontrollerへの接続は次段階とする。現時点でstartup動作を変えていない。
- ConfigEntryは行番号付きCommand/Diagnosticのenum。Rootのparse_configはUTF-8（任意BOM）とLF/CRLFを読み、元の字下げ/末尾空白を保持する。不正UTF-8はその行の診断にして後続行を続ける。read_configはNotFoundだけNone、他のI/OエラーをErrにする。if/functionは評価せず全ブロックを読み飛ばし、開始行と終端を診断する。function内はifを評価/計数せず、入れ子functionだけを追う。終端欠落では本文を外へ露出させない。
- 7先行testは同-config-source-api-red.logで未実装API失敗を確認した。実装後7が成功。function引数なし/パターン/名前だけの照会を定義開始と誤認する先行8番目もruntime失敗させ、引数と括弧で区別して8が成功した。固定Native userfunc.c:4051/4062/4145でも照会を区別する。省略fu/endf/enは固定ex_cmds.hの優先順で確認した。
- bar付きif/1行if/関数照会パターンの3先行testを追加した。最初は3不一致、Ex parse_nextを使って既知コマンドのRHS/区切りを保ち、未対応制御部の引用・||・関数照会regexのbarを除いた構造境界を読んだ後は2不一致となった。同じ領域の2失敗で編集を止め、Nativeを診断した。
- その2件はbare mapping barをliteralと予測した誤りだった。独立4入力（bare、\|、<Bar>、元のinline-if）はconfig-native-barsで21:08:52Z returncode0、全予測が的中した。bare barはEx区切りでmaparg(Q)=x、\|/<Bar>はliteralでx|if 0、元inline入力は外側endif不足のE171となった。原source/driver/全観測は/tmp/rust-vim-config-native-bars.jsonへ保存し、元test全文と期待を/tmp/rust-vim-config-source-original-bar-expectations.rsへ保存した。
- 元のbare入力自体は維持し、Nativeに従って後続条件としてのCommand prefix/終端欠落の期待を訂正した。加えてescaped/<Bar>入力を別に残し、全11 testが同-config-source-bars-native-corrected-green.logで成功した。旧失敗/入力/期待は消さず、診断assertも追加した。
- 新readerはまだmainへ接続していない。起動時の実Ex実行、行番号付き実行エラーを集約して続行するcontroller、非同期I/O/normal/globalの完了待ち、起動ファイルとの順序、実ptyを今後実装する。設定ファイル3チェックは未完了のままで、M3全体/M4/M5/最新clone全CIも未達。

- config-reader-checks/session51296は21:12:48Z returncode0、1087 Rust/ignore0、fmt/clippy/workspace all-features test/build/生成器/sh-n成功。reader/lib/testsの最終更新はrun開始21:12:12Zより前で、その後は文書だけを更新した。初回のSource hash snapshotは作っていないため、開始時hash照合をしたとは言わず、実行記録とmtime/現在hashを監査する。
- 新規readerはRoot mainや他のruntimeからまだ呼ばれない。アプリのstartup動作/実行時性能の証拠は親5c7075bの191状態/208画面/54保存/性能へ分け、reader版で同じ端末コーパスを再実行したとは言わない。Parser本体とpure Parser fuzz closureは不変だが、新config readerをfuzzした証拠でもない。設定ファイルの読込・エラー後続・ブロック読み飛ばし3チェックは実行接続を含むため未完了のまま維持する。

- /tmp/rust-vim-audit-config-reader.pyはPASSED_CONFIG_READER_COMPONENT_GATES_BEFORE_STARTUP_INTEGRATION、1087 Rust/ignore0と6変更ファイルを監査した。readerの全11 test名と元byte入力を維持し、誤ったbare-bar期待の全文/旧失敗と独立Native4観測を保存した。main/Engine/Ex Parser/Core/Cargoと旧sourceはRoot libのmodule公開1行以外不変で、まだstartupから呼ばれないことを確認した。run開始時hashは採っておらず、codeのmtimeが開始前であること・編集履歴・現在hashを照合した。監査JSONは/tmp/rust-vim-config-reader-audit.json。
- readerのcomponent gateだけを成功とし、startup_integration_complete=false/whole_ci_succeeded=false/goal_complete=falseを維持する。次はRoot起動controllerでEx行を順に実行し、非同期処理の完了を待ち、行番号付き診断を残して続行する。実際の起動ファイル読込との順序と実ptyを検証してから、設定の該当3チェックを判断する。人の確認待ちは既存5件のまま。


## 設定の起動実行と完了待ち（2026-11-08、実装中）

- coding-implementの手順を適用し、設定読込をRootへ接続する。対象はEx行の直列実行・非同期/normal/global/対話完了待ち・行番号付き診断・設定後の起動ファイルと実pty。VimL評価や未完了のundo描画境界を同時に変更しない。ユーザーの自走/質問なし/外部送信禁止を優先し、他エンジンへの送信やagent委譲は行わない。
- 先行6testはconfig-startup-api-red.logで未実装API失敗。初回4成功/2失敗は同-first.logへ保持した。literal editはExpandFilenameでなくLoadFileであり、独立Nativeのliteral入力/後続ic/本文abcも同-config-literal-native.jsonで確認した。元test全文を同-original-tests.rsへ保持し、同じ入力をLoadFile要求/対応するFileLoaded成功失敗通知へ訂正した。Ctrl-C後は予約フラグだけでpendingとしないよう修正して6成功。
- 追加5の初回9成功/2失敗を同-extended.logと同-extended-original-tests.rsへ保持した。既存load実装では末尾改行をFileOptions.endoflineへ分け、成功読込はmessageなし。独立Native同-config-ordered-native.jsonもnormal x→map Q x→Qでcdef/eol1だった。入力や末尾改行の検証を削らず、本文とendoflineへ分けて訂正し11成功。
- 設定起動の最初の実pty9はconfig-startup-pty-first/session25383、21:32:16Z returncode0。独立Native3の最後のasync-orderが初期予測を外した。Rootは引数を開いたがNativeは設定editのファイルを保持した。原観測は同-config-startup-native.json、元pty source/全入力期待/原画面は同-config-startup-pty-before-native-order.py/.jsonへ保持する。
- 起動順序の追加2testはAPI名のcompile失敗を保存した後、同-native-order-runtime-red.logでruntime失敗を再現。設定で開いたnamed bufferを保持し、設定で作成した本文も読込で上書きせず起動名だけを割り当てるようにして13成功。Native追加5条件は同-config-startup-argument-native.json。2回目pty/session11656は21:34:23Z returncode1、text-createdのwqがRootだけ外部変更拒否で待機した。Nativeのwq/wq!両方がZ改行を保存する独立結果を同-config-created-write-native.jsonへ保存し、metadataをRootで取得して既存保存へ渡すよう修正した。
- 3回目pty/session50015は21:35:14Z returncode0、11保存/全端末復元が成功。設定なし/明示設定/無効化/エラー後続/skip/不正UTF8/35行診断ページ/非同期edit-normal-write/設定作成本文/不存在/読込エラーを含む。async-orderの期待訂正は独立Nativeに基づき、元入力を保持したままinput不変/auxiliaryがcdef改行を検証する。
- Nativeの設定編集→undoで空本文を保持する予測は同-config-startup-undo-native.jsonで的中。追加14番目は同-startup-undo-red.logでruntime失敗し、state_versionでなくversionを使って初期バッファの利用を追い、最終変更crate全testは同-startup-final-changed-crates.logで成功した。
- 371 source/driver/script/Cargoを/tmp/rust-vim-config-startup-frozen-source.jsonへ固定。正式handleはchecks43293/states30492/screen88252/history-pty42019/config-pty9399/performance92928/bench92517。statesの環境変数指定を誤り、出力はscript既定/tmp/rust-vim-undolist-state-differential.jsonになる。元runを中断/再開せず完走後に版名付きへcopyする。他の正式出力は版名付き。固定gate中にruntime/driver/scriptを変更しない。

- config-startup-checks/session43293は21:36:41Z returncode0、1102 Rust/ignore0、fmt/clippy/workspace全feature test/build/生成器/sh-n成功。states/session30492は21:37:48Z returncode0で191全状態/履歴5値/元file一致、screen/session88252は21:37:35Z returncode0で42入力208全画面/全端末復元一致。states既定出力を完走後に/tmp/rust-vim-config-startup-undolist-states.jsonへcopyした。入力/期待/field/timeout/閾値を元の正式corpusから変更していない。
- config-pty/session9399は21:36:19Z returncode0、設定11保存/端末復元成功。history-pty/session42019は21:39:08Z returncode0、元54保存/期待/全termios一致。Native起動3観測の実保存byteも新ptyの対応する3ケースへ一致した。Native async-orderの元誤予測は元JSONに残し、期待を上書きして成功へ置換しない。
- performance/session92928は21:37:52Z returncode0、100MB/80×24/warm/10条件×100sampleで設定なし起動max3.263640/p99 3.184974ms、open max ASCII458.040773/Unicode227.333176/単一行220.882411ms、input p99最大0.701767/sample最大0.785083msで全目標内。release SHA256=d9da3ac8c6d56a0fe779da11de9108f376ca7a9402f5afad90ba9b22efe91209。
- 最後のbench/session92517は21:39:25Z returncode0、workspace/all-features/lockedを完走した。全7正式handleを同じhandleでterminal0まで追跡した。全371固定sourceはrun開始から完走後までhash不変。設定読込の3チェックだけを完了し、M3全体/M4/M5/最新clone全CIとundo描画/resize等の残件は閉じない。pure Ex Parserの既存1,801秒/13,524,958回closureは不変だが、新config reader/controllerのfuzzとは扱わない。人の確認待ちは既存5件、goal active/PARTIAL。
- /tmp/rust-vim-audit-config-startup.pyはPASSED_CONFIG_STARTUP_COMPONENT_GATES、1102 Rust/ignore0・13変更ファイル・371固定source・191全状態/208全画面/既存54保存/新11保存・1,000性能sampleと全7終了を監査した。旧test名/ignore/allow、Cargo、既知差異、人の確認待ちの不変、Native独立観測と旧誤予測/失敗の保持、CIへの新pty登録も確認した。監査JSONは/tmp/rust-vim-config-startup-audit.json。全CIを実行した証拠や最新cloneリリース完了と混同しない。


## ambiwidthの全経路接続（2026-11-08、実装中）

- 前回の設定読込は1003cc2eea8ddbcb3672def90b5155834c6a76faへ13ファイルをコミットし、clean worktreeを確認した。前goal turnは設定3チェックの完了と検証・commitを含む「進捗あり」。監査はCOMMITTED_CONFIG_STARTUP_COMPONENT_GATES。M3全体/M4/M5のgoalを維持する。
- coding-exploreでOptionDef/Ex set/文字セル/Normal・Visual/Renderer・Index/echo/pagerを読んだ。Scope enumはあるが定義はGlobalだけで、nu/swのローカル値はM4との接続が必要。M3の独立したambiwidthを先行し、通常幅・セル幅・表示キャッシュ・非同期scrollの全経路へ同じEditor設定を渡す方針を決定した。
- 先行Ex3/View3 testは同-ambiwidth-option-red.log/同-view-red.logで未対応optionのruntime失敗を確認した。Ambiwidth/TextMetricsとGlobal ambiwidth/ambwを追加しsingle/doubleだけを許す。TextCellsの旧APIと既存singleの動作は維持する。移動とVisual幅/繰返し、矩形貼付、printのタブ、View本文/Index、echo/pager、確認scroll Effectへ接続した。初回compileの機械的な引数置換ミスは同-engine-first.logと同-all-first.logに保存し、原testを変更せず互換入口を残して修正。all-targets/all-features checkが同-all-second.logで成功し、先行6も成功。
- Nativeの12文字×single/doubleの幅24予測は同-ambiwidth-native-widths.jsonで全的中。最初の128全状態はambiwidth-states-first/session66293、21:46:17Z returncode1で20不一致（12実幅/8矩形setup）。元入力/全field/保存byteを同-states-original.json、scriptを同-states-original-script.pyへ保持した。Greek/éの幅1はunicode-widthのLetter除外仕様と判明し、Ωの追加単体も同-repertoire-red.logでruntime失敗。固定mbyte.cから179区間を生成してdouble判定を補正し、Ex4が成功した。
- 矩形8件はNative registerがV、Rootがvと観測され、どちらも矩形を準備できていなかった。Nativeの文字列表記を\<C-v>3に訂正し、Root ex-driverへ既存clipboard-driverと同じBlockwise初期化を追加した。元入力のinitial/width/keysと全fieldは維持する。従来のCharwise fallbackも維持する。訂正後の128はstates-second/session62364、21:48:21Z returncode0、本文/cursor/全43register/71mark/元fileが全一致。
- 初回12本文画面はscreen-first/session35512、21:49:19Z returncode1、4不一致を全セルと元ANSIで保持した（同-screen-original.json/同-original-script.py）。3件はscreenpos()が長い折返し行で[-1,-1]を返す観測の問題で、全本文セルは一致した。独立Native probeはscreenpos=0,0に対してwinline23/wincol1と本文末尾Zを示した（同-native-cursor-probe.json）。元の採取方法も保持し、cursorをwinline/wincolへ訂正する。
- 残る1画面はdouble→singleでRootが古いskip53を使い、cursorが先頭へ移る実装不具合だった。追加View先行testを同-narrow-viewport-red.logでruntime失敗させ、幅変更時だけtop_screen_rowを取り消して再計算し、View4が同-narrow-viewport-green.logで成功した。既存viewport testは変更していない。訂正後12本文画面はscreen-second/session75982、21:50:38Z returncode0、12×23×80全セル/全cursor/全Native端末復元一致。
- 実RootのUnicode挿入→別行→上下移動→削除→wqはpty-first/session64667、21:51:03Z returncode0。singleは023456789、doubleは013456789という事前予測どおり保存され、Native/Rootの全byteとtermiosが一致した。確認scroll EffectにDoubleが含まれる追加Ex5番目も含め、新9testと変更4crate全testは同-ambiwidth-final-changed-crates.logで成功。
- 379 source/driver/script/Cargoを/tmp/rust-vim-ambiwidth-frozen-source.jsonへ固定した。正式handleはchecks21019/states38359/screens89150/pty20563/performance98022/bench49382。statesは新128→元191、screensは新12→元208、ptyは新2→元設定11→元履歴54→元確認145の順に実行する。run中にruntime/driver/scriptを変更しない。ambiwidthチェックは全正式gateの完走後に判断する。既存のundo部分描画/長いEx右側残存/resize/特殊キー、nu/swの定義と値、M3全体/M4/M5/最新clone条件は閉じない。

- 正式checks/session21019は21:52:41Z returncode0で1111 Rust/ignore0、fmt/clippy/workspace all-features test/build/生成器/sh-n、179区間表の再生成check成功。states/session38359は21:54:06Z returncode0で新128と元191の全状態/元file一致。screens/session89150は21:53:31Z returncode0で新12×23×80全本文セル/全cursorと元42入力208全画面/端末復元一致。元corpusの入力/期待/field/timeoutは保持した。
- performance/session98022は21:53:32Z returncode0、100MB/80×24/warm/10条件×100sampleで起動max4.107717/p99 3.645295ms、open max ASCII381.511397/Unicode248.496721/単一行226.000510ms、input p99最大1.013989/sample最大1.026403msで全目標内。release SHA256=b09df1d64fe98dde97c98d183e0e14e25cb5b0004c583fe7af5c095de61f3581。bench/session49382も21:54:58Z returncode0、workspace/all-features/lockedを完走した。

- 最後のpty/session20563は21:56:26Z returncode0、新2実pty・既存設定11・履歴54・確認145の合計212保存と全Native/Root端末復元を完走した。確認出力をtarget/substitute-confirm-pty.jsonから/tmp/rust-vim-ambiwidth-confirm-pty.jsonへcopyし、次版で上書きしない。全6正式handleを同じhandleでterminal0まで追跡し、379固定sourceは完走後もhash不変。
- 補足の矩形補完8観測はblock-padding/session99815、21:56:31Z returncode0。正式128を変更せず、register本文をΩ/éにした別入力でdoubleの補完幅も全state/元fileをNativeへ一致させた（同-ambiwidth-block-padding-states.json）。この別probeを正式128入力の再定義や縮小に使わない。元20不一致と旧画面4不一致/原入力/採取方法は保持する。
- ambiwidthの1チェックだけを完了し、OptionDefのBuffer/Windowスコープとnu/sw、undo部分描画/resize/特殊キー、M3全体/M4/M5/最新clone全CI・リリース条件を残す。新しいruntimeと生成した幅表を30分fuzzした証拠はなく、従来のpure Regex/Ex Parser closureと分ける。人の確認待ちは既存5件、goal active/PARTIAL。
- /tmp/rust-vim-audit-ambiwidth.pyはPASSED_AMBIWIDTH_COMPONENT_GATES、1111 Rust/ignore0、29変更ファイル、379固定source、新128状態/追加8矩形補完/12×23×80全本文セル、元191状態/208全画面、212保存と全6正式run終了、全1,000性能sampleを監査した。元のtest名/ignore/allow・Cargo・既知差異・人の確認待ちの不変、旧失敗/全入力の保持、Nativeの正しい幅/画面観測と生成表を確認した。監査JSONは/tmp/rust-vim-ambiwidth-audit.json。whole_ci_succeeded=false/goal_complete=falseを維持する。


## M3のOptionDefスコープとnu/sw（2026-11-08、実装中）

- 前goal turnはambiwidthの実装・検証・commitを含む「進捗あり」。29ファイルをbe97e677cf347eee41d5121a996d9c9d9f00212eへコミットし、clean worktreeとCOMMITTED_AMBIWIDTH_COMPONENT_GATESを確認した。coding-explore/implementで次のM3表とset構文へ進む。M4全体は開始/完了にせず、M3で必要な代表2オプションを実行する。
- 固定Native8観測の/tmp/rust-vim-scoped-options-native.jsonで、sw Buffer/nu Window-localの復元、Global新規用既定値、負swの8への復元/0受理/大値を確認した。先行Engine3は同-scoped-options-api-red.logで未実装API失敗、Ex3は同-ex-red.logで未定義optionのruntime失敗。View2の初回構文typoも保持し、訂正後に同-number-view-runtime-red.logで未定義optionのruntime失敗を確認した。
- OptionDefへnumber Window/shiftwidth BufferとBelowMinimum Clamp/Defaultを追加した。Exパーサは変更せず共通のBool/Int処理を使う。Global値/新規用既定値と、BufferIdの値、Window内のBufferIdごとの値を分ける。Local/Global/Both APIを用意し、通常setはBoth。Windowの値の独立とBufferの共有、file markの復元も追加testで検証する。
- 同-scoped-options-first.log/second.logは同じglobal-onlyテストで失敗したため、編集を止めてNativeを追加観測した。同-option-initial-native.jsonで、手動edit BはLocal3、init後の起動BはLocal8と確認した。元test全文を同-scoped-options-original-engine-tests.rsへ残し、helperを手動editへ合わせ、元open_file呼出しは起動専用testとして保持した。手動editのruntime失敗も同-edit-runtime-red.logへ保持し、未使用initialの再利用だけLocal値を初期化して4成功。mark移動/Window共有testも成功。
- numberの先行View2は番号欄/本文cursor/継続行の空白を通過した。最初のNative14画面はnumber-screen-first/session61818、22:04:42Z returncode1、13一致/1不一致。旧全14入力/全セル/ANSIを同-number-screen-original.json、scriptを同-original-script.pyへ保持した。隠れたtoplineの番号がNative --1、Root空白だった。View先行3番目を同-number-partial-top-red.logで失敗させ、drawline.c:1156に従って修正した。number-screen-second/session7711は22:06:03Z returncode0で全14×23×80セル/全cursor/Native termios一致。
- mapping_reference/native_stateとRoot ex-driverへoptional observed_optionsを追加し、既存call/出力fieldを保持したままLocal/Global値を採取する。最初のPython f-string誤りはscoped-options-states-firstの原logへ保持し、修正後29全状態はstates-second/session21607、22:07:05Z returncode0。元29を先頭に保持して折返し後の移動8を追加し、37はstates-expanded/session24064で22:08:21Z returncode0。number実pty/session72027も22:08:21Z returncode0、4つのNative事前予測（通常2/境界2）が的中し、保存byte/termios一致。
- Nativeの名前作成/初回読込の追加probe（同-buffer-options-timing-native.json）により、read B→sw変更→edit BはLocal8になる。追加先行1全状態はbuffer-options-timing-red/session80632、22:08:54Z returncode1でNative8/Root4を再現した。初回読込でGlobal既定値を使うよう修正したが、38全状態の初回はstates38-first/session24745で22:09:46Z returncode1、Local値は一致し、quote markだけNative[1,1]/Root[0,0]だった。
- coding-debugを適用し、be97e67を/tmpへarchiveして隔離targetへ旧driverをbuildした（session92975 terminal0、10.78秒）。旧driverでもread→editのquote markが[0,0]になることを同-unloaded-buffer-baseline.jsonへ記録し、既存不具合と確認した。追加Engine単体は同-unloaded-buffer-mark-red.logでNone対Pos::defaultのruntime失敗。reload判定へ読込済み状態を加える1行の修正で成功し、38全状態はstates38-second/session42451、22:11:45Z returncode0で全一致した。
- 補足4観測では設定直後の希望桁に4不一致が出た（number-desired-column/session38465、22:14:30Z returncode1、同-number-desired-column-states.json）。Native option.c/optionstr.cのP_RALLとMAXCOL例外を読み、数値の希望桁だけ再計算するEx先行testを同-option-desired-column-red.logで失敗させた。有効なnu/ambiwidth設定時に数値だけを破棄して行末指定を保持し、元38へ4を追加した42はstates42-first/session1256で22:16:29Z returncode0。変更4crate全testも同-scoped-options-final2-changed-crates.logで成功した。
- 同じnuの再設定を長い行で行う追加2画面probeも成功した。Nativeの中間redrawがない版と、各設定後にredrawを入れた版を別に保持し、後者でも全セル/cursorが一致した（同-number-repeat-screen.json/同-number-repeat-phased-screen.json）。正式14を置換/縮小せず、補足証拠へ分ける。
- 385 source/driver/script/Cargoを/tmp/rust-vim-scoped-options-frozen-source.jsonへ固定し、正式handleはchecks13165/states10891/screens19022/pty26635/files25428/performance13730/bench47855。設定42→元幅128→元undolist191、番号14→元幅12→元undolist208画面、番号4→元幅2→元設定11→元履歴54→元確認145保存、既存read/edit/file-marks/数字指定ファイル名を実行する。完走までruntime/driver/scriptを変更しない。OptionDef/setの2チェックは全gate完走後に判断し、M3全体/M4/M5/最新clone条件と元残件は閉じない。

- checks/session13165は22:17:41Z returncode0で1126 Rust/ignore0、fmt/clippy/workspace all-features test/build/生成器/sh-n成功。screens/session19022は22:18:32Z returncode0、番号14と元幅12の全23×80本文セル/全cursor、元42入力208全画面、全Native端末復元が一致した。旧testの名前/期待/field/閾値は変更しない。
- performance/session13730は22:18:31Z returncode0、100MB/80×24/warm/10条件×100sampleで起動max5.388366/p99 2.760210ms、open max ASCII393.232671/Unicode238.722106/単一行226.603174ms、input p99最大0.688202/sample最大0.776717msで全目標内。release SHA256=1fd434ed62e9545b9c070086644519e29dce3aae4e909a2f2cefafef0604d06d。

- states/session10891は22:19:27Z returncode0、設定42+元幅128+元undolist191の全state/元fileが一致した。42件は元29/37/38を順に残し、後から判明した初回継承と希望桁のケースを追加したもの。files/session25428は22:19:40Z returncode0、元read87/edit36/file-mark212/数字指定ファイル名24の全stateと各scriptの元保存byte比較が成功した。
- bench/session47855は22:19:58Z returncode0でworkspace/all-features/lockedを完走した。Nativeの隔離基準ビルドの既存quote mark不一致と、修正後の全38/42状態の成功は別の証拠へ保持し、元の不一致を成功へ振り替えない。

- 最後のpty/session26635は22:21:42Z returncode0、番号4/元幅2/元設定11/元履歴54/元確認145の計216保存と全Native/Root端末復元を完走した。確認出力も/tmp/rust-vim-scoped-options-confirm-pty.jsonへ保持する。全7正式handleを同じhandleでterminal0まで追跡し、385 sourceは完走後もhash不変だった。
- /tmp/rust-vim-audit-scoped-options.pyはPASSED_SCOPED_OPTIONS_COMPONENT_GATES、1126 Rust/ignore0、22変更ファイル（チェックリスト更新を含む）、385固定source、新42/元128/元191状態、新14/元12の全本文セル/元208全画面、216保存、read87/edit36/file-mark212/数字ファイル名24、全1,000性能sampleと全7終了を監査した。元test名/ignore/allow・Exパーサとset処理・Cargo・既知差異・人の確認待ちの不変、旧失敗/入力と独立Native予測の保持を確認した。監査JSONは/tmp/rust-vim-scoped-options-audit.json。
- OptionDef表/基本setの2項目だけを完了する。M4のWindow全体/その他のローカルオプションとジャンプリスト、M3のshell/substitute/map/file/undo表示残件、M5、最新clone全CI・リリース条件を残す。新しい実行時の所有/継承処理を30分fuzzした証拠はなく、既存pure Parserのfuzz closureと分ける。人の確認待ちは既存5件、whole_ci_succeeded=false/goal_complete=false、goal active/PARTIAL。


## 外部シェルの引数と端末スコープ（2026-11-08、基盤段階）

- 前goal turnはOptionDef/nu/swの2チェック完了と検証・commitを含む「進捗あり」。22ファイルをf52c46b9c930b03cff6d29316176aac3f14a74d1へコミットし、clean worktreeとCOMMITTED_SCOPED_OPTIONS_COMPONENT_GATESを確認した。coding-explore/plan/implementで外部:!の経路を読んだ。Engine/mainの同期I/O禁止を守り、外界の実行と端末はRoot/rv-tuiへ置く。
- 既存run_expansion_processはstdin null/10秒期限の展開専用であり、対話シェルには使わない。最初の単位は同じshell設定からのargv構築と端末の受渡しで、Engine RunShell/ShellDone、入力readerとの調停、割込・出力待ち・履歴/filename/filterは後続。設計の:!全体を縮小せず、チェックを未完了に保つ。
- Root先行6testは同-shell-command-api-red.logで未実装API失敗。prepare_shell_commandを追加し、shellquote→shellxquote/shellxescapeの順で囲む。既存shell_option_wordsとflag分割を共通化し、legacy filename callerのstdin nullは維持する。新APIはstdioを決めずCommandを返す。raw command/option bytes、空shell、stdin/出力/終了7も検証して同-shell-command-first.logで6成功。
- 新driverの初回buildはIoError→Error変換がなく失敗し、先行Native scriptもdriver不在でshell-command-argv-first returncode1。原build/logを保持し、Root driverだけでio::Errorへ変換した。2回目Nativeの元16入力のcase14（観測済15件）でraw escape byteの不一致が出た。原JSON/scriptを同-shell-command-argv-first-runtime.json/同-first-runtime-script.pyへ保持した。
- Native misc2.cのshq→sxq経路とstrings.c:vim_strchrを診断した。不正UTF-8のescape byteは一致しないが、正規UTF-8のÿならcommandの0xffへ一致する。旧unitの正しい期待と入力は変更せず、新7番目を同-shell-command-invalid-escape-red.logでruntime失敗させた。escape表のraw byteだけを除き、7成功。元16入力へÿ対raw ffを加えた17件はargv-third/session36058、22:30:02Z returncode0、全argv/cwdが一致した。
- rv-tuiのwith_cooked_modeを呼ぶ先行exampleは同-cooked-terminal-api-red.logで未実装API失敗。起動前属性に戻してcallbackし、保存属性→raw/alternate screenへ戻すguardを追加した。成功/起動失敗/処理エラー/panicの初回4実ptyはcooked-terminal-first/session31088、22:32:36Z returncode0。子のstty -echoも戻し、全起動前termiosが一致した。
- 非標準ONLCR/VERASEの4とstdin非TTYの1を元4へ追加し9経路にした。callbackへ実際に入ったことも検査する。expanded-firstは22:34:34Z returncode1、最初8は成功し、stdin=/dev/nullではcallback前に失敗。旧log/8観測を保持する。/dev/ttyで属性を保存/復元するよう修正し、expanded-secondは22:35:08Z returncode0、9成功。Rustix既存1.1.6のtermios機能をrv-tuiへ直接依存として追加し、lockはrv-tuiの依存edgeだけを変更した。
- cooked driverの実子をprepare_shell_commandから起動するよう接続して、既定stdioのTTY継承も検証した。integrated-first/session63517は22:36:08Z returncode0で9経路成功。Root/rv-tuiの変更crate全testも同-shell-foundation-changed-crates.logで成功した。
- 390 source/driver/script/Cargoを/tmp/rust-vim-shell-foundation-frozen-source.jsonへ固定。checks79423/native11468/pty42964を起動し、全てterminal0で完走した。checksは22:37:31Z returncode0で1133 Rust/ignore0とfmt/clippy/build/生成器/sh-n成功。初回の既存driverは明示的なall-examples buildが先行していないため、旧バイナリ混在の可能性がある証拠を最終回帰へ流用しない。
- all-examples-buildは22:38:36Z returncode0で全example/binを明示buildし、6バイナリのhashを同-shell-foundation-frozen-binaries.jsonへ固定した。その後の最終Native/ptyはnative-final/session47750とpty-final/session56539。最終runの完走までsourceを変更しない。Main/Engine/Ex Parserの起動や実行経路は未変更で、:!実行を実装済みとはしない。

- native-final/session47750は22:40:08Z returncode0、外部17全argv/cwd、既存42 argv/quote/全state/file-bag・70 shell値/照会/エラー・12 glob path-listが一致した。pty-final/session56539は22:39:13Z returncode0、9 cooked経路と既存smoke/filename展開取消/option展開取消の保存・端末復元が成功した。全最終runを同じhandleでterminal0まで追跡し、390 sourceと明示build後の6バイナリは完走後もhash不変。
- /tmp/rust-vim-audit-shell-foundation.pyはPASSED_SHELL_FOUNDATION_COMPONENT_GATES_BEFORE_MAIN_INTEGRATION、1133 Rust/ignore0、14変更ファイル、390 source/6バイナリ、17 Native argv/cwd・42/70/12旧回帰・9端末と起動/取消を監査した。旧unit名/入力/期待・ignore/allow・Main/Engine/Ex Parser/checklist/人の確認待ち/既知差異の不変を確認した。Cargo.lockは既存rustix版のrv-tui依存edge追加だけである。監査JSONは/tmp/rust-vim-shell-foundation-audit.json。
- 今回はstartup/mainへ実行接続しておらず、新しい性能計測/bench/Parser fuzzを実行した証拠とはしない。親f52c46bのアプリ性能（起動max5.388366ms、100MB max393.232671ms、入力p99最大0.688202ms）と分ける。:!チェック、M3全体/M4/M5/最新clone全CI・リリース条件を閉じない。次はEngineのRunShell/ShellDone、メイン入力readerとの排他・シグナル/終了待ち、出力後の応答と再描画へ接続し、履歴/filename/filterも含む実行要件を進める。人の確認待ちは既存5件、whole_ci_succeeded=false/goal_complete=false、goal active/PARTIAL。


## 通常の:!をEngine/mainへ接続（2026-11-08、実装中）

- 前goal turnはshell引数と端末スコープの基盤検証・commitを含む進捗あり。14ファイルを6cd0587fddfa977decadf505c751b58bc897c41aへコミットし、clean worktreeを確認した。coding-implementでEngine/mainの通常実行へ進む。全体のgoalと:!チェックを未完了のまま維持する。
- 先行Ex6は同-shell-engine-api-red.logで未実装API失敗。初回実装の5成功/normal-tail1失敗を同-shell-engine-first.logへ保持し、command_is_pendingが生成中のnormal自身まで拒否する原因を診断した。未完了I/Oだけのguardへ変更し6成功、escaped bangの実assertと既存の範囲拒否を加えて7成功。同-shell-range-red.logは追加境界が直ちに通った確認であり、失敗した証拠へ読み替えない。
- RunShell/ShellDoneと所有設定、要求ID、通常/normal入力の待機をEngineへ追加し、外界はRootへ置いた。背景readerのpoll/readをTerminalInputGateで止め、実TTYの子を起動する。親はSIGINT/SIGQUITを一時無視、子はdefaultへ戻し、終了後の物理応答を待って端末/シグナルを復元する。Enter/Esc/Space以外は完了通知後の編集へ返し、全画面を描き直す。
- Main接続前のcargo check失敗は同-shell-runtime-first-check.log、接続後は同-second-check.log成功。先行ptyはANSI付き本文の連続文字列を探すfixtureの誤りでシェル起動前にtimeoutとなった。原script/JSON/logを同-shell-pty-original-script.py/同-original-observations.json/同-main-pty-red.logへ保持し、ANSIを取り除いた表示文字で待つよう訂正した。初回正常5経路は同-main-pty-first.logで成功し、子3stdioのTTY/行入力/exit7/起動失敗/Ctrl-C、保存byte/端末属性復元がNativeと一致した。
- Nativeの同一writeにcommand+payloadを送る追加probeは同-shell-typeahead-pty.logでNativeが入力待ちtimeout。両側を最後まで採取した同-shell-typeahead-both.json/logでもNative/Root双方timeoutだった。原入力とtraceを保持し、片側固有の不具合とも解消済みとも扱わない。追加モードRV_SHELL_PTY_CASES=typeaheadで再現できる。元5正常ケースを縮小せず、ackのxを通常編集へ返す6番目を加えた。
- headless ex-driverにも同じargv実行を接続した。Native全本文/cursor/全register/全markと外部fileを比較する10件はstates-first/session21167 returncode0。実端末だけの物理ackはNativeへ配送し、driverは実行完了通知として扱う。失敗を成功statusへ置換しない。変更4crate全testは同-shell-main-changed-crates.log成功。初回clippyのcollapsible_ifは同-main-clippy-first.logへ保持し、let-chainへ直した。
- 全workspace/all-features/all-targetsを明示buildした後、395 sourceと6バイナリを同-shell-main-frozen-source.json/同-frozen-binaries.jsonへ固定。正式handleはchecks55570/native63187/pty76654/performance12105/bench97215。run中はruntime/driver/scriptを変更せず、元handleの完走を確認する。:!全体・他M3/M4/M5・最新clone条件と人の確認待ち5件は維持する。

- 正式checks/session55570は23:01:13Z returncode0で1140 Rust/ignore0、fmt/clippy/workspace all-features test/buildと生成器/sh-n成功。native/session63187は23:02:09Z returncode0、追加10全状態/外部file、元17 argv/cwd・42 shellflags・70設定・12globと42 Local/Global全状態が一致した。新argvの環境変数指定名を誤ったため既定出力へ書かれた結果は、終了後に同-shell-main-final-argv.jsonへcopyして保持した。旧正式argvと旧設定formalの証拠は別名で残っている。
- pty/session76654は23:00:58Z returncode0、追加6 Native/Rootの保存byte/端末復元、元9 cooked、元smoke/展開取消/option取消、設定startup11を完走した。子3stdioがTTYであること、子のinput payload、終了7、起動失敗、Ctrl-C後の編集保存、待機xの通常編集への返却を検証した。表示の全セル一致までの証拠とはしない。
- performance/session12105は23:02:07Z returncode0、100MB/80×24/warm/10条件×100sampleで起動max2.980970/p99 2.652632ms、open max ASCII260.480707/Unicode593.620611/単一行228.322673ms、input p99最大0.653797/sample最大3.465941msで全基準内。Unicode読込の増大した測定値も元sampleとともに保持し、良い値への再試行はしない。release SHA256=4e695a8ddb83475202e0b356a81cc0b71c0ddfc5aa09f13af2e67489a9daf762。benchの元handle97215は引き続き完走を待つ。

- bench/session97215は23:04:01Z returncode0でworkspace/all-features/lockedを完走した。初回gate後、debugのRoot/ex-driverが最初の固定hashから変わっていた。checks内の別target/feature構成のビルドがあるため、その間に不変だったとは記録しない。395 sourceは不変。23:04:16Zのfinal-buildでworkspace/all-features/all-targetsを完走すると最初の6 hashへ戻った。初回manifestも別保存し、以後buildを行わず最終Native/session25784とpty/session51898を実行する。各初回の成功は保持するが、実行物不変の最終証拠は後者で判断する。

- 再固定後のpty-final/session51898は23:04:46Z returncode0で追加6/元9/元起動・取消/設定11を完走した。追加exit7の原ANSIを読むとNativeはshell returned 7、Rootはshell returned exit status: 7であり、表示文字列は未一致。先行unitとptyの7確認は終了値を含むことの確認に留まり、Nativeの全文と一致する証拠にしない。この差も待機画面/失敗表示の残件へ明示し、次の先行テストで固定して修正する。

- 最後のnative-final/session25784は23:05:57Z returncode0で追加10全状態/外部file、元17 argv/cwd・42 shellflags・70設定・12globと42設定全状態が再度一致した。最終build後の395 sourceと6バイナリは全run完走後もhash不変。初回5、最終buildと最終2の全handleを同じhandleでterminal0まで追跡した。
- /tmp/rust-vim-audit-shell-main.pyはPASSED_BASIC_SHELL_MAIN_COMPONENT_GATES_WITH_OPEN_BOUNDARIES、1140 Rust/ignore0、18変更ファイル、395 source/6バイナリ、全正式run/1,000性能sample、追加10全状態/6ptyと元argv/設定/端末・保存回帰を監査した。旧test名・cfg(test)本文・ignore/allow・Cargo.lock・チェックリスト・人の確認待ち・既知差異の不変を確認した。監査JSONは同-shell-main-audit.json。
- 通常実行の接続だけをcomponent checkpointにする。:!の終了値メッセージ、filename展開/filter、先読み観測と画面/resize/特殊キー、他M3/M4/M5、最新commit clone全CI・リリース条件を残す。新しいruntimeを30分fuzzした証拠はなく、既存pure Parserのclosureと分ける。人の確認待ち5件、whole_ci_succeeded=false/goal_complete=false、goal active/PARTIALを維持する。


## :!の終了値と失敗診断（2026-11-08、実装中）

- 前goal turnは通常の:!接続と検証/commitを含む進捗あり。coding-debugで先行の表示不一致を再現した。Native 8.2.3995 bigの原ANSIは終了7がshell returned 7、Ctrl-CがCommand terminated、起動失敗がCannot execute shell /nonexistent/rust-vim-shell。RootはそれぞれExitStatusの書式とOS errorをそのまま出していた。原証拠は同-shell-main-final-pty.jsonへ保持する。
- 新しい全診断のEx単体は同-shell-diagnostics-engine-red.logでwait status1792の全文不一致、予約終了値122の所有shellは同-reserved-red.logで不一致。既存7単体の本文は保ち、追加だけにした。既存pty6入力の期待を弱めず、exit7全文・interrupt/missingの文言を追加した先行runは同-pty-red.json/logでNative成功/Root exit7失敗を再現した。
- 原因はRoot/EngineがExitStatus::Displayを使ったこと。Engineの純粋なshell_status_messageで0/通常非ゼロ/シグナル/Unixの予約122を分け、Rootも共有した。Native os_unix.c:5433以降に従い、122は実際のexecの成否によらずCannot execute shellを表示する。pending状態に要求時のshellを保持し、完了前に設定が変わっても診断の名前を変えない。Rootのstatus/output起動エラーは同じshell付きIoErrorへ翻訳する。
- 新Ex9は同-engine-green.log成功。初回7実ptyはfirst-pty/session49401 returncode0で、元6と追加exit122のNative/Root保存byte/termiosと3診断を検証した。元exit7の弱い7含有assertも残し、全文のassertを追加した。さらに終了0/1/126/127/255を加えて12実ptyへ広げ、全状態10の後ろへ6終了値とTERMを加えて17状態へ広げる。元入力の順序/期待/timeoutを保持する。
- 395 sourceを同-shell-diagnostics-frozen-source.jsonへ固定し、checks/session26822でfmt/clippy/workspace all-features test/build/生成器を実行中。今回は診断書式と要求時shellの保持だけを変えた。前回の100MB/1,000sampleとbenchは前回候補の証拠であり、今回版の新しい性能計測やfuzzへ読み替えない。全体goalと人の確認待ち5件を維持する。

- checks/session26822は23:10:33Z returncode0、1142 Rust/ignore0とfmt/clippy/workspace all-features test/build/生成器/sh-n成功。23:10:50Z final-buildがworkspace/all-features/all-targetsを完走した後、6バイナリを同-shell-diagnostics-frozen-binaries.jsonへ固定した。以後buildを行わずNative/session86938とpty/session77808を実行する。
- pty/session77808は23:11:24Z returncode0。元6を同順に残した12ケースで、Native/Rootの保存byte/termios復元と終了7/1/126/127/255の全文、成功0の診断なし、122と実起動失敗のshell名、Ctrl-CのCommand terminatedが成功した。元9 cookedとsmoke/2取消/設定startup11も成功した。全画面の比較を成功と見なさない。
- 後続のfilename実装のため、Rootを変更せずNativeだけを4ファイル名×22 commandの88件で観測した。同-shell-filename-native-probe.py/同-shell-filename-native.jsonへ保持する。空白入り名は自動引用されず、:Sで引用できる。挿入名中の!は履歴展開から保護され、\%は%のリテラル、%:notamodは名前へ:notamodを足したliteralになる。%/#/番号と<cfile>/<cword>の展開と、<afile>のE495拒否も採取した。このNative単独の88をRoot一致の件数へ数えない。

- 最後のNative/session86938は23:12:33Z returncode0。元10を同順に残した17全状態/外部file、元17 argv/cwd・42 shellflags・70設定・12globと42 Local/Global全状態が一致した。全4正式handleを同じhandleでterminal0まで追跡し、395 source/6バイナリは完走後もhash不変だった。
- /tmp/rust-vim-audit-shell-diagnostics.pyはPASSED_SHELL_DIAGNOSTICS_COMPONENT_GATES、1142 Rust/ignore0、9変更ファイル、395 source/6バイナリと全正式run、17状態/12pty/既存回帰を監査した。元Ex7テストの全文・旧cfg(test)本文・test名・ignore/allow・入力先頭10/6・Cargo/lock/CI/checklist/人の確認待ち/既知差異の不変を確認し、原失敗logとNative/Root原ANSIを保持した。監査JSONは同-shell-diagnostics-audit.json。
- 終了診断の差だけを解消した。:!全体のチェックは閉じず、次はNative88観測を使ってfilename展開/修飾子と履歴の順序を実装する。filter/先読み/画面/resize/特殊キー、他M3/M4/M5/最新clone全CI・リリース条件は残る。今回版の性能/bench/30分runtime fuzzは実行しておらず、前回版の実測と分ける。人の確認待ち5件、whole_ci_succeeded=false/goal_complete=false、goal active/PARTIAL。


## :!のfilenameとカーソル語（2026-11-08、実装中）

- 前goal turnは終了診断の修正・検証・commitを含む進捗あり。coding-plan/implementで、既存filenameの非同期継続を再利用する形を選んだ。RunShell/履歴のOsString、buffer名のPath参照、Rootのgeneric AsRef<OsStr>と、Exのfilename前処理を追加する。全体のgoalと:!チェックを維持する。
- 先行Ex5の最初のOsString対Stringの型誤りは同-shell-filename-first-red.logと同-first-test.rsへ保持した。期待値をstrへ借用するだけの訂正後、同-runtime-red.logで5件とも%等の未展開のruntime失敗を確認した。元テストは変更しない。最初の実装はLineのDisplayがなく同-first.log/同-runtime-check.logでcompile失敗し、Lineの文字位置とraw byte APIへ直して5件と元9が成功した。
- 外部専用scannerで名前をPathから取り、引用符内の%/#、番号と基本修飾子を処理する。:p等は既存ModifyFilenameへ各PathBufを渡し、応答後に次のoperandを進める。挿入名の!を保護した後に履歴を適用し、OsStringへ保存する。元のlexical_modifiersをbyte本体とUTF-8入口へ分け、既存file callerも同じ規則を使う。
- Native88 argvの初回はfirst-argv JSON/logに67件目まで保持した。符号#%.tar.gzのセットアップで、Rootへ渡すeditの#/%を引用していなかったfixture誤り。原scriptも同-first-argv-script.pyへ保持し、Native fnameescapeに合わせて引用した2回目/session12775は88全argv/エラー有無/本文保持が成功した。Nativeの元4×22入力と順序を保持する。
- <cword>と<cWORD>の修飾子はNativeではliteralという独立20観測を同-shell-cursor-modifiers-native.jsonへ採取した。追加6番目の先行testは同-cursor-modifiers-red.logでruntime失敗。これらのtokenは後置修飾子を消費しないよう修正した。さらにNative36観測で語クラス/句読点/URL/backslash空白を採取し、追加7番目を同-cursor-classes-red.logで失敗させた。Native normal.c:1540とfindfile.c:1988に従い、同じ語クラスの境界、keywordがないときのfallback、URLと末尾の句読点を分けた。追加36のNative/Root argv/エラー有無/本文保持は同-cursor-first.logで成功した。
- 既存pty12を同順に残し、%:t:Sで通常/空白/raw ff/!#%のファイル名を実子へ渡す4件を追加した。pty-first/session37134は16件の保存byte/端末属性復元と子argvがNative/Root/予測に一致した。旧3診断も保持した。追加25全状態はfirst-states/session60886 returncode0で元17を先頭に残して全本文/cursor/register/mark/外部fileが一致した。
- 取消/古いfilename応答から子を起動しない追加8番目も成功。変更3crate全testはfinal-changed-crates/session60586 returncode0。初回clippyの新test helperの不要.into()を除き、元入力/期待を変更しない。:Sのraw実装、語境界とRoot workerの新しいruntimeを30分fuzzした証拠はない。rv-ex/libにはmod宣言を加えたため、古いclosureの全source hashが同じとも記さない。
- 399 sourceを同-shell-filename-frozen-source.jsonへ固定。正式checks/session43177、performance/session85283、bench/session54249を実行中。checks後に全ターゲットbuildとバイナリ固定を行い、Native/pty/fileの正式runを開始する。run中にruntime/driver/scriptを変えない。filename全体/範囲filterと他M3/M4/M5/最新clone条件は未完了、人の確認待ち5件とgoal active/PARTIALを維持する。

- checks/session43177は23:25:53Z returncode0、1150 Rust/ignore0とfmt/clippy/workspace all-features test/build/生成器/sh-n成功。23:26:40Z final-buildの全ターゲットbuild後、7バイナリを同-shell-filename-frozen-binaries.jsonへ固定した。正式Native/session97614、pty/session67813、files/session64758を実行し、以後buildを行っていない。
- pty/session67813は23:27:24Z returncode0、元12+新4の16 Native/Root保存とtermios、元9 cooked、smoke/2取消/設定startup11を完走した。新4では子argvに元のファイル名が入るassertを実行した。原ANSIと保存byteを同-shell-filename-final-pty.jsonへ保持し、全画面一致の証拠へ拡大しない。
- performance/session85283は23:26:46Z returncode0、100MB/80×24/warm/10条件×100sampleで起動max3.538698/p99 3.445593ms、open max ASCII343.136849/Unicode247.706633/単一行226.443767ms、input p99最大0.526464/sample最大0.539950msで全基準内。release SHA256=e239e1dde407711bf8ae2126118e3f3435de0e371baf16b2e088603e8005c150。bench/session54249は23:28:21Z returncode0、workspace/all-features/lockedを完走した。
- Native/session97614は23:28:37Z returncode0。新88 filename argv/エラー有無/本文保持、36カーソルargv/エラー有無/本文保持、元17を先頭に残す25全状態/外部file、元17外部argv・42 shellflags・70設定・12glob・42 Local/Global全状態が一致した。ファイル名の残構文（無名の%:p:h、##/oldfiles、名前中の環境変数、:s/:gs等の追加修飾子とshell族の:S、source context等）まで対応したとは扱わない。

- 最後のfiles/session64758は23:29:39Z returncode0、read87/edit36/file-mark212/番号filename24/filename pattern24を完走した。byteへ移したlexical修飾子の既存callerにも回帰がないことを確認した。全7正式runを同じhandleでterminal0まで追跡し、399 source/7バイナリは完走後もhash不変だった。
- /tmp/rust-vim-audit-shell-filename.pyはPASSED_BASIC_SHELL_FILENAMES_COMPONENT_GATES_WITH_OPEN_SYNTAX、1150 Rust/ignore0、18変更ファイル、399 source/7バイナリと全7 run/1,000性能sampleを監査した。Native88/36 argv、元17を先頭へ保持する25全状態、元12を先頭へ保持する16pty/子filename4assert、旧設定/argv/file回帰を確認した。旧test名/cfg(test)本文/ignore/allow・Cargo/lock・旧CIコマンド・checklist/人の確認待ち/既知差異を保持し、先行失敗と元のfixture/ANSIも残した。監査JSONは同-shell-filename-audit.json。
- filenameの基本前処理だけをcheckpointにする。無名/引数リスト/oldfiles/環境/追加修飾子/shell族/source context、範囲filter、先読みと全画面/resize/特殊キー、他M3/M4/M5、最新clone全CI・リリース条件は未完了。:!のチェックは閉じず、次は名前展開の残構文とfilterへ進む。新しいruntimeやmod追加後の全Parser closureを30分fuzzした証拠はない。人の確認待ち5件、whole_ci_succeeded=false/goal_complete=false、goal active/PARTIALを維持する。


## 範囲filterのRoot tempfile実行（2026-11-08、基盤段階）

- 前goal turnはfilename基本展開と検証・commitを含む進捗あり。coding-plan/implementで次のfilterを調べた。Native ex_cmds.c:1054では入力をtempへ書き、make_filter_cmdの括弧とリダイレクトを付け、call_shell後に非ゼロ終了でも出力を読み、挿入と元範囲の削除を行う。先に実行層を確立し、Core/Engineのmarkとundoは後続にする。目標の範囲は変更せず:!チェックを維持する。
- Root先行6は同-filter-command-api-red.logで未実装API失敗。prepare_filter_command/run_filter_commandとFilterOutputを追加し、cwd/byte/stdin/stdout/stderr/非ゼロの境界を検証した。初回6成功後、出力ファイルを作らないshellの追加先行testを同-filter-missing-output-red.logで失敗させた。出力の先行createを除き、欠損と空出力を区別して追加cleanupを含め8成功（同-filter-command-second.log）。
- Native最初のprobeは、wrapperが出力名の前後に空白を想定したregexの誤りでarchive outputを見つけられず失敗した。原scriptを同-filter-native-probe-first.pyへ保持した。Source append_redirを読み、Nativeのargvはinput>outputと空白なしであると診断し、採取を直して15観測が成功した。元のRoot新テストの空白期待はNativeの仮定だったため同-filter-command-initial-tests.rsへ保持し、実測に従って修正した。既存テストは変更しない。最終8は同-filter-command-third.logで成功。
- Native15でNoEOLの入力にはfixeolの既定でLFが補われ、空bufferは0 byte、CRLFは元のCRLFで渡ると確認した。wrapperが原argvとread前のoutputを保持し、実子がstdin byte/isatty/fstatを採取する。元15を先頭に残してraw ff/NUL/Unicodeを加えた21は同-filter-command-native-second.logで成功。Root/Nativeのargvは双方の所有temp名だけを置換し、それ以外の全byte・入出力・regular3/tty3・終了値・削除を比較した。cleanupは両方のtemp名とRootの親ディレクトリまで確認する。
- 新runnerはEngine/mainへ未接続であり、範囲は従来どおり明示拒否のまま。元のranged_shell_is_not_silently_executed_without_filteringテストも不変である。実装時はこの暫定guardの目的を、Nativeで確認したsnapshot/範囲付きのfilter effectへ強化する必要がある。通常のRunShellの互換性を守るためにfilterを無効のままにする設計へは変更しない。
- 変更Root crate全testは同-filter-command-changed-crate.log成功。403 sourceを同-filter-command-frozen-source.jsonへ固定し、checks/session23857がworkspace/fmt/clippy等を実行。実行APIだけの追加でMain/Engine/Ex/Parserは不変。新しい性能/bench/30分fuzzを実行した証拠とはしない。
- 独立Nativeのbuffer21観測はfilter-buffer-native/session85374、23:40:57Z returncode0。元mark a/b/c/dとregister zを準備し、7filter×適用/undo/redoを全状態/履歴で採取した（同-filter-buffer-native.json）。catの同一本文でもseq1が作られ、出力が縮むと先頭の対応markは保持して削除分だけ無効化し、後続markを移動する。出力0の]はstart-1、全削除の]とpcmarkは無効になる。これはRoot一致の件数に数えず、Engine/Coreの次の先行テストへ使う。

- checks/session23857は23:40:28Z returncode0で1158 Rust/ignore0とfmt/clippy/workspace all-features test/build/生成器/sh-n成功。23:41:15Z final-buildの全ターゲットbuild後、5バイナリを同-filter-command-frozen-binaries.jsonへ固定した。正式Native/session95676とpty/session14633を実行し、以後buildを行わなかった。
- Native/session95676は23:41:44Z returncode0、filter21全argv/input/output/stdio/status/cleanup、元17外部argv/cwdと元25シェル全状態/元fileが一致した。pty/session14633も23:41:44Z returncode0、元16シェル保存/端末復元、9 cooked経路とsmokeが成功した。全4正式runと別Native21 probeを同じhandleでterminal0まで追跡し、403 source/5バイナリは完走後もhash不変だった。
- /tmp/rust-vim-audit-filter-command.pyはPASSED_FILTER_COMMAND_FOUNDATION_COMPONENT_GATES_BEFORE_ENGINE_INTEGRATION、1158 Rust/ignore0、9変更ファイル、403 source/5バイナリと全run、Native新21/元17argv/25状態/16pty/9cookedとNative単独のbuffer21を監査した。旧unit名/cfg(test)本文/ignore/allow・全Core/Engine/Ex/Main/Parser・Cargo/lock・旧CIコマンド・checklist/人の確認待ち/既知差異の不変を確認した。監査JSONは同-filter-command-audit.json。
- 実行基盤だけのcheckpointであり、範囲filterを実装済みとは記さない。次はNative21 bufferの観測からCoreのmark変換/履歴範囲とEngineのsnapshot付き要求/応答を実装し、Rootの符号化/復号と端末/シグナル/失敗時待機へ接続する。shellredir/shelltemp、:r !/:w !、shellのfilename/画面/先読み等、他M3/M4/M5/最新clone全CI・リリース条件を残す。新性能/bench/30分fuzzは未実行。人の確認待ち5件、whole_ci_succeeded=false/goal_complete=false、goal active/PARTIALを維持する。


## 範囲filterのCore/Engine/main接続（2026-11-08、実装中）

- 前goal turnはRootのtempfile実行と検証・commitを含む進捗あり。9ファイルを3e4429de5c01c90c585e142bb072f71754933c61へコミットし、clean worktreeを確認した。coding-implementでfilterの要求/応答、markと単一undoへ進む。Core先行5は同-filter-marks-api-red.log、Engine先行5は同-filter-engine-api-red.log、Root snapshot先行3は同-filter-snapshot-api-red.logで未実装API失敗を確認した。
- MarkPolicy::Filterを追加し、対応する出力行が残るnamed/context markを保持して削除行だけを無効化する。globalの元行印はfiltered元範囲から消す。実際の置換は一つのEditだが、undo用の行範囲はNative同様の範囲後への挿入→元範囲削除という2段階で保持する。empty flagと同一本文でもundo nodeを作ることも先行testで検証した。Core5/Engine5は同-filter-marks-first.log/同-filter-engine-first.logで成功。
- RunFilter/FilterDoneとFilterResultを追加した。snapshot/行範囲/発行時FileOptionsを持ち、pending_shellで入力を待機させ、要求IDとfilter種別、buffer/window/versionを照合してから本文を適用する。ゼロ行と空文字の1行を区別し、非ゼロ終了でも出力を取り込む。I/Oエラーでは本文を保持して生成入力を止める。Coreはcursorを最初の出力行の非空白へ置き、操作/変更markを更新する。Rootはsnapshotの範囲を符号化し、decodeの結果を通知する。
- 元の暫定拒否test ranged_shell_is_not_silently_executed_without_filtering は、Native21で正しいfilter動作を確認したため、同じ名前/1!cat入力でsnapshot・範囲・command付きのRunFilter要求と未完了中の本文保持を厳密に検証するものへ強化した。元の全testは同-filter-original-shell-guard-tests.rsへ保持し、強化後の未接続Exのruntime失敗を同-filter-ex-range-red.logへ保持した。validなfilterを拒否し続けることは最終目標と両立しないためであり、テストを削除/ignoreしたり入力を容易に変えていない。
- RootのRaw byte入力テストの最初の期待FFは、Nativeのfilter出力で再度fileencodingsを試す動作を見落としていた。同-filter-snapshot-first.logの不一致と元test同-filter-snapshot-original-tests.rsを保持した。Nativeの独立forced UTF8+bad=keep/filter/saveは同-filter-decode-keep-native.jsonで出力A C3 BF NUL LFを確認した。新testを、入力FF/NULをteeでbyte確認し、出力はNative通りのÿへ復号する独立2assertへ訂正した。directory変数の挿入漏れによるcompile失敗も同-filter-snapshot-second.logへ保持し、同-third.logで3成功。
- Mainとex-driverに実行を接続した。背景reader/端末/SIGINT・SIGQUITのスコープを共有し、低レベルrunnerの子は既定signalへ戻す。成功filterは物理応答を待たず、非ゼロ/IO失敗では既存Enter待ちの共通関数を使う。全描画を無効化して復帰後に描き直す。通常のRunShellも同じack関数を使うため、旧16ptyを回帰する。
- 最初の新21全状態/5履歴値/元fileはfilter-states-first/session51218、23:55:32Z returncode0で一致した。clippy first/session52424も成功。実pty5の初回/session22381はupper/shrink2成功後、emptyのEscape→160ms後:wqでRootがAlt-:を挿入して失敗した。元script/JSON/logは同-filter-pty-original-script.py/同-original.jsonと元casefold logへ保持する。
- pump診断/session7542ではRootのmainがwait_woken、端末出力を排出するとfutex_wait_queueへ変わった。しかしEscapeの不一致は残り、出力詰まりだけという仮説は外れた。両側のthread待機は同-filter-pty-root/native-pump-waits.txtへ保持する。同じ入力・待ち時間・期待・10秒期限を保ち、sleep中も端末出力を読むようにした2回目/session16694でもempty失敗だった。新runnerが全caseのerror/rawを採取するようにして完走した同-filter-pty-complete.json/session48848はupper/shrink/exit7/interrupt4成功、emptyのNative成功/Root失敗を全量保持した。
- Rootの既定TerminalKeyはttimeoutlen未指定時にtimeoutlen1000msを待ち、その間の後続charをAltにする実装であり、160ms後の:と結合する。設計の既存ttimeout規則とdefault termcodeのNative境界の残件で、今回TerminalInput実装は変更していない。旧pty-keyを独立に実行した同-filter-existing-key-first.log/session31599も期待cursor2に対し実際は3で失敗した。これはAlt-xの既存fixture/期待の別観測で、filterの回帰やEsc未送信と断定しない。両失敗を保持し、UI全体のgateを成功へ振り替えない。
- global9を元21の後へ追加した最初の30観測はfilter-states-global/session14805 returncode1、4不一致だった。Nativeの失敗側はCtrl-R後でもseq_cur0であり、元21の2,3!true redoにも現れた。元30/全fieldとscriptを同-filter-states-global.json/同-filter-original-global-state-script.pyへ保持する。:normal!にprefix全体を入れる同期probeはfilter自体が実行されず、比較には無効と判定して同-filter-redo-native-sync.jsonへ保持した。期待値の根拠へ使わない。
- Nativeがcookedなfilter実行中にも次のu/Ctrl-Rを送る経路を切り分けるため、既存helperに任意のfilter_barriersを追加した。既存呼出しは既定Noneで同じ入力/観測のまま。新filterだけはShellFilterPostの実完了数（通常1/global4）を確認してから依存する後続キーへ進める。キー列・全比較field・元10秒期限は保持し、時間を延長して良い結果を選び直さない。filter-states-barrier/session14420は00:10:00Z returncode0、元21を先頭に残した30全状態/履歴/元fileが一致した。この成功と原4不一致は別の証拠へ保持する。

- 空へ履歴展開されたfilterを実行しない追加testは同-filter-empty-expanded-red.logで先行失敗を確認して修正した。pending中の空filterが履歴を消さない追加testも含めEngine7になり、変更crate全testはsession54925で成功した。任意observerのfilter_count metadataと古い所有countファイルの除去も追加した。
- 408 sourceを同-filter-integrated-frozen-source.jsonへ固定。checks/session8423は00:14:41Z returncode0、1173 Rust/ignore0、fmt/clippy/workspace全feature test/build/生成器/sh-n成功。performance/session5593は00:15:32Z returncode0、100MB/80×24/warm/10条件×100 sampleで起動max6.687018/p99 4.366100ms、open max ASCII343.839343/Unicode251.427754/単一行223.374537ms、入力p99最大0.558155/sample最大0.597769msで全基準内。bench/session96622は00:17:09Z returncode0、workspace/all-features/lockedを完走した。
- 00:18:02Z final-buildは全ターゲットbuildでreturncode0。その後のバイナリmanifest作成でcooked-terminal-driverの名前をcooked-terminalと誤記したassert失敗を修正し、同-filter-integrated-frozen-binaries.jsonへ正しい5バイナリを固定した。再buildはせず同じバイナリで比較している。
- command/session38106は00:18:20Z returncode0、元21のargv/input/output/regular3/tty3/status/cleanup比較成功。pty/session41726は00:18:43Z returncode1。元5のupper/shrink/exit7/interruptは双方保存/termios成功、emptyはNative成功/Root timeout・未保存であり、同-filter-integrated-final-pty.jsonへ全raw/errorを保存した。後続の元16 shell保存、9 cookedとsmokeは成功。端末全gate成功とは記さない。

- states/session60289は00:20:23Z returncode0、新30全状態/5履歴値/原fileとShellFilterPost実完了数（通常1/global4）を確認し、既存undolist191、shell25全状態、filename88 argv、cursor36 argvを完走した。file-marks/session53023も00:20:11Z returncode0、既存212全状態が一致した。全8正式runを同じhandleでterminalまで追跡し、PTYのreturncode1を成功へ振り替えていない。
- 同-filter-integrated-performance.jsonのrelease SHA256は66a6d573a837f84b33f05e8a840ea19a84cf6e4f1b8d67b0e647d1675c8b3ed8。408 source/5バイナリは全run後もhash不変。auditの初回は端末入力ファイルのcrate名誤記で失敗し、元scriptを同-audit-filter-integrated-first.pyへ保存してrv-engineの実在pathへ訂正した。修正版同-audit-filter-integrated.pyはPARTIAL_FILTER_INTEGRATION_WITH_RETAINED_DEFAULT_ESCAPE_PTY_FAILURE。20変更ファイル、1173 Rust/ignore0、元21状態/5pty入力・期待・時間の保持、追加30/21と旧回帰、1,000性能sample、元の4 unsynchronized Native不一致と未解決PTY1失敗を監査した。
- 旧test名とcfg(test)本文/ignore/allow、Cargo/lock、旧CIコマンド、checklist/人の確認待ち/既知差異とTerminalInput本体を保持した。旧暫定range拒否testだけは前記の理由で同名同入力の本来のfilter要求検証へ強化し、他の旧testは不変である。新runtimeを30分fuzzした証拠はない。
- 範囲filterの基本接続だけのcheckpointであり、:!チェックは閉じない。次は元empty実ptyのEscape/Alt境界を修正し、shellredir/shelltemp・:r !/:w !・追加codec/BOM/filename/全画面/先読み/resize等を続ける。他M3/M4/M5/最新clone全CI・リリース条件も未達。人の確認待ち5件を増やさず、whole_ci_succeeded=false/goal_complete=false、goal active/PARTIALを維持する。


## Escape/Altの実端末境界の診断（2026-11-08、修正は未採用）

- 前goal turnは範囲filter接続と検証・commitを含む進捗あり。20ファイルをe5b90295a6df50711297a67cc3e03f4fdcf69790へコミットしてclean worktreeと監査を確認した。coding-debugで既定empty PTY失敗へ進む。T1の範囲/予測は/tmp/rust-vim-escape-plan.txtへ記録。対話/外部送信は作業指示に従って行わない。
- Native source getcharの25ms分岐はInsertを抜けたように見せる表示処理だった。独立12 raw条件（ESC+コロン/x/a/CR、同時write/10ms/160ms）はescape-native-probe/session96858で00:23:13Z returncode0。100ms後の10ms組は未完了Insertを観測したため、これをAltや確定状態の証拠にしない。元script/JSONを保存し、1.2s観測のsettled-probe/session91714は00:24:18Z returncode0で全12がEscapeと別キーの実行になった。同-escape-native-settled-probe.jsonへraw/state/termiosを保存した。
- 原pty-filter5の再現escape-filter-red/session31022は00:25:02Z returncode1、前回と同じemptyのみ失敗。他4の成功と原raw/errorを同-escape-filter-red.jsonへ保存した。入力/160ms/期待/10秒期限は不変である。
- crosstermの採用版parse_eventとUnix readerは、Alt列と単独Escapeを既に分類している。Rootのreaderとshell/filter物理応答の3箇所がその結果を未確定TerminalKeyへ渡し、Engineの1000msで後続コロンへ再結合していた。3箇所を共通terminal_key_eventへ寄せ、Event::Keyとして渡す試行を行ったが、後述の旧Alt入力を破壊したため採用しない。Engineの未確定入力/6旧test、logical Alt、macro表現、timeout値は変更しない。
- Rootの先行2testはescape-decoded-red/session65034でInsert対Normalの失敗を確認した。command_line APIがpromptを別に持つことを確認して、新testの未到達のSome(":")期待をSome("")+prompt":"へ訂正し、元新testを同-escape-decoded-original-red-main.rsへ保存した。再度api-corrected-redは00:24:42Z returncode101で同じInsert失敗。helperの分類だけを直したgreenは00:24:51Z returncode0、2成功。decoded Altは引き続きøを挿入する。
- changed-crate/session14907は00:25:18Z returncode0、Root全featureテスト成功。408 sourceを同-escape-frozen-source.jsonへ固定し、checks/session57557とperformance/session8869を実行中。root raw byte解析へのttimeoutlen接続は未完了であり、M1の該当チェックを再度開いた。人の確認待ち5件は増やさず、M3/M4/M5と最新clone条件も未完了、goal active/PARTIALを維持する。

- 試行版checks/session57557は00:25:54Z returncode0、1175 Rust/ignore0、fmt/clippy/workspace全feature test/build/生成器/sh-n成功。00:26:41Z final-build後に5バイナリを同-escape-frozen-binaries.jsonへ固定した。これは試行版の証拠であり、現行コードの正式gateへは流用しない。
- 試行版pty/session98753は00:27:24Z returncode1。元filter5はすべて保存/termios成功したが、既存mapping47のcase12（<M-a>）でRootがtimeoutした。旧senderはbyteごと10msで送るため、crosstermはESCとaを別eventに返す。従来Engineは明示ttimeoutlen=20内でAltへ戻せたが、試行版はEscape+aという別操作になった。1〜12件目成功のJSONと13件目の原ANSI/失敗logを保存し、旧入力/期待/10秒期限を変更しない。この旧回帰が一律確定化を不採用とする反証である。後続shell/cooked/smokeはwrapperが中断しており、今回の成功へ数えない。
- 試行版performance/session8869は00:27:01Z returncode1。startup p99 2.576/max2.913ms、open max ASCII218.656/Unicode253.938/単一行220.722msまでは採取したが、最初のinput条件終了時に旧runnerが想定するEscapeの2フレーム目がなくtimeoutした。入力性能を成功とも数値未達とも扱わない。原JSON/log/scriptを保持し、runnerは変更しない。旧pty-key/session19607も00:27:01Z returncode1、前回同様cursor2期待に対する3で失敗。元のAlt無視期待を変更していない。
- 単独Escapeをcrosstermのread時点で確定できるという予測はmiss。crosstermは局所byte分類器であり、read境界を意味上の確定境界とするモデルが誤っていた。runtimeの一律確定化と新2testは同-escape-rejected-main.rsへ保存して取り下げ、mainをe5b9029のbyteへ完全に戻した。全runは同じhandleでterminalまで追跡済み。新しい性能全成功/全pty成功/修正完了は主張しない。
- 次は生バイト受信・termcode候補・期限を一層で所有する実端末経路を設計し、既定Nativeと明示Altコードを分けて検証する。M1の該当一項目は開いたまま、原filter5（empty失敗）/既存mapping47（元実装成功）/旧pty-key失敗をすべて保持する。人の確認待ち5件は不変、M3/M4/M5/最新clone条件も未達、goal active/PARTIAL。

- 復元buildは00:29:22Z returncode0。408 sourceと5 debugバイナリがe5b9029の正式filter接続gate時のSHA256へ完全に戻ったことを確認した。/tmp/rust-vim-escape-diagnosis-audit.jsonはDIAGNOSED_REJECTED_DECODED_KEY_SHORTCUT_RUNTIME_RESTORED、全13 run terminal、変更4文書のみ、旧runtime/test/script不変を監査した。今回の成果は原因モデルの反証とM1チェックの訂正であり、Escape修正済みとはしない。次の設計でこの証拠を使用する。


## 純粋なtermcodeデコーダー（2026-11-08、基盤段階）

- 前goal turnは一律確定化の反証とruntime復元、M1チェック訂正の進捗あり。4文書をd47ed10bb8f20703b83a7893321ed769d2e020d6へコミットしてclean worktreeを確認した。coding-plan→coding-implementで最初の接続単位を決めた。T1の境界/予測は/tmp/rust-vim-termcode-plan.txtへ先行記録し、外部送信/対話は作業指示に従って行わない。
- rv-tuiのInputDecoderを追加。push/needs_timeout/expire/finishとbind/unbindを公開し、候補表・途中byte・期限切れの解決を一つの解析器へ集める。未知のESC後続は別キー、登録Altだけを一キーとし、UTF-8断片と不正byteを保持する。Core/Engine/main/旧terminal_inputと旧tests/scriptsは変更しない。まだ実行ファイルへ未接続で、原filter5とM1全体を修正済みとはしない。
- 先行7testはtermcode-api-redで00:32:35Z returncode101、API未定義を確認。termcode-unit-first/session38557は00:33:21Z returncode0。16,384の全read分割で矢印/F1/Unicode/制御文字/未知Escapeが不変である。Alt登録/期限切れ、重なる長短候補、bind更新/削除とbyte保持を別にassertした。
- Native10の初回probeはkeytrans未定義で、getchar自体は終了しても結果が空だった。原script/JSONは同-termcode-native-probe-keytrans-void.py/jsonへ保存し、成功の証拠へ使わない。Source getchar_common/keymap.hを確認し、getcharstr+str2listへ直してError detectedがないこともassertする。probe-second/session30403は00:34:43Z returncode0。既定ESC+xは[27],[120]、設定後は[248]、NULは[128,255,88]等を採取した。
- 新example/input-driverとNative差分40を追加。初回はESC[Hで期待したHomeとNativeのliteralが不一致（同-termcode-native-first.json/log）。全40を採取するcomplete-red/session18637は00:36:22Z returncode1で、ESC[H/FとESC[1~/4~の4条件が一括/bytewiseの両方で不一致だった。元入力を減らさず、全raw/全fieldを同-termcode-native-complete-red.jsonへ保持した。
- Native8.2の既定xterm表へ合わせ、CSI H/Fをliteralにし、CSI 1~/4~をKEYPAD stateで区別した。先行追加testはnative-home-redで00:37:08Z returncode101のruntime失敗。unit-second/driver-second-build/session16215は00:37:27/28Zともreturncode0。native-second/session87268は00:37:36Z returncode0、40入力×一括/bytewise=80比較で全内部キー列とtermios/終了が一致した。初回4不一致と旧10入力も保持した。
- 入力終端の未完了列を失わない追加testはeof-api-redで00:38:09Z returncode101。finish実装後のchanged-crates/session65431は00:38:28Z returncode0、Root/rv-tui全feature test成功。新input9testと元testsを保持した。412 sourceを同-termcode-frozen-source.jsonへ固定し、checks/session40023で正式workspace/fmt/clippy等を実行中。CIは新example buildと差分40を追加するだけで旧コマンドを維持する。

- 初回正式checks/session40023は00:39:19Z returncode0、1182 Rust/ignore0とfmt/clippy/workspace全feature test/build/生成器/sh-n成功。00:39:45Z final-build後の6バイナリでnative-final/session96418は00:39:58Z returncode0、40入力×2chunk比較成功。pty-final/session63974は00:41:29Z returncode0、既存47mapping/16shell保存/9cooked/smokeが成功した。全4 runを同じhandleでterminalまで追跡した。
- 最長一致という未検証の仮定を追加反証したoverlap-nativeは00:41:39Z returncode0。<M-x>=ESCx/<M-y>=ESCxyのESCxyが248,yとなり、長い候補優先という予測はmissだった。最初の40だけでは覆えなかった。先行source/binaries/audit/newtest本文を同-termcode-pre-overlap-*へ保存し、完了を主張せず修正へ進んだ。
- 候補を順序付きVecにし、最初の完全/部分一致を採用する。期限切れの部分一致はliteralへ戻し、下位の短いコードへフォールバックしない。重複のNative優先順は呼出側からbindの順で与える。同じbyteの更新は位置を保持する。元の7先行API testのうち最長一致という誤った新unit期待はNative実測に従って訂正し、旧committed testはすべて保持した。新9testの数は減らしていない。
- priority-changed/driver/session54211は00:43:14Z双方returncode0。priority-native/session84568は00:43:32Z returncode0。元40を先頭同順に残し、短/長優先・両期限切れ4を加えた44入力×2chunk=88比較でNative内部キー列/終了/termiosが一致した。新しい412 sourceを同-termcode-priority-frozen-source.jsonへ固定し、priority-checks/session50791で正式ゲートを再実行中。pure decoder以外のRoot/Engine/Ex/旧test/scriptは変更していない。

- priority-checks/session50791は00:44:17Z returncode0、修正版も1182 Rust/ignore0とfmt/clippy/workspace全feature test/build/生成器/sh-n成功。00:44:37Z priority-final-buildの全ターゲットbuild後に6バイナリを同-termcode-priority-frozen-binaries.jsonへ固定した。priority-native-final/session86654は00:44:44Z returncode0で44入力×一括/bytewise=88比較、期限切れのNull境界、終了/termiosが一致した。

- priority-pty-final/session67611は00:46:12Z returncode0、元47mapping保存/16shell保存/9cooked/smokeが成功した。全4正式runのterminalを回収した。監査の初回はoverlap-short-expiredがESC単独の後で待つ条件であることを取り違え、248を期待して失敗した。原auditを同-audit-termcode-priority-first.pyへ保存し、元44入力/期待は変更しない。
- この44だけではESCxまで受け取った後の期限切れを実観測できないため、short/long-prefix-expiredの2件を追加した。Rust/driver/binaryは変更せず、observer scriptだけを増強した。prior44 script/source manifestも保存し、差分がscript一つだけであることをassertして最終412 manifestを更新した。priority-native-expanded-final/session85722は00:47:18Z returncode0、元44を先頭同順に保持した46入力×2chunk=92比較が一致。長優先の途中ESCxが期限切れした場合は[27],[120],[121]となり、下位の短コードへ戻らないことをNative実測で確認した。
- /tmp/rust-vim-audit-termcode-priority.pyはPASSED_ORDERED_TERMCODE_DECODER_FOUNDATION_BEFORE_READER_INTEGRATION。1182 Rust/ignore0、412 source/6バイナリ、9変更ファイル、元committed testの本文/cfg(test)/ignore/allow、Core/Engine/Ex/Main/旧PTY/性能script/Cargo/lock/checklist/人の確認待ち/既知差異と旧CIコマンドの保持を監査した。新9unit（16,384 read分割）、Native46/92比較、旧47mapping/16shell/9cooked/smoke、先行4表不一致とVOID probeの保持を確認した。監査JSONは同-termcode-priority-audit.json。
- ここでは純粋なparser基盤のみを実装した。OS reader、Engineタイマーと期限の再発行/取消、Ex/TERMからのtermcode設定とNative優先順、cooked時の先読み所有とraw不正byte入力の接続、modifier/他TERM等は後続である。元filter empty/pty-keyの失敗は未解決でM1/:!チェックは閉じない。新性能/bench/30分fuzzは実行しておらず、前回版の数値と分ける。他M3/M4/M5/最新clone全CI・リリース条件も未達。人の確認待ち5件は不変、whole_ci_succeeded=false/goal_complete=false、goal active/PARTIAL。


## 入力termcodeの明示設定（2026-11-08、接続前）

- 前goal turnはInputDecoderの実装/Native反証/検証/commitを含む進捗あり。9ファイルを37fe9c8242ea3e388fe612f854de3e2cc332174bへコミットし、clean worktreeを確認した。coding-implementで設定の保存/更新へ進む。T1の計画/予測は/tmp/rust-vim-terminal-settings-plan.txtへ先行記録し、ユーザーの質問・外部送信禁止に従う。
- Native option.c/find_key_optionと固定Nativeの16 setter probeを確認した。演算付きtermcodeも単なる置換となり、M-Tab/CR/Char-127、raw t_xx、Up/Char/Controlのコード名を採取した。初回probeは未設定getterの例外でexit1になっていた。commandのerrorと値はgetter前に記録したが、正式成功件数に使わない。後の正式driverはgetterをtry/catchし、setterのerror/全Native exit0を分けてassertする。
- Engine先行2/Ex先行5はterminal-settings-api-redで00:53:06Z returncode101、API未定義の失敗。Engineの所有mapとset/get/unsigned列挙、Exのraw引数sliceとキー名解析を実装し、first/session88286は00:54:08Z returncode0。空値を保持し、先頭NULで打ち切る。Nativeの通常端末出力84名を除き、既存のグローバル/ローカルOptionDef処理へ混入させない。
- 新terminal-settings-driverとNative比較を追加した。初回native-firstは00:56:27Z returncode1で、生成Vimscriptのjoinの引用内へ実改行を入れるfixture誤りにより結果fileがなかった。元scriptを同-terminal-settings-first-script.pyへ保存し、Vimscript内の\nへ直した。native-second/session60909は00:57:05Z returncode0で520 setterのbyte/error有無/本文/cursorを比較した。元16 commandと20コード名×5演算子×5値を保持する。
- typedなbackslash+Tabがtermcodeにも入る追加Ex testをtab-redで00:58:14Z returncode101の先行失敗にした。新assignment判定を既存accepts_quoted_tabへ接続し、旧OptionDefの判定は維持した。output capabilityを入力へ登録しない追加testも加えた。changed-crates/session91658は00:58:49Z returncode0、Engine/Ex/Root全feature test成功。quoted Tabの100ケースを元520の後へ追加し、417 sourceを同-terminal-settings-frozen-source.jsonへ固定した。
- 初回checks/session24940は00:59:52Z returncode0、1191 Rust/ignore0とfmt/clippy/workspace全feature test/build/生成器/sh-n成功。01:00:22Z全ターゲットbuild後に7バイナリを固定した。native-final/session61720は01:01:28Z returncode0、新620設定、元46 decoder/92chunk、322 typed option、42 scoped全状態、70 shell optionが成功。pty-final/session28487も01:02:07Z returncode0、元47mapping/16shell保存/9cooked/smoke成功。全4 runを同じhandleでterminalまで追跡した。
- bare <f>/<F>が誤って拒否されているという追加仮説はsingle-f-redで01:01:30Z returncode0、Nativeも拒否でmissだった。次に<a>の過剰受理をsingle-a-redで01:01:41Z returncode1のNative反例として確認した。misc2.c:1432は修飾子なし1文字をspecial key名へ限定していた。bare-name-redは01:02:31Z returncode101の追加unit失敗。汎用の1文字表記を拒否し、Char番号/Meta/Controlは維持するよう修正した。
- names-changed/session57381は01:02:51Z returncode0。元620の後へ4 bare拒否+Char-97受理の5入力を追加し、Char-97のbyteも観測するためgetterを21名へ増やした。元620のcommand/期待は維持する。新Engine2/Ex8の計10testになった。新417 sourceを同-terminal-settings-names-frozen-source.jsonへ固定し、names-checks/session4818は01:03:44Z returncode0、1192 Rust/ignore0とfmt/clippy/workspace全feature test/build/生成器/sh-n成功。
- 01:04:48Z names-final-buildの全ターゲットbuild後に7バイナリを同-terminal-settings-names-frozen-binaries.jsonへ固定した。names-native-final/session19169とnames-pty-final/session86665を実行中。code名順のデコーダー反映、OS reader/Engine timerとcooked時の先読み所有、TERM既定値/照会/resetと追加キー表記はまだ未完了。M1/:!チェックと他M3/M4/M5/最新clone条件を残し、人の確認待ち5件は不変、goal active/PARTIAL。

- names-native-final/session19169は01:05:44Z returncode0、新625 setterの21名の格納byte/error有無/本文/cursor、元46 decoder/92chunk、322 typed option、42 scoped全状態、70 shell optionが成功した。names-pty-final/session86665も01:06:23Z returncode0、元47mapping/16shell保存/9cooked/smoke成功。全4正式runを同じhandleでterminalまで追跡し、417 source/7バイナリは完走後もhash不変だった。
- /tmp/rust-vim-audit-terminal-settings.pyはPASSED_EXPLICIT_INPUT_TERMCODE_SETTINGS_BEFORE_READER_INTEGRATION。1192 Rust/ignore0、新10unit、625設定（元620のcommand/Native値と元16 probe入力を保持）、旧回帰、12変更ファイルを監査した。初回auditはscoped JSONの観測数をobservedフィールドと誤認してKeyErrorとなり、元auditを同-audit-terminal-settings-first.pyへ保持し、実在するobservationsの長さ42へ訂正した。元test/cfg(test)/ignore/allow・Core/rv-tui/Main/旧terminal_keyロジック・Cargo/lock・checklist/人の確認待ち/既知差異・旧CIコマンドは保持した。Native optiondefs.hの通常出力84名と除外表も照合した。
- ここでは明示した入力コードの保存/更新を接続しただけで、既定TERMの導入・code名順でのデコーダー反映・OS reader/Engine timer・cooked時の先読み所有・raw byte入力は後続である。照会/reset UIや追加キー名も残す。元filter empty/pty-keyは未解決で、M1/:!チェックは閉じない。新性能/bench/30分fuzzは実行しておらず過去の数値と分ける。他M3/M4/M5/最新clone全CI・リリース条件も未達。人の確認待ち5件は不変、whole_ci_succeeded=false/goal_complete=false、goal active/PARTIAL。


## 名前付きtermcodeのデコーダー反映（2026-11-08、reader接続前）

- 前goal turnは明示設定のAPI/Ex接続と検証・commitの進捗あり。12ファイルをd265b033c49b18decf13b8f12fea05145e4a4b80へコミットしてclean worktreeを確認した。coding-implementで設定の反映へ進む。T1計画/予測は/tmp/rust-vim-named-input-plan.txtへ先行記録し、質問・外部送信は作業指示に従って行わない。
- named-input-profile-probeは01:11:35Z returncode0で固定Nativeの全画面getcompletion/getbufvarから136名（出力84/入力52）を採取し、termios復元も確認した。/tmp/rust-vim-native-input-profile.jsonへ全byteと原ANSIを保存した。option.c:6500付近は非表示の名前を補完から除いており、52だけを完全な既定表として採用しない。ESC O*AやESC[...;*X等が含まれるため、単なるliteral一致では不十分と判断した。
- 新7testはnamed-input-api-redで01:15:14Z returncode101のAPI未定義失敗を確認した。set_named_codesは名前ごとの最後の値を取り、空値を除いて名前順へ並べる。同じbyte列の異名を失わず、保留byteも新しい表へ再評価する。DecodedInputにTermcode{name,modifiers}を追加し、未知キー名の情報も残す。従来bind/defaultのKeyEventと元9testは保持した。
- pattern matcherを分け、Native termcode_star/check_termcodeの;*X、O*X、@;*X、literal優先、部分一致と数値修飾子を実装した。K+数字のliteral重複は後続コード優先というNativeの規則も実装した。first/session76724は01:16:30Z returncode0、新7+旧9testが成功。新testでは名前順/異名同列/空・NUL/保留再評価/テンキー/全split/全modifier bit/期限切れを検証した。
- 新named-input-driverはEx commandを実行したEditorの設定と同じ既定設定をデコーダーへ渡す。Nativeも同じ既定設定/Ex commandでgetcharstrを採取し、内部キー/修飾子と終了/termiosを比較する。native-first/session54085は01:21:29Z returncode0、88入力×一括/bytewise=176比較が成功した。3形のパターン、負数・INT境界・大きな数値、literal star、期限切れを含む。builtin全alias/mouse/実行ファイル入力全体の完了へ読み替えない。
- changed-crates/session96238は01:24:34Z returncode0、rv-tui/Root全feature test成功。421 sourceを同-named-input-frozen-source.jsonへ固定し、checks/session17749は01:25:28Z returncode0、1199 Rust/ignore0とfmt/clippy/workspace全feature test/build/生成器/sh-n成功。01:27:16Z全ターゲットbuild後に8バイナリを同-named-input-frozen-binaries.jsonへ固定した。native-final/session68147とpty-final/session58895を実行中。Core/Engine/Ex/Main/旧testsは変更しない。

- native-final/session68147は01:28:02Z returncode0、新88名前付き設定/修飾子の176chunk比較、元46 decoder/92chunk、元625設定の格納byte/error有無/本文/cursorが成功した。pty-final/session58895も01:29:03Z returncode0、元47mapping/16shell保存/9cooked/smokeが成功。全4正式runを同じhandleでterminalまで追跡し、421 source/8バイナリは完走後もhash不変だった。
- /tmp/rust-vim-audit-named-input.pyはPASSED_NAMED_SETTINGS_AND_MODIFIER_MATCHER_BEFORE_OS_READER_INTEGRATION。1199 Rust/ignore0、新7unitとNative88/176比較（実際に期限を越える4件）、旧回帰、10変更ファイル、元Native入力/旧test本文/cfg(test)/ignore/allow、Core/Engine/Ex/Main/Cargo/lock/checklist/人の確認待ち/既知差異と旧CIコマンドの保持を監査した。監査JSONは同-named-input-audit.json。
- Ex設定→Engineの列挙→InputDecoderの反映はexample driverで接続した。まだmainのreaderへは接続しておらず、完全なTERM入力表・alias/修飾子の最終Key正規化・OS readの所有・Effect deadline・cooked復帰と先読みの所有を次に垂直に接続する。保留中の非同期設定変更とNativeの時系列の一致も、その接続時に確認する。元filter empty/pty-keyの失敗は未解決でM1/:!チェックは閉じない。新性能/bench/30分fuzzは未実行で、過去の実測と分ける。他M1/M3/M4/M5/最新clone全CI・リリース条件も未達。人の確認待ち5件は不変、whole_ci_succeeded=false/goal_complete=false、goal active/PARTIAL。


## Rootのraw descriptor所有（2026-11-08、Main接続前）

- 前turnは名前付きtermcodeの反映と検証・commitの進捗あり。HEAD 0ff1d831c102f463586519e7540e3ff50f39ea5cからRawInputへ進む。T1計画は/tmp/rust-vim-raw-input-plan.txtへ先行記録。元のM0〜M5/最新clone完了条件と質問・外部送信禁止を維持する。
- raw-input-api-redは01:46:15Z returncode101で未実装API失敗。RawInput/RawReadを追加し、上限read/未読tail、TimeoutとEOF/HUP、上限0の無消費拒否、所有/CLOEXECの新4testがfirst/session25693で01:46:46Z returncode0。decoderやmode変更を持たず、callerがpacketを所有する。
- exampleの端末属性をRustのTermios/SpecialCodesで比較した初回/2回目buildはPartialEqがないため失敗した。元source/logを保存し、独立observerのPython tcgetattrで全fieldを比較する形へ修正した。3回目buildは01:49:23Z returncode0。
- raw-input-pty-firstは01:49:50Z returncode1。通常ttyの終了0/7は一致したが、Nativeの/dev/null起動でstdinの暗黙置換とtermios不復元を観測した。ui.c/main.cの切り替え順を診断し、元script/logを保持した。Nativeのvim -とshellの< /dev/nullで子stdioを等価にしたsecondは01:52:20Z returncode0、通常/redirected×終了0/7の4組で子stdio/読取byte/属性と親P/Q・復元が一致した。起動argvが同一という主張はしない。
- changed-crate/session3895は01:52:45Z returncode0、Root全feature test成功。旧testを変更せず、新4test/実pty4組をCIへ追加する。425 sourceを同-raw-input-frozen-source.jsonへ固定し、checks/session59738でfmt/clippy/workspace全feature test/buildを実行中。元filter empty/pty-keyはまだ未解決で、Mainへの垂直接続を次とする。人の確認待ち5件、goal active/PARTIALを維持する。

- checks/session59738は01:53:21Z returncode0、1203 Rust/ignore0とfmt/clippy/workspace全feature test/build/生成器/sh-nが成功した。01:54:00Z final-build後に9バイナリを同-raw-input-frozen-binaries.jsonへ固定。pty-final/session57609は01:55:44Z returncode0、追加4組と既存47mapping/16shell/9cooked/smokeを完走した。全正式handleを同じhandleでterminal0まで追跡した。
- RawInputはOS readの所有基盤であり、Mainの入力経路は旧実装のまま。次はMainのイベント集約・termcode期限・cooked/ACKを同一入力所有者へ接続し、既定160msのfilterと明示Alt/20msのmappingを双方満たす。完全な既定profile/aliasと原pty-keyの古い期待も独立Native観測で扱い、テストを通すための暗黙Alt追加はしない。新性能/bench/30分fuzzは未実行。M1/:!と他M3/M4/M5/最新clone条件を未達のまま残し、人の確認待ち5件、whole_ci_succeeded=false/goal_complete=false、goal active/PARTIALを維持する。

- /tmp/rust-vim-audit-raw-input.pyはPASSED_RAW_DESCRIPTOR_OWNERSHIP_BEFORE_MAIN_INTEGRATION、425 source/9バイナリ・9変更ファイル・全正式runと1203 Rust/ignore0・追加4pty/旧回帰を監査した。元committed test/Engine/Core/Ex/Main・旧CIコマンド・Cargo/lock・チェックリスト・人の確認待ち・既知差異を維持し、先行API失敗/初回Native fixture失敗も保持した。監査JSONは同-raw-input-audit.json。


## Mainのraw入力・期限・ACK接続（2026-11-08、検証中）

- 前turnはRawInput基盤の実装/検証/commitの進捗あり。171e62db1bec6db36f68fb1e2d47aa2a0e44ee55からMainへの垂直接続を実装した。T1予測は/tmp/rust-vim-main-input-plan.txt。元の全goal/質問・外部送信禁止を維持する。
- main-input-hidden-profileは01:58:57Z returncode0、固定NativeのKS_EXTRA getterから非表示15名とtermios復元を採取した。元52入力名と合わせた67名をRootの既定表にし、明示値/空値を名前順に反映する。他TERM/未表現special keyとmodifier、scalar外の最終入力表現までは完了にしない。
- 新InputState5testはstate-redで01:59:27Z returncode101、実装後state-first/session30925は02:00:16Z returncode0。Mainの背景crossterm readerを削除し、InputState/RawInputとEngineの一意なSetTimer IDを接続した。通常binaryと明示設定driverはapp::runを共有する。旧Main unitはnamespace参照以外の本文/期待を保持してappへ移動する。
- first-filter/session15844は02:02:59Z returncode0、元5入力/期待を保持したfilter全件が成功し、元emptyの160ms失敗を解消した。Root全test/session15705も02:03:06Z成功。NativeだけにあったAlt設定をRootの既存APIにも等価に渡すfixtureへ直し、mapping-first/session88696は02:04:53Z成功、元47入力/10ms/20ms/期待保存を保持した。shell-first/session36140も02:03:43Z成功、元16保存/termiosを維持した。
- 旧pty-keyの独立Native probe/session12188は02:04:09Z成功。原iA/ESCxB/ESC/x/:wqは既定LF一つ、明示Alt時Aø+LFだった。原scriptを/tmp/rust-vim-main-input-original-pty-key.pyへ、原ANSI/保存を同-main-key-native-probe.jsonへ保持し、同じキー列の2protocolを厳密に比較する。
- timeout/ttimeout両無効の追加先行testは02:04:49Z returncode101、Engineへ期限の有効判定を加えた後timeouts-first/session9646は02:05:07Z成功。key-first/session58459は02:06:30Z returncode1、C3 28だけNativeが後続ASCIIも消費する反例を採取した。先行unitのnative-collection-redは02:08:08Z returncode101。vgetcの宣言長収集を実入力専用constructorへ接続し、純粋defaultの元testを維持した。
- native-collection-first/session78673は02:08:40Z returncode0、Root/rv-tui全test成功。key-second/session33086は02:10:14Z returncode0、元キー列の2protocol/分割UTF-8/FF/不正prefix/両期限無効/期限0/過長ASCII/動的コード変更の10実保存が一致した。ack-tailは02:09:48Z成功で、Enter+x:wqの同時送信もNative/Root保存/termiosが一致した。
- EOFの新testは02:10:02Z returncode101のruntime失敗を確認した。最初の修正時は新eof fieldのtest初期化漏れでcompile失敗（同-eof-first.log）、補完後eof-second/session26105は02:10:54Z成功。finishの未完了byteを配送してから閉鎖を通知する。changed-crates/session85317は02:11:21Z returncode0、Engine/Root/rv-tui全feature test成功。
- 元性能observerの1sample/debug smokeはobserver-red/session95284で02:11:42Z returncode1、cleanupの余分な2枚目待ちで30秒timeoutした。原logを保持し、確定Escape frame→:q!→終了0/完全termios復元へ直した。測定10条件/100sample/100MB/閾値は維持する。これは性能数値の未達と混同しない。
- 429 sourceを同-main-input-frozen-source.jsonへ固定し、checks/session53725でfmt/clippy/workspace全feature test/buildを実行中。release-build/session53254は02:12:28Z成功。performance/session15154を実行中。正式全ターゲットbuildとバイナリ固定後に既存/追加PTY・Nativeの回帰を行う。M1の入力期限の再検証中で、他M3/M4/M5/最新clone条件と人の確認待ち5件を維持し、goal active/PARTIAL。


- 初回checks/session53725は02:13:01Z returncode0、1211 Rust/ignore0。performance/session15154は02:14:14Z returncode0（修正前のbusy fairness版）、bench/session74493も02:17:32Z成功。初回Native/session38606は02:18:25Z成功（旧46decoder/625設定/88named/591mapping/25shell/30filter）。ただし初回pty/session48559は02:17:19Z returncode1でpty-interruptが飢餓になり、全PTY成功とは扱わない。原source/binaries/性能は同-main-input-pre-fairness-*へ保持した。
- 原pty-macroにもAlt-x無視の古い期待があった。Native probeの初回は繰返しwrite中の空fileを読んだJSONDecodeError、2回目はEscape後にNormalをまだ観測できず位置assert失敗。原script/JSON/logを保存して観測方法を切り分けた。1回ずつのtimerで観測した3回目/session19154は02:17:33Z成功、before virtcol3/Insert、after virtcol2/Normalと保存øøQQabcdefを採取した。8キー列を残し、当該1ケースだけAltコードの明示設定と厳密な保存/カーソル期待を訂正した。
- 新fairness unitは02:18:47Z returncode101、常在receiverの2通知で物理Ctrl-Cが配送されないruntime失敗。rawと通知の優先を交互にしてからRoot全feature test/session6088は02:19:24Z成功。元の中断5件/session65969は02:19:44Z、macro8件/session54867は02:19:46Zともreturncode0、保存と完全termios復元が成功した。
- 修正版のchecks/session35077は02:20:48Z returncode0、1212 Rust/ignore0とfmt/clippy/workspace全feature test/build/生成器/sh-nが成功。release-build/session83716は02:20:16Z、全ターゲットのfinal-buildは02:21:56Zとも成功した。429 source/11バイナリを同-main-input-frozen-source.json/同-frozen-binaries.jsonへ固定し、以後変更しない。古いMainのunit本文はnamespace置換と空白を除いて全同一で、Root libへ移しても実行されることを確認した。
- 修正版performance/session94824は02:23:27Z returncode0。100MB/80×24/warm/10条件×100sampleで起動max2.757768/p99 2.548226ms、open max ASCII191.687652/Unicode218.209695/単一行210.847727ms、input p99最大0.709570/sample最大0.771506ms、全基準内。旧observerの失敗と性能修正前版の数値を混同しない。集計/Python fixtureの既存4testも成功。正式PTY/session23626、Native/session61304、bench/session71957を実行中。


- 修正版のNative/session61304は02:25:40Z returncode0、旧46 decoder/625設定/88名前付き入力/591マッピング全状態/25shell/30filterを完走した。修正版PTY/session23626は02:25:58Z returncode0、元filter5/47mapping・新protocol10・元16+ACK同時tail1のshell17・cooked9/raw4/smoke/設定startup11と中断5/元8macro/元raw・repeat・undo・visual/展開取消/silent画面18が成功した。全runを同じhandleでterminalまで追跡した。
- 修正版bench/session71957は02:26:35Z returncode0、workspace/all-features/lockedを完走した。最初の監査はreleaseのhash差を検出して失敗した。cargo buildとcargo benchは同じprofile/featuresでもrv_tui/tempfile/Rootの依存fingerprintが異なり、benchがtarget/release/rust-vimを置き換えた。測定済みbea2722dde47b6d01e855f8a84a3c673e7abc3bcf66cebd979785e6d646457e4は同-main-input-releaseへ、bench版f552042d2743f5af88046f27656acd2ef4b549ed26c485274f7930f807a9dd49は同-bench-releaseへ保持した。perf終了後にbenchを始めた時刻も確認し、source429/debug10は不変だった。差分は同-release-binary-change.jsonへ記録した。
- 02:27:45Z release-after-benchはreturncode0で通常releaseを再構築し、測定時のbea2722d…へ正確に復元した。11全バイナリの最終hashは固定manifestに一致する。bench途中にもreleaseが不変だったとは記さない。再測定を必要とする新しいsource/runtime変更はない。
- /tmp/rust-vim-audit-main-input.pyはPASSED_MAIN_RAW_INPUT_DEADLINE_AND_ACK_COMPONENT_GATES。1212 Rust/ignore0、新9unit・429 source/11最終バイナリ・全正式run/1000性能sample・原filter/mapping入力・Nativeの独立key/macro oracle訂正・元Rust test本文/閾値/CI旧コマンドの保持を監査した。Core/Ex/Cargo/lock・人の確認待ち/既知差異は不変。監査JSONは同-main-input-audit.json。Native単独probeと一時的なbenchバイナリ差も別に保持する。
- M1のttimeoutlen実端末接続の1チェックを完了した。キーボード全体や:!全体を完了したという主張にはしない。次はM3のfilename残構文・filterのcodec/設定等・UI残件へ戻る。未表現キー/修飾子・scalar外・他TERMや追加typeahead/resize境界は残す。今回の新runtimeを30分fuzzした証拠はない。他M3/M4/M5/最新commit cloneの全CI・リリース条件は未達、人の確認待ち5件は不変、whole_ci_succeeded=false/goal_complete=false、goal active/PARTIAL。

- 保存比較だけにせず、元pty-keyのカーソル/消去の検証も保持した。observerの1ファイルだけを増強し、10入力/設定/保存期待を全維持した。command-screen --fullで元キー列の既定/明示Altの各4段階を投影し、カーソルと本文全80セルをNative/Root/予測へ厳密に比較する。key-screen-final/session73724は02:31:43Z returncode0、全10保存と8段階のcursor/80セルが一致した。拡張前script/manifestと変更がobserverだけという差分は同-main-input-screen-expansion.jsonへ保持した。
- projectionの1バイナリも加え、最終固定数は429 source/12バイナリ。Main/driverの既存11バイナリは増強の前後で不変で、Rust/runtimeを変更していない。最終auditもPASSED_MAIN_RAW_INPUT_DEADLINE_AND_ACK_COMPONENT_GATES、20変更ファイルを確認した。cargo tree --workspace --all-features --depth 1 --lockedとrgでEngineのfs/io/Command/thread呼出しなし、ropeyのRust参照はCore内だけを確認し、同-main-input-boundaries.jsonと同-dependencies.txtへ保存した。


## Shell filenameの無名buffer・legacy拡張子（2026-11-08、検証中）

- 前turnはMain接続と検証/commit fc2f99dbbaf027d5fb717c6bd5b3fa455e9f4b6eの進捗あり。M3の残件へ戻り、T1予測を/tmp/rust-vim-shell-name-validity-plan.txtへ先行記録。全goal/質問・外部送信禁止を維持する。
- Native eval_vars/modify_fnameの無名valid bitとlegacy <・:h後の:8を確認した。native-probe/session97995は02:37:30Z returncode0、5初期名×25表記の125 argv/診断を採取した。旧testを保持した新Ex4testはredで02:36:42Z returncode101の先行失敗。Engineのbuffer ID読取APIと既存async ModifyFilenameを使い、名前の有無と存在を分ける。初回実装はsuffix定義前参照のcompile失敗、second/session37483は02:38:56Z returncode0、新4+旧8が成功した。
- 新scriptのNative/Root225比較はnative-first/session73982で02:39:56Z returncode1、全件採取して18差を保存した。14差はNativeの初回editとRootの起動loadの非対称、4差は#<1の誤代替名展開だった。元script/JSONを保存し、同じ無名初期bufferから同じedit列を実行するようRoot driverを訂正した。Engineでは初回editで番号を再利用した場合に代替名も同じbufferへ更新し、起動open_fileでは更新しない。
- 初回edit/oldfilesの追加2先行testは02:41:26Z returncode101。実装後のedit-identity-first/session75197は02:41:57Z成功、新6+旧8test成功。native-second/session52013は02:44:07Z returncode0、225全argv/エラー有無/本文が一致した。bufferに名前が付いたとは扱わない追加assertも保持する。
- 実ptyの初回/session21198は02:44:08Z returncode1、先頭4組は成功したが、Rootの無効:p診断がANSIで一文字ずつ区切られていてobserverが検出できなかった。原script/logを保持し、同じ診断をANSI除去後に探すようにした。second/session64404は02:45:12Z returncode0、全5組の子argv/TTY/子非起動/後続Q保存/完全termios復元が成功した。
- changed-crates/session29537は02:45:27Z returncode0、Engine/Ex/Root全feature test成功。431 sourceを同-shell-name-validity-frozen-source.jsonへ固定し、checks/session23068でfmt/clippy/workspace全feature test/buildを実行中。:!全体、:s/:gs等の残修飾子/名前環境/arglist/oldfiles/source context、filter/codec/UI、他M3/M4/M5/最新clone条件は未完了。人の確認待ち5件は不変、goal active/PARTIAL。


- checks/session23068は02:47:19Z returncode0、1218 Rust/ignore0とfmt/clippy/workspace全feature test/build/生成器/sh-nが成功した。final-buildは02:49:13Z returncode0、workspace全examplesを再構築。Source431/13の主バイナリを固定してから正式Native/session79851とPTY/session34254を開始した。
- PTY/session34254は02:49:59Z returncode0。新無名5組と元shell17/filter5/config-startup11/smokeで子argv/TTY・無効時の子非起動・保存byte/完全termios復元が成功した。Native/session79851は02:52:13Z returncode0、新225と旧filename88/cursor36/shell25/filter30/edit36/filename選択9/pattern24/scoped42/mark212が成功した。全正式handleを同じhandleでterminalまで追跡した。
- 最初のauditはfilename選択を24件と仮定して失敗した。原auditを保存し、既存固定corpusが9件であることをsource/logで確認して監査側だけ訂正した。元の入力/期待は変更しない。選択/pattern専用driverの2件もinventoryへ加え、最終431 source/15バイナリを記録した。両driverのmtimeはNative run開始前で、workspace全examples buildの対象であり、Native実行後にsource/buildを変更していない。inventoryは同-shell-name-validity-driver-inventory.jsonへ保持する。
- /tmp/rust-vim-audit-shell-name-validity.pyはPASSED_UNNAMED_SHELL_FILENAME_AND_LEGACY_MODIFIER_COMPONENT_GATES、1218 Rust/ignore0・新6unit・225比較/5pty・全既存回帰と元test本文/ignore/allow/CI旧コマンド/性能閾値/Cargo/lockを監査した。元18差、先行runtime失敗/compile誤り/observerのANSI誤りを保持した。監査JSONは同-shell-name-validity-audit.json。
- M3の:!とファイル項目全体はまだ開く。:s/:gsなどの追加修飾子、名前環境・arglist/oldfilesの実履歴/source context、filter/codec/UI等へ進む。新性能/bench/runtime fuzzは未実行で、fc2f99dの実測を今回版へ流用しない。他M3/M4/M5/最新commit cloneの全CI・リリース条件も未達。人の確認待ち5件は不変、whole_ci_succeeded=false/goal_complete=false、goal active/PARTIAL。


## Filename文字列置換（2026-11-08、追加部分を検証済み・残件継続）

- 8a7325eからT1計画/tmp/rust-vim-filename-substitution-plan.txtを先行記録。Native modify_fname/do_string_subのRE_STRING、p_icのみ、literal tilde/CR/LF、履歴非変更と修飾子再開を実装した。旧buffer検索/置換APIを維持する。
- Engineの先行API失敗・Ex未接続3test失敗・通常edit先行失敗を記録。共通pipeline接続後Engine4/Ex新4+旧14が成功。Native文字列179件の初回は過長LFで6差。先行Engine5番目のtestを追加し、文字列Contextのscalar LFとliteral LFのbyte照合を区別、空一致の進行を原文字境界へ修正した。overlong-firstはliteral LFで失敗、secondは全5成功。native-secondは03:20:06Z returncode0、同じ179入力/出力byte/エラー有無が一致。
- 正式workspace/全argv/実pty/追加回帰は未実行。新parserの30分fuzzと最新性能/benchも未実行。人の確認待ち5件、全goal active/PARTIALを維持する。

- shell-firstは03:20:58Z returncode1、最初の200件は一致したが、raw FF名を検証用ex-driverのenv::argsへ渡すとpanicした。原script/JSONを保存してargs_osへ変更した。shell-secondは03:22:13Z returncode0、元250入力を維持して全argv/診断有無/元本文が一致。edit-firstは03:21:23Z returncode0、通常editの36全状態/実file bytesが一致（チャットの72件という記述は誤記、正式件数はscriptの36件）。
- pty-firstは03:22:26Z returncode1、shell6組成功後のeditで差分描画を連続文字列として読むobserverがtimeoutした。原script/JSON/logを保持し、同じ8入力/期待/10秒期限のまま既存vt100の画面セルで読込完了を確認するよう修正した。secondは03:22:52Z returncode0、全8組で実argv/TTY/保存byte/元file保持/termios完全復元が成功。
- checks初回は未使用になった旧private文字列wrapperをclippyが検出してreturncode1。抑制せず削除し、checks-second/session77958は03:23:55Z returncode0、1227 Rust/ignore0とfmt/clippy/workspace全feature test/build/生成器/sh-nが成功した。final-buildは03:24:17Z returncode0。source/バイナリを固定し、正式Native/session90937・Regex/session48794・PTY/session91642を開始した。PTYは03:25:10Z returncode0、新8+元無名5/shell17/filter5/起動11/smokeが成功。Native/Regexは引き続き同じhandleで追跡中。

- 正式Native/session90937は03:26:47Z returncode0、新179文字列/250argv/36editと元無名225/filename88/cursor36/shell25/filter30/edit36/選択9/pattern24/scoped42が成功。旧Rust/CI/閾値とsource442/11バイナリの保持を確認した。正規表現の正式回帰はまだ実行中。
- 次の残件の独立probeを/tmp/rust-vim-filename-substitution-next-probe.pyで実行し、同-next-native-probe.jsonへ全16結果を保持した（03:27:38Z returncode1）。Nativeは不正regexの診断を出しても元名/前の置換結果でshellを起動するが、現在は拒否する。非ASCII区切りはNativeが:sを消費せずliteralへ残す一方、現在は明示拒否する。式置換\=は既存設計の意図的拒否として分ける。空へ置換後の:hと通常suffixは一致した。この16件を新250件の正式成功へ混ぜず、次の追加先行test/修正候補へ残す。

- Regex正式回帰は162基本/2145構文（380明示拒否を別記）/12030制御文字/全1,112,064 Unicode scalarのPOSIX 3,336,192 Native membership/4178結合文字/33391非線形/2049語境界を通過。過長UTF8の24192入力も15616範囲/原byte捕捉・7424開始位置・1152明示拒否として通過し、通常置換963/過長置換3920を同じhandleで続行中。

- filename文字列モードの追加でRegex parser sourceを変更したため、M3のparser fuzz通過チェックを[x]から[ ]へ戻した。旧Regex30分と最新版Ex1,801秒/42,275,422回の証拠は維持し、最新版Regexの30分再検証を残す。人の確認待ちへ移さず、5件を増やさない。既存の数値閾値/テスト/CIコマンドは維持する。

- 待機中の独立byte surveyは/tmp/rust-vim-filename-substitution-byte-survey.pyで9227件を観測し、03:39:51Z returncode1。9225件は一致し、A C0 80 Bに対する$の単発/globalだけ2差が残った。Nativeは過長NUL直前にも末尾一致を報告し、globalでは実末尾にも一致する。Rootは両方とも未置換だった。全観測は同-byte-survey.jsonへ保持する。正式179/250/36/8の成功や全コーパス通過へ振り替えず、文字列のEndLine guardとalias NULの次の先行test候補とする。Runtime/parser fuzzではない。

- Regex/session48794は03:47:16Z returncode0。元963本文置換は全本文/cursor/register/mark/原file保持が一致し、元3920過長置換もcursor/実保存byte/undo/redoが一致した。全正式runと追加の失敗probeも同じhandleでterminalまで追跡し、再起動で失敗を消していない。
- /tmp/rust-vim-audit-filename-substitution.pyはPARTIAL_FILENAME_SUBSTITUTION_WITH_RETAINED_FOLLOWUP_FAILURES、監査JSONは同-filename-substitution-audit.json。1227 Rust/ignore0、新179/250/36/8と旧回帰、source442/11バイナリの固定、元test本文/ignore/allow/CIコマンド/数値閾値/Cargo/lock/人の確認待ち5件の保持を検査した。チェックリストの変更はRegex最新fuzzの再開1件のみ。別観測16中12差（意図的な式置換拒否2を含む）とbyte survey9227中2差も保持し、成功へ振り替えない。
- M3のfilename/外部コマンド項目全体は閉じない。次は過長NUL文字列の末尾一致、診断付き継続/非ASCII区切り、名前環境・arglist/oldfiles/source context、filter/codec/UI等を続ける。新性能/bench/最新版parser30分fuzzは未実行。以前のfc2f99d性能や旧Regex fuzzを今回版の証拠にしない。他M3/M4/M5/最新commit cloneの全CI・リリース条件は未達、人の確認待ち5件、whole_ci_succeeded=false/goal_complete=false、goal active/PARTIALを維持する。


## Filename文字列の過長NULと末尾（2026-11-08、追加部分を検証済み）

- 前goal turnは21ファイルをd8402cf9222680d44122c1a86b3669bc373eb85aへコミットし、clean worktreeを確認した進捗あり。再開後に作業指示/現在/次/末尾を再読し、T1予測を/tmp/rust-vim-string-end-plan.txtへ記録。全goalと質問/外部送信禁止を維持する。
- 固定Nativeのregexp_nfa.c:NFA_EOLはdecoded curc==NULを判定する。現在の文字列モードの物理$は過長NULの手前で一致せず停止した。先行Engine test string-end-api-redは03:48:50Z returncode101。文字列専用StringEnd guardを追加したfirst/session44931では過長NULは成功したが、元LF testがASCII prefilterのguard迂回を検出した。StringEndを含むlinear経路だけprefilterを使わず、second/session67332は03:49:43Z returncode0で全6成功。
- 元179を先頭へ維持し、旧byte survey9227の全入力と追加72のcaptured/Look/.*$を含む--bytes9443件をCIへ追加。実shellは旧250を包含する324、実ptyは旧8を先頭へ保持する10へ拡張。
- bytes-first/session63587は03:51:36Z returncode1、9443中5差。原JSONを/tmp/rust-vim-string-end-bytes-first.jsonへ保持する。すべて過長NUL後に実LFがあるケースで、buffer用Contextが次行へ進むため文字列がNULを越えて一致していた。先行newline-redは03:52:32Z returncode101。文字列modeのalias NULではrune_endをその位置にとどめる最小変更後、newline-firstは03:52:38Z returncode0でEngine7test成功。
- 初回全checks/session6769は03:51:57Z returncode0、ただしLF遷移修正前の証拠として保持する。修正後の再全checks/9443/324/10ptyと旧回帰はこれから。最新fuzz/性能/benchと全M3/M4/M5/最新clone条件は未達。人の確認待ち5件、goal active/PARTIAL。

- 修正後bytes-second/session49106は03:53:25Z returncode0、同じ9443全byte/エラー有無が一致した。pty-first/session8090も03:53:11Z returncode0、元8+追加過長NUL2の全10が実argv/保存/termios完全復元で一致した。checks-second/session96022は03:54:14Z returncode0、1229 Rust/ignore0とfmt/clippy/workspace全feature test/build/生成器/sh-nが成功。final-buildは03:54:29Z returncode0、全ターゲットを再構築した。
- source442/11バイナリを固定して正式比較を実行した。bytes-final/session65036は03:55:11Z returncode0、9443一致。pty-final/session67791は03:55:13Z returncode0、新10と元無名5/shell17/filter5/smokeが成功。native-final/session30118は03:57:04Z returncode0、新179/324argv/36editと旧Regex162/制御文字12030/語境界2049/過長検索24192が成功した。全runを同じhandleでterminalまで追跡した。
- /tmp/rust-vim-audit-string-end.pyはPASSED_STRING_END_AND_OVERLONG_NUL_COMPONENT_GATES、監査JSONは同-string-end-audit.json。1229 Rust/ignore0、元Engine test本文・旧179/byte survey9227の全入力/Native期待・旧25 shell token/250条件と旧CIコマンド/閾値/Cargo/lock・チェックリスト/人の確認待ち/既知差異の保持、source442/11バイナリ不変を確認した。先行red2回、ASCII高速経路の初回失敗、新5差も保持する。Engine/Ex/Root runtimeとAST parser本体を今回変更していない。guardの文字列経路を検証したが、parser fuzzやrelease性能を再実行したという主張はしない。
- 次は診断付き継続/非ASCII区切り、名前環境・arglist/oldfiles/source context、filter/codec/UI等へ進む。最新Regex parserの両モードを検証する30分fuzzと最新性能/benchは残す。M3全体/M4/M5/最新commit cloneの全CI・リリース条件は未達、人の確認待ち5件、whole_ci_succeeded=false/goal_complete=false、goal active/PARTIALを維持する。


## Filename置換の診断付き継続（2026-11-08、実装・検証中）

- 前turnは11ファイルを8655cf22cbe277257161c31a67669451dd8c47e4へコミットした進捗あり。再開時に作業指示/現在/次/末尾とclean worktreeを確認し、T1予測を/tmp/rust-vim-filename-diagnostic-plan.txtへ記録した。全goal・質問/外部送信禁止を維持する。
- Nativeの追加24観測は同-diagnostic-native.jsonへ保持した。通常/silent!ともshellとeditは診断を残して元名/直前の置換結果で実行する。filterのwrapperはリダイレクト出力を作らずE485になるため、本文結果の根拠へ使わず、後続の実/bin/sh filterで確認する。
- ParseErrorKindをInvalid/Unsupported/Limitに分け、表示文言と位置を維持した。回復するfilename APIはInvalidだけを元名+診断へ変え、未対応・資源上限・式置換は拒否する。strictな旧APIを維持した。kind-redは04:03:06Z returncode101。kind-firstは新depth testがcapture9の制限に先に到達して失敗した。Nativeは129捕捉E872/129非捕捉成功を同-diagnostic-depth-native.jsonで確認した。元の捕捉入力をInvalid検証へ保持し、非捕捉でLimitを確認する新assertを追加後、kind-secondは04:04:59Z成功。
- Engineの新API先行compile失敗はengine-redへ保持し、engine-first/session59486は04:05:31Z returncode0。新ExテストのLoadedへ実在しないfieldを入れたcompile誤りをex-redへ保持し、既存helper通りへ訂正後ex-runtime-redは04:06:05Z returncode101のruntime先行失敗。Shared filename/Ex/ShellとPendingShell診断、既存Ex warning継続へ接続後、ex-first/session59385は04:07:22Z、新4+旧18成功。ordinary非ASCIIとfilterの追加2もex-expanded/session18756で04:08:55Z成功。
- 区切りのfirst byteをUnicode文字として探すNative vim_strchrに合わせ、該当文字がない非ASCII区切りは未消費literalへ残す。UTF8文字の途中を実際に区切る特殊な表記は、誤ったliteral扱いやpanicにせず未対応診断とする。この特殊なraw pattern/replacement/suffixの完全対応は残件で、意図的差異一覧へは移さない。
- shell-first/session16030は04:10:01Z returncode0、元324を保持した468の全argv/診断有無/本文が一致。旧16観測を同-diagnostic-next-current.jsonへ再実行した結果、残る2差は設計上の式置換拒否だけだった。pty-first/session96394は04:12:07Z returncode0、元10+診断後の編集/保存・非ASCII suffixを含む15組が実argv/診断表示/保存byte/termios完全復元で成功した。
- 新72ファイル比較の初回/session64192は04:11:05Z returncode1、42差を同-diagnostic-files-first.json/原scriptへ保存。Native-esの開始位置と、Rootの保存成功案内を診断と誤認したobserverの2問題を訂正したsecond/session64069も04:13:01Z returncode1、12差だった。Ex mode固有のedit/同名readのcursor遷移をNativeソースで切り分け、通常mode --not-a-termへ揃えたnormal/session16985は04:13:47Z returncode0。同じ72入力/全名前・本文・cursor・診断/成功案内・全file bytesと実filter child argv/inputが一致。旧2失敗を保持し、期待項目・10秒期限は弱めない。
- Regexのbuffer/stringの両parserを30分fuzzへ渡す公開parse_string入口と新unitを追加した。string-parser-redは04:14:04Z returncode101のAPI先行失敗。旧fuzzのgroups9/depth128 assert、seed/corpus/1800秒を維持し、両モードへ適用する。最新版全checks/正式Native/PTY/fuzzはこれから。人の確認待ち5件、goal active/PARTIAL。

- 初回checks/session96338は04:15:12Z returncode1、Ex filenameの整数比較2箇所をclippy int_plus_oneが検出した。同値な>へ直し、checks-second/session12201は04:17:05Z returncode0、1239 Rust/ignore0とfmt/clippy/workspace全feature test/build/生成器/sh-nが成功した。Regex fuzzのtargetとrv-regex全sourceは変更せず、Ex runtimeだけの差を/tmp/rust-vim-filename-diagnostic-fuzz-scope.jsonへ記録した。
- parse_stringのunitはkind-final/session14780で04:14:42Z成功。両モードRegex fuzzはfilename-diagnostic-parser-fuzz/session76601（04:15:04Z起動）を継続中。既存Ex証拠の最新候補42,275,422回も現lib.rs hashと一致しなかったため流用せず、Exもfilename-diagnostic-ex-parser-fuzz/session6631（04:19:09Z起動）を新実行した。両childの実稼働をpsで確認済み。30分経過だけで成功にせず、同じhandleでterminalまで追跡する。
- 04:18:12Z final-buildは全feature/全ターゲットでreturncode0。Source444/11バイナリを同-diagnostic-frozen-source.json/同-frozen-binaries.jsonへ固定した。正式Native/session62850、Regex/session62622を継続中。正式bytes-final/session92461は04:19:30Z returncode0、9443一致。正式PTY/session10532は04:19:42Z returncode0、新15と元無名5/shell17/filter5/起動11/smokeが成功した。
- 最新parser fuzzが終わるまではチェックを閉じず、他M3/M4/M5/最新clone条件も維持する。人の確認待ち5件は不変。待機中は未実装の:r !/:w !のNative観測を次のM3実装に使い、今回のruntime/binariesを変更しない。

- 正式Native/session62850は04:21:45Z returncode0、新179/468argv/36edit/72実I/Oと元無名225/filename88/shell25/filter30/edit36/scoped42が成功した。Regex/session62622は33391非線形等を通過し、現在963本文置換を継続中。
- 追加のbar Native6観測を/tmp/rust-vim-filename-diagnostic-bar-native.jsonへ保持した。通常editは後続setを実行するが、read/writeは非silent時に止まり、silent!時には続行する。現在の一律Continueはread/writeの既知の誤り。さらに同-quit-pty.jsonでは、Nativeの診断付きwqは保存後にEnter待ち、Rootは即時終了だった。Nativeの非PTY wq観測は10秒期限でsubprocess.runがkill/wait後TimeoutExpiredとなり、完走証拠へ使わない。実PTYで挙動を確定した。
- 旧コーパスが同一バイナリで完走するまでruntimeを固定し、その後に新しい先行testでcommand別の継続ポリシーを修正する。parser/fuzz targetのcall pathは変えず、現在の両30分fuzzを維持する。:silent! command modifier自体の対応は今回の実装範囲ではなく、read/writeの通常実行と終了確認を正す。
- 次のM3 :r !/:w !のNative30全状態/undo/原file/child stdin・stdioを同-shell-read-write-native.jsonへ採取した（next-shell-io-probe/session36280、04:25:37Z returncode0）。:r !は最後の新規行へ移動し、0 byte出力でもundo nodeを作る。:w !は元cursorへ戻り、本文/undoを変更せず子へ範囲byteを送る。読み込みはstdinがTTY・stdout/stderrがregular、書き込みはstdinがregular・stdout/stderrがTTYだった。Raw input/ACK/mark/codecなどを含む次の実装設計の根拠にする。


- phase1のRegex/session62622は04:42:38Z returncode0で162基本/2145構文/12030制御文字/全Unicode membership/4178結合文字/33391非線形/2049語境界/24192過長検索/963本文置換/3920過長置換を完走した。後のruntime/policy/POSIX分類修正とは区別し、当時のsource444を同-diagnostic-phase1-source.zip、main/Ex driverを同-phase1-main/同-phase1-ex-driverへhash一致で保存した。
- 新しい先行4testはboundaries-redで04:44:25Z returncode101。read/writeのStop、editのContinue、wqのEnter待ち、shell/filterの生成入力flush/global停止と診断優先、bar停止時のcolon register保持を実装し、boundaries-firstは04:44:49Z成功。checksは04:48:48Zに1243 Rust/ignore0で成功。新6bar全状態・4macro/global全状態・status7を含む90実I/O・17実ptyも成功した。
- Native構文2145件の独立kind surveyは、POSIX拡張ident/keyword/fname/tab/escape/return/backspaceの7名×5magicで35件の誤分類を検出した。初回全結果を同-diagnostic-kind-survey-first.jsonへ保持した。新Regex/Ex先行testはposix-kind-red/posix-ex-redで05:01:25/26Zにreturncode101。既知POSIX_NAMESで実装未対応のものはUnsupportedへ分け、未知名はInvalidのままにした。新test成功後、同-diagnostic-kind-survey.jsonは2145件/Native正常をInvalidへ誤分類0。
- 最終posix-checksは05:03:42Z returncode0、1245 Rust/ignore0とfmt/clippy/workspace全feature test/build/生成器/sh-n成功。posix-final-buildは05:04:38Z returncode0。source446/11バイナリを同-diagnostic-verified-source.json/同-verified-binaries.jsonへ固定した。
- 最終verified-native/session30957は05:10:02Z returncode0、179文字列/468argv/36edit/90I/O/6bar/4inputと元225無名/88filename/25shell/30filter/36edit/42scopedが成功。verified-regex/session41567は05:08:41Z returncode0、162基本/12030制御文字/2049語境界/24192過長検索成功。verified-bytes/session45838は05:07:32Zに9443一致、verified-pty/session36638は05:07:46Zに新17+元無名5/shell17/filter5/起動11/smoke成功。すべて同じhandleでterminalまで追跡した。
- Ex fuzz/session6631は04:49:14Z returncode0、1801秒/41,044,596回/artifact0/lock不変。現lib.rs/address.rs/target hash一致で有効と確認した。両モードRegex初回/session76601も04:45:21Zに1801秒/5,197,218回/artifact0で完走したが、POSIX kind修正前なので同-diagnostic-regex-before-posix-result.json/同-run.logへ保存して歴史的証拠へ分けた。最新版Regexはposix-parser-fuzz/session7396、05:04:36Z起動を追跡中。実fuzzer PID1144004とwrapper1143728の稼働、全parser source/target hash一致を確認した。経過時間だけで完走扱いにしない。
- /tmp/rust-vim-audit-filename-diagnostic.pyはPARTIAL_FILENAME_DIAGNOSTICS_PASSED_LATEST_REGEX_FUZZ_RUNNING、同-filename-diagnostic-audit.jsonへ保存した。1245 Rust/ignore0、9443/468/90/6/4/17と旧179/9227入力・test本文/CI旧コマンド/閾値/Cargo/lock/人の確認待ち/既知差異、現source/バイナリと過去phase1 archiveのhash保持を監査した。依存一覧は同-filename-diagnostic-dependencies.txt、Engine境界検索は同-filename-diagnostic-engine-io.txt。EngineのOS実行はEffect越しを維持する。
- 次は:r !/:w !と残filename/設定/codec/UI。最新版Regex fuzz/性能/bench、M3全体/M4/M5/最新commit cloneの全CI・リリース条件は未達。fc2f99dの性能値を今回版へ流用しない。人の確認待ち5件、whole_ci_succeeded=false/goal_complete=false、goal active/PARTIALを維持する。


## Shell read/write（2026-11-08、実装・検証中）

- 前turnは3d2614de1269603707b87598e1ff4fdba1ed5a22へfilename診断付き継続をコミットした進捗あり。作業指示/現在/次/末尾を再読し、T1予測を/tmp/rust-vim-shell-io-plan.txtへ記録した。Regex fuzz/session7396の実PID1144004の稼働を確認し、同じhandleを追跡する。
- shell-io-ex-redは05:18:33Z returncode101、4runtime失敗/空command1成功。ShellIoModeでRead/Write/Replaceを分け、既存Filter APIをwrapperとして維持した。RootのtempfileはReadのstdout/stderrだけ、Writeのstdinだけをredirectする。Engine/Ex/Rootへ接続後、new7 testはshell-io-secondで05:20:35Z成功。最初の実装はSaveFile/FilterInputにもmodeを入れる機械的誤りでcompile失敗し、ログを保持して訂正した。
- Native初回はundo cursor差とheadless driverの子出力によるJSON誤解析を検出した。初回script/全観測は/tmp/rust-vim-shell-io-first-script.py/同-first-observations.jsonへ保存。NativeのEnter待ち回答はheadless driverでは編集入力になるため、Root側のキーは回答分だけ除き、実際のACKはPTYで検証する。Writeの子出力は保持してdriverの最後のJSON行を読む。出力/期待を消して通さない。
- Nativeのdo_filterは実行前にcursor行をrangeへ、列を0へ移してundo保存するため、Engineもこの位置を保存する。残る0rの2差はNativeの0番地cursor（実行時のみ先頭より前）がundo/redoで各版の先頭非空白を選ぶ境界。新before-start-redは05:24:59Z returncode101。Coreは明示的なcursor_before_startをundo headerへ保存し、既存Pos/undo APIと既存assertを保持して修正中。
- 旧execution testのwrite !cat入力は未実装拒否の一覧から取り出し、同じtest内で実送信snapshot/範囲/完了・本文/undo/未変更状態を強く検証する形へ更新した。原testは同-old-execution-tests.rsへ保持した。checks初回はこの旧拒否で失敗、checks-secondは05:23:36Z成功（0r修正前）。同じ失敗を無意味に再試行せず原因を切り分けた。
- 空bufferと1行bufferの27追加全状態/undo/元file/子inputはedge-runtime-firstで05:23:48Z成功。PTY先行8組は05:24:14Z returncode0、Read=stdinTTY/stdout+stderr regular、Write=stdinregular/stdout+stderrTTY、Write成功/失敗とRead失敗のEnter待ち、保存byte/termios完全復元がNativeへ一致した。新正式57比較と最終workspace/旧回帰は続行中。
- 進行中Regex fuzzのcapture全sourceにはEngine/Ex/Core undoも含まれるが、今回変更した5ファイルは純粋parse/parse_stringの呼出経路外。最終時はrv-regex parser source/targetとCore参照関数、Exのlib/address/targetを個別照合し、runtime fuzzと混同しない。最新版全体の性能/benchは未実行、全goal active/PARTIAL、人の確認待ち5件を維持する。

- 0r修正後の57件はnative-thirdで05:27:21Z成功。履歴9件もNativeへ一致した。global追加probeのbarrierは^[ac]が空白付きaaaを含まないため実際1childなのに2を待って失敗した。原script/JSONを同-global-barrier-first-script.py/同-first.jsonへ保存し、意図した2行を実際に選ぶ[ac]へ訂正した。10秒期限と比較項目は維持する。
- Native追加3観測は複数アドレス1,2rでundo/redoの2差を検出した。probe初回はdriverの必須commands未指定によるobserver誤りを保持し、runtime結果は同-multi-read.jsonへ保存した。新multi-read-redは05:29:46Z returncode101。Read要求のstartを最初のアドレス行、endを挿入先アドレスとして別々に保持し、保存cursor/undo範囲/挿入位置を分けた。multi-read-firstはCore/Engine/Ex全testで05:31:10Z成功。
- r!!のscript先頭bangを二重に消費する反例はhistory-redで05:26:30Z returncode101、修正後05:26:38Z成功。さらにRead I/O失敗のcursor復元とWriteの子起動前operation markを新2先行testで固定し、失敗ログとbuffer_mut未存在のcompile誤りを保持して訂正した。failure-secondは05:28:11Z成功。
- 05:28のfinal-checks/全targets build/比較を重ねたため、freeze後にmain/Ex等の5バイナリのhashが変わった。mtimeは28:46/47でchecks末尾のbuildだった。新8PTY、旧9443、旧Native/PTYとundo回帰は実行結果を保持するが、同一バイナリの最新版正式gateとは主張しない。verified-checksを終えてから全targetsをbuildし、再freeze後にすべて正式比較を再実行する。source/binaries inventoryの旧版は同-before-multirange-source.json/同-binaries.jsonへ保持する。

- verified-checksは05:32:36Zに1257 Rust/ignore0・fmt/clippy/workspace全feature test/build/生成器/sh-nを通過、33:01Zの全targets build後にsource450/11バイナリを固定した。新8PTY/旧PTY/9443/旧NativeとRegex回帰は成功。verified-nativeは75中3差を検出して05:34:30Z returncode1、global writeのcursorだけ異なった。
- Native global Writeの追加PTYは、2child後に1ACK、Rootは1child毎ACKを確認。最初のprobeはRootの差分描画を連続aaaとして待つobserver誤りも保持し、ANSI除去後の同-global-ack.jsonで差を確定した。new global-ack-redは05:37:08Z returncode1。Rootのmainでglobal終了までWriteのACKを延期し、同reader/Terminal cooked scope/親signal保護で一度だけ回答を読む。global-ack-firstは05:38:07Z returncode0、新8組と追加global1組で全stdio/保存/termios復元・2child後1ACK一致。Native全状態比較の回答も実PTY根拠に1へ訂正し、比較項目と10秒期限は保つ。
- 最新Regex fuzz/session7396は05:34:51Z returncode0、1801秒/4,310,119回/artifact0/lock不変で完走。同じhandleをterminalまで追跡した。Ex1801秒/41,044,596回と共に、現targetと実際のparse呼出経路のhash一致を同-shell-io-parser-fuzz-proof.jsonへ記録。Regex全src/Core lib・composing、Ex lib・range/Engine search_patternを照合し、今回のCore undo/Engine shell・undo/Ex executor差は純粋parserの経路外と明記した。パーサfuzzチェックを[x]へ戻したが、runtime fuzzとは扱わない。
- チャットの1258 Rustは誤記で、正式集計は1257/ignore0と訂正した。ACK修正後はcomplete-checks→全targets build→再freeze→全正式比較を順に行う。これ以前のphaseの成功と最新版を混ぜない。

- 旧write !catの未保存条件も監査で確認し、同じeditor()=abcへiX/Escと同じ入力を残して、完了後もmodified/undo/本文が保たれるassertを既存testへ追加した。preserve-dirty-checksは05:44:57Zに1257 Rust/ignore0・fmt/clippy/workspace全feature test/build/生成器/sh-nで成功。
- この再checksも進行中の比較と重なり、test sourceだけの変更でも6バイナリのhashが切り替わった。検証中のbuildを許した判断は誤りで、complete-*の長い回帰は最新版固定gateと扱わない。最後のrelease-component-buildは05:45:57Z returncode0、46:32Zの比較開始前にsource450/12バイナリを同-release-component-source.json/同-binaries.jsonへ再固定した。以後は全正式比較がterminalになるまでcargo build/test/fmtとruntime/script変更を行わない。
- 現正式runはrelease-component-native/session22855、old-native/85028、pty/78000、old-pty/15566、bytes/65164、regression/32744、regex/31124。過去regressionのsession38795は05:44:00Zに191undolist/809undo/969global/1288normalを成功した歴史的結果。session77056/88821も停止や再起動せず元handleでterminalまで追跡する。新しい正式gateと混ぜない。
- 次のshelltemp/shellredirのNative24観測はnext-options-probeで05:40:15Z returncode0、全元file保持。既定tempfileと4redir×Read/Write/Replace、noshelltempのpipeを比較した。noshelltempはscript grouping/ファイルredirを付けず、stderrを継承するためsrrの設定を経由しない。計画は/tmp/rust-vim-shell-io-next-options-plan.txtへ保存し、次turnの先行testと並行送受信/早期終了/undo差の根拠とする。

- 追加のNative normal-mode backend観測は同-next-backends-native.jsonへ保存中（tempfile/pipe×11変種×undo/redoの66予定）。noshelltempのRead/Writeでもchild stdin/stdoutは共にpipe、stderrだけ継承TTYだった。次計画の「未redirect側はそのまま継承」という初期予想を同-next-options-plan.txtで訂正した。Native Unix側の端末入力送信/出力転送を調べ、単なる片側pipeで代用しない。pipe modeの複数アドレスReadのundo cursorもtempfileと異なるので、次の実装はこの全状態を先行testへ含める。

- next-backends-probe/session18160は05:48:41Z returncode0、Native66全状態/undo/子stdio/元file保持を完走した。複数アドレスReadはtempfileで先頭アドレス保存、pipeで最後アドレス保存のundo差が確定した。
- next-bytes-probeは05:50:31Z returncode0、tempfile/pipe×Read/Replace×7byte列の28実保存を同-next-bytes-native.jsonへ保持した。pipeはBOMを本文へ残し、FFを原byteのまま保存する。CRLFのCRは両経路で除去され、初期の「pipeはCRLF正規化しない」という推測とチャット説明を訂正した。append_ga_lineを含めて次実装の根拠にする。Root比較へ振り替えず、今回の正式75/9成功と分ける。
- 構造監査の初回は、同じ0rのキーを持つ空/1行/通常bufferを入力本文なしでindex化して衝突した。元auditを/tmp/rust-vim-audit-shell-io-first.pyへ残し、元30観測の通常本文もkeyへ含めて監査側を訂正した。実Native30の期待・テスト・実装は変えず、構造監査は正式長回帰待ちで成功した。

- 最終release-component-*は最終build後の同じsource450/12バイナリのまま完走した。Native/session22855は05:47:50Z returncode0、75全状態/5履歴field/元file/子inputが一致。新9PTY/session78000は05:46:39Z、旧PTY/session15566は05:47:06Z、9443文字列/session65164は05:46:53Zに全てreturncode0。旧Native/session85028は05:49:23Zに179/468argv/36edit/90実I/O/6bar/4macro-globalと元225/88/25shell/30filter/36edit/42scopedを成功した。
- Regex/session31124は05:48:04Z returncode0、162基本/12030制御文字/2049語境界/24192過長検索を成功。長回帰/session32744は06:01:35Z returncode0、191undolist/809undo/969global/1288normalが全状態/元file bytesで一致した。過去runのsession77056は05:48:17Z、88821は05:54:13Zにreturncode0で完走し、歴史的結果として分けた。全handleをterminalまで追跡し、現在の保留processはない。
- /tmp/rust-vim-audit-shell-io.pyはPASSED_SHELL_READ_WRITE_COMPONENT_GATES、同-shell-io-audit.jsonへ保存した。1257 Rust/ignore0、新75/9と元Native30の入力・全期待、9443/468/90と旧回帰、元test本文（write !catは同じdirty状態・入力を保持して実行/完了/本文/modified/undoのassertへ強化）、旧CIコマンド/閾値/Cargo/lock/人の確認待ち/既知差異とsource450/12バイナリのhash保持を確認した。境界検索と依存一覧は同-shell-io-engine-io.txt/同-dependencies.txt。EngineへOS実行を入れていない。
- 残件はshelltemp/shellredir、追加codec/++/UI/先読み入力、特殊UTF8区切り・残filename context、他M3/M4/M5/最新commit cloneの全CI・リリース条件。最新性能/benchを未実行のまま以前のfc2f99dの値へ振り替えない。人の確認待ち5件、whole_ci_succeeded=false/goal_complete=false、全goal active/PARTIALを維持する。


## Shell設定とpipe（2026-11-08、実装中）

- 前turnは5b36d6f64b72ec45ae8f49bd2dc7e4617ae0eba8へシェルread/write既定tempfileをコミットした進捗あり。再開時に作業指示/現在/次/末尾とclean worktreeを再確認した。全M0-M5/最新cloneリリースgoal、質問/外部送信禁止を維持する。
- T1の形は/tmp/rust-vim-shell-settings-plan.txtへ記録した。RunFilterが所有するShellIoOptionsとRootの借用ShellIoConfigを追加し、既存APIを既定wrapperとして維持する。srrを先に接続し、続いて本物のpipe送受信・undo/byte/PTYを実装する。全goalを小さい完了条件へ置き換えない。
- Nativeのstartup shell default追加probeはshell-options-default-probeで06:05:30Z returncode0。同-shell-options-default-native.jsonにsh/custom/csh×10状態を保持した。srrは起動時に決まり、runtime set shでは変わらず、srr&も起動時既定値へ戻る。Native get_isolated_shell_nameは引用を除かず先頭空白までのpath tailを使う。
- shell-settings-ex-redは06:06:58Z returncode101、root-redは06:07:20Z returncode101のAPI先行失敗。型付きsrr/起動既定値/所有要求とRootの%s/%%を実装し、ex-firstは06:08:10Zに新2成功、root-firstは06:08:41Zに新1成功。既存parse source/targetは変更していない。
- 低レベルdriverへ任意redirect/modeとJSONファイル入力を加え、旧stdin JSON/default APIを維持した。NativeとRootに同じ継承stdin(/dev/null)を渡してstdio属性を比較する。shell-settings-native-firstは12件成功後、subshell後の%引数が構文エラーになって子が非起動となるケースでobserverがchild-stateを必須として失敗。原script/JSONを/tmp/rust-vim-shell-redirection-first-script.py/同-first.jsonへ保持した。Native/Rootともchild無しを比較し、Root前にNativeのchild-stateも削除してstale結果を使わないよう訂正した。native-secondは06:10:53Z returncode0、24全argv/stdio/出力byte/status/エラー有無が一致。
- ここからshelltempを追加し、Native66全状態/28byteと実PTY送受信へ進む。workspace正式checks/新旧全gate/最終hash固定/監査/コミットはまだ。人の確認待ち5件、全goal active/PARTIAL。

- pipe計画中のdiff確認で、新テスト名shell_options.rsが既存ファイルと衝突して上書きしていたことを検出した。新2testをconfigured_shell_io.rsへ移し、旧shell_options.rsをHEADのbyteへ完全復元してhash一致を確認した。初回red/greenは新2だけの途中証拠で、既存test維持を含む正式gateとは主張しない。以後は新規ファイルの非存在を確認して作成する。

- shell-pipe-ex-redは06:17:06Z returncode101。stmpのBool/所有要求、pipe readの最後アドレスundoと既存操作mark列保持を実装し、ex-firstは06:19:03Zに新2+先のsrr2+復元した旧shell_optionsを成功した。
- Rootにstdin/stdoutの2pipe、nonblocking pollによる並行送受信、stderr継承、早期EPIPEを有用出力の失敗としない処理を追加した。root-redは06:19:27Z失敗。root-firstは06:20:49Zに同時1MiB/早期終了/stdioの3成功、従来ファイル復号によるBOM/FF再符号化で1失敗。pipe専用の原byte処理と末尾CR除去を加え、root-secondは06:22:12Zに新4+srr1成功。既存RawInputを借り、未消費byteをInputStateへ返すcallbackをMainへ接続し、別readerを開かない。
- Native pipe入力probeはshell-pipe-input-nativeでreadlineが成功し、ICANON/ECHO/ISIGは全true、payload LFが子へ届き端末も復元した。read-allへの単独Ctrl-Dは10秒で終わらず、プロセスをkill/waitして記録した。probe scriptのexit0だけでEOF成功とは扱わない。両結果は/tmp/rust-vim-shell-pipe-input-native.json。
- Native66比較のfirst/session1208は06:25:24Z returncode1、65一致でpipeの空出力2rの'.'変更markだけ1差。全結果を同-shell-pipe-first.jsonへ保持。新empty-mark-redは06:27:05Z returncode101、本文/modifiedを保持したままpipeだけ変更markを設定する修正へ進む。新9pipePTY/session42506は06:24:54Z returncode0、全child stdin/stdout FIFO・stderrTTY、ACK/実保存/termios完全復元とglobal2child後1ACKが一致した。
- 最新workspace正式gate/新旧最終比較/監査/コミットは引き続き未完了。追加のRawInput済みtypeahead・codec/++/UI等を含むM3全体、M4/M5と最新cloneリリース条件は閉じない。

- 空pipe Readの変更mark修正後のexpanded/session44801は06:36:22Z returncode1、元66を包含する132件中6差。全て0r空出力で、Nativeは列0のまま、Rootは先頭非空白へ動いていた。tempfileにも同じ3差があった。新zero-empty-redは06:37:02Z returncode101。原132は/tmp/rust-vim-shell-pipe-expanded-first.jsonへ保持した。
- 範囲filterの両backend60件はfilter-first/session26710で06:34:20Z returncode1、pipeのundo/redo cursorだけ10差。Nativeは最後の範囲行をundo headerへ保存する。新filter-undo-redは06:36:23Z returncode101、原60全観測を同-filter-pipe-first.jsonへ保持。両差を最小修正し、既存Engine/Exの全testで再確認する。
- 新pipe物理入力PTY/session13107は06:33:55Z returncode0。Native/Rootともcooked ICANON/ECHO/ISIG、readline payload、Write中の文字破棄、Replace後のtypeahead適用、SIGINT後の部分出力保存とACK/termios復元が全4組一致した。
- byte-first/session77260は06:30:31Z returncode0、全28実保存byte/cursor/元fileが一致。設計書の既定fileencodings=utf-8,cp932,euc-jp,latin1をNativeへ明示し、readは両側2番地へ統一した別条件の比較。前turnのvanilla Native28観測は上書きも成功への振替もせず保持する。
- 境界の追加先行testはboundaries-redとexplicit-redが06:30:21/29Z returncode101。pipeの準備APIもgroup/redirを付けず、明示したsrrを初期shell既定値で上書きしないようにして、boundaries-firstは06:31:00Z成功。srr/stmpの全実装の正式workspace/CI接続/最終固定gateはまだ。

- srr/pipeの準備APIで引用付きfishをargv解除後の名前で判定していた既存のずれを追加unitで再現（fish-redは06:39:06Z returncode101）。Native get_isolated_shell_nameと同じraw先頭word/path tailで判定へ修正し、fish-firstは06:39:19Z成功。Native側もfish名の/bin/sh wrapperを引用して実測した。
- 低レベルの新matrixは元24を包含し、tempfile/pipe×通常名/引用付きfish×8redir×3modeの96へ拡張。native-expanded/session28868は06:41:42Z returncode0、実argv/stdio/byte/status/非起動とエラー有無が全一致。最初のmatrix拡張用Pythonのquote誤りはソース書込前にSyntaxErrorで止まり、単独生成scriptへ直してsyntax確認後に実行した。変更途中の失敗を完走の証拠へ使わない。
- 132と60の差を先行testで直した後、Engine/Ex全testのrange-first/session27057は06:37:32Z returncode0。現在はworkspace fmt/clippy/test/build/生成器/sh-nをshell-settings-checks-firstで実行する。CIには新96/132/60/28と9pipePTY/4入力PTYを追加し、旧コマンドは保持する。正式最終freezeは全build/checks完了後に行い、その後は検証終了までbuildやruntime/script変更を行わない。

- workspace checks-first/session40647は06:46:25Zにfmt/clippy/all-feature workspace test/build/生成器/sh-nを成功した。その後の点検で、端末readの一時Interruptedを子の失敗へ変える経路を新testで再現（read-eintr-redは06:48:36Z returncode101）。Interruptedを継続へ分け、read-eintr-firstは06:48:47Zに成功した。checks-final/session22189も06:53:28Z成功したが、後のtypeahead修正前の証拠として分ける。
- 物理入力のone-byte childへの送信が出力待ちより先行して残りを失う経路をtypeahead-redで06:55:59Z returncode101と確認した。Nativeの10ms出力待ちに合わせ、物理入力だけ1 byte毎の送信をpaceし、未消費BCを返す。bufferから送るpreset bytesは並行送信を保つ。typeahead-first/session58334は06:56:25Zに全Root6test成功。PTYにもread-one-typeaheadを追加し、全5入力PTYへ拡張した。
- 以後の正式workspaceはchecks-verifiedを用い、全buildが終わってからfreezeする。Rootの読込済み/decode済み入力の引渡し、追加codec/++/UIと全M3/M4/M5/最新cloneリリースは残る。人の確認待ち5件は増やさない。

- missing-shell追加probeは07:04:30Zに完走し、pipe Read/Replaceが全状態不一致、Writeは一致だった。Nativeのexec失敗はstatus122で空出力を適用するが、RootはspawnのIoErrorで中止していた。新先行testではENOENT/EACCESをRead/Write/Replaceで確認する。予測は修正前unwrap失敗、exec失敗だけをstatus122へ分けた後は成功。workspace checks-verifiedは07:01:39Z returncode0で完走済みだが、この追加修正前として保持する。

- complete-checksは07:08:06Z returncode0で1275 Rust/ignore0、全targets buildは07:08:18Z成功。source462/35バイナリをmetadataから固定した新Nativeは07:11:54Zに96redir/132read-write/60filter/28byte/9execを全一致した。元75全状態/9PTY、旧Native/PTY/9443byte/Regexも全てterminalで成功した。
- 新PTYは既存9pipe+物理4組まで成功し、追加one-byteのNative期待が誤りだった。原script/JSONを同-shell-settings-records-before-ackへ保持した。別probeでNativeの成功Read物理入力にもEnter待ちが現れ、Rootだけ省略する実差を確認。input-ack-redは07:10:23Z returncode1。加えて3msでstdinを開いたままの子は未読byteをNativeが先に送れるため、送信時機だけで未消費を仮定しない。stdinを明示closeする別probeで消費境界を固定し、旧観測を保持したまま新テストの条件を確定する。全旧run終了後にACK修正へ着手し、今回版の正式gateは新たに固定して再実行する。

- ACK追加だけのfirstは07:12:40Z returncode1。Nativeの未消費xが編集へ戻るとのモデルも誤りだった。straceのone-traced-probeは07:13:40Z完走し、Nativeが.xLFの3byteをread、子へdot1byteだけwrite、EOF後はxを処理せず新しい:wqの入力まで待つことを確認した。ui.cのui_inchar_undoは保存するが、再利用がFEAT_GUIで囲まれ、固定の非GUI Linux Nativeでは捨てられる。Rootの低レベルcallbackは未消費byteの返却APIを保ち、Main側でNativeと同じく破棄する。新PTYの先頭4入力/期待は保持し、第五の誤った想定だけを実Nativeのdot保持へ訂正し、全5組に実プロンプトの有無assertを追加する。10秒期限、実保存byte、child input、cooked/termios復元の比較は維持する。

- Mainのunused破棄後のinput-ack-secondは07:14:36Zにreadlineの:wqが終了せず失敗した。返したcolonをevent channelへ入れる旧方式で、残りwqが先にInputStateから取り出されたためだった。元failure/JSONを保持する。InputStateのdecoded prependとresume_after_shellで、先に完了通知、その後ACKのキー、残りの順序へ揃える。新order-redは07:15:31Z returncode101、order-firstは07:15:46Z成功。元のraw input公平性/割込テストは保持する。
- input-ack-orderedは07:16:03Z returncode0、Native/Rootの全5組でプロンプト有無・子input・実保存byte・ICANON/ECHO/ISIG・termios完全復元が一致。先の「送信時機だけ」の推測はstraceで棄却済み。新しい正式checks→全targets build→source/binary固定→全比較へ進む。

- release-checks/session86994は07:16:53Z returncode0、1276 Rust/ignore0・fmt/clippy/workspace全feature test/build/生成器/sh-n成功。release-buildは07:16:58Z returncode0。source462/35実行対象を固定後、新Native/session66552は07:20:36Zに96redir/132read-write/60filter/28byte/9execを全一致した。新PTY/session94071は07:17:33Zに9pipe+5物理入力を成功。旧Native/session71276、旧PTY/22832、9443byte/41018、Regex/30305、既定75/23892・9PTY/35886、追加入力PTY/84876も全て同じhandleでterminal returncode0へ追跡した。
- 追加入力回帰はcooked9/raw input4/割込5/raw2/macro8/mapping47/silent mapping18を元の入力・期待のまま再実行した。/tmp/rust-vim-audit-shell-settings.pyは全source/binary hash、元追跡test/fuzz全体・CI旧コマンド・Cargo/lock/基準/人の確認待ち5件/既知差異を保持し、元Native66と元srr24の入力・期待が拡張行列へ包含されることも確認した。正式長回帰/session32644は191undolist/809undo/969globalを成功し、1288normalを継続中。全goal active/PARTIAL。
- 次のcodec/++予備Native30はnext-codec-probeで07:18:53Z完走し、同-shell-next-codec-native.json/同-next-codec-plan.txtへ保存。tempfileだけの一時enc/ff指定とpipeの内部byte固定、mixed CRLF/LFとbinary指定の違いを記録する。範囲filter先頭の++はEx引数ではなくshell scriptであり、未対応を一律file optionへ転用しない。今回の正式成功へ数えず、runtime/scriptは固定のまま維持する。

- 最終release-regression/session32644は07:32:17Z returncode0、191undolist/809undo/969global/1288normalが全状態/元file bytesで一致した。全正式run終了後の監査はPASSED_SHELL_SETTINGS_COMPONENT_GATES/pending=[]を同-shell-settings-audit.jsonへ保存した。初回監査は新matrix実行中の途中件数をassertして停止したため、同-first.pyを保持し、実行中はデータ監査の前で待つようにした。件数・期待・比較・閾値は変更していない。source462/35バイナリは最終build後から不変。全handle/childはterminalで、保留processはない。
- 今回のコミット範囲はsrr/stmp、pipe Read/Write/Replace、exec失敗、MainのACK/入力順序、および新Rust19/新比較とCI接続。元の全テスト本文・fuzz corpus・CIコマンド/目標・Cargo/lock・人の確認待ち5件・既知差異は維持した。性能/benchは最新版で未実行、whole_ci_succeeded=false/goal_complete=false。追加codec/++/UI/decode済みtypeahead、残filename/他M3/M4/M5/最新clone全CI・リリース条件を残し、全goal active/PARTIALを維持する。


## 一時fileformat指定（2026-11-08、実装中）

- 前turnの0a8f81f2719d9b8b8e38b662dff02eaa441f74a2は実装・正式gate・監査・コミットを伴う進捗ありと分類した。再開時に作業指示/現在/次/末尾とclean worktreeを確認。全goal M0-M5/最新cloneリリース、人の確認待ち5件、質問/外部送信禁止を維持する。
- 次の一時codec/++は共通境界を読み、まず既存FileFormatで++ffを通し、続いてenc/binary/bad/read-editを広げる順にした。T1計画/予測は/tmp/rust-vim-file-format-plan.txt。初回Native18は全verbへ!を付け、readが意図せずshellになったため元script/JSONを同-file-override-first*へ保持。correctedは07:35:21ZにNative18を再観測し、write/readのbuffer ff保持とeditの指定ff反映を確定した。
- Ex/Rootの新先行testは既存ファイルと非衝突を確認して作成。予測は未実装の型/Effect/APIまたは++拒否で失敗。MacはCR分割だけでなく本文LF/CR交換が必要なので、既定APIを保ったconfigured経路と逆変換をテストする。

- ex/root-redは07:36:43Zに未実装APIでreturncode101。firstはrv-ex productionからdev依存rv-coreを参照してcompile失敗したため、Engineの中立FileFormat再公開へ直し、Cargo依存を増やさなかった。secondは07:38:15/16ZにEx3/Root1成功。初回全targets buildはfilter-command-driverの新default field不足で07:38:37Z returncode101、従来JSON/defaultを保持して追記し、second-buildは07:38:48Z成功。
- 新84全状態matrixのvanilla Native初回は07:42:28Zに10差。全てedit後の末尾改行のない本文に対する保存byteだけで、本文/cursor/全register/mark・履歴・file optionsは一致した。設計書は最終行の改行の有無を保持すると明記し、既存codec/euc-jp/overlong比較もNative nofixeolを用いている。元84と原scriptを同-file-format-vanilla*へ保持し、新matrixに同じ設計条件を明示する。unix/dos/mac×edit/writeの6件でNative既定の改行補完とnofixeol/Rootの原byte保持を両方固定する別scriptを追加し、設計由来の差だけを既知の差異へ記録した。実装困難を理由にした差ではなく、byte比較のスキップもしない。

- 非同期filename/複数++ffの最後指定/無効値の追加Ex2も含めたexpandedは07:43:14Z成功。crates-first/session13178は07:43:53Z returncode0、変更したEngine/Ex/Rootの全featureテストを成功した。EOF差固定6は07:43:39Z成功。conditioned84はdebugの途中確認で、並行したcargo testによりexampleの再リンクがあり得るため、正式固定版gateとは扱わない。最終checksと全targets buildを終えた後、freezeして同じ比較を再実行する。純粋Regex/Ex parserの証拠scope hashは現在も全て一致し、実行処理の変更と混同しない。

- conditioned84の初回/session39124は07:45:43Zに1差。元の10 EOF差は設計条件により解消し、残りはtempfile shell-read macのundo/redoだけだった。元matrixにはShellFilterPost barrierがなく、子実行中に後続Ctrl-Rをcooked端末へ送れてしまう。既存shell差分と同じ完了barrierを足し、入力/期待/比較/10秒期限は維持する。元84/scriptを同-file-format-before-barrier*へ保持して再検証する。

- Native barrier追加後/session14992は07:48:43Zに全84成功。初回complete-checks/session92919は07:49:40Zに新barテストで失敗した。fixtureのLoaded.meta=Noneは既存finish_readが「存在しないfile」として正しく拒否する入力で、barを再開しないことが原因だった。成功fixtureへ実在metadataを入れ、元のmeta=None入力も別の失敗ケースとして残して本文保持・bar停止をassertする。テスト入力の誤りを実装変更で隠さない。正式checks/固定gateは修正後に再実行する。

- 正式前の残る追加はbar成功/失敗の2fixtureを含む新Ex7/Root1、Mainのwq ++ff=dosを含む新9PTY。CIに新84/EOF6/9PTYを追加し、旧コマンド列と既存の追跡test/fuzz本文は維持した。まだ正式freezeしておらず、checks-secondを終えてから全targets build→固定→全新旧gateを順に実行する。

- complete-checks-second/session11754は07:50:40Z returncode0、1284 Rust/ignore0・fmt/clippy/workspace全feature test/build/生成器/sh-n成功。final-buildは07:51:07Zに全features/全targetsでreturncode0。metadataから実対象35バイナリとsource469を同-file-format-frozen-source.json/同-binaries.jsonへ固定した。以後は全正式run終了までCargo build/test/fmtとruntime/script変更を行わない。
- 正式runはrelease-new/session31673（新84/EOF6/9PTY）、shell-settings/42382（元96/132/60/28/9と14PTY）、regression/81678（191/809/969/1288）、old-native/96724、old-pty/9840、9443bytes/59273、regex/2069、default-io/23885、codecs/34325（1294/17672）、original-codec/4541（65792）、file-pty/80357。すべて同じhandleでterminalまで追跡し、途中runと最終成功を混ぜない。

- 正式新gate/session31673は07:53:43Z returncode0、新84全状態/設定/履歴/実保存byte・EOF差固定6・Main9PTYが成功。元shell設定/session42382は07:55:07Z、旧Native/96724は07:54:20Z、旧PTY/9840・9443byte/59273・Regex/2069・既定75/9PTY/23885・codec65792/4541・1294/17672/34325・load/savePTY/80357も全て元handleでterminal returncode0へ追跡した。監査はWAITING_FOR_FORMAL_RUNS/pending=[regression]、全source469/35バイナリhashは不変。
- 次のforced encoding Native64はnext-encoding-probe/session64281で07:54:53Z returncode0、全rowの非ゼロ終了0/診断0。read/edit×4codec×8byte列のcodepoint・fenc/ff/eol/BOMと実保存byteを同-file-encoding-next-native.jsonへ保持し、同-next-plan.txtへ次の実装計画を残した。今回のRoot比較へ数えず、固定したruntimeを変更しない。

- 長回帰/session81678は191undolist/809undo/969globalの全状態/元file bytesを成功し、現在1288normalを実行中。/tmp/rust-vim-audit-file-format.pyはWAITING_FOR_FORMAL_RUNS/pending=[regression]。Cargo依存一覧を同-file-format-dependencies.txt、Engine OS実行境界の検索を同-engine-io.txtへ保存し、Engineは所有設定とEffectだけを扱うことを確認した。

- 最終release-regression/session81678は08:06:32Z returncode0、191undolist/809undo/969global/1288normalが全状態/元file bytesで一致。全run終了後の最終監査はPASSED_FILE_FORMAT_COMPONENT_GATES/pending=[]を同-file-format-audit.jsonへ保存した。1284 Rust/ignore0、新84/EOF差固定6/9PTYと旧codec65792/1294/17672・全シェル/filename/Regex/undo回帰、元追跡test/fuzz本文・CIコマンド・Cargo/lock/目標/人の確認待ち5件の保持を確認した。既知の差異へ加えたのは既存設計が明示するEOF保持だけで、vanilla84の元10差と双方の出力を残している。source469/35バイナリは最終build後から不変、保留processはない。
- 今回は++ff/++fileformatと要求の所有境界を実装し、enc/binary/bad/read-editや追加UI/decoded typeahead・残filenameを完了へ振り替えない。最新版性能/bench・全体CI・M3全体/M4/M5/最新commit cloneリリース条件は未達。whole_ci_succeeded=false/goal_complete=false、人の確認待ち5件、全goal active/PARTIALを維持する。


## 一時encoding指定（2026-11-08、当該入出力経路は検証済み）

- 前turnは6e27cf4e88e68d6ba059d7bad254f7d461655950へ++ffを実装・正式検証・監査・コミットした進捗あり。再開時に作業指示/現在/次/末尾とclean worktreeを確認した。全M0-M5/最新cloneリリースgoal、人の確認待ち5件、質問/外部送信禁止を維持する。
- 先のNative64に加え、通常:w/強制:w!×同名/別名×4codecの16を08:08:35Z、charset別名16を08:09:56Z、forcedUTF8追加境界10を08:10:41Zに完走した。各JSONは/tmp/rust-vim-forced-encoding-save-native.json、同-encoding-alias-native.json、同-file-encoding-utf8-boundaries-native.json。Nativeは3..6byte形・surrogate/範囲外u32も保持する。decoderの保存byte対応と、既存Coreの2byte以外の文字境界/表示投影の拡張は分けて進め、後者を未達として維持する。既知の差異へは移さない。
- T1計画/先行予測は/tmp/rust-vim-forced-encoding-plan.txt。新Root3/Ex2を非衝突の新規testへ作り、未実装のencoding field/reexportで失敗すると予測する。元の上書き保護を保ち、変換警告がある場合も新規の別名保存は許すNativeの区別を含める。

- 新Ex/Rootのredは08:13:07Zにreturncode101。Engine FileIoOptionsにEncodingを所有し、Exの実測済み別名、configured load/save/shellへ接続した。auto decoderは従来分岐を保ち、forced専用の単位変換をRootへ追加した。firstは08:14:00/01ZにEx2/Root3成功、全targets first-build/session50349は08:15:23Z returncode0。最初のunitコマンドのtool表示でsession番号を取り落としたが、recorderのstatus complete/returncode0/child reapとlogを確認し、再起動はしていない。
- 同名への変換警告guardは維持し、新規の別名コピーにはそのguardを持ち出さないようにした。保存backendの既存ファイル/外部変更/強制条件は維持する。既存file_format_overrideの入力・期待は保ち、新fieldのdefault補完だけを追加した。新forced codecは全1/2byte×4codec=263168をNativeへ比較中で、元65792 auto corpusを置換しない。

- forced-codec-first/session91681は08:16:43Z returncode1、263168観測を完走し30395差を保持した。UTF8/Latin1は0差、CP93212408/EUCJP17987差で、未完suffixの?追加とそれに伴うEOF/空行の差だった。Native fileio.cのiconv EINVAL/conv_restlen経路と全入力の分類から、CP932の未完lead、EUCJPの未完prefixはEOFで出力へ入らないと確定。8f A1は最初のbyteが不正で?、次A1が未完で破棄される一方、8f A2はprefix全体が未完として破棄される。単なる幅不足を全て?へ替える初期モデルを棄却した。元263168を保持して先行testと通知の論理空状態を追加する。

- suffix-redは08:20:46Z returncode101、suffix-first/session53929は08:21:44Zに新Root4成功。CP932/EUCJPの不完全suffixをNativeと同じく出力へ足さず警告は保つ。Decodedの論理空状態とFileLoadedConfigured通知を追加し、物理FileMetaのlen/mtimeを改変せずRootからEngineへ渡す。既存Loaded/FileLoaded/load_file/load_file_configured APIは維持し、新configured-state helperをMain/driverへ接続する。元の空byte/BOM/改行だけの1行と変換後0行を混同しない。

- logical-empty-firstは08:22:55Zに新Root5成功、second-build/session8000は08:23:04Z returncode0。新FileLoadedConfiguredは既存FileLoadedを保った別通知で、論理空stateをOptional引数としてfinish_load/readへ渡す。Core Loaded/物理FileMetaの型を変えず、configured-state loaderをMain/ex/codec driverへ接続した。元263168の入力・期待は維持してforced-codec-second/session85916を実行中。

- file-encoding-native-first/session75887は08:27:28Zに8番目のNative edit/undoケースで保存fileがなく停止。元script/JSONを同-file-encoding-clock1000*へ保持した。Enter待ちとの初期仮説は、mode-probe/undo-probeの実PTY raw出力で棄却した（Press ENTERなし）。Native change.c:change_warningはreadonly警告でui_delay(1002, TRUE)を呼び、送信済み後続打鍵を捨てる。test_settime(1)だけはこの遅延を無効にする公式testing分岐があるため、新しい状態比較のNative/Rootの両fake clockを1へ揃える。入力・状態/byte/履歴の比較・件数388・期限は維持し、readonly警告の実端末タイミングはUI残件として保持する。旧の全コーパス/clock1000を変更しない。

- forced-codec-second/session85916は08:23:54Zに263168全本文/原byte/encoding/format/EOF/BOMで一致。empty-shell-redは08:25:41Z returncode101、修正後empty-shell-firstは08:26:23ZにRoot6成功。復号後0行のtempfile出力をNoneにし、LF一つのSome(empty)と分ける。UTF8 BOM-onlyとCP932未完prefixが対象。third-build/session10545は08:26:27Z成功。
- clock1の途中比較は保存byte/options/履歴が一致するoverlong2byteの本文dumpだけ4差を検出した。Coreは既存のByteText.buffer_text/行境界でNative文字値を扱うが、ex-driverは内部Buffer.textをそのまま出していた。旧driver出力は保ち、observe_native_textの明示フラグで既存の観測APIへ接続する。既知の不正observerを直すため、実PID/CWD/cmdlineを確認してchild1543933へSIGINTし、Native helperのfinallyでkill/waitまで行った。理由は同-file-encoding-observer-superseded.json、途中結果/scriptは同-internal-text*へ保持。タイムアウトによる再起動ではない。元388の入力・期待・比較は維持し、修正後全件を再実行する。

- Native/Root新11PTYのfirst/session40300は08:40:12Zにcopy後の終了で失敗。fixtureがMVP外の:qa!を使い、Rootは未対応診断を正しく出していた。元script/途中JSONを同-file-encoding-pty-qa-first*へ保持し、同じ1window/未変更bufferを既存MVPの:q!で終了するfixtureへ訂正する。copyの通常保存・元byte保護・比較・10秒期限は保つ。runtimeは変更しない。

- pty-second/session57213は08:42:17ZにMain11組のactual bytes/child input/termios完全復元を成功した。copyは通常保存して元file保持、bad-edit/empty-editはforceで置換結果/0byteを保存、shellはtempfileとpipeで異なる実byteを確認した。新save-firstは08:45:15Zに同名/別名×通常/強制×4codecの16を成功。forced-utf8-bytes-firstは08:46:31Zに追加10形式の実load/saveとfile metadataを成功し、Core表示/非標準unitの残件を範囲外扱いせず維持する。
- CIに新263168/388/16/10/11PTYを追加し、元コマンド列を保持する。正式checksとfreezeはまだで、debug388の終了後に変更crate全test・fmt/clippy/workspace全feature test/build・全targets buildを終えて固定する。

- file-encoding-native-observed/session31733は08:48:49Z returncode0、新388の本文/全register・mark/cursor/設定/履歴/実file bytes/child inputが全一致した。readonly遅延を無効化した両test clock1、native本文観測flagを明示し、元clock1000と内部dumpの失敗資料は別に保持する。現在から変更crate全testとworkspace fmt/clippy/test/buildへ進む。まだ正式freezeしておらず、このdebug結果を固定版の最終成功へ数えない。

- complete-checks/session3759は08:49:29Zに旧execution testの未対応++enc入力で失敗した。これは実装により保存要求を出せるようになった同じ入力なので、旧のdirty editor()・`:write ++enc=utf-8 file`を保持し、path/force/encoding/snapshot/undo/modifiedと成功・失敗完了までassertするケースへ昇格する。元の他の拒否ケースと全assertは保ち、入力の削除や許容化で通さない。既存test保持監査ではこの昇格部分だけを旧入力との包含/強化として個別確認する。

- checks-secondは08:51:22Zに昇格testのhelper requestと既存pattern binding requestの名前衝突でcompile失敗した。既存のpatternを変えず、新しい呼出だけself::requestへ明示して直す。変更したのはtest helper解決で、runtime/入力/期待は変えない。

- complete-checks-third/session20034は08:52:46Z returncode0、1292 Rust/ignore0・変更Engine/Ex/Root全feature test・fmt/clippy/workspace全feature test/build/生成器/sh-n成功。final-buildは08:53:29Zに全features/全targetsでreturncode0。metadataからsource477/35バイナリを同-forced-encoding-frozen-source.json/同-binaries.jsonへ固定し、以後全正式run終了までCargo build/test/fmtとruntime/script変更をしない。
- 正式runはrelease-states/60127（388）、new-bytes/78035（263168/16/10/11PTY）、regression/50151、old-native/81545、old-formats/9900（元84/EOF6/9PTY）、shell-settings/95049（元96/132/60/28/9と14PTY）、old-pty/12715、9443bytes/33982、regex/74180、default-io/36756（元75/9PTY）、old-codecs/92200（65792/1294/17672/load-savePTY）。全handleを元のままterminalまで追跡する。
- new-bytes/78035は08:54:49Z、old-pty/12715は08:55:09Z、9443bytes/33982は08:54:56Z、old-codecs/92200は08:55:03Zに全てreturncode0で完走。同じ固定版での正式成功として保持する。

- 正式old-formats/9900は08:56:47Z、old-native/81545は08:56:52Z、shell-settings/95049は08:58:12Z、regex/74180は08:56:05Z、default-io/36756は08:56:00Zにreturncode0を確認した。再起動せず元recorderの終了を追跡した。依存一覧を同-forced-encoding-dependencies.txtへ保存し、EngineのOS関連参照は既存ExitStatus型だけで、FS/process実行を持ち込んでいない。

- 固定版を変更しない次項目の切り分けとして、同-next-native-units.py/JSONのNative64と同-next-root-units.py/同-next-units-comparison.jsonを/tmpへ保存した。8種×移動/削除/置換/yank-put/大小変換/Visualの8操作で、全process exit0、保存byte/cursorの50差を確認した。3〜6byteは一文字削除でも後続byteが残る。2byteの既存経路でもgg0l~後cursorに1差があり、次のCore/変換課題へ含める。今回263168/388等の合格へ混ぜず、元64入力と双方出力を保持し、既知の差異へは移さない。

- 正式states/session60127は09:05:40Z returncode0、新388全状態/全register・mark/cursor/設定/履歴/実file bytes/child inputが全一致した。外部監査同-audit-forced-encoding.pyはWAITING_FOR_FORMAL_RUNS/pending=[regression]で、旧test/fuzz/script/CI基準・目標・人の確認待ち5件・既知の差異不変とsource477/35バイナリのhash保持を確認した。残る長回帰を同じsession50151で完走まで追う。

- 最後の正式regression/session50151は09:09:07Z returncode0、191undolist/809undo/969global/1288normalの全状態/元file bytesが一致した。全run終了後の最終監査はPASSED_FORCED_ENCODING_COMPONENT_GATES/pending=[]を同-forced-encoding-audit.jsonへ保存した。1292 Rust/ignore0、新263168/388/16/UTF8 byte10/11PTY、旧FF84/EOF6/9PTY・shell/filename/Regex/codec65792/1294/17672を成功。source477/35バイナリhash不変、元test/fuzz/script/CI/目標/人の確認待ち5件と既知の差異の不変を確認した。旧拒否ケースの同じ++enc入力は成功/失敗完了と要求/本文/undo/modifiedをassertするケースへ昇格し、元の他入力と全assertを保持した。
- 本項目は一時encoding入出力経路だけの完了。次のCore非標準unit/非スカラー表示/検索、2byte大小変換後cursor、readonly警告入力遅延、残る++/codec/filename/UI/typeahead、M3/M4/M5/最新commit clone全CI・リリースは未達。今回版の性能/benchは実行しておらず以前版の数値を転用しない。whole_ci_succeeded=false/goal_complete=false、全goal active/PARTIALを維持する。


## Native UTF8文字単位（2026-11-08、境界・表示の検証完了）

- 前turnの9cf5f99は++encの正式gate/監査を通過してコミットし、今回開始時はcleanだった。前turn分類は進捗あり。作業指示/現在/次/末尾を再読し、全M0-M5/最新cloneのgoalと人の確認待ち5件を維持する。
- 計画は/tmp/rust-vim-native-units-plan.txt。前のNative64/Root64で3〜6byteの一文字削除が後続byteを残す差を再確認した。CoreのBoundaryLine/char_indicesはC0/C1の2byteと固定3byte縮小だけを扱っていた。Core先行4testは09:12:01Z returncode101で全失敗、原byte位置から完全2〜6byte形のu32値/格納長を読むhelperと可変長の疎な座標写像へ拡張し、09:12:38Zに全4成功した。原ropeと保存byteは正規化しない。
- 新motion5440初回は09:13:50Zに169差を保持した。元script/全結果を同-native-units-motion-normal-first.py/.jsonへ保存。Native normal!は終端のl失敗で残りhを中止するがRootのEvent::Keyは継続するため、同じ5440入力/期待比較をNative feedkeys xtの逐次打鍵へ揃える。fixtureの違い以外にもC1制御文字+合成、3〜6byte NULのput cursor、単語分類に未接続があり、Core/Engine put/wordへ接続した。Core追加C1testを含む5件は09:15:54Z成功。
- 前の2byte gg0l~差はCore原因と確定していなかった。parserを読むと~自体が現在MVP外で、文字変換後cursorの修正と称して扱わず、未対応Normal機能の記録へ訂正する。
- 新view2295の初回は09:13:59ZにNative screenstringが非スカラーu32を不正UTF8としてJSONへ出すためUnicodeDecodeErrorとなった。元scriptは同-native-units-view-first.pyへ保持し、新しい数値codepointセル観測を同-native-units-view-codepoints.pyへ分ける。入力/比較を減らさず、表示/幅/検索はまだ未完了。新motionの逐次打鍵版とCore全suiteを検証中。

- 逐次打鍵motion-second/session24424は09:17:12Z returncode0で全5440の原byte/cursor/register/typeが一致。Core全suite/session1484は09:17:34Z returncode0。view先行testは09:18:59Zに未実装Cell fieldでreturncode101、接続後は09:19:57Z成功。幅/表示をNative値へ一般化し、サロゲート等のhex表示と上限外u32の1セル/正規形4〜6byte送信を実装した。端末出力は元の保存/レジスタbyteを正規化しない。
- view-codepoints初回/session98410は09:17:11Zに全2295観測/1899差を保持した。接続後のsecond/session1000は09:21:02Zに36差で、全てFrameの<80>/<ffff>を一つの複数幅セルとする格納表現を観測側が分解せず、Nativeの1桁1セルと比べていた。body/screen cursorは一致。元結果を同-native-units-view-frame-observer-first.jsonへ保持し、--native-codepoints観測で複数ASCIIのセルを展開する。既定のvt100観測は変えない。third/session81327は09:22:19Zに全2295のu32セル/本文cursor/画面cursorが一致し、増分/全面出力も一致した。
- TUI先頭u32のcanonical byte/合成suffix/差分描画testは09:20:47Z成功。新Main PTY first/session82392は09:22:30ZにRootの起動画面待ちで失敗した。ANSIが各セルの間へ入るためraw traceに連続baseがなく、元script/Native最初の行を同-native-units-main-unparsed-first.py/.jsonへ保持した。同じ入力/10秒期限でANSIを除く画面文字観測へ直し、second/session3052は09:23:05Z returncode0で16組のglyph実byte/全単位削除/保存byte/termios復元が一致した。タイムアウトによるruntime再起動ではなく、新fixtureの観測を修正している。
- CIに新5440/2295/16PTYを追加し、旧6920/10371/263168/388等を保持する。complete-checks/session1362で変更Core/Engine/View/TUI/Rootの全featureテストからfmt/clippy/workspace全feature test/buildへ進める。まだ正式freezeではない。

- complete-checks/session1362は09:24:22Zにclippy sliced_string_as_bytesでreturncode1となった。抑制せずbyte sliceへ直し、second/session83661は09:26:14Zに変更5crate全feature test・fmt/clippy/workspace1299 Rust/ignore0・build/生成器/sh-nを成功した。
- 境界cacheの新しいC1走査の性能を疑い、release-first/session46572を09:27:14Zに完了して同じ100MB Unicodeの入力2サンプルを診断した。first/session25320は42.237/42.463msで16ms目標を超えた。原因は毎編集後の全Unicode文字走査。C1の正規UTF8は必ずC2で始まるため、C2を含まないchunkをslice containsで高速に飛ばす。release-second/session70930は09:28:16Z成功、同じ診断/session18183は09:28:32Zに最大11.287ms。後者はCargo開始と短く重なった参考値で、2サンプルを正式性能gateへ数えない。正式版は最終全targets/bench no-run後に固定し、他の負荷を止めて全10指標×100サンプルとCriterionを実行する。
- Core lib/composingとRegex全source・Ex parser純粋呼出経路のhashは以前の1801秒proofと一致し、今回のbyte_text/lineとEngine/View/TUI変更をruntime fuzz成功へ振り替えない。既存parser証拠のscopeは保持する。

- final-builds/session5497は09:29:51Z returncode0。C2高速skip修正後に変更5crate・workspace1299 Rust/ignore0・fmt/clippy/build/生成器/sh-n、全features全targets buildとrelease Criterion no-runが全て成功した。source483を固定し、以後正式run終了までCargo build/test/fmt・runtime/script編集をしない。
- freezeの外部metadata helperはdebug/release両方のperformance artifactを拾いselector assertで停止したが、shellの後続でperformance/session96880が既に始まっていた。release pathに絞って同じ実行の前半に35debug+release Main+Criterionの37hashを固定した。全binaryのmtimeがrun開始より前で、最終build後のCargo/ソース変更がないことも確認。source483 manifestは開始前に保存済み。経緯は同-native-units-freeze-metadata-note.jsonへ保持し、runを再起動しない。開始後に作ったbinary manifestを開始前と称さない。

- 固定版の正式性能/session96880は09:32:01Z returncode1。100sample×10指標を完走し9指標は成功したが、long-line/end入力p99 18.634msで16msを超えた。原全結果は同-native-units-performance-first-failed.json、初版manifestも同-frozen-*-first.jsonへ保持した。Criterionへ進まず終了した元handleをterminalへ追跡し、他の正式回帰はまだ開始していない。単純な再測定はしない。
- C2 skip後も編集のたびに100MBを走査する構造が残っていたため、Buffer/SnapshotへリテラルC1の疎な位置集合を共有し、Editで削除/移動/追加する方式へ変更した。原byteと混同せず、from_snapshot/select_lines、undo/redoでも位置を保持する。既存C1testと先行snapshot/編集/履歴testはindex-beforeで09:34:01Zに6件成功し、実装後index-first/session96150も09:34:24Zに6件成功。期待は変えない。
- Core lib.rsが今回変わるため、従来のRegex parser scope hashは現在版の証拠に転用せず、parser fuzzチェックを一時再開した。Exの純粋parser経路はhash一致のまま。新Regex ASan targetを先にbuildし、最終freeze/隔離性能の終了後に同binaryを直接1800秒以上実行し、Cargo buildを正式runへ混ぜない。まだgoal/PARTIAL、人の確認待ち5件を維持する。

- index版final-builds-second/session84949は09:37:31Z returncode0、1300 Rust/ignore0・変更5crate全test・fmt/clippy/workspace test/build・全targets/release/Criterion no-runと新Regex ASan targetを成功した。fuzz/Cargo.lock hashも不変。09:38台にsource483/38バイナリを新manifestへ固定し、performance-second/session62737を開始した。今回は全manifestを開始前に保存し、初版のmetadata選択エラー/性能失敗は別に保持する。正式性能の予測は「位置索引により全10指標×100sampleが閾値内」、未達なら繰り返し測定だけで通さず原因を診断する。

- performance-second/session62737の100sample×全10指標は09:40台に全て成功した。起動p99 2.781ms、100MB openのp99は237.120/255.114/268.276ms、入力p99はascii始0.359/末0.242・Unicode始0.260/末0.166・長行始0.976/末0.407ms。open/起動ゲートはmaxを使うため、最終JSONのmaxも監査する。今回値は位置索引後の固定版の実測で、先の18.634ms失敗資料は別に保持。現在は同helper内のCriterionを直接実行中であり、まだ元handleがterminalではない。

- 正式performance-second/session62737は09:43:17Z returncode0。全10指標×100sampleの性能gateと、事前buildしたCriterion実行ファイルの10指標を直接実行して成功した。新しい全10 estimates.jsonのmtime/hashを同-native-units-bench-proof.jsonへ保存した。最新commit cloneでのcargo bench条件をこれで完了とは扱わない。
- 正式比較を09:43台に開始した。new/7260（5440/2295/16PTY）、old-units/68959（元6920/10371/3920/Visual case）、encoding/11300（263168/388/16/10/11PTY）、formats/52993（84/EOF6/9PTY）、shell-settings/70067、codecs/53569（65792/1294/17672/load-savePTY）、default-io/67359、old-native/17950、old-pty/71194、9443bytes/41747、regex/30765、regression/38387（191/809/969/1288）、m2/63665（手書き/mark/register/Visual等）、pty/62856、generated-m2/97563（元固定seed10000）、parser-fuzz/87686（新ASan Regex1800秒以上）。以後source483/38バイナリのhashを維持し、全handleをterminalまで追う。性能終了前のCPU競合を避け、元失敗のコーパス/入力/比較/期限は維持する。

- 正式new/session7260は09:44:58Z returncode0、5440原byte/cursor/register、2295u32セル/画面cursor、16Main実PTYを成功した。元codec/session53569は09:44:40Z、9443bytes/session41747は09:44:33Z、old-pty/session71194は09:44:43Zにreturncode0へ追跡。
- shell-settings/session70067は09:44:14ZにNativeがstateを残さず終了し、96の途中でFileNotFoundErrorとなった。Root比較前なので成功に数えない。途中JSONを同-native-units-shell-redirection-first-partial.jsonへ保持し、Native -V1採取の診断/session64489は09:45:56Zに全96成功/全Native exit0だった。DISPLAY/SESSION_MANAGERが設定されていることと、NativeがXSMP save-yourself要求を処理することを確認した。元失敗の直接の原因はまだ未確定で、GUI外乱の可能性と区別する。terminal-only条件へSESSION_MANAGER/DISPLAYを空にした同じ全scriptのshell-settings-second/session87177を開始した。入力/期待/比較/期限を変えず、Native GUI接続だけを外す。
- generated-m2/session97563は09:45:57Z returncode1。固定seedのcase783、矩形register日x\nq/幅3を3Gから2pした後の]だけがNative[4,7]/Root[4,5]となった。本文/cursor/registerは一致。元10000入力とcase/minimized-00783.jsonを保持し、コーパスを減らさない。Native register.cは実書込で省略した末尾paddingもtotlenへ数えてop_endを設定している。
- 元checkout/source483/38バイナリを固定したまま、/tmp/rust-vim-native-units-base-checkoutと専用base-targetで9cf5f99のEngine driverをbuildした。09:50:57Zのbase-reproは同じNative[4,7]/base[4,5]を再現し、今回より前の不具合と確定した。旧「Cargo禁止」は元の固定checkout/targetへの混入を防ぐ規則として維持し、別checkout/専用targetで候補を検証する作業へ明示的に分ける。元ソース/実行ファイルを変更したことにはしない。
- /tmp/rust-vim-native-units-block-candidateは現在の未コミット版の写しにblock_put.rs修正とblock_tail_mark.rsだけを追加した。targetは専用/tmp/rust-vim-native-units-candidate-targetへのlink。先行testは09:52:05ZにPos{line:1,byte:4}対期待6で失敗し、実際には省略した最後のpaddingもop_endへ加える最小修正で09:53:31Zに成功。候補のCore/Regex sourceはASan実行中の元checkoutとbyte一致し、元483/38のhashも不変と確認した。候補blockソース/testは同-native-units-candidate-block-frozen.jsonへ固定し、candidate-generated-m2/session14955で同じ元10000を最初から比較している。
- 元の全run（特にRegex parser/session87686）はそのまま追跡する。候補修正は元の正式run終了後に取り込み、変更crate/workspace/新しい最終build・性能/必要な比較と最終監査を行う。元M2失敗を既知の差異や人の確認待ちへ移さず、全goal active/PARTIALを維持する。

- shell-settings-second/session87177は09:54:34Z returncode0で全96/132/60/28/9と元14PTYを成功した。元Native欠落の直接原因は未確定として残し、XSMP要求を受けた診断とheadless条件での成功を区別する。
- M2通過条件のチェックも最新case783の既存差により一時再開した。Corpus/seed/下限/既存期待は変えず、候補の元10000比較が完走するまで完了へ戻さない。

- 元の正式old-units/session68959は09:55:11Zに元6920/10371/3920/Visual caseを成功、encoding/session11300は09:56:39Zに263168/388/16/10/11PTYを成功した。長回帰/session38387も09:59:14Zに191undolist/809undo/969global/1288normalの全状態/元file bytesで一致した。default-io/67359、formats/52993、old-native/17950、regex/30765、pty/62856も元handleでterminal returncode0へ追跡した。
- 候補block matrix/session25262は09:58:57Zに192件（短行/既存行/新行/Unicode/tab/複数count/p/P/undo-redo）の全状態/marks/registerを成功。candidate-generated-m2/session14955は現在2700まで一致。元m2/session63665は2671手書き+78mark+36prepared+853block/register+480special-register+意図的grapheme差2を完走し、続くrepeat等を実行中。まだ全m2 group/ASan/候補10000はterminalではない。
- 次のNFA課題の切り分けを/tmpだけで行い、regex-next-probe/session75645は10:00:18Zに全12750観測を完走し1923差を保持した。元24192を置き換えず、3〜6byte/u32のdot/反復/負class/lookahead/backref/word境界/複数行の追加Corpus。3byte NULへNative '.'は不一致、Rootは先頭E0だけを消費する等、固定2byte readerの未接続を実測した。全結果は同-native-utf8-regex-next-differential.json、script/計画は同-native-units-regex-next-probe.py/同-regex-next-plan.txt。今回の基本編集/画面成功を検索対応へ拡大せず、必須残件として保持する。

- 旧m2 groupは10:15:28Zに意図して中断した。元の2671+78+36+853+480+指定差2とrepeat2943は成功済みだが、生成case783の既存欠陥を持つ旧snapshotでmacro以降を続けず、修正版へ切り替える。実際のleaf script/CWD/PIDを確認しSIGINTし、Native helperのfinallyがkill/waitする経路を通り、元session63665はreturncode1でterminalへ追跡した。理由は同-native-units-original-m2-superseded.json。中止部分を完走/合格と称さず、元Script/Corpus/CI全コマンドと最終最新clone全CIの条件は維持する。
- ASan parser/session87686は10:14:08Z returncode0、1801秒/5,104,636回/artifact0/source不変/lock不変で完走した。新ScopeはCore/Regex全sourceを含め、Exの1801秒/41,044,596回の純粋parser hashも維持。結果を同-native-units-parser-fuzz-proof.jsonへまとめ、parserチェックを完了へ戻した。runtime fuzzではない。
- 古いblock末尾単体testは生markを実挿入末尾だと期待していたため、新fixと2箇所で衝突した。独立したNative7入力/session81093を10:09:11Zに完走し、生markが[2,11]/[2,9]でもジャンプは旧期待[2,9]/[2,7]へ整列し、生markは変わらないと確認した。7入力・旧期待の実位置・start/changeのassertは保持してjump検証へ使い、Raw Native末尾とjump後不変も追加する。期待削除/範囲緩和ではなく同じ入力のNative contractを強化した。
- 独立block-only checkoutのchecks-second/session4130は10:13:31Zにfmt/clippy/workspace1293/ignore0/buildを成功。候補generator/session14955は10:16:28Zに元固定seed10000全てを一致した。runtime Scope/deps/driver/Corpusが現在本体とbyte一致する証拠を同-native-units-candidate-generated-proof.jsonへ保存した。
- 元全runがterminalであることとsource483/38binary hash不変を確認して同-native-units-initial-source.tar.gzを保存し、block_put修正/新regression/旧test強化を本体へ取り込んだ。CIは旧コマンド列を保持してDISPLAY/SESSION_MANAGERをunsetし、Native terminal比較が外部GUIのXSMPへ接続しないようにする。
- combined-final-builds/session27343は10:18:13Zに変更経路外の既存quoted_expansion_reads_and_removes_its_temporary_outputがNoneとなり失敗。関連実装/test/期待は変えず、単独10:21:07Zと全25 filename pathsのprocess trace付き10:23:06Zは成功し再現しなかった。診断にEAGAIN/ETXTBSY/EMFILE/ENOMEM等はなく、元の失敗原因は未確定として残す。タイムアウト緩和/ignore/retry実装は加えない。
- combined-final-builds-second/session83495は10:24:38Z returncode0、1301 Rust/ignore0・変更5crate全test・fmt/clippy/workspace test/build/全targets/release/Criterion no-runが成功した。Core/Regex sourceは完走済みASan proofと同一。最新source484/38binaryを同-native-units-combined-frozen-*.jsonへ固定し、以後全combined正式run終了まで本体へのCargo/build/test/fmt/runtime/script変更を禁止する。combined-performance/session5462から始め、終了後に新旧比較と最新の手書き全Corpusを走らせて最終監査する。

- 最終combined-performance/session5462は10:30:59Z returncode0で全10指標×100sampleとCriterion10指標を成功。起動max3.175/p99 2.717ms、100MB open maxはascii249.259/Unicode272.374/長行260.601ms。入力p99はascii始0.334/末0.368・Unicode始0.234/末0.211・長行始0.661/末0.402msで、最悪0.661ms。今回の修正後固定版の値として記録し、初版18.634ms失敗と区別する。最新commit cloneでの全CI/cargo bench/拡張有無をこれで完了とはしない。
- combined正式runはnew/23427、old-units/8812、encoding/1173、formats/33712、shell-settings/15430、codecs/1291、default-io/46823、old-native/77059、old-pty/28400、bytes/92650、regex/6698、regression/23975、handwritten/48387、repeat/25321、pty/48022、marks/27934。全handleをterminal returncode0へ追跡した。newは10:33:52Z、old-unitsは10:44:11Z、encodingは10:45:35Z、repeat2943は10:46:05Z、191/809/969/1288は10:47:27Z、手書き2671+78mark+36prepared+853block+480special+指定差2は10:48:19Zに完了した。
- 最終監査同-audit-native-units-combined.pyはPASSED_NATIVE_UTF8_UNITS_COMPONENT_GATES/pending=[]。旧testの7入力/旧jump位置を保持したNative契約強化以外の旧test/fuzz/Script/Cargo/lock/目標/既知の差異/人の確認待ちは不変、CI旧コマンド列は保持。source484/38binary hashと純粋parser Scope、元固定seed10000のruntime Scope一致を確認した。残るNFA/捕捉/置換/追加filename・++/codec/UI/typeahead、M3/M4/M5/最新clone条件は未達。whole_ci_succeeded=false/goal_complete=falseを維持する。途中の既存quoted filename単発失敗は最終runで再現しなかったが、原因未確定の記録と診断を保持する。

## Native UTF8検索器（2026-11-08、実装中）

- 310d6cdのclean状態から開始。T1の範囲はCore Snapshotの原UTF8 readerとNFA評価/捕捉座標で、全M0-M5/latest clone目標を維持。既知の差異や人待ちへ移さない。
- 原UTF8の文字消費/NUL終端/通常literalの先行3testは/tmp/rust-vim-native-regex-red.logで全失敗。値と長さを接続後に全成功。NFAのscalar guardが値を検査した後、対応するcanonical byte経路だけを進め、元格納長を遅延消費してcapture座標を保持する。非スカラーは通常literal/FFFDと混同せず、dot/否定classとprintのNative判定を使う。
- 元12750の修正前全結果は/tmp/rust-vim-native-utf8-regex-before.json。修正後の初回は40差を保持し、全て以前の1923差に含まれていた。独立Native3入力でcursor(1,2)が基底の[1,1]へ戻り、matchstrpos start=1は維持することを同-native-regex-cursor-probe.jsonへ観測。新buffer比較だけcursor_start flagでNativeと同じ開始位置へ整列。旧24192のdriver条件は不変。新7140range/4845buffer/既存765拒否は全成功。
- 追加18700観測では既存unsupported14構文の4760を成功へ数えず、受理する構文で55差（bare literal先頭のパターンbyte幅/非スカラーFFFD誤同値）と42差（上限外print）を保持して解消した。既存docs/regex-coverageの拒否方針は不変。別の2180後方参照の8差はcanonical NULの内部LF観測/CRLF自動判定の条件違いで、追加比較は++ff=unixと捕捉の物理NUL復元を明示する。
- 大小違い/異なる符号長の後方参照816比較は56差を発見。固定Native regexp.c cstrncmp→MB_STRNICMP/utf_strnicmpは元byte長の同じ予算で値をfoldする。rawの代理Unicodeをfoldする既存経路では一致しないため、完全な原UTF8値だけを同じ元byte予算で照合し、不完全な原byteは既存経路を保持する。元失敗資料は/tmp/rust-vim-native-regex-fold-reference-first.json。

- 全workspace初回は既存pipe_shellのBC待機入力がCだけとなり失敗。子が読まなかった送信済みbyteをkernel pipeから回収していなかった。child sleep .08の追加固定testも元実装でBC全欠落を再現し、writer側FIONREADの独立pipe実験で未読数2を確認。送信履歴を未読数まで縮め、子終了/reader閉鎖後の残byteを未送信typeaheadの前へ戻す修正を分離した。stdoutを先に閉じてstdin EOFを待つ子の追加testも含む9件が成功。元.003の期待は不変。
- 次のworkspaceでstring filenameの既存raw LF testが失敗。string modeではraw value10のliteralはbyte比較0で失敗するNative例外を、scalar shortcutが飛ばしていた。bufferのclass判定と区別して修正し、元filename_substitution全8成功。最初のASanは実child1900128/CWD/cmdを確認して11:14:33Zに意図してSIGINT。約199秒/returncode72/artifact0/source不変で、30分成功へ数えず、結果/ログ/同-fuzz-superseded.jsonを保持する。
- さらに位置変換proptestが新しい固定seed 7d695d...の最小入力U+0080 U+0C81で失敗。現在も前commitもC1制御文字に合成文字を結び、UnicodeSegmentation単体のcontrol breakとは異なる。独立Nativeでは0l後col6（末尾X）を同-native-regex-c1-boundary-native.jsonへ観測。310d6cdの別checkout/targetで同seedを実行して同じ失敗を確認（同-positions-baseline.json returncode101）。旧propertyの入力/全scalar roundtrip/全grapheme roundtripは保持し、C1のみ同byte幅の通常文字へ投影した独立segmenter期待に変更。固定入力を保存し、scalar位置2/合成境界5/途中floorを区別する単体を追加した。
- 最初のpipe-standalone helperはcwd指定を欠き本体で実行してしまった。結果JSONのcwdも本体と記録され、独立版成功とは扱わない。その実行はterminal returncode1まで追跡済み。別checkoutで成功する証拠はまだない。


## C1位置propertyの独立検証（2026-11-08）

- 最小反例U+0080 U+0C81をpositions.proptest-regressionsへ保存。310d6cdの別checkout/専用targetで元propertyの失敗を再現した（/tmp/rust-vim-native-regex-positions-baseline.json、returncode101）。独立Vimは合成後のXへ0lがcol6で到達した。
- 元propertyの入力/全scalar往復/全書記素往復を保持し、NativeのC1例外だけ期待へ反映。固定例の位置2/5とfloorの単体も追加。検索器やpipe修正を含まない別checkoutのpositions-standalone/session89159はfmt/clippy/workspace1302/ignore0/build成功。元のUnicode単体期待へ戻すと保存seedで失敗する。


## Pipe未読typeaheadの独立検証（2026-11-08）

- 旧sleep .003のBC期待は不変。追加sleep .08は元実装でBC全欠落を再現し、FIONREADでkernel内の送信済み未読byteを回収する修正後に全9件成功。stdout先行閉鎖/EOF待ちの追加testも成功した。
- e93f853相当のCore位置契約だけを含む別checkoutへpipe2fileを適用し、pipe-standalone-second/session49223は11:20:36Zにfmt/clippy/workspace1304/ignore0/build成功（/tmp/rust-vim-native-regex-pipe-standalone-second.json）。本体固定済みMainのpipe-pty/session63494も旧14PTYを成功した。NFA/捕捉拡張や全CIの成功へ広げない。

- e93f853はC1位置の保存反例/期待モデルを独立版1302で検証してcommit。e2e481cはpipe未読入力回収を独立版1304と旧14PTYで検証してcommit。本体の検索器/捕捉変更はまだ未commit。
- NFA+pipe+位置版のfinal-builds/session23446とfinal-builds-second/session83185はfmt/clippy/全workspace test/build/alltargets/release/Criterion no-runを成功した。ただし後述の捕捉/filename拡張より前のsnapshotなので最終固定版成功へは転用しない。
- 捕捉の追加2890を全観測し1982差を/tmp/rust-vim-native-regex-substitute-next-differential.jsonへ保持。captureはNative UTF8値からcanonical byteへ戻すので、一般の文字単位保持とは異なる。失敗するprivate State test2を先行して修正。最初のtestコンパイルはByteText::defaultが存在せず失敗したため、既存のfrom("")へ直し、本当の2失敗を同-capture-red-second.logへ保持。ByteTextにも既存共有readerのpublic wrapperを追加して捕捉の可変長/u32/固定大小表を接続。2testはgreenになり、同じ2890のcapture-second/session54983を実行中。
- parserの最終ScopeにはByteText reader公開も含めてfuzz-build-third/session66798が成功。parser-fuzz-final/session86638は11:23:01Z開始、実fuzzer child1959891を同-native-regex-final-regex-fuzz.jsonのPIDと/procで確認した。Core/Regex23sourceのhashは現在も全一致。Engine/Root変更は純粋parser呼出経路外。停止した199秒版と混同せず30分以上を追う。
- filename文字列の追加6120を全観測し435差（空一致199/a*199/捕捉.*24/.*$13）を同-filename-first-differential.jsonへ保持。Native eval.c do_string_subとmbyte.c utfc_ptr2lenを読み、空一致後は文字本体だけでなくNative合成尾/LAM-ALEFも進めると確定した。先行public testは3byte途中へXを挿入して失敗。Engineだけのnative_string_stepで完全形/不完全原byte/通常scalar/合成尾を区別し、元filename8+追加1と全6120が成功した。Core/Regex/fuzz Scopeは不変。
- Root ex-driverは新しいobserve_native_codepoints指定時だけ本文をu32列へ返す観測入口を準備。既定dumpと既存observe_native_textは保ち、surrogate/上限外u32をNative JSONの不正Unicodeへ落とさず、次の全状態/履歴/実byte比較へ使う。まだ新入口の実行証拠はない。

- capture-second/session54983は元2890全件を実保存byte/cursor/undo-redoで成功した。追加filename6120も全一致し、scripts/differential-native-utf8-substitute.py /同-filename.pyへ固定。入力/件数/Nativeの++enc=utf-8 ++ff=unixを保持する。
- Rootのu32本文観測とNative mapping_referenceのoptional native_codepointsは既定を変更せず、全register/mark/履歴/file options/3実fileの566比較へ接続した。最初の182完了は全一致したが、並行allfeatures buildがex-driverを再linkしたことをmtimeで検出。実script PID/CWD/cmdを確認してSIGINTし、full-states-first/session92532はreturncode-2でterminal。183観測（最後1件は途中）を/tmp/rust-vim-native-regex-full-state-first-partial.json、理由を同-full-state-superseded.jsonへ保持し、正式成功へ数えない。最終固定版で同じ全566を再実行する。
- final-builds-third/session85036とall-features-bench-build/session51262は成功。現在1314 Rust/ignore0、fmt/clippy/workspace allfeature test/build・全targets/release・workspace全feature Criterion no-runを確認し、source498/38binaryを同-native-regex-frozen-*.jsonへ固定した。以後Cargo/build/test/fmt/runtime/scriptを変更せず、性能と全比較を元handleでterminalまで追う。performance/session88301は実行中。Core/Regex23sourceとASan child1959891は変わらず稼働中と再確認した。

- 次のVisual小文字化は固定版を変えず/tmpだけで85件を観測した（next-visual-probe/session87715 returncode1）。3〜6byteで符号化したASCII Aの4差を同-next-visual-case-differential.jsonへ保持。Nativeは先頭byteだけaへ書換え、残continuationと元のbyte予算を残す。捕捉のcanonical出力とは別で、Engine lowercase_textの2byte専用readerを次に進める。同-next-visual-plan.txtへ計画を保存し、既知の差異や人待ちへ移さない。

- performance/session88301は11:40:03Z returncode0で全10指標×100と全feature Criterion10指標を成功した。ただし実行記録と計測JSONを同じperformance.jsonへ保存し、親recordが生サンプルを上書きした。ログ/全10指標の実測summary/Criterion proofは同-performance-first-summary.json等へ保持し、raw_samples_preserved=falseを明示。Source/バイナリは不変のまま、別名へ性能100sampleだけ再計測したperformance-sample-run/session28864が成功し、同-performance-samples.jsonへ全1000sampleを保持した。
- 再計測は起動max2.935/p99 2.747ms、100MB open max ascii229.539/Unicode289.549/長行262.547ms、入力p99 ascii始0.421/末0.193・Unicode始0.264/末0.206・長行始1.058/末0.434ms。全10指標合格。最初のCriterionは同じ固定版のfresh estimates/hash付きで成功し、再実行せず証拠を保持する。最新cloneのcargo bench/全CI条件を完了とは扱わない。
- 最終full-state566/session57119、Core/Regex ASan/session86638を継続。新規群87089、Regex全構文/全scalar/非線形38488、元raw units94462、手書き/repeat11709、元生成seed10000 54214、旧置換/確認15303、旧filename23441/9443bytes68104、forced encoding38683、shell/pipe13127、既存PTY13001、191undolist/809undo/969global/1288normal28396を固定版で開始。全元handleをterminalまで追い、source498/38binary hash不変を確認する。tool session対応表は/tmp/rust-vim-native-regex-active-runs.json。全goal active/PARTIAL、人待ち5件/既知の差異は不変。

- 生成M2のhost比較/session54214はcase783でNative[4,5]/Root[4,7]となり失敗した。旧case/minimizedと全host途中資料は/tmp/rust-vim-native-regex-host-reference/へ保存。単なる再試行ではなく、同じ2入力を/usr/bin/vim（追加patch多数のHuge）と既定固定8.2.3995（1-3995のBig）へ独立比較し、hostだけ[4,5]/fixed[4,7]と確認した。Docker/従来の基準は固定1-3995であり、今回のtmp runnerが参照PATHを明示し忘れていた。実装/既存入力/旧seed/比較期待を変えず、固定pathとRV_REGEX_VIMを明示して全差分を再実行した。hostのRegex33391も不一致を出しており、host成功分も固定版の代わりに数えない。
- 残るhost比較は実leaf Python PID/CWD/cmdを確認してSIGINTし、全元tool sessionをterminalへ追跡した（完走したhost shell/filename/9443bytes/PTYは成功の追加観測としてだけ保持）。中止資料/理由は同-host-superseded.jsonとhost-reference/target-observations.tar.gz。ASanは参照Vimを使わずSource不変のため中断せず、11:53:02Z returncode0で1801秒/5,743,983回/artifact0を完走した。
- 固定版の元生成10000/session72732を開始し、新99694・Regex57300・旧units48967・手書き93536・置換71342・filename7726/bytes91314・encoding67757・shell82269・PTY30176・長回帰88041・新全状態566/92778を開始。対応表は同-fixed-active-runs.json。tmp runnerは全参照versionがIncluded patches:1-3995とassertし、resolved binary path/SHA-256/version全体を各JSONへ記録する。source498/38binaryと完走ASanのCore/Regex23sourceは不変。

- 固定版の新比較群99694、Regex57300（全scalar POSIX/構成/元33391非線形/旧24192を含む）、旧units48967、置換71342、encoding67757、shell82269、filename7726/bytes91314、PTY30176がterminal returncode0。元seed10000/session72732と長回帰88041、新全状態566/session92778もterminal returncode0。手書き2671+78+36+853+480+指定差2は成功し、残るrepeat2943/session93536だけを元handleで追う。
- parserは最新1801秒/5,743,983回のRegex23sourceと、既存1801秒/41,044,596回のEx純粋呼出3source/targetを同-native-regex-parser-fuzz-proof.jsonへまとめ、各hashを再照合してチェックを完了へ戻した。NFA runtimeのfuzzではない。
- 次のVisual85も固定版で再観測し、4差を確認した（fixed-next-visual/session33846 returncode1）。host観測も別に保持。追加の単独不正byte pipe捕捉8もfixed-next-pipe-captures/session60009で全観測し8差。Nativeはcase指定なしでも値をcanonical UTF8へ戻し、Rootのbuffer captureは単独byteを保持する。Nativeexit0/errmsg空で安定した反例を同-next-pipe-captures.jsonへ保持し、同-next-pipe-capture-plan.txtへ修正前計画を保存。今回の完全2〜6byte捕捉の合格をこの経路へ広げない。次の必須修正として保持し、既知の差異/明示拒否/人待ちへ振り替えない。
- 最終diffのscalar/dot優先順位も/tmpだけの追加3060観測で反証を試み、全range/物理captureが固定Nativeへ一致した（fixed-scalar-priority-probe returncode0）。修正を要する反例は出ておらず、固定版source/runtime/scriptは変更しない。

- 最後の手書き/repeat/session93536もterminal returncode0。全固定版13groupは元handleでterminalへ追跡済みで、最終監査/tmp/rust-vim-audit-native-regex.pyはPASSED_NATIVE_UTF8_REGEX_COMPONENT_GATES/errors=[]/pending=[]。旧入力/テスト/コーパス/seed/閾値/CIコマンド列/依存/人待ち5件/既知の差異を保持した。位置propertyのNative例外は元の全scalar/書記素往復を保持して独立Nativeで強化したもので、除外やassert削除ではない。
- 元の固定scope498は生成Python cache6件を含んでいた。全498hash不変を完走後に照合し、元manifestとcacheを/tmpへarchiveして、実ソース/fixture492と生成cacheを分類した。実行で増えたcache8fileも内容をarchiveして削除し、ソース/runtimeの削除や変更はしない。バイナリ38は同じhash。全ての実行が終わった後の作業ツリー整理として記録する。
- 今回閉じるのは完全2〜6byte形のNFA/捕捉/置換/文字列進行。既存単独byte捕捉8差・Visual4差・Native部分捕捉/不安定境界等の実装は残り、全goal active/PARTIAL、whole_ci_succeeded=false/goal_complete=falseを維持する。次の二つの計画/全観測を必須残件として保持し、対応一致・既知差異・人待ちへ移さない。

- 固定版の全13groupの最終終了時刻（UTC）は{"fixed-generated": "2026-11-08T12:12:19.301673+00:00", "fixed-new": "2026-11-08T12:03:35.447827+00:00", "fixed-regex": "2026-11-08T12:00:45.155017+00:00", "fixed-old-units": "2026-11-08T12:05:52.374556+00:00", "fixed-handwritten": "2026-11-08T12:23:08.145573+00:00", "fixed-substitutions": "2026-11-08T12:06:55.249267+00:00", "fixed-filenames": "2026-11-08T11:55:29.467715+00:00", "fixed-filename-bytes": "2026-11-08T11:54:50.164881+00:00", "fixed-file-encoding": "2026-11-08T12:07:07.266883+00:00", "fixed-shell-pipe": "2026-11-08T11:58:08.498519+00:00", "fixed-pty": "2026-11-08T11:55:41.381779+00:00", "fixed-regression": "2026-11-08T12:09:08.095599+00:00", "fixed-states": "2026-11-08T12:13:16.543417+00:00"}。全て実handleでterminalへ追跡し、errors=[]/pending=[]の最終監査を成功した。最終Sourceは492、バイナリ38のhashを保持。今回のコードと文書を項目commitへまとめ、次に単独不正byte捕捉8差/Visual4差へ進む。

## 単独byte捕捉とVisual小文字化（2026-11-08、実装中）

- 前turnはbaae470/e2e481c/e93f853の3commitと固定版全gate/監査を伴う進捗あり。今回はcleanのbaae470から作業指示/現在/次/末尾を読み直し、既知の差異/人待ち5件/全goal activeを維持した。
- public native_case test2は両方失敗を再現。captureのraw単独byteをcaseなしでもcanonical化する変更と、Visualの物理UTF8 readerを2〜6byte/u32へ広げる変更を分離して適用した。最初のfixtureはregister putと直接substituteのundo境界を作っておらず、undoで初期空へ戻った。Loadedを公開open_file/Event::FileLoadedで準備するfixtureへ変え、元の出力/undo期待を保持して2test成功。private edit_commandを呼んだfixtureのコンパイル失敗も別ログへ保持する。
- 元8 pipe/元85 Visualは/tmpの同じprobeで双方成功。追加Visual1356（ASCII/Greek/Kelvin等/合成尾/2選択/undo-redo）は全一致。追加capture1206は12差を保持し、全て不完全な原UTF8直後の合成文字へ絞った。Nativeは不正先頭byteをdotで捕捉せず、後続markを別に捕捉するが、Rootはそれらを一つの基底/合成列へしていた。
- raw_composing先行testは80でrange1..5対3..5を再現した。NFA Contextに現在/直前の不正原byteを保持し、clusterの終端と新開始の合成判定を区別する最小修正を加えた。Coreは変更しない。追加capture全1206/session46596、全状態120/session10934を再観測中（どちらも途中確認で正式freeze前）。最初の全状態helperはload変数の未定義で実行前に失敗し、元script/ログを保持して構築を訂正した。

- raw_composingの最初の修正は消費範囲を分けたもののMatchEdgeの合成判定も変えたため、単体range1..3対3..5で失敗した。追加capture1206も12差、全状態120も16差でterminal1。仮説を修正せず再試行せず、Native regexp_nfa.cのNFA_MATCHとmbyte.cのutfc_ptr2lenを調べた。pipe読込で独立9観測（80/E0/FF×開始0/1/2）を行い、不正byteは1byte消費し、直後の合成文字で一致確定を拒否した後にmarkを別捕捉すると確定。previous_invalid/開始判定変更は除き、invalid時のcluster_endだけを分ける6行の差分へ縮小した。元単体は成功。
- 新4224検索観測の初回は256差を保持。Native matchstrposの第4引数を省くとstartで文字列を切り出す一方、Regex.findは元lineの文脈を保つとevalfunc.c find_some_matchで確認した。旧入力/件数/パターンを保ったままcount=1を明示する全line文脈の観測へ訂正し、切出し版JSONも/tmpへ保持した。
- Parser fuzzチェックはRegex source変更で再度開いた。case-fuzz-build/session12977で新ASan buildは成功し、同handleが新Regex30分を追跡中。Ex純粋parser証拠は同hash条件で保持する。

- 全line文脈へ直した4224観測は94差を保持し、すべて不正byte+合成文字の後のBに対する単語開始（47byte×start1/2）へ絞った。Native utf_head_offは不正先頭の宣言長と物理末尾の距離も検査し、不成立なら末尾continuation byteを前文字の文字種に使う。Contextの基底文字種継承だけでは一致しない。独立した次の必須残件としてscripts/probes/raw-composing-boundaries.pyへ全4224入力/全assertを保持し、結果target/raw-composing-differential.json（初回切出しoracleは/tmpへ別保持）を残す。未解決probeは今回の成功CIコマンドに登録せず、旧CI列と新成功caseの比較は保持する。既知の差異/人待ちへ移さない。
- 新pty-native-case.pyの全48比較はcase-pty-first/session26185でterminal0。raw8種+合成尾の捕捉24と3〜6byte ASCII4種/2Visual選択の24について、save/undo/redo実byteとtermios復元を固定Vimへ一致させた。

- case-final-builds/session40700はterminal0で1317 Rust/ignore0・fmt/clippy/全workspace allfeature test/build・全targets/release・workspace allfeature bench no-run成功。source498/38binaryを固定（生成cache0）。case-performance-run/session32526はterminal0で10指標×100生sampleを同-native-case-performance-samples.jsonへ保持し、fresh Criterion10estimates/hashも保持した。100MB max ASCII246.870/Unicode273.110/長行260.329ms、入力p99最悪1.123ms、起動max2.919msで全閾値成功。
- 追加4224の修正前baselineをbaae470の別clone/専用targetで観測した。case-boundary-baseline-build/session57562はterminal0、probe/session80313は予測どおりterminal1（1246差）。現在の94差は全て同一入力/同一Native/同一Root結果で修正前にも存在し、今回の1152差解消と区別した。同-native-case-boundary-baseline-proof.json/plan.jsonへ次の実装計画とともに保持する。
- 固定版のcase-regression/session82936はundolist case87のExレジスタだけNative:w/Root:undolistでterminal1。本文/全mark/他register/履歴/保存byteは一致した。元191全観測を同-native-case-undolist-first-observations.jsonへ保存。Nativeのex_docmd.cは実行後にlast_cmdlineを更新し、timer observerは実行途中にも呼ばれる。独立Native24回（観測前遅延0/50/100ms）は全てundolistで、単なる再試行を原因の証明とはしない。CmdlineLeaveで150ms停止する対照実験6回では、遅延0の3回がw（mode:c2回/n1回）、遅延300msの3回がundolist（n）となり、未完了観測の機序を再現した。初回そのもののtraceは採れておらず因果の断定はしない。元script/入力/期待を変更せず全191のcase-undolist-original-after-diagnosis/session98551を実行し、独立undo/global/normalはcase-regression-rest/session32515で検証中。
- 最終固定版14groupの対応表は/tmp/rust-vim-native-case-active-runs.json。初回regressionの非0も保持し、全元handleをterminalへ追跡する。今回の実装/fixture/旧Corpus/閾値/CI旧列/known differences/人待ち5件は変更しない。

- case-undolist-original-after-diagnosis/session98551は元191件を全一致してterminal0。case-regression初回の非0は削除せず、対照実験/初回観測/再検証を区別して最終監査へ残す。Regex全既存群/session70013、新case全1206/1356/120/48のsession92415、旧Native UTF8群/session9460もterminal0。
- 次の単語境界94件は別cloneだけで試作した（本体source498/38binaryは不変）。Native前byteの宣言長/物理距離のチェックを再現するhelperと先行失敗testを加え、単体・4224全件・旧24192・旧word2049を成功。さらに全128原byte/1・2・7合成尾/Arabic等の38768へ広げたところ、消費を伴う\<.\+だけ1147差を発見し、全入力/初回結果を/tmp/rust-vim-native-case-boundary-extended-first.jsonへ保持した。現時点の本体へは未反映で、次の作業として必須検証を続ける。

- 次の境界試作は、consuming patternが合成文字から始められるNativeのword判定を、終端のMatchEdge制限から分けた。別cloneの先行単体はrange5..6対3..6で失敗し、修正後成功。拡大38768全観測と元word2049/原byte24192、Regex crate全testとclippyは成功（/tmp/rust-vim-native-case-boundary-next.patchと同-plan.jsonに未反映差分/Scopeを保存）。本体へは次の独立項目で反映する。
- ローカルcloneで診断用checkoutを用意した際に自動作成されたoriginは削除した。参照先は本リポジトリのlocal pathだけで、fetch/pushや外部送信は行わず、本体のremote/configは変更していない。以後の診断checkoutはremoteを作らない方法で用意する。

- Visual小文字化の追加反証として、pipe原byte128種×合成尾/合成尾+6byteASCII×2Visual選択×save/undo/redoの1536を/tmp/rust-vim-native-case-visual-raw-tail-probe.pyへ保持して全観測し、session19373でterminal0。JSONも同-visual-raw-tail-probe.jsonへ保存した。
- さらに不正byte8種+合成尾の基本モーション/編集/検索を112観測した。/tmp/rust-vim-native-case-raw-mark-motion-probe.py/session14055はterminal1で58差、全入力/Native/Root/assertは同-raw-mark-motion-probe.jsonへ保持。Coreは今回未変更で、主にforwardでmarkを飛ばす・Nativeの後方head走査がmarkのcontinuation byteへ残すcursor位置に差がある。原因の断定/対応一致へ数えず、次の必須残件として94単語境界と分ける。人待ち/既知の意図的差異へ移さない。
- 新全状態566/session76176、旧undo809/global969/normal1288のcase-regression-rest/session32515もterminal0。残る正式runは元生成10000/session60078、手書き成功後のrepeat2943/session11804、ASan30分/session12977。

- Regex ASanのcase-fuzz-run/session12977は13:30:08Zにterminal0で完走し、1801秒・5,528,922回・artifact0/lock不変/Core+Regex23source不変。純粋Parserだけの実行証拠としてExの1801秒/41,044,596回/3source/targetもhash再照合し、同-native-case-parser-fuzz-proof.jsonへ保持してparserチェックを完了へ戻した。
- 元固定seed10000/session60078もterminal0。元の手書き全2671+78mark+36prepared+853block+480special+設計上の2差は成功し、同じsession11804が元repeat2943を継続している。監査/tmp/rust-vim-native-case-audit.pyはerrors=[]/pending=[case-handwritten]で、残りを成功扱いにはしない。source498/38binaryと基準Vimのhash不変、旧test/fuzz/script/CIコマンド列/依存/known differences/人待ち5件の保持も照合済み。

- 最後のrepeat2943を含むcase-handwritten/session11804もterminal0で完了し、今回の全正式groupを元handleでterminalへ追跡した。最終監査/tmp/rust-vim-native-case-audit.pyはPASSED_NATIVE_CASE_COMPONENT_GATES/errors=[]/pending=[]。初回undolistの非0・独立対照実験・元191の再検証を別々に保持し、source498/38binary・既存test/fuzz/script/CI旧列/依存/閾値/known differences/人待ち5件の不変を確認した。全goal active/PARTIAL/whole_ci_succeeded=false/goal_complete=false。
- 正式終了時刻（UTC）は{"case-generated": "2026-11-08T13:29:12.443190+00:00", "case-new": "2026-11-08T13:15:40.946913+00:00", "case-old-new": "2026-11-08T13:17:26.072612+00:00", "case-regex": "2026-11-08T13:13:42.869284+00:00", "case-old-units": "2026-11-08T13:19:36.090051+00:00", "case-handwritten": "2026-11-08T13:36:31.153307+00:00", "case-substitutions": "2026-11-08T13:20:10.803060+00:00", "case-filenames": "2026-11-08T13:08:21.945016+00:00", "case-filename-bytes": "2026-11-08T13:07:18.531920+00:00", "case-file-encoding": "2026-11-08T13:20:06.366750+00:00", "case-shell-pipe": "2026-11-08T13:11:01.384165+00:00", "case-pty": "2026-11-08T13:08:19.144086+00:00", "case-regression-rest": "2026-11-08T13:24:30.232408+00:00", "case-undolist-original-after-diagnosis": "2026-11-08T13:14:11.555810+00:00", "case-states": "2026-11-08T13:26:04.510572+00:00"}。今回の単独byte捕捉/Visual小文字化を項目commitへまとめる。次の境界94/モーション58を成功へ数えない。

## 原byteと合成文字の単語境界（2026-11-08、実装中）

- 前turnは3615856のcommit、1317 Rust/元生成10000/元repeat2943/ASan1801秒/性能/全正式group/監査を伴う進捗あり。現在のclean treeと作業指示/現在/次/末尾を読み直した。全goal active/PARTIALと元の人待ち5件を維持する。
- T1の対象は原byteの前文字種とword assertion。Coreモーション112中58差、残++/codec/readonly/typeahead/context、M3-M5/latest cloneは今回の成功へ数えない。前の別checkoutのpatch/plan/全38768観測とRootのhashを確認した。
- 先行public test2を本体へ追加し、boundary-red/session19814で両方失敗した（単独\<はNone対5..5、consuming \<.\+は5..6対3..6）。次にNative utf_head_offの宣言長/物理距離検査と原byteの前位置を接続し、現在文字種をMatchEdgeの終端制限から分ける。同じ2testと元4224/追加38768/既存word2049/原byte24192が成功すると予測する。入力/期待/assert/旧CI列/依存/既知差異/人待ちは保持する。

- boundary-green/session9318でRegex crate全testが成功。元4224/session63731と追加38768/session97401を本体で全観測しterminal0。試作の未使用変数/関数だけを新scriptから除き、件数を4224/38768の明示assertで保持した。既存probeと全旧scriptは不変。
- 新しい単語境界置換144をu32本文/全register/mark/履歴/3実file/optionで比較し、iskeywordの追加32も独立に確認中。boundary-fuzz-build/session83306は新ASan build成功で、同handleが新Core+Regex23sourceの30分実行を追跡する。

- 既定設定の置換144/session12858は全一致でterminal0。追加iskeyword32/session30224は全失敗したが、RootのOPTION_DEFSにiskeywordがなく、setがエラーとなって後続barへ進んでいなかった。設計のローカルUI接続はM4へ残しているため、32全入力/全観測を/tmp/rust-vim-word-boundary-keyword-states-probe.py/.jsonへ保持し、今回のRegex判定成功/失敗には数えない。
- KeywordSetを直接検証できるよう、byte-regex-driverへoptional keyword JSONを追加し、既定protocol/出力を保持してcache keyにも文字表を含めた。元38768をそのまま先頭へ保持し、8文字表×40source×4pattern×3開始位置の3840を追加した42608を比較する。Nativeの文字列切出しを避けるcount=1と原pipe読込は保持する。

- 直接KeywordSet追加後の42608は29差を保持してterminal1。全てiskeyword=1-255と原C08A（非正規LF）の文字種へ絞った。先行testはword-start None期待で失敗し、文字照合用のLF→NUL投影とwordの値を区別した。currentとbackward classは原値10をKeywordSetへ渡し、構造上のLFだけを行境界として保つ。修正後はRegex crate全testと同42608が全成功（boundary-keyword-extended-second/session14960）。
- そのsource変更前に、ASan child2272689の実cmd/CWDを/procで確認してSIGINTした。boundary-fuzz-run/session83306はterminal1で、子returncode72/artifact0/source/lock不変の途中実行。30分成功へ数えず、同-word-boundary-fuzz-superseded.jsonと初回log/resultを保持する。最新ソースの別名ASanをbuildし直して1800秒以上を検証する。
- workspaceのfmt/clippy/allfeature test、拡張無効/有効build・全targets/release・全feature bench no-runをboundary-final-builds/session12727で実行中。Coreは今回変更しない。

- boundary-final-builds/session12727は1320 Rust/ignore0・fmt/clippy/allfeature test・拡張無効/有効build・全targets/release・全feature bench no-runを成功した。source502/38binaryを/tmp/rust-vim-word-boundary-frozen-*.jsonへ固定し、以後本体のsource/runtime/scriptを変更せず正式比較へ進める。
- 最新ASanはboundary-fuzz-build-second成功後、boundary-fuzz-run-second/session65492で13:56:16Zから新source23の30分を実行中。最初の途中版とは別名のresult/log/artifact dirを保持する。性能100sample×10/Criterion/session6314と全15正式groupを開始し、対応表を同-word-boundary-active-runs.jsonへ保存した。
- 同時にCoreの58差は別checkoutだけで調べる。本体Coreは固定中。最初の仮説は、単独不正byteをUnicode文字の代理として合成文字へ結ぶため、forwardのll/lyl/lx等でmarkを飛ばすこと。公開Line.next_boundaryの先行testを全128byteで作り、完全な原UTF8/C1文字の結合を維持して不完全な原byteだけを分ける。backwardがcontinuation byteへ残すcursor等の残件は別に保持し、forwardだけの成功を112全件成功へ読み替えない。

- boundary-shell-pipe/session34962は既存132比較のうちnoshelltemp/0r/undo-redoが1件失敗してterminal1。NativeはXを最初のaaaの後へ置き、Rootは先頭へ置いた（cursor Native[1,3]/Root[1,1]、前位置markも異なる）。本文/全fieldを同-word-boundary-shell-pipe-first-observations.jsonへ保存した。今回Engine/Main/Ex shellコードは変更していない。
- Nativeだけの同一prefix/0r/read/u/redoに、観測前0/300msとShellFilterPostの150ms停止を組み合わせた36対照を実行。初回の「Xが2行目」は再現せず、意図的停止かつ即時観測ではundo完了前のXを採ることは確認した。元失敗の因果までは断定しない。入力/期待/旧observerを変えず、元132をboundary-shell-original-after-diagnosisで再観測し、初回は削除しない。後続filter/byte/exec/PTYは別のboundary-shell-restで検証する。既知の意図的差異/人待ちには振り替えない。
- 別checkoutのCore先行testはA0でnext_boundaryがSome(5)対Some(3)となり失敗。Raw単独byteの境界投影だけを制御文字へ分け、完全な原UTF8とリテラルC1は従来の結合を保持する試作で、全128byteの同じtestが成功した。本体には未反映。元112全入力/全assertを保持した別名probeで残るbackward差も数える。

- boundary-shell-original-after-diagnosis/session56117は元132を全一致してterminal0。後続shell-rest/session46720もterminal0。初回のX位置ずれと36対照の結果を保持し、原因未確定のまま全CI成功へ一般化しない。
- 新Wordの元4224/追加42608/144全状態/144PTY、旧case1206/1356/120/48、旧Regex/原UTF8/置換確認/codec/filename/PTY、191undolist/809undo/969global/1288normal、全状態566は元handleでterminal0を確認。元生成10000・手書き成功後のrepeat2943・30分ASanだけを継続中。source502/38binaryのhashは不変。性能100sample×10とCriterionは成功（100MB max437.209ms、入力p99最悪0.951ms、起動max2.644ms）。
- Coreのforward試作は元112中58差のうち38件を解消したが、以前一致した7件（C0/DF/FFの通常dot検索、E0/FFの$h/$hh）を退行させて27差を残し、完成した修正ではない。Nativeはpointerを前進させた後にutf_head_offで位置補正し、単なる書記素partitionでは表現できない。試作patch/planは/tmp/rust-vim-core-forward-next.patch/同-plan.jsonへ保存し、本体には未反映。
- CoreのNative cursor/edit反証を元112を先頭に保った160へ拡大し、全assertを残して別名script/全観測へ保存した（同-core-native-cursor-edit-probe.py/.json、session75429 terminal1、75差）。読込準備中だけundoを無効化し、元112のNative bytes/cursor/registerが全て同じことも照合した。A 80 CC81 Bで$hxはNative cursor[1,4]・bytes[A,80,CC,B]・register[81]となり、UTF8途中の1byte編集とundo/redoが必要だと確定した。安全なRope編集境界を維持する方法とNative cursor補正を別に設計し、既存の意図的差異/人待ちへ移さない。

- boundary-fuzz-run-second/session65492は14:26:17Z頃にterminal0、最新Regex buffer/string ASanは1801秒/4,585,211回/artifact0/Core+Regex23source/lock不変で完走した。Ex純粋parser3source/targetの旧1801秒/41,044,596回もhash再照合し、同-word-boundary-parser-fuzz-proof.jsonへまとめてparserチェックを完了へ戻した。途中で止めた最初の版は30分成功へ数えない。
- 元固定seed10000/session82711もterminal0。元手書き全Corpusは成功し、元repeat2943/session89681だけを継続中。最終監査/tmp/rust-vim-word-boundary-audit.pyはpendingが残る間は全成功へしない。

- 最後のrepeat2943/session89681もterminal0で終了。最終監査/tmp/rust-vim-word-boundary-audit.pyはPASSED_RAW_WORD_BOUNDARY_COMPONENT_GATES/errors=[]/pending=[]で、source502/38binary・旧Corpus/CI列/依存/閾値/人待ち5件/known differencesを保持した。初回shell観測の非0と原因未確定を削除せず、元132成功および後続成功を別々に記録する。全goal active/PARTIAL/whole_ci_succeeded=false/goal_complete=false。
- 正式終了時刻（UTC）は{"boundary-generated": "2026-11-08T14:24:24.737057+00:00", "boundary-new": "2026-11-08T14:08:12.994299+00:00", "boundary-old-case": "2026-11-08T14:11:04.962284+00:00", "boundary-old-new": "2026-11-08T14:12:22.654069+00:00", "boundary-regex": "2026-11-08T14:09:17.141145+00:00", "boundary-old-units": "2026-11-08T14:14:43.705993+00:00", "boundary-handwritten": "2026-11-08T14:31:31.550804+00:00", "boundary-substitutions": "2026-11-08T14:15:25.695000+00:00", "boundary-filenames": "2026-11-08T14:03:33.858345+00:00", "boundary-filename-bytes": "2026-11-08T14:02:52.359705+00:00", "boundary-file-encoding": "2026-11-08T14:15:30.531901+00:00", "boundary-shell-rest": "2026-11-08T14:09:23.119355+00:00", "boundary-shell-original-after-diagnosis": "2026-11-08T14:15:49.831114+00:00", "boundary-pty": "2026-11-08T14:03:36.474911+00:00", "boundary-regression": "2026-11-08T14:17:34.388361+00:00", "boundary-states": "2026-11-08T14:21:25.382721+00:00"}。今回の単語境界の実装と検証を項目commitにまとめる。Core試作とM4 iskeyword UI32は対応成功へ数えない。

## Native cursorと安全なbyte編集（2026-11-08、実装中）

- 前turnは4912d98の単語境界修正、1320 Rust/元Corpus/1801秒ASan/性能/最終監査を伴う進捗あり。作業指示/現在/次/末尾とclean treeを確認した。T2の対象はNative byte pointer・cursor正規化・byte範囲の読み取り/編集/undo。全M0-M5/latest clone、人待ち5件、旧Corpus/閾値を維持する。
- 前turnのforward-only試作は適用しない。既存の検索preview/markはUTF8途中のPosを保持できるが、Buffer.pos_to_byteは文字境界を要求し、Buffer.applyは不正な範囲をpanicで拒否する。編集制約を緩める案と行全体の全byte代理化は、既存の安全契約/履歴/性能を崩すため採らない。
- 選択した最初の実装はNative範囲を普通のEditへ変換するCore adapter。読み取りは途中scalarの断片だけを原byteへ戻し、完全な範囲は既存ByteTextの由来を保つ。編集は両端だけを完全なstorage scalarへ広げ、非削除断片を原byteとしてEdit.textへ戻す。Buffer.applyの検証と唯一の変更入口は維持する。カーソルの行/原byte列はNativePosで区別し、合法化後のRope/原byte位置集合へ写す。
- build順: まずpartial byteのslice/edit-planとundo/redoのpublic test、次にNative head/stepとh/l/x/yank/Insertの接続、最後に元112と拡大160・旧Corpus/実端末。NativeがUTF8途中byteを編集する観測が誤っていればこの設計は不要だが、A80CC81Bの$hxでregister81・保存A80CCBを独立観測済み。M4/UIや残++/codec等は今回のCore成功へ数えない。

- native-cursor-baseline/session39157は元160を本体4912d98で全観測しterminal1/104差を保持した。別checkoutの75差と区別する。
- NativePos/PreparedNativeEditとNativeText policyを追加。native-edit-api-redはAPI未実装によるコンパイル失敗であり実行時再現とは数えず、実行時の反例は上の160比較を用いる。API実装後の公開6 testは成功し、全66byte範囲×4置換の264編集と、別の全byte代理表現をoracleにした複数行mark/undoを加えた全8 testも成功した。通常applyへ4..5のUTF8途中rangeを直接渡すと従来どおりpanicし、buffer/versionが不変であることも保持した。

- Native pointerの公開2 testは、単独不正byte128種のadvance/head/backwardと、完全なUTF8・非正規ASCII・Lam/Alef・合成文字を検証して成功。固定8.2.3995で128 source×ll/$h/lylを別途観測し、全予測が一致した（/tmp/rust-vim-native-pointer-independent-oracle.json）。先行API未存在のcompile-redと実挙動の比較を区別する。
- EngineのUTF8途中delete/undoとoperator advanceを先行2 testで失敗させ、Native edit adapterへ接続。最初の160比較はputのstrict位置unwrapで停止し、記録を保持した。putの前進も接続して同じ160を全観測すると10差（wb4/redo cursor6）になった（同-native-cursor-second-observations.json）。元104差のうち94を解消した中間結果で、完了とは扱わない。
- wbの固定grapheme一覧は方向依存のNative pointerを表せないためWalkerをbyte位置の逐次stepへ変更し、通常Unicodeでは従来の書記素単位を維持する。undo headerは原byte列も保存し、復元後のraw索引へcursorを写す。追加wb/redo列を含む先行3 testはnative-cursor-word-redo-greenで成功。Core/Engine全testと元160を最新sourceで再検証中。Insertの開始位置もNativePosへ変更し、断片編集後の挿入mark位置を保持する。UI全体/全goalは未達。

- 元160を含む2720の全bytes/cursor/register比較が成功。追加の回数/mark jump/Visual change/Backspace/put undo-redo1024ではmark jump110差だけを観測し、mark_destination_atのgrapheme丸めをNative補正へ変え、同じ3744全件を成功した。Nativeのcounted lは最終補正まで一括前進するため、各stepへ補正を足す推測は採用していない。
- 2720追加の最初の2回はNativeが最終JSONを書かず終了し、Root比較前だった。直前case記録を加えた診断実行は全入力を完走し、934差/660panicを保持。P/r/mark/Visual/空Insert/Changeを同じNative adapterへ接続して全2720が一致した。準備をreadfile(...,'b')へ変更しても、元160を含む全2720のNative結果がpipe版と同一だった。現在の保存scriptは全入力/assertを保った3744である。
- workspace全feature testとclippyは成功したが、その後mark jumpの最小修正を追加しているため、最後の正式build/checkはこれから。96実PTYの保存/undo-redo/termiosは予備検証で成功。新Core+RegexでASan30分をnative-cursor-fuzz-run/session95862へ開始し、以前のsource23成功へ流用しない。
- 全状態288は途中192で1差。case146/E0/$hx/uCtrlRで本文/cursor/register/history/filesは一致し、Nativeの前位置markだけ[2,1]、Root[2,2]だった。初回観測を保持し、E0の同じ3尾×12の36対照を別名で診断する。推測でsource/observer/期待を変えず、全CI成功へ数えない。

- 最初の全状態288は8差でterminal1。E0/FE/FFのx/Visual x redo6と、FE/FF append undo2は全て前位置markだけだった。E0同じ3尾×12の36対照ではredo12回が全て同じ差となり、タイミング差という仮説を否定した。Native normal.cはcheckpcmark()の後にmb_adjust_cursor()を行う。Rootは履歴cursorを先にheadへ丸めていたため、同位置の判定が異なっていた。履歴移動の最後で前位置markを確認してからhead補正するよう修正し、新6testを含むEngine全testが成功した（native-cursor-context-green/session27938）。初回288の全結果は/tmp/rust-vim-native-cursor-first-full-states.jsonへ別保存した。
- 追加script3本（3744 byte/cursor/register、288全状態、96PTY）を既存CI列を保って追加した。最新sourceのfmt/clippy/workspace全feature test・拡張無効/有効build・alltargets/release/bench no-runはnative-cursor-final-builds/session66994で実行中。Core/Regexはfuzz build後変更せず、ASan session95862も継続する。Source/binary固定後に正式な元Corpus/新比較/性能を検証する。全goalはactive/PARTIAL。

- native-cursor-final-builds/session66994は1336 Rust/ignore0・fmt/clippy・workspace全feature test・拡張無効/有効build・全targets/release/bench no-runを成功。source510/38binaryを/tmp/rust-vim-native-cursor-frozen-*.jsonへ固定した。新3744/288/96は正式にも成功し、前位置mark8差を全状態で解消した。性能100sample×10/Criterionも成功（100MB max442.785ms、入力p99最悪0.922ms、起動max4.651ms）。ASan/session95862と元生成10000/session9378、手書き/repeat等の旧長回帰は継続する。正式run対応表は/tmp/rust-vim-native-cursor-active-runs.json。
- 正式shell132初回は3差でterminal1。Nativeの0r redoで2つの本文位置ずれと空出力時の前位置mark差を観測した。前版の全132観測と比較すると、Rootの全132状態は作業temp path以外すべて同一であり、Native側だけ4caseが変化していた（同-shell-baseline-proof.json）。空出力の同じ3尾×12の36対照は全一致し、元の入力/assert/observerを変えずに全132を再検証すると成功した。後続filter/bytes/exec/PTYも別runで成功。初回と原因未確定を保持し、全CI成功へ一般化しない。
- 待ち時間に描画の追加96をRoot固定binaryで観測し、87差を/tmp/rust-vim-native-cursor-view-probe.py/.jsonへ全入力/assert付きで保持した。次の独立項目として、remoteなしのlocal worktree /tmp/rust-vim-native-cursor-view-worktreeでのみ不正byteの表示境界とpartial cursorの画面位置を試作した。投影だけで18差、表示位置も加えて96全一致し、元3744・Core/Engine/View全test・公開display2 test・旧2295/10371画面も成功した。Rootには未反映で、patch/planは同-native-cursor-view-next.patch/同-plan.json。Root source510/38binaryは不変である。次に適用する場合はCore更新後の新ASan/性能/全回帰を改めて必要とする。

- 元seed10000/session9378はterminal0で全件一致し、旧全状態566・置換確認/実保存・codec・191undolist/809undo/969global/1288normalも正式成功。元手書き2671+78mark+36prepared+853block+480special+設計2差は成功し、session6416が元repeat2943を継続する。残る正式runはrepeat2943とASan/session95862で、終わる前に全成功とはしない。
- 次の独立描画patchは全128byteを含む画面2016（元96を先頭に保持）と旧2295/10371、元motion3744、Core/Engine/View全test、公開display2 test、workspace全targets/allfeatures clippyに成功。8桁を要求した最初の追加probeはNativeが実際に12桁を返して640件の画面寸法が異なったため、その全2016観測を保持し、NativeとRootが同じ12桁になる設定と寸法assertで検証した。Root本体や旧Corpusは変更せず、同-view-next.patch/plan.jsonへ7fileの次差分を保存した。
- 依存グラフの無循環・EngineからExへの逆依存なし・ropeyはCoreのみ・tokioは実行ファイルのみの制約と、Engineの時刻値Duration以外にclock/I/Oが増えていないことを照合した（同-cross-rules.json）。Ropeの実本文代入はapply_rawに限り、新adapterのRope編集は局所preview cloneだけである。source510/38binaryも再照合して不変。

- ASan/session95862はterminal0で1,801秒・5,675,908回・artifact0/source25/lock不変を完走。Ex純粋parser3source/targetの同hashを再照合して同-native-cursor-parser-fuzz-proof.jsonへ保存し、parserチェックを完了へ戻した。監査はerrors=[]/pending=[cursor-handwritten]。最後のrepeat2943は元session6416で進行しており、/procの子fixtureが切り替わっていることを確認した。途中で再起動/縮小しない。

- 最後の元repeat2943/session6416もterminal0で完了し、今回の全正式groupを元handleでterminalへ追跡した。最終監査/tmp/rust-vim-native-cursor-audit.pyはPASSED_NATIVE_CURSOR_COMPONENT_GATES/errors=[]/pending=[]。source510/38binary・旧test/fuzz/script/CI旧列/依存/閾値/known differences/人待ち5件を保持した。全goal active/PARTIAL/whole_ci_succeeded=false/goal_complete=false。
- 別worktreeだけの追加反証として、特殊register8種×不正byte8種×put/save/undo/redoの256を観測し19差を保持した（同-native-cursor-prepared-put-probe.py/.json）。本文byteは一致し、非正規NULをpartial Pした後の6 cursor列と、合成文字put13列が異なる。Rootの旧2field driverには未接続なので、本体での成功/失敗件数に混ぜず次の必須調査とする。optional prepared-register driverは同-native-cursor-prepared-put-driver.patchへ別保存し、描画patchとは分ける。

## 原byteの描画と貼付け位置（2026-11-09、実装中）

- 前turnはe1e3aeeのcommitと1336 Rust/元Corpus/1801秒ASan/性能/監査を伴う進捗あり。作業指示/現在/次/末尾とclean treeを読み直した。今回も全M0-M5/latest clone、旧Corpus/閾値、人待ち5件を保持する。
- 次のT2は不正byteの表示単位とpartial cursorの画面位置、特殊register put後のhead補正。別worktreeの7file patchを検査し、まず公開display testと2016画面scriptだけを本体へ追加した。actual Rootの2016を先行比較し、API未存在のcompile失敗だけへ依存しない。optional register aの3fieldをbyte-motion-driverへ追加し、旧2field入力/出力を保持してRoot256の再現へ進める。
- 原因と予測: 単独不正byteの代理Latin文字が後続markと同じ書記素になるためglyphと表示列がずれる。表示用投影ではその不正byteだけを分け、完全な原UTF8/C1の既存結合は保持する。Nativeが保持したscalar途中cursorは画面上の次の表示単位へ写す。putはレジスタ単体の最後の書記素を選ぶのでなく、貼付け後の本文で最後の物理byteからutf_head_offを求め、NUL位置ならadjust_cursor_eol相当を行う。最初の2016/256を全入力/assert付きで保持し、同じ比較の全成功を目指す。

- actual Rootの先行結果は画面2016中1611差・prepared put256中25差で、前版の別worktree19差と区別して同-display-root-*.jsonへ保存した。putの公開3 testは全て実行時に失敗した。Source後のhead/EOL補正へ変えると3testと同256が成功し、元256を先頭に保持して全128byteへ拡大した4352も成功した。
- 表示用投影を不正byteだけcontrolへ分け、完全な原UTF8/C1の結合を維持した。最初の2016は成功したが、貼付け後相当の288画面を追加すると、scalar境界にある2個目の合成文字cursorで18差を検出した。scalar途中だけでなく、Nativeが保持する書記素群の内部位置も次の表示単位へ写し、全2304（元96/2016を先頭保持）が成功した。公開display3 testを保持する。
- Nativeのregister.cは貼付け後の行の末尾物理byteからmb_head_offを求め、op_endを設定してからadjust_cursor_eolでNUL cursorを左へ戻す。Rootもこの順でcursorとoperation markを計算し、レジスタ単体の先頭を事前選択しない。通常Unicodeの意図的な書記素差2件は変更せず全回帰で検証する。
- 全状態192へ、ex-driverのbyte_registers/observe_register_bytesとNative観測のregister_bytes flagを追加した。原byte・Nativeの文字列表現・全mark/history/4実file/optionを比較する。旧mapping_referenceは新引数default Falseと2つのopt-in block以外のASTが元e1e3aeeと同一であることを同-display-observer-default-proof.jsonへ保存した。旧input/assertは保持し、既定観測を変えない。
- Core/Regex25sourceの新ASanはdisplay-fuzz-run/session19582で開始し、source不変を照合した。新全状態192/session13166と、実Mainでレジスタをyankする96PTY/session70081は予備検証中。最後の正式build/source-binary固定と旧全回帰はこれから。

- 新workspace testで、追加したinner-mark単体testのF5期待headが誤っていることを検出した。1mark時と2mark時では宣言長と元pointer距離が異なる。固定3995のcursor(1,5)とNormal終了補正を8値で観測し、80/BF/C0/DF/E0/FDは原col4、F5/FFは原col1を確認した（同-display-inner-head-native-oracle.json）。既存6入力を削らず8入力へ拡大して期待を修正し、公開3 testは成功した。元workspace失敗logは保持し、runtimeのCore/Regex25sourceは変えない。
- 最初の画面2016 targetは後続の結果と重なった。初回失敗logは保持し、e1e3aeeをremoteなしの別worktreeへ展開して全2016を専用出力へ再現し、1611差を保存した。元96の全入力/Native/Root fieldが同じことも照合した。以後baseline/green/formalを別名へ分ける。

- 最終build/checkの2回目は1342 Rust/ignore0・fmt/clippy・拡張無効/有効build・alltargets/release/bench no-runを成功した。source516/38binaryを同-native-display-frozen-*.jsonへ固定した。正式run表は同-native-display-active-runs.json、新2304/4352/192/96と旧Cursor3744/288/96・旧Word/Case/UTF8 units・置換/codec等は成功した。
- 初回formalはregex controlsの既定60秒timeout、filename bytesの既定30秒timeout、Native shell redirectionのstate未生成で非0終了した。入力/assert/制限/本体を変更せず、同じ完全12030/9443/96を切り分けると全成功した。未実行だったRegex後続とshell後続も別runで成功。初回log/resultと原因未確定を保持し、全CI成功へ一般化しない。Code変更後の再実行へ読み替えない。
- 新ASan/session19582はterminal0、1801秒・6,375,032回・artifact0/source25/lock不変で完走した。純粋Ex parser3source/targetの同hashも照合し、parserチェックを完了へ戻した。監査はerrors=[]/pending=[screen-generated,screen-handwritten,screen-states]。元seed10000・元手書き成功後のrepeat2943・旧全状態566の末尾だけを元handleで追跡する。

- 最後の元seed10000/session61613、元repeat2943を含むhandwritten/session11255、旧全状態566/session64012もterminal0で完了した。全27の正式/切分け/ASan handleを元handleでterminalまで追跡し、監査/tmp/rust-vim-native-display-audit.pyはPASSED_NATIVE_DISPLAY_COMPONENT_GATES/errors=[]/pending=[]。source516/38binary・旧入力/assert/CI旧列/依存/閾値/known differences/人待ち5件を保持し、mapping_referenceは既定経路のAST同一を証明した。全goal active/PARTIAL/whole_ci_succeeded=false/goal_complete=false。
- 待ち時間の次項目調査として、固定3995の++badをNativeだけで375観測し、同-next-bad-policy-native.jsonへ全u32行/encoding/format/eol/bom/bin/ro/保存byte/書込errorを保持した。read error0、write error19は観測結果でありRootの成功とはしない。UTF8 keepのro0・CP932/EUC keepのro1/変換失敗、CP932/EUC EOFの未完suffixは置換指定でも捨て、keepでは原byteを保つ差を確認した。本体Sourceは固定中に変更しない。

### ++bad の実装開始

- dc8da9d/cleanから、要求所有FileIoOptionsへKeep/Drop/Replace(u8)を追加する。範囲は復号・Ex指定・一時shell入出力・保存時の指定検証、binary/++edit/追加codec/UI遅延は別残件。新しい失敗先行testは未定義APIで失敗し、実装後の最初の5件は成功した。予測はUTF8 keepで原byte/警告なし、CP932/EUC keepで末尾原byte/警告あり、候補再試行は指定の有無で不変。
- Native構文15値を観測し、KEEP/DROPの大小混在とASCII1byteを受理、空/複数byte/Unicode置換を拒否することを固定した。元375のRoot照合は25差。完全な非正規3〜6byteの自動UTF8受理漏れと空ファイルの誤往復警告を切り分け、dc8と同じfileio hashのe1e3別checkoutでも5入力を実行して再現した。追加2testの失敗を保存後に修正し、元375は全一致した。資料は/tmp/rust-vim-bad-{original-375,preexisting-baseline,preexisting-source-proof}.jsonとnative-regex-bad-*.log。
- 拡大670×25の新比較は実行中。Native readonlyとの単純一致は、設計書§往復検査の「保存byteが変われば警告」と矛盾するため、その差を成功へ読み替えず独立した設計oracleへ修正する。Native readonlyと実保存byte自体は全件保持する。非scalarのu32観測はStringでは表現できないため、既定出力を保つopt-in観測を追加する。CP932私用領域の再符号化拒否は実byteの実装差として切り分ける。元入力/assertは削らない。

- ASCII printable94の追加調査でquote/bar/backslashの3実装差を検出した。Nativeは++optを消費してからshell/bar/commentを処理する。純粋argument_endと実行層のtoken境界を同じskip_cmd_arg相当へ合わせ、quote/barの受理・backslash+spaceの拒否・後続bar・shell内barを追加testで固定した。最終1351 Rust/ignore0と全buildは成功した。新構文104も成功。実際の3差資料は/tmp/rust-vim-bad-ascii-probe.json、失敗先行はnative-regex-bad-delimiters-fail-first.log。
- この追加修正中、旧388の途中でex-driverを更新した。途中結果を/tmp/rust-vim-bad-old-file-encoding-before-delimiter-fix.jsonへ保存し、当該子PIDだけへSIGINTを送りfinallyでNativeを閉じた。中断runを正式成功とはせず、最終source525/39binary固定後に全388と後続を新handle35786で再開した。他の最終runと元handleは/tmp/rust-vim-bad-active-runs.jsonへ記録する。純粋Ex3sourceは変わったためparser fuzzチェックを再び開き、追加seedを保ったASan1800秒をsession51921で実行中。

- 最終の旧388+保存16/UTF8 byte10/改行84+6/旧PTY11+9、shell96/132/60/28/9と14PTYも全て元handleでterminal0まで追跡した。最終225はsession72690/0、旧fileは35786/0、shellは11612/0、性能56528/0、新項目8075/0、旧codec73523/0。追加のquote/barの8PTY診断/session46492も成功し、元36入力は変更していない。現監査のpendingはbad-final-ex-fuzzだけでerrors=[]。
- 継続用: 純粋Ex fuzzの元handleは51921、状態/tmp/rust-vim-bad-final-ex-fuzz.json、logは同.log、active/closed handleは/tmp/rust-vim-bad-{active-runs,closed-handles}.json。source525/39binary固定は同-bad-frozen-*.json。sourceへの追加変更は行わず、1800秒以上の完走後に元handleをterminalまで追跡する。python /tmp/rust-vim-bad-audit.pyがPASSED_BAD_POLICY_COMPONENT_GATESになった後だけ、/tmp/rust-vim-bad-finalize.pyで実測を文書へ反映できる。最後にdiff/保護file/hash/追加seedを確認して項目単位でコミットする。全goalは未達のまま継続する。

- 最終検証は全て元handleでterminalまで追跡した。/tmp/rust-vim-bad-active-runs.jsonの全正式runはexit0、監査はPASSED_BAD_POLICY_COMPONENT_GATES/errors=[]/pending=[]。最終1351 Rust/ignore0、新16750/1880/104/225/36保存/36PTYと旧codec/388全状態/format/shell/PTYは全成功。ソース525/バイナリ39のhashは固定以後不変。生性能は/tmp/rust-vim-bad-final-performance-samples.json、fresh Criterion10指標は同-bad-final-bench-proof.json。open max303.724788ms、入力p99最悪0.618070ms、起動max3.824957ms。
- 純粋Exパーサの新ASanは1801秒/35,700,938回/artifact0/source3/lock不変で成功し、同-bad-parser-fuzz-proof.jsonへRegexの同hash証拠と分けて保存した。追加seedは既存seedを保って加えた。今回の復号/Ex実行runtimeをfuzzしたとはしない。
- 次のNative-only調査は読込1152・保存576・shell192・read ++edit3840・missing20・reload24を保持した。計算上の成功件数へ数えず、Root未実装/未比較として/tmp/rust-vim-next-binary-plan.jsonへ残す。read ++binの永続化とwriteの一時性、tempfileとpipeの差、明示codec/format、BOM、++editのmetadata更新を独立に実装・検証する。全M3/M4/M5/latest clone全CI・リリースは未達でgoal activeのままとする。

### ++edit の実装（9bf875c後）

- T2の形は/tmp/rust-vim-read-edit-brief.json。先に++editのmetadata採用を実装して、同じbuffer設定所有を後続binaryへ使う。read_editは要求単位、FileOptionsは既存BufferFileに保持し、無名/未load bufferだけfallback mapで保持する。pub file_options getterをsave/shell/observerから使う。偽のBufferFile/pathを作らず、元fileのstat/recovery/警告を保持する。FilterResultには任意のdecode optionsを加え、旧5testfileの11 literalへNoneを機械的追加しただけで、元input/assert不変を同-read-edit-filter-result-migration.jsonへ保存した。
- 失敗先行の新testはAPI未定義で失敗し、初期3testは成功した。Normalの空bufferに:rすると元の空行が残る。-esはex_readが特別に空行を削るため、batch由来の期待は誤っていた。既存e1e3別checkoutのloading/shellが9bfと同hashで、通常read/file-shellは旧Rootも先頭空行を保持することを実行した。固定Nativeの実PTY2件も同じ本文/cursorを返した（/tmp/rust-vim-read-empty-mode-diagnosis.json）。このため既存の本文処理は変えず、追加test期待を通常Nativeへ合わせた。
- 新scripts/differential-read-edit-options.pyは8入力×5codec×4ff×4bad×2flagの非binary全1280を実Nativeと実Root保存へ比較し、予備成功した。元Native3840はbinaryを含む未比較資料として保持し、1280へ縮小したとは数えない。binary自体は次の残件。
- 失敗時の追加24観測で、++editはmissing/permissionでffだけをopen前に変更し、directoryではffも保持することを確認した。初期の「全失敗で設定不変」という案を棄却し、I/O側file_read_initial_formatからEvent::FileReadInitializedを送る。Engineはpendingのrequest/read_edit/read-purposeを確認し、ffだけを変更する。初期化後の失敗も、取消後の遅い通知も別に扱う。新failure script24の旧binary差8を/tmp/rust-vim-read-edit-failures-pre-init.jsonへ保持し、init実装後のunit/buildをsession17283で実行中。
- 純粋Ex3sourceは++editに続くfilename/!を残してparseする変更で更新した。既存fuzz seedは保ってfile-option-read-editを追加し、ASanの元handleは66277、結果/tmp/rust-vim-read-edit-final-ex-fuzz.json/log、wrapperはnative-regex-read-edit-final-ex-fuzz.json/log。30分終わるまでsource3を変更しない。Regex/Core25sourceは9bfのままで再度hash照合可能。今回の実行runtimeはこのfuzzの対象外。予備workspaceはclippyのcollapsible_ifを直してsession11258で成功したが、以後init通知を追加したため最新正式gateではない。

- init通知追加後は1357 Rust/ignore0・fmt/clippy・全feature/無効build/alltargets/release/bench no-runをsession65135で成功し、failure24もsession44880で成功した。pre-init差8は初期化後に解消。新24実PTY/session99074はfile/tempfile/pipeのLatin1/noeol/BOM/Macと元file保持/termiosを独立byte期待で全成功した。追加undo後1280のmetadata/保存はsession86178で予備成功。
- scripts/differential-read-edit-states.pyの予備388は最初の288まで全一致。追加empty-buffer48でNative fixtureが空file、Root fixtureがLF1byteであることを検出した。旧templateのinitial+LFをそのまま使ったことが原因で、本文/履歴/保存先が一致していても保存元byte比較が失敗した。全field/inputを保持し、Nativeの実元byteとRootの準備byteが同一になるassertを追加する。予備runの元handle44396が終わるまで同じ出力を上書きせず、最終runは全388を実行する。source531/39binaryを一度固定したが、このscript修正後に全hashを再固定する。Rustの変更ではないので既存binary/performanceとのhash照合も保持する。

- fixture修正後の新388はsession18306、旧I/O388と後続は33329、旧shellは86788、旧bad全群は76852、direct新1280/24/24PTYは96764で実行。元handle表は/tmp/rust-vim-read-edit-runs.json。性能67005はterminal0で100sample×10/Criterionを成功した。全531source/39binaryを再固定した。
- file typeの追加境界でNativeが通常名のcharacter deviceを拒否することを確認した。新failure scriptは元24を保ち、/dev/nullへの一時symlinkの8条件を追加し、読込直後のmessageも保存前に別processで観測する32件へ拡大した。旧binaryは追加8が失敗し、/tmp/rust-vim-read-edit-character-before.jsonへ保存した。Rootはfile.metadata後・read_to_end前にNativeと同じ/dev/fd/数字（単独0/1/2除外）以外のcharを拒否する検査を追加したが、まだbuildしていない。新しいRust差分とfailure script変更で凍結source manifestは一旦古くなった。既存active比較中のbinaryを上書きしないため、現在の18306/33329/86788/76852/96764を元handleでterminalまで追跡してから新build/32全件/必要回帰/性能と再固定を行う。fuzzの純粋3sourceはこの変更の経路外で同じままなのでsession66277を継続する。

- 最後の新旧388を含む全最終runを元handleでterminalまで追跡し、監査/tmp/rust-vim-read-edit-audit.pyはPASSED_READ_EDIT_COMPONENT_GATES/errors=[]/pending=[]。device最終source531/39binaryは再固定以後不変。最新workspaceは1357 Rust/ignore0と全gate成功。新1280/32/24PTYと388、旧bad/I/O/shellを同じ最終binaryで再検証した。追加undo後1280も最終binaryで成功した。
- 純粋Ex3sourceは1801秒/50,326,531回/artifact0/source/lock不変で完走し、/tmp/rust-vim-read-edit-parser-fuzz-proof.jsonへRegex/Core25sourceの同hash証拠と分けて保存した。後続のI/O type検査は純粋parser経路外であり、runtime fuzzとはしない。
- 性能の生100sample×10は/tmp/rust-vim-read-edit-final-performance-samples.json、fresh Criterion10指標は同-read-edit-final-bench-proof.json。100MB open max270.448351ms、入力p99最悪0.519261ms、起動max3.457676ms。全goal/最新cloneの全CI/リリースは未達でgoal activeを継続する。
- 次のbinary API案は/tmp/rust-vim-binary-api-next-plan.json。binaryをBuffer-scoped OptionDefで所有し、原byte用の空fencとwriteの明示ff優先/BOM抑制を別に扱う。Native読込1152/保存576/shell192/missing20/reload24はRoot未比較のまま保持する。++editのfallback getter/初期化通知を基礎に、同じM3項目の残件を実装する。

### binary の実装（5cdcd2c後、進行中）

- binaryをbuffer-local設定とし、++bin/++nobinの読込時永続化とwrite時の一時性、空fenc、明示ff優先を実装中。Native-only資料1152/576/192/20/24は保持する。setlocal/setglobalも設定所有を区別する。新Rust5testは予備成功したが正式gateは未実行。
- 最初のRoot読込1152は本文/metadata/binaryが一致し、保存byte120差を検出（/tmp/rust-vim-binary-read-first-failed.json）。Nativeのb_no_eol_lnumは&eolと別に直前読込の末尾行を記録する。write576は準備本文/metadata/binaryのparityを全件assertした上でBOM18差（同-write-first-failed.json）。UTF8/Internal以外のBOM抑制とno-EOL行記録を追加して再検証する。元handle9972/88135はterminal1まで追跡済み。
- 最新no-EOL追加のcargo checkはRange所有のcompile失敗2箇所。修正後build中。元input/assertを維持し、正式成功/全CI/goal完了へ数えない。

- 予備1152/576とshell192の再比較はterminal0。shell初回の6差はpipeのCR除去がbuffer-local binaryを見ていなかったためで、明示++binはpipeで無視したまま継承bitだけへ接続した。EOF144初回はNative scriptの文字列連結に+を使いedit 0となったfixture誤りで全不一致。元全観測を同-binary-eof-first-fixture-failed.jsonへ保持し、修正後144は全一致。失敗条件192とreload24、空++enc=288も成功。
- missing20はread10一致/new edit10の空fenc差でterminal1。先行単体失敗を同-native-regex-binary-missing-unit-red.logへ保存後、missing時のdefault Encoding::Internalへ修正し4単体成功。比較binaryはまだ更新しない。fmt/clippy/workspace全feature予備gate/session13919もterminal0。
- 288全状態/session19975は継続中。48PTY/session75956は37番目pipe/crlf/++bin/localfalseのRoot保存中で10秒deadlineを超えterminal1。全raw/初回JSONを同-binary-pty-first-failed{,-last}.jsonへ保持。同じNative/Root条件の12反復診断/sessionは別名で開始し、原因をまだ成功や既知差異へ振り替えない。

- 48PTYの同じ失敗条件をNative/Root各12反復すると全24回が保存byte/終了/termios一致（診断handle69238 terminal0）。初回timeoutの原因は未確定で、元48を最終binaryで再実行する。288全状態は250件まで差0、setlocal/global追加42を含むscoped84はterminal0。
- 保存失敗後のno-EOL記録を追加3条件で反証すると、変換失敗と親directory欠落の2差を検出（同-binary-failed-write-marker.json）。directory拒否は記録を残すがbuf_write到達後は失敗でも消去する。保存側I/O helperと要求ID付きFileWriteInitialized通知を追加した。保存成功時の無条件消去は外し、後続readの新記録を古いsave完了で消さない。7条件への拡大scriptを追加し、再build/比較は現全状態run終了後。純粋parser3/25sourceはこの経路外で変更していない。

- 288全状態/session19975は全件一致でterminal0。全状態run完走まで使用中binaryを更新しなかった。最終全build/gateを開始する。追加のsave/read race単体は、read_commandがpending_save中のreadを既に拒否するためfixtureで失敗した。既存I/O guardは緩めず、save完了後の次readへ古い初期化通知を送るシーケンスへ直して同じ最終no-EOL assertを保持し、6test成功。初回logを同-native-regex-binary-save-read-race-unit.logへ保持する。

- 最終build/session83318は1367 Rust/ignore0・fmt/clippy・全feature/無効/全targets/release/bench no-run成功。source546/39binaryを同-binary-frozen-*.jsonへ固定した。新直接比較1152/576/192/144/192/7/20/24/288/84はbinary-direct-final/session26580で全成功。元48PTYの再比較/session63357も全成功し、初回timeoutの原因未確定を保持する。旧codec群/session1128も元handleでterminal0。
- 正式active/完了handle表は/tmp/rust-vim-binary-runs.json。ASan元19453/81085、新288全状態34325、旧++edit44201、旧I/O72286、旧bad95070、旧shell82134、性能97576を追跡する。性能の生100x10は同-binary-final-performance-samples.jsonで全基準成功（open max428.742628ms、input p99最悪0.956870ms、startup max2.893375ms）。Criterionは同じhandleで継続中。監査同-binary-audit.pyはpendingがなくなるまで正式完了にしない。
- 待ち時間の次項目Native-only alias480は同-next-codec-alias-native.jsonへ保持し、Root成功へ数えない。初回Native scriptはraw-string/loop構築誤りで0観測、元script/logを保持して修正後480を完走した。4既存codecのcanonical aliasと、ms932/windows-31j/sjisの名前保持、利用不能codecの空fenc fallbackを別課題として同-next-codec-alias-plan.jsonへ残す。

- 最終構文確認で新しい反例を発見。Native getargopt/checkforcmdはbinaryの最小3文字（bina/binarも可）を消費し、直後の非英字・非underscoreをfilename/!shell/bar/commentへ残す。Rootは4つの完全単語しか受け付けなかった。追加30件は20差でterminal1（同-next-binary-syntax-probe.py/.json、native-regex-binary-next-syntax-probe.log）へ全入力/観測を保持する。binary項目は未完了のまま。先のformal I/O群成功だけで閉じず、元ASan19453/81085と既存runをterminalまで追跡してからpure Ex prefix helperを修正し、Ex3sourceのASanを新しい30分runへ更新する。Regex/Core25sourceは変更しない。

- 最終新288全状態/session34325、旧I/O388+改行/保存/PTY/session72286、旧++edit1280/32/388/24PTY/session44201は元handleでterminal0まで追跡した。旧bad/session95070・shell/session82134・性能/Criterion/session97576もterminal0。新syntax30の20差を発見したため、監査にはbinary-syntax-finalの未実行pendingを追加して、現binary項目を閉じない。現在残る実行は元ASan19453/81085だけ（20:03:44Z/20:03:51Z開始）。両方完走後にprefix helperを適用し、最終source/build/凍結/必要回帰とEx新30分を更新する。最新の全goalはactive、commitはまだ5cdcd2c。

- 旧formal全runと最初のASanは元handleでterminal0まで完走。pure Ex3は1801秒/48,403,907回、Regex/Core25は1801秒/6,881,828回、各artifact0/source/lock不変。旧source546/binary39とhandle表を同-binary-before-syntax-*.json/同-binary-runs-before-syntax.jsonへ保持した。Exの旧成功をprefix修正後へ流用しない。
- prefix helperはNative checkforcmdの最小3文字・直後がASCII英字でもunderscoreでもない境界を共通化した。先行Rust2testは実行時に失敗（同-native-regex-binary-syntax-unit-red.log）、修正後8test成功。新scripts/differential-binary-syntax.pyは元30入力/assertを保持し数字filenameとcommentの20件・実保存byte assertを追加した全50で予備成功（session61042 terminal0）。旧反例30/20差は上書きしない。
- 現在のactiveは新Ex30分binary-syntax-ex-fuzz-run/session57278と新全build binary-syntax-final-builds/session44334。結果は同-binary-syntax-ex-fuzz.json/logとwrapper metadataへ出す。Regex/Core25は変更していないので最新6881828回の同hashを再照合する。新build成功後にsource/binaryを再凍結し、最終新旧比較/性能を最新binaryで更新する。監査/finalizerもsyntax50と最新1369test/新Exを必須に変更した。全goal active、binaryチェック未完了、HEAD5cdcd2cのまま。

- prefix修正後の全gate/session44334は1369 Rust/ignore0・fmt/clippy・全feature/無効/全targets/release/bench no-run成功。source547/39binaryを再固定した。新構文31764/直接85622/状態57786/PTY31771、旧++edit77558/I/O33056/bad11506/codec21810/shell41064、性能13558を元handleで追跡する。Ex新30分は57278。対応表は同-binary-runs.json、最終監査は同-binary-audit.py、文書確定scriptは同-binary-finalize.py（監査PASSED必須）。source/binaryを固定したのでこれ以後は変更しない。

- 固定版の次課題は/tmp/rust-vim-codec-alias-prototype（別CARGO_TARGET_DIR同名-target）へsource547をコピーして独立試作した。Rootは全hash不変。Nativeで確認した8別名の先行単体はutf_8で失敗、normalization後は単体成功し、8別名×5入力×binary2×edit/read2の160比較が全一致。prototypeの全rv-exテストも成功。差分は同-codec-alias-prototype.patch、証拠は同-proof.json、比較は同-compare.json。Rootへ未適用で正式成功件数へは含めない。新規prefix/ISO variantの全観測、Named SJIS/MS932/windows-31j、利用不能codec fallback、全gate/PTY/CI統合は次項目の残件。

- alias独立試作のcanonical候補101表記×5入力×binary2×edit/read2=2020をNativeへ追加観測した。最初のprototype比較はjapan系だけ120差（Linux NativeはEUC-JP alias）。単体も同じ不足で失敗し、対応表へjapanを足して全2020が一致した。元失敗JSON/単体logを保存し、Rootへは未適用。
- 次の独立M3境界としてDOS EOFの144観測で32差を検出（同-next-dos-eof-probe.py/.json）。binary有効48件は一致し、非binary/default16と明示nobin16で、Nativeが最後の独立Ctrl-Z行を無視する差だった。normalize_dosは5cdcd2cと関数本文hashが同一で、この境界を既存経路の残件として同-next-dos-eof-plan.jsonへ記録した（旧commitのruntime実行はしていない）。元file MVPは未完了のまま、既知差異/人待ちへ移さない。現在のRoot547固定版も変更しない。

- prefix修正後の全ASanと新旧正式runは元handleで全terminal0（Ex新1801秒/26,750,653回/artifact0/3source/lock不変）。source547/binary39とhandle表を同-binary-before-shell-*.json/同-binary-runs-before-shell.jsonへ保持した。
- shell I/O失敗後markerの追加4条件はtempfile2差/pipe2一致（同-binary-shell-spawn-failure-probe.json、childは両方未起動）。追加Rust単体も実行時失敗を保存後、RunFilterのno_eol_at_endをcaptureしてtempfile入力でmarkerを消費するよう修正し、完了時の二重消去を外した。原4を先頭にbinary=true4も加えたscripts/differential-binary-shell-spawn.py全8は一致。
- 現最新all gates/session21112は1370 Rust/ignore0・fmt/clippy・全build成功。source548/39binaryを固定した。Ex3/Regex-Core25は変更せず同hash証拠を照合した。最終spawn8はimmediate terminal0、syntax2192/直接56427/新288状態92897/48PTY27724、旧++edit77276/I/O15015/bad57934/codec99443/shell42337、性能47957を追跡する。対応表同-binary-runs.json、監査/finalizer同-binary-audit.py/同-binary-finalize.pyは1370・spawn8・最新Source548を必須にした。これ以後source/binaryを変更しない。
- 別の探索4件（同-binary-shell-failed-marker-probe.json）はunrepresentable Latin1入力でNativeが0xBFをchildへ渡し、Rootがstrict encodeでchildを起動しない差も含んだ。元assert/入力を保持して失敗のまま残し、起動失敗4の代わりとして成功へ数えない。Latin1 strict encode armは5cdcd2cと同じ既存処理で、M3 shell codec境界の未解決項目とする。通常fileの表現不可保護は維持し、必要なshell専用policyをNativeと設計から決める。

- 最終監査/tmp/rust-vim-binary-audit.pyはPASSED_BINARY_REQUEST_COMPONENT_GATES/errors=[]/pending=[]。正式全runは元handleでterminalまで追跡し、source548/binary39は固定後不変。追加/既存の全直接比較・全状態・実PTYと全Rust/build、性能100x10/Criterion10が成功。性能生値は同-binary-shell-final-performance-samples.json、Criterion hash/時刻/推定値は同-binary-shell-final-bench-proof.jsonへ保存。open max378.303021ms、input p99最悪1.218586ms、startup max5.511308ms。
- 新ASanはEx3source 1801秒/26,750,653回、Regex/Core25source 1801秒/6,881,828回、各artifact0/source/lock不変。新I/O runtimeのfuzz成功とは数えない。旧input/assert/CI列/依存/既知差異/人待ちを維持した。新codec Native-only960と独立prototype（alias2020/DOS144）はRoot未適用であり、全goal完了へ振り替えない。

- 最後の最終runは全て元handleでterminal0まで追跡し、監査PASSED_BINARY_REQUEST_COMPONENT_GATES/errors=[]/pending=[]を確認した。Source548/39binaryは固定以後不変。既存shell codec探索4を修正後にも同じassertで再実行すると、marker自体は全4一致、残る2差はNative childへの0xBF入力とRoot strict encode拒否だけになった（同-binary-shell-failed-marker-after-input.json、wrapper binary-shell-codec-residual terminal1）。この残差を成功へ数えずM3 shell codecチェックへ残す。
- DOS EOFは別コピー/tmp/rust-vim-dos-eof-prototype、別target同名-targetで3単体/144 Native比較が成功した。先行単体失敗とends_with API型間違いのcompile失敗を保存し、Rootへ未適用。次のRoot適用用diffは同-dos-eof-prototype.patch、証拠は同-proof.json。alias prototypeのpatch/2020一致も別に保持し、Rootの新しいshell marker処理をprototype全体で上書きせず、必要なfile単位差分だけを取り込む。

- stage後の再監査では新規testを旧commitへgit showして例外になった。baselineの既存path集合に旧test比較を限定し、新規1370件の実行結果/新規corpusは別の既存gateで検証したまま、再監査をPASSED/errors=[]/pending=[]で完走した。旧testのstrip比較・入力/assert・CI順序のチェックは維持した。

### DOS EOFの独立Ctrl-Z行（1538338後、実装中）

- binaryを153833864abe7f0bf79933cdbf35f026ad34e6f5へcommitし、postcommit clean/PASSED_BINARY_REQUEST_COMPONENT_GATESを再確認した。全goalはactive/PARTIALで、次の未完了DOS EOF項目を選ぶ。
- 独立prototypeの3単体をRootへ写して実行時失敗を保存後、DOS正規化後の最後の未完行がliteral Ctrl-Z1文字で、binaryが無効な場合だけEOFとして除外する。ended-in-newline/logical-emptyは別に保持し、Ctrl-Z-only/BOM+Ctrl-Z-onlyもendofline trueとする。途中のCtrl-Z、Mac/Unix、binary、raw/overlong表現を一括で落とさない。新3単体は成功した。元normalize_dos本体と他codecは変更しない。
- scripts/differential-dos-eof.pyは元144の順序/入力/assertを先頭へ残し、Auto/空enc/4codec、bad=keep、Unix/Mac、BOM/raw/NUL/overlong、bin/nobinとedit/readの全3168へ拡大した。初回は16差で、Nativeのfencs準備を指定し忘れたためAutoだけlatin1とeuc-jpが異なっていた。本文/実保存byteは全一致。元全観測を同-dos-eof-first-fixture-failed.jsonへ保持し、設計の4codecをNativeへ明示した後の同3168はdos-eof-second/session67747で全成功した。
- 新144全状態の最初は10差でterminal1（session16654）。本文/設定/履歴/mark/register/元fileは一致し、Nativeの新edit先だけfixeolがglobalのtrueを継承し保存byteへLFを補完した。元setupがsetlocal nofixeolだけになっていたため。元全観測を同-dos-eof-states-first-fixture-failed.jsonへ保持して、Native globalもnofixeolへ設定し、全ケースでlocal/global0の追加assertを入れた。同144をsessionで再検証中。32実PTY/session52258も継続中。どちらも終わるまで使用中binaryを更新しない。

- dos-eof-states-second/session26150は元144全状態/履歴/mark/register/設定/実保存byteが全一致でterminal0。Main32PTY/session52258も保存byte・元file・termiosが全一致でterminal0。Native global/local nofixeol=0の追加assertは全144で確認した。現在の全build/gateを開始し、終了後にSource/binaryを凍結して新旧正式比較/性能を実行する。

- 全最終build/session31829は1373 Rust/ignore0・fmt/clippy・全feature/無効/全targets/release/bench no-run成功。Source552/39binaryを同-dos-eof-frozen-*.jsonへ固定。正式3168/session1360、144全状態48987、32PTY73049、旧binary直接77034/I/O58966/bad64135/codec4665/shell57162/++edit3774、性能9699を元handleで追跡する。対応表は同-dos-eof-runs.json。両pure parser closure（Ex3/Regex-Core25）のhashは1538338で検証したものと同一で、I/O runtime fuzzへ流用したとは数えない。これ以後source/binaryを変更しない。

- dos-eof-final/session1360、144全状態48987、32PTY73049、旧binary77034/bad64135/codec4665/shell57162、性能/Criterion9699は元handleでterminal0まで追跡済み。生100x10は全基準成功（open max394.391977ms、input p99最悪0.844150ms、startup max3.164732ms）。監査同-dos-eof-audit.pyはerrors=[]、pendingは旧I/O58966と旧++edit3774だけ。両方の完走前に項目を完了へしない。

- DOS EOFの最終監査同-dos-eof-audit.pyはPASSED_DOS_EOF_COMPONENT_GATES/errors=[]/pending=[]。全正式runを元handleでterminal0まで追跡し、Source552/binary39は固定後不変。新3168/144全状態/32PTY・旧回帰・1373 Rust/全build・性能100x10/Criterion10が成功した。生性能は同-dos-eof-final-performance-samples.json、Criterion hash/時刻/推定は同-dos-eof-final-bench-proof.json。open max394.391977ms、input p99最悪0.844150ms、startup max3.164732ms。Core/Ex/Regex/parser targets/locks・元tests/scripts/既知差異/人待ちは維持した。

### canonical codec aliasと既存BOM読込の境界（f4ca850後）

- 別名read/edit2020と保存3030は全一致。shell3636の初回は12差でterminal1、元全観測を/tmp/rust-vim-codec-alias-shell-first-failed.jsonへ保持した。UTF8別名・BOM付きの既存buffer・tempfile read・++editなしだけで、canonical utf-8でも失敗する。fileio.cの!b_p_bomb条件を確認し、新しい228 Native/Root条件はfile6/tempfile6/filter2の14差（同-read-bom-context-first-failed.json）でterminal1。既知差異へ移さず修正する。
- 既存BOM状態を要求のkeep_bomへ所有させ、通常readだけ検出を省略する。edit/++editでは再検出する。shellはsnapshotのFileOptions.bomを使用し、pipeの原byte経路を変えない。先行Rust2単体はそれぞれ実行時失敗を保存後、別targetのgreen/session28521で成功した。RootのMain/ex-driverは実行中の224全状態/session32157のため更新していない。予備64実PTY/session49901は全成功した（BOM修正前binary）。
- shell wrapperのhandleはcompaction時に失われたが、child PID3104820の実生存を確認し再起動せず追跡し、同-native-regex-codec-alias-shell-first.json/logのterminal1を確認した。保存7116、BOM診断20186、単体2833/28521、PTY49901は元handleでterminalまで追跡した。

- 修正後の別targetで228 BOM条件/session84329とshell3636/session94425は全一致でterminal0。元224全状態/session32157も全一致でterminal0（修正前binaryのalias状態）。元224を保持してBOM状態12を追加した236全状態へ拡大し、最終Root版で検証する。80PTY/session24309は別targetで継続中。Rootの最終全build/session98782を開始した。全正式gateはまだ未達、現HEADはf4ca850。

- 最新最終build/session98782は1376 Rust/ignore0と全gate成功。Source562/39binary固定後は変更しない。正式の新direct59343/BOM19172/236状態31436/80PTY43989、旧DOS75761/binary94916/I/O44200/bad16151/codec77037/shell74458/++edit75786、性能20908を元handleで追跡する。対応表は/tmp/rust-vim-codec-alias-runs.json、監査は同-codec-alias-audit.py。現時点ではBOM228だけterminal0、その他pending。80PTYの予備24309も別targetで継続しており、正式PTY43989完了後のJSONと正式logで最終値を監査する。全goalはactive、HEAD f4ca850、未commit。

- 最終codec回帰/session77037も元handleでterminal0。監査はPENDING/errors=[]でSource562/39binary不変。BOM228と既存codec263168/65792/1294/17672は正式成功、236状態/80PTY・残り回帰/性能は未完了として保持する。

- 最終新direct/session59343（2020/3030/3636）、80PTY43989、旧bad16151/shell74458、性能/Criterion20908は元handleでterminal0。予備80PTY24309もterminal0。生性能は/tmp/rust-vim-codec-alias-final-performance-samples.json、fresh Criterion10指標は同-codec-alias-final-bench-proof.json。100MB open max443.425693ms、入力p99最悪0.872389ms、起動max3.405835ms。残pendingは236状態31436・旧DOS75761/binary94916/I/O44200/++edit75786。
- 待機中の独立Native調査は/tmp/rust-vim-shell-encode-native.py/.jsonの960条件で、Latin1だけ表現不可Unicodeを0xBFへ置換し、CP932/EUC-JPは変換失敗でchild未起動と確認した。Latin1の原byte/過長/未完suffixをNativeのbufwrite.cの2pass/rest保持でモデル化した240条件と、8192byte周辺の864条件は全一致。最初のboundaryモデルは最終chunkの論理長と割当て容量を混同してIndexErrorとなり、旧source/logを保持後、論理長を固定して容量だけ分けると240/864が一致した。Root正式成功へ数えず、/tmp/rust-vim-shell-encode-prototypeへSource562をコピーして別targetで先行単体を実行中。Root562/39binaryは変更しない。

- 正式236状態31436と旧DOS75761も元handleでterminal0。残pendingは旧binary94916/I/O44200/++edit75786だけ。独立shell Latin1試作は新Rust2単体のうち表現不可入力が実行時失敗後に成功し、専用driverでNative960条件（file I/O APIではなく実shell runner）とboundary864が全一致。wrapper compare/session72349、boundary13757をterminal0まで追跡した。Rootへは未適用。差分は/tmp/rust-vim-shell-encode-prototype.patch、元Root562sourceは全hash不変。

- canonical alias/BOMの正式監査/tmp/rust-vim-codec-alias-audit.pyはPASSED_CODEC_ALIAS_COMPONENT_GATES/errors=[]/pending=[]。全runを元handleでterminal0へ追跡し、固定Source562/39binaryは不変。新2020/3030/3636/228/236全状態/80PTY・旧全回帰・1376 Rust/全build・性能100x10/Criterion10が成功。生性能同-codec-alias-final-performance-samples.json、Criterion同-codec-alias-final-bench-proof.json。100MB max443.425693ms、入力p99最悪0.872389ms、起動max3.405835ms。全goalはactive/PARTIALのまま。次のLatin1 shell prototypeはRootへ未適用で、成功件数を混ぜない。

### shell Latin1変換（5e620bd後、進行中）

- Root先行単体/session81322は実行時IoErrorで失敗し、通常fileのstrict単体は成功。patchのruntime3fileだけを適用後の2単体はshell-encode-root-unit-greenで成功。計画は/tmp/rust-vim-shell-encode-root-plan.json。Rootのfileio::encode_outputは変更せず、shell専用encode_shell_outputからLatin1の8192byte/2pass/restを処理する。Ex960はshell-encode-real-ex-first/sessionで実行中。filterの準備はNative/Rootともedit→0read→末尾base削除で行い、旧prototypeのset fencに代わる実装済みの実Ex入口を通す。前後の本文/metadata parity・child入力・物理保存・元file保持を比較する。旧Native960/境界864/元4markerは別証拠として維持する。

- 実Ex960/session10728、境界864/session39816、元4markerはRootで全一致。新960のNativeと旧Native960は全入力/child/本文/metadata/error有無も一致し、同-shell-encoding-native-equivalence.jsonへ保持した（原byte NULの観測表現だけ正規化）。64状態5114と64PTY35937を追跡中。Main/ex-driverは予備比較版で、終了前に全target buildで上書きしない。新CI列は元順序を保持して5scriptを追加した。

- 全build/session74792は1378 Rust/ignore0と全gate成功。予備64状態5114/64PTY35937は元handleでterminal0。Source569/39binaryを固定し、正式direct71811/64状態28430/64PTY15873、旧shell27560/保存46169/binary69526/alias61644、性能50167を追跡する。対応表/tmp/rust-vim-shell-encode-runs.json、監査同-shell-encode-audit.py。旧復号/通常encoder/保存・Core/Engine/Exは同hash/同function本文を照合し、変更したshell経路の実行比較と区別する。これ以後source/binaryを変更しない。

- shell Latin1の最終監査/tmp/rust-vim-shell-encode-audit.pyはPASSED_SHELL_ENCODING_COMPONENT_GATES/errors=[]/pending=[]。全正式runを元handleでterminal0まで追跡し、Source569/39binaryは固定後不変。新960/864/4/64全状態/64PTY・関連回帰・1378 Rust/全build・性能100x10/Criterion10が成功。生性能同-shell-encode-final-performance-samples.json、fresh Criterion同-shell-encode-final-bench-proof.json。open max356.085437ms、入力p99最悪1.095567ms、起動max2.466709ms。旧decoder/通常encoder/CP932 encoder/保存・Core/Engine/Exはbyte/function hashを維持した。全goal active/PARTIAL。
- 待機中の次項目Native400は/tmp/rust-vim-named-japanese-codec-native.jsonへ保存した。Root成功へ数えず、SJISの5c/7e・波ダッシュ/並行線/マイナス/通貨記号・vendor拡張の変換差、ms932/windows-31jの名前保持、利用不能codecの空fenc/UTF8 bad処理を別に扱う。現計画同-named-japanese-codec-next-plan.json、Rootへ未適用。

### Named Japanese codecs（d147cfb後、進行中）

- 計画/tmp/rust-vim-named-japanese-codec-root-plan.json。先行Ex japanese-codec-unit-redはeffects=[]でterminal101、typed enum Sjis/Ms932/Windows31jとEx同義名を追加後のgreen/session81072はterminal0。新IOの最初68521はcompile101、次77568はSJIS offset差で実行時101、修正後japanese-codec-io-units-thirdは3test成功。Native400は元のまま保持し、利用不能80件は次のfallback残件であり成功へ振り替えない。新197376全1/2byte scriptは旧263168と同じ65792入力/観測fieldを3codecへ適用する。元script/test/assertは変更しない。Core file.rsを変更したため旧Regex/Core25の同hash証拠を今回の証拠へ流用せず、新ASan30分を実行する。

- 新197376の初回/session40852は1110差でterminal1（同-japanese-codec-units-first-failed.jsonへ全観測保持）。全差はSJISでEB〜EFを有効leadとして未完EOFへ残したことに由来し、NativeはEAまでをleadとする。byte単位の反例を追加し、width/単位判定をEAへ合わせて再build中。旧Native400のRoot比較/session71234は名前対応320が全一致、利用不能2名80だけ不一致でterminal1。その80を削らず同-japanese-codec-400-compare.jsonへ保持し、fallback残件へ残す。
- Core file.rsのenumは固定し、Regex/Core25をASanで新30分実行中。元handle68136、結果/tmp/rust-vim-japanese-codec-regex-fuzz.json/log、wrapper japanese-codec-regex-fuzz-run。Ex3の旧1801秒は同hashを別に照合する。実行中にCore/Regexの25sourceを変更しない。I/O runtimeはfuzzの対象外。

- Nativeのprefix追加確認11条件で、sjisのprefixはcanonical化される一方、ms932/windows-31jの8bit-/2byte-はfenc名に残ることを確認した。旧Rootは6差（名前保持4と利用不能2）で同-japanese-codec-prefix-root-before.jsonへ保存。単純なunit variantでは名前を失うため、Named2種だけEncodingPrefix(None/Bit8/Byte2)を所有し、Encoding::nameでNative名を返す形へ変更した。Copy/要求所有は維持する。新type再exportをengine/libへ出し忘れたcompile失敗14936を保存し、修正後のIO単体24839は成功。
- Regex/Core25の古い型のASanは対象PID3322772のcmdline/生存を確認してSIGTERMし、元handle68136でterminal1まで追跡した。理由は同-japanese-codec-regex-superseded.json。Core型を直す必要があることをNative反例で確認したためで、観測timeoutによる再起動ではない。途中のrunを30分成功へ数えず、prefix型を固定してから新しい名前のrunを開始する。
- EA lead境界修正後の全197376/session39900は全一致でterminal0。ただしprefix型の変更でDebug表示が変わるため、同一65792入力を再検証する。最初の1110差は保持した。

- prefix型の新しいRegex/Core25 ASanをjapanese-codec-prefix-regex-fuzz-run/session10284で開始した。結果/tmp/rust-vim-japanese-codec-prefix-regex-fuzz.json/log。Core/Regex25sourceはこれ以後変更しない。新build83058はterminal0。
- prefix型の全197376/session7300は全一致でterminal0。最初の8640/session75760は5328差でterminal1、全観測を同-japanese-codec-options-first-failed.jsonへ保持した。Nativeがcurrentを再利用してbin/metadataを持ち越し、-esのcursor末尾から読んだためRootの新規processと前提が違った。%bwipeoutとcursor(1,1)を明示し、全ケースで初期UTF8/BOM/DOS本文/cursorをassertして同8640をsession30395で再比較中。入力/観測fieldは減らさず、Sourceを個別の小directoryへ置いてrecovery scanの二乗コストを避けるfixture変更だけも加えた。
- 符号化比較はNative復号197376から得た全文字とLatin/Greek/Cyrillic・境界の文字を7つのNamed encodingへ渡す新script/session40796で開始。codec-driverの新--encode分岐は既定の旧出力を変えず、Nativeの実file writeへ比較する。前後の実Ex保存/全状態/PTY・正式全gateはこれから。

- Native初期状態を揃えた8640/session30395は全一致でterminal0。名prefixを含むbyte/metadata/保存の全fieldを維持した。最初の5328はfixtureの前提差でありRootの本文処理を変更していない。preliminary clippy/session55295も成功。
- 10244文字×7codecの符号化71708/session40796は8236失敗でterminal1。うち8203はv:errmsgのfilename付きE513を認識しなかった検査側の誤りで、実際のbyte差は33件。SJISのFFE0/FFE1/FFE2とMS932/Windows31jの¢/£/¬/‖/〜のNative one-way aliasが不足していた。元全観測を同-japanese-codec-encode-first-failed.jsonへ保持し、先行追加単体の実行時失敗後にSJIS3alias/共有CP9325aliasを実装する。エラー判定はE513のままfilename prefixも認識し、元文字集合を保持してplain CP932も追加した81952を再検証する。Core/Regex25は変更しない。

- filename付きE513を正しく認識し、SJIS3alias/共有CP9325aliasを追加後の全81952符号化/session91184は全一致でterminal0。先行alias単体は実行時失敗後に成功。追加plain CP932を含み、元71708の文字集合/入力は保持した。実Ex2160保存/session3037も表現不可時の既存target維持・一時binary/encoding/ff・元file保持が全一致でterminal0。
- shell read/write/++edit/tempfile/pipe1080/session74030と64全状態/session53983が全一致でterminal0。32実PTY/session56692を追跡中。Core/Regex25 sourceは新ASan10284の開始以後変更していない。予備比較後にworkspace全gate・必要回帰/性能・formal source/binary固定を行う。未commitで全goal active/PARTIAL。

- 予備197376/8640/81952/2160/1080/64全状態は成功した。32PTY56692のみ継続中。CIへ元の全行順序を保ってNamed7scriptを追加した。prefix型を固定したRegex/Core25の新ASan10284を追跡し、scope25のCore/Regexファイルは変更しない。Regex target以外のI/O runtimeをfuzzしたとは数えない。

- 新Regex/Core25 ASan/session10284は元handleでterminal0まで完走し、source25/lock不変・artifact0を確認した。結果同-japanese-codec-prefix-regex-fuzz.json/log。I/O runtime fuzzではない。
- 最初の全build/session3552は既存file_encoding_overrideの完全原UTF8保持テストで失敗しterminal1。SJISのEA lead修正を全置換した際に、別のUTF8関数のE0〜EFまでEAへ変えていた。差分レビューと既存テストのEDA080反例で原因を確認し、UTF8側だけ元のEFへ戻す。元test/assertは変えずに再実行し、全gateは新版で再実行する。Core/Regex25は変更せずASan証拠のscope外。

- 最新全build第二run/session9198は1383 Rust/ignore0・fmt/clippy・全build成功。予備32PTY56692もterminal0。Source579/binary39を固定して正式direct23400/64状態96115/32PTY34226、旧codec63373/bad17688/I/O77847/++edit47809/binary37157/DOS45950/shell23189/alias90107/Latin1 99484、性能25774を元handleで追跡する。対応表は/tmp/rust-vim-japanese-codec-runs.json。新Regex/Core25 ASan10284は1801秒/8,645,012回/artifact0/source25/lock不変。これ以後source/binaryを変更しない。

- 正式回帰old-bad/session17688は既存36PTYの9番目、Native edit/euc-jp/Xのq!終了待ちでterminal1。元JSON/last/rawを同-japanese-codec-old-bad-first-failed*.jsonへ保持した。終了predicateとassertがproc.pollを続けて呼ぶ競合が疑われるが未確定とし、固定binary/同入力/assert/timeoutの全旧bad群をold-bad-second/session89658で再検証する。Rootを変えず、元失敗を成功へ数えない。
- 待機中の独立Native400は同-fallback-availability-native.json。利用不能3名/二重prefix2は各40で空fenc、default/DEFAULTは各40でutf-8、8bit-default40は空fenc、utf-16le/koi8-rは各40で利用可能。次のfallbackで未知名を一括して利用不能にしない。Root未実装で今回の成功件数へ混ぜない。計画同-japanese-codec-fallback-next-plan.json。

- 新正式direct/session23400は197376復号/8640 option/81952符号化/2160保存/1080 shellすべて一致しterminal0。64状態96115/32PTY34226と旧codec63373/shell23189/性能25774も元handleでterminal0。性能100x10はopen max443.077937ms、input p99最悪0.848179ms、startup max5.311660ms、fresh Criterion10も成功。監査同-japanese-codec-audit.pyはerrors=[]で残る旧状態群をpendingへ保持する。
- 元旧bad全群の第二run89658は36PTYを含め全成功。追加診断59515は同Native edit/euc-jp/XとRootの24組を元predicate/assert/timeoutで反復し全成功した。元失敗は保持し原因は未確定、成功へ振り替えない。
- 次fallbackの独立Native missing30（同-fallback-missing-native.json）で、edit! absentは任意の利用不能名/二重prefixをfencへ保持し、read/read ++editのE484では元fencを保持すると確認した。空名を返す単一Unavailable enumだけでは表現できない。Root未実装、次計画へ残す。

- 正式新direct/64状態/32PTY、旧codec/bad第二群/shell/DOS/Latin1/IO/binary/++editと性能は元handleでterminal0まで追跡済み。監査同-japanese-codec-audit.pyはerrors=[]、pendingは旧alias90107の80PTYだけ。これを完走するまでNamed項目を完了にしない。

- Named Japanese codecの最終監査/tmp/rust-vim-japanese-codec-audit.pyはPASSED_NAMED_JAPANESE_CODEC_COMPONENT_GATES/errors=[]/pending=[]。全正式runを元handleでterminalまで追跡し、Source579/binary39は固定後不変。新197376/8640/81952/2160/1080/64全状態/32PTY・旧関連回帰・1383 Rust/全build・100x10性能/Criterion10が成功した。生性能同-japanese-codec-final-performance-samples.json、fresh Criterion同-japanese-codec-final-bench-proof.json。元old-badの失敗runは成功へ数えず保持し、同全群の第二run89658と追加24組59515の成功を別記した。旧input/assert/CI順序/依存/既知差異/人待ち5件は維持した。全goal active/PARTIAL。

### 利用不能codec fallback（f88be385後、進行中）

- 計画/tmp/rust-vim-unavailable-codec-root-plan.json。前ターンはprogressと分類する（Named実装/検証/commitでauthoritative stateを変更）。新Ex test unavailable-codec-ex-redは実行時effects=[]でterminal101。任意名をArc<str>で所有するEncoding::Namedを追加後、同-ex-greenはterminal0。空名のunit variant、global interning/固定長文字列、別buffer名map、全未知名を利用不能へ分類する案は棄却した。Core/Engine/ExへI/O/変換器依存を入れずRootで解決する。
- 所有型移行のcheck1〜6のcompile出力は同-native-regex-unavailable-codec-owned-types-check.logと同-unavailable-owned-check2〜6.logへ保持した。Copy消去後のborrow/moveを各call siteで診断し、読み取りはborrow、要求/snapshotを二つへ渡す箇所だけcloneへ置換した。既存testのinput/assertは維持し、.clone()とname参照取得だけを変更した。全workspace/alltargets/allfeatures/locked check7はterminal0。
- 新I/O5testの同-io-red/session36842は、fallback後のNamed残存2とE213/forced raw未実装1の計3実行時失敗。新fileio/named.rsはRAIIのiconv descriptorで名前の利用可否/一般変換をRootへ置く。利用不能readはInternalへ解決して既存UTF8/binary/bad処理を使い、missing newfileはまだ変換しないので要求名を保持する。saveは利用不能の非forceをE213、forceをInternal/BOMなしで既存transactionへ接続した。同-io-greenは5test全成功。これは一般codecの完全なNative互換を証明していない。
- Root driver build unavailable-codec-drivers-buildはterminal0。元400比較はunavailable-original400-first/session35430（同-unavailable-original400.json）へ、追加availability400はunavailable-availability400-first/session7888（同-unavailable-availability400.json）へ開始した。元80失敗資料同-japanese-codec-400-compare.jsonを上書きしない。prefix2、missing30、通常/force保存240ずつ、拡大bad/binary/BOM/ff/read-edit/shell/状態/PTYと全gateは未完了。

- 予備Core所有移行後のunavailable-codec-preliminary-gates/session83076は1389 Rust/ignore0・全gate成功。Core25の新ASan build27018はterminal0、run15395を開始しchild3511759の実cmdlineを複数回確認した（同-unavailable-codec-regex-fuzz.json/log、開始00:59:04 UTC）。対象Core/Regex25sourceはこれ以後変更しない。I/O runtime fuzzではない。
- 原400/追加availability400第二49143は全一致。初回availability400はdefault/DEFAULTだけ80差でterminal1、元全観測を同-unavailable-availability400-first-failed.jsonへ保持し、先行Ex default単体失敗後にUTF8へ解決して修正した。元prefix11/missing30の初回はobserve_message flagを指定せずKeyErrorでterminal1。元scriptを.first-failedへ残し、flag追加だけで同全件が第二runで一致した。
- 一般codec読込の新Native480/Root first55401は156差（UTF16/UCSの既定endian・BOM・不正列、UTF7のBOM）。同-named-generic-compare480-first-failed.jsonへ全観測保持。Unicode先行3testは実行時失敗。専用unicode.rsを入れた最初36925はBOM出力のpatchが元blockへ適用されず1失敗、実blockを確認してNamed BOM出力を追加した第二38011は3test成功。全480の第二85642は全一致。Unicodeの逆方向変換とNative UTF8の非スカラー保持を扱う。chunk境界/追加encodeの検証はまだ必要。
- 元force240/unforced240を合わせた保存480の最初はro観測に未実装optionを指定して失敗。roundtrip_warning専用の任意観測flagをex-driverへ追加した第二33597は、成功メッセージ「保存しました」をerrorへ数えた382件とLatin1の24件で失敗。元全観測同-unavailable-write480-first-results-with-message-fixture-error.jsonを保持し、正しい成功メッセージ分類後の第三88748は24差。これは既存known-differencesに記録されたLatin1表現不可拒否だった。一時的に通常saveへshellのBF policyを接続して第四80763では480一致したが、この一時版は設計違反であり正式成功へ数えない。
- Latin1通常fileの一時共通化は撤回した。元encode_shell_outputのbodyと通常saveのstrict呼出を戻し、誤った新testの期待も設計の拒否/既存target保持/新target未作成へ訂正した。原保護単体49814は成功。撤回はNative一致のために既存の意図的保護を失った誤りを訂正するもので、既存181testのassertを変更していない。追加strict Native-unit単体はD800のproxy3byteを誤ってLatin1へ通す反例で失敗後、ByteTextの完全Native UTF8の値を検査するencode_latin1で第二48524が成功した。旧通常APIの表現不可拒否とshell BF policyは維持する。
- canonical60/alias61のLinuxデータをExへ置いた。追加Ex単体encoding-name-canonical-unit-redはUTF16で実行時失敗、green2538は成功。Native751表記（同-encoding-canonical-native.json）へRootを比較した15224は全一致。既存101別名と7codec全単位の正式回帰はこれから。
- 追加保存Native528（同-named-write-native528.json）は通常/force・binary・6Unicode/UTF7/ISO2022/KOI8/L1/unknown・Unicode/raw/未完/BOMを含む。Root第一83370は32差を同-named-write528-first-failed.jsonへ保持。stateful encoderの先行単体失敗後、iconv descriptorのshift stateと未完suffixを検査pass/実write passで共有し、green94519で成功。第二36134は44差（UCS2 8、UTF7/ISO2022/KOI8各4、Latin1 24）を同-named-write528-second-before-designed-protection-oracle.jsonへ保持。NativeのE513でtargetが空に壊れる例と、UCS2切捨て/Latin1 BFの例を、設計の表現不可拒否/原子的保存/ByteText由来の保持と照合する必要がある。未完8件を安易に既知差異へ移さない。現在Rootはその後のLatin1 strict Native-unit修正版。
- 拡大途中の全gate43266は1393 Rust/ignore0・fmt/clippy・全build成功。現最新gate17105（同-native-regex-unavailable-codec-current-gates.json/log）と既存Latin1意図的保護82872（scripts/differential-substitute-case-bytes.py）を実行中。結果を元handleで追跡し、終了前に使用中driverを再buildしない。正式source/binary固定・性能・CI追加・component commitは未実施。

- 現最新gate17105と既存Latin1意図的保護82872は元handleでterminal0まで追跡した。最新1395 Rust/ignore0・fmt/clippy・全feature/無効/全targets/release/bench no-run成功。Core25の15395は同じchild3511759の生存と実cmdlineを再確認し、開始後25source/lock不変。予備source checkpointは同-unavailable-codec-current-preliminary-source.json（正式freezeではない）。未commitのまま、次は追加保存528の設計に基づくoracleの切分け、shellのforce/error/read-edit、durable CI脚本、全状態/PTY/旧回帰/性能を進める。fallback/M3/全goalを完了へしない。

- 今回の前ターンは実装/1395 gate/Native比較のprogressと分類する。継続時に同Core ASan15395を元handleで追跡し、1801秒/8,118,820回・artifact0/source25/lock不変でterminal0を確認した。純粋Ex3は同hashの1801秒/26,750,653回を再照合した。
- 保存528のoracleを既存設計へ照合した。Literal一致ではなく、表現不可拒否（L1/UCS2）、変換errorで保存先を変えない原子的保存、Latin1の単独原byteへの1byte対応を独立した期待値へした。Nativeの全byte/error/本文/設定を保持し、具体的codec/値/元byteが該当する条件だけに適用する。通常fileのNative BF policyへの共通化は撤回したまま。原480+追加528を保持したscripts/differential-named-codec-write.py全1008/session90781は成功（厳密Native940、L1拒否40、UCS2拒否8、変換error保護12、単独byte保持8）。docs/design.mdの既存規則を明文化し、同じ設計理由の再現をknown-differencesへ追加した。未実装の容認ではない。
- shellの新1520/session13478は40差でterminal1、同-unavailable-codec-shell-first-failed.jsonへ保持。空bufferでもtempfileの利用不能codecを検査する24件と、ucs-bomのUTF8/UTF16 BOM認識16件だった。新2単体は実行時失敗後、空bufferもBOM/EOLなしで既存encoderへ通し、ucs-bomは実際のBOMでcodecを選び、親BOM状態にかかわらず検出するよう直した。green84388成功、同1520の第二22135は全一致。Nativeのbuf_writeではwrite!でもtempfileのforceはFALSEであり、bang用の別flagは追加していない。
- 新UnicodeのLoaded APIでBOM-onlyを論理空と判定しない不具合を先行単体で再現した。Core Loaded::is_empty_fileのBOM長をUTF16/UCS2は2、UCS4は4、既存UTF8等は3として物理Meta.lenを保持したまま修正し、green47479で成功。Core25 sourceが変わるため、直前の成功30分を新版へ流用しない。新build38473はterminal0、新run50412（同-unavailable-codec-bom-regex-fuzz.json/log、child3571963）は実生存/実cmdlineを確認して継続中。この開始後Core/Regex25を変更しない。
- scripts/differential-named-codec-units.pyのUnicode6/KOI8/UTF7/ISO2022/unknown/ucs-bom各65792、計723712/session69434は全1/2byteの本文u32/原byte/encoding/format/EOL/BOMが一致した。元の既存263168/197376 scriptは維持した。codec-driverの任意名受付を追加し、非スカラーも元の任意観測flagで数値化した。
- scripts/differential-encoding-names.pyは元751+ucs-bom6の757/session40824が一致し、missing scriptは元30を先頭に追加18を含む48が一致。追加の128全状態/session86190と48MainPTY89950も、全register/mark/history/設定/実保存byte/元file/termiosで成功。scripts/pty-unavailable-codec-write.pyの64MainPTY44038はempty/nonempty・write/write!・tempfile/pipe・binaryでchild未起動/入力byte・ACK復帰・保存・termiosが一致した。
- canonical60+任意名13の73名×16入力×bin2×bad4×edit/read/read-edit3、scripts/differential-named-codec-options.py全28032/session35935はUCS4 keepの6差でterminal1（同-named-codec-options-first-failed.jsonへ全観測保持）。末尾の未変換raw CRLFまでauto改行判定へ混ぜたためで、Nativeは変換済みprefixだけで判定していた。先行単体unicode-pending-format-unit-redは実行時失敗後、private ForcedDecodedへformat_prefix_lenを持たせUnicode/iconvのpending suffixを判定から除外した。Coreは変更せず、明示++ffは維持する。green7106は変更/既存6+7単体を含め成功。全28032の第二を実行中。
- CIへ新9scriptを追加し、f88be385の元CI全行/順序が残ることとPython構文を確認した。正式全gate・source/binary固定・全新旧正式比較・性能・component commitは未完了。newCore30分run50412を元handleで継続し、全goal/M3を完了へしない。

- 最新Rootへの保存1008のNative equivalenceを監査した最初は、元cp-932の列挙順だけが違っていた。データは削っていない。元順序へ戻した第二7403は全1008成功し、原480/追加528の全input/本文/設定/readonly/物理保存/error codeを元資料へ順序込みで照合した（同-named-codec-write-native-equivalence.json）。最初の誤った順序一致の仮定は保持する。現在clippy7399もterminal0。Native options第二51829、Core ASan50412はそれぞれ既存handle/childで継続し、restartしない。

- options全28032の第二51829は元handleでterminal0、全条件一致を確認した。Core BOM-only修正版のASan50412も元handleでterminal0、1801秒/8,157,218回・artifact0/source25/lock不変。新版だけを最新Core証拠へ使い、旧8118820回を流用しない。これで新直接/全状態/実PTYの予備は成功し、unavailable-codec-final-buildsで最終workspace/buildを開始した。終了後にSource/binaryを固定する。

- 最終workspace/build14740は元handleでterminal0、1401 Rust/ignore0と全gate成功。Source596/39binaryを固定し、正式direct72256/128状態24389/112PTY1953、旧codec47182/bad64175/I/O79072/++edit51407/binary31926/DOS74294/shell88470/alias17218/Latin1 9835/Japanese83212/意図的保護82271、性能81007を元handleで追跡する。監査同-unavailable-codec-audit.pyはPENDING/errors=[]。元CI列/旧181testのownership以外/既存codec関数/auto順序/pure parser証拠/依存/人待ちは保持した。これ以後source/binaryを変更しない。

- 正式128状態24389/112MainPTY1953と旧bad64175/shell88470、性能81007は元handleでterminal0まで追跡した。100x10/Criterion10は100MB max435.623398ms、入力p99最悪1.294201ms、起動max4.056748msで成功。監査同-unavailable-codec-audit.pyはerrors=[]、残pendingは直接28032を含む72256と旧I/O/++edit/binary/DOS/alias/Latin1/Japanese。source596/binary39は不変。

- 正式旧alias17218は236全状態まで全一致後、80PTYの30番目（Root/edit/JAPAN/nobin）の終了待ちでterminal1。元JSON/last/raw/log/metadataを同-unavailable-codec-old-alias-first-failed*へ保持した。raw末尾は正常なalternate-screen終了列で、predicateのproc.poll直後に同pollをassertする競合が疑われるが原因は未確定。Source596/binary39と元入力/assert/10秒timeoutを変えず、同じ旧alias全群を第二50423へ開始し、同一run関数のNative/Root16対照45954も追跡する。初回失敗を成功へ数えない。旧IO79072/++edit51407/binary31926/Japanese83212は元handleでterminal0。直接72256も継続し、component未完了のまま。

- 別名PTY失敗の同一run関数/入力/assert/timeoutで行ったNative8+Root8の16対照45954はterminal0、保存byte/元file/termiosが成功。初回原因は未確定のまま保持する。正式直接72256の設定28032も全一致し、現在保存1008以降を継続中。旧alias全群第二50423は元handleで追跡し、まだ成功へ数えない。監査に初回terminal1とraw保持・16対照の独立assertを加えた。

- 終了待ち競合をRoot未変更の決定的なfake processで再現した（同-unavailable-codec-alias-wait-race-proof.json）。元関数はpredicateのpoll(None)からassertのpoll(0)で正常終了を失敗とし、終了後にpredicateを再確認する候補は成功した。実PTY初回の原因確定とは分ける。正式freeze/第二全群を終える前に元scriptを変えず、component後にこの待機関数を退行検証付きで修正する候補へ残す。

- 利用不能encodingの最終監査/tmp/rust-vim-unavailable-codec-audit.pyはPASSED_UNAVAILABLE_ENCODING_COMPONENT_GATES/errors=[]/pending=[]。全正式runを元handleでterminalまで追跡しSource596/binary39は固定後不変。新全単位723712/設定28032/名前757/missing48/保存1008/shell1520/128全状態/112MainPTY・関連旧回帰・1401 Rust/全build・100x10性能/Criterion10が成功。原Native480+528は順序と全fieldを保持した。保存の940一致と68設計保護を分け、初回の失敗・一時的な設計違反BF policyは成功へ振り替えていない。生性能同-unavailable-codec-final-performance-samples.json、Criterion同-unavailable-codec-final-bench-proof.json。100MB max435.623398ms、input p99最悪1.294201ms、startup max4.056748ms。旧181testの変更は10fileのownershipだけでinput/assert/コーパス/元CI順序/依存/人待ち5件は維持した。全goal active/PARTIAL。

- 正式旧alias全群の第二50423は元handleでterminal0。読込2020/保存3030/shell3636/BOM228/236全状態/80PTYが通過し、初回と同じedit/JAPAN/nobinも成功した。初回17218は別資料へ保持したまま。最終監査と文書finalizer77864はPASSED/errors=[]/pending=[]でterminal0。次のPTY待機競合修正はこのcodec componentへ混ぜず、component commit後に進める。

### PTY終了待ち競合（eb0c742後）

- 前ターンはcodec対応commit/正式検証を完了したprogressと分類する。coding-debugで同じ原因を検索し、26 callable待機関数中23関数/21scriptで、predicate直後の生存確認が正常終了を拒否する競合を再現した。修正前退行testの最初は46失敗+select stub不足7error（同-pty-wait-red.log）、fixtureだけ修正した第二は46失敗/error0（同-red-second.log）。入力/timeout/既存assertは削っていない。
- 終了を観測したらpredicateを再確認してからreturnし、条件未成立の終了/10秒期限は引き続きassertする。初回greenは既存1行whileの機械置換でSyntaxErrorとなった（同-green.log）。当該1関数のindentを直した第二は5test/26関数/182条件が成功（同-green-second.log）。終了code0/7の競合、予期しないcode0/7終了、期限切れ、生存中のpump、初期成立を独立に検査する。全21scriptはwait以外のASTがeb0c742と同一。元CI全列に退行test1行だけ追加した。
- workspace gates57872はfmt/clippy/1401 Rust/ignore0でterminal0。実行コードと39binaryは不変、pure parser/fuzz/性能を新しいruntime検証へ振り替えない。source597を固定し、元の全21PTY scriptを4群88640/28262/28834/84167で追跡する。完走前にsource/binaryを変更しない。

- PTY待機の全4群88640/28262/28834/84167を元handleでterminal0まで追跡した。元21scriptの全corpusは成功し、ソース597/39実行ファイルは不変。最終監査84214はPASSED_PTY_WAIT_RACE_GATES/errors=[]/pending=[]。23関数の外のAST・元コーパス/assert・10秒期限・CI列・依存/人待ちを維持し、現在のruntime/perf/pure parser scopeはeb0c742のhashと同一。以前の実一過性失敗は保持し原因未確定のままとする。

### M3バッファ/ウィンドウコマンドのパーサ監査

- PTY待機競合をa04ef64へcommitし、postcommit cleanとPASSED_PTY_WAIT_RACE_GATESを確認した。次の独立したM3チェックとしてパーサのみの:b/:sp/:vs/:tabnewを既存証拠へ照合した。rv-ex/src/lib.rsの71〜74行にコマンド表があり、parse_nextは範囲・名前/省略形・bang・引数・barを共通経路で解析する。rv-ex/tests/parser.rsのnative_command_abbreviations_keep_their_existing_meaningsは4コマンドの短縮形/正式名を明示している。
- 現在のworkspace gate57872で当該parser.rs全17test/全1401 Rustが成功し、同じ既存binaryの当該単体を別に実行して1passedも確認した（/tmp/rust-vim-m3-parser-existing-test.log）。範囲/bang/Unicode引数/bar/逐次解析は同じ17testで検証済み。pure Ex3 sourceは直近1801秒/26,750,653回/artifact0の検証hashと同一。新たなruntimeやfuzzの成功とは数えない。
- パーサのみのチェックを完了へ更新し、仮の印を外した。:b/:sp/:vs/:tabnewの実体、分割/複数バッファ/タブのM4チェックと他M3チェックは未完了のまま。新しい実行コード/コーパス/assertの変更はない。全goal active/PARTIAL。

### M3 undo項目の最新コードでの監査（34985b4後）

- 前ターンはPTY競合修正a04ef64とM3パーサ監査34985b4を完了したprogressと分類する。次の未完了file MVPはreadonly実端末と残context/typeahead等の切り分けを必要とするため、独立するundo Ex項目も先行検証する。現在のscriptを読むとnumeric490+timed410であり、過去progressの809を現在の件数へ流用しない。元コーパス/入力/assertは無変更。
- 設計のundoツリー/:earlier/:later/:undolistを、900数値/時刻全状態、191一覧全状態、33時刻書式、54Main保存と42入力208画面で再検証する。workspace23389はfmt/clippy/1401 Rust/ignore0成功。source597/39binaryは34985b4と同一hashで固定し、正式numeric74194/time39561/list40431/PTY40379を追跡中。完走前にコードと使用中binaryを変更しない。
- readonlyの独立probe33837は通常0644/readonly0444×Native/Rootで、最初のxから150ms後のW10表示とtermios、続くiX入力、1秒超後の保存byte/元file/端末復元を観測する。Native change.c:change_warningとos_unix.c:mch_delayの1002ms/TMODE_SLEEP経路を読み、Mainの実入力で確認する。任意のdelayをRootへ足す前に、往復警告との既存の意図的な区別を保って原因を決める。

- undoの正式numeric74194/time39561/list40431/PTY40379はすべて元handleでterminal0。最終監査86212はPASSED_M3_UNDO_COMMAND_GATES/errors=[]/pending=[]。900数値/保存/時刻・191一覧全状態、33時刻書式、54Main保存/端末復元、208全画面が現在版で成功し、undo Exチェックを完了へ更新した。元ソース/CI/コーパス/assert/依存/人待ち5件は無変更で、性能/fuzzの再計測とは数えない。
- readonly probe33837の4観測は端末復元/元file/保存byteで成功したが、双方のparityはreadonly0444のW10表示とISIGの2fieldで失敗（同-m3-readonly-probe-comparison.json）。通常0644は全比較fieldが一致した。Nativeは150ms時にICANON=false/ECHO=false/ISIG=true、RootはISIG=false。入力iXは双方保存Xbcとなり、この入力を一律破棄するとNativeと不一致になる。最初の差を未修正のまま保存し、成功へ数えない。
- 欠落箇所のread-only調査ではrv-core::Loaded/FileMetaにもEngineのOptionDefにもreadonlyを伝える値がなく、Rootのpermission照合は保存側に限定されていた。Native change_warningはb_p_roと最初の変更/b_did_warnを検査し、ui_delay(1002,TRUE)→mch_delay→TMODE_SLEEPでISIGを有効にする。現時点の証拠は表示/端末状態の差を示し、SIGINT/生成入力・正確な待機時間の全仕様の一致までは証明しない。次の実装へ残す。

### readonly権限の要求所有（574192d後、実装中）

- 前ターンはundo監査/commit574192dとreadonly4実観測のprogressと分類する。coding-planでRootの権限情報とEngineのbuffer所有を調べた。別通知/event variant追加案は、通知順序と失敗/古いrequestの二重管理を増やすため棄却した。既存Loadedにpure dataのreadonly:boolを加え、既存FileLoaded/FileLoadedConfiguredとRootのload APIを通して一つの成功結果に所有する。FileMeta/FileOptionsと往復警告は変更しない。
- Nativeのset/local/global・rw/ro/missing・edit/read/++edit・reload67（同-readonly-state-native.json）で権限によるlocal上書きとreadでの保持を確定し、Native保存48（同-readonly-write-native.json）でE45/コピー/force解除を確認した。追加の無名force2条件では初回保存でもforceがlocal readonlyを解除することを確認し、既存のassociate判定を使う。
- 先行Ex readonly単体はro定義なし/不明optionで2実行時失敗（同-readonly-ex-red.log）。Loadedへboolを加えた後のloader単体は0444をfalseとする実行時失敗（同-readonly-loader-red.log）。Rootはfile handleのmodeの書込bitとaccess(W_OK)を読み、権限をLoadedへ格納する。Core/EngineへI/Oを入れず、missingはfalse、既存recoveryの上書き保護は維持する。新9Rust単体はload/reload/read/++edit・古いrequest/失敗・local/global・保存先/強制開始/failureを検証する。
- 最初のallgateは1409 Rustで成功したが、Native ex_cmds.cのreadonly検査が部分保存制約より先と確認した。追加の先行partial単体は部分保存errorで実行時失敗（同-readonly-partial-red.log）、E45 guardを先へ移した第二は成功。最新全gate77072は1410 Rust/ignore0・fmt/clippy・全feature/無効/全targets/release/bench no-run成功。
- durable scripts differential-file-readonly.pyは元67を先頭へ保持し、owner mode0464/symlinkを追加した109の本文/ro local/global/error有無/元byteが全一致。differential-file-readonly-write.py全48はro local/global/E45/保存byte/元byteを比較し、既存のLatin1拒否とEUC-JP変換error時の原子的保護を独立oracleとして保持した。Main8PTYはmode/明示setro/forceでE45と解除・保存byte・termiosが一致。W10の待機はこのscriptのscope外で、未実装の許容へ振り替えない。
- Loadedの58literal/38fileにfalseを機械追加した。旧186testfileの本文を厳密比較し、31fileのfalse行以外の入力/assertは不変（同-readonly-existing-test-proof.json）。新Core25のASan build88689はterminal0、run55598を開始してchild3857372の生存/cmdline/source25不変を追跡する。pure parserの30分検証であってreadonly I/O/runtime fuzzではない。
- 新3scriptを旧CI列の順序を保って追加した。新PTY waitも既存退行testと同じpump .02へ揃え、27実関数/189条件が成功。Source602の予備checkpointは同-readonly-state-frozen-source-pre-pty.jsonへ残し、正式Source603と39binaryを固定した。現在direct/旧関連回帰/性能・ASanを元handleで追跡し、どれも完走前に使用中source/binaryを更新しない。

- CIのDockerfileにUSER指定がないため、正式freeze後の次の検査として新規loader単体の0464ケースの期待値を実行actorへ照合する。0444はNativeがwrite bitなしとして常にreadonlyだが、0464は実UID/権限によってwritableになる。現在のUID1000ではNative/Rootともreadonlyで109比較が通過した。unitの4入力は維持し、rootでも同じPOSIX権限を検証できる独立した非破壊write-open観測で期待値を決める予定。Source603の全正式runがterminalになる前は変更しない。この検査が済むまでcomponentをcommit/完了にしない。

- 正式direct53781（109読込/48保存/8MainPTY）、旧bad70726、性能28125は元handleでterminal0。100x10性能は100MB max499.988992ms、入力p99最悪0.909619ms、起動max3.118072ms、fresh Criterion10も成功。全I/O回帰とCore25 ASan55598は継続し、ソース603/39binaryを維持する。監査/tmp/rust-vim-readonly-state-audit.pyは、全runとactorに依存する0464単体oracleの検証を完了条件に含める。まだcommitせず、W10/全goal未完了を維持する。

- 正式全群は元handleでterminal0を確認した。新Core25 ASan55598は1801秒/8,281,203回/artifact0/source25/lock不変で完走し、旧I/O47315/++edit31297/binary15558/alias63221/codecs75442/Japanese28417/bad70726も成功。W10の独立Native16観測48820は保存/元file/termios成功。Ctrl-Cは約0.140秒で待機を止めて削除/置換/normal/マップを未変更で中止し、通常は約1.006秒だった。iEscと履歴なしundoでも警告し、yank/未一致置換では警告しない。変更後sleep方式は棄却する（同-readonly-warning-next-plan.json）。
- 全正式run終端後に、新規loader単体の4入力を保ったまま、0444は常にreadonly、0464等は非破壊write-openの可否による独立oracleへ更新した。実行コードと39binaryは変更しない。actor-workspace-gatesの最初は新規2行のfmtだけでterminal1（同-native-regex-readonly-state-actor-workspace-gates.log）。指摘どおり折返しを整え、actor-workspace-secondを開始した。元失敗は保持し成功へ数えない。

- actor単体の修正後のworkspace第二45222は1410 Rust/ignore0とfmt/clippyでterminal0。ただし境界監査で、保存側check/file_write_initializesがmodeのwrite bitだけを見ており、0464でsetnoro後の物理書込不可を上書きし得る既存経路を発見した。追加の先行writer単体は0464で実行時失敗（同-readonly-physical-save-red.log）。両検査にも既存のfile_readonly（mode+access）を適用し、同-green.logは3単体成功。入力4モードを削らず、readonly時は開始通知なし/元byte保持、writable時は正しい新byteを検証する。
- 新workspace/allbuild47475は1411 Rust/ignore0・fmt/clippy・全feature/無効/全targets/release/bench no-run成功。保存scriptは元48のNative観測を保持し、0464のsetnoro/setro×force2を4件追加した52へ拡大。最新direct69555は109/52/8MainPTY成功。Source603初版の広い回帰完走資料は同-readonly-state-original-completed-audit.jsonとbefore-accessの109/48/8JSONへ保持し、後続修正後の全CI成功とは言わない。
- 現在の603source/39binaryを同-readonly-state-access-frozen-*.jsonへ固定し、最新の関連save/binary失敗回帰44726と100x10性能/Criterion95959を追跡する。初版からの変更はRootの保存guard、新規testのactor-aware oracle+writer追加、新規保存scriptの4条件追加だけ。Core/Regex25は変更せず新ASanの1801秒/8,281,203回を再照合した。最終監査は同-readonly-state-access-audit.pyへ切り替え、元監査も保持する。

- 最終版のsource603/39binaryはaccess-frozenのv2へ固定した。新Native109読込/52保存/8MainPTYは最新69555で全成功。旧48保存のNative case/結果/byteを先頭へ保持し、0464のsetnoro/setro×forceの4件を追加した。workspace47475は新writer単体込み1411 Rust/ignore0で全build成功。v2監査67112はPENDING/errors=[]、pendingは関連回帰44726と最新性能95959だけ。従来全Corpusの成功は修正前のv1として保持し、最新全CIの成功とは主張しない。

- 最新性能95959は元handleでterminal0、100x10/Criterion10が成功。100MB max340.095006ms、input p99最悪1.174656ms、startup max3.097705ms。残る最新関連回帰44726は388全状態の後半まで不一致なし。current run対応表は同-readonly-state-access-runs.json、guard付き文書finalizerは同-readonly-state-access-finalize.py。成功したNative16観測のコードと生rawは同-readonly-warning-native.py/.jsonへ保存し、W10実装の代用とはしない。

- readonly access最終監査はPASSED_READONLY_ACCESS_STATE_COMPONENT_GATES/errors=[]/pending=[]。v2のsource603/39binaryは固定後不変。109読込/52保存/8MainPTY・1411 Rust/全build・関連save/error回帰・100x10/Criterion10が成功した。性能生値は同-readonly-state-access-performance-samples.json、Criterionは同-readonly-state-access-bench-proof.json。100MB max340.095006ms、input p99最悪1.174656ms、startup max3.097705ms。初版の広い全I/O回帰はbefore-access資料へ保持し、v2全CIを主張しない。旧186testfileは31fileのfalse追加だけ、全旧入力/assert/CI列/依存/人待ち5件を保持した。Native16のW10観測は次実装の仕様証拠にとどめ、現在のW10成功へ数えない。全goal active/PARTIAL。

### W10の編集前継続の準備（1b0cc95後、作業中）

- 正式mainの変更はinput.rsのパース済みNormal dispatchをexecute_normal_commandへ移すだけ。消費/パースとbegin_change以降の実行を分け、後で再パースせずに再開する入口にする。移動bodyのtokenと元block外の完全一致を確認した。最初の抽出scriptはsentinel不一致で書込前に停止、次のfmtは新bodyの字下げだけを指摘し、cargo fmt後の正式gate68069はterminal0。変更前baseline69873もterminal0、両方1411 Rust/ignore0。
- 正式normal55230は1288全状態/元file、mapping56367は591全状態、PTY97951は割込/マップ/silentの元corpusでterminal0。生成M2の元session48683（label readonly-dispatch-generated）は10000全状態を継続し、source/script/input/binaryを変更しない。正式proofは/tmp/rust-vim-readonly-dispatch-proof.json。
- 独立Native batch77境界は/tmp/rust-vim-readonly-warning-boundaries.py/.json。最初は-esの初期cursorが末尾行だったため、その結果を同-before-cursor.jsonへ保持し、gg0とcursor記録を加えた第二（label readonly-warning-boundaries-cursor）はterminal0。物理待機/SIGINTの16PTY証拠と混同しない。空履歴のg-は警告/g+は非警告、setlocal roは未変更時の再警告を有効化/setglobal roは保持、silent呼出もwarningmsgを記録してonce状態を消費した。
- mainの正式検証とは別に/tmp/rust-vim-w10-workへdetached worktreeを作り、専用/tmp/rust-vim-w10-targetで試作中。新Effect/Eventだけのstubでreadonly_warning.rs先行8testは1成功/7実行時失敗（/tmp/rust-vim-w10-engine-red.log、session68659 terminal101）。実装後8成功（91693 terminal0）、mapping/:normalを加えた9成功（同-engine-nine.log）。Engine全test10529 terminal0。workspace check初回83941はRoot submitのEffect網羅性不足でterminal101、Main/headless submitとex-driverへの接続後39512 terminal0。
- Main12PTYの最初57965はrawにW10連続byteがないため観測失敗。Rendererが出すANSIを除くとW10表示が存在したので、派生harnessだけにANSI投影を追加し、元Native16と初回raw/結果（同-w10-pty-basic-before-screen-projection.py/.json）を保持した。第二73159はterminal0、全12でNativeのwarning/ISIG/保存byte/元file/exit/termios一致、通常待機0.8〜2秒/中断0.6秒未満を検査した。結果/tmp/rust-vim-w10-pty-basic.json。派生12は基本経路だけで、元16の置換/未一致の検証を置き換えない。
- 試作はまだmainへ戻さず、W10もチェックしない。Root signal復元エラー報告の最終変更後の再build/12PTY、全workspace gates、silent/reload/入力源、他のNormal/Ex/read/filterの継続を残す。clippy元session63631は進行中。

- 一時treeの新12Engine testは同-engine-twelve.logで成功、正式全gate41107（label w10-basic-gates）は1423 Rust/ignore0・fmt/clippy・全targets/allfeatures/no-default/releaseでterminal0。durable95308（label w10-basic-durable）は新script pty-readonly-warning-basic.pyのNative/Main12対、既存PTY wait28関数/196条件、readonly109読込/52保存/8MainPTYがterminal0。PTY中はgateの所有subtreeだけをSIGSTOPで一時停止し、95308のterminal0後にSIGCONTして完走させた。Main binaryの並行再buildは避けた。tmpのtargetは専用targetへの未追跡symlinkで、sourceに含めない。checkpoint /tmp/rust-vim-w10-basic-checkpoint.jsonは13source/scriptのhashを保持する。
- 追加footer probeはNative91662/Root85377ともterminal0で保存/元file/termiosと警告/ISIGは一致したが、警告後のyyでNativeがW10を残すのにRootは空白になる。比較/tmp/rust-vim-w10-footer-comparison.pyは1差の実行時assert失敗（同-footer-red.log/.json）。画面stateの所有とmessage寿命を切り分ける必要があり、cacheだけが原因と断定していない。最初のRoot29362はrawのANSI投影を欠くため観測時刻が違い、成功parityへ使わない。基本12対の成功を全画面一致へ広げず、試作をmainへ移さない。

- Normal dispatchの生成M2 session48683は10000/10000でterminal0。監査/tmp/rust-vim-readonly-dispatch-proof.jsonは元282入力/test/scriptのhash不変、変更前/後の1411 Rust/ignore0、元全formal6群のterminal0を確認しPASSED_NORMAL_DISPATCH_REFACTOR_GATES。元の各test/corpus/assertを削除/変更せず、チェックリストのW10は閉じない。
- 試作の表示寿命の先行Engine追加1件は実行時失敗（同-w10-message-red.log）→W10だけを通常入力で保持して13件成功。同-footer-after-message比較41749はfooter一致だがcursor2差でterminal1。先行View testも実行時失敗（同-w10-cursor-red.log）。Native/Rootの中断有無の独立probe81715では、Nativeは中断後も警告を残し本文cursorへ戻すのに対し、Rootは通常時status cursor/中断時message消去だった。
- Engineのmessage_keeps_text_cursorで完了後のW10を識別し、Viewはmessageを描画して本文cursorを保持する。中断で生成入力を捨てるときもW10を保持し、Mainの一時描画後は描画cacheを無効にする。新Engine14+View1は同-display-*-green.logで成功。durable scriptへ削除の完了/中断×警告後/yy後の4画面対を追加し、45288（w10-basic-display-pty）は元12Main/Native対とfooter/cursorの全比較でterminal0。元の失敗と初版の12対は保持した。
- 試作の最新15source/scriptを同-w10-basic-display-checkpoint.jsonへ固定した。全gate初回30128はfmt/clippy後、filename_paths.rs:509 quoted_expansion_reads_and_removes_its_temporary_outputのOption::unwrapでterminal101（同-native-regex-w10-basic-display-gates.log）。当該I/O実行sourceと旧testは変更していないが、W10が無関係と断定せず原因未確定とする。元main45714/試作48114で同じfilename_paths全25testを比較し両方terminal0。失敗は成功へ振り替えず、全gate第二（label w10-basic-display-gates-second）を元handleで追跡する。

### W10のNormal基本経路のmain統合（d6c27c1後）

- 試作の全gate第二95090は1426 Rust/ignore0・fmt/clippy・全targets/allfeatures/no-default/releaseでterminal0。固定15fileをmainへ同hashで移し、main全gate72235もterminal0。元main/試作で再現しなかったquoted expansionの初回失敗30128は原因未確定のまま保存した。旧test/assert/入力、依存、既知差異、人待ち5件は変更しない。
- Native os_unix.c:mch_delay/deathtrapを確認し、SIGQUIT観測67882でNativeは約0.140秒で待機終了後に編集/保存/端末復元するが、SIGINTだけを扱う試作は途中終了する実行時失敗を保存した（同-native-regex-w10-sigquit-before.log）。Core dumpは観測の子で無効にした。MainではSIGINTとSIGQUITの元handlerを保存し、SIGINTはabort、SIGQUITはwakeのみとして復元する。wakeのRelease/Acquireでworker上のhandlerから中断値を公開する。
- main SIGQUIT gate34394と最終gate17083は共にterminal0。最終版は1426 Rust/ignore0・fmt/clippy・全targets/allfeatures/no-default/release、最後にallfeatures Mainをbuildした。657source/scriptと261binary（未使用の旧hash付きexampleも含む）を/tmp/rust-vim-w10-main-final-frozen.jsonへ固定し、その後build/source編集なしで正式比較を行う。
- 正式direct37177（w10-main-direct）はterminal0。元12Native/Main対を維持しSIGQUITの1対を追加した13PTY対、削除の完了/SIGINT/SIGQUIT×警告後/yy後の6画面対、旧readonly109読込/52保存/8MainPTY、待機退行28関数/196条件が成功した。通常警告のMain実測は約1.0063〜1.0068秒、SIGINTは約0.1406〜0.1412秒、SIGQUITは約0.1411秒。保存byte/元file/exit/端末復元を比較した。
- 正式typeahead48519（w10-main-typeahead）はterminal0。元の4観測scriptを別出力へ派生させ、ANSI投影後のW10・ICANON/ECHO/ISIG・保存byte/元file/端末復元をNativeへ比較した。警告中に届いたiXも含め、通常/readonlyの双方で保存は独立期待値Xbc\nと一致した。元の過去の不一致資料は上書きしない。
- 正式normal/mapping/割込/silentの元corpusは67258（label w10-main-normal-mapping）で追跡中。MainのSource/binaryをこのrunの完走前に変更しない。M2生成10000の成功は直前のrefactor d6c27c1の証拠として保持し、今回のW10 runtimeで再実行したとは扱わない。性能/最新clone全CIは今回未実行、Core/Regex/Ex parserとそのfuzz sourceは変更しない。全goal active/PARTIAL。

- 正式normal/mapping67258は元handleでterminal0。1288全状態/保存byte・591mapping全状態・既存5割込PTYと18silent-mapping条件が成功した。全4正式run（final gate17083/direct37177/normal-mapping67258/typeahead48519）がterminal0で、監査/tmp/rust-vim-w10-main-audit.jsonはPASSED_W10_NORMAL_BASIC_COMPONENT_GATES。旧187testfileの全byteはd6c27c1と同一、CIの元全列は新script1行を除いて同一。657source/scriptと261binaryは固定後不変を17095で確認した。
- 今回の完了範囲はNormal基本経路だけ。警告後のInsert/Visual/showmode・検索/Exの表示遷移、その他の演算/put/replace、Ex置換/undo/行操作、read/filter、他の制御入力/resizeと全生成入力の警告境界は未完了または未監査とする。最新commit clean clone全CI、性能の再実測とM4/M5も残る。旧pure parserのfuzz sourceは不変だが、今回のUI/I/O runtime fuzzの成功として数えない。

### W10のEx置換の接続（c5bebe4後、実装中）

- 前ターンはNormal基本経路の実装/commitを完了したprogressと分類する。現在mainで作業し、古い/tmp/rust-vim-w10-workは使わない。coding-plan/implementでReadonlyIntentをNormal/コンパイル済みSubstitute/Join/Confirmationへ広げ、残りのExをrequestへ所有させる。raw Exの再パースを避け、Regex/ReplacementはRcで保持する。
- Native27条件は/tmp/rust-vim-w10-substitute-native.py/.json、正式label w10-substitute-native-confirm、session26969 terminal0。最初のbatch確認はstdin EOFで途中終了、最初のPTY版はコロン抜けで別のNormal操作になりassert失敗した。両script/logをbefore-pty/before-colonへ残し、入力方法だけ直して同27条件を観測した。未一致/count-onlyは警告せず、同文置換・結合・複数行は警告する。確認のn/qだけでは警告しない。
- 新rv-ex/tests/readonly_substitute.rsの先行8testは2成功/6実行時失敗（label w10-substitute-red）。最初の接続後8成功。contextを追加した12testはmapped tailの期待行を誤って1件失敗したが、Native4追加context（同-substitute-context-native.json）で全範囲置換後のcursorが最後の行と確認し、期待値だけを正しいAbA\nAへ直して12成功。元の既存test/assertはまだ変更していない。全gate12181（w10-substitute-gates）は1438 Rust/ignore0・fmt/clippy・全buildでterminal0。
- その後ex-driverへ既定falseのinterrupt_readonly_warning test入力を追加して、Mainと同じReadonlyWarningDone(interrupted=true)を同期driverで観測可能にした。Native実PTYの全state oracle /tmp/rust-vim-w10-substitute-state-probe.py はown CTTY/SIGINTを使い、文字/register/mark/cursorを比較する。最初は出力file作成とJSON完了の競合で失敗し、改行まで待つ第二は確認付きの最初yでW10が出ないという重要な反例を検出した。コロン抜けとは別の実挙動で、最初yはpreviewだけで、q/行末等の確定時に初めてu_savesubへ進む。
- 先行accepted_preview_does_not_warn_until_the_row_is_committedは実行時失敗（/tmp/rust-vim-w10-confirm-preview-red.log）。保存直前へ移す途中で、PendingSubstitute内へreadonly_write(Prefix/Row)を持ち、advanceが所有するtaskを警告へ渡して再開する形に変更中。現時点のcompile失敗 /tmp/rust-vim-w10-confirm-preview-green.log は生成scriptがstructのpub(crate)をpub(super)と誤認してfield/enumを挿入しなかったことと、resume methodの可視性が狭いこと。ReadonlyWrite/fieldをstructへ加え、resumeをpub(crate)にする修正が未実施。まだgreenではない。
- 確認をyqで確定するNative16全state比較1809（w10-substitute-state-commit）は5差でterminal1。資料 /tmp/rust-vim-w10-substitute-states.json に保持。単一行置換のG起点中断はpcmark/cursor、複数行のG起点完了はpcmark、同中断はcursor、確認の中断はcursorに差。複数行は警告前にset_pcmark済みなのにcompiled-prepared再走査で二重更新していた。再開時に既存pcmarkを保存済みとして扱い、警告前の状態を壊さない修正が必要。
- 追加Native実PTY13647（w10-interrupted-undo-native）はterminal0。readonly警告中のCtrl-CはNormal x/通常置換/確認付き確定の全てでundo seq_cur=seq_last=1の空headerを残した（/tmp/rust-vim-w10-interrupted-undo-native.json）。前コミットのNormal単体のseq=0期待はNativeと不一致。既存testの期待値を誤って正とせず、この独立oracleに基づいて追加退行testを先に作り、before-warningの履歴不変とafter-interruptの空headerを区別して直す。Insert等のheader有無は追加観測が必要。Ex中断後のNative footerはInterruptedと「Interrupt: Press ENTER or type command to continue」のhit-enterになり、Normal xのW10保持とは異なる。これも未接続。
- 現在コードは未commit/compile失敗を含む作業途中。新しい正式freeze/全gateはまだ開始しない。全goal active/PARTIAL。その他Normal演算/put/replace/Visual、他Ex/read/filter、M3-M5とlatest clone releaseの範囲は維持する。

- 再開時点のcompile失敗という記述は旧状態。Rc/PreparedSubstituteによる再走査を廃止し、未確認置換もreadonly警告が必要なときだけ既存PendingSubstitute行taskへ通す方式に変更した。Regex/Replacementを一度だけ所有し、Prefix/Rowの保存直前で止めて同じtaskを再開する。Nativeの確認付きは最初のyでなく行確定時に警告する。Nativeのu_inssubは保存対象0行なのでSIGINT中でも改行prefixを挿入し、続く行本体だけを中断する。1/2改行prefixの4ケースを本文/undo/modifiedで固定した。
- Native60全状態比較（scripts/differential-readonly-substitute.py）の初回完走17735は9差でterminal1。全資料を/tmp/rust-vim-readonly-substitute-failing60-retained.jsonへ保持した。Normal xのregister/操作mark、Insert開始のmark/cursor、o/Oの本文/modified、先頭空白からGのpcmark、確認付き2改行prefixの変更markが差分。前commitの「xのregister不変、o/O中断の本文不変」という期待はNative oracleと不一致であり、入力と検査項目を保持して正確な期待値へ訂正した。
- Normal Insert中断の先行testはw10-insert-interrupt-redで実行時失敗し、保持Commandを実行してInsertを終了すると15件成功（同-green）。xはregister/排他的操作終端を警告前へ、本文削除を再開後へ分離し、同-delete-register-redで失敗→greenで16件成功。通常入力で発生したclipboard書込をWarnReadonlyの前へ返す。中断の空headerとonce消費も保持する。
- 同じ60入力第二76696は3差でterminal1（/tmp/rust-vim-readonly-substitute-after-normal-60.json）。残りは先頭空白の初期load cursor、oの変更mark、2改行確認prefixの変更mark。初期loadは非空白contextだけを設定しcursorを0に残していた。新load testはw10-startup-indent-redで実行時失敗→greenで全5件成功。prefixのmark追加は初回fixture置換で無関係なjoinにもassertが入り2失敗、余計な追加だけを戻した第二は本来の1失敗（w10-prefix-mark-red-second）、各挿入行のchanged_lines相当を反映して14件成功（同-prefix-startup-green）。oの変更markも同-open-change-mark-redで失敗→greenで16件成功。
- Ex中断のW10/Interrupted/hit-enter・本文上方2行移動・preview保持は新View3件で検証する。現在Engine16+Ex14+View3+load5が局所成功。正式全gate初回48059はclippy match_like_matches_macroでterminal101、抑制せずmatches!へ修正。第二16132（w10-substitute-current-gates-second）を元handleで追跡する。まだ正式freeze/新runtime比較/commitを完了していない。M3全体/M4/M5/最新clone releaseの全goalはactive/PARTIAL。

- 起動cursorの最初の全体test16132は既存mark_commandsの2件も失敗した。open_file全般の挙動は保持し、既存open_startup_fileだけにstartup状態を所有させる。初期名だけを開くex-driverもこの入口へ合わせた。機械編集のpatternが実コードのcurrent_dir引数を欠いて途中停止し、第三33277は新load fixtureだけが旧入口のため1失敗。全既存assert/入力は変えず、startup-api-tests83451でload5/mark11/readonly16/Ex14/View3とMain/examples buildがterminal0。
- 60全状態第三85909（w10-substitute-state-60-third）は全60/全register/mark/cursor/modified/undo counters/元file不変でterminal0。UI変更前の証拠は/tmp/rust-vim-readonly-substitute-green60-before-completion-ui.json。新Main/Native21対の初回87351は警告中と全SIGINT画面・保存は一致、通常完了のW10寿命/報告/hit-enterに差（/tmp/rust-vim-readonly-substitute-first-pty.json）。新View2testが同-completion-frame-redで実行時失敗。背景とreport/ACKを所有する実装後は部分moveのcompile失敗49059を経て14179でView5件成功。初回のframe cursorへ不要な+2を加えた誤りは文字列長の実測50/39に基づき直し、当該誤りをNative成功とは数えない。
- 新PTYへbar/global/mappedの9対を追加し全30対を保持する。第二36194はbarの後続execute_exによる報告消去と、globalの外側command表示/集計に差。途中で2改行prefixのSIGINT中断がRoot Main panic（exit101、layout/index.rs:163 layout line）を検出した。独立した同-two-prefix-crashは同じpanicを再現、全rawは/tmp/rust-vim-readonly-substitute-two-prefix-panic.json、途中28対は/tmp/rust-vim-readonly-substitute-second-pty-before-global-and-crash-fix.jsonへ保持。ViewのRenderer.prepareを通す先行testは同-two-prefix-layout-redで同panic→表示本文とcursor/viewportを一緒に保持してgreenでView6件成功。単にrenderだけを試した旧View testではこのpanicを検出できていなかった。
- Native実画面に基づいて成功後のACKを新Ex testへ明示追加し、Enter後の元pending不在assertも保持する。最初のfixture生成でPythonの\r/\1が制御文字になりfmt/test compile失敗したが、raw literalをその行へ使用して除いた。既存test入力/元assertの削除/ignore/閾値緩和は行わない。bar/global表示修正後の局所第四47645を元handleで追跡中。正式freeze/全gate/30PTY/60stateの最終版検証は未完了。

- 最新全gate24053（w10-substitute-final-gates）はterminal0、Rust1449/失敗0/ignore0、fmt/clippy、workspace全targets/allfeatures/no-default/release、最後にallfeatures Main/examplesを成功した。source663/実行file262を/tmp/rust-vim-w10-substitute-final-frozen.jsonへ固定した。以後runtime source/binaryは変更せず、文書と/tmp監査だけを更新している。
- 最終direct26233は元handleでterminal0。新60全state/register/mark/cursor/modified/undo counters/元fileと30Main-Native実PTY対（通常/SIGINT/SIGQUIT×単一・通常・複数行・結合・確認行・1/2改行prefix・bar・global・mapping）が成功。30対は警告中/完了後/ACK後の本文・message/cursorを比較し、通常時だけ既存UI設計のstatus1行を除く。中断/report ACKは24行全てを比較する。保存/元file/端末復元/exitも一致。元13基本対（6画面対を含む。4typeaheadは前commitの別script証拠であり今回は再実行していない）、readonly109/52/8とPTY待機5testも成功した。test-pty-waitの対象は追加scriptに追従し、元28関数を削らず29関数/203条件へ増える。
- 監査61992はerrors=[]/pending3群のPARTIALであり成功扱いしない。その後directだけが完走。元Ex回帰70348とNormal/mapping回帰98127を元handleで追跡中。Core/Regex/Cargoは不変、pure Exの変更はExecutorだけでParser sourceを変えていない。cargo metadataでもtokio/ropeyの所有を確認した。旧189Rust testfileのうちload/Viewは元byteを先頭へ保持した追加だけ、他186fileは同byte、Engine readonlyだけは独立Nativeで誤りを証明した期待値を訂正している。元CIの全行を保持して新script2行だけ加えた。
- 次のW10残件を選ぶため/tmp/rust-vim-w10-next-ex-boundaries.pyでNative batch36観測（w10-next-ex-boundaries terminal0）を保存した。undo/earlier/laterは空履歴・0/count/time/fileでwarning有無が異なる。これはv:warningmsgによる候補境界の観測で、実待機/SIGINTやRoot一致の証拠ではない。次はEx undo/historyの実PTY境界と中断後状態を確認してから実装する。今回の置換corpusへは混ぜない。

- 98127はNormal1288成功後、mapping591の14不一致でterminal1。元全591資料を/tmp/rust-vim-w10-substitute-mapping-first-failed591.jsonへ保持した。先頭空白のcase290〜303だけで、Native -c fixtureはcursor列1、今回startup入口へ変えたdriverは列3から開始していた。初期位置の異なる入力を同じものとして扱ったdriverの問題で、mapping自体の修正や旧corpusの改変はまだしていない。
- 独立Native実PTY比較90956（w10-native-startup-contexts）はterminal0。全く同じ先頭空白本文とro/uでも、-cでsetupしてからmain loopへ入るNativeは[1,1]、-cなしで起動後に打鍵するNativeは[1,3]になる（/tmp/rust-vim-w10-native-startup-contexts.json）。Mainのstartup位置修正は保持し、driverは既定のopen_file入口を戻して、-cなしの新60観測だけに明示startup_cursor=trueを与える修正を予定する。旧test入力/期待/Native起動を変えて一致させない。
- 現在70348は固定版のEx回帰を継続中。その元handleのterminal確認前にruntime source/binaryを変更しない。提案したdriver差分は/tmp/rust-vim-w10-startup-proposed-ex-driver.rsだけに用意し、まだ適用/green扱いしない。監査は旧final-normal失敗によりPARTIALのまま。新コード適用後は全gateと関連formal runを新たに実行する必要がある。
- 次のEx undo/historyの実PTY24観測39085（w10-next-history-pty）はterminal0で保存した。空履歴/最古位置のundoは中断有無で同じ本文を保持し、later系の有効な移動ではSIGINT時だけ履歴を適用しない条件がある。保存済みで有効な通常undoの中断挙動はまだこの24件で判定できない。本文/register/mark/cursor/undotreeと画面を/tmp/rust-vim-w10-next-history-pty.jsonへ保持する。まだRoot一致/実装の証拠ではない。

- 追加の保存済みundo/history Native実PTY10観測72149（w10-next-saved-history-pty）はterminal0。noroでx後:wして未変更としroを再設定すると、undo/earlier/earlier 1s/earlier 1fはW10中のSIGINTでも最初の古い履歴を適用し、earlier 0は移動しない（同-next-saved-history-pty.json）。これは直前24件の最古位置/later観測とは別の条件で、単純な「SIGINTなら全て無変更」というモデルへの反例。現在のNormal Undoの保留cancelにも同条件の不足がある可能性があり、次の実装でcount/全mark/履歴/表示をRootへ照合する必須残件とする。既知差異/人待ちへは移さない。

- 旧Ex回帰70348は通常963/確認480成功後にglobal969の12差でterminal1。全969を/tmp/rust-vim-w10-substitute-global-first-failed969.jsonへ保存した。mapping14と同じ先頭空白/cursor開始条件の問題だった。70348のterminal確認後、driverはJSONをload前に一度読み、既定は元のopen_file、startup_cursor=trueのときだけopen_startup_fileを選ぶようにした。新60入力はこの実Native起動方式を明示し、旧mapping/globalのcorpusとNative起動/assertは変更していない。
- 92624（w10-substitute-startup-fixture-gates）は最新全gate1449 Rust/失敗0/ignore0・fmt/clippy・全buildでterminal0。source663/binary262を再freezeし、旧freezeもbefore-startup-fixtureへ保持した。新formalはdirect32733、normal/mapping11785、Ex54549、global/bytes75363。全群の完走まで再build/source変更を行わない。
- startup-fixture-failed26-replayはterminal0。旧失敗mapping14/global12の同入力を新driverで再実行し、保存Native oracleの全register/mark/cursor/textが26件一致した。fixture再作成による%の絶対file名だけを新temp名へ移し、他の期待値は変更していない。これは失敗caseの局所再現であり、新全Native corpusの成功へ振り替えず、4正式群の結果を別に待つ。

- 次の残件の最小再現6089（w10-saved-normal-undo-before）は、保存済み変更からreadonlyを設定しW10を中断するNormal u/g-のNative/Engine 2対を比較した。Nativeは元本文abaへ戻りmodified=true、Engineは保存済みbaのままmodified=falseで、本文/modified/markの差を両方で確認した（/tmp/rust-vim-w10-saved-normal-undo-before.json）。runのterminal0は「2差の再現成功」でありparity成功ではない。この不足はc5bebe4由来のNormal/history境界で、今回の置換componentの成功へ含めない。次にこの入力を失敗goldenとして追加し、Ex undo/historyも同じ保存済み履歴から実装する。

- 最新direct32733、Normal/mapping11785、Ex54549は各元handleでterminal0。新60/30、元13/109/52/8/待機29関数、元mapping591/Normal1288・割込5PTY/silent18・load/binary reload24、通常置換963/確認480が成功した。global/bytes75363はglobal969・確認145実保存・case byte12/保存10/意図的Latin1拒否2・Native UTF8置換2890まで成功し、原byte overlong3920を継続中。最後の群のterminal確認前に成功監査/commitとしない。

- 警告待機中に追加入力する既存4観測も79645（w10-substitute-final-typeahead）で再実行しterminal0。Native/Main×readonly有無で警告/150msのICANON・ECHO・ISIG、Xbc保存byte、元fileとmode、exit/端末復元が一致した。旧4観測資料はbefore-substitute-rerunへ保持した。これは最新runtimeでの追加証拠であり、先の「今回は再実行していない」という記述より後の検証に当たる。

- 最後のglobal/bytes75363を元handleでterminal0まで追跡し、原byte3920も全一致した。最終監査92600はPASSED_W10_SUBSTITUTE_COMPONENT_GATES/errors=[]/pending=[]。最新6正式run（gate92624/direct32733/normal11785/Ex54549/global-bytes75363/typeahead79645）は全てterminal0。旧189testfile・元CI全列・人待ち/意図的差異・Core/Regex/純粋Ex Parser/lockを維持した。新23Rust（Ex15/Engine2/View5/load1）、CIの新2script、全実装sourceを実行検証に結び付け、選択scopeに未検証fileを残していない。
- source差分のreviewで要求token/owner、once消費、compiled stateとbar継続の一回性、SIGINTの空header/prefix保持、表示本文と位置の所有、ACK後の復帰、依存方向とEngine同期/I/Oなしを確認した。既存のNormal保存済みu/g-中断2差と、他W10/print/report設定/長い出力/resize・M3-M5/latest cloneは残件として保持する。今回のチェックをW10全体やgoalの完了へ拡大しない。


### W10 Native観測の共有化（05cde39後）

- Ex置換componentは05cde39dbeb58083bf378fce93b16d4e8e12c399へcommitし、postcommit96549でcleanとPASSED_W10_SUBSTITUTE_COMPONENT_GATESを確認した。全goalはactive/PARTIALのまま。
- 次のNormal undo/redoの中断では、Native u_doのcount loopにgot_intの停止条件がなく、保存済み変更を指定回数適用する。先行新2Engine testはw10-normal-undo-engine-redで本文の実assertが2失敗、Native60は22986（w10-normal-undo-native-red）で15差/terminal1。全60資料は/tmp/rust-vim-w10-normal-undo-first-failed60.jsonへ保持した。Normal u/redoだけを中断時にも実行する試作後、2testと旧readonly16が29724で成功し、新Native60も82869でterminal0。この段階では状態だけの検証で、undo情報footer、g-/g+、Ex undo/historyの適用規則は残る。
- Native実CTTY/SIGINT・全register/mark観測をscripts/readonly_reference.pyへ移し、既存置換60と新undo60から同じ関数を使う。観測関数・定数/importのASTと既存60 corpus全byteを保持した。共有化前の正式direct32733と後の49061（w10-reference-extraction-native60）が同60入力でterminal0。/tmp/rust-vim-w10-reference-extraction-audit.jsonはPASSED_READONLY_OBSERVER_EXTRACTION。文字列split/execによる新fixtureの仮loaderを除くための構造変更で、観測方法やassertを変更しない。
- 共有化はPython2fileとこの記録だけを独立commitし、Normal undo/redoの挙動修正と新2test/新60 scriptは次の差分へ残す。Rust codeはこの共有化commitでは05cde39と同一で、元1449test/gatesのscopeを保持する。試作を含むworktree全gate8830はfmt/clippy/1451 Rust/失敗0/ignore0・全buildでterminal0だが、これを共有化commitに1451testが存在するという証拠にはしない。

- 共有化を8a2090cへcommitした際、git diff --cached --checkの末尾空行指摘をcommit前の停止条件へ反映できていなかった。履歴は書き換えず、新moduleのEOF空行だけを除く追加commitで訂正する。AST/compileが不変であることと、修正後のdiff --check成功を確認する。

### 保存済みNormal undo/redoのW10中断（6c95e8e後、検証中）

- 現在の実装scopeはNormal u/Ctrl-Rの本文・履歴・markと入力cancelであり、g-/g+、Ex undo/history、履歴情報footerは次の段階へ残す。Native u_doのcount loopはgot_intで停止せず、u_undoredo本体にも割込停止がない。中断通知時にこのCommandを実行してから残りの入力を捨てる。入力源/警告済みの所有を別経路へ増やさず、既存Normal再開口を使う。
- 先行Native60は15差でterminal1、追加Engine2testは2実assert失敗でterminal101。修正後29724の新2/旧readonly16が成功し、82869の同60が本文/全register/mark/cursor/modified/undo counters/実保存byteで全一致した。空履歴・保存済み1/3変更・最古位置からredo・保存済み中間位置と、通常/中断×1/2/9回を元corpusとして保持する。
- 共有化refactorを8a2090c、末尾空行だけの訂正を6c95e8eへcommitし、機能差分と分離した。試作全gate8830は1451 Rust/失敗0/ignore0・fmt/clippy・全targets/allfeatures/no-default/releaseと最後のMain/examples buildがterminal0。
- 実Mainの9u/9Ctrl-R中断2Native/Main対は最初53383でready raw byteのANSI非投影によりtimeoutした。元script/logを保持し、待機条件だけをANSI投影後の同文字列へ直した第二16744（w10-normal-undo-main-state-second）はterminal0。実SIGINT/ISIG復元、保存byte/元file、本文cursor/端末復元を確認した。footerはNativeの履歴情報とRootのW10に既知の実差があり、今回はstate検証へ限定して明示記録する。意図的差異リストや人待ちには移さない。
- 新Native undo60をCIへ1行追加し、source666/binary262を/tmp/rust-vim-w10-normal-undo-frozen.jsonへ固定した。最終formal direct/history/PTY群を元handleで追跡する。Source/binaryを完走前に変更しない。全goal active/PARTIAL。

- 新formal direct16489（w10-normal-undo-formal-direct）は新undo60/旧置換60・元13Main対/待機29関数と9u/9Ctrl-Rの2実SIGINT Native/Main状態対を元handleでterminal0まで確認した。PTY11602（同-formal-pty）も元undo/割込/silent/Ex履歴54保存・端末復元でterminal0。history76981は元undo差分、数値/保存単位490、時刻410、undolist191を追跡中で、最後のterminalとhash監査前にcommitしない。

- 最終history76981を元handleでterminal0まで確認し、既存undo809・数値/保存単位490・時刻410・undolist191の全状態/保存byteが成功した。50987の監査はPASSED_W10_NORMAL_UNDO_STATE_COMPONENT_GATES/errors=[]/pending=[]、source666/binary262が固定後不変。旧190Rust testfileは全byte不変、元CI列は新undo60の1行以外同じ。Core/Regex/Ex・lock・人待ち/意図的差異を変更しない。Native info footer2差をunimplemented_ui_footer_commandsへ明示し、状態成功で消さない。
- 挙動差分のreviewはNormal中断分岐のUndo/Redo追加だけで、履歴の既存count/group/mark適用へ委譲すること、入力flushとstale requestの一回性を確認した。新2testとNative60/実Main2対で実行証拠を結び、g-/g+/Ex/history情報表示をこのscopeの成功へ含めない。


### g-/g+とEx履歴のW10状態（9b600f4後、実装・検証中）

- Normal u/Ctrl-R componentを9b600f4へcommitし、postcommit98196はterminal0/clean。履歴footerの既知の実差は残る。
- Normal g-/g+の先行84件は33差、展開132件は56差でterminal1。失敗資料を/tmp/rust-vim-w10-normal-history-first-failed84.jsonと同-first-failed132.jsonへ保持した。Native undo_timeはSIGINT時も最初の上向きundoを実行するが、下向きredoは実行しない。laterでも別branchへ渡る場合は最初にundoするため、要求targetへの経路をCoreで純粋に照会する。
- CoreにOption付きの数値destinationと方向照会を追加し、再読込で欠番ができたbranchの仮想番号/redo予約も保持する。新Core3・Engine3の局所testが成功。Native Normal132（16194）、Ex数値176（98267）、元数値/保存単位490（81041）は元handleでterminal0を回収した。これらは予備検証で、最新全gate/正式freezeは未実施。
- Ex数値のhookは専用Ex corpusより先に実装してしまった。Normal132の失敗証拠とは区別し、Ex176の初回成功を先行失敗とは扱わない。Ex undo/barの新2testではundoの警告不在が実assert失敗、barは成功（w10-ex-history-engine-red、wrapper returncode101）。Native bar4観測はwrapper returncode0。これら2runの元PTY handleは圧縮前出力から回収できず、wrapper終端記録であり元handle追跡済みとは表記しない。
- Ex undoの専用保留intentとExecutorのbar所有を追加し、同じcount1を完了/中断の両方で適用してから中断入力を捨てる。Ex corpusは既存176を先頭に保持しundo22を追加した198件。局所green85128を元handleで追跡する。時間/保存回数の警告境界と情報footer、他W10、M3-M5/latest clone releaseは未完了で、全goalはactive/PARTIALのまま。

- 局所Ex green85128はterminal0。新undo/barの2testは同じ入力を保持し、bar testはNative4観測に基づきundoの通常/中断も追加した。1459 Rustのworkspace66004とfmt/clippy/全build94639は元handleでterminal0。Main予備87459も4対全てterminal0。
- source/binary固定後の正式direct43362を開始。history/PTYは生成scriptの書込完了前に起動してファイル不在でterminal2となったため記録を保持し、生成完了確認後の別labelでhistory33889/PTY58522を開始した。runtime failureやparity失敗ではなく、実行順序の誤り。今後の正式run中はsource/binaryを変更しない。

- Ex拡張予備198件78230は元handleでterminal0。既存176件の後にundo22件を追加し、警告0/1回・全本文/register/mark/cursor/modified/4履歴counter・元file byteが一致した。正式directではこの全198を固定binaryで再実行する。最初の監査42114は進行中corpusを読んだためerrorsに未完の2corpus、pendingに3正式群を返すPARTIAL。失敗caseの検出とは区別し、完走後に監査する。

- 正式PTY58522は元handleでterminal0。新4Main/Native実SIGINT対（Ex cursorはACK後）、元13基本対・undo PTY・Ex履歴54実保存・待機29関数/203条件が成功した。正式history33889は既存undo809を通過して数値/保存490へ進行中。入力回帰69768を追加し、Normal1288/mapping591とinterrupt/silentを固定binaryで検証中。

- 追加のbar/global実Native8全状態比較48312（w10-history-nested-first）はterminal1。通常/中断のundo/earlier barとglobalを保持し、bar中断2件だけがcolon registerで不一致。Nativeは直前set ro、Engineは中断したfull bar commandを残していた。他の全register/mark/本文/履歴/元fileは一致。/tmp/rust-vim-w10-history-nested-differential.jsonを失敗証拠として保持する。この失敗を無視してcomponent成功/commitにはしない。
- 正式direct43362は元handleでterminal0。Normal132/Ex198/undo60/置換60が成功したが、追加nested8の2差は別の未修正結果として保持する。現在のfreezeの全群完走後に専用退行testを追加し、bar中断だけのcolon復元を直す。

- 最初のfreezeの全正式群を元handleでterminal0まで回収した（direct43362/history33889/PTY58522/input69768）。元undo809・数値/保存490・時刻410・undolist191・Normal1288・mapping591・割込/silentを全て成功。ただしnested8のbar中断colon2差があるためこの段階をcomponent成功とはしない。旧freezeを/tmp/rust-vim-w10-history-before-colon-frozen.jsonへ保持した。
- barの有無×通常/中断×undo/earlierの新1Rust testはw10-history-colon-engine-redで実assert失敗/terminal101。PendingReadonlyで警告前のcolonを所有し、Ex履歴中断かつ未実行tailがある場合だけ復元する修正を追加した。Normal/他のEx intentの処理はこの復元条件に含めない。Native nested8入力を既存198の末尾へ追加した206へ拡張し、失敗corpusを削らず保持する。新gateと修正後の全状態検証を実行中。

- 修正後Ex green35299、全workspace51281（1460 Rust/失敗0/ignore0）、fmt/clippy/全build41614を元handleでterminal0まで確認した。source670/binary262を再固定し、最終formal direct23441/history46449/PTY74634/input71101を開始した。/tmp/rust-vim-w10-history-before-colon-198.jsonに元198入力/全観測を保持し、最終206の先頭との一致を照合する。最終群完走までsource/binary変更を行わない。

- 修正後の追加nested8比較91791（w10-history-nested-after-colon）は元handleでterminal0。同じ全8入力を保持し、bar中断2差が解消、globalの通常/中断も全register/mark/本文/modified/履歴/元file byteで一致した。失敗8資料は上書きせず別JSONへ保持した。最終4正式群は継続中で、全完走/hash監査前にはcommitしない。

- 修正後の最終PTY74634を元handleでterminal0まで回収した。新4実SIGINT対（ExはACK後cursor）・元13基本/undo/Ex履歴54実保存/待機29関数が成功。最終direct23441/history46449/input71101は継続中。
- 次の時間/保存回数の候補境界をNative -es/feedkeysで110観測した（62304 terminal0）が、初回は起動cursorが末尾で本文が実PTY preludeと異なった。初期gg0追加後35976は再読込後も末尾へ戻る違いをbefore本文assertで検出してterminal1。両資料は/tmp/rust-vim-w10-history-next-candidates-before-cursor-fixture.jsonと同-next-candidates.jsonへ保持する。2回連続でfixtureの予測が外れたためこのbatch方式の再試行を止めた。110件を現在の実PTYと同じ入力の成功/期待値とは扱わず、後続の時間/保存回数は共通の実CTTY observerで調べる。現在の206/132やruntime source/binaryは変更していない。

- 現在のfinal source/binaryを変えず、次の保存回数指定だけを共通の実CTTY observerへ接続した56件を/tmpへ用意し、65455（w10-next-file-history-red）を開始した。対象は既存198と同じ最初の7prelude×earlier/laterの1f/0f×通常/中断。予測は、次の未実装経路のため48件でWarnReadonlyの0/1回が不一致となり、中断で本文/履歴も一部不一致になる。共有observerの実W10/ISIG/全状態で検証し、-esのcursor不一致資料から期待本文を移さない。これは現在の数値履歴componentの正式成功へ含めない。

- 次の保存回数指定65455は元handleでterminal1。実CTTYの全56を完走し、予測通り48件でwarning回数が不一致、一部のSIGINTは本文/履歴にも差がある。入力/Native全状態/全rawを/tmp/rust-vim-w10-next-file-history-red.jsonへ保持した。実装前の失敗証拠であり、parity成功ではない。これを次のcomponentの先行goldenへ接続し、現在の数値履歴/undoとは成功scopeを分ける。

- 修正後の正式direct23441と入力71101を元handleでterminal0まで回収した。Normal132/Ex206/undo60/置換60と、元Normal1288/mapping591・interrupt/silentが成功。最終history46449はundo809/数値保存490が成功し時刻410を継続中。残る終端とhash監査の前にはcommitしない。

- 最後のhistory46449を元handleでterminal0まで回収し、元undo809・数値/保存490・時刻410・undolist191も修正後のbinaryで全一致した。98227の監査はPASSED_W10_SEQUENCE_HISTORY_STATE_COMPONENT_GATES/errors=[]/pending=[]、source670/binary262固定後不変。元191Rust testfileはreadonly_undoの先頭byteを保持した追加以外は全byte不変、元Ex198入力の先頭保持とnested失敗8→同入力8成功も監査した。
- 最終reviewでCoreの経路照会が本文/version/branchを変えないこと、virtual番号と次redoの予約、警告中の所有と一回性、Normal/Exの中断分岐と入力cancel、bar中断だけのcolon復元、既定driver出力不変、Engineの同期/I/Oなしと依存方向を確認した。未実装のNative info/footer/ACKは成功scopeから分け、時間/保存回数のW10・他編集境界/M3-M5/latest cloneを残す。チェックリストの追加項目だけを完了にし、ファイルMVP全体の未完了は維持した。


### 保存回数指定履歴のW10（9338557後、実装・検証中）

- 前componentを933855794c1f24669ed3ee119832f9a76695bd14へcommitした。postcommit17523はPASSED_W10_SEQUENCE_HISTORY_STATE_COMPONENT_GATES/errors=[]/pending=[]、clean。前turnは実装・全検証・commitを伴う進捗ありと分類し、goal全体をactiveで継続する。
- 先行Native実CTTY56の48差（65455 terminal1）を保持し、scripts/differential-readonly-file-history.pyへ同56入力を移した。新Ex2件はw10-file-history-engine-redで警告不在の実assertが2失敗/terminal101。Coreの保存回数destinationをOptionへ変え、検索失敗と現在headerの完全一致を区別する。latest保存を超えるlaterは既存の数値探索へ渡し、再読込でheaderがない場合のNoneも表す。Engineは解決したtargetだけ既存ReadonlyIntent::Historyへ渡す。
- 新Ex2は49130でterminal0、Core新2/元undo_saves/reservations/timesはw10-file-history-core-greenでterminal0。driver build84184を追跡中。元の公開scalar undo_file_targetは互換の現在位置fallbackを保ち、元テストを変えない。
- 差分corpusは先頭56を保持して再読込4prelude×1f/0f/9f、既存7prelude×9f、bar/globalを追加した140。warning期待はNativeの検索分岐からの予測で、共通実CTTY observerが実W10/ISIGを独立にassertする。失敗した-es fixtureの本文をoracleには使わない。最初の140観測を次に実行する。時間指定/履歴footer/ACKと全W10、M3-M5/latest cloneは未完了。

- 新Native140の54950（w10-file-history-native-first）は元handleでterminal0。先頭56の入力を保持し、追加の再読込48・9f指定28・bar/global8も実W10/ISIG/全状態/4counter/元file byteが全一致した。140全体は予備検証で、正式freezeは未実施。元490の54889を追跡中。新scriptをCIへ1行追加し、Main4実SIGINT対の/tmp観測を準備した。

- 元数値/保存単位490の54889（w10-file-history-legacy-first）を元handleでterminal0まで回収した。新140の同予備成功とは別に、既存の巨大引数/保存/分岐/全register/mark/元fileも成功した。全gate18090を追跡中。今回の変更は保存回数destinationとそのEngine dispatchだけで、時間destination/Root UI/shared observerは変更しない。最終検証は全Rust/build gate、新140、元数値/保存490、Main4実SIGINT対を固定source/binaryで実行する。元のNative132/Ex206/置換等の過去正式証拠を最新binaryの再実行へ振り替えない。

- 最新全gate18090は元handleでterminal0、1464 Rust/失敗0/ignore0・fmt/clippy・全targets/allfeatures/no-default/releaseとMain/examples buildが成功。source671/binary262を/tmp/rust-vim-w10-file-history-frozen.jsonへ固定し、正式Native79439（新140）/legacy74324（元490）/PTY82907（4実Main/Native SIGINT対）を開始した。全正式群完走までsource/binaryを変更しない。以前の広いCI回帰をこの最新binaryで再実行したとは数えない。

- 正式Main4の82907を元handleでterminal0まで確認した。1f/0f/redo/barの実SIGINTで元file/保存byte・ACK後cursor・端末設定/exitが一致し、info/footer/ACK描画の未修正差は状態成功へ含めない。正式Native79439と旧490の74324は継続中。
- 次の時間指定のfixture準備として、実CTTYでNativeの<F12>/<Cmd>mappingから警告前のundotree/localtime/本文/colonをtmpへ読み出すprototypeを作った。13138（w10-clock-probe-first）は元handleでterminal0。probeなし/ありの3対で全本文/register/mark/cursor/modified/4counterとerrorが一致し、警告前colonはset roを保持した。これは共有observerをまだ変更せず/tmpだけの追加観測であり、時刻history W10の実装や時刻counter一致の証明ではない。再読込を含む既存11preludeも追加した14対を次に照合する。

- 最終Native79439と元490の74324を元handleでterminal0まで回収し、全正式3群が成功した。監査76086はPASSED_W10_FILE_HISTORY_STATE_COMPONENT_GATES/errors=[]/pending=[]で、source671/binary262は固定後不変。元193Rust testfileはCore undo_destinationsとEx readonly_historyの先頭byte保持の追加以外は全byte不変。先頭56の入力・元CI順序と共通observer/lock/依存/人待ち/意図的差異も不変。
- Reviewでfile destinationのNone/現在header一致、latest保存を超える数値探索への委譲、root/再読込/仮想番号、警告onceの非消費、既存History intentによるSIGINT一段undo/no redoとbar/global所有、Core/EngineのI/Oなしと依存方向を確認した。Native footer/ACKと時間指定のW10を成功scopeへ含めず、今回の保存回数状態適用だけをチェックリストへ追加した。
- 次の時刻fixtureのexpanded8983（w10-clock-probe-expanded）は元handleでterminal0。probeなし/あり14対が全本文/register/mark/cursor/modified/4counter/errorで一致し、追加11preludeの警告前本文/seq_curも実PTYの既知11条件へ一致した。時刻値そのもののRoot一致は未検証であり、tmpの時刻観測準備だけと扱う。前回-es fixtureのcursor不一致はこの成功で消さず保持する。


### 時間指定履歴のW10（9b45837後、実装・検証中）

- 前componentを9b458378153a9115df89a994dcdc2ce88fb10770へcommitし、postcommit7022はPASSED_W10_FILE_HISTORY_STATE_COMPONENT_GATES/errors=[]/pending=[]、clean。前turnは実装/正式検証/commitの進捗ありとして全goalを継続する。
- 共通observerにcapture_setup=falseを追加し、trueのときだけ検証済み<F12>/<Cmd>から警告前undotree/localtime/本文/colonをtmpへ取得する。warning_expected=Noneも新検証だけで使い、実W10/ISIGから有無を採取して後でrawとの一致をassertする。既存のtrue/false既定経路は維持。旧置換60の28244（w10-time-observer-legacy-substitute）は元handleでterminal0。
- 新scripts/differential-readonly-time-history.pyは11prelude×1s/0s/9sの132、m/h/dの36、bar/global8で176。Native各headerのtimestampを物理xのkey indexへ注入し、targetの開始時刻にはNative setup.nowを使う。再読込で消えたheaderはsetup.time_curから初期時刻を復元する。全register/mark/cursor/modified/保存byteに加え、従来4値とtime_curの5履歴counterを比較する。現在69341（w10-time-history-native-red）で基点9b45837のDriverのまま先行失敗を採取中。Driver binaryのhashは前component freezeと一致することを確認済み。
- 新Ex2testはw10-time-history-engine-redで警告不在の実assertが2失敗/terminal101。Coreにfind_undo_time_destinationのOptionを追加し、既存undo_time_destination/scalarの現在地fallback/APIと元testは保持する。Engineは解決したtargetだけ既存History intentへ渡す。新Core2/元times/reservationsはw10-time-history-core-greenでterminal0、新Ex2/旧5は29417でterminal0。新Driverのbuildは先行Native176の終端/失敗資料保存まで行わない。全gate/正式freezeは未実施。

- 先行Native176の69341は元handleでterminal1、全176中91差。元の全資料を/tmp/rust-vim-w10-time-history-first-failed176.jsonへ保持した。warning回数の差を伴わない1差はbar完了後のtime_curだけで、W10の待機後の編集に警告前clockを使ったfixtureの不足だった。Root Mainはapp.rsの各Event配送直前にunix_timeをset_timeしており、実製品の経路は待機後clockを更新する。
- Driverに新しい任意readonly_warning_timeだけを追加し、指定時はWarnReadonlyDoneの直前にclockを注入する。新検証はNativeが警告後に作った新headerのtimestampをこの入力へ使い、headerがなければsetup.nowを使う。従来の5counter/assert/全176入力は保持し、time_curを比較対象から外さない。新headerのseq/body/mark/modifiedと警告回数は別にNativeへ照合する。これは外部clockの注入でありEngineやRootに時計I/Oを追加しない。
- 31609（w10-time-shared-probe14）は実際の共有observerのcapture_setup=false/trueで14対を比較し、元handleでterminal0。本文/register/mark/cursor/modified/4counter/errorとcolonの非変更を確認した。先行red Driverのhash一致と全終端を確認してから、新Driverのbuildを開始する。

- 新Driver build32451は元handleでterminal0。時計条件を揃えた同176入力の96887（w10-time-history-green-first）と元時刻410の53622（同-legacy-first）を開始した。source入力/全5counter/assertは保持する。最初のclock不足1差は/tmpの先行176へ残し、通ったと読み替えない。Main 1s/9s/redo/barの4実SIGINT対も/tmpに準備したが、Mainはまだ新Coreでbuildしていないため全gate後に実行する。

- 修正後96887（w10-time-history-green-first）は全176入力/全5counter/警告回数/本文/register/mark/cursor/modified/元fileで元handleのterminal0。53622（元時刻410）もterminal0。先行91差のうち90差はwarning回数を伴い、1差は待機後clockの不足だけだった。同176入力を保持しclockの注入条件を正した後の全一致を別資料として扱い、先行失敗は消さない。
- 新scripts/differential-readonly-clock-observer.pyはtmp試作の同14入力を永続化したNative対比較で、capture_setup有無による全状態/4counter/error/colonの非変更を確認する。67091（w10-clock-observer-persistent-first）は全14対で元handle terminal0。probeの前提をCIでも独立に検査できるようにし、同scriptと新176をCIへ2行追加した。次に全gateを実行し、新Mainをbuild後に4実SIGINT対を正式検証する。

- 全gate42267は元handleでterminal0。1468 Rust/失敗0/ignore0・fmt/clippy・全targets/allfeatures/no-default/releaseとMain/examples buildを成功した。source673/binary262を/tmp/rust-vim-w10-time-history-frozen.jsonへ固定し、正式Native99329（176）、legacy13032（元410）、observer58448（新14対/元置換60）、Main6232（4実SIGINT対）を開始した。完走までsource/binaryを変更しない。

- 正式全4群を元handleでterminal0まで回収した。176は本文/全register/mark/cursor/modified/警告回数/保存byteとtime_curを含む5counterが全一致、旧410・観測14対/旧置換60・4Main実保存/ACK後cursor/端末復元も成功した。監査86629はPASSED_W10_TIME_HISTORY_STATE_COMPONENT_GATES/errors=[]/pending=[]、source673/binary262固定後不変、元193testfileはCore/Exへの先頭byteを保持した追加以外全byte不変、既存全Python差分scriptも共通observer以外不変。
- 最終reviewで時刻探索のNone/target一致と旧scalar/API互換、警告前のtarget所有と待機後clock更新、SIGINTの一段undo/no redo/入力cancel、Native clock採取のcolon/編集状態非変更、既定observer/Driver入力の互換と独立Native oracle、Engineの時計I/Oなしと依存方向を確認した。既存corpus/5counterの削除・ignore・閾値緩和は行わず、時間指定の状態適用だけをチェックリストへ追加した。
- 次のUI残件はNative u_undo_endの件数/header/timestampと、Normalの本文cursor保持・Ex W10後のinfo/ACKと背景表示。CoreのNode.lines/empty_before/empty_afterは既存の中立な行保存記録なので、報告値を実編集数だけから推測せず、Nativeのentry数規則と実画面の失敗goldenを確認してから接続する。W10全体やM3全体の完了へは広げない。


### 履歴情報footer/ACK（1bee474後、実装中）

- 前componentを1bee474982f0f490db98ec50537d98671e91a3ebへcommitした。postcommit25024はPASSED_W10_TIME_HISTORY_STATE_COMPONENT_GATES/errors=[]/pending=[]、clean。前turnは実装/正式検証/commitによる進捗あり。全goalはactiveで継続。
- Native Cのu_undo_endはundo/redoのentryのoldsize/newsizeを合計し、最初と最後のML_EMPTYを補正する。headerはundoでは次のredo先、redoでは現在地、leafではnewheadを使う。u_savecommonは単一行Saveなら直近10entryまで探索し、行数変化やその行を含む複数行entryで探索を止めて再利用entryを最新へ移す。CoreはこのSave再利用を実装し、既存Continueの範囲内更新は保持する。HistoryChangeへlines_before/after、UndoHeaderとundo_header方向照会を追加した。
- Native実CTTY84731（history-report-native-counts）は15観測、66400（同-native-expanded）はxjxkxを加えた16観測で元handle terminal0。/tmp/rust-vim-history-report-native*.jsonへ全状態/画面/rawを保持。3typed xの9uは3changes、:normal! xxxのuは1change、xjxkxは2changes、2ddのuは2morelines、空bufferでoのundoは2fewerlines、文字挿入のundoは1line less。Core新2test98292はterminal0。
- 新Engine2testはhistory-report-engine-redで実assert失敗/terminal101→55255（同-engine-first）でterminal0。Nativeの境界文言と#header、before/after/件数、本文cursor保持を検証する。新View2test87578もterminal0でNormal W10後の情報/本文cursor、ExのW10/info/ACK、prepareを通す背景/復帰を局所確認した。初期View fixtureの変更行は先頭でscroll範囲内のため、背景保持をさらに可視な下方行でも検証する必要がある。
- history_report moduleを追加し、100秒未満は注入clockの純粋な差分から書式化、古い時刻は既存Effect::FormatHistoryTimes/Event::HistoryTimesFormattedへ委譲する。request/現在buffer/継続/入力源を所有し、Ex W10のinfoは既存ReadonlyPreviewを保持する。global中の通常undo情報は抑制し、境界メッセージとW10を集計する経路も接続中。Inputの生成キーは情報を保持し、通常Typedキー/割込/ACKで古いreportを破棄する。
- 全workspace32323は既存quoted_expansion_reads_and_removes_its_temporary_outputのNone unwrap（filename_paths.rs:509）でterminal101。Rootのfilename/process sourceは今回不変で、このtestはEngineを実行しない直接I/Oテスト。46829（history-report-filename-flake-trace）は元binaryをstraceで100回観測しfailureなし、terminal0。元workspace失敗は保持し、原因未確定のまま成功へ読み替えない。想像だけでfixtureやproductionのretryを変えない。
- Rootを除くpure workspace32138もterminal101。旧Ex readonly_historyの通常完了bar testがACK不要と仮定していたためcommand_is_pending assertで失敗。Nativeの保存済み206画面と50365/98324の追加composition観測で、正常完了でもW10+info+Promptが出ることを確認し、ACKありを明示assertしてEnter後に元の!command_is_pending/stale request/body/履歴assertを全て保持する訂正を行った。入力の削除やignoreではない。
- Native50365/32505/98324のcompositionは元handleで追跡（32505以外はterminal0回収済み）。Ex undo|undoは2報告を並べACK、normal! uu/typed uuは最後の報告だけ、undo|normal! uも最後だけだがW10が先行していればACKは残る。/tmp/rust-vim-history-report-native-composition*.jsonへ保持した。Ex新2testのredは通常normal!のContinueInput未配送というfixture不足も含み、そこは配送を追加して同じ期待値を維持する。Ex連続情報のstreamは新HistoryReport.before/backgroundと呼出種別を使って実装中（72302）。
- 次はstream/古い日時/stale response/globalとMain実画面を失敗goldenで照合し、Core Save再利用がmark順序にも関わるため既存undo809/Normal1288/mapping591も検証する。まだ正式freeze/全gate/commitを行っていない。M3-M5/latest cloneを含む全goalはactive/PARTIAL。

- Date応答の所有messageを保持し、同一barの前報告と別操作のmessageを区別する。stale/duplicate応答、invalid日時のrequest解除、readonly日時待機を追加検証。Engine3415（新5）/Ex60421（新3+旧7）はterminal0。Viewの下方可視行と日時待ちを追加し、初回のLine.to_stringコンパイル失敗をtext経由の同じ行assertへ直した。View第3回は新4/terminal0。全workspace80514もterminal0。初回のquoted expansion flakeの原因確定とは分ける。
- 新scripts/pty-history-report.pyの初回83467はNormal5種とEx undoの通常/実SIGINT12対まで全画面/保存/端末設定一致後、:undo 0が既存の番号拒否で失敗した。失敗rawは/tmp/rust-vim-history-report-first-unexpected.jsonへ保持。全caseの失敗を集計する版56967はterminal1、元30中28対が全一致、番号指定2対だけ失敗である。元入力や画面assertを削除しない。
- 番号指定を新Ex test33567で実失敗にした後、Coreのundo_absolute_destinationで完全一致/0原点/不在を分け、Engineの既存History intentへabsolute種別を追加した。Nativeのu_undo_end absolute時のheader優先も接続。Native33495の6実CTTY観測はterminal0、現在headerではbefore/afterがleafかどうかでも変わることを確認した。Ex41016新4、続く追加現在header/readonly中断を含む13testもterminal0。番号不在はE830で本文を変えない。
- 初回Clippy57164は新規collapsible_if2件でterminal101、構造を畳み28601はterminal0。absolute追加後のworkspace13836/Clippy97152を追跡中。Main57271はterminal0で再buildし、元30入力に通常/境界/entry再利用/globalの14入力を追加した44実端末対14742を実行中。正式freezeではなく予備検証である。
- Coreのentry再利用に関わる旧回帰18489はundo809の全状態一致まで成功し、Normal1288/mapping591へ継続中。終端前のため全群成功とは記録しない。Main44・追加番号指定の広い分岐/再読込照合・既存履歴corpusの再実行、全gateと正式freeze/監査/commitは残る。全goal active/PARTIAL。

- 新番号248の88356はterminal1、全8差は不在番号+barでのcolon registerのみ。全本文/cursor/履歴4値/fileは一致していた。/tmp/rust-vim-history-report-absolute-failed248.jsonに全入力/失敗を保持。新testの実失敗→inspect_errで既存bar cancel時のcolon保持を適用しgreen。3964で同248全入力/状態/counter/元fileはterminal0。
- Main44の14742はterminal1、ordinary-bar/global-zero-timeのACK後だけmessage/cursorが残る2差だった。/tmp/rust-vim-history-report-second-failed44.jsonに保持。新ACK後messageNone assertが実失敗し、show_history_messagesで既存show_output同様にcommand_line_echo/messageを解除してgreen。80160の同44はterminal0、全phase画面/cursor/save/source/ISIG/端末復元が一致した。
- 67039の全gateはterminal0、1486 Rust/失敗0/ignore0・fmt/clippy・alltargets/allfeatures/no-default/release・全examplesが成功。番号Native6もterminal0。旧再生18489は809/1288/591全群terminal0だが予備群中にabsolute追加とexamples再buildが入ったため、固定binaryの正式証拠は次の再実行で別に確保する。
- scripts/ci.shへ新44/248の2行だけを追加し、source680/binary262を固定した。正式UI22089は44/undo7/履歴54/date33/旧W10置換30、history97341は新248/旧490/410/191、input70325は元809/1288/591、editing60009は元global969/置換963/確認480、readonly64101は元60/132/206/140/176/60を実行中。全て元handleの終端とsource/binary不変を確認してから成功判定する。今回性能/fuzzの新計測とは数えない。

- 正式固定群の待機中に、次のNormal編集W10をNativeだけ/tmpで独立観測した。88708（w10-normal-edits-native-probe）は20操作×完了/実SIGINTの40観測でterminal0、/tmp/rust-vim-w10-normal-edits-probe.jsonへ画面/全状態/rawを保持。dd/dw/d$/dG/cc/cw/c$/s/C/S/J/2J/rX/~/guw/gUw/g~~/p/P/dotを対象にした。特にp/PはSIGINTでも貼付を完了し、delete/join/replaceは本文を変えずに止まるため、一律Command cancelでは合わせられない。今回のfooter正式群には混ぜず、次componentの先行Native資料とする。runtime source/binaryは変更していない。

- 正式UI22089は元handleでterminal0。新44Main/Native全phase、旧undo7、履歴54実保存/端末復元、3timezone日時33、旧置換30対が成功した。source680の再照合はchanged=[]、旧Rust testfile193の全assert保持を検査した。例外はNative実画面で証明済みの通常完了ACK期待値1箇所の訂正と新testの追加だけ。残る正式4群の終端とbinary262の最終照合は未完了。

- 正式history97341を元handleでterminal0まで回収した。新絶対番号248、元数値/保存490、時刻410、undolist191の全状態/counter/元fileが成功。追加の入力待機/マッピング/silent実端末をhistory-report-final-input-stateとして固定binaryで実行し、message suppressionとACK待機が既存入力の再開を妨げないことも確認する。元CIにはこれらが既にあり、corpusや入力は変えない。

- 正式input70325/editing60009/readonly64101/input-state91534も元handleでterminal0まで回収し、全6正式群が完走した。最終監査26404はPASSED_HISTORY_REPORT_COMPONENT_GATES/errors=[]/pending=[]、source680/binary262固定後不変。元193Rust testfile・既存全Python corpus/入力/assert、CIの既存全行/順序、依存、既知差異/人待ちを保持した。Readonly historyの通常完了ACKだけは、保存済みNative206と独立composition/Main44が示す期待へ訂正し、元の本文/履歴/!pending/stale assertをACK後に全て保持した。
- 最終reviewでCoreの中立metadata/10entry再利用、実headerと仮想番号の区別、absoluteの0原点/完全一致/不在、Ex連続とNormal最新表示、W10背景とglobal抑制/境界、要求ID/現在buffer/入力所有/日時error/stale、ACK時のmessage解除とbar cancel時のcolon保持を確認した。Engineへ時計I/Oは追加せず既存Root formatterを使用する。長いreadonly出力/resize/任意Ex出力混在は今回完了範囲へ含めない。


### Normal編集のW10境界（154b23a後、実装中）

- coding-exploreで既存operator.rsのregister記録→Buffer::apply、delete.rsのrのcount検査→apply、put.rsの最初のundo保存を確認した。xのReadonlyIntent::Deleteを先例に、再開時にregister記録を二重にせず、結果範囲と入力/要求IDを保持して保存直前へ戻す。replaceはcount不成立では警告せず、putはNative同様SIGINTでも適用する。Nativeのu_save失敗はentryなしheaderを残すため、save_undo_linesではなく既存save_undo_headerを使う。
- 新scripts/differential-readonly-normal-edits.pyはNative40と同じ20操作×通常/SIGINTを使い、全register/mark/cursor/modified/4履歴値/警告回数/元fileを比較する。先行46833は全40中38不一致でterminal1、dot2例だけ既存x経路で一致した。元40入力とassertを保持し、未実装J/大小文字変換を既知差異や人待ちへ移さない。

- 新Engine4testはw10-normal-edits-engine-redで全4実失敗/terminal101。operate_range/line_rangeのNormal/Ex/Resume contextを明示し、register記録後から既存範囲を保留して再開時に二重記録しない。既存Ex行APIはEx contextのままにし、未接続のEx待機をNormalの途中状態として扱わない。rはcountの成立後、putは最初のundo保存前で待つ。finish_changeは待機中のoperator/Insert/dot情報を消費しない。
- 11944/23074（Engine新4/5+旧16）と38493（Driver build）はterminal0。C/Sの先行alias testはterminal101→c$/cc経路へ接続してgreen。99029（同じ元40）はterminal1だが28状態/警告回数は全一致し、12差はJ/2J/~/guw/gUw/g~~の未実装だけになった。/tmp/rust-vim-w10-normal-edits-second-failed40.jsonへ保持。Clippy3957はterminal0、workspace53850は新5込み1491 Rustでterminal0だった。
- 同じ40を先頭に保持し、インデント/日本語/空行/空bufferと逆向き範囲の96を追加した136へ拡張した。36998（expanded-first）はterminal1で24差、/tmp/rust-vim-w10-normal-edits-expanded-failed136.jsonへ全資料を保持。うち12は元の未実装操作、12は末尾UTF8 byteのmark、空行d$の不要保存/警告、空ciwのregister、空buffer p/P中断の差。新mark/empty delete/empty put testの先行実失敗を保持し、Inclusive markは終端書記素の末尾byte、空行のInclusive deleteは保存不要、putはBUFEMPTY/レジスタ種別で2回目の保存失敗を分けるよう修正した。
- 79123（Native文字/行レジスタp/P8観測）はterminal0、文字単位p/PのSIGINTは本文を変えず、非空bufferへの行単位pは実行する。空bufferも同じ規則だと推測せずNative C register.c/do_putのu_save分岐と元136の失敗で確認した。Readonly putの操作marksは警告前に記録する。
- :enew後のNative空buffer changeの初回22107はInsert未終了のため観測queryが本文へ入りterminal1。fixtureのcommand末尾へEscapeを追加し、20879はcc/cw/c$/ciw×通常/SIGINTの8観測でterminal0。全てseq1/未変更、registerは未設定、成功時操作markは先頭、中断時は未設定を確認した。先行Engine testを実失敗にし、低水準Editorの論理emptyでもChangeは警告/undo保存するよう修正。83183は新10+旧16でterminal0。
- 38959（同136の再比較）は継続中で、現時点77観測まで元の未実装12以外に差なし。最新ソースの全workspace42620とClippy thirdを追跡中。正式freeze/CI追加/監査/commitは未実施。元136入力を削らず、J/大小文字変換の実装、文字/ブロック/特別registerのput境界、Visual/検索演算/空範囲/生成入力・実Mainの追加照合も続ける。全goal active/PARTIAL。

- 38959（expanded-second）は元handleでterminal1、136中124全状態一致・未実装6操作の通常/SIGINT12差だけになった。/tmp/rust-vim-w10-normal-edits-expanded-second-failed136.jsonへ全観測を保持し、先行136の入力リストと同一である。新規空buffer変更前のDriver build-secondによる予備照合であり、最新ソースの正式全136成功とは扱わない。
- 最新sourceの42620（全workspace）は元handleでterminal0、1496 Rust/失敗0/ignore0。52336（Clippy third）もterminal0、fmt/diff whitespace検査も成功。:enewのcc/cw/c$/ciwの警告とentryなし/ありheaderを新Engine10の一部で検証した。正式Main build、全build gate、旧corpusの固定binary再実行、CI追加、監査/commitはまだ行っていない。
- 前turnで新機能をcommitした場合と違い、今回は12件の未実装を含むWIPを保持する。J/大小文字変換を既知差異/人待ちへ移さず、元40/拡張136のassertは削除しない。現在はlive processなし。次の実装前にdocs/codex-goal.md作業指示と本progressを再読し、154b23aを基点に進める。

- 前turnは範囲演算/r/putの保存前待機とNative124一致まで実装を進めたため進捗あり。J/gJはNative normal.c/nv_join・ops.c/do_joinを読み、count/indent/句末空白・dot・MarkPolicy::Joinを接続した。Engine先行3testはw10-normal-join-redでterminal101、Line.as_str未対応のcompile失敗をchars()へ訂正した後の4494は新3/旧10でterminal0。Native80の28936は12差/terminal1、/tmp/rust-vim-normal-join-first-failed80.jsonへ保持。空結合後のcursor丸めと末尾行への大きなcountでの無変更だがmodified/元cursor/.markを追加先行testで再現して修正、23785新5/旧10はterminal0。98380（同80）は全状態/履歴4値/元fileでterminal0。
- 大小文字変換は既存のNative case table/原byte decoderを再利用し、Lower/Upper/Swapの範囲演算と単独~を追加した。caseにはregisterを書き換えず、無変更でもundoを保存し、~だけは次文字へ進む。先行3test実失敗→43655 green。検索付きcaseのdotは旧prefix分岐がpanicしたため新testで実失敗を保持し、gu/gU/g~を保存して29053 green。Case96の93585は10差/terminal1、/tmp/rust-vim-normal-case-first-failed96.jsonへ保持。UTF8 ß→SS、Exclusive終端の前文字先頭、行単位case後cursor0とPC markを先行testで再現して修正。53582は元96を先頭に検索/dot12を加えた108で全状態/履歴4値/元file terminal0。unused importのClippy失敗65532も保持、83839は修正後terminal0。workspace64832は1507 Rust/失敗0/ignore0でterminal0。
- 98789（同じ元136）は全状態/警告回数/4履歴値/元fileでterminal0。文字/名前付き/黒穴register、Visual d/c、検索演算、:normal!/global/mappingを48追加した184の6636は5差でterminal1。/tmp/rust-vim-w10-normal-edits-expanded-first-failed184.jsonへ保持。検索演算はEnter経路で保留した警告Effectの取り出しがなく、黒穴xはyankしないのにmarkを記録していた。新test2の実失敗→Editor::handle出口で未配送warningを一度だけ取り出し、_xのyank mark記録を抑止して13658 green。88226の同184は全状態/警告回数/履歴4値/元fileがterminal0。
- Main60の61345は26差/terminal1で、6観測はSIGQUIT後のchange入力が失われ保存へ進まないtimeoutだった。/tmp/rust-vim-w10-normal-edits-main-first-failed60.jsonへ全60/raw/errorを保持。22110の実FIONREAD probeはNativeの警告中tty queue0/Main2で、後続Z<Esc>がMainの1byte readerに残りSIGQUITで消えることを証明した。red log w10-quit-prefetch-probeはqueue0/2・保存Z/空を保持する。新Root testは最初--bin指定で0testのvoidだったため成功扱いせず、--lib-redで未実装APIのcompile失敗を確認した。警告前に既存raw typeaheadだけを保持して1byteずつ後でdecodeし、SIGINTは破棄/SIGQUITは保持する。Root4213は新1を含む31test terminal0、35835のgreen実probeはqueue0/0・保存Z/双方となった。EOF時も未完UTF8を配送する新testは17415で実失敗、1214の修正後32testがterminal0。
- Main60の表示差は行数変化の報告/Insert文字入力でW10が消えることと、全行削除のNo lines footerだった。新先行testを実失敗にし、変更箇所でfooterを置き換え、実際に完了したSIGINTのlinewise putでも末尾でW10を戻さないよう修正した。Native bare Escapeの既定1000ms timeout中の中間Frameを完了Frameと混同しないため、同じ入力/信号/ISIG時間assert/10秒期限を保持したまま、Escapeを含む通常/QUITだけframe前に1.1秒待つ。失敗60は消さず保持した。
- 8216の同60Main/Native対は全during/post/ACK後screen/cursor・save/source・1002ms/実SIGINT/QUIT・端末復元でterminal0。20715の既存基本13もterminal0。最新Root EOF変更前の予備Main buildであり正式freezeとは分ける。全gate/旧corpus再実行/CI追加/監査/commitは未実施で全goal active/PARTIAL。

- 10059（all-gates-first）は元handleでterminal0。1513 Rust/失敗0/ignore0・fmt/clippy・alltargets/allfeatures/no-default/release・Main/examples全buildが成功。Core/EngineへのI/O追加や依存追加はない。Root prefetchは警告を待つ前のraw byteだけを保存し、以降のterminal option更新を尊重するため後で1byteずつdecodeする。NOFLSH等の端末flagは変えない。
- 入力途中のInsert footerを閉じてから正式freezeする。新View testはw10-insert-footer-view-redで実assert失敗（空footerとNative -- INSERT -- の差）→greenでterminal0。既存messageの優先度は保ち、message/commandがなければInsert footerを表示する。元Main60を全て先頭に保持し、i/a/o/OのX入力後のInsert画面と、その後のEscape復帰を12対追加して72にした。元の入力/信号/時間/画面/保存assertを削除しない。最新全gate secondを実行し、新Mainを用いて72を予備照合する。

- 最新Insert footerの予備Main72の53845は元handleでterminal0。先行72の8差はNative edit.cのshowmode/change_warningと実画面に従い、typed i/aは待機前から文字入力中まで「-- INSERT -- W10...」を保持、o/Oは通常Insert footer、SIGINT時はmode/footerを消すよう修正した。新規View oracleの訂正であり、既存committed testは変更しない。workspace31717は1516/ignore0、Clippy32995もterminal0。
- Jのcount補正後のdotを4例追加し、元80を先頭に保持した84の29890は4差/terminal1。Native nv_joinはremainingへ補正してからredoを準備するため、保留Commandには元countを保ち、redoには有効countを保存した。新単体testを実失敗→green、88141（w10-normal-join-clamped-green）は同84全状態/4履歴値/元fileでterminal0。先行84失敗は/tmp/rust-vim-normal-join-clamped-first-failed84.jsonへ保持する。
- 中断後の新しいdotを独立Native8+4観測で確認した。dd/dw/J/~/gu/gUは中断したCommandをredoへ残すがrは以前のredoを保つ。cc/cw/sの中断後dotは新しいInsert入力を待つ。新Engine2testを実失敗にし、変更記録にInsert完了flagを加え、中断Commandを入力cancel前に確定する。46458（w10-interrupted-redo-green）は新17/Join6/Case6/旧16がterminal0、2359（最新Driver/Main build）もterminal0。
- 80494（w10-normal-edits-all-gates-final）は元handleでterminal0。1519 Rust/失敗0/ignore0、fmt/clippyと全8build/test gateが成功した。CIへ新Normal編集差分/実端末/J/Caseの4行だけを追加し、source690/binary262を固定した正式7群を開始。旧test/corpus/assert/閾値は削らず、完走・監査前には成功と扱わない。

- 正式freeze中に、次の未接続Ex行境界の独立Native16を/tmpだけで採取した。27086（w10-ex-line-native-first）は元handleでterminal0。deleteはSIGINTで本文を変えず空headerを残し、copyは実行、moveは最初の0行保存と複製を実行してから2回目の元行保存で停止し、複製が残る。yank/no-op moveは警告不要。Native ex_cmds.c do_move/ex_copyのu_save分岐も一致した。この観測をEngine実装成功とは扱わず、正式Normal7群が終わるまでsource/binaryは変更しない。

- 正式Native75781は元handleでterminal0。184全状態/警告回数/4履歴値/元file、J84・case108も全一致した。Main新72も同じ固定binaryで全phase/実保存/ISIG時間/端末復元が成功し、PTY群は旧corpusを続行中。
- 次component用/tmpのEx16 baseline先行比較は、NativeとDriverに別file pathを使ったため% registerだけの差を無警告4にも作っていた。全失敗資料を/tmp/rust-vim-w10-ex-line-baseline-first-invalid-path16.jsonへ保持し、Native観測の元pathをDriverへ同一条件で渡した。% registerのassertは除かず、訂正fixtureの再比較もterminal1となることを確認した。Normal正式7群のcorpus/ソースには変更していない。

- 正式全7群を元handleでterminal0まで回収した。184/J84/case108、新72/旧基本13/旧置換30/旧履歴表示44/旧undo7、undo809/Normal1288/mapping591・input47/mapping/silent、absolute248/数値保存490/時刻410/undolist191・日時33/実保存54、global969/置換963/確認480/Visual原byte128、readonly60/132/206/140/176/60、拡張UTF8置換2890/原byte全状態120/原bytePTY48/大小文字12buffer・10save・既存意図的拒否2が成功した。
- 最終監査53781はPASSED_NORMAL_READONLY_EDITS_COMPONENT_GATES/errors=[]/pending=[]。source690/binary262は固定後不変、旧197Rust testfile・Root内の全既存assertを保持（新field初期化だけを追加）、既存全Python script・元CI全行/順序・Cargo/lock・人待ち/意図的差異も保持した。33新RustはEngine17+Join6+Case6+View2+Root2。先行失敗と元入力のprefix一致、独立FIONREADと中断後dotのNative8+4も監査した。
- 最終reviewで、警告前register/markと再開時の非重複、Normal/Ex context、stale request/buffer、空範囲/UTF8終端byte、0行保存と正サイズ保存の中断差、Jの有効countと元再開Command、未完了Insertとdot、SIGINT破棄/SIGQUIT保持とraw decode/EOF、mode/footerの寿命を確認した。依存やEngine内I/Oを追加せず、テスト/閾値を弱めない。完了scopeは今回の選定Normal状態/80x24表示であり、W10全体/M3全体/latest clone releaseの達成へ広げない。

- 実装をe49cd1979cb8c03964092069735fde037adb0adc（feat(editor): preserve readonly edit boundaries and redo）へcommitした。postcommit62361もPASSED_NORMAL_READONLY_EDITS_COMPONENT_GATES/errors=[]/pending=[]でterminal0、source690/binary262不変、作業tree cleanを確認した。残件は次のEx行d/m/tのW10境界から進める。Native16/同条件baseline16の12差は/tmp/rust-vim-w10-ex-line-{native,baseline}.jsonにあり、先行の別path fixture失敗も保持している。全goalはactive/PARTIALのまま継続する。


### Ex行編集のW10境界（7b85224後、実装中）

- 既存execute_line_operatorはOperatorContext::Exで警告を通らず、transfer_linesは複写/削除を一括適用していた。Native ex_cmds.c do_move/ex_copyは最初の0行保存後に複写を行い、moveは元行の正サイズ保存でSIGINTにより止まる。独立Native16とbaseline16の12差を保ち、同じ先頭16を含む120を永続scriptへ追加した。95145（w10-ex-lines-native-red）は全120/92差でterminal1、/tmp/rust-vim-w10-ex-lines-first-failed120.jsonへ保存済み。
- Ex新4testの初回はByteText/Key APIのcompile失敗、訂正したw10-ex-lines-rust-red-compiledは警告不在の実assertで全4失敗/terminal101。新Core testも新API未実装でterminal101。Coreは既存apply/UndoTreeを使い、partial moveの複写entryとmark移動だけを保存し、state_versionだけ前の値を保つ。2477（Core新1/undo/marks）はterminal0。
- 移動の中断後u/uCtrl-RをNative8で独立確認した36257はterminal0。複写の残った本文はundo/redoされ、moveでは両方向ともmodified=false、copyのredoはtrueとなる。Native16の画面は通常Ex d/m/tでもSIGINT後W10を保ち、Interrupted/ACKを出さない。新規Ex testのACK期待だけをこの独立画面へ訂正し、既存testは変更しない。
- ExDelete/Transfer intentへ解決済み範囲/移動先を保留し、print flagsも待機後へ渡す。registerは再開時に二重記録せず、Exではdotを上書きしない。MoveInsertは元行削除前のmark位置とundo複写entryだけを記録する。green-firstは指定test名line_operationsが存在せず実行前に失敗したため成功扱いしない。green-compiledは新3成功/1失敗で、誤った新test入力Key::Control('r')が製品では文字rへ正規化されることを確認し、物理Ctrl-RのKey::Char('\x12')へ訂正した。green-key-correctedは新4/旧line_transfer/line_operatorsでterminal0。
- Driver22199 buildはterminal0。元120入力を保持した18646（w10-ex-lines-native-green-first）、workspace7337とClippy45774を追跡中。新Main script20対は元8操作を使い、変更6操作の通常/SIGINT/SIGQUIT18対、警告不要のyank/no-op move2対で、全80x24画面/カーソル/保存/ISIG時間/端末復元を比較する。まだMain build/実行前。

- 30948（w10-ex-lines-native-green-second）は同120の全状態/警告回数/4履歴値/元fileがterminal0。先行92差の後、18646の3差はSIGINT時bar tail中止後のcolonだけで、/tmp/rust-vim-w10-ex-lines-second-failed120.jsonへ保持した。ExDelete/Transferも未実行tailがあればprevious_commandを戻す。修正後120を/tmp/rust-vim-w10-ex-lines-first-matched120.jsonへ保持。
- 92028のMain20は本文/保存が一致したがSIGINT moveの未描画複写だけ1差でterminal1。/tmp/rust-vim-w10-ex-lines-main-first-failed20.jsonへ保持。独立Native描画6+4観測21667/94259はterminal0で、l/j/gg/G/3j/$/set roでは旧行と~を保ち、Ctrl-L/x/Insert文字入力で複写を描画する。新View testは実assert失敗→13991はカーソルが旧buffer EOFを超えると索引panic、green-indexも置換が適用されておらず同panicを再現し、実際のRenderer.prepareの索引計測にもfallbackを入れたgreen-index-fixedはterminal0。
- 48367のMain30は全本文/カーソル/保存一致、Ctrl-L後のW10 footerだけ1差でterminal1。/tmp/rust-vim-w10-ex-lines-main-first-failed30.jsonへ保持。新View footer assertを実失敗→Ctrl-L時W10解除でgreen。12902（w10-ex-lines-main-pty-third）は同30で全phase/cursor/保存/ISIG時間/端末復元がterminal0、/tmp/rust-vim-w10-ex-lines-main-first-matched30.jsonへ保持する。
- Native保存後undo/redo4の19786はterminal0。中断直後にmodified=falseでも、保存後にundoした元本文はtrue/redoで保存本文はfalseになる。新Ex testのsaved-redは実assert失敗。state_version自体を旧値へ潰す案をやめ、Nodeにunreported_state aliasを追加してEngineの未変更判定へ渡し、成功保存時に全aliasを解除する。58211の新Ex5/旧行test、61050 Coreがterminal0。新Core testの空header継承assertはunreported-header-redで実失敗し、versionが変わらない予約だけaliasを継承するよう修正、21201は元handle terminal0。
- 全gate39237（w10-ex-lines-all-gates-first）は1527 Rust/失敗0/ignore0・fmt/clippyと全8build gateでterminal0。これは最後の空header alias継承修正前の予備gateであり正式成功とは分ける。Driver/Mainの67421 buildはterminal0。共有observerへ既定空文字のafter_interruptだけ追加し、旧callの分岐/全assertは維持。Native差分は元120を先頭に、named marks付き中断後のu/uCtrl-R/保存後u/保存後uCtrl-Rを16追加した136で44459を追跡中。最新Main30は完走済み。

- 44459（136）は元handleでterminal1、元120と追加15は一致し、中断2deleteの空header保存後undoだけmodifiedがNative true/Main falseの1差だった。/tmp/rust-vim-w10-ex-lines-first-failed136.jsonへ全資料を保持。新Ex保存testへ同caseを追加して実assert失敗→Core record_undo_saveで保存位置以外をforce_modifiedとして区別しgreen。Native undo.c u_unchanged/u_unch_branchの全header UH_CHANGED設定に対応し、既存state_version APIは維持する。
- print flagsの独立12PTYの14859はterminal1、通常6と中断copy3の9差・中断move3一致。/tmp/rust-vim-w10-ex-line-print-probe.jsonへ保持した。Nativeは通常時W10/印字/ACKを元背景へ重ね、copy SIGINT時は行番号だけ（p/lは空行）を出してInterrupt ACK、move SIGINTではprintへ進まない。新View print testは25600で実assert失敗、既存readonly背景/ACK機構へ接続してgreen。
- 最新全gate98837（w10-ex-lines-all-gates-second）は1528 Rust/失敗0/ignore0・fmt/clippy・全8build gateで元handle terminal0。Nativeは元136を先頭にprint12を追加した148で20774を追跡中。Mainは元30を先頭にprint通常/SIGINT/SIGQUIT18を加えた48で18775が全phase/cursor/保存/ISIG/端末復元terminal0、/tmp/rust-vim-w10-ex-lines-main-first-matched48.jsonへ保持。既存201Rust testfileは全byte不変を確認した。正式freeze/CI2行追加/最終7群/監査/commitはまだ行っていない。

- 20774（w10-ex-lines-native-expanded-second）は元handleでterminal0。先頭136を保持した148全状態/警告回数/4履歴値/元fileが一致し、/tmp/rust-vim-w10-ex-lines-first-matched148.jsonへ保持。18775（Main48）も全phase/cursor/保存/ISIG時間/端末復元でterminal0、/tmp/rust-vim-w10-ex-lines-main-first-matched48.jsonへ保持。
- CIへ新Ex状態/実端末の2行だけを追加した。61593（w10-ex-lines-all-gates-final）は1528 Rust/失敗0/ignore0・fmt/clippyと全8build gateが元handleでterminal0。48812のfreezeはsource695/binary262。正式native95930/pty64089/input76233/history57625/editing3805/readonly76693/case-raw87658を開始し、完走までsource/binaryを変更しない。新Native148・旧Ex行/移動・Normal184/J84/case108、Main48/旧72/基本13/置換30/履歴44/undo7、旧input/history/editing/readonly/原byteの全corpusを保持する。readonly群には共有observerの既定動作を確かめる旧clock14対も含める。最終監査/tmp/rust-vim-ex-lines-audit.pyは準備済み。

- 正式freeze中に次のread/filter境界を/tmpだけで観測した。31611（w10-read-filter-native-first）はNative16で元handle terminal0。通常read/0read/read bar/globalはSIGINTで本文を変えず、read !printfと%!/1!filterは結果を適用した。同じpath/入力の/tmp baseline16はw10-read-filter-baseline-redでterminal1、全16でwarningが未接続、通常read中断4は状態にも差がある。/tmp/rust-vim-w10-read-filter-{native,baseline}.jsonへ保存した。新Ex148/Main48の成功scopeへ含めず、現在のsource/binaryは固定のままにする。

- 正式7群をすべて元handleでterminal0まで回収した。新Ex148/旧Ex行170/旧移動194/Normal184/J84/case108、Main48/旧72/基本13/置換30/履歴44/undo7、undo809/Normal1288/mapping591・input47/mapping/silent、absolute248/数値保存490/時刻410/undolist191・日時33/実保存54、global969/置換963/確認480/Visual原byte128、observer14/readonly60/132/206/140/176/60、拡張UTF8置換2890/原byte全状態120/原bytePTY48/大小文字12buffer・10save・既存意図的拒否2が成功した。
- 最終監査42084はPASSED_EX_LINE_READONLY_COMPONENT_GATES/errors=[]/pending=[]。source695/binary262固定後不変。旧201Rust testfile・Root source・元CI全行/順序・既存全Python corpus/入力/assert・Cargo/lock・人待ち/意図的差異を保持した。共有observerの差分はafter_interrupt既定空文字の追加と条件付き後続送信だけで、既存呼出しは分岐へ入らない。新9RustはCore1/Ex5/View3。先行120/136の失敗と元入力prefix、Main20/30とprint probe12の保持も検査した。
- 最終reviewで、検証→警告→保存の順、警告前register/mark・再開時非重複、Ex専用intentによるdot保持とbar/global取消、stale request/現在buffer、MoveInsertの元行非削除/mark/undo、未報告のalias・空予約継承・保存後UH_CHANGED相当の区別、保存版/履歴位置と非同期save、旧表示と実cursor/本文/viewportの分離、EOF索引fallback・Ctrl-L/本文編集/resizeによる背景解除、printとSIGINT copyの行番号prefix/ACKを確認した。EngineへI/Oや依存を追加せず、元test/corpus/閾値を弱めない。選定80x24の状態/表示に範囲を保ち、長い出力・scroll・表示option全組合せやread/filterの成功へ広げない。


### read/filterのW10境界（a563f4d後、実装中）

- 前componentをa563f4dd516f947f510970d463ed5bb2bb841cc7へcommitし、postcommit37308もPASSED_EX_LINE_READONLY_COMPONENT_GATES/errors=[]/pending=[]、cleanだった。全goalはactiveのまま。
- Native ex_docmd.c ex_readはu_save後に名前/alternate/readfileへ進む。通常readはSIGINTでreadfileが止まり、alternateも設定しない。ex_cmds.c do_filterはtempfile入力/command準備後、出力先0行保存で警告し、call_shell後にgot_intをresetして出力を読む。通常file readとshell read/filterの差を既存Native16から区別した。
- 新Ex3testのw10-read-filter-rust-redはwarning不在の実assertでterminal101。ReadFile intentはpath/after/FileIoOptionsを所有し、再開時だけalternate/Load要求を発行して後続をdefer_ex_after_loadへ引き継ぐ。ShellFilter intentは展開済みcommandと設定/snapshotを含むRunFilter effectを保持し、pending_shellを保ったまま中断入力を捨て、0行予約を一度だけ作ってdispatchする。Replaceは予約済みのときContinueで同じundoへ合流する。92570（新3/旧read/shell/configured）とDriver6358がterminal0、同条件baseline16のgreen-firstも全一致でterminal0。先行16全差は/tmp/rust-vim-w10-read-filter-first-failed16.jsonへ保持した。
- scripts/differential-readonly-read-filter.pyは元8kind×通常/SIGINT16を先頭に、空行/日本語/indent48、++bin/enc/edit/失敗file/空shell/pipe/匿名18を加え82。38693はterminal1で80一致/匿名2差、/tmp/rust-vim-w10-read-filter-first-failed82.jsonへ保持。匿名caseのprelude :enewはEngine未実装で、read以前の本文/名前がNativeと異なった。case/入力/全assertは削らず、匿名作成を別に接続する。
- Main1655は24対中9差でterminal1、/tmp/rust-vim-w10-read-filter-first-failed24.jsonへ保持。global readのcommand/filename報告とInterrupted ACK、filter3行の件数ACK、1行filterのW10 footerだけが差だった。新Ex report testを実assert失敗にし、PendingFilterへ警告前背景を保持、3行超既定report/少数行footer、global read背景と読込完了の件数/byte報告を接続してreport-green61754がterminal0。Main12818 build後の96977は同24全phase/cursor/保存/ISIG時間/端末復元がterminal0。/tmp/rust-vim-w10-read-filter-first-matched24.jsonへ保持。各独立temp rootだけ<root>へ正規化してfilename行を照合し、画面行/カーソル/assert/時間閾値は除かない。
- 初回workspace88188は旧rv-engine/tests/file_readonly.rsのread_and_read_edit_preserve_destination_accessが即Loadを期待して失敗。Native16/拡張の++editケースが示す通りreadonly=trueのreadは警告を挟むため、旧testはWarnReadonlyがあればdestination=trueをassertして成功Eventを返す手順だけ追加した。元のreadonly/source/read_edit全8組・本文assertを保持した。legacy-access-greenはterminal0。workspace41596/Clippy48278もterminal0（enew追加前）。
- 匿名作成は既存new_buffer/name/option管理を使うexecute_empty_fileとEx enewへ接続する。未保存拒否/force/新しい空の本文とhistory・alternate/グローバル既定値/引数拒否の新5testを追加。red初回は存在しないset_local_option、訂正過程のsyntax errorを保持し、5test green-fixedはterminal0。元匿名2のNative実不一致を先行証拠とする。Driver third buildはterminal0。現在28102（同82）、68045（enew24全状態/roのlocal/global/4履歴値/元file）を追跡する。M4全体や新buffer管理全体の完了とはしない。
- 未検証/未実施: tempfile入力の符号化・一時file準備の失敗が警告より先になる境界（Native do_filterの順序から確認が必要）、read/globalの長い出力/codec表示、全build/freezeと既存corpus、CI追加、監査/commit。既存test訂正は警告完了の手順だけで、期待するreadonly/本文を弱めない。

- 96977（Main24）と28102（同82）は元handleでterminal0。匿名82の元inputと全assertは保持し、実際のenew実装で初期状態を揃えた。enew24の68045は7差でterminal1、/tmp/rust-vim-empty-file-first-failed24.jsonへ保持。新匿名bufferはglobal ro=trueでもlocal ro=false、空の匿名bufferを再作成するとnamed alternateを保つ、dirty enewがbarで失敗するとcolonを更新しない点を新unitの実失敗から修正した。新empty unit6とread系はoptions-repeat-greenでterminal0。
- 1929（同enew24）/44869（元24を先頭に代替fileへ戻る/normal xを追加した36）は全状態/ro local+global/4履歴値/元fileで元handle terminal0。workspace4202（third）は1538 Rust/失敗0/ignore0、Clippy34651もterminal0。enewはM3の匿名read準備に必要な範囲であり、M4のbuffer/window管理全体を完了としない。
- Native入力codec試作11322は4観測でterminal0、fenc変更後のfilterはW10を出さず出力を適用した。file option変更時のcurbufIsChanged条件を含むため、tempfile準備失敗より前/後の警告順序を証明したとは扱わない。/tmp/rust-vim-w10-filter-preflight-native.jsonへ保持し、prepare失敗順序は未検証として残す。
- CIへ新read/filter差分/実端末/enew差分の3行だけを追加し、71395（all-gates-final）は1538 Rust/失敗0/ignore0と全8gateでterminal0。19554でsource700/binary262を固定した。正式native18939/pty82213/input11334/history15710/editing9645/readonly40620/case-raw72820/io93012を開始。io群はread ++editの1280/全状態388/失敗32/実PTY24、既存Ex read・shell IO/PTY・readonly109/保存52/PTY8・binary shellを保持して実行する。Source/binaryは完走まで変更しない。最終監査/tmp/rust-vim-read-filter-audit.pyは旧Rust testの警告完了protocol追加だけを許し、元assert/CI行/旧Python/依存/既知差異/人待ちと失敗資料/inputを照合する。

- 凍結検証中の独立4観測w10-read-diagnostic-probeはterminal1。`read %:s/\(/X/`の通常は一致、中断2では#がNative source/Main空、bar通常では後続normal xが誤実行され本文/mark/register差だった。Native診断と全状態を/tmp/rust-vim-w10-read-diagnostic-probe.jsonへ保持。executorのWarnReadonly早期returnがfilename_diagnostic処理を飛ばすことを確認。8群は継続中でsource/binaryは未変更。正式8群を回収後に最小修正と元4観測の再検証を行い、現freezeだけでcomponent成功とはしない。

- 追加self/resolved20観測（24930）はterminal1。新規pathでは中断後#は空だが、既存selfでは#を更新する。引数なしreadは通常時も#を変えない。%:pの非同期解決を挟んだbar中断はcolonも誤更新された。Native setaltfname→buflist_newの既存再利用と、finish_filename_completionがpending_readonlyへprevious_commandを渡していない点を確認。未適用の最小修正は/tmp/rust-vim-read-diagnostic-fix.py。実端末追加12の20152もterminal1で診断の事前表示/件数/ACK差を保持（/tmp/rust-vim-read-diagnostic-pty.json）。診断付きSIGQUITはNative自体の待機時間が既存基本caseの<.8s仮定に合わず、harness観測失敗として区別し、成功と数えない。元正式24の全assert/時間閾値は変更しない。

- 正式8群は全て元handleでterminal0まで回収。pre-diagnostic監査18045はsource700/binary262不変、1538Rust/失敗0/ignore0、旧204Rust testfileの警告完了protocol追加だけ・元CI行/順序・旧Python248本・Root source・依存・人待ち/意図的差異保持でerrors=[]/pending=[]。/tmp/rust-vim-read-filter-pre-diagnostic-{frozen,audit}.jsonへ固定。
- 追加2Rustのw10-read-diagnostic-unit-redは本文（addedがdded）と暗黙readの#更新の実assertでterminal101。最小修正で5/6成功、残りは新testのcommand_is_pendingが診断ACKも含むことを見落としていた。ACK前はpending=true、Enter後に本文保持/pending=falseを追加し、元の本文/診断assertは削らずgreen-ackがterminal0。ReadFile intentが診断を所有し、再開後Loadのpending_exへ以前のcolonを引き継ぎStop診断を設定する。filename解決から警告へのprevious_command伝達も補った。暗黙readは#を保ち、中断時は明示pathの既存bufferだけ#へ設定する。
- 新差分scriptは元82入力/assertを先頭に保持して102へ拡張。独立20の49122・102の19267・fmt/clippy/test/全8gateの12399を開始。診断を含むMain画面12の未一致は状態比較の成功へ混ぜず、表示/ACKとNative SIGQUITの観測条件を別の未完了項目に残す。

- 49122（独立20）と19267（元82を先頭にした102）は元handleでterminal0。12差→同20全一致を確認し、102の元入力/全state/4履歴値/警告回数/元fileを保持した。全gate12399は1540Rust/失敗0/ignore0と全8build gateでterminal0。source700/binary262を再固定し、前freezeとの差はEngine ex/loading/readonly・Ex executor・新unit・新差分の6fileだけ。正式再検証36720（102/enew36/旧ex-read）と14564（基本Main24）を開始。前8群の凍結監査と後修正の証拠を別phaseとして記録し、前8群が最新binaryで実行されたとは主張しない。監査は/tmp/rust-vim-read-filter-post-diagnostic-audit.py。

- 36720（102/enew36/旧read87）と14564（Main24）は元handleでterminal0。最終監査11931もterminal0で、source700/binary262固定後不変、1540Rust、旧204testfile（warning完了protocol追加だけ）/旧Python248/Root/元CI行/順序/依存/人待ち/意図的差異の保持、先行失敗と全入力の保持がerrors=[]/pending=[]。前8群と追加修正後の検証を明示的に分けた。新12Rustはread/filter6・enew6。設計/判断/チェックリストへ今回の限定scopeと残件を反映した。次は未一致のfilename診断付きMain表示/ACK、Native SIGQUIT待機条件を切り分ける。


### filename診断付きreadのMain表示（6cba9f1後、調査中）

- read/filter componentを6cba9f19f93b86889091da0e7cb6ceaea94c1038へcommit。postcommit21462もPASSED_READ_FILTER_READONLY_COMPONENT_GATES/errors=[]/pending=[]でterminal0、作業treeはcleanだった。全goalはactiveのまま。
- 次は/tmp/rust-vim-read-diagnostic-pty.jsonの12対/6失敗に基づく。通常のread/currentと明示selfの6対は成功。診断付き2kindはW10前のE54、完了後のfilename/件数とACK、中断後のE54/W10/InterruptがMainに欠ける。SIGQUIT2観測はNative自体の1.168s待機が基本<.8s仮定に合わず観測assert失敗であり、正常と数えない。
- 独立Native12観測81717（w10-read-diagnostic-signal-native）を開始。元の比較script/閾値を変更せず、別の観測専用tmpで秒数を判定せず採取し、Nativeのsignal条件を切り分ける。現時点のrepo source/binaryは6cba9f1から未変更。Native change_warningはmsg_end後にui_delay(1002,TRUE)、SIGQUIT handlerはmch_delay中にreturnする。MainはWarnReadonlyへ一律1002msとSIGINT/SIGQUIT wakeを使う。原因はまだ確定していない。

- 81717は元handleでterminal0、Native12を/tmp/rust-vim-w10-read-diagnostic-signal-native.jsonへ保持。通常readは無signal約1.016s/INT約0.164s/QUIT約0.165s、診断付きは約2.009s/INT約0.164s/QUIT約1.158s。元比較script/閾値は不変。fileio.c filemessはmsg_scroll=false時にcheck_for_delay(FALSE)を呼び、screen.cは未消去errorにui_delay(1006,TRUE)を行う。警告後に続くfile報告の追加待機という仮説を立て、次に呼出し順/実端末phaseを観測して確定する。Rootへの追加待機はまだ未実装であり、Engine同期/I/Oなしのルールを守るためEffect/Eventの形を決めてから接続する。

- 新View2 test（w10-read-report-view-red）は診断行欠落の実assertでterminal101。FilenameDiagnosticで既存messageとNative displayを分け、RegexのParseに任意Native情報を加えてE53/E54（capture/noncapture・通常/very-magic）を渡す。既存の日本語message assertは変更しない。ReadReportが警告前背景/診断/完了phaseを所有し、描画は診断→W10/またはfilename報告→ACKへ接続。Root既存WarnReadonly待機の中だけで、診断付きfile readの非中断時に1006msの追加待機を行う。新Effect/EventやEngineでのsleep/I/Oは追加しない。
- Native filenameエラー4の独立観測w10-read-native-error-kindsは期待するE53/E54と元source保持を示した。18014の新View2、62872のEngine/Ex/Regex/View全crate、83901のMain/Native12全phase/cursor/保存/ISIG/端末復元は全て元handle terminal0。元12の成功は/tmp/rust-vim-read-report-first-matched12.json。102の75894は継続中。
- 新Viewのstale buffer切替testはw10-read-report-stale-redで古い背景(next)が残る実assert失敗。異なるbufferで警告要求が完了したら診断reportと背景を解除する最小修正を入れ、74026で新3testを確認中。新PTYscriptは元12を先頭にE53/very-magicを足した30へ拡張し、元read-filter24のscript/入力/assert/閾値は変更しない。新scriptのdiagnostic時間範囲はNative独立12観測に基づき、normal1.8–2.5s/QUIT0.8–1.8s/INT<0.8sを検証する。基本caseは元閾値のまま。

- 74026（stale修正後の新3View）と75894（既存102）は元handleでterminal0。最新全gate44489は1544Rust/失敗0/ignore0と全8gateでterminal0。CIへ新PTYscript1行だけを追加した。元12を先頭にE53/very-magicを足した30実端末対（w10-read-report-pty-expanded）を開始、正式freeze/広域回帰/監査/commitはまだ。

- 拡張30の43026は元handleでterminal0、/tmp/rust-vim-read-report-first-matched30.jsonへ保持。追加でglobal診断2kind×3signalの26685を観測すると6対全てterminal1。通常は3 more linesの欠落/外側commandの重複と二重ACK、中断はInterrupted行だけ欠落した。/tmp/rust-vim-read-report-global-first-failed6.jsonへ保持。
- 新Ex2 testのw10-read-report-global-redはfilename報告後の3 more linesと中断行の実assertでterminal101。GlobalFrameへ開始時行数を保持し、診断read報告が完了していれば差分件数を追加して専用ACKへ終え、汎用history報告を重ねない。中断時はglobalの場合だけInterrupted行を保持する。55146（新Ex2）は元handle terminal0。Native/Main6の再確認用に97509でMain/Driverをbuild中。新PTYscriptは元30を先頭にglobal6を足して36へ拡張した。

- 15931（global6）と1351（全gate）は元handleでterminal0。最新全gateは1546Rust/失敗0/ignore0・fmt/clippy・全8build gate。source704/binary266を/tmp/rust-vim-read-report-frozen.jsonへ固定した。正式UI/native/filename/regexの4群を開始し、完走までsource/binaryを変更しない。UIは新36と旧read24/基本13/置換30/履歴44/filename実端末、nativeは既存102/enew36/旧read87/global969、filenameは文字列/原byte置換・診断/診断bar/入力/shell/NativeUTF8、regexは既存syntax/controls/composing/nonlinear/NativeUTF8/overlongを保持する。

- 正式4群の元handleはUI9503/native58802/filename37233/regex70625。全て同じsource704/binary266を使用する。監査/tmp/rust-vim-read-report-audit.pyを準備し、旧Rust testfile/旧Pythonを全byte保持し、Rootの変更は追加待機8行だけ、CIは新1行だけ、依存/人待ち/意図的差異と先行12/30/global6の入力/失敗資料を照合する。

- 凍結中に次のfilter準備失敗をtmpだけで観測。30868（w10-filter-preflight-native）は2件でterminal0。Nativeは起動時tempname()で確保した私有dirを書込不可にすると%!cat/1!catがE482になり、W10なし・undo seq0・modified=false。/tmp/rust-vim-filter-preflight-native.jsonへ保持。
- TMPDIRを0500にしたRoot baselineはterminal1で履歴/mark/modified/警告回数に差を観測したが、fileio/filter.rsは安全な無引用名のため/tmpへ直接tempdir_inする（既存decisionsの方針）。このbaselineはRootに同じ失敗を注入しておらず、fixture不一致と判明。実装不具合の成功/失敗証拠へ混ぜない。/tmp/rust-vim-filter-preflight-baseline.jsonを保持し、次は実際のfilter入力作成へ同じEACCESを注入する観測へ直す。現在のread診断reportの成功scopeには含めず、source/binaryは固定のまま。

- 次のfixtureを修正し、/tmp/rust-vim-filter-preflight-deny.{c,so}でRootの実際の/tmp/rust-vim-filter-*/inputのopen/open64/openat/openat64だけEACCESにする局所fault shimを用意した。ローカルgccで構築し、注入先2パスを/tmp/rust-vim-filter-preflight-root-trace.txtへ記録。w10-filter-preflight-injected-redはterminal1で、%!catはhistory/警告回数、1!catはhistory/mark/警告回数がNativeと異なる。本文/modified=falseは双方保持。Native0警告/seq0に対しRoot1警告/seq1なので、警告・undo予約が実際のinput準備失敗より先になる境界を再現した。全資料は/tmp/rust-vim-filter-preflight-injected-baseline.json。これは前のTMPDIR fixture不一致とは別の有効な失敗であり、次componentで準備→警告のEffect/Event境界を修正する。現在のsource/binaryは正式4群完走まで固定のまま。

- 正式4群UI9503/native58802/filename37233/regex70625を全て元handleでterminal0まで回収した。21737の最終監査はPASSED_READ_DIAGNOSTIC_REPORT_COMPONENT_GATES/errors=[]/pending=[]、source704/binary266固定後不変、1546Rust、旧206testfile/旧Python251本の全byte不変・元CI行/順序・依存/人待ち/意図的差異保持、Root変更が追加待機8行だけで旧flow/assert全保持、先行12/30/global6の入力/失敗資料の保持を検査した。新6RustはEngine1/Ex2/View3。設計/判断/チェックリストへ今回のscopeと残件を反映。全goalは未完了で、次は有効なEACCES注入2を使ってfilter input準備→警告/undoの境界を移す。


### filter準備→W10境界（3234b99後、実装中）

- 前componentは3234b99b332d523bda29c05c71492e748b7c3014へcommit、postcommit54415もPASSED_READ_DIAGNOSTIC_REPORT_COMPONENT_GATES/errors=[]/pending=[]、cleanだった。前ターンはprogress。全goalはactive。
- 有効なEACCES注入2（/tmp/rust-vim-filter-preflight-injected-baseline.json）を根拠にする。TMPDIR fixtureは不適切なので再利用しない。新Engine testは37520で即WarnReadonlyの実assert失敗→12318でPrepareFilter要求によりterminal0。現在sourceはWIP。
- PrepareFilter/FilterPreparedを追加し、readonlyのtemporary read/replaceだけ実I/O準備完了の後に警告を作る。pending_shellの準備taskが元effect/input/silent/previous colonを所有し、失敗時はwarned/undoを消費せず、既存のfilter失敗処理へ渡す。temporary Replaceの操作markはNativeの範囲へ準備前に設定（先行1!catの]だけRoot3/Native1だったため）。設定overrideを外側のPrepareFilterと保持するRunFilterへ両方反映する。pipeとWriteは既存経路を保つ。
- RootのWarnReadonly前に隠れた準備とrollbackを行う案は、準備失敗時にwarned/undo/markを巻き戻す必要がありhostの事前条件も不明確になるため採らない。新Effect/EventでI/O境界を表し、Engineへsleep/I/Oを入れず、Rootが準備済みresourcesをtoken単位で所有し、RunFilterで一度だけ消費する方式にする。
- BackendはPreparedShellIoで私有dir/入力file/構築済みCommand/output pathを所有し、run時にinputを再符号化/再作成しない形へ分割中。Root/driverのpool・実行/取消cleanup接続、旧成功testへの準備完了protocol追加、新失敗/重複/古い要求/cleanupのtests、全gate/差分/CI/監査/commitは未実施。

- 新Engine6のlifecycle-redは順序の早いFilterDoneで本文badを適用・古いbuffer警告後のpending_shell残存の2実assert失敗。Preparing/WaitingReadonlyの完了guardを加え、警告前後のrequest/window/buffer/versionを確かめて取消時にshellを解除した。62617は6/6でterminal0。Root/driverは共有PreparedFilters poolで準備済みresourcesを保持し、RunFilterでtakeして一度だけ実行、pendingでなくなった要求をretain_pendingで破棄する。78393（root全targets check）もterminal0。
- Driver/Mainの65748 build後、有効EACCES注入2のfilter-preparation-injected-firstは全state/4履歴値/警告回数がNative一致でterminal0。元red2は/tmp/rust-vim-filter-preflight-first-failed2.jsonへ保持。旧rv-ex/tests/readonly_read_filter.rsは既存2ループにPrepareFilterがあれば成功Eventを返す手順だけ追加し、元のassert/入力を保持してold-readonlyがterminal0。最初の編集scriptは同文字列の別indentも数えて3件となりassertで停止（旧file未変更）、改行込み2件へ限定して適用した。
- 新Root resource4 testを追加。初回5614はByteTextと&strのtest側型不一致でcompile101、byte列比較へ直して84532で確認中。入力を書込不可にしてから実行しても再作成せず結果を読むこと、dropで私有dirを削除、重複prepareで子を走らせず一度だけtake、stale poolの破棄を検証する。Nativeのnoro2も97865でterminal0、noroのmark境界を同じ注入で確認中。全gate/広域差分/CI/監査/commitはまだ。

- 84532のRoot resource4 testはterminal0。再作成を検出できるよう、準備済み入力を別bytesへ書き換えてから0400にし、実行結果がdisk上のbytesになることを追加（root UIDでも独立oracleになる）。46033の新Ctrl-C準備中testはpending_shell残存の実assert失敗。準備中だけinterrupt_inputでshellを取消して遅延Readyを無視し、55719は新7Engineでterminal0。
- noroのNative2は0警告/seq0、注入Rootのnoro-redは1!catの]だけNative1/Root3の1差。mark範囲設定をreadonly固有からtemporary Replace全体へ移した。新恒久script differential-filter-preparation.pyとsupport C shimはNative/Root両方の実input write-openへEACCESを注入し、root UIDでも動く。20件（元2先頭、noro/空行/日本語/indent/global追加）の23561は全state/4履歴値/警告0/元file・各1回の実注入と私有dir破棄がterminal0。
- 12568（実Main/Native4）は全4で画面/ACK差を再現し、/tmp/rust-vim-filter-preparation-pty-first-failed4.jsonへ保持。NativeはE212とE482の2行+Press ENTERで、RootはE482だけ。新View testのview-redは実assert失敗。Backendが両メッセージを保持し、Engineの既存history出力へ複数行IOerrorを渡す。globalは既存history集計で一度のACKへ接続し、history出力の後にfooterを復元しない。Root interactive側はこのbundleを先に印字/ACKせずEditorへ渡し、二重ACKを防ぐ。32099のViewとbuild-thirdを追跡中。全gate/既存成功corpus/CI/正式freeze/監査/commitはまだ。

- 23561（恒久20初回）と10356（表示bundle修正後の同20）はterminal0。fixtureはNative/Root両方を同じC shimでwrite-open EACCESにし、private input pathの各1回の実注入を記録するためroot UIDにも依存しない。Nativeのtempname()はstartup fixtureでだけ使い、Editorの本文/状態操作は両者で同じ打鍵にする。
- 32099の新View1はterminal0、27570（Main4）は全画面/カーソル/1回のACK/保存/端末復元がterminal0。新bundleはCoreの既存history出力へ渡し、globalは集計後に出し、Root側が先にACKしない。prefix pathの独立私有名だけ<input>へ正規化して比較し、元rawと全phase/cursorのassertを残す。80968 workspaceは1558Rust/失敗0/ignore0でterminal0。
- CIへ新differential-filter-preparation.py/pty-filter-preparation.pyの2行だけ追加した。現在86144のMain8（元4先頭にglobal4追加）、75462の全8gateを追跡中。成功時の既存102/Main24/診断36・shell IO/codec/pipeとundo/globalの回帰、freeze/監査/commitはまだ。

- 86144（恒久Main8）と75462（全8gate）は元handleでterminal0。新12Rust込み1558件/失敗0/ignore0、fmt/clippy・全targets/features有効無効/releaseが成功。source709/binary269を/tmp/rust-vim-filter-preparation-frozen.jsonへ固定した。正式warning/io/editingの3群を開始し、完走までsource/binaryを変更しない。warningは新20/8と旧102/24/診断36/基本13、ioは既存shell IO/PTY・binary shell192・read ++edit1280/388/失敗32/PTY24、editingはglobal969/undo809/Normal1288/mapping591/input47/silent PTYの元corpusを保持する。最終監査/設計とチェックリスト更新/commitはまだ。

- 正式3群の元handleはwarning63190/io97331/editing93195。source709/binary269を固定し、完走まで変更しない。監査/tmp/rust-vim-filter-preparation-audit.pyを準備。旧Rust testfileはreadonly2箇所の準備完了protocol追加だけを許し全assert/入力を保持、旧Python全byte/元CI行順序/Cargo/lock/人待ち/既知差異は不変。Root cfg(test)部は準備pool引数7箇所だけを旧HEADから再生成/rustfmtして全byte一致することを確認した。元有効red2/noro mark red2/Main red4の資料と入力を検査する。

- 凍結中の次の観測67459（filter-tempdir-probe）はterminal1。/tmpの別shimでNative mkdtempとRootの実mkdir/mkdiratをEACCESにし、呼出しtrace付き4ケースを保持した（/tmp/rust-vim-filter-tempdir-probe.json）。%!catのro/noroとread !printf Xのroは全状態一致、noro readだけNative seq0/Root seq1のhistory差。NativeはE483: Can't get temp file name。次componentではreadonlyなしreadもtempdir準備後にundo予約へ進めることとE483表示を検証する。現在のE212/E482成功scopeには含めず、source/binaryは固定のまま。

- 追加観測96958の:silent 4差は、rv-exの:silent modifier自体が未実装であることを確認し、現在の準備regressionとは区別する（/tmp/rust-vim-filter-silent-probe.json保持）。対応済み<silent> mappingへ切り替えた23710も4差でterminal1。Nativeはread !true/0read !true/read !printf X/%!trueの全4でW10=1、Rootは0、空read2は履歴Native1/Root0も異なる。/tmp/rust-vim-filter-silent-mapping-first-failed4.jsonへ保持。readonly_warning_requestがmappingのinput_silentで警告を抑制しており（旧HEADにも同条件）、新prepared readの警告なし分岐は0行予約も作らない。この対応済み経路は現在のcomponentをcommitする前に修正し、新規Mapped caseを元corpusへ追加する。正式io97331/editing93195の完走まではsource/binaryを変えない。


- 正式3群warning63190/io97331/editing93195は全て元handleでterminal0、22480（pre-mapping監査）もPASSED_FILTER_PREPARATION_COMPONENT_GATES/errors=[]/pending=[]。source709/binary269と監査を/tmp/rust-vim-filter-preparation-pre-mapping-{frozen,audit}.jsonへ別保存した。この成功phaseへ後のsilent修正を混ぜない。
- Nativeの追加4入力（read !true/0read !true/read !printf X/%!true）とNormal x/Insert i<Esc>/置換の3入力は全てW10=1、旧Rootは0。両資料をfirst-failed4/3として保持。新Ex2testのfilter-silent-unit-redはterminal101で同じ抑制を再現。readonly_warning_requestのinput_silent guardだけを除き、新2testが成功した。旧Engine/Exのsilent testは警告なし前提がNativeと逆だったため、入力/本文/重複警告/完了assertを維持して警告完了と置換報告のEnter応答を追加する。最初のgreenは既存置換testのACK未応答で101、同ACKを明示したfilter-silent-units-thirdはterminal0。filter-silent-engine-greenもterminal0。
- 準備中にroをfalseへ変えると成功後の空Readでundo予約がないことを新Engine1のno-warning-red（terminal101）で再現。警告不要の成功分岐にも同じ予約を作り、no-warning-greenは8Engineでterminal0。元warning-readyが予約する経路は維持する。
- 元7入力を同じ順序で先頭に残した恒久differential-readonly-silent-mapping.pyは14件（通常/SIGINT）でterminal0を出力済み。全状態/4履歴値/W10=1/元fileを比較し、旧Pythonは変更せず新2script/CI行を追加する。Main側は通常/INT/QUITの21対を検証中。全8gate29398完走後に再freezeし、正式3群を最新binaryで再実行する。

- 最新全8gate29398（all-gates-mapping）は元handle terminal0、1561Rust/失敗0/ignore0。恒久14の71098と21Mainの79576も元handle terminal0。source712/binary270を再freezeし、最新正式warning35261/io67284/editing33304を開始した。元102/24/36・shell/codec/pipe・global969/undo809/Normal1288/mapping591/input47/silent PTYを全て保持して再実行中。今回の全gateは旧phaseの1558ではなく新15Rust込み1561。
- 61928の中間監査は旧209Rust testfileについて指定した3fileのprotocol訂正だけ、旧252Python全byte、Root旧testのpool7引数だけ、元CI行/順序・依存・人待ち・意図的差異の保持を確認した。正式群が実行中なのでPARTIAL/pending3、21Mainの途中artifact件数不足も記録された。完了監査としては扱わず、全群完了後に同じ監査を再実行する。

- 次component用の実tempdir作成EACCES観測を追加。Main4の82950はterminal1、Nativeは本文画面のE483 footer/本文cursor、RootはOS/pathエラーまたは外部画面+ACKを出すためpost/ACK後の全4画面が異なる。Nativeはtempdir候補3回、Rootは1回の実失敗をtraceし、保存/端末復元は双方成功。/tmp/rust-vim-filter-tempdir-pty-first-failed4.jsonへ保持し、現在のE212/E482成功scopeへ混ぜない。
- 39080（tempdir追加10）はterminal1。write !cat・read !true・0read !true・1!cat・global readをro/noroで観測し、noro Read系は失敗前undoのhistory差、1!catのro/noroはmark差を再現。Writeと全範囲Replaceはstate一致。元4と追加10をfirst-failed4/10として別保存した。Native ex_cmds.cのtempname失敗はno_wait_return増加/入力作成/u_save/端末移行より前で、E483後はfilterendへ進む。次はtemporary Read/Replace（必要ならWriteも）の警告不要経路へ準備phaseを一般化し、成功時だけRead予約、入力作成前にも失敗するE483のmark保持、E483をEditorへ返して端末を外さず描画する。現固定3群完走・現在component commitの後に着手する。

- 追加10の1!catではNative ]=3/Root ]=1。今回入力作成失敗用に前倒ししたmark設定が、入力を試みるより前のtempdir失敗にも作用する新しいregressionであると判明した。範囲外の残件という理由だけでcommitしない。現在3群を完走してphaseを保存した後、E483の段階とmark保持を修正して再検証する。E483時のNative no_wait_return/端末移行前という根拠に従い、準備結果へ段階情報を所有する案と、全temporary経路のPrepare一般化を比較する。

- 最新固定3群warning35261/io67284/editing33304は全て元handle terminal0。55905（pre-tempname監査）もPASSED_FILTER_PREPARATION_PRE_TEMPNAME_PHASE_GATES/errors=[]/pending=[]、1561Rust・source712/binary270・旧209Rust/旧252Python/元CI/Root旧assert/依存/人待ち/意図的差異の保持を検査した。/tmp/rust-vim-filter-preparation-pre-tempname-{frozen.json,audit.json,audit.py}と旧test全byte snapshotへ保存。追加E483修正前のphaseであり、現在component全体の完了・commitはまだ。
- 73824（E483 Main拡張6）はterminal1で、元4を先頭に1write !catのro/noroも画面/ACK後の差を再現した。/tmp/rust-vim-filter-tempdir-pty-first-failed6.jsonへ保存。入力作成前の失敗を表す新Engine2testを追加し、先に実失敗を観測する。修正案6sourceは/tmp/rust-vim-tempname-stageへ用意したが、まだworkspaceへ適用していない。

- E483追加の新Engine2はfilter-tempname-unit-redで実assert失敗（ro Replaceのmarkが元[1:1,2:2]から[0:0,0:0]へ変化、noro Readは即RunFilter）。段階情報と全temporary準備へ移し、42346の新10Engineはterminal0。私有dir確保を符号化より前にし、E483はNative messageと本文cursorを保持する。旧Root resource testのcancelled Eventも新error型へ.into()だけ追加。
- 90508は新error型へのresource test変換漏れでcompile101、76768（no-fail-fast）で旧RunFilter protocolだけの失敗を列挙した。旧12testfileは元assertを保ち、新shared helperがPrepare要求/内部token一致とpendingをassertして成功Eventを返す。/tmp/rust-vim-tempname-old-protocol.pyが旧snapshotから20siteを再生成する。最初はshell_io.rsの別indentを含む2一致で安全停止し11fileまで適用、snapshotを別expected dirへコピーして改行込みの1siteへ限定し、12fileを正しく再生成した。途中39147は修正前shell_ioだけ9失敗、86089の全8gateは1563Rust/失敗0/ignore0でterminal0。
- E483状態の99996（元4）/41213（追加10）と61196（元6Main）は全て元handle terminal0。恒久C shimとdifferential-filter-tempname.pyを追加し、64435の14件もterminal0。Native実mkdtempとRoot実mkdirをEACCESにし、各trace/元file/0警告/seq0を検証する。
- 77051の新恒久Main8は元6が一致、global2は新testのfooter期待が不足して観測失敗。63679で両者を独立撮影し、Nativeは外側command/E483/Press ENTER、RootはE483単独footerの差と確認した（/tmp/rust-vim-filter-tempname-global-frames.json）。最初のEx1 red/greenはContinueInputを処理していないfixture不足で両101、実装原因のredとしては使わない。継続を明示した66490（valid-red）はhistory_outputなしの実assertで101。入力前の単独準備失敗も既存global history集計へ渡し、一度のACKへ終える修正を加えた。27328（valid-green）/98098（全8gate second）を追跡中。CIへtempname2行を追加し、元全行/順序は保持する。

- 27328（有効global Ex1 green）と98098（最新全8gate second）は元handle terminal0、1564Rust/失敗0/ignore0。4821（恒久E483 Main8のsecond）も元handle terminal0。元6の入力を維持し、global2はNative観測に従ってcommand/E483/ACKの3行とACK後の全frame/cursor、保存/termiosを比較する。新18RustはEngine10/Ex3/View1/Root4。
- source718/binary273を/tmp/rust-vim-filter-preparation-frozen.jsonへ固定し、最終warning81667/io94658/editing91331を開始した。warningは新E483 14/8＋silent14/21＋E212/E482 20/8＋旧102/24/診断36/基本13、io/editingは前phaseと同じ元corpusを全て再実行する。完走まではsource/binaryを変更しない。監査/tmp/rust-vim-filter-preparation-audit.pyへ旧12test/20siteを元snapshot/再生成操作から検査する手順と、新14/Main8/全18Rustの検査を追加した。最終監査/commitは未実施。

- 74765の独立保存監査は元handle terminal0、errors=[]/pending=[]。現source718/binary273のhashと、旧209Rust testfile（既定の準備/警告完了protocol追加だけ）、旧252Python全byte、元CI全行/順序、Root旧testのpool7引数だけ、Cargo/lock/人待ち/意図的差異を照合した。結果/tmp/rust-vim-filter-preparation-preservation-audit.json。これは最終3群の完走結果とは別であり、全検証完了とはしない。最終warning81667/io94658/editing91331は継続中、まだ元handle terminalを回収していない。

- 再開後、最終warning81667/io94658/editing91331を元handleで再pollし、3群ともliveであることを確認した。前ターンは実装/新試験/監査によるprogress。freeze commandの元stdoutとmanifest実数はsource718/binary273で、進捗文書のbinary272は転記誤りだったため273へ訂正した。manifest/実行結果は変更していない。

- 次component用に実input writeへENOSPCを注入した。24073（filter-write-probe）は元handle terminal0、3command×ro/noro×即失敗/部分writeの12件で全状態/4履歴値/0警告/元fileが一致し、Native/Rootともchild markerを作らない。即失敗は各1回、部分writeは各2回の実write traceを保持（/tmp/rust-vim-filter-write-first-matched12.json）。19154（Main8）はterminal1で全8画面/ACK差を再現、/tmp/rust-vim-filter-write-pty-first-failed8.jsonへ保存。NativeはE514・元file損傷注意2行・E482・ACK、RootはOS error単独footer。現在componentの新regressionではなく、入力write診断の残件として扱う。source/binaryは固定のまま。
- fsync失敗も/tmpだけで観測した。26101はRootのWrite成功時にcat出力がJSONへ先行してfixtureがparse失敗。先行stdoutを残して最終JSON行を採るよう直した70021（fixture-fixed-red）は4件terminal1。Nativeは実input fsync各1回でE482へ終え、W10/undo/子起動なし。Rootはinput fsync呼出しtrace0で子を起動し、Replaceではhistory/mark/modified/ro警告にも差が出る。/tmp/rust-vim-filter-fsync-first-failed4.jsonへ保存。Root input書込には旧HEADにもsyncがなく、現在準備componentで新たに加えた差ではない。次は入力write/fsync（必要ならclose）完了とE514/E667の診断/ACKをNativeに揃える。現在の固定3群完走・最終監査・commitの後に着手する。
- 最終warning81667は元handle terminal0。新E48314/8・silent14/21・input作成20/8と旧102/24/診断36/基本13が完走。io94658/editing91331は同じ元handleでliveを再確認した。

- close失敗も実FDで観測。68966は書込/読込の両FDへ注入したため子catのstdin closeまで影響し、fixtureを広すぎるものとして別保存（/tmp/rust-vim-filter-close-first-broad4.json）。書込可能FDだけへ制限した96336（close-writefd-red）は4件terminal1、Native/Rootの実input close各1回をtraceした。NativeはE512/E482で止まり、Rootはclose戻り値を無視して子を起動する。Replaceではhistory/mark/modified/ro警告、Writeではchild_startedに差（/tmp/rust-vim-filter-close-writefd-first-failed4.json）。次componentはwrite_all→fsync→closeの完了とE514/E667の4行bundle/ACKを対象とする。Nativeはwrite失敗後もsync/closeし、write失敗よりsyncのE667、さらにclose失敗のE512を優先することをbufwrite.cの分岐で確認した。現在source/binaryは固定のまま、最終3群とcommitの後に着手する。

- 最終io94658/editing91331も元handleでterminal0を回収し、warning81667を含む最新3群がsource718/binary273固定のまま全て完走した。8660（最終監査）はPASSED_FILTER_PREPARATION_COMPONENT_GATES/errors=[]/pending=[]、1564Rust/全8gate、旧209Rustと旧252Python、元CI行/順序、Root旧testのpool7引数だけ、依存/Cargo/lock/人待ち/意図的差異を検査した。readonly2site・silent Normal/置換2site・追加準備helper20siteの変更は元入力/本文/重複/設定/履歴等のassertを保持して元byteから再生成/rustfmtして照合した。
- /tmp/rust-vim-filter-preparation-architecture.jsonはPASSED。cargo metadata --offlineのproduction graphは非循環、tokioはRootだけ、EngineからEx/Scriptへの依存なし。Core/Engine/Ex sourceにstdのfs/thread/io/Command・tokio・逆参照を追加していないこともrgで確認した。新testにdbg/TODO/FIXME/printの遺残なし、git diff --cached --check成功。現在項目はローカルcommitへ進むが、次のwrite/fsync/closeとM3-M5/clean clone releaseは未完了のまま。


### input write/fsync/close完了と診断（d91edf6後、実装中）

- 前componentはd91edf627bfd41e310fe877716c9dceedcf2de69へcommit。50703のpostcommit監査もPASSED_FILTER_PREPARATION_COMPONENT_GATES/errors=[]/pending=[]、cleanを確認した。全goal active/PARTIAL、前ターンはprogress。
- 新恒久C shimはinputの書込可能FDだけを追跡し、write/部分write・fsync・closeと複合失敗を区別する。正常な後始末もtraceして順序と実注入を確認し、close注入では実FDを閉じてからEIOを返す。新differential-filter-input-failures.pyは元ENOSPC12入力を先頭に持つ48条件で、全状態/4履歴値/元file/child marker/資源cleanup/実I/O順序を比較する。Root実装はまだ未変更。
- 42578（最初の恒久red）はcloseのNative期待をE514と仮定していたfixture不足で途中101。Nativeの実画面はE512: Close failed、bufwrite.c:2229-2233もerrmsgを無条件に上書きしていた。closeはE512を最優先、次がsyncのE667、次がwriteのE514と訂正した。途中18観測を/tmp/rust-vim-filter-input-initial-native-expectation.jsonへ保存し、これは48完走のredとは数えない。既存close観測の診断記録もE512へ訂正した。

- 68334（有効恒久red）は48条件でterminal1、全件のI/O順序差と、sync/close失敗後の子起動等を再現。/tmp/rust-vim-filter-input-first-failed48.jsonへ保存した。Rootをwrite_all→sync_all→明示closeへ変更し、後段の診断を優先する。write失敗後もsync/closeを行い、FDはinto_raw_fdで所有権を移して一度だけcloseする。52330の同48はterminal0、43415の恒久Main32と71444の元Main8も元handle terminal0。
- 13930のNoEOL probeは4件全てsaved_file差でterminal1（Nativeはmarker+LF、Rootはmarkerだけ）。/tmp/rust-vim-filter-input-noeol-first-failed4.jsonへ保存。新Ex1の最初のred/greenはLoaded.meta=Noneでfixtureのread印がなく、肝心のassert前に失敗したので実装根拠へ混ぜない。実際のファイルを表すmeta=Someへ直した93129（valid-red）は範囲保存endofline=false/期待trueの実assertで101。input_attempted=trueの準備失敗時にno_eol_linesを消費し、57125（valid-green）はterminal0。最初のcorpus拡張scriptは出現数を2と仮定して安全停止し未書込、正しい1箇所へ限定して適用した。
- 49859の恒久64（元48先頭＋NoEOL4＋global12）と48475のMain44（元32先頭＋global12）は元handle terminal0。48412の元NoEOL4も全保存byte一致でterminal0。64788のcreate/tempdir対照4はNative/Rootとも、input create失敗なら印を消費してLF付き、tempdir失敗なら印を保持してLFなしと一致した。Sourcebuffer本文/履歴/mark等も比較した。Source/binaryの新freeze/正式回帰/最終監査/commitはまだ。新RootとCoreの他に旧Rust/Pythonを変えず、CIへ新2scriptのみ追加する。

- 62901の全8gateは元handle terminal0、1565Rust/失敗0/ignore0。source722/binary274を/tmp/rust-vim-filter-input-frozen.jsonへ固定した。90364（final-errors）はliveで開始済み。続く2群をfreeze/runner作成完了より先に呼び出してしまい、最初のfinal-io/final-readonlyはrunner未作成でterminal2（試験未実行）となった。元logを保持し、runnerが存在することと元90364の継続を確認してからfinal-io-ready/final-readonly-readyを開始する。これは試験の再試行やcorpusの変更ではない。
- errors群は新64/44と旧E21220/8・E48314/8。io群は旧shell IO/PTY・redirection・binary192・文字コード960/境界864/marker/64状態/64Main。readonly群は旧102/24とsilent14/21を保持する。新コードはprivate inputの書出し完了と準備失敗後のno-EOL印だけなので、入力を持たないread ++editの1280/388やNormal/undo/mapping全corpusはこのphaseで再実行したとは扱わない（前d91edf6 phaseで成功、source不変の経路）。完走までsource/binaryを変更しない。

- 最終3群の正式handleはerrors90364/io-ready60286/readonly-ready46571。監査/tmp/rust-vim-filter-input-audit.pyを用意し、base d91edf6の旧Rust/Pythonの全byte、inline resource assert、Root app/shell所有者、Cargo/lock/人待ち/既知差異と元CI行/順序を保持し、新64/44・元48red/Main8red/NoEOL4redの入力を検査する。新64にはNoEOL4/global12を足したが元48を先頭に維持。全体通過条件/最新clone releaseはまだ未完了。

- 最終errors90364/readonly-ready46571/io-ready60286を全て元handleでterminal0まで回収した。97812の最終監査はPASSED_FILTER_INPUT_COMPLETION_COMPONENT_GATES/errors=[]/pending=[]。source722/binary274固定、1565Rust、旧215testfile/旧258Python全byte、inline resource assert、Root app/shell所有者、元CI全行/順序、Cargo/lock/人待ち/意図的差異の保持を検査した。最初のrunner未作成によるterminal2は試験未実行として別記録のまま保持し、成功したready群と混同しない。
- 旧48入力を先頭に維持した64全状態、旧Main8の同じcommand/readonly/write方式を含む44実端末対、NoEOL元4の入力/保存差を監査した。新Mainでは独立したprivate input pathだけを正規化し、全phase/cursor/保存/termiosとactual IOを比較した。git diff --check成功、新ファイルにTODO/FIXME/dbg遺残なし。現在項目をlocal commitへ進めるが、実際の長いI/O中の取消・M3-M5/clean clone releaseは未完了のまま。

- 前componentは0ee9ec7a10e454426f20342516ca8c97291bbbc5へcommitし、31491のpostcommit監査もPASSED_FILTER_INPUT_COMPLETION_COMPONENT_GATES/errors=[]/pending=[]、cleanを確認した。/tmp/rust-vim-filter-input-final-0ee9ec7{.json,-frozen.json,-audit.py}へ証跡を保存。次の実I/O取消の観測だけを/tmpで始め、production source/binaryは変更していない。

### input準備中の実Ctrl-C（0ee9ec7後、調査中）

- /tmp/rust-vim-filter-input-slow.c/.soが実input書込FDのwrite直前で1.2秒待ち、entered trace後にptyへ物理Ctrl-Cを送る。Nativeは起動時のprivate tempdirとgetpidを指定し、子側の出力writeを遅延しない。Rootはprivate input suffixを対象にする。3行と20,000行、ro/noro、各Native/Rootの4対を比較する。
- 76062はRootのセルごとのANSIを含むrawへabcdef連続byteを探して起動待ちがtimeoutしたfixture不足で、実装不具合のredには数えない。CSI除去した起動条件へ修正した98487は4対を完走してterminal1。最初の警告回数も生rawで数えRootを過少計数していたため、保持した全rawからCSIを除去して再集計し、常設status行をACKで使わないphaseだけ除いて差分を再計算した。元資料は/tmp/rust-vim-filter-input-interrupt-first-observed4.json、訂正資料は/tmp/rust-vim-filter-input-interrupt-fixture-corrected4.json。
- 小bufferはNative/Rootともchild起動、readonlyは双方W10=1。Nativeは3 lines filtered（roではW10/報告/ACK）を保持するがRootのpostで報告が消える差がある。大bufferはNativeが入力途中で止まりchildなし/W10なし、filename付きInterrupted・損傷注意2行・空行・Interrupt: Press ENTERを表示する。Rootはchildを起動し、readonlyではW10=1となる。保存/元fileは全4対とも一致、exit0/termios復元も成功、I/O中は双方ISIG=false。
- 一律に準備を取り消すと小bufferのNativeの子起動を壊すため採らない。次はNativeのbreakcheckと、入力完了後のW10/後続へCtrl-Cを渡す時点を区別してから、Rootの準備をworkerへ移す。Hostの資源所有/取消/終了時cleanupと、Engineへ渡す中立な割込結果を設計・先行testする。既存の準備中Ctrl-C単体の「即pending解除」は実I/Oとの接続をまだ証明しておらず、Native観測に基づく完了protocolの見直しが必要になる可能性がある。全goalはactiveのまま。

- coding-planの設計判断をdecisionsへ記録し、coding-implementの順で短い入力の後へ残る割込から接続した。新Root1の65473は先読みqueueが空にならない有効red、35692は旧2を含む3tests成功。50640のbuildも元handle terminal0。4対のprefetch probeはreadonly小入力だけNativeへ一致、noro小入力と大入力2対は未一致（両wrapper json/logを保持）。
- 新Root追加1はmodifyOtherKeysのCtrl-C4形式を検査し、61499でinterrupt=falseの実assert失敗。恒久PTYの最初74225/診断4144は2対目Rootのsaved本文がABCDEFになり不変assert失敗。これは有効な差で、診断resultを/tmp/rust-vim-filter-pending-modified-saved-red.jsonへ保存した。Native ui.cの4形式を先読みで認識し、ex_cmds.cの子終了後ui_breakcheck/got_int解除に合わせ、FilterDoneの前にも先読み割込を消費する。通常byteは既存typeaheadへ保持する。
- 最初のgreenはboolを返すsubmit closure内へ?を置いたコンパイルエラーで101、送信channelへI/O errorを返す既存方式へ訂正した。73169（旧2+新2Root）/65657（build）は元handle terminal0。新恒久PTYは物理Ctrl-C/4形式×ro/noroの元10を保持し、無入力対照2を末尾に追加した12対で開始（98378）。実input writeのentered/pathを同期点とし、子起動/警告/保存/元file/全phase/cursor/termios/私有dir cleanupを検査する。大入力の2差は修正済みとは数えず、worker/checkpoint実装の残件のまま。
- 98378の12対はterminal1、readonly6対は一致、noro6対はpost/ACKの件数報告だけが不一致だった。無入力対照も同じ差で、先の「Cが報告を消す」だけという仮説を訂正した。Rootは通常成功時の3 lines filtered自体を生成していない。12観測を/tmp/rust-vim-filter-input-pending-first-complete12-red.jsonへ保存した。最初の新Engine redはline()のOption<String>型、次はline()が末尾LFを含むfixtureの誤りで、目的のreport assertまで達せず、red証拠へ数えない。本文全体を独立した期待値で比較するfixtureへ直し、13414の有効redでNone対3 lines filteredを確認した。元のline assertを削って本文を検査しなくするのではなく、元範囲以外も含む全文assertへ置き換えた。
- 元範囲が2行を超える通常成功時にEngineが件数報告を生成するよう接続。readonly背景/診断/失敗優先を維持する。新Engine1（8条件）はfixture-corrected-greenでterminal0、46445のbuildもterminal0。途中38061のbuildはsource再現実験と重なったので正式資料へ数えない。最初の8gate6211は報告追加前の1567Rust成功で、最新実装の結果とはしない。最新全8gate4905と12Main93967が進行中。worker/大入力割込はまだ未実装。
- 93967は12対terminal1、readonly6は一致し、noro6は本文ではなくpost/ACK cursorだけ不一致。/tmp/rust-vim-filter-input-pending-report-cursor-red12.jsonへ保存。Engine testへ本文cursor保持のassertを加え、有効red→greenを確認した。元filter_preparation_messageは本文cursor保持の比較にしか使われていないので、用途をfilter全体へ広げる最小の名前filter_text_cursor_messageへ変更し、既存準備診断も同じ比較を保つ。
- 73696の全8gateは元handle terminal0、1568Rust/失敗0/ignore0。source725/binary276を/tmp/rust-vim-input-pending-frozen.jsonへ固定し、正式3群warnings56976/shell80789/state43984を開始。新18Main73425は元12を先頭に保ち、1/2/4行×ro/noroの6対を追加した。元12と追加ro3は一致、追加noro1/2ではNativeがコマンド文字列をfooterへ残すがRootは空行という別の差が発見され、73425はterminal1。入力/期待を削らず次の修正へ進める。現在の固定phaseでは通常報告cursorまでを検査し、少数行echoの修正後は改めて関係群/全gateを実行する。sourceを変更する前に3群を完走させる。
- source725/binary276固定の回帰中、次のworker/checkpoint向けNative境界4だけを/tmpで確認した。41959はterminal0、実write直前のCtrl-Cで、単一行のデータ長8191と16383（LFが8192の倍数）だけ中断し、8192と140000はchildを起動した。元file/保存/termios/exitも保持。/tmp/rust-vim-input-checkpoint-native-boundaries.jsonを残し、大きさだけでcancelする案を否定する独立資料とする。これはRootの長いI/O取消を実装済みとする結果ではない。
- 固定phaseのwarnings56976/shell80789/state43984は全て元handle terminal0。global969全状態/元fileも一致。36772の全hash再確認はsource725/binary276/changed=[]。ここまでsourceを変えず回収し、before-echo-frozen/verifiedへ保存した。
- 次phaseは小範囲のコマンドechoだけ。新Engine追加1はtempfile/pipe×1〜4行で打鍵→準備→完了→次キーを検査し、echo-unit-redがNone対:%!catの有効assertで101。表示済みcompleted_command_line_echoのセルと空白/幅を使ってfooterへ保存し、echo-unit-greenが2tests/16条件でterminal0。通常APIには表示済みechoがなければ報告を作らない。PTY新waitもexit判定の間に終了していた場合にpredicateを再確認する既存方式へ揃え、成功終了との競合を除いた。前phaseで実失敗したassert/入力/比較範囲は変えていない。最新全gateはall-gates-completeで開始した。
- 88154の最新全8gateは元handle terminal0、1569Rust/失敗0/ignore0。50713でsource725/binary276を/tmp/rust-vim-input-pending-final-frozen.jsonへ更新してから、最終18Main（pty-echo-green）と、typed filter関係のfilter/native群を開始する。前phase3群の成功は前固定binaryの結果として保持し、echo修正後に全て再実行したとは言わない。最終phaseは18全frame/cursor/保存と、旧readonly24/silent21・shellIO/pipe/入力・通常filter/readonly102/silent14/pipe状態を再検査する。old sourceとの差はEngine shell/report test/new PTYのwaitだけに限定して監査する。

- 最終18Main30046とfilter40544は元handle terminal0。元12入力を先頭に保持し、1/2/4行×ro/noroの6対も全画面/cursor/保存/元file/exit/端末復元/子起動/私有dir cleanupが一致した。旧readonly24/silent21・shellIO/pipe/生入力も最新echo修正後に通過した。coding-reviewのshape/境界/失敗・資源/security/cost/新旧testの各passを差分と新3fileまで実施し、現在scopeで確定した欠陥はなし。長I/O取消・可変report・長い診断/resizeの残件は検証済みscopeへ混ぜない。native56448の完走と最終hash/保持監査を待つ。

- 最終native56448も元handle terminal0、35218の最終監査はPASSED_PENDING_FILTER_INTERRUPT_COMPONENT_GATES/errors=[]/pending=[]。最新source725/binary276/1569Rust、旧216Rust testfile/旧260Python全byte、Root既存inline test全体、新4testの有効red/green、元CI全行/順序とCargo/lock/人待ち/意図的差異を保持。最初の12入力は恒久18の先頭へ維持し、無入力/1/2/4行対照も全frame/cursor/保存/子起動/termiosで一致した。前freezeからのecho追加phaseの差はEngine shell.rs・新report test・新PTYのwaitだけであることも監査した。git diff --checkと新sourceの遺残確認は成功。現在項目をlocal commitへ進め、次は8192byteのNative入力checkpointと準備worker・neutralなinterrupted完了/資源回収を実装する。大入力2対の不一致とM3-M5/clean clone releaseは未完了のまま。

### Nativeのfilter入力chunk/checkpoint（d76966e後）

- 前ターンはd76966e08686e2293be676e8f07f431f58750bbeへcommit。76936のpostcommit監査もPASSED_PENDING_FILTER_INTERRUPT_COMPONENT_GATES/errors=[]/pending=[]、cleanを確認した。/tmp/rust-vim-input-pending-final-d76966e{.json,-frozen.json,-audit.py}へ保存。前ターン分類はprogress、全goal active/PARTIAL。
- 次の段階は変換前8192byte・行末flush・BOM別writeと、変換後chunk境界をRootで所有する。長I/Oのworker/中立なinterrupt完了はこの後へ接続する。既存変換byteと通常file/pipeの経路を保持し、Native72条件の実FD write長とinput/保存bytesを比較する恒久fixtureを先行した。実C shimはNativeのtempdir+PIDとRoot private inputの書込FDだけをtraceする。
- 最初の72 fixtureはRoot Exへ未対応のsetlocal fenc/ff/bombを渡しており、書出し境界以外の差も含んだ。/tmp/rust-vim-input-chunks-first-mixed72.jsonへ保存し、72全条件の正しい入力byte比較のredとはしない。設定を直接同じFileOptionsへ渡してPreparedFiltersを実行する専用filter-input-driverを追加した。最初のbuildはIoErrorがstd::error::Errorでない型の変換不足で101、io::Error::otherへ正しく変換してbuild-readyは0。
- 直接driverの最初72観測はwrite境界70差のほか、保存50差とUTF32 BOM3差を含んだ。productionを変更せず診断し、filter出力のno_eolはbufferのendoflineを変えない（driverが結果から置き換えていた）、Native側fencs=utf-8のみがRoot既定のutf-8/cp932/euc-jp/latin1と違う、直接Namedのutf-32beはExのcanonicalなucs-4と違うことを確認。/tmp/rust-vim-input-chunks-driver-observed72.jsonを保持。保存は元FileOptions.endoflineを使い、Nativeの実&fencをdriverへ渡し、復号候補も同じにした。元72の本文/形式/BOM入力は維持し、input/saved/write境界/source/資源cleanupのassertを減らしていない。70526で訂正fixtureを実行中。production未変更。

- 訂正後72はterminal1でinput bytes全一致、write境界70差、保存2差となった。/tmp/rust-vim-input-chunks-native-settings-first72.jsonを保存。残る2保存は14万byteのUTF8 DOS単一行で、Native fileio.cは最初64KiBにLFがなければUnixを選び後続CRLFで変えない。Rootは全体を見てDosを選びCRを消していた。独立Native64の97370はformat/body52差、同じ6条件の新Rust1も有効red→greenを確認。元64入力を保持した88（初期LF/BOM内側の6対照を追加）が86379でterminal0となった。UTF8/Internalだけで初回raw byte領域のLFを確認し、BOMもread領域に数える。既存の後続の裸LFによるUnix判定は保つ。その他charsetの初回変換buffer判定まで修正済みとはしない。
- 新ShellInputは変換後byteと各input chunkのwrite終端/checkを保持し、write完了後にだけcallbackを呼ぶ。新Root3はNative単一行4境界/Dos CR側/Mac/BOM×UTF8/Latin1/UTF16と、Native実測8codecの6write長、write失敗時callbackなしを確認した。62631は3test成功。Root prepareはno-op callbackで実write境界を先に合わせ、MainのI/O取消/workerは次の接続である。通常fileのencoder既存byte/passは保ち、通常raw-byte API/pipeを置換しない。非変換時は元Vecの所有権を移して不要な全文copyを増やさない。
- 67283の72Nativeは全input bytes/write境界/saved/source/資源cleanupが一致してterminal0。後続はこの72を先頭に保持してsnapshot直実行の72を追加した144とし21907で開始、CIへ新driver build1行/new差分2行を足した。最新8gate84045も進行中。source/binaryの正式freeze/旧codec・障害・PTY回帰/最終監査/commitはこれから。
- 21907の144（元72 prepared先頭＋snapshot直実行72）と84045の全8gateは元handle terminal0、1573Rust/失敗0/ignore0。79218でsource731/binary281を/tmp/rust-vim-input-chunks-frozen.jsonへ固定し、最終encoding/decoding/errors-uiの3runnerが存在することを確認して開始した。codecの既存変換・Latin1境界・alias・named/Japaneseの保存/状態と、UTF8最初read88/基本・forced/overlong・file format/binary、旧E212/E483/input write-fsync-close・短入力18/readonly24・stdio/pipe/codec/formatのMainを検証する。正式群が完走するまでproduction source/binaryを変更しない。
- 正式handleはencoding4877/decoding83030/errors-ui73079。いずれも同じ元handleでliveを確認した。新144/88を含むsource731/binary281を保持中。Base d76966eの旧217Rust testfile/旧261Python、Root既存inline resource test、Root appと全rv-* source、元CI行順序/依存/Cargo lock/人待ち/既知差異を照合する最終監査/tmp/rust-vim-input-chunks-audit.pyを準備した。新144の元72保持と同じsnapshot72、入力byteが既に一致していた元70 write境界差/2保存差、新88の元64全mode保持と52形式/本文差を検査する。全goalの完了監査ではなく、現在componentの検証である。
- 47185の実Ctrl-C再観測は予測どおりterminal1。現在のchunk writerでも小入力ro/noroの2対は一致、大入力ro/noroの2対はchild起動/画面等で未一致。/tmp/rust-vim-input-chunks-interrupt-residual4.jsonへ保存し、未実装のMain raw受付/worker/neutral interrupt結果の先行redとして保持する。これは現在のwrite境界/byte/UTF8 read修正のregressionではなく、no-op controlの残る接続である。次の実装はこの残る2対を必ず閉じる。

- 凍結回帰の待機中、一時worktree /tmp/rust-vim-filter-worker-drkm4bap（記録/tmp/rust-vim-filter-worker-current.json、基点d76966e＋現在chunk patch）で次のworker接続を進めた。Cargo targetも同worktreeのtargetで、現在treeのsource731/binary281を共有しない。中立Event::FilterPreparationInterruptedをordinary errorへ仮接続した新Core2が、promptとbinary rangeのno-EOL保持の実assertで失敗（filter-worker-core-contract-red）。新API不在の最初のcompile failureはruntime redには数えない。interrupt flagをCore完了へ渡し、no-EOL保持とhistory/globalのInterrupt promptを付けたCore3（通常/marker/global）はgreen。Root controlled input completionはfsync/close後にneutral flagとE482なしのbundleを返し、子起動前のdir cleanupを新Root1で確認した。まだMain worker/raw gatingへ未接続で、現treeへは移していない。現componentのcommitへこれら未完の変更を混ぜない。

- 最終encoding4877/errors-ui73079、最後のdecoding83030を全て元handle terminal0まで回収。Named Japanese197376/Named723712・Japanese options8640/Named options28032・alias read2020/shell3636・binary shell192/read1152、既存codec960/Latin1境界864・input失敗64/44・E21220/8/E48314/8・新短入力18・readonly102/24等が固定source/binaryで通過した。47426の監査はPASSED_FILTER_INPUT_CHUNK_COMPONENT_GATES/errors=[]/pending=[]。新144/88は元72/64と全入力modeを保持し、元70実write差/2保存差/52形式・本文差の解消を確認した。旧217Rust testfile/旧261Pythonとinline test・Root app/全rv-*・元CI全行/順序・依存/人待ち/意図的差異を保持。現在componentはlocal commitへ進める。full goal/latest clean clone releaseや新性能/fuzzの完了とはしない。
- 一時worktreeの続きはCore3＋Root controlled resource1がgreen、send可能なOwned PreparedFilterを返すfactoryへ分離し旧pool/資源5testsもgreen（filter-worker-owned-factory）。まだ実スレッド/FD raw gating/Main表示との接続とfull gatesがなく、現treeに取り込んでいない。次はこのworktreeからHost worker/courier・Mainのfd排他・終了時cancel/joinを実装し、現在残る実Ctrl-C大入力2差を閉じる。CPU conversion checking-pass途中受付は別に検証する。

### filter入力準備workerの接続（26bbb9c後、作業中）

- 前componentは26bbb9cea1613b5de88f75c4eb1a5390f4fc491bへcommit、87571のpostcommit監査もPASSED_FILTER_INPUT_CHUNK_COMPONENT_GATES/errors=[]/pending=[]でclean。全goalはactive/PARTIALのまま。
- /tmp/rust-vim-filter-worker-drkm4bapの独立targetでHost workerを接続中。Owned PreparedFilterは専用courier→中立Event→Mainでjoin/資源installの順に渡し、Mainのraw readはworker稼働中停止する。stale取消、後続queue、通常typeahead返却、Drop cancel/join、未受取資源の破棄を新Root5testsで確認。controlled writer/resource/Send移送とCore通常/marker/globalの先行testsもgreen。現treeへは未移植。
- 実writeを遅延させた実Main/Native先行4対は74579 terminal0で一致し、元大入力2差（子起動/警告/中断後画面/保存/termios/資源）を作業treeで解消した。準備中frameも含む恒久28対はmodified C4形式、write/global、8191/8192/16383/140000境界、DOS/BOM、無中断対照、binary read no-EOL印を追加。最初は全28のduring.cursorとglobal2のpost.rowsが不一致でterminal1、/tmp/rust-vim-filter-worker-permanent-first28-red.jsonへ保存。
- duringは本文/echoが同じでNative cursor(0,23)対Root(0,0)。Viewの新testは最初ExHandler欠落のfixture失敗を分け、正しいhandlerで有効assert redを確認。globalはfinish_filter内drain_inputが先にglobal reportを作るため、mark段階の追記では遅いと判明。準備完了でglobal専用の末尾Interruptedを診断へ加え、通常の空行を保った。Core3/View1のfilter-worker-display-green2 terminal0、build2も0。28全frame比較をfilter-worker-permanent-green28（元handle17669）で再実行中。CPU変換checking pass途中受付、全gate/既存回帰/最終監査/移植/commitは未実施で、現在componentも未完了。

- 作業treeの32760は全8gate terminal0、1584Rust/失敗0/ignore0。17669の恒久28対もterminal0で準備中/中断後/ACKの全frame/cursor・子/W10・source/saved・read-marker・termios/ISIG・資源cleanupが一致した。元4入力と全28の有効redを保持。Main26bbb9cとの差16fileをmanifestで抽出して本treeへ移し、古い作業treeのdocs/chunk変更は転記しなかった。CIは新PTY1行を追加し元行/順序を保つ。本tree全8gateをfilter-worker-all-gates（元handle64535）で開始した。正式freeze/旧corpus回帰/最終監査/commitはこれからで、全goalはactive/PARTIAL。
- 本treeの64535も全8gate terminal0、1584Rust/失敗0/ignore0。60636でsource735/binary353を/tmp/rust-vim-filter-worker-frozen.jsonへ固定。正式回帰はnative13本（20123）、errors-ui24本・新28対込み（94375）、encoding10本（19056）の計47本。元handleのまま追跡し、正式群が終了するまでsource/binaryを変更しない。/tmp/rust-vim-filter-worker-audit.pyは旧218Rust testfiles/旧263Python全byte、既存Root inline test、元CI行/順序、Cargo/lock/チェックリスト/人待ち/既知差異、作業treeからの16file移植、有効red28の全入力/順序と新28全frame/保存を確認する準備をした。監査/commitはまだ実行していない。
- 66802の中間監査はPARTIAL/errors=[]、pendingは実行中のfinal-native/final-errors-ui/final-encodingだけだった。source735/binary353、1584Rust、旧218testfile/263Python、既存Root inline・元CI/依存/人待ち等、元28有効redの入力/順序・Mainの28一致・作業treeと本treeの16file同一を確認した。最終結果とはしない。coding-reviewのshape/正しさ/外部境界・資源/安全性/cost/新旧checks各passを変更全体と新4fileで確認し、現在scopeで確定した欠陥はなし。未実装のCPU checking-passや長い診断/report/resizeは別残件に保持する。

- 正式native20123/encoding19056に続きerrors-ui94375も元handle terminal0。予定47本を各群の元順序で全て完走した。新28全frameの一致、旧短入力18・write/fsync/close64状態/44Main・E21220/8・E48314/8、readonly102/24・silent14/21、history44、global969/undo60/Normal1288/mapping591、shell/pipe/encoding960/境界864/状態64/alias shell3636等を再確認。57168の最終監査はPASSED_FILTER_PREPARATION_WORKER_COMPONENT_GATES/errors=[]/pending=[]、source735/binary353と旧218Rust/263Python・Root inline・元CI全行順序・依存/人待ち/既知差異・元red28全入力/順序を保持した。新TODO/ignore/allowやdebug出力はなく、現在scopeのreviewで確定した欠陥なし。今回項目をlocal commitへ進める。全goalのrelease監査/新性能/fuzzを済ませたとは主張しない。次はCPU変換checking passのNative観測と途中受付を、既存28対を保持して進める。

### 変換検査pass中の割込（2ca0c06後、作業中）

- 前ターンをprogressと分類。2ca0c060e31c4782aaf3fb0a6b9132972615f394のpostcommit95237もPASSED_FILTER_PREPARATION_WORKER_COMPONENT_GATES/errors=[]/pending=[]、clean。/tmp/rust-vim-filter-worker-final-2ca0c06{.json,-frozen.json,-audit.py}へ保存済み。
- Native bufwrite.cのchecking_conversion loopはwrite passと同じ行末満杯chunkのui_breakcheckを行い、検査中断なら入力をopen/fsync/closeしない。現Rootのnamed/Latin1/Unicodeは検査passでcallbackがなく、Japaneseはstateless chunkの出力だけを計画する。通常保存/pipe/public APIと元byte/pass/rest/shift stateを保ちながら、shellの変換検査にだけ制御を接続する。
- 動的iconvを遅延する/tmp/rust-vim-conversion-slow.cと既存FD write traceを用い、両側をedit ++enc=iso-2022-jpで同じASCII本文へ読み直した後、arm fileを置いてfilterする。初回4観測はinput_pathが仮名conversionのままで診断pathの2差を混ぜたため、/tmp/rust-vim-conversion-first4-path-unfixed.jsonへ分離。実write pathまたはfilename付き診断からprivate input名を取得するようfixtureだけを訂正した。3903のconversion-check-valid-red4はterminal1、短入力ro/noro2対は一致、大入力2対はwrite_lengthsだけ不一致（Native write0、Root7×8192）。全frame/保存/source/子抑止/termiosは一致し、/tmp/rust-vim-conversion-valid-red4.jsonへ有効redとして保存した。Nativeは検査pass中も同じ損傷注意2行/空行/Interrupt ACKを表示する。
- 次はencoding制御の新Rust testを先行し、各encoderの検査chunk完了時だけcallbackを渡す。UTF8/Internalには検査passを足さず、変換のstateをresetしない。Japaneseの後方の変換不能/原byteを前方の割込より先に判定しないよう、chunkでの検査順序も保持する。今回もM3-M5/latest clean clone releaseを完了扱いにしない。
- 39025の新Root2はLatin1の未中断plan返却とJapanese後方の変換不能文字の優先で有効assert red（101）。encoderの検査chunk完了時へcallbackを渡し、Native physical EOL/full chunkだけpollするよう接続した。Latin1/Unicode/namedのpass/rest/shift stateは保持し、Japaneseは検査passを追加して後方の原byte/変換不能判定をchunkまで遅らせる。UTF8/Internalには検査passを足さない。97992で新2＋旧3green、99135で8codec/Unix-DOS-Mac/BOM/4単一行境界/同chunk error優先を追加した新4＋旧3もgreen。Main factoryは検査中断なら入力をcreate/fsync/closeする前にneutral flagと既存のInterrupted bundleを返す。通常同期APIのno-op wrapperも残す。
- build後96932の先行4対はterminal0でwrite境界まで一致。恒久のconversion-check-permanent28（97178）もterminal0、元red4を先頭にmodified4形式・write/global・4境界・DOS・無中断・NoEOL marker・実日本語本文を追加し、全frame/cursor/source/saved/子/W10/termiosとwrite/fsync/close traceを比較した。全8gate13297もterminal0（この時点のsource、背景追加前）。Core/View/Mainの後続修正後のgateではない。
- 後方へGUI入力で😀を足してからfilterし、最後は++enc=utf-8で保存する独立2対も追加。65997は両側write/fsync/close0・子0・保存一致だが、Rootが準備時にcursorを先頭へ移し、診断の背景から末尾😀が消える有効差を検出。readonly側のduringは描画前の:set ro画面も観測した。/tmp/rust-vim-conversion-bad-order-red2.jsonに保存。View新testは最初Gだけでは末尾を画面下へ置かないfixtureだったため分け、明示viewport17のvalid-redでL17対L00のassert失敗を確認した。準備taskへ元背景を保持し、presentation gettersと中断errorへ渡す。Mainは同じWarnReadonlyの先例でworker開始前に描画する。56831で新View1/Core既存3がgreen、未使用importだけを除き88897でclippy/buildの再確認中。最新Native2と全gate/旧corpus回帰/最終監査/commitは未完了で全goal active/PARTIAL。
- 背景修正後の81009もNative2のduring/post本文が未一致。73501の追加precommand観測でfilter開始前のGoからRoot末尾😀が画面先頭、Native末尾行が最下行だった。2回の背景仮説の後は編集を止めて独立に診断した。Rootのgeneric ensure_geometryはheadlessのscreen_invalid時のNativeと同じcursor行toplineで、move.c:197付近もこの分岐を明示する。headless-esのサイズ指定観測は高さ23のままで全てcursor行toplineとなり、実端末の証拠とはしない。PTYの最初の狭幅probeはfile/mode bannerによるhit-enter待ちを含んだので分離。noshowmodeで観測用commandを受けられるようにした1417はterminal0、元24入力を保ち実端末6size×G/Go/30G/60Gのviewportを取得した。
- 有効なscreenのためのRenderer::prepare_interactiveを追加し、generic prepare/ensure_cursor_visibleのNative headless動作と旧testは保持する。新unit24条件の95259はEOFでviewport99対77の有効red、42740は新24条件/背景1/旧render/renderer全てgreen。Native move.cの半画面walk（EOFの仮想tildeは高さに数えない）と最小scrollをRoot UIへ接続した。Mainはまとめ描画の前でも各Event後にvirtualなviewportを更新する。Native PTYと専用Root driverによる新126条件は6752 terminal1、45GだけNative中央対Root最下行となる。/tmp/rust-vim-interactive-viewport-first126-red.jsonへ保持。scriptは元24を先頭に、元126も保って境界34〜37Gの24を追加した150で36167実行中。sourceのscroll_cursor_botは上下の行を交互に数えるため、切替判定をこのloopへ合わせる必要がある。
- 最新30対の26584はterminal1。追加28/29のGo背景2差のほか、case2は逆にNative側が描画前の:set ro footerだった。traceがCPU entryを示してもPTYへ既にqueuedの描画byteをobserverがまだ読んでいない場合があり、1.2秒の注入pause内で両側のPTYを0.05秒drainしてからduringを取るようにした。全frame/cursor/I/O等のassertは保つ。latest-gates23221はこの時点のRust全8gate terminal0だが、その後のinteractive viewport/API/Main毎Event更新を含むgateとはしない。14295のviewport修正後30を実行中。150の判定修正・旧UI含む正式gate/回帰/監査/commitはまだで、全goal active/PARTIAL。

- source741/binary358固定の正式native12092/encoding73132/view63081/errors-ui73114は全て元handle terminal0、予定63本を完走。30429のphase-one監査もVERIFIED_CONVERSION_PHASE_ONE_WITH_KNOWN_RESIDUAL/errors=[]/pending=[]、1590Rust/旧220testfile/旧264Python・Root inline・元CI全行順序/依存/人待ち等を保持した。これは後述global背景の既知2差を持つphase1の結果であり、component完了ではない。
- Rootを凍結したままGo/global/検査中断を重ねた87919でpost.rowsだけの2差を確認し、/tmp/rust-vim-conversion-global-background-red2.jsonへ保存。独立worktree /tmp/rust-vim-conversion-global-nbq17wke（基点2ca0c06＋凍結source、独立target確認、記録/tmp/rust-vim-conversion-global-worktree.json）で新View1を先行し、75957がL22対L39の有効red。準備中はviewport更新を保留するguardで31263のView3がgreen、84881の実Native2も一致。さらに仮のCore背景snapshot/専用error引数の3fileを基点へ戻しても、40620のView全testと26338のNative2がgreenとなり、最小のguardで十分と立証した。
- 26778のEOFにEND_A/B/Cを置いた独立4対も、中断/通常成功×ro/noroの全frame/保存/端末復元/実IOが一致した。元30を先頭に保ってglobal2/EOF4を追加した恒久36を独立treeで98512実行中。phase1の全63完走とhash監査の後、本treeへguard/新View1/36fixtureを移植し、仮のCore変更3fileを戻した。Core/Eventの状態を増やさない。最新phase2のgate/Native36/旧UI回帰/最終監査/commitはまだで全goal active/PARTIAL。
- 30429のphase1 hash監査後、本treeも独立treeと同じ最小構成へ移行した。Core3fileは基点2ca0c06と完全一致に戻し、Viewの準備中viewport更新保留と新global View testだけを採用する。Background snapshotを増やさない最小構成はTemp40620のView全test、26338のNative2で検証済み。Mainの6337の最新全8gateもterminal0、1591Rust/失敗0/ignore0。98512の独立tree36は継続中で、元30を保持した追加global/EOFまで確認する。phase1の固定検証と最小化後の最新phaseは分けて扱う。最新freezeと63本再確認/最終監査/commitへ進み、全goalはactive/PARTIALのまま。

- 最小構成の98512はcommand-screen build/Native36とも元handle terminal0。通常/globalの後方変換不能と、EOF表示の中断/成功4対まで元30を削らず一致した。86534でsource742/binary359を/tmp/rust-vim-conversion-check-final-frozen.jsonへ固定し、正式phase2はrecheck-native10902、recheck-errors-ui11628、recheck-encoding92794、recheck-view56499の同じ63本を開始。元phase1の63・1590Rust結果は保持し、最新phase2の1591Rust/最小guardと区別する。新audit /tmp/rust-vim-conversion-check-audit.pyは旧220Rust/264Python全byte・Root inline・Core全source/worker/input不変・CI元行順序/依存/人待ち・元red4/30/150入力保持とNative36/150・新Rust red/greenの正しいcwd/referenceを検査する。最終監査/commitはこれからで、全goal active/PARTIAL。

- 最新source742/binary359の正式recheck-native10902/encoding92794/view56499に続きerrors-ui11628も元handle terminal0。予定63本を元順序で全て完走した。最新gateは1591Rust/失敗0/ignore0。Native150と元30を先頭にした36実I/O/Main、旧write中断28・短入力18・障害64/44・E21220/8/E48314/8・readonly102/24・history44・Normal1288/global969/mapping591・codec960/境界864/状態128/alias3636等と追加view14本を再確認した。14168の最終監査はPASSED_FILTER_CONVERSION_INTERRUPT_COMPONENT_GATES/errors=[]/pending=[]、旧220Rust testfiles/264Python、Root inline tests、Core全source/既存worker/input、元CI全行順序・Cargo/lock/チェックリスト/人待ち/既知差異を保持。仮のCore3fileは基点と完全一致へ戻しており、Native2差を消した最小guardだけを採用した。coding-review各passで確定した欠陥はなく、新ignore/allow/TODO/debug出力もなし。local commitへ進む。その他の診断/長い報告・可変report/resize/ファイルMVP・M3-M5/latest clean clone releaseは未完了、full goal active/PARTIALのまま。
- ステージ後のdiff --checkで新36fixture末尾の空行だけを検出し、old.rstrip()==new.rstrip()をassertして除去した。処理/入力/assert/timeoutは不変で、最終freezeへbefore/after hashとformat_only理由を記録。9450の再監査もPASSED_FILTER_CONVERSION_INTERRUPT_COMPONENT_GATES/errors=[]/pending=[]。ステージ済みとcommit後も対象にするため監査のwhitespace checkは基点からの差分全体へ合わせた。最新1591Rust/63本とsource742/binary359の検証済みコードをlocal commitする。


### 短い置換filterの可変report検証記録

- /tmp/rust-vim-native-regex-filter-report-unit-red.log（未登録）、filter-report-threshold-red.log（report=0/1行でNone対報告）、filter-report-option-red.log、filter-report-view-valid-red.log（3 lines filtered対空）が実行時の有効red。初回Viewのborrow lifetimeエラーとPTY起動待ちのANSI除去不足は有効redと分け、修正後の実行を採用した。
- /tmp/rust-vim-filter-report-threshold-only-red40.jsonに元40/14footer差を保持。/tmp/rust-vim-report-gdb.logとfilter-report-native-gdbのmetadataはNativeの非保持を示す。新80は元縮小40の入力順序を保持し、行数を保つ40も比較した。
- 最新はfilter-report-final-gates（全8gate/1594Rust）、filter-report-render-pty80（80）、filter-report-option-green（35）、filter-report-final-regressions（設定/範囲filter/readonly/短入力18/通常filter/global969の10本）、filter-report-view-regressions（smoke/readonly Normal/Ex行/history44の4本）、filter-report-conversion36（既存36）で全てterminal0。途中で描画修正を挟んだ最初の10本filter-report-regressionsもterminal0だが、正式結果には固定後のfinal-regressionsだけを使う。
- /tmp/rust-vim-filter-report-frozen.jsonと/tmp/rust-vim-filter-report-audit.py/.jsonがsource681/主要3binaryと保持監査を記録する。最終監査はerrors=[]/pending=[]。新CI行を2本加え、元の全行/順序、既存489Rust/Python testfile、option inline tests、Cargo/lock、人待ち/既知差異と既存checklist全行を保持した。bash -nと新Python2本のAST parseも成功。local hooksPath未設定/有効default hookなし/既存identityを確認し、hooks/configを変更しない。全goalはactive/PARTIALのまま。

- readonly置換の最初の72条件prototypeはglobalも外側手入力として判定していたが、Nativeのsingle-many-global/report1でW10のみ+ACKを観測し、生成入力扱いへ修正した。valid-expanded-redは通常のglobal無報告ACKなしと、中断時Interrupted対(Interrupted) 1 substitution on 1 lineの2有効red。元の全入力条件を保持して期待値をNativeへ合わせた。初回fixtureのContinueInput併存と文字列置換precondition失敗はproductのredと分けて記録する。

- 次の残件の独立観測として、既存read/filter observerを一時scriptで再利用したglobal-read-report-probe（17506 terminal0）を実行。report=0/1/2/3/10×挿入1/2/3行の15対で、本文保存/元fileは一致し、10対に画面差がある。/tmp/rust-vim-global-read-report-probe.py/.jsonと対応Native metadataへ保存した。report=2/3行ではNativeに3 more linesがあるがRootはfilename報告のみで、単に既存>2を置換するだけでは通常のglobal file readへ届かないことを確認。現在のreadonly置換修正は固定したままであり、このread経路は次の残件とする。

- global readの次回切分け: 通常file readの報告はloading.rsのread_report（global_read_report_active）からrecord_global_history_messageへ入り、ex_global.rsの件数分岐はreadonly_read_report.complete（診断付き）だけを扱っている。通常global readの集計経路も必要。加えて1行readではACK後のNative frameからnext行が消える一方、両者の保存byteはabcdef/added/next/lastで一致している。描画/observerの切分け前にCoreの本文を変えない。


### 通常readonly置換の可変report検証記録

- /tmp/rust-vim-native-regex-readonly-sub-report-unit-red.logとreadonly-sub-report-valid-expanded-red.logは実行時の有効red。後者はglobal無報告時のACK不足と、中断時のInterrupted対(Interrupted) 1 substitution on 1 lineを示す。最初のprototype72はNative追加観測前のglobal期待値が不正確だったため、通常の全72入力を保持してNativeの生成入力扱い/ACKを取り込み、中断72も追加した。最新readonly-sub-report-unit144はRust2/144条件でterminal0。
- 3751の基点Main180対はterminal1、83対で差があり、/tmp/rust-vim-readonly-sub-report-red180.jsonへ保存した。実行中のMain hashはcf11c7cの保存済みbinaryと完全一致し、Rust package testだけを先に進め、Mainのbuildは180完走後に行った。最新62002は同じ全入力の180対を保ってterminal0。本文の期待値も通常/QUITはa→A、INTは原文のままと独立にassertする。
- 最新gate51466は全8gate/1596Rust、正式semantic17990は8本（readonly置換60、置換963、確認480、global969、Normal1288、mapping591、silent14、report設定35）、ui49803は6本（旧置換30、確認、silent21、filter80、read/filter24、history44）を全て元handle terminal0で完走。監査対象source686/binary40は/tmp/rust-vim-readonly-sub-report-frozen.json、監査は/tmp/rust-vim-readonly-sub-report-audit.py/.json。errors=[]/pending=[]、旧492testfile全byte、Core/View/Mainとoption inline、依存/人待ち/既知差異、CI元行順序と既存checklist全行を保持する。
- bash -n scripts/ci.shと新PythonのAST parseも成功。local/effective hooksPath未設定、有効default hookなし、既存identityを確認し、hooks/configは変更しない。次は上記15対で見つけたglobal readの件数報告とACK後画面を切り分ける。全goalはactive/PARTIALのまま。

- global readの新unit最初の48条件はglobal-read-report-unit-redで通常report=0/count1のfilenameのみ対1 more lineを有効redとして保存し、unit-greenで成功。追加後のunit96はE54のbar取消を期待していないfixtureで失敗した。global-read-diag-tailのsilent! headlessは後続deleteを実行するが、global-read-diag-tail-ptyは通常入力で両者ともreadのみ/6行保存となり、E54でbarを止める既存仕様を確認した。全96入力を保持し、診断付きの正味件数と本文をこの実端末観測へ合わせたunit96-native-fixedはterminal0。


### readonly global read件数報告と残るACK表示

- /tmp/rust-vim-global-read-report-red15.jsonに元15/10画面差を保持した。global-read-report-unit-redは通常read/report0/count1でfilenameのみ対1 more lineの有効red（51296 terminal101）。unit96-native-fixedは96条件terminal0。診断付きのbar取消は19668 terminal0の実端末を正とし、silent! headlessの後続実行とは区別する。
- 最新全8gate37043は1597Rust。元15の29707はduring/post全一致・ACK4差、正味15の51888は全phase一致。正式semantic74741はreadonly read/filter102・global969・filename診断bar・readonly置換60の4本、ui24266は旧read/filter24・診断read36・readonly置換report180の3本を全て元handle terminal0で完走した。
- 新scripts/pty-global-read-report.pyは元の15設定/入力と全phase比較を保持し、保存本文も独立にassertする。93701 terminal1はreport=1/2/3/10かつ1行readのacknowledged.rowsだけの4差。assertを外さず、CI登録と表示状態の再現を未完了として残す。strict scriptを追加した後のfreeze追記は新しい未解決回帰のhashだけで、全8gateと回帰が使ったcompiled source/binaryは不変。
- /tmp/rust-vim-global-read-ansi-replay.py/.jsonはvt100とは独立にNativeの制御列を再生し、全23本文行が一致した。NativeはACK後のCSI 2 Lからabcdef/addedだけを描き、nextを送らない。global-read-redraw-probe（67911 terminal0）ではCtrl-LでNative/Rootともabcdef/added/next/lastへ戻る。保存は最初から一致しており、Coreへ見かけの欠落を反映しない。
- /tmp/rust-vim-global-read-report-frozen.jsonとaudit.py/.jsonはsource688/binary40・旧494testfile・Core/View/Main/依存/既存CI/人待ち/既知差異・既存checklist全行を保持する。監査statusはVERIFIED_GLOBAL_READ_LINE_REPORT_WITH_ACK_RESIDUALであり、global read全体の完了ではない。次は厳密15条件のACK4差と後続操作/再描画の表示状態を解決し、このscriptをCIへ追加する。全goal active/PARTIAL。

- 表示キャッシュの観測: global-read-followup-probe（94484 terminal0）でj/lは欠落を維持し、欠けた行でのx/u/Ctrl-Lで回復。global-read-cache-matrix（2199 terminal0）は8対とgg/x/u/G/Ctrl-L、global-read-small-scroll（29891 terminal0）は30行/21j/j/k/Ctrl-Lを保存した。/tmp/rust-vim-global-read-{followup-probe,cache-matrix,small-scroll}.jsonが生frame/cursor/保存を保持する。
- Core通知APIの初回testは型/メソッド不在でcompile error（/tmp/rust-vim-line-changes-api-red.log）。LineChangesとtake_line_changesを実装後、global-read-line-changes-coreの新3件とscreen-cache-core-exactが成功。既存changed_fromとSnapshotデータは維持する。
- screen-cache-core-gates（37802 terminal1）はRoot filename_paths.rs:509の既存quoted_expansion_reads_and_removes_its_temporary_outputがNoneで失敗した。screen-cache-filename-diagnostic（90202 terminal0）の単独とscreen-cache-filename-traceの全25は成功。process/file traceにEAGAIN/ETXTBSY/EMFILE/ENOMEMはなく、今回の原因は未確定。過去の同一失敗記録も参照し、test/実行条件/timeout/並列設定/Root実装を変更せず、成功へ振り替えない。再checkは別label/handle4272で継続する。


### 変更通知基盤の検証記録

- 新Core3はglobal-read-line-changes-coreとscreen-cache-core-exactで成功。LineChangesは行編集entryから生成し、no-opでも変更行を通知する。takeは本文・Snapshot・undoへ介入しない。既存のCoreコード行は順序も含め保持した。
- screen-cache-core-gates初回37802のfilename失敗は失敗のまま保存し、修正済みや再現原因確定とは記さない。Rootの直接I/O経路と既存test/期待/timeout/並列条件は変更していない。単独/trace成功後の正式recheck4272は全8gate terminal0、1600Rust/失敗0/ignore0。strict15の77966は全15設定/全phaseを保ってACK4差のterminal1。まだRendererの修正ではない。
- /tmp/rust-vim-screen-cache-core-frozen.jsonとaudit.py/.jsonはsource689/binary40と既存496Rust/Python testfile、Engine/View/Main/依存/CI/人待ち/既知差異/チェックリストを保持する。監査はVERIFIED_LINE_CHANGE_API_WITH_SCREEN_CACHE_PENDING/errors=[]、renderer_connected=false、ACK4残存で全goal active/PARTIAL。表示セル・cursor/viewport・full redraw世代の実装と厳密scriptのCI登録を続ける。


### Engine/Viewのmessage後キャッシュ接続

- 有効redのscreen-cache-view-green-compile-fixed/condition/cell/undoはACK後のggでversion比較が不一致となることを示した。ACK直後のセル再利用自体は既に成功していた。Loaded.meta=Noneの最初のfixtureとSnapshot::line_content不在のcompile errorは有効redに数えない。実versionを別に保持したversion-fixedはterminal0。新View4は先頭編集/undo/Ctrl-L、近似botlineとrow23のcursor、同寸resize、0幅中のhistory/ACKを検証する。zero-width-redというlabelの実行は予測に反して成功した追加境界観測であり、失敗の証拠には数えない。
- screen-cache-clippyのcollapsible_if2/needless_borrow1を指示どおり修正し、allowは追加しない。screen-cache-full-gates68828は1603Rust、zero-width test追加後のscreen-cache-final-gates72768は1604Rust/失敗0/ignore0で全8gate terminal0。途中のコンパイル/fixture誤りを成功結果へ振り替えない。
- scripts/pty-global-read-report.pyはobserverへ任意の後続キーを追加し、元の全15設定/phase/保存/復元の検査をmainへ移した。ASTで元の検査bodyと一致を確認。元observerのwait/timeout/端末属性/本文assertは保つ。scripts/pty-read-screen-cache.pyは元の追加8対の入力/後続gg/x/u/G/Ctrl-Lを保持し、保存本文も独立にassertする。49376 terminal1は短いfileのfollowing.3.rowsだけの3差。Nativeとの差はfooter23であり、本文行やcursorの差ではない。
- screen-cache-footer-motion84835 terminal0の2対は、undo後のj/k/l/hでもNativeだけmessageが残り、viewport変更のGとCtrl-Lで消えることを保存した。これはNative drawscreen.cのclear_cmdline/redraw_cmdline/showmodeの寿命に関係する残件。今回のACK修正を意図的差異や全体完了として扱わない。

- screen-cache-semantic-regressions31080はread/filter102・global969を完走後、存在しないdifferential-normal-edits.pyをランナーへ指定した誤りでterminal1。product失敗とは扱わず、元logを保存する。正しいdifferential-ex-normal.pyとmappingは別label/59528で実行する。誤ったコマンドを成功扱いへ書き換えない。
- 次の残件の反証としてscreen-cache-footer-invalidation45011 terminal0の2対を保存した。undo後のx/rZでもNativeは履歴messageを保持するため、単にbuffer version変化でfooterを消す設計は棄却する。またJでNativeは欠落本文を修復するが候補の行scroll再利用は修復しない。Ctrl-Lで両者一致する。/tmp/rust-vim-screen-cache-footer-invalidation.py/.jsonへ全入力/全frame/保存を保持し、後続操作項目にJの再描画も残す。元15条件/新View4の範囲だけを確認済みとし、行数変更を含む後続操作全体が完成したとはしない。

- screen-cache-delete-invalidation65090 terminal0の追加2対でddも観測した。短いfileの本文は一致し、30行ではrow22にNative L23/Root L22の差があり、Ctrl-Lで一致する。既存observerの常設status除外を後続操作テストへ流用するとこの本文差を隠すため、新scripts/pty-read-screen-cache.pyはageだけを正規化し、row22も含む全24行へ比較を強化した。元15の既存assert/正規化は変更しない。全8条件/全phase/全キーは保持し、別labelで確認する。ddの下端セル差も未完了の後続操作に記録する。

- 最終全8gate72768は1604Rust/失敗0/ignore0、最終strict1538684は全15設定/全phase/保存/復元が一致した。描画回帰96214は旧read/filter24・診断read36・history44・filter80・readonly置換report180の5本を全て元handle terminal0で完走。Normal1288/mapping591の59528もterminal0。read/filter102/global969の31080は両script成功後にランナーの存在しないfile指定で失敗し、残りは59528で補完した。全runner成功と偽らず元terminal1を保つ。
- 全24行に強化した常設matrix8の34173も同じfooter3差だけのterminal1。追加J/ddの本文差は別観測として残し、確認済みACKの範囲を拡張しない。/tmp/rust-vim-screen-cache-view-frozen.json・audit.py/.jsonはsource692/binary40、旧497testfile（strict15のobserver/main共通化だけAST同一性を確認）・Core/Main・依存/人待ち/既知差異・CI元全行/順序と既存checklistを保持する。元observerも任意following追加だけを除いたASTが一致し、wait/timeout/端末操作/assert/正規化を保持した。AST parse/bash -n/ステージ後diff --checkも成功。監査はVERIFIED_ACK_SCREEN_CACHE_WITH_FOLLOWUP_RESIDUALS/errors=[]/pending=[]。15変更fileを検査し、debug print/allow/ignore/TODO追加なし。local/effective hooksPath未設定・有効default hookなし・既存identityを確認し、hooks/configを変更しない。
- 次はundo後の最下行message寿命とJ/ddを含む後続行変更のキャッシュ有効範囲をNativeで切り分け、未完了の全24行8対と追加J/ddを修正・CIへ登録する。Core本文の変更や比較phase/入力削減で回避しない。M3-M5/latest clean clone releaseを含む全goalはactive/PARTIALのまま。性能/fuzzの新計測とは数えない。


### 後続操作の表示行対応と履歴message（作業中）

- 基点46d205cの旧Main hashを保ったscreen-cache-followups-pty-red1542111は15対のうち8対でterminal1。元8対を保持し、J/dd/j/k/l/h/G/gg/21jとCtrl-Lを追加した。/tmp/rust-vim-screen-cache-followups-red15.jsonへ全観測を保存した。新View3もscreen-cache-followups-unit-redでfooter/J/ddの3有効redを確認し、表示行番号/行高/有効性と独立message保持を実装したunit7は成功した。
- 元Mainの追加4観測14628で、wrapped-tailのACK時にNativeの2行目のB断片に対しRoot L02が出ることを確認した。新top_redraw testのscreen-cache-wrapped-unit-redも同じ有効red。Nativeは上端再描画の最終論理行を描き終えるため、現在行高でendを切り上げた。新旧View8の3540は成功。元8+後続7+折返し/number4の全19対を保持したcandidate10073はterminal1で、dd後footer2差と折返しG/Ctrl-Lの2対に差が残った。/tmp/rust-vim-screen-cache-followups-candidate19.jsonへ保存した。元strict15の98628はterminal0、readを伴わないNormal undoの寿命2対60820もterminal0。
- screen.cのwin_del_lines/win_ins_linesがredraw_cmdlineを立てることを根拠に、実際の行scrollでのみ古いfooterを破棄する通知をView内で共有した。Jのanchor不在によるtail再描画ではfooterを保つ。scroll-footer-unit810210は成功した。
- Native debug symbolへread-only attachしたgeometry-gdb31990（wrapped-read/tail）とplain-gdb3098（unwrapped）はterminal0。子のPR_SET_PTRACERだけを許可しNative binaryは未変更。/tmp/rv-cache-gdb-{wrapped-read,wrapped-tail,unwrapped}-{75,47,0c}.txtがcursor/topline/botline/valid/w_linesを保存する。Native move.c/scroll_cursor_bot/scrollupとdrawscreen.cの再帰更新では、scrollupの近似bottomと実際のbottomが変わった場合だけ再スクロールし、変わらないとcursor row23を保持する。Ctrl-Lはセルを破棄してもこの位置の有効性を保つ。Resizeはgeometry世代を更新し別に破棄する。これを実装した新旧View9/折返し2条件の54746はterminal0。まだ新binaryの19対は未検証。最終gatesを別labelで開始する。全goal active/PARTIAL。

- geometry-final-gates97555は1609Rust/失敗0/ignore0で全8gate成功したが、そのsourceを固定したfinal1984616はwrapped-read/tailのG/Ctrl-L各2phaseにcursor/rows差が残るterminal1となった。dd後footerは解消。全19入力を保った観測を/tmp/rust-vim-screen-cache-followups-double-prepare-red19.jsonへ保存した。Root app.rs:635/681は入力処理後と最終描画前にprepare_interactiveを呼ぶ。新wrapped_scroll testにも2回prepareを入れたdouble-prepare-redは同じ有効redとなり、確定cursorをprepare内ですぐ記録して再検証を抑えるdouble-prepare-green98391は新旧9件が成功した。main/Coreのコードは変更せず、呼出し契約をViewで満たす。source固定をやり直すためverified-gatesを別labelで開始する。old final-strict1582974とnormal message-final223180はterminal0だが、tiny fix前として区別する。

- 全19対35501は元8対と全phase/24行/cursor/保存/復元を保持してterminal0。source694/binary40はverified-frozenへ保存した。Ctrl-L後22jの追加観測16253はNativecursor[0,22]/先頭addedに対しRoot[0,23]/abcdefを示し、movement_after_full_redrawのunit-redもviewport0対1で有効red。full redrawで行キャッシュを再作成した際にbottomも再計算するunit1020301はterminal0。元19の全入力を残しredraw-moveを追加した20対へ拡張する。これが未検証の間は後続操作項目を[x]にしない。

- final20-gates28561は1610Rust/失敗0/ignore0で全8gate terminal0。source694/binary40のfinal20-frozenを使った20対1537・元strict1583894・通常undo2の94531は全てterminal0。Ctrl-L後22jも追加し、元19の全phase/24行と元8の全キーを維持した。
- 次の反証としてnoro-probe424734を実行した（terminal0は採取完了）。roを解除した3/30行の移動は一致したが、通常readのundo後J/ddでNativeだけfooterが消える2差を/tmp/rust-vim-screen-cache-noro-probe.jsonへ保持した。新ordinary_history_message testのordinary-history-redは同じ有効red。本文キャッシュが空の通常undo時にも表示行の対応を初期化し、変更下端のanchorがあるJ/ddの実行時scrollを認識するよう修正した。RO後のJはanchor不在なので単なるtail再描画となりfooterを保持する。ro/noroの入力文字列で分岐せず実際の表示行対応から判定する。新旧11件70269はterminal0。元20を先頭に保ちnoro4を追加した24対へ拡張し、警告の有無も明示assertする。final24-gatesを開始し、この版の固定binaryで全差分を再検証する。全goal active/PARTIAL。

- ordinary-history-redの有効red後、noroの通常undoにも行対応を持たせた24-gates33286は1611Rust/失敗0/ignore0で成功した。しかし通常本文まで再利用するprototypeは80桁のxu$aXでstateless renderとずれ、ordinary-insert-redが有効red。通常の行対応はfooter判定だけに使うretains_body=falseとして本文/viewportの既存経路を保ったordinary-insert-unit1215775は成功した。Native ordinary-insert-probe28445は、a時の本文押下げが既存Painterの問題、X以後の余分な空行がprototypeの問題と分けて示した。新a中のrow1=next assertionもvirtual-cursor-redで有効redとなった。cursor用Painter.prepareだけを除いたvirtual-cursor-unit1294709は新旧12件が成功した。Native25番目のnoro-modeで途中a/X/挿入中Ctrl-C/Ctrl-Lと保存を比較する。
- 最新final25-gates35259は1612Rust/失敗0/ignore0・全8gate terminal0。source694/binary40のfinal25-frozenを固定し、元8・元15と20の全入力を残した25対56484、元strict1552958、通常undo2の90632、旧UI5群42947を開始した。監査final25-auditは旧499testfile（cache testは元4関数のoracleを保持、Pythonは元8条件/全キーを保持して拡張）・Core/Main・依存/人待ち/既知差異とCI元行順序の保持を確認し、実行待ちだけが残る。まだ後続操作項目を[x]にはしていない。

- final25の56484/元strict1552958/通常undo290632は全て元handle terminal0。ro20+noro5を含む25対は全phase・全24行・cursor・独立saved期待値・source保持・端末復元を検証し、旧8の全キー/条件、旧strict15、各拡張時の既存caseを削らない。noroの警告なしも明示assertする。元4Rust test関数のoracleと他497testfile全byteを保持し、新8を加えた12Viewで各有効red→greenを確認した。
- 固定後の描画回帰42947はhistory44・read/filter24・filter80・Normal readonly72・Ex readonly行48の5script全てをterminal0で完走した。最新1612Rust/8gateとsource694/binary40は/tmp/rust-vim-screen-cache-followups-final25-frozen.jsonへ固定。final25-audit.py/.jsonはPASSED_READ_SCREEN_CACHE_FOLLOWUP_COMPONENT_GATES/errors=[]/pending=[]、旧499testfile・Core/Main/依存・人待ち/既知差異とCI元行順序を保持する。後続操作の1項目だけ[x]、他65項目は[ ]のまま。AST parse/bash -n/diff --checkも成功。local/effective hooksPath未設定・有効default hookなし・既存identityを確認し、hooks/configを変更しない。debug print/allow/ignoreは追加しない。
- 次は長いglobal file read出力のMore/ACK/resizeをNative実端末で観測する。特にMore中のq/SIGINTが残りのglobal実行・保存本文・一度のundoへどう作用するかを先に確認する。任意幅・他の混在・ファイルMVP全体、M3-M5/latest clean clone releaseは未完了。全goal active/PARTIALで、性能/fuzzの新計測とは数えない。

### 連続global file readの既定message上書き（作業中）

- 基点d852b08。Moreを予想した最初の30回read観測global-read-more-probe6（58173 terminal1）は、Native既定shortmess=filnxtToOSで成功file報告を上書きするため待機条件が誤りだった。repeated-probe6（51261 terminal0）はRootの非同期read完了前を採取しており最終画面の証拠としない。stable-probe6（48019 terminal1）もnoroの正味件数付きACKをEOF本文だけで待ったfixture誤り。timeoutを延ばさず最終promptまたは全read後の末尾本文を待つfinal-phase-probe6（35573 terminal0）でro/noro×report0/2/100の6対を採取した。全て保存60行/source保持は一致。Nativeはroでも連続file報告を1行へ上書きし、noroでも件数>reportならfile報告・正味30行・ACKを出す。Rootはroで不要なMore、noroで件数報告/ACK欠落。/tmp/rust-vim-global-read-final-phase-probe.jsonへ原観測を保存した。
- 根拠は固定Native fileio.c:filemess/SHM_OVER/SHM_OVERALLとex_cmds.c:global終端msgmore、misc1.c:msgmore。長いglobal readは必ずMoreになるという仮説を棄却した。本物のMore中q/SIGINT/resizeは未検証のまま残す。
- 新Ex回帰の最初のrepeated-read-unit-redはtemporary借用のE0716であり有効redに数えない。binding修正後のrepeated-read-unit-red-fixedはnoroのhistory_output欠落で有効red。連続file報告だけを上書きし、noroの最初のread前背景/最後のfile報告を保持して正味件数付きの場合に既存履歴へ接続した。最初のgreenは編集用置換がtupleへ混入したparse errorであり成功に数えない。修正後green-fixed（46964 terminal0）はro/noro×1/2/30回×report0/2/100の18条件、本文・一度のundo・警告数・ACK/Moreを検証した。現在全8gateと常設PTY18対を検証中。全goal active/PARTIAL、チェックリスト完了はまだ増やさない。

- repeated-read-gates（32391 terminal0）は全8gate、1613Rust/失敗0/ignore0。candidate18（56300 terminal0）と全build完了後の固定binaryによるfinal18（40921 terminal0）はどちらも18対の全phase/24行/cursorが一致した。各対はundo前の可視本文を独立した挿入期待値で確認し、一度のundo後の保存byteを元本文と比較する。元file/端末復元も検証。既存strict15・cache25・通常undo2は回帰runner内で成功し、診断read36/read-filter24/意味102/global969を継続中。新scriptをCIへ追加、元observerへの任意ready待機以外のASTと既存CI行順序を監査する。

- 回帰runner77698は元strict15・cache25・通常undo2・診断read36・read/filter24のUI102対とread/filter意味102・global969を全て元handle terminal0で完走した。final18の40921もterminal0。全8gate32391/1613Rustと合わせ、今回の固定binaryで実端末120対・意味1071条件を検証した。正味件数の旧Ex96条件も全Rust内で成功。最初のfixture/compile/parse誤りは失敗記録のまま残す。
- /tmp/rust-vim-repeated-read-frozen.json・audit.py/.jsonと各PTY archiveへsource676/主要binary3・全観測・元runner metadataを保存。監査はPASSED_REPEATED_READ_COMPONENT_GATES/errors=[]。旧testfile/旧observerのAST・元CI行順序・Core/View/Main・依存・人待ち/既知差異を保持した。Native sourceの既定shortmessとmsgmoreを設計書へ反映し、過去のACK4差の記述を実装済みの表示キャッシュへ更新した。AST parse/bash -n/diff --check成功、hooksPath未設定/有効default hookなし/既存identityを確認し、hooks/configは変更しない。確認済みの連続read項目だけ[x]へ追加する。
- 次はfile readとprint等の混在で、本物のMoreが発生する最小入力を固定Native実端末で確定する。成立を観測する前にページングを仮定せず、More中q/SIGINT/resizeが残りのglobal実行・保存本文・一度のundoへどう作用するかを確認する。今回の既定shortmess/80×24/純粋な連続file read18条件を一般化しない。M3-M5/latest clean clone releaseを含む全goalはactive/PARTIAL、性能/fuzzの新計測とは数えない。

### global read/printの協調ページング（作業中）

- 基点27a7bac、前goal turnは修正commitと全gate/回帰を完了したprogress。read-print-probe4（45217 terminal0）は`:g/^a/read other|p`で本物のMoreを再現した。30行から開始しMoreへqを入力すると、Native保存はnoro53行/ro52行（23/22回read）、Rootは両方60行。Rootはprintをhistoryへ記録せずfile報告を最後にまとめるため、Moreも途中停止も起きない。/tmp/rust-vim-global-read-print-probe.jsonへ全frame/保存/入力を保持。
- Native単独read-print-native12（5362 terminal0）はro/noro×1/2/22/23/24/30回を観測。最後のprintは次のfile報告に上書きされるが、それ以前のfile報告は残る。noro23/ro22回readの後、次のprintの改行で23表示行を超え、本文適用済みの状態で停止する。noro22回は全read後、printを含む23行に正味件数報告を加える時点でMoreとなる。固定fileio.cのmsg_scroll保存/復元とglobal終端msgmoreを根拠に、file/printの実際の出力種別を追跡する。command文字列の判定では分岐しない。
- 新Ex global_read_pagingのread-paging-unit-redは2回read時のprint付きhistory_output欠落で有効red。30回のread数23/22とq後本文/一度のundoも同じテストへ含めた。次はFrameでfile/printの末尾種別とページ開始を持ち、23物理行を超えた出力時点で既存HistoryOutputへ接続する。次のGlobalStepとprint後のEx continuationを保留し、既存More応答で継続/取消する。SPACE後はページ位置を保持して出力を更新し、global終端で正味件数を追加する。本文のTransactionとundo、W10待機、既存純粋read18条件は保つ。混在/幅/resize一般とM3-M5/latest clean clone releaseは未完了のまま検証を続ける。

- read-print-responses4（4424 terminal0）はSPACEで全30read/ACK、Ctrl-Cでqと同じ23/22readで停止することを確認。read-print-delete-native4（79489 terminal0）は`read|p|d`のMore中qで現在の追加1行だけが残り、SPACEで後続deleteと残りのglobalが再開して元30行へ戻ることを確認した。Ex continuationの保留は新Ex2本目へ常設した。
- 初回実装の新Ex1/純粋read18/旧正味96はread-paging-unit-green（90763 terminal0）、応答12条件は41034 terminal0、後続delete4条件は51148 terminal0。初回全8gate36838もterminal0。ただし候補PTY24の94220は4条件（ro/noroの30行×q/Ctrl-C）の中断後表示位置だけが異なりterminal1。全24組の独立保存byte/元file/復元と中断read数は一致した。/tmp/rust-vim-global-read-paging-candidate24.jsonへ保存する。失敗を通過へ書き換えない。
- 表示差はNative top30/cursor15に対してRoot top23/cursor22（noro）で、Ctrl-L後も残る。Native move.cのscroll_cursor_bot/halfwayと既存Viewのinteractive_viewportが持つ遠距離jump規則に対応する。More取消にACK用のhistory_restore_viewportを使うため、その規則を迂回していた。新Viewのmore-quit-viewport-redは同じ30対23の有効red。More取消は元viewportを設定して通常の対話jump規則へ返し、ACKの最小scroll復帰を保持する。more-quit-viewport-green（97714 terminal0）は既存interactive全条件と新1件で成功した。全8gate followupと元24+後続delete4+undo6の34対を再検証する。

- 追加のread-paging-sigint-probe2（3837 terminal1）は、More中へOS SIGINTを直接送信した。Native noroはMoreを表示したままで次のqへ応答し53行を保存したが、Rootはsignal 2で終了（exit=-2）しsavedが作られない。これは今回のCtrl-Cキー入力34対の成功と区別する。/tmp/rust-vim-read-paging-sigint-unexpected.jsonへRootの元raw/exit、/tmp/rust-vim-read-paging-sigint-probe2.jsonへ採取済みNative観測を保存。今回の新34対/8gateの成功へ振り替えず、OS SIGINTの所有と既存signal待機の範囲を切り分ける次の優先残件とする。RootのI/O/signal処理は現componentでは変更していない。

- read-paging-sigint-native4（90961 terminal0）はro/noro×SIGINT後q/SPACEの4Native観測を追加した。OS SIGINT直後はMore画面が残るが、次のqだけでなくSPACEでも残りglobalを再開せず、23/22readで停止しACKなしで本文へ戻る。Ctrl-Cキーを即時注入するだけでは信号直後のMore保持を再現できない。/tmp/rust-vim-read-paging-sigint-native4.jsonへ各phase/保存byteを保存。次のRoot修正は待機中のシグナル所有と次の入力時の中断消費をこの証拠へ合わせ、単純なSIG_IGNやSPACEで全readを再開する挙動で回避しない。

- 最終followup全8gate17688は1616Rust/失敗0/ignore0、最終34対77515は元24の全入力/phase/24行/cursorを保持して後続delete4・undo6も一致。旧UI27726は純粋read18・strict15・cache25・通常undo2・history44の104Main/Native対、read回帰89057は診断read36・read/filter24の60対と意味102/global969の1071条件を全て元handle terminal0で完走。既存undolistの21399は42入力/208全画面と端末復元が一致した。全8gateとこれらは修正後の固定source/binaryで検証し、途中のPTY24失敗は別archiveへ保持する。
- /tmp/rust-vim-read-paging-frozen.json・audit.py/.jsonは旧observerへのcallable応答2行以外のAST、旧interactive_viewport全oracle、既存CI行順序、Core/View/Main本体・依存・人待ち/既知差異を保持した。最終監査はPASSED_GLOBAL_READ_PAGING_COMPONENT_GATES/errors=[]/pending=[]。OS SIGINTのRoot exit=-2とNative4の証拠をresidualsへ明示し、この未修正を成功へ混ぜない。AST parse/bash -n/diff --check成功、hooksPath未設定/有効default hookなし/既存identityを確認。hooks/configは変更しない。新34対をCI登録し、短いキー入力Moreの項目だけ[x]、OS SIGINTは[ ]へ追加した。
- 次の優先項目はMore中のOS SIGINT。Rootの既存readonly_warning.rsとshell.rsのsigaction所有を調査し、Nativeの「信号直後はMoreを保ち、次の入力でglobalを中断」を再現する。W10のINT/QUIT待機とshell子の既存signal境界を保つ。signal 2を無視してSPACEで全readを再開したり、Ctrl-Cキーの成功で置き換えたりしない。残る幅/resize・長い行・その他混在、M3-M5とlatest clean clone releaseを含め全goal active/PARTIAL。

### More待機中のOS SIGINT（作業中）

- 基点553d1b1。前goal turnは協調ページングcommit/全gateを完了したprogress。作業指示/進捗/設計のRoot入力とsignal所有を読み直した。固定Native os_unix.c:catch_sigintはgot_intだけを立て、ui.c:fill_input_bufは次のreadでpacket全体をCtrl-Cへ置き換える。misc1.c:get_keystrokeはUnix interrupt文字をESCへ変換する。INBUFLENは固定buildのJOB_CHANNEL/CLIENTSERVERでは4096。Moreの即時再描画や即時q注入、SIG_IGNでの回避ではない。
- 恒久scripts/pty-more-sigint.pyはro/noro×q/SPACE/Enter/b/x/同packet内複数キーの12対、重複SIGINT2対、undo4対の18組を定義。旧observerへintのsignal応答だけを追加し、既存byte/callable条件・timeout/assertを保持した。more-sigint-pty-red（73592 terminal1）は最初のRootへ実SIGINTを送りexit=-2で有効red。以前の同じ失敗と原因をsourceで確認してから修正する。
- Root InputReaderへMore中だけのMessageSignals guardを所有させ、EngineがMoreへ入った後/離れた後に既存dispositionを保存/復元する。readonly/shellの待機より前に復元し、それぞれの既存signal所有を変えない。handlerはAtomicBoolだけを更新し、pollのEINTRやworker通知では消費しない。次の成功したraw readで4096byte packetを捨て、decoderの既存候補/ready/deadlineも捨ててESCを渡す。通常の1byte入力規則は保つ。pendingがpoll中に立った1byte readでは残り最大4095byteを回収する。
- more-sigint-root-unit（76659）は新2件を含むinterrupt関連14件が成功。sigactionのテストはRust test runnerの別processへ隔離し、重複SIGINTのcoalesce・同じMore内syncでpending保持・2回のMore所有・明示終了/Drop後の元handler呼出しをOSで検証する。もう1件は入力候補/ready/古いdeadline破棄とtermcode設定保持を検証。候補18実端末対30241を検証中で、まだチェックリストを完了にはしない。全goal active/PARTIAL。

- 候補18対30241は全phase/全24行/cursor・部分保存/元file/復元が一致してterminal0。元18条件を保持し、global完了後の境界22/23行4対と静的undolist/後続delete取消4対を加えたexpanded26（26249 terminal0）も全て一致した。
- 全8gate more-sigint-gates（83122 terminal1）は既存filename_paths.rs:584のshell_option_parses_quoted_executable_and_extra_argumentsがNoneとなって失敗。成功へ読み替えず、fileio::process/shellへ失敗時だけの一時診断を入れたfilename-diagnostic（61817 terminal101）で、元の並列設定/timeoutのまま92回目にquoted_expansion_reads_and_removes_its_temporary_outputもNoneを再現。親pid2422026のspawnがraw OS error 26/ExecutableFileBusy/ETXTBSYを返す証拠を/tmp/rust-vim-more-sigint-spawn-diagnostic.logへ採取した。他のNotFound/nonzeroは既存の失敗系テストの想定結果で混同しない。一時診断sourceは/tmpの元byteへ直ちに戻し、process.rs/shell.rsのhash一致を確認した。
- /tmp/rust-vim-executable-fixture-fork-proof.pyは、親が書込み中のO_CLOEXEC script FDを別forkが継承すると、親がcloseしてもexecがETXTBSYとなり、保持child終了後に成功することを確定再現した。別writer processだけがfileを開く構成では、別forkを保持したままでもwriter終了後に同じscriptを実行できる。今回のNoneはbacktick spawn失敗をSkippedへ返す既存仕様であり、productionへretryを加えない。filename_paths内の同じ作り方の3箇所を調べ、scriptのbytesとmode755を同じまま単一writer childへ所有させるfixture helperへ変更した。test本文の全assert/入力/並列設定/timeoutを保持し、シリアライズや閾値緩和で回避しない。既存25件のfocused55269がterminal0。次は同じ100回の診断条件と全gateを再検証する。

- writer分離後の既存25件×100回（92244 terminal0、2500条件）は全件成功。test名/関数順序・全byte入力・既存assert列を元553d1b1へ比較し保持を確認した。fixture準備以外の実装/timeout/並列設定は保持し、production process.rs/shell.rsは元byteと一致。一時診断も削除済み。more-sigint-gates-recheck（82310 terminal0）は全8gate/1618Rust/失敗0/ignore0で成功した。最初の83122/61817の失敗を消さず、原因の証拠と制御再現に基づくfixture修正として別commitへ分ける。

- 新しいW10連携2条件を含む最初のfinal28（20778 terminal1）は、26条件成功後に追加fixtureの保存期待で失敗した。warning-probe2（57288 terminal1）で原観測を保存すると、Native/Rootともundo後のxが適用され、W10待機へ入っていなかった。Native change.cはundo後もb_did_warnを保ち、option.cはreadonlyの再指定でだけその警告済み状態を戻す。これは追加fixtureの前提誤りで、Root SIGINTの有効redではない。/tmp/rust-vim-more-sigint-warning-probe.jsonへ元の全frame/保存を保持する。
- 追加fixtureは`:set ro`→`:read`→実Ctrl-Cへ修正し、既に確定したread中断の本文未適用を独立期待値にした。warning-read2（81095 terminal0）は2条件の全assert/全24行が一致した（subset scriptのstdout件数28は継承した表示であり、実行したのは2条件として数える）。元26条件は保持し、verified28（51049）で全28を検証する。production/Rust sourceとbinaryは変えず、freezeは新scriptだけ更新した。
- 誤ったfixtureがNormalモードのCtrl-Cへ進んだ原観測では、NativeだけにType :qa! ...の終了案内がありRootにはなかった。normal.c:nv_escはoperator/count/register/Visual等を持たないCtrl-C時に変更済みbufferの有無でqa/qa!を選ぶ。これはMore/readonlyの外の別残件として記録し、今回のMore SIGINT成功へ混ぜず、次の独立したNative観測/回帰で扱う。

- 最終verified28（51049 terminal0）は元18+境界4+undolist4を保持し、正しいW10/read連携2を含む全28の全phase/24行/cursor・独立部分保存/元file/端末復元が一致した。誤ったfinal28/20778とwarning-probe2/57288はfixture前提違いとして失敗のまま保持し、成功の証拠に数えない。production/Rust sourceとbinaryは変更せず、最後のscript差分だけfreezeへ更新した。
- 最新全8gate82310は1618Rust/失敗0/ignore0。固定後の旧paging34対9638、UI104対70151、read系60対と意味102/global969の67700、undolist42入力/208画面67192は全て元handle terminal0。新28と合わせMain/Native226対、別undolist描画42入力が成功した。fixture修正後の25×100回/2500実行92244も成功。fixture修正を4947ab8へ分け、product fileioのspawn失敗の仕様やretryは変えていない。
- /tmp/rust-vim-more-sigint-frozen.json・audit.py/.jsonはPASSED_MORE_SIGINT_COMPONENT_GATES/errors=[]/pending=[]。旧observerのint signal分岐以外のAST、旧Root inline test（新guardのdefault field以外）・旧InputState API、filename全byte corpus/関数順序/旧assert列、CI旧行順序とCore/Engine/Ex/View/Tui・依存/人待ち/既知差異を保持する。diagnostic codeがMain binaryに残らないこととproduction fileioの元hashも確認した。新28対をCI登録する。Normal Ctrl-Cの終了案内は明示[ ]で別残件にし、More OS SIGINT項目だけ[x]へ更新した。
- 次は固定Native normal.c:nv_escのno_reason/変更済みbufferによるCtrl-C終了案内を独立観測し、誤ったW10 fixtureが露出した通常Normalの差を直す。別signal文脈・任意幅/resize・長い出力/その他混在、M3-M5/latest clean clone releaseを含む全goalはactive/PARTIALのまま。性能/fuzzの新計測とは数えない。

### 通常Normal Ctrl-Cの終了案内（作業中）

- 基点e51b253、前goal turnはMore SIGINT/fixtureの修正commitと検証を完了したprogress。作業指示/進捗/設計の入力と表示を再読し、Native normal.c:nv_escのno_reasonとanyBufIsChangedを確認。normal-ctrl-c-probe16（20685 terminal0）は通常/変更済みでqa/qa!を出し、count/operator/register/g/r/m/q/@等の待ちでは出さず直前:set noroのechoを保持することを示す。Rootはどちらも消していた。/tmp/rust-vim-normal-ctrl-c-probe.jsonへ原観測を保存。
- context-probe8（34677 terminal0）は通常/silent mappingからのCtrl-Cも案内を出す。一方、raw Ctrl-Cを含む前置きを一括送信したmacro fixtureはNative ui.cのpacket走査でCtrl-C以前が捨てられ、modified準備が成立しなかった。Rootは先行xを適用しており、これは別の物理入力packet優先順の残件として追跡する。Root未実装の:sourceもScript Ctrl-Cの有効なMain比較には数えない。正しいmacroは前置きqaと物理Ctrl-Cを別packetにし、q/Ctrl-L/@aで再生して確認する。
- Native lifetime-probe4（22594 terminal0）は3/30行×変更有無の4条件で、j/k/文字編集後の案内保持、viewport移動/J/dd/Insert/Ctrl-Lでの消去を確定した。EngineのmessageをTyped入力で消す既存仕様は保ち、表示済みセルのキャッシュへ新しい案内を加える。parserの待ち状態、record register、コマンド/検索/IO待ちを区別し、取消時のechoと案内の可否を決める。既存の物理/保存Ctrl-Cの取消・macro記録回数・undoは保つ。
- 新Engine3のnormal-hint-unit-redは通常/生成入力/非active変更bufferの全3件でmessage欠落の有効red。新View1でNative4条件と後続17操作・二重prepareを追加し、同じfooter欠落を検証する。Script入力はEngineのexecute_normal APIとNative nv_escの規則へ合わせ、:source実体の実装へ拡大しない。全goal active/PARTIAL、チェックリスト未完了。

- macro-probe2（96089 terminal0）は前置きqaと物理Ctrl-Cを別packetにし、q/Ctrl-L/@aで再生した正しいfixtureで、変更有無のqa/qa!と保存本文の一致を確認した。生成Ctrl-Cの案内だけがRootで欠落していた。新Engine3/新View1の初回green69134は全件成功。Engine生成入力テストへ後続xの実行も加え、既存の物理割込と異なり生成キーのtailを取り消さないことを確認する。
- 最初の全8gate normal-hint-gates（54682 terminal1）は、旧View stale_readonly_warning_cannot_keep_the_previous_file_report_visibleの空footer期待で失敗した。新しい案内を共通interrupt_inputへ置いたため、Ctrl-Cではない古いreadonly応答の破棄にも案内が出たことをsourceで切り分けた。新interrupt_keyへ案内/取消echoの判断を移し、既存の内部interrupt_inputは元の取消処理へ戻した。旧assertは変更しない。cancellation-regressionとengine-recheck（1022 terminal0）は旧read報告3+新View1/新Engine3が成功した。型付きキー側に移した全gate20914を検証中。

- normal-hint-pty40（40529 terminal1）は最初の36対が全phase一致した後、lifetime-3-FalseのRoot起動待機で停止。起動waitの既存raw連続文字列条件は、空白セルを再出力しない差分描画では成立しない。/tmp/rust-vim-normal-hint-startup-predicate-diagnostic.jsonはraw_first_line_present=false/decoded_first_line="L00 abcdef"/cursor[0,0]を保存する。productは読込完了しており、timeoutを延ばさず新lifetime4条件だけにdecoded rowの起動判定を追加した。旧observerの既定predicate/timeout/assertは保持する。元36対を/tmp/rust-vim-normal-hint-candidate36.jsonへ保存し、元40をscreen-startup40（31125）で再検証する。
- より小さいnormal-ctrl-c-packet-probe2（89952 terminal0、採取完了）は同packetのx/Ctrl-CとiZ/Ctrl-Cで、Native保存が元本文、Root保存がそれぞれbcdef.../Zabcdef...になることを独立に再現した。Native ui.c:fill_input_bufはCtrl-Cより前のpacket内容を落とす。Rootの1byte読込/即実行では先行編集が適用される。この既知の未修正を通常案内の成功へ混ぜず、M2の明示残件とし、次の優先修正でraw reader/decode/入力キューとshell先読み所有を合わせて扱う。

- screen-startup40（31125 terminal1）は全40を採取し、lifetime4のfollowing.15（Insert後の単独ESC）だけがNative空footer/Root INSERT表示で不一致。他のphaseとcursor/保存は一致した。Native getchar.c:3106以降は単独ESCで25ms後に表示だけを仮解除し、その後も設定された全timeoutを待つ。早期のNormal移行や待機延長で隠さず、入力確定と独立した表示を実装する。旧回帰UI94151/read10467/paging51621/Normal68029は全て元handle terminal0、最新1622Rust全8gate20914も成功。これらは新しいESC表示修正前の証拠として区別する。

- ESC表示の最初の--bin指定は0件で証拠外、続く--libは新testのString型誤りでcompile failure。修正後のvalid-red65331は元InputStateで1s対25msのassert failureを確認した。初回green2の遅着Leftはxterm既定がODなのに[Dを使ったfixture誤り、ViewのKey::Leftも存在しないためcompile failureとして保持。既定codeを正し、表示復帰unitは対応済み文字キーで確認したfocused2349はRoot2/View2/build全target成功。
- 最初の遅着矢印PTY12/15082はRoot decoded_eventがklを破棄する未実装を露出した。zero条件のNative/Root両結果はescape-recovery-diagnostic61114で保存し、NativeはINSERT復帰/Rootは空footerのまま。元12条件をscripts/pty-insert-escape-arrow.pyへ全て保持し、明示[ ]の未通過回帰（CI未登録）とする。Ctrl-C案内40の修正とは分け、意味のない待機延長や期待緩和をしない。
- 対応済みAlt端末codeの別12条件を追加した。最初のalt12/97831は対話:setへrawESCを送って取消してしまうfixture誤りでNative保存がcになり失敗。既存pty-mappingと同じ、Native起動時のsetbufvar/Rootのterminal-app-driverへの明示設定へ修正した。共通observerの既存既定経路/timeout/assertを保ち、任意terminal_codes引数だけを加えた。
- normal-hint-preview40（73490 terminal0）は元40/全17後続操作/全24行/cursor/保存/元file/復元が成功。1622Rust全8gate20914と旧回帰4群はESC修正前の証拠と区別し、最終sourceの全8gateと回帰を改めて検証する。遅着矢印未対応、同packet Ctrl-C先行破棄、その他signal/幅/resize/長い出力、M3-M5/latest releaseを含め全goal active/PARTIAL。

- configured-alt12（11697 terminal1）は元12を全採取し、通常10条件は成功、recording2条件のpost/復帰後表示が不一致。Native screen.c:showmodeはINSERT直後へrecording_modeを空白なしで連結するがRootはINSERTだけを優先していた。新Viewの独立期待を追加したrecording-mode-redは有効な欠落assert失敗。Insertとrecordingの併記を修正し、全12の入力/保存期待/phase/assertを保持したまま再検証する。仮表示中のrecording単独表示は両者一致している。
- ESC追加後の中間8gate98477はterminal0（1626Rust/失敗0/ignore0）。その実行後にrecording表示修正を追加したため、最終通過証拠には使わずfinal-gates10708を開始した。新Root3は25msと本timeoutを分離し、遅着code・期限無効化・timeout無効時・中断時を検証する。

- final-gates10708は全8gate/1626Rust/失敗0/ignore0でterminal0。修正後のsource/scripts/manifestとdebug本体・command-screen・terminal-app-driver・release本体の計701fileを/tmp/rust-vim-normal-hint-final-frozen.jsonへ固定した。final-preview12（98040 terminal0）は元12の全画面/cursor/独立保存/元file/復元が一致し、記録中の併記も成功。Native起動時の明示codeと同じcodeをproduction app::runへ渡す既存driverで比較し、実本体の無設定40対と区別する。最終40/旧4群は現在実行中で、観測timeoutでは再起動しない。

- 最終旧UI96039（純粋read18/strict15/cache25/通常undo2/history44の104対）とpaging39922（global paging34/More SIGINT28の62対、別undolist42入力/208画面）は元handle terminal0で完走した。最終40/52の既存phaseは保持し、Core/依存/人待ち/既知差異は変更しない。意味比較のmappingログ0/591を一度完了と読み違えた進捗説明は直ちに訂正した。Native比較は実際のterminal結果だけで計上し、read/global・Normal/mapping・物理mappingの残りを同じhandleで待つ。

- 物理mapping67174は47組の保存byte/端末復元が一致しterminal0。Normal/mapping4270も元handle terminal0で、Normal1288・mapping591の全意味比較が成功した。残るread27713のglobal969も完走するまで待ち、未完了の開始/途中表示を成功へ読み替えない。

- 最終read27713も元handle terminal0で完走した。診断read36/read-filter24の60対と意味read-filter102/global969の1071条件が成功。Normal1288/mapping591と合わせ意味2950条件、旧PTY226+物理mapping47の273対、新40+明示protocol12の52対、別undolist42入力/208画面を区別して記録する。最終コードの8gate1626Rust/失敗0/ignore0と全source/binary701fileのhash一致を再確認した。
- 最終audit.py/.jsonはPASSED_NORMAL_INTERRUPT_HINT_COMPONENT_GATES/errors=[]/pending=[]。任意startup_ready/terminal_codes以外の共通observer ASTと旧timeout/assert、旧CI行順序、旧testfileとRoot inline test、既存のgeneric interrupt_inputを保持する。新40/明示protocol12をCI登録し、名前付き矢印12は元入力/期待/全phaseを保持した未通過回帰でCI未登録。Ctrl-C先行packet破棄と矢印を人待ち/意図的差異へ移さない。hooksPath未設定/default有効hookなし/既存identityを確認し、hooks/configは変更しない。
- /tmp/rust-vim-normal-hint-final-e51b253へ成功/失敗runner metadata/log、新旧の全画面観測、701file固定hashと監査をarchiveする。初回の内部取消誤用/stale readonlyの失敗、startup raw predicateの失敗、ESC表示4差、fixture型/termcode/対話rawESC設定の誤り、記録中2差、未修正矢印を成功へ書き換えず、上の証拠と診断を保つ。次はNative ui.c:1034以降のCtrl-C scan（4096byte read内の最後のinterruptより前を破棄し、後続byteは保持）をRootのdecoder/raw queue・shell/readonlyの先読み所有へ接続する。今回のNormal案内の表示修正とは別の未完了項目として進める。全goal active/PARTIAL、M3-M5と最新clean clone releaseも未達。

### 同packet内のCtrl-C優先（作業中）

- 基点a133601。前goal turnはNormal案内/ESC仮表示をcommitし全gate/最終回帰/監査を通したprogress。作業指示と最新進捗を再読。調査の問いは「物理readのどこでinterrupt以前を破棄し、残りをいつdecodeするか」。Native ui.c:1034以降は最大4096byteを走査して最後のCtrl-C以前を捨てるが、Root InputReader::readは1byteごとに適用するためx/Ctrl-CとiZ/Ctrl-Cの保存本文を変えてしまう。設計のI/O境界に従いRootのraw queue/decode所有を対象とし、Core本文/Engineの取消意味、未実装矢印、M3-M5を同時変更しない。
- 受入条件は元2入力と追加packet前後/複数interrupt/5表現をNative全画面・独立保存byteへ照合し、read-only/shell先読み/More OS SIGINT/設定変更前の未decodeを保つこと。まずNativeの後続byteとgot_intの消費範囲を採取する。通常readを4096へ増やすだけで全bytesを直ちにdecodeすると、同packetの後続:setで規則を変える既存仕様を破るため、rawのまま1byteずつ渡す必要がある。既に保存された誤編集の履歴は自動修復できない。全goal active/PARTIAL。

- Native25（73282 terminal0）は5表現×5packet全て、先行x/iZだけでなく後続x/iY/複数Ctrl-Cも破棄し元本文/qa案内へ戻ることを確定した。ui.cの最後のCtrl-C以後保持は中間状態であり、getchar.c:3031/3577のgot_intがinchar/flush_buffersで残りを捨てる。前turnの次手記述の「後続保持」を最終Engine動作と混同しない。
- Root新1/60条件43072は最初のx対Ctrl-Cで有効red、常設PTY40の92840も元x/Ctrl-CでNative元本文/Root先行x適用の保存byte不一致となりterminal1。元観測を/tmp/rust-vim-raw-interrupt-red.jsonへ保持。4096の先読みとraw deque、割込時のdecoder/ready/timer破棄・typeahead flushを実装したRoot全58件10287は成功、続くraw queue2の67744も成功。Core/Engine取消処理はまだ保持している。
- Native ui_incharは現在modeのCtrl-C開始mappingがある場合だけctrl_c_interruptsをfalseにする例外がある。mapped4（38583）で通常/Insert/Visual/長いprefix mappingを採取し、Nativeはl/Ctrl-Cでb削除、InsertでZQ、Visualでab削除、prefix完了でddとなる。Rootは従来から強制取消していた。通常ケースだけを完了扱いにせず、現在modeのmapping有無をEngineからRootへ渡し、既存mapping機構へ物理Ctrl-Cを渡す例外を追加する。新Engine3を先にredとして実行する。raw packetはNativeと同じread開始時のmodeで走査し、decodeは後続mode/設定変更後まで保留する。I/O/More/global等の実行中割込は既存所有を優先する。

- Engine mapping3のredは全3欠落でterminal101、修正後35491は全3成功。mode/local/unmap/IO優先の4本目も追加した。最初の全8gate25345はclippyで旧MessageSignals::pendingが未使用となりterminal1。新raw queueでもpending信号は4096byteで次のpacketを破棄し、既に保持した入力にも優先して適用する必要があるため、この判定を維持する。警告抑制/削除で隠さず、More SIGINT28を再検証する。

- 再check8gate13104は1633Rust/失敗0/ignore0でterminal0。ただしprefix-missの追加検証で、<C-C>xへ<C-C>jを送るとNativeはqa案内後にjで次行へ移るがRootはjを取消すことを新Engine redとNative/Main probe2（85084）で確定した。Root packetはmappingによりIRQを立てていないため、Engineのliteral Ctrl-C fallbackも内部queueをflushしない必要がある。consume_keyのTyped分岐にも同じinterrupt判定を追加し、既存の非typed Ctrl-Cのtail保持経路へ渡す。新Engine5へ増やし、mapping50の全条件を保ってprefix-miss5も追加する。最終gate/95対と既存回帰で検証する。

- 最初のfinal-gates30753はprefix-missのcursor修正後、続くhint期待で失敗した。NativeはCtrl-Cを即時表示してからjへ進むが、Engineが同じdrain内でjまで処理しmessageを消すため、Rootに描画機会がない。既存のContinueInput経路で物理Ctrl-C案内直後にyieldし、Rootもその案内を描画してから次のeventへ進める。新Engine testは入力/最終cursor/本文/hint assertを保持し、hint表示→ContinueInput要求→続行後cursorという既存非同期APIの順序へ強化したrender-redも同じhint欠落で失敗を確認した。生成Ctrl-Cの既存tailは同期実行を保持し、共通interrupt_inputは変更しない。

- render-final-gates20846は全8gate/1634Rust/失敗0/ignore0でterminal0、704fileを固定した。初回final40（62139）は全40/全画面/cursor/独立保存/復元が一致。mapped-final55（10197 terminal1）はliteral Ctrl-Cの11条件が一致した後、最初のmodifyOtherKeys形式でRootがaBCDEFを保存して失敗した。Nativeはmapped-native5/75604で全5表現をCtrl-Cとしてmappingへ渡す。IRQ scannerが有効なときはdecoder欠落が隠れていたが、mapping例外ではrv-tuiの名前付き表にない4形式がESCと通常文字へ分解される。失敗全画面を/tmp/rust-vim-raw-interrupt-mapped-candidate-failed.jsonへ保持した。
- named codeはfallbackより優先し、named table更新中のpartial codeも失わない必要があるため、InputDecoderへ独立したfallback bindingを持たせ、Rootが5表現を登録する。既存bindの上書きやprofileへ偽のNative名を割り当てる実装は避ける。まずbytewise/一括の新Root testで認識欠落をredにする。旧6群は既に起動した固定binaryのまま完走を待ち、新Main buildを途中で混ぜない。IO62422は旧binaryでterminal0。これらの旧段階の成功をcodec追加後の最終証拠へ転用しない。

- codec-red17393は修飾Ctrl-CがEscへ分解される有効red。fallback実装後の95544は新Root1（5形式×一括/bytewise）/TUI2（named優先・partial中のtable更新保持・削除後復帰・timeout時literal）が成功した。前段704固定binaryの旧6群はhint47889/UI27252/read95008/paging18332/Normal60832/IO62422が全て元handle terminal0、最初のraw40/62139も成功した。最後までMain/command-screen/terminal-app-driver/releaseの元hashを保持し、新旧binaryを同一runnerへ混ぜていない。これらを前段証拠へ保存してから、codec込み全8gateと固定後95対/旧6群を再実行する。

- codec-final-gates85899は全8gate/1637Rust/失敗0/ignore0でterminal0。Fallbackを持つRootだけが5表現を登録し、generic InputDecoderの既存default table/名前付きcodeの優先順を保持する。修正後705source/script/manifest/主要binaryを/tmp/rust-vim-raw-interrupt-verified-frozen.jsonへ固定し、verified40/55と旧6群を開始した。旧literal成功・修飾形式失敗と前段の705未固定結果を最終成功へ混ぜず、元入力/期待/全phaseをそのまま再検証する。

- codec込みverified55/35937は全55を採取し保存/意味とprefix-missは全て一致したが、longerの5条件でNative空footer/Root前の:nmap echo保持だけが不一致となりterminal1。Mapped ddも通常の行変更でcompleted Ex echoを消す必要がある。新Engine6のline-echo-redで独立再現し、execute_normal_commandの行数変更時にcompleted echoを破棄する。元55の入力/期待/全phaseを保持し、再検証する。
- 境界probe3（41484 terminal0、採取）はx4095/4096/Ctrl-CでNative元本文/Root先頭x適用、8191では両者先頭行削除を示した。Nativeは4096のui bufferに加えてgetcharのtypebufへ先読みし、最初のcommand実行前にも再度ui_breakcheckする。Rootの単一raw dequeではこの先読み境界を再現できない。短い40とmapping例外だけで元のCtrl-C優先項目を完了へ変えず、元3入力を恒久未通過回帰へ保持する。次は二層bufferとtypebufの実容量/消費に基づく先読みを調査する。Core undoで先行編集を後から戻す回避はしない。
- codec込みverified6群はhint19242/read77379/paging74507/Normal86419/IO17393が元handle terminal0、UI8121はex-time/Ctrl-CのRoot観測中のbare assert1件でterminal1。他43条件を成功へ振り替えない。元rawと失敗をhistory-failed/unexpectedへ保存した。失敗時rawの末尾はW10で、初期観測はattributes/source比較のどれで落ちたか未記録のため原因は未確定。全assert/timeoutを保つ位相timestamp付き診断10（65878 terminal0）は各0.164〜0.168秒で成功したが、旧1件を修正済み/負荷だけの問題とはしない。行echo修正後の最終UIでも元44全条件を検証し、再発時は位相とterminal属性/sourceを採る。

- echo-final-gates8909はold_line_countの宣言追加が既存readonly preambleを持つ関数に適用されず、参照だけが入りcompile errorとなってterminal1。文字列置換の未確認を修正し、関数先頭への宣言を実sourceで確認してからgateを再実行する。既存assertやwarningは緩和しない。

- echo-final-gates-recheck94491は全8gate/1638Rust/失敗0/ignore0でterminal0。最終706file固定後のshort40/36125とmapped55/44106は元handle terminal0、全95の全phase/24行/cursor/独立保存/元file/復元が一致した。元40と元50+prefix-miss5の入力/期待/timeoutを保ち、5形式全てでIRQを立てないmappingを認識した。Root RawInput descriptor APIは保持し、raw dequeだけを後続:set/Mode変化後まで未decodeで渡す。内部interrupt_inputと旧test/CI順序/依存を保持する。
- 恒久boundary-red88418は4095の最初の条件でNative元本文/Root先頭x適用の保存assertによりterminal1となり、元3入力をscriptへ保持した。full採取のboundary-probe3/41484とともに失敗のままarchiveし、元のCtrl-C優先checkboxは[ ]を維持する。RootにDEFERRED TODOを残した。短い95成功に合わせて要件を狭めたり、undoで先行編集を戻したり、意図的差異/人待ちへ移したりしない。残る先読みを次の優先項目とする。

- 最終6群はhint53543/UI27839/read58644/paging76929/Normal77945/IO32916が全て元handle terminal0。元の全UI44も行echo修正後は成功した。元assert/入力/timeout/並列設定を保ち、最終history-reportだけ/tmpのtrace wrapperでassert例外発生時の行/経過/属性/sourceを記録するように実行したが、例外は発生しなかった。最初のbare assert失敗は消さず、原因UNVERIFIEDとして残す。待機時間を延ばして隠したり、診断10の成功を原因確定に使ったりしない。
- 最終監査/tmp/rust-vim-raw-interrupt-audit.py/.jsonはVERIFIED_SHORT_RAW_INTERRUPTS_WITH_BOUNDARY_PENDING/errors=[]/pending jobs=[]、Rust1638/0fail/0ignore、source/scripts/binary706fileの固定hash一致。旧testfile/Root inline oracle/CI行順序、Engineの共通interrupt_input、Core/Ex/View/依存/人待ち/意図的差異を保持した。新短40とmapped55だけをCI追加する。未通過boundary3と既存矢印12はそれぞれ元条件を保持してCI未登録の未完了回帰とし、元Ctrl-C項目は未完了のまま。DEFERRED marker1件をRoot入力先読みに残し、sweepはmarker1/対応するopen1、変更全fileは最新gate/実端末/AST・文書readbackで根拠を持つ。
- hooksPath未設定/default有効hookなし/既存identityを確認し、hooks/configは変更しない。/tmp/rust-vim-raw-interrupt-final-a133601へ成功/失敗metadata/log/全画面と固定hash・監査をarchiveする。既に保存された誤編集はこの修正で自動復元されない。未公開のlocal commitとして部分実装を残し、全goal active/PARTIALを維持する。
- 次の問いはNativeが最初のcommand適用前にどれだけrawをtypebufへ移し、再度ui_breakcheckするか。固定getchar.cはTYPELEN_INIT=5*(MAXMAPLEN+3)、初期tb_off=MAXMAPLEN+4、incharは残りmaxlen/3だけui_incharへ渡す。offset/lenはdel_typebufやmappingで変わるため単にRootのread上限を増やすだけでは合わない。またui.cはCtrl-C mapping時のctrl_c_interrupts=falseをblocking/100ms超のwait中だけに適用し、return時にtrueへ戻す。これらの実消費/先読みと割込走査時の所有をNative実測で固定し、元95を保った二層bufferへ進める。境界をRoot undoで巻き戻す方式は取らない。残るM3-M5/最新clean clone releaseと性能/fuzzの完了条件は未達。

### ui/typebufの先読み境界

- 基点a5d3983。前goal turnは短packet/mapping例外の実装と95対/全gateをcommitしたprogress。作業指示/進捗を再読しcleanを確認した。次の問いは「4095/4096byteの入力でNativeが最初のx適用前にどれだけUIからtypebufへ移し、追加readをどのIRQ設定で走査するか」。固定Nativeのdebug symbolsを使いinchar/fill_input_bufの出入口とnv_abbrev適用数をGDBで採取する。4096は適用0で元本文、8191は適用済みで空の先頭行になる予測を登録。生bufferを大きくする/先行編集をundoする回避や元95/境界3入力の緩和はしない。Core/Ex/View/依存の変更は除外し、Rootのbuffer所有を対象に進める。全goal active/PARTIAL。

- GDB初回82746は4096のIRQ検出後、flush完了前のqa表示を見て:wqを送り、その入力もflushされて診断runnerがterminal1になった。idle inchar(wait=-1,got_int=0)を確認する診断へ修正した81617は4096/保存元本文/適用0を採取。8191はnv_abbrevの大量breakpointで30秒の診断上限に達しterminal1（Native不正終了とは分類しない）。そのtraceでも最初の3適用と、転送量66→65→65→64→64→63・offset64→67→69→71→72→73を確認した。固定vim.hのMAXMAPLENは50であり、容量265/初期off54/入力固定後off64という実測値と一致する。
- RootはUI raw bufferと未decode typeaheadを分ける。転送上限をNativeの残り空間/3から求め、転送直後のui_breakcheck相当pollを最初のkey適用前に行う。termcode正規化や特殊byteでoffsetがずれないよう、decoderからNative表現幅も渡し、mapping待ちのtyped keyはEngine queueから消費された時点で解放する。元境界scriptを同turnでもredとして実行し、元95と幅/設定更新/割込後の状態を保つ。

- 初回metadata実装のfmtはmatch式の括弧不足で失敗し修正、Root unit86586は新geometry testの二重mutable borrowでcompile failureとなりlocalへ分離した。typeahead-units33594は旧Root全63（新geometry2込み）とTUI幅2が成功。Native幅はNUL/K_SPECIALのescape、legacy UTF-8 atom、named/modifier codeの正規化、fallback Ctrl-C、EOF/期限切れを保持する。Rootのshell/readonly準備にもUI raw残りを引き渡し、mode/設定変更前の未decodeと旧descriptor APIを保持した。

- typeahead-gates62503はMessageSignals::pending未使用のclippyでterminal1。新しいfill_uiでもpending signalがあるreadはUI空き容量に制限せずpacket全体を消費してESCへ置換する境界を維持し、既存method/検証を削除せず接続した。新Root2/TUI2は先行unitで成功済み。次は同一sourceの8gateと実Mainの元境界3/95を検証する。

- 最初の二層candidateは元boundary3/63003と短40/13937・mapped55/54853が全て元handle terminal0。10,000文字の行を使うlarge-probe6/66461は既定状態で削除数0/66/66が一致したが、300文字mapping RHSの実行後はNative0/71/71対Root0/68/68となった。これは転送前のmappingによるtypebuf拡張が固定容量モデルへ反映されていないため。元6観測とsourceは保持し、65/66等の値をテストへ合わせて変更しない。
- Engineへopt-inの論理入力消費/Mapping rewrite/Macro insertの観測を追加する。I/O・Core本文・効果の意味は変えず、RootがNativeのins_typebuf条件から容量/offsetを再現する。観測offの既存callerはpayloadをcloneしない。繰返しmacroはNative挿入cycleを算術でまとめ、count数ぶんの配列やループへ展開しない。初回20680はDiscardGeneratedのsum型推論でcompile failure、usizeへ明示した。新Rootの拡張後71byte/繰返しmacroと新Engineの観測順序を実行検証する。

- observation-units44680はRoot全65（geometry4込み）とEngine観測2が成功。観測はmapping prefix除去→RHS挿入→生成key消費、register key消費→macro挿入→再生の順に出る。大きいcountはvirtual runとして保持する。observation-gates49942は新testのDefault後field代入をclippyが検出してterminal1、initializerへ直しassert/入力は保持した。Native ins_typebufの単回/繰返し挿入・MINIMAL flushをgeometryへ反映し、再gate後に元3/95と拡張後の長い行の削除数を再測定する。

- 拡張後のexpanded-probe9/37504は既定0/66/66、300文字RHS後0/71/71、2文字macroを50回再生後0/71/71の削除数が全て一致した。前段large-probe6の失敗時JSONは同じ診断出力pathを後段で上書きしてしまったため、前段の全raw保持とは扱わない。元6のsource/runner metadata/logの削除数差71対68は保持し、後段9観測のJSONを別archiveへ固定する。
- 再生中のUIをtypebufへ早く移す経路も切り分けた。新macro-refill-red56502のpreconditionはQuantumのregister key/prepare stepを数えず256としたfixture誤り（実254）。再生途中という前提をremaining macroとcursor範囲で確認し、最終300のoracleを保つvalid-red26393はUI満杯前の早い転送で失敗。Rootは生成入力がrunnable/IO待ちの間UIだけを割込走査し、mapping等が入力待ちとなるまで転送しない。ACKは明示的に入力待ちへ戻す。Coreの非同期編集APIは変更せず、Rootの受取り順だけを制御する。

- 最終typeahead-final-gates61458は全8gate/1647Rust/失敗0/ignore0でterminal0。Root新5/TUI幅2/Engine観測2を含む。source/scripts/manifests/主要4binaryの709fileを/tmp/rust-vim-typeahead-final-frozen.jsonへ固定し、境界12・短40・mapped55と旧6群を同じbinaryで開始した。元境界3に、10,000文字行の既定/300文字mapping RHS後/2文字macro50回後×4096/4176/4224の9条件を追加し、元入力/期待を保持したままCIへ1行追加した。先行expanded9の実測も既定0/66/66・拡張後0/71/71で一致する。
- 元handle回収で前段mapped-after-observation15495はterminal143と判明した。logは55対一致まで記録するがwrapper metadataはrunningのまま、child2824321も既に存在しない。終了原因は未確定で、これを成功や現在実行中jobとして数えない。metadata/logを変更せず、回収結果を/tmp/rust-vim-typeahead-session-collections.jsonへ別記する。最終固定後mapped55/77880は元handle terminal0。追加live-macro2はrecording1+replay512の513削除と全post画面が一致しrunner metadata complete/0、ただしcompactionでnumeric handleを取得できなくなったため元handle回収済みとは記さない。source/JSON/log/metadataを保存し、再実行で置き換えない。
- 最終境界12/78980・短40/40205・mapped55/77880は全て元handle terminal0で全107対の全phase/保存/元file/端末復元が一致した。旧hint99対60678/UI104対74091/paging62対とundolist42入力208画面10698/Normal1288・mapping591条件96247/IO4script18534も元handle terminal0。UIは元history44全てを例外時だけ記録する同じtrace wrapperで実行し、例外は発生せずtrace fileも未作成。以前のW10 singletonは原因UNVERIFIEDのまま保持する。read60対+意味1071条件50170の完走待ちに他の成功を流用しない。

- 最終read50170も元handle terminal0で、60PTY対とread/filter102・global969の全状態/保存byteが一致した。全8gate・全107新PTY対・旧6群を同じ709file固定binaryで完走し、再buildや再試行で結果を置き換えていない。監査/tmp/rust-vim-typeahead-audit.py/.jsonで既存testfile/Root inline oracle（新field初期値だけ除外）/元境界3/CI行順序/共通interrupt_input・Core/Ex/View/依存/人待ち/既知差異の保持を検証する。新DEFERRED marker0、旧境界TODOを削除し、Ctrl-C優先checkboxだけ[x]へ更新する。
- 成功/失敗metadata/log/GDB trace/先行6のsourceと削除数差/拡張9の全raw/追加macro/最終全画面・固定hash・監査を/tmp/rust-vim-typeahead-final-a5d3983へarchiveする。元6の失敗全raw JSONは上書きで残っていないことを明記し、再採取を元証拠と扱わない。hooksPath未設定/default有効hookなし/既存identityを確認し、Git config/hooksを変更せずlocal commitする。今回の実測はASCII mapping/macroとcodec幅の記載条件を証明し、任意の特殊register列でNative内部配置が常に等しいという主張へ広げない。
- 次はscripts/pty-insert-escape-arrow.pyの元12条件と入力/assert/timeoutを保ち、名前付きkl等をEngineへ接続する。一般signal・幅/resize/長い出力・M3-M5・最新clean cloneの全release条件は未達であり、全goal active/PARTIALを維持する。
- 最終監査はPASSED_TYPEAHEAD_BOUNDARY_COMPONENT_GATES/errors=[]/pending=[]、Rust1647/0fail/0ignoreと709fileの固定hashが一致。archive123file（commit後manifest更新予定）へ検証資料を保存した。最終9群の元handleを回収済み、追加macro診断だけは上記のnumeric handle欠落を区別した。

### 名前付き矢印の接続（作業中）

- 基点7a85665、前turnは進捗あり（Ctrl-C境界をcommit/全検査成功）。作業指示/最新progressとclean worktreeを確認。調査の問いは「decoderのkl/kr/ku/kdがEngine queueへ渡る境界はどこか」。Root decoded_eventがkb以外を破棄し、Engine Keyにも矢印表現がない。元12条件79289は最初のzero/recoveryでINSERT表示復帰assertによりterminal1。ASCII保存差を最初の予測としたが、実際には移動不要な先頭でもRootがkey eventを生成せず仮表示を解除できない段階で先に落ちた。元入力/期待/timeout/assertは保持する。
- T2としてcoding-explore/debug/plan/implementを使い、矢印をh/j/k/lへdecode時点で置換せず独立Keyでmapping/記録/queueへ渡す。通常/Visual/Operatorはparserでmotionへ、InsertはNative edit.cのins_left/right/up/downとstart_arrow/stop_arrowに従う。移動成立時に挿入のundo/dot単位を区切り、移動失敗時は区切らない。mapping notationとmacro内部3byte表現も既存BSと同じ経路へ接続する。Command-line編集cursor等の不足があれば未完了として追跡し、元12成功だけで全goalを完了にしない。Core本文/保存・generic interrupt・旧oracle/依存/人待ちは変更しない。外部refute/並列agentは使わず、人への質問も作業指示に従い行わない。
- Root unit red93860は4種の最初のklでterminal101、元PTY red79289と合わせて原因を再現した。独立Left/Right/Up/DownをKeyへ追加し、mapping区別・macroの0x80+k+方向記録/再生・normal parser・InsertのNative希望桁と移動成立時の挿入単位切断へ接続した。compile32839/build78895はterminal0。元12候補91722は全phase成功。追加probe18/93486は本文/undo/dot/count/macroの17条件で一致し、command-leftだけpost/ack不一致、観測runnerのterminal0は全条件成功とは扱わない。
- Command-lineが末尾だけのStringだったため、byte cursorとgrapheme境界の左右移動/中間挿入/削除/register挿入・表示cell位置を追加する。既存末尾Backspaceは従来のchar単位を保ち、新cursorを持つ編集に限ってNative単位を比較する。InsertのAlt/Control正規化も、新しい挿入単位の判定より先に行い、Alt文字がundo/dotから漏れる経路を防ぐ。Engine新6の56133は成功。元矢印12scriptは全入力/期待/assertを保ち、既存の明示Alt preview12を上書きしないよう出力path/終了labelだけarrowへ分離した。新25PTYとEx/Viewテストを追加し全gateを実行する。Cmdline上下の履歴呼出しは未検証として残し、左右だけを全矢印機能の完成と扱わない。
- 最初のcandidate-gates75069は既存generated_regressionsのundo mark2件（2iA<CR>B<Esc>u、空bufferの複数open）でterminal1。「insert_recordingがNone」を矢印後の状態と流用したため、count再生時にも挿入単位を切っていた。Native arrow_usedと同じ専用boolへ分離し、enter/新編集/Escapeでresetする。元全31+新6の83303はterminal0となり元assertを保持した。Rootの新testも最初のis_someから4種の正確なKeyとESC分割decodeのassertへ強化した。
- 全8gate再check94190はterminal0。候補25/元12を実端末へ送り、別probeで移動後のoperation markを切り分けた。marks-probe61840はNative ']へ戻ってxでXbcdef、Root Xacdefとなり、'^は双方Xacdef。Native stop_insertは最初のarrow移動前にoperation endを保存し、arrow_used中のEscapeでは上書きしない。Rootも移動前の挿入範囲を確定し、Escapeで'^だけ更新する。新Engine mark testと元25を保った追加mark2（計27）へ固定する。新history-red46113はUpのfollowing.0だけ不一致で、Nativeの直前command呼出し/Downで空へ戻る期待を満たしRootは履歴を呼ばないことを常設scriptへ保持する。historyはCI未登録の未完了回帰とし、このturnの成功数へ混ぜない。
- 候補25/63215は保存付き22条件まで進み、arrow-rhsのecho差とcommand-leftのExエラー差を記録後、alt-after-arrowのNative保存oracleでterminal1。元12/35140は成功。失敗JSONを/tmp/rust-vim-named-arrow-candidate25-failed.jsonへ別保存した。echoはRootのEx :echo自体が未対応であり、左右編集だけの証拠へ混ぜない。支持済み:set report=10を中間編集するfixtureへ修正し、元echo観測は未対応Exのまま残す。Unicodeの途中画面は実行せずESCで取消す。plain ESCaはNativeではEscape→aの別keyで、uは全Xを戻すため元のX残存というoracleが誤りだった。実保存の元本文を期待とし、別に明示meta termcodeを設定した追加1対とEngine testを加えてAlt atom後のundo/dotを検証する。期待をRootの結果に合わせた修正ではなく、Nativeのrawと保存を根拠にする。
- echo-probe4/86274は通常/silent×RHS矢印有無の4観測全てでNative空footer/Root直前nnoremap表示となった。矢印固有の消去で隠さず、enter_insertで完了Ex echoを破棄する。元normal h/j等のecho保持は変更しない。25候補の誤oracle/未対応echoを修正したscriptへoperation marks2と明示Alt atom/そのdot2を追加し計29条件とした。元12の全assertは保持し、CIへその12と新29の2行だけを追加する。前段の候補失敗・history redは成功数へ混ぜず、最終gate83931後に同一binaryで全回帰を固定実行する。
- 最初のfinal-gates83931は全8/1658Rust/0fail/0ignoreでterminal0、714fileを固定した。final12/45724とboundary12/95582は元handle terminal0。final29/95295は保存/元file/復元が全29一致したが最後のalt-atom-dotのfollowing.0だけ、Native空footer/Root直前undoの「1 change; before #2 ...」が残りterminal1。全rawを/tmp/rust-vim-named-arrow-final29-failed.json、旧固定hashをfirst-final-frozenへ保持した。通常履歴reportはcontinuing/Scriptによりconsume_keyで保持されるため、生成dotがInsertへ入る時点でも残る。enter_insertで所有中の通常履歴案内だけを破棄し、readonly report/W10は保持する。既存実行中の全回帰は元binaryのまま完走を待ち、新buildを混ぜない。新Engine meta testにも最終message無しのassertを追加した。
- 最後の履歴案内消去は別target-dir /tmp/rust-vim-named-arrow-unit-targetでEngine新8+既存generated31を実行し、54534 terminal0。Root/command-screen/terminal-app-driver/releaseの元4hashは保持し、実行中の元回帰に新実行ファイルを混ぜていない。修正した2sourceは逆変換した内容をfirst-final-frozenのhashへ厳密照合し、first-source-insert/tests.rsとして旧sourceも保持した。最初の最終候補の失敗やgate結果を後段の成功へ書き換えない。
- 最初の固定binaryでの旧6群はhint52659/UI12759/read88886/paging38332/Normal98682/IO44029が全て元handle terminal0。短40/59358・mapped55/32621・境界12/95582・元矢印12/45724もterminal0で、最後の新29/95295だけ上記footer1差のterminal1である。最後まで主要4binaryの初回hashを保持した。前段metadata/log/全画面/失敗と714hash/旧source2を/tmp/rust-vim-named-arrow-first-7a85665の116fileへ保存してから、本体側のverified-gates39675を開始した。後段の新成功へ初回の旧6群を流用しない。
- verified-gates39675も全8/1658Rust/0fail/0ignoreでterminal0、修正版714fileを再固定してverified12/29・元raw40/mapped55/boundary12・旧6群を開始した。Root/Engine/Ex/View/CIと恒久scriptは以後変更せず、同じ本体で検証する。
- 次のhistory実装に向けたinspected情報: 固定Native optiondefs.h:1299はhistoryのVi既定0/Nocompatible既定50。ex_getln.c:1341以降は初回Upで現在cmdposまでのprefixを保存し、plain Up/Downだけprefix一致を探す。Downで最新の後へ進むと保存prefixへ戻り、元のsuffixまでは戻さない。returncmdの2444付近はnonemptyかつsome_key_typed（searchは例外）で履歴へ追加し、Enter成功だけに限定していない。次turnでは取消・重複・prefix/suffix・searchのdelimiter・history optionをNative実測へ固定し、現1条件だけで履歴全体を完了にしない。
- verified29/40642も同じalt-atom-dot following.0でterminal1。新Engine assertは通るのに実画面が残るため、同じmessage代入の再編集を止め、Rendererを各入力後に通すView redを追加した。別targetのredはmessage=Noneを確認した後、footerが「1 change; before #2 ...」で失敗。MessageCacheが生成dotの同一event内Insert→Normalを見ず、空footerへ古いセルを復元する機構を確定した。Engineへcommand_line_redraw_generationを加えInsert開始時に更新し、MessageCacheがその世代も照合する。画面全体の再描画世代やviewportは流用しない。新View2の81102はterminal0。通常履歴message消去と描画済みセルの無効化の両方が必要である。第二固定hash/source/失敗JSONも別保存した。旧verified回帰は同じ4binaryのまま完走し、本体を混ぜない。
- MessageCacheへの通知を入れたsourceを別targetで本体/全targetまでbuildし28434 terminal0。元の失敗1条件を同じprelude/raw packet/明示Alt termcode/following「.」/全phase・保存assertで実production app loopへ送ったisolated-dot13400はterminal0で全て一致した。これは修正後の直接再現であり、元29の条件を削除したものではない。Rootの通常target4binaryは第二固定hashを保ち、旧回帰へ混在させない。次の本体gateではView新1を含み期待Rust1659となる。
- 第二固定の旧6群もhint35163/UI17940/read57298/paging44271/Normal52349/IO41782が全て元handle terminal0（raw40/7386・mapped55/82045・boundary12/2256・元12/3365も0、新29/40642だけ既述のfooter差で1）。主要4binaryを保った第二資料158fileをsecond-7a85665へ保存した。
- 同じinsert状態の横断確認でraw Ctrl-H/DEL後の挿入単位も検証した。backspace-probe82111はNative Xabcdef対Root Xbcdef（Ctrl-H）、DELの本文は一致。固定edit.c:3990以降は既定backspaceでarrow_used中の削除をstop_arrowより前に拒否する。RootはCtrl-Hを新単位判定から漏らし、DELは拒否でも空の新記録を開始していた。Engine redはCtrl-Hで失敗、guardを正規化後/新記録開始前へ置き両形式を拒否する。元29を保持し本文2/後続dot2を追加した計33条件とする。Native dot2/10124は双方XXabcdef、新Engine9+既存31の7694は成功。Cmdline BSの既存処理とCoreは変更しない。最終cache-final-gates23178を開始し、期待Rust1660（追加View1とEngine1を含む）で再検証する。
- 最終cache-final-gates23178は全8gate/1660Rust/失敗0/ignore0でterminal0。714fileを固定後、元矢印12/58408と新33/79819が元handle terminal0となり、全45対の本文/元file/保存/exit/端末復元・post/ack/following全24行とcursorが一致した。Ctrl-C境界12/2942も0。新33はNormal全方向/Operator/Visual/Insert上下左右、count/undo/dot/operation mark/'^、mappingのLHS/RHSと文字hとの分離、macro記録/再map、コマンド行左右/Unicode中間編集、明示Alt atom後のundo/dot、Ctrl-H/DEL拒否と後続dotを含む。その他旧回帰はまだ完走待ちで、45対だけをもって全goalや矢印historyまで完了とは扱わない。
- 最終固定後の旧短40/10955・mapped55/57068・hint99対86696・UI104対92192・paging/SIGINT62対とundolist42入力208画面15140・IO4script21267は全て元handle terminal0。元history44は今回も全条件成功し、例外trace fileは作られなかったが、前段のW10 singletonの原因は依然UNVERIFIEDのまま保持する。Native/Rootの現在のfooter修正をその旧assertの原因解明と同一視しない。Normal/mapping68934とread/global84018の完走待ち。

- 最終Normal/mapping68934とread/global84018も元handle terminal0。最終11群と全8gateを同じ714file固定の本体で完走し、修正前2段階の旧回帰結果とは区別した。新Root1/Engine9/Ex1/View2を含む1660Rustと45新PTY対を検証済み。既に誤保存された本文は、この修正で自動復元しない。
- 最終監査/tmp/rust-vim-named-arrow-audit.py/.jsonで旧testfile・Root inline test/元矢印12（出力path/label以外）・CI旧行順序・generic interrupt_input/Core/依存/人待ち/意図的差異を保持し、23変更fileの根拠を確認する。新DEFERRED marker1はcmdline historyのopen1と対応する。元checkboxは[ ]を保ち、人の確認待ちや意図的差異へ移さない。
- first-7a85665/second-7a85665の失敗を含む資料に加え、最終metadata/log/全画面・714hash/監査を/tmp/rust-vim-named-arrow-final-7a85665へarchiveする。hooksPath未設定/default有効hookなし/既存identityを確認し、Git config/hooksを保持してlocal commitする。外部送信/履歴書換えは行わない。次は上記Native史料と恒久history redを起点にprefix/取消/重複/設定/searchを検証し、履歴を実装する。全goal active/PARTIALを維持する。
- 最終監査はVERIFIED_ARROW_EDITING_WITH_COMMAND_HISTORY_PENDING/errors=[]/pending jobs=[]、Rust1660/0fail/0ignore・714file固定hash・23変更fileの保持条件が一致した。archive189fileのmanifestを作成し、commit後もHEADとhashを再照合する。

### コマンド行の履歴

- 基点84dd6ce。前turnは進捗あり（矢印基本編集/Native45対/全gateをcommit）。作業指示と現在progress/checklistを再読しcleanを確認。coding-explore/debug/plan/implementのT2として、単一queue/mapping/取消/command cursor/optionをつなぐ履歴を実装する。人への質問・外部refute・agent委譲は行わない。Core本文/保存・旧oracle・共通interrupt_inputを保持する。受入は元1条件とprefix/取消/重複/容量/search/入力源のNative全画面・保存一致、および旧回帰/全gate。
- 元history1の5295はfollowing.0（Up）差でterminal1。Native14/51674は全入力の採取でterminal0、prefix上限/重複の最新化・cursor以前だけのdraft復帰・編集後の不一致時保持・Esc/Ctrl-C取消の記録・history=2/0の切替・searchの反対delimiter変換を確認した。固定ex_getln.cのlookforはLeft/Rightでも保持し、他編集でprefixを捨てるがhiscntは保持する。cmdhist.cはsearchの同一maptick内の新規追加を置換し、既存duplicateを最新へ動かした場合は置換対象としない。option.cはhistoryを0〜10000へclampしエラーを返す。Option更新自体でなく次のgetcmdline時に容量を更新する。これらを新Engine6のredに固定し、一般Ex :echoの実行は要件へ追加しない（元1は履歴へ残る入力文字列として利用する）。
- Engine red6は全6失敗、実装後4918は全6成功。生成ExをTyped履歴へ加えないこと、同じmappingの新規searchの置換とduplicate移動の例外をNative extra4/30304で確認しEngineへ3件追加した。candidate-gates32483は全8gateで成功。恒久1を完全保持しNative14+extra4+control/query/上限/vi reset/Unicode等7の計25を追加したscript初回はsource抽出時のSyntaxError（runnerは即terminal1）で修正、Astを確認したcandidate26-fixed39229は履歴の意味/保存は一致するが5条件の画面差でterminal1。全rawをcandidate26-failedへ別保存する。
- 差は検索wrap案内が未表示、:set hi?のcursorがfooter、負値/上限のerror文言とcursor、&viを50へ戻す点。Native headlessのv:errmsg/&hiを独立採取し、E487: Argument must be positive: hi=-1 / 0、E474: Invalid argument: hi=10001 / 10000を確定した。新Ex3とEngine wrap1は有効red。Native info3/3827はquery/error/wrap全て本文cursorを保ち、通常h/l/j/k後もfooterを保持しCtrl-Lで消すことを示す。専用のtext cursor messageを所有し、MessageCacheへ通知する。set queryは共通経路、history範囲errorと&vi/既定resetは既存set構文へ接続、成功searchとrepeatのwrap方向を報告する。新Engine10+Ex3の25998は成功。恒久scriptは元1と既存25を保ちinfo寿命3を追加して計29対へ強化した。
- information-gates29246は全8/1673Rust/失敗0/ignore0でterminal0。元1+追加28のinformation29/54310は全phase成功。silent query/silent wrap/通常mapping wrap/n反復の独立4観測87355も全画面一致し、通常/silentを問わず今回の案内を表示するNative動作を確認した。元1と28を保ち4を加えて恒久33対へ拡張、CIへ1行だけ追加する。
- source/scripts/manifest/主要4binaryを717fileで固定し、最終history33と既存矢印45/旧Ctrl-C107/旧6群を開始した。設計書の追記anchorを「マッピング」と誤認した最初の編集はassertで止まり設計書は未変更だったが、実際の「コマンドの解析と実行」直前へ履歴の規則を追加した（文書のみ）。Core/共通interrupt_input・Root・既存oracle/依存/人待ちは保持し、以後本体の再buildやscript変更を混ぜず完走させる。
- 待機中に次のsignal残件を独立観測した。Root app.rsのMessageSignals所有がMoreに限られるため、通常Normalの外部SIGINTで生存できない予測を立て、最小ptyケース（:set noro、l、外部SIGINT、j、Ctrl-L）を/tmpの分離ROOTで実行した26168はterminal1。Nativeはexit0で生存/保存/復元、Rootは信号直後exit=-2である。両者の全raw/exit/入力recipeをcommand-history-next-signal.py/.jsonとrunner metadata/logへ保存する。これは現在の履歴/固定717file検証とは別の未修正issueで、旧共通observerのfailure出力pathとも分離した。Root sourceは本turn未変更であり、履歴の成功をもってsignalも修正済みとはしない。次の自動作業用checkboxを[ ]で追加し、人待ち/意図的差異へ移さず、次turnでこの最小条件を恒久化してhandlerの所有/割込消費を修正する。

- 最終12群は全て元handle terminal0。新history33/71977、旧arrow12/74418・arrow33/16724・raw40/53041・mapped55/64952・boundary12/27255・hint66674・UI85961・read83842・paging78483・Normal14228・IO72977を、同じ717file固定の実行ファイルで完走した。元history1の入力/期待/assertのASTを保持し32を追加、旧testfile/Root inline oracle/CI行順序も保持する。新Engine10/Ex3込み1673Rustの全8gateと実端末が根拠であり、前段candidateのエラー/画面差は成功へ書き換えない。
- 監査/tmp/rust-vim-command-history-audit.py/.jsonとarchive command-history-final-84dd6ceへ元失敗/Native単独/新旧全画面・Source717hashを保存する。履歴TODOは削除し、新しいproduction marker0。未修正Normal OS SIGINTはRoot未変更の別checkbox[ ]と分離診断へ残す。以前のW10 assertは今回も再発せずtrace fileは未作成だが原因UNVERIFIEDを維持する。全goal active/PARTIALで、最新cloneでのrelease条件も未達。
- commit前のreviewでNative cmdline_browse_historyのbeep_flush（misc1.c:1074、FLUSH_MINIMAL）を同じqueueの境界規則として確認した。cnoremap Q <Up><Up><Up>Zを空colonで実行する独立probe72473はNative「:set noro」対Root「:set noroZ」でterminal1。旧成功33条件は反復Upを別入力で送り、この生成tailを含んでいなかったため、この差を隠してcommitしない。最初の最終検証一式はfirst-final-84dd6ce/117fileとfirst-final-frozenへ保存した。新Engine境界testはentry!対entryZ!の有効red、容量50の空履歴/Typed tailと容量0の非中断も含む。境界失敗時だけ既存flush_generated_inputを呼び、容量0は継続する42001が成功。元33を保ち生成tail/Typed tail/容量0のNative3を追加した計36へ強化し、checkboxは最終再検証まで[ ]へ戻す。
- boundary-final-gates36943は全8/1674Rust/失敗0/ignore0でterminal0、新Engine11/Ex3を含む。最終history36/53311・旧矢印12/19754+33/80976・Ctrl-C境界12/22853は元handle terminal0。元33を削除せず追加3のmapping tail/Typed tail/容量0も全phase一致した。717fileは再固定後未変更で、残る旧回帰も同じ本体で完走を待つ。
- 次のNormal SIGINTのNative位相は、signal直後にはcursor(1,0)/:set noroを保ち、次のjを捨てて同じcursorでqa案内、Ctrl-Lでfooterを消す。単にOS signalを即時の通常キーへ置換する修正とは異なるため、次turnの入力消費/handler設計でこの全位相を保持する。
- 境界修正後の旧raw40/16885・mapped55/83630・hint99/27390・IO4script38840も元handle terminal0。新36/53311・旧矢印45/19754/80976・境界12/22853に加え、残るUI33475/paging65501/Normal3704/read48125の完走を待つ。一般OS SIGINTの未修正診断はこの成功群へ混ぜない。

- 境界修正後の最終12群が全て元handle terminal0で完走した。history36/53311、arrow12/19754・arrow33/80976・raw40/16885・mapped55/83630・boundary12/22853・hint27390・UI33475・read48125・paging65501・Normal3704・IO38840と、全8gate36943/1674Rustを最終の根拠とする。最初の33成功/境界redはfirst-finalへ別保存し、修正後の36と混ぜない。既存assert/入力/timeout/並列設定を保持し、Root/共通interrupt_input/Core/依存・人待ち/意図的差異を保持した。
- history TODOを削除し本件のproduction marker0、元矢印checkboxを[x]へ更新する。新OS SIGINT残件はRoot未変更の別checkbox[ ]と隔離した診断へ残し、成功に数えない。旧W10観測の原因未確定も保持する。設計書の履歴規則とNative観測を対応づけ、15変更fileの根拠を監査してlocal commitする。全goal active/PARTIALであり、M3-M5と最新cloneでのrelease条件は未達。
- 最終監査はPASSED_COMMAND_HISTORY_COMPONENT_GATES/errors=[]/pending jobs=[]、717固定fileのhash一致・旧oracle/AST保持・15変更fileのscopeを確認した。archive147fileのmanifestを保存し、commit後にHEAD/全hash/clean worktreeを再確認する。Git config/hooksは以前のgoal turnから変更なし、既存identityを利用する。

### 通常対話のOS SIGINT（作業中）

- 基点4868f40、前turnは進捗あり（履歴/全gateをcommit）。作業指示/最新progressとclean worktreeを再確認。coding-explore/debug/plan/implementのT2として「通常NormalでSIGINT後に生存し、次のraw packetを捨ててNativeのCtrl-C位相へ進むか」を解く。最初の恒久12条件は元Normal/l/SIGINT/j/Ctrl-Lを保持し、複数byte/重複signal・C-C mapping例外・Insert/変更済み/Command/Visual/operator/記録中を追加した。まずNative12全状態を採取し、Rootの最初の条件がexit=-2で失敗する予測で実行する。旧observer/timeout/assertは変更せず、unexpected出力は別ROOTへ分離する。
- 現状はMessageSignals::sync(more)がMoreだけでsigactionを所有する。readonly_warning/shellは同期scopeで既存handlerを保存/復元するため、基底guardを維持してもその所有を重ねられる。OS signalはCtrl-C mappingの有無で無効化してはいけないので、keyboardのEvent::Keyへ単に置換せず、Engineへのmappingを迂回する入力中断eventを設計する。Moreの既存ESC応答・単体テストと共通interrupt_inputは保持し、Rootの通常readと合成eventに接続する。外部送信/agent委譲/人への質問は行わず、Native12の結果を根拠に形を確定する。

- 恒久12のred36269はNative12を全採取した後、Root最初Normalがexit=-2でterminal1。Engineの新Event::Interruptを一旦Key(C-C)へ委譲した有効redはmapped Normal本文acdef対abcdefとなった（その前のenum名CommandLine/実名Commandのcompile誤りも保持）。mappingを迂回し既存interrupt_keyへ接続した候補12/76505は全phase一致した。Root新isolated signal test29423はidleの重複signal保持・次packet破棄、未確定ESCのdeadline無効化、runnable macroの中断を成功した（最初のmutable ref不足compileは修正）。共通interrupt_inputは未変更。
- readonly/shell追加3観測99637はreadonly終了後だけ成功し、:!trueのpost画面差でterminal1。observerはfooterのPress ENTERだけへ自動応答するため、row2に出るshell ACKを終えていなかった。shell pipe3/86121は全成功、通常shellへEnterを明示した2条件79443も全画面/保存一致した。失敗資料を保存し、ACK前の通常shell全画面まで修正済みとは扱わない。恒久化はreadonly警告終了後・pipe終了後・通常shell ACK終了後の3条件を追加する。
- 独立large4/3615は4095/4096byteで一致、4097/8192byteはNative本文17byte対Root15/11byteとなりterminal1。通常SIGINTで4096byteの最初のreadだけを捨て、残りxを処理したためである。固定getchar.c got_intのdrainへ合わせ通常signalもrawが空になるまで破棄し、Moreの既存ESC境界を保つ。元12を保持し境界4とhandler復帰3を加え恒久19へ強化、CIへ1行を追加する。最終gate/旧回帰はこれからであり、checkboxは[ ]のまま。

- candidate19/79278は全19対一致。candidate-gates23006はclippyのcollapsible_ifでterminal1となり、二段のifを同じ条件の一段へ直す（warning抑制なし）。追加のcounted Normal macro probe80866はNativeがSIGINT時に新打鍵を待たず取消し、終了案内を出さないのにRootはqa案内を出す差でterminal1。parserのcountを既に消費したmacroの実行状態をidleと区別する必要がある。新Engine redを追加したが、最初のassertが巨大lazy queueへcount()を使い全件走査になったため、元handle12219を実行中として保持し、以後のfixtureはnext().is_some()へ直す。再起動/killはしない。
- macro Engine red12219は全件走査の19.38秒後に元handle terminal101で採取し、期待None対qa案内の有効redを確認した。next()へ直した恒久fixtureを保持し、OS Interrupt時に実行中macroだった場合だけidle終了案内を消す（物理Ctrl-C/保存macro内のC-Cと共通interrupt_inputは保持）。新Engine2のgreenは成功、元19を保持しcounted Normal macroを追加した恒久20へ進む。
- final-gates8266はfmt/clippy成功後、旧prefetched_eof_still_delivers_an_incomplete_character_before_closingの2回目readがfalseでterminal1。同じassert/入力/timeoutを変えず調査し、CLOEXEC writerがfork〜exec間は子に残り、親でdrop済みでも零待機pollがTimeoutを返す機構を/tmpの制御probeで再現した（retained_before_exec=true/eof_after_exec=true）。失敗実行で継承者のfdは未捕捉なので、そのsingletonの所有者はUNVERIFIEDとする。新signal fixtureの独立forkを取り除き、既存MessageSignalsテストの隔離childへ新Reader検証helperを追加し、signal所有/全assertを同じchildで検証する。旧test並列度/EOF assert/信号guardの元assertと復元手順は保持。これは再試行だけではなく新fixtureのprocess構造変更であり、verified-gates9246で全8gateを検証中。期待Rust1676（新Engine2、Root helperは既存1test内）。

- verified-gates9246は全8gate/1676Rust/失敗0/ignore0でterminal0。新Root signal helperは既存の隔離handlerテスト内で全境界を通過し、旧EOF fixtureのassert/timeout/並列設定も保持して成功した。ただし先のsingletonの継承者は未捕捉のため、制御probeの機構と区別した記録を残す。
- coding-reviewで新Eventの消費者を横断し、Startupが物理C-Cだけを設定取消としていた点を発見。新Root integration43102はInterrupt後に後続set icを実行してtrueとなる有効red。既存2パターンへEvent::Interruptを加え、新1testを保持する。旧startup/configのassertは変更しない。これを含む最終gateを再実行し、期待1677Rustと全20PTY/旧回帰を検証する。

- startup-final-gates78288は全8gate/1677Rust/失敗0/ignore0でterminal0。Root integration新1を含み、fmt/clippy・workspace全test/alltarget build/no-default/allfeatures/examples/releaseを通過した。source/scripts/manifest/主要4binaryを720fileで固定し、最終20/27906・history36/57816・arrow12/87369・arrow33/62112・raw40/82550・mapped55/16485・boundary12/69934・hint/7229・UI/25288・read/11964・paging/80757・Normal/37264・IO/69389を開始した。以後の本体/script変更や再buildを混ぜず元handleを完走させる。
- 最終20/27906・arrow12/87369・boundary12/69934は元handle terminal0。新20は元12の入力/期待を保持し、全phase（W10 duringも含む）・全24行/cursor・保存/元file・exit/端末復元、idle signal直後の画面保持/重複signal/4096byte超のdrain/Normal macroの新打鍵前取消が一致した。旧回帰の残りは完走待ち。監査の現時点errors=[]、pendingだけを保持する。
- 固定Native getchar.c:3040以降はgenerated maplenがあるInsert/CommandではESCを選ぶ。今回は手入力12とNormal macroを対象にし、その生成Insert/Command条件、準備worker実行中、他のsignal/wait文脈を未検証残件として分ける。通常shellのACK前echo差を見た初回context3はprotocol修正後の成功へ書き換えず資料に保持する。旧W10 singletonとcandidate EOF singletonの実際の継承者未捕捉もUNVERIFIEDのまま残す。

- 最終history36/57816・arrow33/62112・raw40/82550・mapped55/16485・hint99/7229・UI104/25288・paging/SIGINT62とundolist42入力208画面/80757・IO4script/69389も全て元handle terminal0。新20/27906、元arrow12/87369、境界12/69934と同じ720file固定の本体で完走した。元history44は今回も全成功だが旧W10 singletonの原因特定とは扱わない。残るread11964とNormal37264を待つ。

- 最終Normal1288+mapping591/37264も元handle terminal0。残るread11964はPTY60対とread/filter意味102を通過し、global969条件の後半を実行中。監査用の旧assert保持・新Native元12位相保持・720file hash一致を確認し、本体やoracleを編集せず完走を待つ。

- 最終read11964も元handle terminal0で、PTY60対とread/filter102+global969の意味1071条件を完走した。全13群と全8gateを同じ720file固定の本体で成功したことを最終の根拠とする。候補12/19・初回large4失敗・macro red・startup red・clippy/EOF失敗を最終成功へ上書きせず保存し、元12のNative全位相と既存Root inline/guard/CI旧行を監査する。
- 通常SIGINTのcheckboxを[x]へ更新し、生成Insert/Command（Native getchar.cのmaplen+StateでESCを選ぶ条件）/準備workerと他待機を次の[ ]へ残す。人待ちや意図的差異へは移さない。旧W10とcandidate EOFの未捕捉継承者はUNVERIFIEDのまま記録し、最終成功だけで原因解明とは扱わない。全goal active/PARTIAL、latest clone release/性能/fuzzは未達のまま。

- 最終監査/tmp/rust-vim-interactive-sigint-audit.py/.jsonはPASSED_INTERACTIVE_SIGINT_COMPONENT_GATES/errors=[]/pending=[]。720固定fileの全hash、新20と元12のNative全位相・旧Root inline/guardの元assert/CI順序・共通interrupt_input/Core/依存/人待ち/意図的差異の保持を確認した。11変更fileの根拠をreview済み。Git既存identityとhooksPath未設定/default有効hookなしを確認し、config/hooksを変更せずConventional Commitでlocal commitする。資料は/tmp/rust-vim-interactive-sigint-final-4868f40へ元失敗を含めてarchiveし、commit後にHEAD/hash/cleanを再照合する。


### 生成入力・準備worker中のOS SIGINT（作業中）

- 基点42fb463。前turnは進捗あり（通常SIGINT/全gateをcommit）。作業指示・最新progress/checklistとcleanを再確認。coding-explore/debugで、generated Insert/Commandと準備workerのSIGINTをNative実測から進める。共通observer/旧assert/並列設定を保ち、別ROOTと/tmpの観測を用いる。外部送信/agent委譲/質問は行わない。
- 最初のprobeはOTHER初期化漏れで起動前NameError（first-probe terminal1、観測void）。修正fixtureは:set noro timeoutlen=6000、imap Q Z / imap ZX M、3iAQ、SIGINT/j/C-L。NativeがESCでAAAを残す予測はmissで、valid73226 terminal1。Nativeは信号直後Insertの表示を残してZの部分描画を出し、次jを捨ててAだけを保存した。Rootは信号直後に即時取消し、次jを実行してcursorが次行となった。本文最終は双方Aabcdefだが位相が違うため、単にEscapeへ切り替える修正はしない。getchar.cのgot_int入口とmapping待機中incharの差をGDBで診断する。両者raw/全画面/保存はfirst-probe.jsonへ保持。
- GDB最初のprobeは最適化済みretescをprintfして起動中に停止した観測void（terminal1）。globalsのみの条件付きbreakへ直したgdb-valid23040はterminal0で、SIGINT時State=16/maplen=1/len=1、次readでSELECT c=27(State16/maplen1)、続くSELECT c=3(State1/maplen0)を確認した。tty上の一時Zはgetchar.c:3317以降のedit_putchar/putcmdlineで、本文へ入れない。
- phases4/51844は全rawを採取したterminal1。Insert macroを"apで本文へ取り出すとNativeは3iAQ+ESC+C-C+C-L、Rootは3iAQ+C-C+C-C+j+C-L。Command側のUpをCSI[Aで送った初版は、Root既定xtermのSS3(OA)と異なり長timeout待ちにもなっていたため、元資料を保持しCtrl-P/C-Cへ置き換えたcontrols4/86192で履歴差も有効確認した。生成Exの:set reをNativeは追加せずRootは追加する。
- 新Engine2は両方有効red（記録3iAQ03 03対3iAQ1b03、履歴set re対seed）、修正後72095は新2/旧OS2/履歴11が成功。生成prefix+Insert/Commandの場合だけESCを記録し、remember(false)でtyped履歴を汚さず、生成Exのechoを保持する。共通interrupt_inputは保持する。Rootの生成mapping待機はrunnable生成入力と分けて次のraw readを待つ。隔離guardの既存childへ新helperを加え余分なforkを作らず、86439がhelper/旧guard全assertと本体buildを成功した。View新3も成功。
- 恒久新4のred39145は基点のmain binaryでterminal1。候補4/49123は最終保存/macro/履歴/信号後の全位相が一致したが、post/acknowledgedの一時Zだけが欠けterminal1。元first-probeのNative postを再確認するとAZbcdefで、信号で初めて表示されるという解釈が誤りだった。getchar.cのblocking read前の表示へ合わせ、mapping待機開始時に一時cellを描くAPIへ直し、candidate4-failed.jsonを別保存した。待機timeout後に新打鍵なしでgot_intを処理する境界を独立2条件93396で検証中。本体/fixtureはまだ最終固定していない。

- timeout2/93396は有効red。信号後に新打鍵を送らずmapping timeoutを待つと、Nativeは取消してAを保つがRootはZを実挿入し、その後のjを割込として捨てていた。mapping timerが同じ期限のときだけpending SIGINTを先に消費するRoot分岐を追加し、古い/別timerは信号を消費しないことを既存隔離childの新helperで検証した61854はterminal0。本体buildも成功。元恒久4を保持し、無打鍵timeoutのInsert/Command2を追加した6対を検証する。

- candidate6/49898は元4+timeout2の全6対一致。準備worker独立first56313はNativeのchild未起動/140000byte保持対Rootのchild起動で有効red、外部SIGINTを最初のinput writeで保持して送るshimと両者の全画面/保存を採取した。既存guardのcoalesced AtomicBoolをworkerのNative書出しcheckpointでも消費し、75038の隔離helper（重複信号/子なし/undo0/Interrupt案内）とbuildを成功した。candidate95848は子未起動/全24行/cursor/ACK/保存で一致し、恒久Replace/Write×ro/noroの4対72949も全成功。
- short3/27551はshortを採取後、長い初行全体をstartup oracleに要求してtimeoutした観測void。短い環境変数RV_C/RV_Dでcommandの折返しを避け、見えている先頭cellをstartup_readyで確認したvalid3/5740は、shortと8193byte長行で双方child起動、8192byteのEOLで双方child未起動。ただしshort/長行ではNativeが子終了後got_intを消す一方Rootは次のC-Lを捨てqa!案内を出す有効redになった。Native ex_cmds.c:1215のui_breakcheck/got_int=FALSEへ合わせ、既存の子終了後prefetch境界でOS flagも消費する。元恒久4を保持し、short/EOL8192の単長行・複数行/8193長行を追加した恒久8へ進む。元の長い初行8192条件もstartup_readyを直して保持する。
- 生成側は元6を保持し、ESC/C-CにmappingがあるInsert/Command2と重複SIGINT2を追加した10へ強化する。CIへ新2行だけを加え、旧20/旧gate・旧oracleは保持する。全体の最終固定/全gate/旧回帰は未実行で、該当checkboxは[ ]のまま。

- candidate10/22892とpreparation-candidate8/47334は全18対成功。生成側は元6+ESC/C-C mapping例外2+重複2、準備側は元4+短4境界を全画面/cursor/保存/元file/端末復元まで検証した。shortのcommand長による折返し差は短いRV_C/RV_Dへ分けて信号消費と混同しない。既存の長いcommand4入力も保持する。未確定terminal decoderをSIGINTでどう扱うかも、前turnのunitだけの仮定をNative PTY2/61594で独立確認中。

- decoder2/61594は未確定Insert ESCとNormal CSIで、Nativeは次のpacketまで待つのにRootが即時取消していた有効red。前turnのhelperにはNative未実測の即時取消仮定があったため、has_readyと未確定decoderを分け、該当full timeoutでだけ新打鍵なしの取消を行い、Insert ESCの仮表示はSIGINT時に復帰させる。旧helperの正のassertを残したまま、その前へ「read false/keyなし/signal保持/期限保持」の負のassertと次packetを加え、即時取消という誤った順序をNativeへ直した29091は成功。元10を保持しdecoderの次packet2/timeout2、Unicode prefix2、Commandのmacro記録1へ拡張した17を検証中。

- candidate17/44963は最初の16条件の位相が一致したが、Command記録のNative期待値へC-Cを入れ忘れたためterminal1。実際はNativeもCommand取消後にESC→C-Cを記録し、RootだけESC1個だった。ログへ両者を保存したが、期待assertがJSON保存より前で最後のrow rawを保存できていなかったことも記録し、以後は全rowを書いてからassertする。新Engine第3testでESC対ESC03の有効redを確認し、生成CommandでもNormal flushのC-C記録を足した39487は新3/旧OS2/履歴11とbuildで成功。元17を保持しC-A接頭辞のInsert/CommandとTab接頭辞のCommandを加えた20対を検証中。

- candidate20/16263はmacro記録・Unicode/C-A/Tab・信号後の全位相が一致したが、同じpacketのiA ESCでのpost/acknowledgedだけNative INSERT/cursor1対Root仮解除/cursor0となりterminal1。decoder-gdb86694はadvance=1/no_mapping=0/maplen0で25ms仮表示を通ること、redraw-gdb63396はその直後のgetchar.c:3298 update_screen/setcursor経路を通ってから6000ms待機することを確認し、本文変更の未描画が仮表示を上書きする機構を確定した。単なるsignal条件や25ms値の変更では直さない。
- Nativeのtypebuf slice開始時のbuffer ID/本文versionと現在をInputStateで比べ、同じslice内の変更後は仮解除を抑える。新Root2の74544は同packet変更で25ms対6sの有効redと別packetの25ms成功、修正後45972でRoot lib全体と本体buildを検証中。既存の単独ESC/矢印/明示Altのassertは保持する。元20を保持し、無変更i ESCと編集後に別packetでESCを送る2を追加した22へ進む。まだ最終全gate/固定/旧回帰は未実行。

- candidate22/38010は本文/記録/履歴・同slice変更ESCのpostを含む元20が一致したが、追加の無変更i ESC/別packet ESC後のsignal位相2でterminal1。Nativeは仮表示をSIGINTで復帰させず保持していた。元iA ESCのINSERTは信号で復帰したのではなく、上記本文再描画ですでに復帰していたため、当初のpending SIGINT→set_insert_escape_preview(false)分岐は誤りだった。これを除去し、仮表示の保持と本文再描画の条件を分けて再検証する。元22は削除せず全assertを保持する。preparation-rechecked8/39008は全8対成功。

- 仮表示をsignalで復帰させる誤った分岐を外したretained22/23722は元22全条件が成功し、無変更/同slice編集/別packet ESCとdeadlineを区別できた。coding-reviewで、mapping接頭辞の続きがすでにraw側にある場合に早すぎる一時描画を挟む点も見つけ、新Root1/12297を有効red（ContinueInput対Key X）へ固定した。可能な入力を先に読み、実際に待つ場合だけmapping仮表示を有効にする位置へ移す。これは元22や旧assertを削る修正ではなく、不要な中間描画を防ぐプロトコル境界である。期待Rust1686（基点1677+Engine3+View3+Root3）。

- final-gates34164は全8gate/1686Rust/失敗0/ignore0でterminal0。Root70の最終green69408（前段45972の69へ新1追加）を含む。Native mapping suffix先取の正のtestも成功した。C supportも含めた全source/scripts/manifest/主要4binaryを固定し、新22/準備8・旧interactive20/history36/arrow45/raw40/mapped55/boundary12と旧6群を最終実行する。以後の本体/script/C変更・再buildを混ぜず、元handleを完走させる。

- 最終固定はC supportを含む731file。新22/17996・準備8/8724、旧interactive20/93104・history36/25278・arrow12/18669+33/86876・boundary12/18916・IO4script95943は元handle terminal0。raw40/7290・mapped55/20236・hint99/2889も完走した。元4のNative位相、旧Root/InputState/guard/preparationのassertとCI旧行を監査しerrors=[]、Main/target環境も固定したworkspace pathと一致。残るUI57542/read13445/paging63334/Normal28003を同じ本体で待つ。

- 最終UI104/57542・paging/SIGINT62とundolist42入力208画面/63334・Normal1288+mapping591/28003も元handle terminal0。残るread13445はPTY60対とread/filter意味102を通過しglobal969の後半を実行中。旧W10/EOF singletonは今回の成功で原因確定扱いにしない。既存identity/hooksPath未設定/default有効hookなしを再確認し、config/hooksを変更せずlocal commitする準備を進める。

- 最終read13445も元handle terminal0で、全15群と全8gateを731固定fileの同一本体で完走した。最終監査はPASSED_GENERATED_AND_PREPARATION_SIGINT_COMPONENT_GATES/errors=[]/pending=[]。Native元4位相、旧Rootの正assert/追加したdecoder負assertとpacket境界、InputState/guard/preparationの旧assert、共通interrupt_input/Core/旧corpus/CI順序・依存/人待ちを保持した。新Root3/Engine3/View3が根拠で、途中の予測missやfixture不備/未保存raw/候補差を成功へ書き換えない。
- 最終固定の待機中に別のM3残件を独立観測したnext-long-command68556はterminal1。80×24で:set+80空白+report=2を未確定入力すると、Nativeはrow22/23へ折り返しcursor13/23、Rootはrow23の先頭だけでcursor79/23。両者ともC-C/C-L後の保存/元file/exit/端末復元は成功している。SIGINTやC shimを使わない別観測であり、生成/準備の成功へ混ぜず、全raw/recipeを/tmp/rust-vim-generated-sigint-next-long-command.py/.jsonとrunner metadata/logへ保存した。M3の[ ]として残し、次に恒久化して同packet/Unicode/履歴/実行・取消/width/resizeを調べる。人待ち/意図的差異へは移さない。
- 生成/準備SIGINTのcheckboxを[x]へ更新し、16変更fileをreview済み。初回red/GDB/短write/期待漏れ/仮表示訂正の資料と最終一式を/tmp/rust-vim-generated-sigint-final-42fb463へarchiveする。既存identity/hooksPath未設定/default有効hookなしを確認し、config/hooksは変更せずlocal commitする。全goal active/PARTIALで、latest clone releaseは未達。commit後にHEAD/hash/cleanを再照合する。

### 長いExコマンド行の折返し（作業中）

- 基点d1776f3。前turnは進捗あり（生成/準備SIGINTと全gateをcommit）。作業指示・最新progress/checklistとcleanを再確認。coding-explore/debug/planで、長いコマンド行の表示・本文screenの一時scroll・cursor・編集/履歴・実行/取消・width/resizeをNativeへ合わせる。Core本文/保存・旧oracle/依存・人待ちを保ち、外部送信/agent委譲/質問は行わない。
- 元:set+80空白+report=2を恒久1条件へ移したoriginal-red51046はpost/acknowledged差でterminal1（保存/元file/取消/復元のassertを保持）。Native12/21924は全採取してterminal0。幅80の79/80/81/93/159/160cellで、末尾cursorのため正確な80/160でも空の最終行を予約する。折返した分だけ本文screenを上へscrollし、削除で短くしても開始行は維持（86→76ならcursor76/22、次入力77/22）。Leftでも開始行維持。取消と成功した:setは画面を復旧して長い完了echoを残さず、長い行のerrorはACKへ進む。全角は末尾に置けない場合の>を数え、結合文字は1cell。CommandLineEcho::putの幅外cell破棄とView最終行固定が現原因である。
- 基本18対unicode18/21446は全画面/cursor/実行/取消/保存/元file/復元が一致しterminal0。最初の追加6対92691は全採取してterminal1。全角BS/結合文字BS/先頭結合文字は一致したが、画面超過はRootの処理途中を固定0.2秒で採取していた。完了cursor/先頭cellを待つ追加fixtureへ直す（元の観測は保存）。履歴fixtureは同packetのCtrl-Cで前置入力全体を捨てており、履歴seedにならないことも記録する。長いdraftを実際に入力した後、別packetで取消/再入/履歴へ進むfixtureを追加する。
- Engineの先頭結合文字/BS2とExのE5181は有効red後green。Exは完全な元引数をE518へ含めるNativeのzzz/zzz=1/nozzz?/invzzz/zzz&をheadlessでも照合した。View画面超過1はcursor32等ではなく右下79/23と最終空cellを期待する有効red後green。silent1も有効red後greenで、非表示のcursorだけを幅で循環させ、本文scrollと区別する。Engine6/View7/Ex1の個別テストとmain buildは成功。まだ全gate/最終固定/旧回帰を実行していないためcheckboxは[ ]のまま。
- width/resize専用の画面再生exampleを追加。既存command-screen/旧observerは変更しない。初回build74038は使用中vt100にscreen_mutが無くcompile failure（観測void）。ローカル依存のParser::set_sizeを確認しbuild2はterminal0。resizeのbyte offsetと各寸法でログを再生してNative7条件を観測する。

- 追加6対candidate2/29553は全条件terminal0。元18を保持して恒久scriptへ追加した。画面超過はcursor/先頭cellの完了待ちで処理途中と区別し、履歴は取消前draftを別phaseで入力して検証する。silentの後続2/Enter/C-Lも全画面一致した。
- Nativeの幅20/40/120・広げる/狭める・短縮後のresize・高さ12/30の7条件51773はterminal0。恒久resize初回10998はRootのANSIを挟む本文出力に生raw連続文字を要求したfixture不備でstartup timeout（void、unexpectedを別保存）。画面上の同じabcdefを要求するpredicateへ直した37333は全7を採取しterminal1、wider/shrink-then-resize2だけsnapshot差、その他5と保存/復元は一致した。Engine resize1も開始行2対期待1の有効redを確認し、resize時に旧peakをリセットする修正後38766は7全件成功。CI旧行を保ち新script2行だけ追加した。次に全8gateと1701Rustを予測し、同一本体で新31対と既存15群を確認する。
- 全8gate2/29966は1701Rust/失敗0/ignore0でterminal0、初回83158はclippyのcollapsible_else_if1件で停止し構造を直した。738file固定で31対+旧15群を起動したが、追加混在output3の25560はprint一致/read・未知command診断差でterminal1。長いreadでは完了前の「読み込み中」を誤ってACKへ昇格していた新実装の欠陥であり、31対だけで完了とは扱わない。readのNative本文cache差とE492対parser日本語診断も別に記録した。Native first3は/tmpへコピーした際observer相対path不備で起動前void、valid6231は3採取terminal0。
- 最初のEngine read testはhandler未設定でEffectが無くfixture不備（red void）。実際にopen_fileを発行するhandlerへ直したvalid-redは、ACKがmessageをNoneへ消す有効red。pending_load/save/shell/readonly/Ex継続中は一時messageをACKへ昇格しない修正後43116はEngine8全成功。これにより最初の738固定は候補1へ降格し、元jobを止めず完走してから再build/再固定する。未達checkboxはまだ[ ]。
- 候補1IO/73856はshell入力/pipeを成功したが、filter44のnoro write/partialでRootとNative各1の観測assertが失敗しterminal1（元44/corpus/assertは保持）。例外時のraw/exitのみでは行番号が無く原因未確定で、初回JSONを/tmp/rust-vim-command-wrap-io-first-*へ保存した。例外の行番号/post/ACK/属性/trace呼出を捕捉する外部wrapperで診断44/52757を実行する。単なる再実行成功で原因確定・修正済みとは扱わない。旧W10/EOF singletonもUNVERIFIEDのまま。
- 長い未知commandのE492も新Ex2の有効redへ固定した。Native source ex_docmd.c:2018のE492/append_commandとheadlessのzzz/zzz foo/末尾空白/先頭空白を確認。純粋parserのoffset診断を保ち、Executor境界だけNative E492へ変換する。TypedのEnterはNative UIと同じ先頭の空白/Tabを除いて実行し、元の入力/履歴/echoは保持する。長いprint/read/未知command3を元24へ追加し、保存の独立期待値も全対で要求する。初回1701gateはここまでを含めないため、全job完走後に1704Rustの全8gateから再固定する。
- filter診断44/52757は元44全件terminal0で例外traceは生成されなかった。初回2例のassert位置は未捕捉のためUNVERIFIEDを保持。閾値/待機時間/assert/並列設定を変更せず、次の新source全回帰でも例外wrapperから同じ44を実行して失敗があれば即時診断資料を残す。
- 短いE518/E492のNative2/51091も採取し、両方ともfooterへ診断を出して本文cursor0/0を保持することを確認した。新output corpusへ追加する。画面超過後にLeft100でcursor61/23へ戻るNative1/18422では右下の空cellを維持していた。Viewの新1は80x対期待79xの有効red後93190で8全件green。右下予約をcursorが画面内へ戻った場合にも適用し、論理tail2000字を保持する。元extra6を残しcap-leftを足した7へ増やした。最終予測は1705Rust・通常30対+resize7対で、元の全assert/fixtureは削除していない。
- 候補1の残りread54848/Normal59970も元handle terminal0で完走し、旧15群のうちIO1以外は全成功、5固定binaryのhashも維持した。以後の再buildに旧jobを混ぜていない。
- pending IOだけを直したoutput-fixed3/17720はprint/E492一致、readはcursor一致だが本文2/3行とfooterが不一致のterminal1。2回目の差なので再試行せず、既存screen_cacheのPending/Activeによる部分read再描画を診断した。長いcmdlineのscrollがその入口へ渡っていなかったこと、通常のnoro readではreport生成も抑えていたことが原因である。最初の候補JSONの出力先を再使用して上書きした点も記録する（初回のraw全体は未保存。toolの差分出力とrunner logは残る）。以後は各候補に別JSONを用いる。
- View read-cache新1は有効red。折返し前の本文snapshot/scrollとread成功の変更範囲を既存Pendingへ渡し、wrapped readだけNativeの結果messageを本文cursor付きで出す。本文Coreは正しい全4行のまま、表示上はNativeのabcdef/unused/last/~をCtrl-Lまで保持する。27475で新View9/main build成功、output-cache-fixed3/49395は全3対terminal0。snapshotはscroll/本文version/geometry/viewportが変わったときだけ取り直す。1文字ごとにprepare/renderする新testでも25425は成功。ここまでの全変更を含め、最終1706Rustの全8gateへ進む。
- 最終全8gate69233は1706Rust/失敗0/ignore0でterminal0。全examplesの実行binaryも含め1004file（binary271）へ固定を広げた。freeze準備77146がnumeric sessionを返した時点で依存する旧6群を先に起動してしまい、wrapper未作成で6群がexit2となった（起動前void）。元metadata/logを保持し、77146を元handle terminal0まで回収してwrapper作成を確認した後、6群を別label -validで実行する。新30/resize7と旧入力9群の11jobは同じ固定binaryで続行する。これは内容の再試行/閾値緩和ではなく、オーケストレーションの依存待ち漏れである。
- 最終2の通常30/41704・resize7/70880・生成22/96440・準備8/17851・interactive20/53404・矢印12/54133・境界12/10480は元handle terminal0。通常30には元1/境界6/編集2/成功1/query・E518長さ別6/全角・結合2/追加7/短診断2/print・read・E492長3をすべて含む。保存/元file/exit/復元/全phase/全行/cursorも一致した。予備監査34388はerrors=[]、1706Rust/8gate/1004hash/元Native位相/共通interrupt/Core/旧assert/旧CI順序を確認し、残る7群だけpendingのPARTIAL（pendingがあるため監査自体のexit1は想定どおり）。最終IO-validは元44障害注入を含めstartup11まで成功している。例外traceは発生せず、初回2観測の原因は未確定のまま残す。
- 作業指示違反の記録: 補助headlessのE518/E492確認2回で-i NONEを付け忘れ、~/.viminfoを意図せず更新した。内容は読まず、statのmtime UTC 2026-11-10T16:21:24.123936で該当する更新を確認した。元内容を取得していないため復元しておらず、追加変更も行わない。ユーザーへ謝罪と現状を報告した。PTY oracleは従来から-i NONEを指定しており、この補助確認と区別する。以後の補助headlessも必ず-i NONEを指定する。外部送信/認証情報読出し/remote/agent委譲は行っていない。これは成功した検証で相殺せず、この記録を保持する。
- 最終2の履歴36/54290・矢印33/50027・raw40/45287・mapped55/52063・hint99/84550・IO4script/67095も元handle terminal0。UI/paging/Normalもmetadataは完走成功となり、残るread/globalのみ実行中。Git identity既存値/hooksPath未設定/有効hookなし、RV_BIN/CARGO_TARGET_DIR未指定を確認した。
- reviewで、全角markerを既存の表示済みcellへ上書きする際に、末尾追加のfast pathがcell列の整列を崩しうる点を見つけた。元jobを完走するまではsourceを変えず、その後にprivate echoの重複/重なりを検証する。検証前にこの候補を完了とは扱わない。
- 候補2の全17群・8gateは1706Rust/失敗0/ignore0、1004hashで完走し、98417の監査はPASSED_COMMAND_LINE_WRAP_COMPONENT_GATES/errors=[]/pending=[]。その時点のauditをcandidate2-auditへ別保存した。ただし追加review境界を確認するまでcheckboxは閉じない。
- private echoの既存cell0..100を79列目から界Yで上書きする新1は26242で有効red（整列/非重複の不変条件が破れる）。marker追加直後だけ必要な場合に整列し、続くglyphのfast pathが正しく重なりを除去できるよう4行を足した。最終56333ではこの新1のgreenと1707Rust/全8gateから再固定する。以前の成功を最後の4行変更の検証へ流用せず、新37/旧15群も同一本体で確認する。
- 最終第三56333は全8gate/1707Rust/失敗0/ignore0でterminal0。93924のfreezeを元handle terminal0で回収してから、1004file/271binary固定の新37・旧15群を起動した。準備依存の待ち漏れは繰り返していない。新30とresize7、元44障害注入を含むIOは成功のmetadataとなり、元handleを回収する。commit.gpgsign/hooksPathは未設定で、hook/config/署名鍵に変更を加えていない。
- 最終第三UI62618はhistory44のex-number[]/[3]/ex-file[]でsource保持assertが失敗してterminal1。既設の例外wrapperが3件ともline127を捕捉し、original=abcdef\nnext\n対source=def\nnext\n、ISIG付きW10待機中を記録した。preludeはxxx:w<CR>:set ro<CR>で、0.2秒後のoriginal採取時には前置saveが未完了だったことが明らかになった。元44/入力/assert/閾値/並列を変えず、初回raw/JSON/traceをfinal3-history-*へ別保存した。単に再実行成功とは扱わず、前置保存と観測開始の境界を時系列/遅延注入で診断する。残るread/Normalも元handleを止めず完走する。checkboxは[ ]のまま。
- 残るread44031/Normal86594も元handle terminal0。全Runtime/Rust/271binaryは第三の固定のまま。新しい制御shimで、前置saveのdef\nnext\nを書出す直前だけ400ms遅延させたhistory-delay-redは旧observerのline127を確実に再現（RootPID3553947、.tmp書出しのbegin/end差400ms）。Native/Rootとも正しい前置sourceを待つ実験green10034では全during/post/ACK行/cursor/保存/元file/復元が一致した。今回の3件はこの前置save完了競合で説明できる。旧W10 singletonの実原因は当時の原本データが無いため遡って確定扱いにせず、初回filter2観測も未確定を保つ。
- 旧history44へ事前条件だけを追加: :wを含む前置2形式の操作結果sourceを独立に計算し、既存wait（10秒）の中で完全一致を要求してから元のoriginal採取へ進む。元pump(.2)、全44入力/既存assert/0.8・2.5秒/並列設定は保持する。固定時間を延ばす変更ではない。追加C supportでNative/Root各1の400ms遅延を恒久化し、元44の後に全画面を含む新2を検証する。先の失敗JSON/traceは別保存済み。Rust本体は変更せず、現在sourceの全8gateとUI104+新2を確認し、他16群で使った第三binaryのhash同一性を再照合する。
- 第四22252は現sourceで全8gate/1707Rust/失敗0/ignore0のterminal0。87967の再固定は1005fileで、第三の1004fileとの差はhistory scriptだけ、全Runtime/Rust/271binaryは同一hashと確認した。従って他16群の元結果は同一入力・同一本体の検証として保持する。新C supportだけを固定集合へ追加し、UI104+遅延注入2の43385を実行中。元history44は入力/期待/assert/閾値をそのまま保ち、事前条件blockを取り除けばbaseline全文がprefix一致することを確認した。現在はこの1jobのみを待ち、まだcheckboxは[ ]。
- 第四UI43385は元104条件と追加の遅延注入2がterminal0。39190の最終監査はPASSED_COMMAND_LINE_WRAP_COMPONENT_GATES/errors=[]/pending=[]、1707Rust/8gate/1005hashを確認した。最後のRust変更から271binaryを保持し、元の全17群を完走。事前条件の追加と新2以外の旧history44全文/全assert/入力/時間閾値も監査した。21変更fileの根拠をreviewし、折返しcheckboxを[x]へ更新した。旧filter2観測/W10/EOFの未確定記録、補助headlessの~/.viminfo更新違反・未復元記録は残す。人待ち/意図的差異へ新たに移していない。
- 最終一式を/tmp/rust-vim-command-wrap-final-d1776f3へ元失敗を含めてarchiveし、各copyのSHAを検証する。既存identity・hooks/signing未設定・有効hookなしを再確認済みで、config/hooksを変えずConventional Commitをlocalに作る。全goalはactive/PARTIAL、M3-M5/latest clean clone releaseと性能/fuzzの新計測は未達。commit後にHEAD/clean/hash/全metadataを再照合する。

### Enter待ち中の表示済み画面とresize（作業中）

- 基点81bf3c3。前turnは進捗あり（長いEx入力の実装/1707Rust/Native37/旧15群をcommit）。作業指示・progress先頭末尾・checklistとcleanを再確認し、coding-debugで次の長い出力/幅・resizeをNative実測から進める。既存のcore/旧oracle/assert/閾値/並列/人待ちと未確定記録を保ち、外部送信/質問/agent委譲は行わない。補助headlessは使わず全Nativeを-i NONEで起動する。
- first6/38618は全採取してterminal1。長いreport?/E518のEnter待ちで幅80→40/120は一致したが、高さ24→12の2条件はNativeが画面を切り取りcursor39/11のみを移し、Rootが診断をrow9/ACKを10へ描き直す差がある。more4/31434も全採取terminal1で、長いASCII診断の幅変更・高さ拡大/縮小後再拡大もNativeは表示済みセルを保つ。source message.c:1348のwait_return終了後のshell_resized経路を確認した。
- View新2は元候補で1有効red/新出力同文の置換1green。HistoryOutputの表示identity（内容更新ごとに新しいRc、resizeでは保持）とRendererのEnter待ち画面を接続し、表示済みセルのclip・新領域の空cell・cursorの永続clipを実装する。初期描画/新しい出力/More中は通常の描画へ戻す。Engineの論理行の再折返しは保持する。単体green/build後candidate6/64855・candidate4/34750は全10対terminal0。
- 全角のwide1/46611は初期画面は一致するが幅41/復帰後で1文字欠落の有効red。ANSI rawではRootが切り取られた最終列の全角を再出力して次行へ折り返していた。TUI新1でもvt100の物理clipに対する再描画の不一致を有効redへ固定した。Frameへresize時の物理画面保持hintを渡し、TUIはそのresizeでcellを出さずcursorだけを更新する。Enter待ち解除時は全描画へ戻す。TUI新1 green、同寸法の連続renderではhintを変えないようにした。現在は全角奇/偶幅2をMainで確認中、次に元10を保った全角/結合文字込み13を恒久化して全gateを実行する。まだ出力resize項目は未完了で、全goal active/PARTIAL。
- 全角奇幅28423/偶幅39088も修正後terminal0。TUIのresize経路は保存済みFrameのcellを再出力せず、物理cursorだけを更新する。Enter待ちから離れたFrameでは全描画を要求し、欠けた全角の後半も通常本文へ正しく復帰する。新TUI1はこのvt100遷移と全描画との差を独立に検証した。元6+4を削らず全角奇/偶2・結合1を追加した恒久13の50627は全対terminal0。CI旧順を保ち1行だけ追加した。次は新View2/TUI1込み1710Rust/全8gateと、同一本体で新13・前回37・旧15群を検証する。通常More中とstateを持たないrenderは変更しない。
- 全gate初回31733はTUIの同じboolean式に対するclippy nonminimal_bool2診断で停止し、式を等価に簡約した。gates2/6767は1710Rust/失敗0/ignore0で全8gate成功。reviewで同じ原因（表示内容を更新したのに旧画面を保持する）を他の更新点にも検索し、append/read更新/ambiwidthと同様、割込promptへの変更でも表示identityを更新する1行を加えた。この1行を含む最終全8gateを再確認してから固定する。旧共通interrupt_input/Root handler/旧corpusは変更しない。
- 最終全8gate87198は1710Rust/失敗0/ignore0でterminal0。84735のfreezeを元handle terminal0で回収した。今回は実際に起動する全entry binary41本（古いhashed build成果物は除く）とsource/scripts/C/manifestの779fileを固定した。新13/前回37/旧15群の全18jobを開始し、以後source/script/Cの編集や再buildを混ぜず元handleを完走させる。
- 固定後の新13/33254・前回30/18172+resize7/39543・生成22/50465・準備8/46314・interactive20/55191・history36/15067・矢印12/3645+33/2880・raw40/70553・境界12/95262・IO4script/19417は元handle terminal0。残るmapped/hint/UI/read/paging/Normalを同じ固定本体で待つ。元のhistory前置事前条件/遅延注入とfilter例外捕捉も維持し、未確定記録を成功結果で上書きしない。

- 最終mapped55/98000・hint99/94571・UI104+遅延注入2/36540・read60+意味1071/84934・paging62+undolist42入力208画面/9124・Normal1288+mapping591/35127も元handle terminal0。65019の最終監査はPASSED_ACKNOWLEDGEMENT_RESIZE_COMPONENT_GATES/errors=[]/pending=[]、1710Rust/8gate/779hashを確認した。12変更fileをreviewし全て実行された検証へ対応させ、出力resize項目を[x]へ更新した。旧oracle/threshold/並列/人待ちは保持し、新たな意図的差異や人待ちへ移していない。最終一式は/tmp/rust-vim-acknowledgement-resize-final-81bf3c3へ元redを含めてarchiveしてSHAを検証する。既存identity/hooks/signing設定を再確認し、config/hooksを変えずlocal commit後にHEAD/clean/hashを再照合する。

### Moreのresizeと範囲printの前提（作業中）

- 基点1fb3508。前turnは進捗あり（Enter待ちresize/1710Rust/新13と旧18群をcommit）。作業指示・progress先頭末尾・checklist・cleanを再確認し、coding-explore/debugでMore待機のresizeをNativeから進める。外部送信/質問/agent委譲/追加のhome書込みは行わず、全Nativeは-i NONEを指定する。
- first4/74656は全採取terminal1。:%pで40行を出すとNativeは23行+MoreだがRootは最後のL39だけを出し、qをmacro開始として処理する。従ってresize前の対照も不一致であり、先に範囲printの欠落を修正する。Native source ex_docmd.c:6286の全行print/最終cursor/BL_SOLと、message.cのMore制御を確認した。
- 新Ex3の初回はLine.as_refが無くcompile error（fixture void）。text().lines()へ直したvalid-redは範囲2/40行の2件がhistory_outputなしの有効red、single1はgreen。既存の1行formatterをprivate関数へ分け、Exの解決済み全範囲をEngineへ渡す。file-read globalの既存print集約は行ごとに通し、通常の複数行はshow_output/defer_paged_exへ進む。新3はgreen。print-fixed4/74118は対照が一致し、残るresize3だけsnapshot差になった。幅/高さ変更でNativeは既表示cellをclipし、Moreのhelp suffixを新下端へ出すがRootは本文を再構成し、高さ拡大では出力件数も進めている。
- 通常print9/4750は8対一致し、singleの本文cursorだけが違った。元9を保存し、79/80/81cellと全角80cellを加えた13/48249でもsingle cursorと満杯行の差を採取した。Nativeの1行短文はfooterを残して本文cursorを保ち、正確な80cellも空行+Enter待ちへ進む。追加Ex1とsingleの強化assertを有効redへ固定し、report_text_cursor_message/満杯行の空行を接続した。4Rustはgreen、print-fixed13/90457は全13対一致。元red/candidate JSONは/tmp/rust-vim-print-range-*へ別保存し、再実行で上書きしない。
- Moreのresizeは未解決。既表示行と未出力のraw位置を分ける必要があり、単にresizeで全行再折返し/件数増加/全再描画する実装へは合わせない。まず範囲printの対照とbar継続・default cursorをNativeへ揃え、通常printの前提を検証してからMoreのphysical画面と継続位置を進める。全goalはactive/PARTIAL、最新clean clone release/性能/fuzzは未達。まだこの項目を[x]にしない。

- 単一行79/80/81/全角80のNative13は、本文cursor、79字footerの保持、正確な80cellの空行+ACKを確認した。対応後fixed13/90457は全一致。Native ex_docmd.c:6286のBL_SOL/pcmarkも確認し、既定の字下げcursorと前位置、空buffer E749の新2を有効redへ固定した。cursor/pcmarkをEngineのexecute_print_rangeへ集約して新6Rustはgreen。通常13に字下げ/非ゼロ前位置を追加した15と、empty/bar継続の3対を確認中（3589）。
- More resizeの元4条件を削らずscripts/pty-more-resize.pyへ恒久化した。これは未解決でCIへ完了扱いに登録せず、[ ]と独立した失敗corpusとして保持する。通常printの欠落修正はMore resizeの必要な前提であり、More対応の成功には数えない。既表示の行をphysicalに保持し、未出力のraw位置から新幅で続ける設計が必要で、印刷済み行まで再折返しする案やresizeで表示済み件数を増やす案はNativeに反する。

- empty/barを含む18対23068は測定した小文字E749への修正後に全一致、terminal0。追加reviewで右端79cell+全角の2条件を採取したwide-edge76494はmarker/満杯行末の差を再現し、2倍満杯ASCIIの対照は一致した。Native message.c:2023 screen_puts_mbyteが余った最終1cellへ `>` を置くことを確認。新Ex2は有効red（6成功/2失敗）、HistoryOutput共通wrapにmarkerを追加し、その実際の最終行幅でprintの空行を判断する。新8Rustはgreen、旧15+3を保持して新3を追加した21対を検証する。More resizeは未解決のまま保持。

- 最終全8gate16489は1718Rust/失敗0/ignore0でterminal0。freeze9218を元handle terminal0で回収し、実際のentry binary41本を含む782fileを固定した。新21/73385は旧18とwide端境界3の全画面/cursor/保存/元file/端末復元が一致してterminal0。More恒久4/29642は対照のみ一致、resize3はsnapshotのみ不一致のterminal1で、保存/元file/exit/復元は全一致。この残件を成功扱いにせず[ ]に保持する。以後の19群は同一本体・旧assert/閾値/並列/元history事前条件・遅延注入・filter例外捕捉で確認中。

- 新21に続きACK13/12279、前回wrap30/45533・resize7/47618、生成22/15303・準備8/86591・interactive20/38705・history36/24373・矢印12/89146+33/78168・raw40/11980・mapped55/84322・境界12/5694・hint99/93045・IO4script/53925は全て元handle terminal0。paging62+undolist42入力208画面/25754もterminal0。予備監査11747はerrors=[]で残jobのみpendingのPARTIAL。旧history44の前置事前条件/遅延注入2とfilter例外捕捉を保持しており、過去の未確定filter2/W10/EOFや~/.viminfo違反の記録も成功で上書きしない。

- 最終UI104+遅延注入2/43435とNormal1288+mapping591/1615も元handle terminal0。最後のread60+意味1071のうち実端末/readonly意味102は成功し、同じ固定binaryのglobal969を継続中。閾値やcorpusを減らさず元handleを待ち、この間はsource/script/Cを編集・再buildしない。

- 最後のread60+意味1071/91628も元handle terminal0。全19群/全8gateを完走した。10変更fileのproduction/新Ex8/新21/失敗More4/CI追加/設計・checklist・progressをreviewし、通常printの前提項目だけ[x]へ更新する。全体M3-M5とMore resizeの未完了checkboxは残す。最終監査でsource/C/scripts/manifest/実binaryの782hash、旧corpus/assert/CI順序・人待ち、1718Rust/失敗0/ignore0を再照合する。元red/診断/候補/最終JSONとlogを/tmp/rust-vim-print-range-final-1fb3508へarchiveしてSHAを検証し、既存identity/hooks/signing設定を変えずlocal commit後にHEAD/clean/hashを再確認する。

- 最終監査30918はPASSED_PRINT_RANGE_COMPONENT_GATES/errors=[]/pending=[]。1718Rust/全8gate/全19群/782hashを照合し、保留は診断済みのMore resizeと既記録の全goal残件のみ。変更した10fileを証拠へ対応させ、人の確認待ち・意図的差異や旧assertを増減していない。

### Moreの物理画面・未出力位置（作業中）

- 基点c9358bb。前turnは進捗あり（通常範囲print/1718Rust/全19群をcommit）。作業指示とprogress先頭末尾・cleanを再確認。coding-explore/debugでMore resize後の継続をNativeから観測する。旧corpus/assert/閾値/並列/人待ちと未確定記録を保持し、外部送信/質問/agent委譲/追加home書込みを行わない。全Nativeは-i NONE。
- continuation-first61112はshort-j/tall-j/short-spaceの3対を採取してsnapshot差。short-jは実画面を1行scrollしてL23を追加し、高さ変更で隠れたL11..22を再表示しない。tall-jも拡大した空白や旧Moreを含む実画面をscrollする。4条件目のtall-spaceは60行なのに23+29行表示後のMoreを抜けず保存へ進むfixture誤りでvoid（元log/最初3対JSONを保持）。残り7だけqでMoreを終了して別JSONへ採取する。これはproductionの修正成功や失敗の再試行と数えない。

- T1設計: Engineが既表示のwrapped行とraw位置を分け、resizeでは未出力suffixだけを新幅で折返す。More以降のresize/forward/back/promptの表示操作を出力寿命内のjournalへ残し、Viewは表示済みFrameへ順番に適用する（Rootが1描画前に最大64event処理するため最後の状態だけでは不足）。TUIのresize保持はclip済み旧Frameとの差分だけを出し、切れた全角の半セルを再出力しない。まずEngine2/View1を有効redへ固定し、short/tallのj/SPACE・k/bと長い行の新幅継続を、元4対を保った全画面corpusで確認する。任意global/read出力混在も未検証のまま閉じず、全goalの範囲を保持する。

- 新Engine2/View1は有効red、Engineのraw位置/既表示行を分離し、Viewへresize後の表示操作journalを渡した。printの満杯行後の改行は印刷時の幅で判断するため、通常printのrawへ事前に空行を埋め込む処理をやめ、HistoryOutputのprint専用newline扱いへ移した（旧8assertは保持してgreen）。TUI新1は幅41の切れた全角を再出力してvt100がpanicする有効red。clip済み旧Frameとの差分と実際の端末scrollを対応させ、旧ACK/TUIと新1はgreen。Rootの64eventまとめ処理や共通interrupt_input/Coreは変更していない。最初のNative修正候補4対/47147と継続10対/14602を別JSONへ検証中。

- Native修正候補4/47147と継続10/14602は全対terminal0。追加9/66858は5対一致、連続resizeのcursor/width復帰helpと長い行のMore解除後viewportに差を採取。prompt新View2は有効red、Nativeは同じhelpを再出力しなければhardware cursorも保持し、以前clipされたsuffixだけ幅拡大時に出す。修正後View3はgreen。長い行のpartial/finish-allはresize・ページ操作中が一致し、q/ACK後だけのviewport差として切り分け中。独立:2比較53734はNativeが移動のみ、RootがprintしてMoreへ進む別の不一致を発見し、この対照はviewport原因の証拠には使わない（raw/JSONを保持、範囲だけのEx移動は残件として記録）。通常jから改めて比較する。

- 長い行の追加View3は有効red。旧measure(cursorあり)の第1値は行全高でなくcursorまでの高さだったため、最初のviewport候補11378はACK復帰1件だけ失敗。行全高はmeasure(None)から別に取得して4358でView全testが成功。More取消後/通常jでは下端に収まらない論理行をtoplineへ、ACK復帰ではcursor行の折返し末尾をfooterより上へ置く。partial-normal-fixed73370はcursor/本文/viewport/C-L後は一致するが、移動直後のfooter :set noro保持だけ不一致でterminal1（成功へ書き換えず別残件）。追加9/5239は全対terminal0。
- global-first8/60458は6対一致、short-jとtall-spaceのfollowingだけ不一致。全8対の保存本文はNative/Rootそれぞれ23/23/23/24/34/40/22/33回のreadが一致し、元file/exit/復元も一致。short-jのMore画面まで一致し、q後だけNative top=a20/cursor7対Root top=a21/cursor5。tall-spaceは旧Moreと拡大空白をNativeがscrollして残すのに、Rootがfile報告で埋め直す。content更新のidentity/rewrapとglobalのviewport復帰を次に診断する。恒久read8はこの全8/全phase/元条件を保持し、保存内容の独立期待値も追加する。
- 永続化: 元scripts/pty-more-resize.pyの4条件・assertを保ち、継続10と追加9を足した23へ拡張。新scripts/pty-more-resize-read.pyは8条件と独立保存期待を保持する。旧pty-global-read-report.pyへresize tuple時だけの分岐とgeometry対応decoderを追加し、通常経路/全assert/待機閾値は保持する。未解決なのでCI登録と[x]への変更は行わない。現sourceのfmt/clippy3971は成功。全Rust37518/恒久23の36115/恒久read8の69454を確認中で、これらを最後まで同じhandleで回収する。

- チェックポイント: 全Rust37518は1727成功/失敗0/ignore0、恒久23/36115は全対terminal0。恒久read8/69454は元8/独立保存期待/全phaseを通して同じshort-j・tall-spaceの画面差だけterminal1。元handleをすべて回収済み、再試行で通過扱いにしていない。fmt/clippyは成功するが、残る2件と旧19群/全8gateの未検証を残しているため未コミット・More checkbox[ ]・全goal active/PARTIALを保つ。
- 次の実装入口: update_read_messages/appendがdisplay_identityを更新してrewrapしjournalを消すため、globalの続きでViewの物理画面を継承できない。静的出力だけをMore全体の成功へ縮めず、差分のあるraw末尾（直前printをfile報告が上書き）と新しい行をjournalへ渡す必要がある。short-j後qのviewportは静的qと異なり、resize前からcursorを動かしたglobal文脈でNativeの復帰位置を切り分ける。現在の保存本文は全8一致しており、表示修正で編集・undo・中断を変えない。元first8と恒久read8の両JSONを保持する。

- 作業checkpoint19227はPARTIAL_MORE_RESIZE_WORK_IN_PROGRESS/errors=[]、1727Rust/静的23/未解決global2/変更15fileを照合した（完了監査ではない）。元4条件/assertと旧CI/依存/人待ち/既存Rustテストを保持する。147fileを/tmp/rust-vim-more-resize-work-c9358bbへSHA検証付きで保存。現在のglobal原因説明はsourceからの診断仮説で、修正検証前である。全jobは元handleでterminalを回収済み、実行中jobなし。次は新たな同条件の再実行より先に、content更新の差分とglobal復帰を新しい失敗テストへ固定する。未コミット15fileを保ち、More/全goalは未完了のまま継続する。

### Moreのglobal出力継承（作業中）

- 前turnは進捗あり（Engine/View/TUIのMore resize実装と静的23対一致、global2失敗の恒久化）。c9358bbからの15file未コミットを保って作業指示/progress/差分を再確認。外部送信/質問/agent委譲/home書込みをせずNativeは-i NONE。
- 新Ex global_read_resize1はidentityが継続で変わる有効red。resize済みoutputは既表示のwrap/raw位置とidentityを保ち、rawの共通prefixより後の変更をReplace/Forwardへ渡す。表示操作は後続のraw更新でも意味が変わらないよう行文字列とその時点のpromptを所有する。旧global_read_paging/printのassertは保持。78926で新1・旧paging/View6・main buildが成功し、global旧8の全phaseを別JSONのdelta-fixed8で確認する。

- global-delta-fixed8/13171はtall-spaceを含む7対一致、残るshort-jは元と同じq後viewport差のみterminal1。新identity1のred→green、全8の保存/元file/復元不変とtall-spaceの全phase一致により、出力内容更新で物理画面を失う原因と修正を確認した。次はshort-jだけをNativeのresize後・j後・q後のwindow geometry/fractionから診断し、同じ8条件の再試行は修正まで行わない。

- Native GDB49247/60512は、More開始時topline=1/cursor=46/height23（w_wrow未検証）、resize後topline41/height11/fraction8192/cursor46、j後cursor48、q後topline41/cursor48/w_wrow7を記録。従ってresize時の背景viewportからNativeのvalidate_cursor→fractionを計算し、その後のglobal移動が画面内なら維持する。Root内部でprepareだけが進んだviewportを初期値にすると背景とずれ、拡張14ではq後の複数差となった。初回は表示背景、同じ出力の再resizeは調整済みwindowのviewportを使うよう分ける。
- View新1の最初のassertはpresentation_viewportがMore背景を返すことを見落としていたため、実window getterへ訂正（Nativeのw_toplineを検証する意図は保持）。resize調整hookを外したactual-redは同じ40対0の有効red、戻したactual-greenは成功。静的範囲printはNative ex_printが全行表示後にcursorを移すため、開始cursorをMore中のpresentationとして保持する新Ex1も有効red→green。旧8print/旧paging/View7を保持する。静的23で発見したlong-wide/narrowの回帰を除去するために必要な区別であり、失敗corpusを削っていない。

- tracked14/8384は元8・拡大継続/readonly j/連続resizeを含む12対が一致し、新しい幅40のnoro/ro2だけfollowingのfile報告差でterminal1。静的23/38074は全対terminal0、3gate4259は1731Rust/失敗0/ignore0でterminal0。幅40ではNative msg_may_truncが39cellへ先頭`<`+末尾を残す（message.c:944）。新Exのliteral期待1を有効redへ固定し、resize済みMoreのfile報告へ同じ省略を入れてgreen。編集回数は各24回で不変。
- 幅40のNative報告は一時directoryの先頭が欠けてnonceが画面へ残るため、observerの新resize経路だけnonceの末尾部分を同じ長さのTMPID000へ正規化する。`<`、省略した位置、cell数、cursor、数量、保存/元file/復元と旧assert・閾値は保持し、画面行を無視しない。旧通常経路は同じfullpath→<root>だけである。新14を別JSONのtrunc-fixed14で測定する。

- file-report省略後のtrunc-fixed14/72713は全14対terminal0。新しい15番目（jの後で再resize）の最初83688はNativeのhelpがsuffixだけの画面でobserverがMoreを判定できずqを送らないfixture誤りでvoid。元Native raw/unexpectedを別保存し、この条件は編集回数24<40で確実にMore中と分かるため明示qへ直す。旧14の入力/期待/assertは変更せず、15番目だけ別JSONで検証する。

- jの後で再resizeするvalid1/98842も全phase/保存/復元でterminal0。Native/Rootともq後top=a16、cursor0/15で一致し、元14へこの1を足した恒久15をCIへ追加する。静的23もCI登録し、旧順序を保つ。新Ex4/Engine2/View7/TUI1込みの予測は1732Rust。ここまでの候補23/14/追加1だけで項目を閉じず、全8gateの後に実際のentry binaryを固定し、元print21/ACK13/wrap37/旧15群と新38対を検証する。

- 最終全8gate27942は1732Rust/失敗0/ignore0でterminal0。freeze27170は787file/実entry binary41本を固定して元handle terminal0で回収した。新more23/27954・read15/62090、print21/75411・ACK13/35609・wrap30/59139+resize7/33565、生成22/11782・準備8/65513・interactive20/78967・history36/49768・矢印12/71251+33/12108・raw40/97269・mapped55/4270・境界12/61149・hint99/1263・UI104+遅延注入2/73206・read60+意味1071/25443・paging62+undolist42入力208画面/4943・Normal1288+mapping591/44950・IO4script/42573を同じ固定本体で実行中。source編集や再buildを混ぜず、元handleをすべて回収する。

- 最終候補1はread15/62090と入力/ACK/command wrap群が成功したが、print21/75411・IO/42573・paging/4943がterminal1。resizeなしのMore→ACKでcacheが旧More Frameを保持する共通経路を確認（print40SPACE、startup many-errors、global22SPACE）。静的more23/27954もNativeが操作後にhelpを再出力した4snapshotでterminal1。元log/raw/JSONは/tmp/rust-vim-more-final-candidate1-failuresへ別保存した。生存中のUI73206/read25443/Normal44950を止めず、最後まで同じ787hashで完走するまでsource編集・再buildしない。
- 新しい同寸法SIGWINCHの独立probe11920は、resize→j→同じ寸法の明示SIGWINCHでNativeがhelpを出し直すのにRootは出さない有効red。Rootは寸法pollしか見ておらず同寸法signalを失う。初期のioctlが発生させるSIGWINCHと明示signalが別の受付時点になる可能性も含め、既存のsignal/input所有を保ってRootへ届ける必要がある。Nativeの再表示をobserverから消す対応にはせず、元23/15と新しい同寸法条件を保持する。

- 最後のUI73206/Normal44950/read25443も元handle terminal0。候補1の全21群/全8gateは全てterminalとなり、787hashが実行前と不変であることを再照合。4群（more23/print21/paging/IO）が失敗、他17群は成功。完走済みの全metadata/log/JSONをcandidate1-failuresへ更新保存した。以後はこの候補を成功扱いに再実行せず、More→ACK cache遷移とSIGWINCH受付の新しい有効redを直してから新candidateへ進む。

- More→ACK cacheの新View1とpending-wrapの新TUI1を有効redへ固定。前フレームもACKの場合だけ保持し、Moreから進んだACKは新しい表示を使う。右端のFrame cursorは従来の範囲内契約を保ってpending-wrapを別flagにし、TUIは最後のcellを必要に応じて出してcursorを可視に保つ。初回greenは空白差分を省略してcol39対40となり失敗したため、末尾cellを確実に出す方式へ修正してgreen。
- Rootは専用ResizeSignals guardでSIGWINCHをAtomicBoolへcoalesceし、既存の2入力poll地点から同寸法でもEvent::Resizeを返す。旧SIGINT handler/共通interrupt_inputは変更せず、既設の隔離signal childへWINCHのcoalesce/Drop復元/SIGINT action不変の検証だけを追加。新guardunitとsame-size-signal-fixed26967は成功。旧print/startup/paging回帰を候補2、元23+同寸法1の24を別JSONへ確認中。
- 証拠保存の誤り: same-size-signal初回11920のJSON出力先をfixed probeで再使用し、copy前に上書きしてしまった。初回full rawは未保存で、元runner log/metadata・toolで採取したsnapshot3のNative64/11対Root10/11は残る。before-fixedというcopyも実際はgreenデータでありredとは数えない。candidate1のrelease binaryは787freezeと同じSHAで未変更のため、これを使う追加redを別名へ採取するが、初回原本の復元や同じ実行とは扱わない。

- 候補2のregression85694はprint21/startup11/global paging34の全3scriptがterminal0。新same-size signal26967もterminal0。一方静的24/98293はtall-kとpartial-lineの操作後のNative help再表示だけsnapshot差でterminal1。他22は一致し、保存/元file/exit/復元も一致。候補1での4件とは異なる出現であり、同じ静的24を再試行して通過扱いにせず、Native sig_winchの実際の受付と出力時刻をLD_PRELOADのsignal-safeなlogから調べる。追加release-red97106はcandidate1のSHA固定release binaryで同寸法SIGWINCH差を再採取した別実行のred。初回JSON未保存の事実を解消したことにはしない。

- Native phase診断84803はsignal() hookでは0recordだったため信号の根拠には使わない（Native binaryのsig_winchをobjdumpし、実際にはsigset@pltを呼ぶことを確認）。sigset hook付きv2/86832の8runは、同じioctl+明示SIGWINCHでも7runが1回、1runが2回のhandler受付で、入力としてのsignal数が固定されていないことを実測。Nativeの低負荷8runはすべてk後cursor10で、これ自体をproduction成功とは数えない。kernelのforeground groupへioctlが送るsignalだけを使う診断を別途実行し、元fixture/全assert/待機閾値を保ったままsignal入力を固定できるか検証する。同寸法でioctlがsignalを出さない場合は明示signalを保持する。

- kernel-only診断の初回は親sessionからtcgetpgrp(slave)を呼んでENOTTYとなるfixture void（判定には使わない）。自子の/proc statでforeground groupを確認したonce-valid98473は8runすべてSIGWINCH1回/k後cursor10で、二重の明示通知をなくせば入力signal数を固定できた。permanent observerでは子のTIOCSCTTY直後に自身がforeground groupであることをassertし、実寸法変更時はkernel通知、同寸法時は明示signal1回にする。全fixture/key列/画面assert/閾値を保持し、同寸法を後段へ送る追加1条件も保持する。
- Rootはsignal guard稼働中に寸法pollをresize事由にしない。flagを取得してから寸法を読むことで、同じ1回の変更をgeometry pollとhandlerの2eventへ重複させず、新たな通知は次pollへ残す。guardを使わない既存の内部test経路は従来のpollを保つ。隔離signal unitはactive/DropとSIGINT不変を含めgreen。候補3 static24/72952・read15/70174とpending cursorの追加高さ2対を別JSONへ確認中。元23/旧7/ACK13のoracle変更ではなく、曖昧だったsignal入力の回数を制御し、弱めたassert/削除したfixtureはない。

- 候補3はsignal入力を固定した静的24/72952・global15/70174が全対terminal0。追加pending-height2/47253はNativeがheight clipでpending-wrapを解除しcol39へ戻すのにRootが40を保つ有効red。新View1をredへ固定し、同じgeometryの場合だけpending-wrapを保持するよう修正して73907のView10がgreen。元23+同寸法1+高さclip2の恒久26とglobal15を保持し、最終2の全8gate（予測1736Rust）から再固定する。candidate1 release binaryもSHA確認付きでfailure archiveへ保存済み。

- 最終2: 新more26/22950・read15/29712、print21/10494・ACK13/35220・wrap30/80935+resize7/46524、生成22/13964・準備8/34078・interactive20/10817・history36/11597・矢印12/39102+33/84175・raw40/76904・mapped55/70067・境界12/50667・hint99/20518・UI104+遅延注入2/71803・read60+意味1071/83441・paging62+undolist42入力208画面/89452・Normal1288+mapping591/9874・IO4script/55291が全て元handle terminal0。全21群を787+新guard1の788hashで保持し、48048の最終監査はPASSED_MORE_RESIZE_COMPONENT_GATES/errors=[]/pending=[]、1736Rust/全8gateを照合した。旧二重signalが1/2受付になる原本と修正後1受付の対照、初回red JSON未保存と別release-redを含む診断も保持する。
- 24変更fileをreviewし、変更したproduction/API/各tests/新41/old corpus保持/2CI追加/設計・checklist・progressへ証拠を対応させた。元SIGINT handlerとassertは新WINCHの隔離検証call以外は全文保持し、Core/旧Rust tests/依存/人待ちも不変。More checkboxだけ閉じ、M3全体やリリースを完了にはしない。全一式を/tmp/rust-vim-more-resize-final-c9358bbへSHA検証付きで保存し、既存identity・hooks・署名設定を変更せずlocal Conventional Commit後にHEAD/clean/hashを再照合する。

### 範囲だけのEx移動（作業中）

- 基点b019f24。前turnは進捗あり（More resize/1736Rust/全21群をcommit）。作業指示/progressとcleanを再確認し、Native ex_docmd.c:2671のcommandless rangeを調査。外部送信/質問/agent委譲/home書込みを行わずNativeは-i NONEを保持。
- 初回PTY16/70731は単一/複数/whole/0/EOF超過/逆順/相対/コメント/前位置/長い行/semicolon/空bufferを採取してterminal1。明示barの2対だけ一致、default barはRoot未対応。Nativeはbarならprint、それ以外は末尾番地へ移動し、EOF超過をclamp・逆順も末尾を使い、PC markを更新しない。新Ex8は7失敗/1成功の有効red（明示printの範囲検証は旧通り成功）。
- parserの旧name=print契約は保持し、implicit flagを追加。goto専用の範囲検証でEOF超過/逆順を受け、既存の明示commandのstrict検証を保つ。最初の実装93730はEngine execute_motionがprivateでcompile errorのvoid。Engineのexecute_address_jumpを追加して境界を保ち、81650で新8と旧parserをgreen/main build成功にした。旧assert/corpus/閾値は変更していない。次は同じ16対を別JSONで比較し、残る長行footerを切り分ける。

- compaction復帰時、fixed16/97703はrunner metadata/logでterminal1を確認、同handleは既に回収済み（Unknown process id）。14一致、コメントと長行footerの2件を残す。boundary初回12のmetadataはterminal0だが0.036秒/log空/JSONなしで観測不能のvoidとし、成功へ数えない。valid12/15372は負semicolon後の保存時Native E16でterminal1、unexpected rawを別保存。cursor復旧:1を全12の最後に追加した別recovered12/72717で全post/followingを採取しterminal1。負の途中番地・巨大literal sentinel・検索失敗diagnosticの差を確認した。
- headless補助はEx modeが複数bare範囲をprint扱いにし、1callは観測前にcursorを変えるためgoto semanticsのoracleには使わない。Nativeは全て-i NONE、元のscript/log/JSONを残す。新Rust4は8成功/4失敗の有効red、独立goto resolverへsigned途中番地/semicolon context/最終clampを分離し、strict resolverをHEAD全文のまま保持。公開parse_nextの巨大数字拒否assertも保ち、実行時のliteralだけu64飽和を使う。コメント/検索失敗の表示もgoto分岐で修正し、新12/旧parser17/range4はgreen。

- boundary-fixed12/49544は全post/acknowledged/following・保存/元file/exit/端末復元でterminal0。footer新View2は1失敗/1成功の有効redからgreen。Native drawscreen/screen.cのwin_do_linesはscroll時clear_cmdlineを設定するため、Rendererが直前に描いた同bufferのviewportから変化したとき完了済みcommand echoだけを消す。非scrollの1600/1760字では保持、1840/1841/4000字と遠方G/gotoでは消去。footer-first8/48522は7採取後、長い先頭行の起動判定が全4000字を待ってvoid（その条件の差の証拠にしない）。先頭物理行で起動確認するfixed8/97076は全8成功、address-complete16/34354も全16成功。
- 表示修正を先行する別項目commitにするため、HEADのarchiveへEngine/Viewの2source・新Rust2・新PTY8だけを入れた独立source 828fileを固定。footer-isolated-valid-gates/83345はこの独立cwdで全8gateを実行中。初回label footer-isolated-gates/5357は誤って元cwdで開始したため独立検証とは数えず、実際にはEx側のclippy collapsible_ifでterminal1（警告抑制せずlet-chainへ修正）。副次比較で元assert/閾値/corpusを減らさず、新永久scriptsの28対と8対へ全条件を保持した。

- commit境界の整理: footer初回8のうちfar-goto(:50)はEx移動の実装へ依存するため、永久corpusではaddress側へ移した。address29（元16+far-goto1+boundary12）とfooter7（元8から移した1以外）の和集合は36条件/全キー/全assertを保持し、削除や縮小による通過にはしない。独立footer sourceで新Ex実装を混ぜずに確認するための配分である。元first8/fixed8と16/12のJSONは保持する。

- 独立footerの全8gate/83345は1738Rust/失敗0/ignore0でterminal0。元source828hashは検証前後で一致。次のcopy処理はcwdを独立先にしたためSameFileErrorとなり、7条件版のcopyが実行されなかった（fixture準備のvoid）。その後のfooter-isolated-valid7/37717は名前に反して旧8条件版で実行中のため、7条件成功の根拠にはしない。元handleを回収してから正しいsource差分をcopyし、検証する。元cwdの統合最終全8gate/17282も開始した。

- footer独立7/20795は元handle terminal0。source828hashのうちscriptだけを8→7へ更新し、Rustは全8gateから不変、移したfar-gotoはaddress29へ保持する。旧8のisolated-valid7/37717はfar-goto1だけ不一致でterminal1、元JSONを別保存した。最終828hashと独立sourceの2Rustsource/新Rust2/新PTY7をworkspaceへ照合し、表示項目だけ[x]・CI追加と仕様を更新して先行commitする。統合全8gate17282と旧21群は表示commitの成功証拠として流用しない。

- 表示先行commit e3783cd（8files）。範囲Exの統合全8gate17282は1750Rust/失敗0/ignore0・全8gateがterminal0。旧assert/依存/閾値/並列を保ち、永久29/7をCIへ追加した後、Source/C/scripts/manifestsと実entry41本の計792hashを固定。新address29/92639・footer7/26467と前回の全21群を元23handleで検証中。全て終わるまでproduction source編集・再buildを混ぜず、元handleを回収する。

- 固定23群のうちIO/74755がterminal1。filter-input-failuresのNative g/^a/1!cat-noro|writeでpost診断assert(158)に失敗し、外部traceのbefore(termios内bytes)のJSON化がTypeErrorで失敗した。unexpected raw/metadata/logを別保存したが元post snapshotは未保存。raw全体には正しいE514→WARNING→E482→ACKがあり、遅い完了の仮説を調査する。元44を再試行して成功へ書き換えない。
- supplemental遅延診断5161は、0msのNative/Rootとも成功、write故障処理へ400msを入れると両者とも元postに診断がなく同じassertで失敗。raw文字列ACK待ち案はNative成功/Root失敗（Rootはcell差分を出すためplain(raw)に句全体が連続しない）。画面decoderの最下行を検査するv2/20821は同じ400msのNative/Root双方で成功。旧10秒wait/全assert/全44/全キー/並列を保ち、画面位相の前置条件を足す候補44+遅延2を別script/別JSON/17751で検証中。workspace本体と旧source792hashはまだ不変。
- 負semicolon例外の追加調査: :set noroを後続する1/71833は一致したが、:printの最初のfixtureはpreludeまで置換してfunctionをcommandへ渡すvoid。修正valid1/34052ではfollowingだけ差があり、NativeはE1247後の不正な現在行を次の範囲省略printへ継承してE16、Rootは安全に先頭行へ正規化してabcdefを表示する。通常29の成功へ含めず、範囲のみExの完了checkboxはまだ[ ]のままにし、以後のNormal操作による復帰を追加8/23013で確認する。Vimの不正cursorをCoreのPosへ直接入れず、Ex用の一時contextで継承を表現する方針を検討する。

- 元23handleをすべて回収し、792hashは実行前後で不変。22群成功/IOだけ失敗。負context追加8/23013は1G対照だけ一致、j/k/h/l/Esc/C-L/空Insert後もNativeは負の現在行を継承してprintをE16にする。jの物理cursorもRootと異なる。CoreのPosを負数へ緩めて直すことはせず、追加直接print1を含めた永久9条件のscripts/pty-address-context.pyへ有効redを保持する（未実装marker、CI未登録、範囲移動checkbox[ ]は維持）。
- IO候補17751は元44全対と遅延Native/Main2観測がterminal0。最終版observerとC supportは候補と等価な処理をworkspaceへ適用した。旧assert/元44/10秒wait/既存0.2秒pump/全数とキーを保持し、postの前に画面上のACK到達を待つ条件だけを加える。外部trace wrapperのJSON化失敗自体は修正せず記録を保持する。全8gate7647とIO修正候補25463を並行起動したため、25463はbuild中のdebug artifact混在を排除できず、最終固定本体での回帰成功としては数えない。元handleを完走回収した後に改めてfreezeし、IOだけを最終検証する。

- IO修正候補25463は元handle terminal0、全8gate7647も1750Rust/失敗0/ignore0でterminal0。元freezeとの比較で変わったのはfilter observerとC supportの2fileだけで、runtime Rustと実entry41本は不変。しかしbuild中の中間profileを25463が使った可能性は記録し、これだけで最終固定本体の成功とはしない。最終793hash（pending context script1追加）を改めて固定し、IO全4script/26898と永久context9/45818を実行中。旧成功22群は同じruntime/entry41とそのままのscriptを使った証拠として保持し、変更した2fileを参照するIOだけを再検証する。新9は未修正なので8失敗/1対照成功を予測し、成功へ書き換えず最終レポートの残件にする。

- 最終2のIO26898は元handle terminal0、永久context9/45818は予測通り8失敗/1G対照成功のterminal1。全jobを回収済みで実行中なし。792→793の差は未実装context script1追加だけ、元runtime41本は全23群と同じhashで不変。初回IOから変更した2fileはfilter observer/C supportに限り、他22群が参照するsource/entryは不変。最終監査はPARTIAL_ADDRESS_ONLY_CONTEXT_PENDING/verification_errors=[]/running=[]、残件8を別fieldに明示した。全8gate/1738独立footer/1750統合Rust・各初回失敗/void・同一snapshotの成功を照合し、未完了の項目を[x]へ変えずに基本実装の進捗をlocal commitする。

### 負semicolon例外後の現在行（作業中）

- 基点fd3b476。前turnは進捗あり（表示消去と範囲Ex基本経路を別commit、1750Rust/全8gate/通常29+footer7+旧21群、未修正context9の8redを保存）。作業指示/progressとcleanを再確認。Native edit.c:cursor_downはsigned行番号へcountを加え、cursor_upはlnum<=1なら拒否する。semicolonのsigned現在行をwindowに別保持し、Core Posは先頭行へ安全に投影する。横移動/取消/空Insertはその文脈を保ち、絶対移動・正のprint/読込では解除する。公開strict範囲APIの契約は保つ。新Ex6（直接print・j・横/取消・4j・相対・絶対復帰）を先にredへ固定する。

- 新Ex6は5失敗/1成功の有効red。windowにsigned Ex現在行を別保持し、Core Posはbuffer内へ投影した。jはsigned countから移動、kはlnum<=1で拒否し、横/取消/空Insertは文脈を保持する。絶対移動・print・load/newは解除する。初回7に追加したwhole範囲1は有効redで、明示%のfirst=1を直してgreen。Ex7+旧12+range4は成功、Main build81039成功。
- Native元9/4107・追加12/49779は全phase/保存/元file/端末復元でterminal0。file追加2の初回36925はfollowingの<other>がobserverで展開されずliteral fileを開くfixture void（失敗行のfull row未保存）。%へ直したvalid2/73856はenew成功、editのfile報告だけ不一致。対照edit-control1/96076もpost/footer不一致で、loading.rsは元から正常file報告をmessageへ入れていない。これは新しいcontext処理の回帰でなく別の未実装表示として、元file MVPを閉じず新scriptの対照/例外後2条件へ保持する。
- search/undo追加4/64779はsearch-cancel一致、search成功のNative wrap報告とNormal u後の文脈解除に差。最後のEx undoは独立期待をNormal undoと同じにしてしまい観測不能だったため、別ex-undo1/80786でfull rowを先に保存した。Native :undoはADDR_OTHERの負の既定番地をE16で拒否し、Rootがundoしてしまう保存本文差を確認。追加Rust3も全て有効red。検索の入力snapshotに文脈を保持し、成功時の解除/負起点のwrap報告、Normal undoの解除とEx undoの先行検証を追加してRust10をgreen、enew復帰1を加えた11も成功。公開strict resolver/Core/元assertは保持する。元9+追加12+enew1+search/undo4の永久26と、別edit報告2を検証中。Normal undoの相対秒数だけ既存observerと同じ形式で正規化し、全行/cursor/件数/キー/保存byteを保つ。

- 永久26/97261は元handle terminal0、元9の全キー・全phase・保存/元file・端末復元を保持し追加17も一致した。Rustは新11の成功を確認。通常edit対照/例外後の永久2/88209は予測通りfile報告だけ不一致のterminal1（保存と次printによる復帰は一致）。このfile MVPの残件を別script/markerへ保持し、context26はCIへ追加した。全8gateは予測1761Rustで実行し、その後に実際のentry本体を固定して前回23群+新context26を検証する。既存のNative-i NONE、Root/Core/共通interrupt_input、旧assert/閾値/並列/人待ちは保つ。

- 最初の全8gate90939はfmt/clippy成功後、元line_operatorsのsemicolon_cursor_is_clamped_to_a_character_before_success_or_errorが1;2yでbyte5対期待4となりterminal1。新setterがset_cursorのEOL許可をそのまま使い、以前Ex address.rsにあった「正のsemicolonでは最終文字へclamp」を失っていた。旧assertを一切変えず、正の現在行だけ元のprevious_boundary(len)制限をEngine helperへ戻す。負/0ではNative同様に文脈を保ち、Coreの投影は安全なままとする。この修正後に元11と新11、旧address12/range4を確認し、全8gateを新labelでやり直す。

- 修正後の全8gate41454は1761Rust/失敗0/ignore0でterminal0。最終2の旧23群+context26+pending edit2を25handleで開始した。旧aggregateと同じ実test/キー/assertを保ち、外部filter traceだけtermios内bytesをlistへJSON化できるv2へ直して、失敗時の元snapshotを失わないようにした。6つの観測/gate helperと固定Nativeのhashも最終802へ含める。進捗を前段の失敗8件と混同せず、永久26/旧全群の最終結果を待つ。

- 最終2のcontext26/58706・address29/95319・IO/11254等が同じ802hashで成功し、pending edit2/14580だけ予測通りterminal1。補助ex-search2/33093は負起点の:/third/と:?third?でNativeのwrap報告に対してRootがcommand echoを残す有効red。さらに普通の正の起点からの対照positive-search2/35096も同じ表示差でterminal1となり、signed状態だけでなくbare Ex検索番地のwrap情報が未接続と診断した。全Root/Nativeのraw/全phase/保存を別JSONへ保持する。実行中の旧read/Normal等が終わるまでsourceを変えず、全25handleを回収してから、新しい失敗Rust2とbare検索のwrap報告を直し、元26へこの4条件を追加する。Engineの従来search_addressのquiet契約と公開strict range APIは保持する。

- 最終2の全25handleを元handleで回収し、802hashは前後一致。旧23群+context26の24群がterminal0、pending edit2だけterminal1。全metadata/固定hash/collectedと変更source・Root debug binary・context26/追加検索4のraw/JSONを/tmp/rust-vim-ex-context-before-searchへ80fileのSHA検証付きで保存した。source変更は全ての完走後である。
- bare Ex検索のwrap情報はEngine search_addressが行番号だけを返すため失われていた。新Rust2は既存11成功/2失敗の有効red。従来のusize/quiet APIを残し、signed起点とwrap flagを扱う情報表示用APIを追加した。goto resolverのlookupだけi64を受け、bare検索だけこのAPIを使う。通常strict APIは旧quiet経路/旧検証のまま保持する。Ex全crate testsとMain build59872が成功。元26を前置のまま保ち、負起点の:/third/・:?third?と正起点の対照2を加えた永久30/69330を別段階で確認中。最終全8gate/実entry固定はこの結果の後に新しいlabelで行う。

- bare検索の情報接続後、Ex全crate testsとMain build59872は成功。新2Rustは修正前11成功/2失敗から13成功へ変わった。元26+負/正起点4の永久30/69330は全対terminal0。元9と元26をそれぞれ処理した時点のcount/画面assertも残し、追加した4で既存corpusを置き換えない。これから最終3の全8gate（予測1763Rust）を行い、その完了後に新しい実entryをfreezeして旧23群/context30/pending edit2を検証する。従来のquiet API/公開strict APIとCoreは保持する。

- 最終3の全8gate41173は1763Rust/失敗0/ignore0でterminal0。Native30候補69330の後、802hashを再固定し、同じ旧23群+context30/pending edit2を25handleで開始した。root41本/6補助script/固定Nativeを固定し、pending edit2を範囲context成功へ混ぜない。仕様と未完了file報告項目を文書へ反映し、[x]への変更は最終結果まで待つ。

- 最終3: 新context30/4867・address29/31466・footer7/75783、more26/61761・read15/42627・print21/45169・ACK13/19290・wrap30/69034+resize7/66374、生成22/65434・準備8/31645・interactive20/22227・history36/19174・矢印12/38823+33/16159・raw40/34464・mapped55/53199・境界12/93605・hint/3933・UI/34834・read/36701・paging/53159・Normal/13434・IO/15562が全24群terminal0。pending edit2/19772は別残件としてterminal1。全25handleを回収済み、802hashは前後で一致。最終監査はPASSED_ADDRESS_CONTEXT_COMPONENT_GATES/verification_errors=[]/running=[]で、元9Native oracleの全phase・キーと59対/旧全群、新13Rust/全8gate、未解決のedit報告2だけを照合した。範囲移動項目だけ[x]にし、file MVP/goal全体を完了にはしない。

### 正常editのfile報告（作業中）

- 基点bcdc4df。前turnは進捗あり（範囲Exのsigned文脈/検索報告、新13Rustと59Main対/全24群をcommit）。作業指示/progressとcleanを再確認。loading.rsの正常Load分岐はrecovery/roundtrip warning以外をmessageへ入れていなかった。既存の永久edit2の有効redを保持し、Native fileio.cのmsg_add_fname/lines/eol/formatを参照する。
- 追加6の初回29475はnoeolの保存でVim既定の末尾改行補完を誤って無視したfixture void（失敗観測のfull row未保存）。本文報告を採取してからこの条件だけ:set binで保存する別valid6/39195は全6のpost/ACK/following報告差を採取しterminal1。以後は各観測を独立期待のassert前にもpartial JSONへ保存する。Nativeの報告はascii2L12B、noeol[noeol]2L11B、empty0L0B、dos[dos]2L14B、BOM2L15B、setro後のedit!はreadonly解除。保存/元file/復元は一致。
- 新Engine6は正常報告5件が失敗、既存roundtrip診断優先1件が成功の有効red。成功した手動editだけfilename/flag/行数/元fileのmeta byteを本文cursorで報告する接続を追加する。初期openとreadの既存経路や診断優先は保持し、startupの同種報告をこの2対だけで完了とはしない。

- 復帰後の元2/4841、形式6/18321、BOMのみ1/86838とmac/OS readonly2/53402は全phase/保存/元file/端末復元でterminal0。BOMのみはNativeも0L/3B。missing1/60764はNative既定[New]に対してRoot[New File]の表示差を有効redへ固定し、新Rust1も有効red→短い既定名へ修正してgreen。Engine7/19590が成功した。元2の全assert/入力を前置のまま保ち、追加10を永久12へまとめる。独立期待の前にもpartialを保存し、readonlyのchmodは必ずfinallyで戻す。初期open/readや診断優先は変えず、通常editの報告項目を全体file MVPと混同しない。

- 永久12/98067は全対terminal0。追加width40の初回32557はobserver隔離ROOT配下にgeometry decoderがないFileNotFoundのfixture voidで、unexpected rawを別保存した。実decoderを参照するvalid1/23868はresize後の古い報告の残存と、再edit後に末尾件数が切れる2画面の有効red。新Rust2も7成功/2失敗で固定。normal edit報告の所有Stringを保持し、Resizeでその報告だけを消す。Native msg_may_truncの右下1cell予約と先頭<+末尾保持を実装するため、既存global reportの同じ処理を共通helperへ抽出し、globalの適用条件は保持する。元12/各byte期待/閾値を縮めずwidth条件を追加する。

- width40修正56628と同寸法WINCH1/50850は全phaseでterminal0。永久15/40308も、元2/形式10/幅40・20・同80のresize3を全て一致させた。正規化は既存geometry observerのnonce処理だけを使い、原file/保存/全行/cursor/閾値を保つ。Engine9は全成功。CIへ追加し、全8gate（予測1772Rust）の後に実entryを固定して旧24群と新15を同じ本体で検証する。初期openは従来経路を保ち、startup/任意長出力や他のfile MVPをこの15対だけで閉じない。

- 最初の全8gate44598はfmt/clippy後、元config_startupのtyped_keys_wait_for_configured_normal_commands_and_asynchronous_loadでbcdef対cdefとなりterminal1。Startup.capture_messageが成功editの情報までpath:line診断へ入れ、ACKで保持Qの再開を止めていた。旧assert/キーは変えず、Engineのedit報告所有を問い合わせるAPIでこの情報だけを診断集約から除く。warning/errorのmessageは従来通り集約し、手動edit表示は保つ。元14とEngine9を確認し、その後に全8gateを新labelで行う。

- 元config_startup14/71121は期待を保持して全成功。情報/診断の分類に使う所有情報を、同じ本文を持つ後続print等が継承しないことも新Rust1で有効redへ固定した。generic report APIで所有を解除し、正常editの発行時だけ所有し直す。診断内容の文字列だけで成功情報と取り違えない。これを含めたEngine10と元startup14を確認後、最終全8gate（予測1773Rust）へ進む。

- 最終2の全8gate95088は1773Rust/失敗0/ignore0でterminal0。803file/実entry41本の固定で元24群+edit15を25handleで開始・全て回収。more26/53111・read15/76802・print21/53542・ACK13/59445・wrap30/3428+resize7/17240・生成22/56372・準備8/23536・interactive20/68070・history36/66483・矢印12/85259+33/22256・raw40/98832・mapped55/33687・境界12/71457・hint/47818・paging/70145・Normal/45000・IO/54395・address29/34051・footer7/26287・context30/29176・edit15/20740・read/37593が24群terminal0。UI/23612は元44対まで一致した後、保存遅延条件のpost経過秒数だけNative0対Root1でterminal1。全803hashは前後一致。初回全結果/source/実binaryを/tmp/rust-vim-edit-report-before-clockへ920fileのSHA検証付きで保存した。
- 保存遅延shimは400ms遅延を与える一方、履歴のtime/CLOCK_REALTIMEを制御しておらず秒境界でrawなpost比較が変わった。専用shimでこの実時刻だけ固定し、CLOCK_MONOTONICはSYS_clock_gettimeの実時計へ渡す。timeの戻り値/pointerとCLOCK_REALTIME固定・単調時計の実時間一致を追加検証し、旧比較/キー/閾値/400ms実遅延は不変。同じ41entryでUI/46366を実行中、他24群とRust全8gateが参照する本体は変更しない。

- 時計fixture修正後のUI46366は連続read18/件数15/画面cache25/報告寿命2/履歴44+遅延条件を元handle terminal0で回収。固定時計の独立32554もliteral「1 change; after #2  0 seconds ago」・元全phase・実遅延assertで成功。最終全8gate3117は1773Rust/失敗0/ignore0でterminal0。初回803と最終803で差はhistory保存遅延のfixture2fileだけ、実entry41本とRust sourceは同一。Native原本の元edit2は全画面/入力列/保存/元file/exit/復元を前回archiveと照合して一致した（実経過秒とnonceを含むraw byteはcross-run oracle比較から分け、原本へ保存する）。正常edit15の項目だけ[x]にし、初期open/file MVP/M3全体を閉じない。
- 最終監査PASSED_EDIT_REPORT_COMPONENT_GATES/verification_errors=[]/running=[]。13fileだけの変更、旧Core/Ex/Root入力/既存Rust assert・CI順序・依存/人待ち不変、新Engine10/全8gate、元2Nativeと新15、初回24成功/時計修正後UI成功・803hash/41entryを照合した。監査初回は12件assertが複合式のため単純文字列検出だけが失敗し、red JSONを保存してASTのAssert/Compare検査へ修正した（元script/assert不変）。証拠は/tmp/rust-vim-edit-report-final-bcdc4dfへ変更前920fileを含むSHA付きarchiveに保存する。全goalはactive/PARTIALのまま、次は初期openをNativeから確認する。
- archiveは1,925file/5,147,928,583bytesを全SHA照合して保存完了（progressへの本行追記分はmanifestを更新する）。自動監査の全件成功は局所componentに限り、最新commitのclean clone release/性能/fuzz・M3-M5の完了を表さない。

### 初期openのfile報告（作業中）

- 基点464c55c。前turnは正常edit報告と時計fixture修正をcommitし1773Rust/全8gate・25群の証拠を確保したため進捗あり。作業指示/progress/cleanを再確認。初期openの成功分岐はpending.startupを持つが、正常報告の条件がpending.editだけである。Native固定版（-i NONE）とMainのASCII/空/DOS3を新規一時HOMEで比較した87724は、初期画面/横移動後のfilename/件数の欠落を有効redへ固定（全phase/rawを/tmp/rust-vim-startup-report-probe.jsonへ保存、保存/元file/端末復元は一致）。NativeはHOME配下のpathを~/へ短縮するので、RootからHOMEを中立なPathとして渡し、Engineの報告名だけへ適用する必要がある。低水準open_file・実pathとI/O・既存診断の優先を保持し、startup/手動editの成功報告で共通化する。追加の未作成/noeol/BOM/readonlyのNative観測を先に取り、失敗Rustと永続PTYを作ってから接続する。全体はactive/PARTIAL。
- 初期open追加5/56962も初期/横移動報告の欠落だけ有効red（Nativeは未作成[New]・BOMのみ0L/3B）。新Rust8は6失敗/2対照成功。起動loadへ接続した初回76921は7成功/1失敗で、新BOM fixtureがoptions.bomを設定せず非空fileとして構築していたため、BOM flagを明示してNative観測どおり0L/3B期待を保った。HOME用fieldの最初の84994はPathBuf未importのcompile voidで、型を完全修飾してvalid40358へ分けた。validは元8成功/表示名2失敗。純粋なHOME入力をRootから渡し、path component境界で報告名だけ短縮して新10/9618を全成功、Main buildも成功。
- 元3/82133と追加5/81633の修正後再比較は全phase/保存/元file/端末復元でterminal0。ただし補助probeの出力先をred/greenで共有してしまい、初回3+5のred full raw JSONは上書きした（元metadata/logは保持し、原本復元とは扱わない）。今後は各labelのfull観測を独立保存する。前commitのSHA固定debug binaryがarchiveに残っているので、永久15条件をその本体でも別baselineとして検証する。現在の永久15/69498ではHOME境界/cwd短縮/字下げと幅20/40/同80のWINCHを追加している。
- 永久15/69498は14成功、cwd-childだけ初期/横移動報告がNative「~/source」対Root「source」でterminal1。全原本を/tmp/rust-vim-startup-report-first15-*へ独立保存。Nativeはbuffer名のcwd短縮と初回報告に使う起動引数の表記を分けている。既存startup_filenameとそのassertを保持し、Rootから起動引数の元表記を別の中立PathとしてEngineへ渡す。新Rust1/72685も旧10成功/1表示名失敗の有効red。手動editがこの元表記を継承しないこととbuffer pathの保持も検証する。
- 起動引数の元表記を報告へだけ使う修正で新Engine11/55476が全成功、Main buildも成功。永久15/9225はHOME/cwd/字下げ/空/BOM/DOS/noeol/readonly/未作成と幅20/40/同80のWINCHで全phase・独立保存byte・元file・exit/復元を一致させterminal0。出力先を分けた旧464c55c本体のbaseline15/75188は全15が初期/横移動の報告だけ失敗、保存/元file/復元とCtrl-L後は一致した別の有効red。初回3+5rawを復元したとは扱わず、別JSONとmetadataで保持する。CIへ15を追加し、新11を含む予測1784Rust/全8gateの後、同じ本体で旧25群と新15を検証する。
- 初回全8gate52719はfmt/clippyと起動設定14成功後、旧direct_save_crashes_leave_a_complete_old_copy_in_a_durable_backupの既存5秒通知待ちでTimeoutとなりterminal1。保存実装/旧test/Coreは基点と同一、当該testはEditor/起動経路を呼ばない。システムのIO pressureは観測時avg60=17.34%だったが、初回のstage/停止syscallは未採取なので原因を断定しない。同じ3test/並列既定/入力/5秒をstrace付きで診断67406すると全成功2.56s、0.25秒超のsyscall記録もなし。元失敗を隠さず保持し、全8gateをfsync/fdatasync記録付きで実行して、再停止した場合に同期時間を確認できるようにする。既存assert/閾値/並列/全corpusは変更しない。

- 最終2全8gate9121は1784Rust/失敗0/ignore0でterminal0。実fsync/行同期をstraceで記録し、旧direct-saveを含む既存corpus/閾値/並列を保持した。806hash（current805+旧baseline debug1）/実entry41本を固定し、旧25群+新startup15を26handleで開始。元handle一覧/tmp/rust-vim-startup-report-final2-handles.jsonを保持し、全回収まで本体/observer sourceの変更・再buildを行わない。
- 最終2 interactive20/49318は元19条件成功後normal-macroのpost/ACK/following0/1でterminal1。保存/元file/復元は一致し、Native空footerに対してRootが初期file報告を復活させた。追加lifetime6/89633はcommand-record/recordで同じ復活を再現。RendererのMessageCacheが、フレームの間に開始・終了した記録のcmdline破棄を知らず、空footerへ以前のfile情報を戻す。macrosの記録終了はechoを消すがcmdline再描画世代を更新しないためで、既存の世代で通知できる。別のi+ESC後150msのMode表示差も観測されたが、旧464c55c本体のbaseline6/90003でも同じINSERT差があり、今回の報告追加によるものと混同しない（他のmoved画面は旧本体で一致）。この6は追加診断であって成功群へ算入しない。記録のbatch/中間frameと同一行移動対照を新Viewテストへ準備し、全26回収後に修正する。
- 最終2の全26handleを元handleで回収し、startup15を含む25群がterminal0、interactive20のnormal-macroだけterminal1。全806hashは前後一致。変更前snapshot/元全結果を/tmp/rust-vim-startup-report-before-recordingへ928fileのSHA付きで保存してから修正を開始。新View2/7935は同一行移動対照1成功・中間frameなし記録終了のfooter1失敗で有効red。macrosの記録終了に既存command_line_redraw_generationの加算1行を追加し、Rendererの既存世代比較で旧message cellを破棄する。Core/Root入力/interrupt_input/旧assertを保持する。永久startupは元15を前置assertに残し、record/command-record2を追加した17へ拡張する。
- 記録終了世代の修正後、新View2/87299とEngine11が全成功、Main buildも成功。元15を前置に保った永久startup17/70532と元interactive20/55494が全phase/独立保存/元file/復元でterminal0。通常macro中断時の旧assert/keys/corpusは不変で、表示cacheの古いfile報告だけを破棄できた。最終3の全8gate（予測1786Rust）をfsync記録付きで行い、その後807hash/実entry41本を固定して旧25群+新17を検証する。
- 最終3全8gate38883は再び旧direct-saveの5秒通知待ちでterminal1。今回はstraceで子137786が連続8回のfsyncに計4.483562s使い、9回目のfsync(7)を08:18:15.340109に開始したまま08:18:15.910255のSIGKILLで終了したことを確認。初回52719はstage未採取のままだが、今回の通知不達は保存段階へ達する前の実kernel同期待ちである。testの5秒は変えず、同期も省略しない。直前のEngine再buildは全targetの再linkを伴う一方、前回1784成功時/同3testのstrace診断ではこの待ちがなかった。compile直後のI/O負荷が関与する可能性はあるが、初回原因の断定や保存code修正済みとは扱わない。trace原本/失敗logを保持し、I/O pressureを別記録して、code/assert/閾値/並列/全corpus不変の最終4を一度確認する。再度止まる場合は成功まで繰り返さず未達として診断を続ける。
- 最終4全8gate66416は1786Rust/失敗0/ignore0でterminal0。初回52719/最終3の保存Timeoutは失敗のまま保持し、後者の8回fsync計4.483562s+9回目で期限killのtraceを別証拠にする。保存code/旧test/Core/5秒/並列不変での今回成功を、過去失敗の修正や原本復元とは扱わない。最終4の807hash（current806+旧baseline debug1）/実entry41本を固定し、旧25群+startup17を26handleで開始。handles/frozen/jobsは/tmp/rust-vim-startup-report-final4-*、runnerは/tmp/rust-vim-native-regex-startup-report-final4-*。全完走回収まで本体/observer source変更・再buildしない。
- 最終4 read15/18580はtall-spaceのfollowingだけでterminal1。Nativeの全phaseは最終2の成功時と一致し、RootはSPACE後250msのsnapshotが再描画途中（footer空）で、その画面を見た次ack callableが空入力を選び、次phaseでACKへ到達していた。本文/保存/元file/復元は一致。全原本は/tmp/rust-vim-startup-report-final4-read15-red.jsonへ独立保存。追加の制御遅延診断67566ではSPACE投入前にRootをSIGSTOPし400ms後CONTして同じ採取競合を再現した（barrierなしfollowing不一致）。同じ入力/元10秒wait/全画面assertで、tall-spaceのSPACE後だけliteral Press ENTER待ちを入れた対照は全phase/独立byte/復元一致。raw/全対を/tmp/rust-vim-startup-report-read-completion-probe.jsonへ保持する。observerの任意following_readyを追加し、この条件だけ既存の完了promptを待つ予定。他の25群とRust source/本体は変えず、全26回収後にsource2fileだけ変更しread15を再検証する。待機上限/固定pump/旧corpus/比較項目/byte期待は保持する。

- 最終4は全26handleを回収し、startup17/69072・interactive20/98111・more26/16747・print21/10395・ACK13/97504・wrap30/13069+resize7/17762・生成22/18021・準備8/89091・history36/7569・矢印12/19053+33/10735・raw40/5733・mapped55/57147・境界12/18306・hint/61430・UI/20224・paging/96714・Normal/11192・read/98246・IO/81974・address29/92175・footer7/31623・context30/9579・edit15/99297の25群がterminal0。read15/18580はtall-spaceのfollowing採取だけterminal1。807hashは全群前後一致。全metadata/元collected・source2file/失敗原本を/tmp/rust-vim-startup-report-before-observerへ59fileのSHA付きで保存し、その後でobserverを変更した。
- observerのfollowing_readyは元の10秒waitを使い、既存の件数式上SPACEで全40件を終えるtall-space/wide-spaceだけACK完了を確認する。固定250ms pumpと元15条件・keys/全phase/byte期待・既定のobserver本体は保持する。制御停止v2/32022は新APIなしでfollowing差を再現、新APIありは全phase/独立byte一致。最終5 read15/14407も全15を一致させterminal0。807hashのうち変更はobserver2だけ、Rust source/実entry41を含む805は最終4と同一。追加snapshotを省略せず、元Native全15phaseを前候補と照合して保持した。
- 最終監査PASSED_STARTUP_REPORT_COMPONENT_GATES/verification_errors=[]/running=[]。14fileの変更、Root追加は中立Path入力2行だけ、macro追加は既存cmdline世代の加算だけ。Core/Ex/Root入力・interrupt_input・旧Rust assert/CI順序・依存/人待ち、Native baseline15/記録2と永久17、1786Rust/全8gate・同じ41entryの26群を照合した。初期file load報告のみ[x]、既存Esc差とfile MVP全体は[ ]。証拠は/tmp/rust-vim-startup-report-final-464c55cへ変更前snapshot・失敗/void・全traceも含めSHA付きarchiveとして保存する。
- archive保存は2,150file/5,352,386,980bytesを全SHA照合して完了（progressへの本追記分はmanifestへ反映する）。全goalはactive/PARTIAL、最新commitのclean clone release/性能/fuzzやM3-M5の通過は未達のまま。次は初期open後のEsc表示の時刻経路と、設定で作成したbufferのfile報告をNativeから診断する。

### 同一raw readのInsert開始とEsc先行表示（作業中）

- 基点129e5df。前turnは初期file load報告とbatch記録終了の表示回帰・More/read完了観測をcommitし、1786Rust/全8gateと同一本体の26群を検証したため進捗あり。作業指示/progress/cleanを再確認。現HEADの追加probe9643はi+ESCを1packetで送り、150msのNative空footer対Root -- INSERT --を再現した有効red。全phase/保存/元file/復元とrawは/tmp/rust-vim-escape-packet-red.jsonへ独立保存。Root InputState.timerがreadyなiを処理する前にNormal時の1000ms期限を予約し、i後はtimer_dirty=falseで25ms previewを再評価しない。分割readの旧12対は先にInsertへ入ってからESCを受けるため、この経路を通らない。
- 新Rust4/52592は全失敗の有効red。i+ESCの25ms preview、iZ+ESCで同一read本文変更を踏まえた1000ms維持、Normal l+ESCと遅着OD完成の対照を追加した。既存の部分CSI+readyキーのtimer契約/旧assertを保つため、未確定の単独ESCかつreadyキーがある場合だけ、旧期限を無効化してtimer_dirtyを維持し、先頭キーの処理後に時限を決める。新fieldやEngine/decoder自体の変更は加えない。Root全libテスト/CLI buildを実行中。全goalはactive/PARTIAL、Esc項目は最終結果まで[ ]。
- Root lib74/31991とCLI buildは成功し、元の150ms probe16574も全phase/独立byteでterminal0。永久26の初回17288は元12成功後、追加packet-zero-TrueのNative保存bc対新fixture期待ZZabcで停止した。full rowをassert前partialへ保存済み、/tmp/rust-vim-escape-packet-first26-partial.jsonへ独立コピー。observerはcommand内ESCがあれば追加1.1秒pumpするので、初回の新fixtureは先行表示中でなくESC確定後を採取したvoidだった。「Nativeが同一packet Escを即確定する」との説明は観測時刻の誤認として訂正する。元の150ms probe/rawは別出力先で保持して有効。
- NativeのGDB診断50687はInsert状態でESCがvgetorpeekへ渡ることと最終bc保存を記録。追加44114はtimedoutが最適化で取得できずgdbが終了したvoidで、元診断のJSONは上書きされずtrace/logを別保持した。getchar.cの25msプレビュー/その後の通常waitと、observerの追加pumpを確認して、補助observerへsettle_command_escape=Trueの既定を追加し、新packet条件だけFalseにする。旧12のsource/keys/assertは完全な前置のまま保つ。terminal_codes付きRootはCLIでなくterminal-app-driverを使うので、その例も2720で明示的に再buildしてから26を再検証する。
- 追加待機を明示したvalid26/61765は元12と新packet14の全phase/保存/元file/端末復元でterminal0。新packet条件はi/A・tab/全角/折返し/記録と遅着code復帰/期限終了を含む。新しい本文変更2条件だけtimeoutlen=6000で先行表示しない期間を保持し、既存の1000/25ms条件・閾値・コーパスは不変。新条件の追加pumpをFalseにした以外、元observerの既定Trueは従来どおり1.1秒settleする。RootのCLIとterminal-app-driver両方を更新して比較した。新4を含む予測1790Rust/全8gateを行い、その後同じ41entryで旧26群を検証する。
- 最終全8gate74253は1790Rust/失敗0/ignore0でterminal0（fsync記録付き）。807hash（current806+旧129e5df baseline CLI1）/実entry41本を固定し、新26を含むhintと旧25群、計26handleを開始した。RootのCLIとterminal-app-driverを含む実entryを全8gate後に固定し、helper/NativeもSHAへ含める。元handle一覧/tmp/rust-vim-escape-packet-final-handles.json、frozen/jobsとrunner metadata/logを保持し、全回収まで本体/observer source変更・再buildしない。
- 全26の待機中、独立した次残件のNative観測を行った。起動設定normal! iZ+既存2行argumentの最初76903は、Native起動時のEnter待ちを未処理のままZ行を待ったfixture void（unexpected raw保存）。ACKを処理した観測専用v2/67061はNative保存Z\nlast\n対Root Z\nとなり、初期/移動/再描画/保存の有効差を採取した。/tmp/rust-vim-config-created-report-v2-probe.jsonへ全Native/Root raw・元file/復元を保持し、元fileと終了/復元は一致。既存の設定作成buffer経路は報告だけでなく、既存argumentの後続行を保つ読込の差がある。今回のEsc修正とは独立で、未完了file MVPの次診断へ回す。本体/observer/閾値や今回の成功条件は変更していない。

- 最終26群: more26/90470・read15/17476・print21/63615・ACK13/61062・wrap30/73001+resize7/75167・生成22/71145・準備8/34427・interactive20/37450・history36/20949・矢印12/24290+33/84093・raw40/64291・mapped55/20668・境界12/45480・hint/45903（新preview26含む）・UI/90230・paging/29589・Normal/44857・read/39022・IO/53688・address29/25104・footer7/8523・context30/22056・edit15/53427・startup17/89784が全て元handle terminal0。全807hashは検証開始時と一致、実行中なし。最終監査では新Root4/全8gate・1790Rust、CLI150ms元Native oracleと旧preview12全phase/キーを保持した26、旧全群、Root timer以外の既存方法/全assert・helper既定/CI/依存不変を照合する。次のcfg-created既存file末尾欠落1は別の有効redに保持し、file MVP全体を閉じない。
- 最終監査PASSED_ESCAPE_PACKET_COMPONENT_GATES/verification_errors=[]/running=[]。7fileのみ変更、新Root4/旧lib70の保持・元12source完全前置・Native元12/CLI元oracle・Root timer以外/Engine/decoder/Core/旧assert/CI/依存不変を確認。807hash/実entry41本と26群terminal0を照合した。証拠は/tmp/rust-vim-escape-packet-final-129e5dfへSHA付きで保存し、初回追加fixture voidとGDB void、別のcfg-created有効redも成功証拠と分けて保持する。全goalはactive/PARTIAL、次は既存argumentの後続行読込の差を診断する。
- archiveは979file/2,674,374,077bytesを全SHA照合して保存完了（progressへの本追記分はmanifestへ反映する）。Esc項目だけ[x]、cfg-createdの既存file末尾欠落とfile MVP/M3-M5/latest clean clone release/性能/fuzzは[ ]/未達のまま。CI/夜間/端末の既存人待ち以外に人待ちは追加しない。

### 設定作成bufferと既存起動argumentの遅延読込（診断中）

- 基点bf9ac28。前turnはEsc修正をcommitし1790Rust/全8gate・26群を完走したため進捗あり。作業指示/progress/cleanを再確認。Native -i NONEのheadless6/追加9を実行し、単純な設定終了後の末尾合成では複数設定コマンド/undoを再現できないと確認した。GDBのNative2条件は文字挿入がml_replace_len、oがml_append_flagsからopen_bufferを呼ぶ実スタックを採取。最初の準備済み行操作の途中に読込が入る。Rootは設定終了後にversion!=0ならpath/metaだけを関連付けるため、既存fileの後続行を一切読まない。
- 永久PTY11の最初30212はplain対照成功、insert/openの保存差を採取後、two-commandsのNative期待byteで停止。headlessはfileio.cのexmode_active分岐で読込後cursorが末尾になるため、通常端末の後続コマンド位置へ流用したfixture voidだった。partial全原本を/tmp/rust-vim-config-tail-first11-partial.jsonへ保存し、headless期待はそのまま別JSONへ保持する。通常端末ではcursor先頭となる契約に合わせ、two-commands/101ASCII/Unicode後続のPTY期待を別に固定してvalid11/22543を実行中。既存test/corpus/productionは変更しない。
- docs/startup-lazy-load-plan.mdへ実スタックと既存コードに基づく設計の未検証点を記録した。設定前の単純openや設定後の末尾合成を実装せず、準備済みNative行操作と非同期Loadの停止/再開を先に設計する。Native11の独立byte条件を新scriptへ固定し、Rootの有効redを保持する。現在のscriptはTODO(agent): UNVERIFIEDの未実装回帰で、CIへは未登録。file MVPと当該checkboxは[ ]、goal active/PARTIAL。

- valid11/22543はNative全11の独立期待・元file/終了/復元を通し、Rootはinsert/open/two-commands/repeat-open/ascii-101/unicodeのsavedだけ6不一致、残る5対照は一致してterminal1。追加--native-only/67926は全11を別出力先で通してterminal0。これは未修正の差の固定であり、Root11成功や画面一致へ広げない。既存全8gate9991は1790Rust/失敗0/ignore0でterminal0、production/旧assert/CI/Native旧群のsourceは不変。新scriptのmarker1は遅延読込未実装と対応し、CIへ隠して登録したりcheckboxを[x]へ変えたりしない。
- 診断監査PARTIAL_STARTUP_LAZY_LOAD_CHARACTERIZATION/verification_errors=[]。5fileの診断/回帰/計画だけを変更し、既存全source/test/CIと前commitの807hash/実entry41本は同一。Native11の独立byteと再実行gold、Root6保存差/5対照、全22終了/端末復元・元file不変、Native実stackを照合した。marker1と計画のUNVERIFIEDは未実装6件/停止境界の未確定へ対応する。Root実装の成功として扱わず、証拠を/tmp/rust-vim-config-tail-characterization-bf9ac28へSHA付きで保存する。
- 診断archiveは53file/111,676,872bytesを全SHA照合して保存完了（本progress追記分はmanifestを更新する）。production未修正、Native11/Root6不一致・5対照と設計の未検証点を残して局所的な診断/回帰固定をcommitする。次は計画の最初の実装単位である準備済み行置換/行追加とLoad停止・再開へ進む。全goal active/PARTIAL。


### 起動argument遅延読込のEngine待機・再開（作業中）

- 基点2d4d8eb。作業指示/progress/計画を再確認し、coding-implementに従って最初の実装単位をEngineへ限定した。RootStartupからは未使用で、CLIの既存6保存差を直したとは主張しない。新4/42927はarmの状態保存だけでLoad要求欠落の全red（exit101）。初回32892はByteText::findが存在せずbuild失敗、既存split APIへ訂正。次36530は行置換/undo/staleの3成功・openのLinewise行数assert失敗。Loadedと追加1行を一括TransactionにするとCoreの整合検査と矛盾するため、Coreを変更せずSave読込＋Continue準備済み行操作へ訂正し、35547で全4成功。
- 新10と追加2を合わせたEngine12は全成功。読込前の本文不変、同じnormalのG/x再開、o/undo、stale、dot repeat、未解読byteの後続行、無変更i、disarm、cancel＋Interrupt後の遅着応答、読込失敗、options/metaを検証した。古いassert/Corpus/依存/閾値/並列/ignoreは変更しない。全8gate component-v1/35942は1802Rust/失敗0/ignore0でterminal0（releaseも成功）。Native pin48570754と元wrapper/helperを保持した。
- 旧26群を809hash/実entry41本固定で開始。元handles/frozen/jobsと上書き前176JSON/972341506bytesを/tmp/rust-vim-startup-lazy-engine-component-2d4d8ebへ保存し、各wrapper metadata/logはstartup-lazy-engine-final-*とした。別の起動設定11/root-red/19830はRoot未接続なので前段と同じNative11成功・Root6保存不一致/5対照を予測し、全rawを独立した/tmp/rust-vim-startup-lazy-engine-root-red.jsonへ保存する。これを修正成功へ数えない。全回収後にSHA/旧assert/新12と未実装marker/計画を監査してEngine単位だけcommitする。

- 旧26群の実行中に、独立のNative通常PTY状態probeを追加した。初回35097は起動ACKを処理せずundoで10秒Timeout（fixture void）。この補助probeは結果保存を末尾だけに置いてしまい、初回undoのraw/stateは一時directory削除で失われた。初回script/metadata/tracebackは残すがrawを復元済みとはしない。v2はACKを一度処理し各pumpでpartialを保存、undo/insert/先頭空白ASCII/先頭空白Unicode/O/Insert内Enterの全6をexit0・端末復元trueで採取した。undoは空かつmodified=0、OはZ/abc/next/last、Insert内Enterは空/Z/next/lastとなる。最後はoのabc/Z/next/lastとは異なるため、現在のEngine試作の全Enterをappendとする分岐を次のred testで確認して直す。旧26の809hashをまだ保持し、回収前にsourceは変更しない。

- v1の旧26群をすべて元handleでterminal0まで回収し、809hashの前後一致と実entry41を確認した。runtime/source/Native/helper809file/2331835018bytesをruntime-v1へ全SHA照合して保存し、旧26の生成JSONもafter-v1へ保存した後、初めてmain sourceの変更を再開した。
- 固定中の本体を変えないため、local cloneのsandboxでNative状態4条件をEngineの1 testへ固定した。clone完了前に開始した最初のcargoはworkspace manifest不足で失敗したfixture void、次はEditor::cursorの返値をPosと誤ってbuild失敗（実際はtuple）。いずれも別logへ保持し、挙動redへ算入しない。型を訂正した有効enter-redは旧12成功・新1だけInsert内Enterでabc/Z/next/last対空/Z/next/lastの失敗を再現した。append_atはLinewiseのo/Oだけに限定し、通常Enterは準備済み先頭行置換として適用する。先頭空白ASCII/Unicode・Oの本文/cursor対照も同じassertへ残し、undoの未変更状態assertを追加した。sandbox13とmain13は全成功。loading/testの2fileだけをmainへ移し、v2全8gate/66484を開始した。次は最終809hash/実entry41で既存全26と新11の期待redを再確認する。

- v2全8gate/66484は1803Rust/失敗0/ignore0でterminal0。main13も全成功。最終809hash/実entry41を固定し、旧26群をstartup-lazy-engine-final2-*、新11の期待redをroot-red-v2/58236で開始した。新11は予測どおりNative11成功・Root6 saved差/5対照、元file/全22終了/端末復元が一致してterminal1。元handle一覧final-handles.jsonと回収結果final-collected.jsonを保存し、全回収までmain本体/observer変更・再buildをしない。
- この待機中の独立作業として、sandboxのRoot testsだけに既存argumentの最初の挿入・同じnormalのG/x再開と、次のnormalがloaded tailを使う2件を追加した。35089は旧14成功・新2がLoad要求欠落で失敗。sandboxのStartupへ一度だけarm/終了disarm/中断cancelを接続する試作は新2成功、旧12成功、従来のfake missing argument/undoの2件が外部Loadを出して失敗した（旧assertは不変）。これは未完成の次段prototypeで、mainへは移さない。patchをnext-root-tests.patch / next-root-armed-prototype.patch、全logを独立保存した。missingはRoot I/O境界で処理し、metadata NotFoundだけで回復情報を飛ばさず、回復候補確認と中立な空Loaded生成を共有する必要がある。recovery::findはbackup本文も読むため、巨大backupの同期読込をStartupへ入れない候補走査の分離が次の設計点である。一般の設定内名前参照/read/write/置換/putや報告ACK、失敗継続も未検証のまま。main Root/旧tests/CI/sourceは一切変更していない。

- 次段sandboxで回復候補の走査をvisit_candidatesへ分離し、既存findは同じ走査順でbackup本文を読む。has_candidateは一致候補で止まり本文を開かない。missing_startup_fileはmetadata NotFoundかつ回復候補なしの場合だけ既存の空Loaded constructorを共用する。Engineの要求所有を照合し、Root Startup内でこの応答を完了させる試作はRoot16を全成功にした。load5/recovery7と合わせた28件もNative pinでterminal0。候補検出の追加1はoriginalをdirectoryにした独立対照で本文を開かないことを確認。最初はfixtureのbackup modeがtempfile既定値で700でなく候補対象外となったため失敗したvoidであり、既存direct::backup_directoryと同じ.permissions(700)をfixtureへ指定しassert不変で通した。初回logも保持する。
- sandboxのall-features CLI buildと通常PTY11/15559はNative/試作Rootの全saved期待・元file/終了/復元でterminal0。764個のsource/CLI/Native/observer/screenの別freezeを保存し、main final809とは混同しない。初期/ACK/保存前の画面は保存するだけで一致をassertしていない。これはnext-root-missing-prototype.patch（mainへの正確な5file差分）として残す未統合の次段実装で、mainのRoot6保存差を修正済みとは扱わない。設定内の早期名参照/置換/put/codec/mark/失敗継続、UIの所有と全gate/既存PTY群は次段で検証する。
- 最終v2全26を全て元handleでterminal0まで回収。more26/53448・read15/21290・print21/46789・ACK13/23316・wrap30/57313・resize7/60344・生成22/78438・準備8/75382・interactive20/83939・history36/2469・矢印12/51030と33/8887・raw40/84299・mapped55/26568・境界12/39468・hint/70089・UI/76015・read/10949・paging/80523・Normal/93715・IO/66346・address29/82737・footer7/10648・context30/58753・edit15/82121・startup17/16075が全成功。main Runtime/Source/Native/helper809hashは前後一致、実entry41。oldassert/Native元gold/元corpus・閾値/並列/CI/依存/一般interrupt_input/Core/Rootは不変である。
- 最終監査PARTIAL_STARTUP_LAZY_LOAD_ENGINE_COMPONENT/verification_errors=[]。変更7file（Engine4、新test1、文書2）だけを照合し、新13/1803Rust/全8gateと固定した最終26群、新11の期待red6/対照5、Native状態6の期待と端末復元を確認した。既存のTODO(agent): UNVERIFIEDはRoot未統合のscript1件のまま、当該checkbox/file MVPと全goalは未完了/activeのまま。原本と失敗/void、main両runtime、次段prototype/独立証拠を/tmp/rust-vim-startup-lazy-engine-component-2d4d8ebへSHA付きで保存し、Engine単位だけをcommitする。

- archive初回保存は3081file/7699996596bytesを全SHA照合して完了。main v1/v2の両809、prototype別764、旧/最終全26handleの結果、新13/red・build/fixture void・補助Native初回raw/state保存漏れの記録を含めた。本追記分と最終監査結果はmanifestを更新する。mainのEngine単位だけをcommitし、Rootへの正確な次段5file patch/未統合試作は別に残す。file MVPと全goalは未完了/active、次はRoot試作の失敗/取消/明示edit/codec/表示ACK所有を詰め、統合単位として全検証する。


### Rootの起動argument読込・初期報告の統合（作業中）

- 基点508a263。保存済み5file試作をmainへ導入する前にRoot追加2を再実行し旧14成功/新2のLoad要求欠落で有効red。導入後main基本Root16/load5/recovery7が成功。Native/試作Root11の保存一致だけでは、Nativeの画面先頭の読込報告とEnter待ち、undoの連結/保持、空Insert後のfileinfo消去が未実装だったため、Root3を追加して16対照成功/3redを確認した。
- file読込成功情報をEditorの所有付きqueueからRootへ渡し、設定中のreadのみ最終Startup outputへ使う。次の明示editは前のreportを置き換え、normalのundo報告はsource errorと区別して同じ行へ連結する。既存command-line redraw generationで空Insert等が消した後置fileinfoを消す。初期画面前のOutput originだけblank canvasへ描画し、ACK時に保持するmessageを本文cursor用の既存経路へ戻す。一般HistoryOutput/一般interrupt_input/Coreは変更しない。Root19とView3が通った。held typed keyは初期ACKへ順に渡すため、旧typed Qのassertも保持する。
- Native補助empty2は、empty Insert後のGxが既存fileへ作用せず最終通常loadすることを確認。補助fileinfo5はmotion/空Insert/明示same/other/insert後otherの所有を確認。幅初回2は80列固定parserで誤観測したfixture void、v2はcommand-wrap-screenの元のdimensions入力で20列のprompt2行/cursor19,2と40列のprompt1行/cursor39,1を記録。初回もraw/全JSONを保持し、成功へ数えない。
- 元11 source/byte期待を前置のまま残し17条件へ拡張。最初ui17-before-wrap/63849は元11+追加5が全field成功、width20のinitialだけ差。幅修正後ui17-wrapped/46559は全17をNative/Mainのinitial/全ACK/before_save/cursor・独立保存/元file/終了/端末復元で一致させterminal0。time/CLOCK_REALTIMEだけを固定するC fixtureを両子processへ渡し、undoのwall-clock境界を揃えた。単調時計/入力deadlineは固定せず、RustのSystemTime=1000と実Instant待機20ms進行を対照した。C source/compiled hook SHAも観測へ保存する。
- Native Directory2は保存ZとZ/Yで、mainのdirectory-red/20254は保存だけ2差。Native fileio.cはdirectoryをNOTDONEとして返し、ml_replace_lenはFAILだけを止めるため、準備済み挿入を続ける。一方permission2は保存空と空/Yで、元fileのmodeを子process終了後に復元して原本を比較した。readfileのFAILで最初の挿入が破棄され、W10/readonly警告を伴う。これをDirectoryと同じ成功/失敗に丸めない。Engineの既存hard failure testは保持し、skip通知2は旧13成功/新2redで固定。Rootのread failure後の余分なLoadは19成功/新1redで再現した。
- Root I/Oのdirectory/回復候補保護/通常fileの3 testを追加。初回はByteTextとstrの比較型違いでbuild失敗（io-status-build.logへ保持）であり挙動redへ数えない。.as_str()へ訂正したio-status-red/80696を実行中。Core2 red/Root retry red、Native Directory/permission原本と、すでに成功した17を区別して保持する。まだCI追加やcheckboxの完了印には進まない。

- skip通知2は旧Engine13成功/新2redから15全成功へ。Root I/O3はDirectoryのみNOTDONE・回復候補ありなら省略しない・通常fileは従来configured readerへ通す独立条件で、型比較の初回build voidを保存後に2対照成功/Directory1redを確認してから全3成功。appのstartup Load所有を照合し、このRoot workerの分類を渡す。Core/Engineにfsを入れず、旧hard error test（prepared操作を破棄しmessageを保持）を不変にした。Rootのfailed readの余分なLoadは19成功/新1redから修正し、取消後に新しい通常Loadを待ちながら古いLoaded/skipを無視する対照も加えRoot21成功。
- ACK中の文字Ctrl-C2は最初から全field一致した。OS SIGINTだけでNativeがACKするという初回の前提は誤りで、ack-sigint/94338はNativeで10秒Timeoutのfixture void（unexpected raw/全画面保持）。v2はOS signal後の画面と、続いて両方へ同じEnterを送った画面を比較し、RootだけがEnterを捨ててNormalの終了案内を出す2redを再現した。Root controller1も21対照成功/新1red、Readerの隔離testもEnterがInterruptへ変わる有効red。初期ACK（More以外）ではReaderがOSシグナルを消費して実入力を保ち、Rootの同originもsignalを無視する。文字のCtrl-C、More、一般interrupt_inputの規則は保持した。Root22とReader helperが成功し、永久23の全fieldが一致。保存済み旧508a CLIのbaseline23は21条件で差/2対照一致・元6保存差を再現しterminal1、修正の成功と原本を分ける。
- 新Readerのsignal検証を独立child testで追加したため、Root lib79は旧prefetched_eofの2回目read falseで78成功/1失敗。strace再現も同じ78/1。現在の失敗ではsocketpairが1794362857.665343、別threadのcloneが.665406、親writer closeが.665689、EOF側pollが.665815〜.666019にTimeout、子382668のexecが.671765という実順序を保存した。独立kernel probeもCLOEXEC writerが子に残る間の非EOFと、明示shutdownなら即EOFを対照した。過去progress4693の注意書きを見落としていたため、新assertを既存MessageSignalsの隔離childへ移し、旧EOFのsource/入力/assert/並列度を変えず修正。独立test1は新helperとして同じassertすべてを元child末尾で実行し、旧signal復元/More/生成/resize等のassertと順序を保持する。shared-signal/13153でlib78全成功、Root22も全成功。以前のsingleton EOFの継承者まで特定・解決したとは扱わない。
- 23条件はnative/Mainの全画面/cursor/ACK/byte/元file/復元で全一致。長い名前の初期報告が省略されない懸念を補助2で調べたが、Nativeも80/20列とも左省略しRootと一致したため、コードは変えず永久25へ追加した。元11/17/19/23を各前置のassertとデータのまま保ち、25全成功。C clock fixtureのPython自己対照も加え、CLIの時計やtimer実装は変えていない。CIの元列を不変に新25を1行追加し、scriptの未実装markerを削除、Root I/Oにはpermission/readonly/W10のDEFERRED1を残した。
- 全8gate/32223は1820Rust/失敗0/ignore0でterminal0。812hash（実entry41・fixture hook1含む）を固定し旧26+cfg25の27群を開始、handles/frozen/jobs/collectedを保存。変更前176JSON/972340038bytesも保存し、実行中はmain source/observer変更・再buildをしない。More26/74517はcontrol/wider成功後shorterのRoot終了待ちで、predicate側poll Noneとassert側poll 0の間の成功終了競合によりterminal1。unexpectedのraw38910bytes/geometry/exit0を保存したが、そのcaseのsaved/source/restore測定はreturn前で未回収。製品の失敗と断定せず、元10秒/全入力/phase/独立byte/復元assertを保持してexit専用の単一poll待機へ修正する予定。全27回収後にobserver1だけ変更し、利用するmore26/resize7/print21/ACK13を検証する。
- 最終27の待機中の独立診断first-operation/63488はNative/Root8を採取（期待byte未定義の観測なのでterminal0を成功判定と呼ばない）。Ex substituteはNative Z/next/last/end対Root Z、read otherはNative abc/other/second/next/last/end対Root空/other/second、read %はNative abc/abc/next/last/end/next/last/end対Root元fileだけ。dd/rZ/ccZ/J/>>は同じ保存byteの対照だった。全raw/initial/ACK/before_save/元file/復元を/tmp/rust-vim-startup-root-first-operation.jsonに保持し、Rootの早期filenameとExの行操作境界の次段へ回す。今回の25成功やfile MVPの完了へ数えない。

- 初回27群を元handleで全回収し、26成功/More26の終了待ち競合1失敗を確定した。812hashの実runtime/source/Native/helpersをruntime-before-observerへ全SHA照合保存後、共通observerの終了待ちだけを単一pollへ変更。画面待ち/入力/全比較/保存期待/元10秒は不変、例外時のsaved/source/restored診断だけを追加した。AST制御probeは旧処理が正常終了0を拒否し、新処理が受理すること、非zero17と10秒deadlineが維持されることを確認。他811hashを変えず影響するMore26/17891・resize7/97025・print21/52002・ACK13/69021が全terminal0。初回shorterの保存/復元assertと完全なNative行は未回収のまま保持し、後の成功で原本復元済みとは扱わない。
- 最終監査PARTIAL_STARTUP_ROOT_INTEGRATION/verification_errors=[]。変更21fileを限定し、他のtracked source/test/依存/CI、Root旧14/Engine旧13の完全な前置、旧appの全test本文（新field既定値以外）と元signal childのassert/順序、CIの新25の1行以外を照合した。最終25のinitial/全ACK/before_save・cursor/保存/元file/終了/復元と独立期待、baseline23のNative全field、元11のNative保存goldを確認。旧CLIの21差/2対照と元6保存差を保持する。812の最終SHA/実entry41/clock hookと1820Rust/全8gate・初回27の26成功/観測競合1失敗・影響4群成功を照合し、実runtimeと全metadata/log/raw/制御probeを同archiveへ保存する。permission DEFERRED1、file項目[ ]、計画PARTIALと全goal activeを維持する。
- archive初回保存は2557file/7,623,385,517bytesを全SHA照合して完了。修正前後の各runtime812、上書き前176JSON、初回27と影響4群の全metadata/log/raw、新25/baseline23・有効red/fixture void/EOF trace/制御probe・次段の未解決8観測を保持した。本追記と最終監査・commit metadataを加えてmanifestを更新する。過去のEngine単位と未統合prototypeの原本は前archiveのmanifest SHAで参照し、原本喪失や未復元を補ったとは扱わない。局所単位だけをcommitし、次は早期filenameと最初のEx行操作の有効redを追加する。


### 早期argument名とExの最初の行操作（作業中）

- 基点1bd3824。前turnはRoot統合のcommit・1820Rust/8gate・初回27/影響4の回収・2558file/7,623,386,363bytesの最終archiveまで進んだため進捗ありと分類。現在のclean treeと作業指示/progressを再確認し、coding-explore/debug/implement/planの順で次の残件を調べる。人への質問/外部送信/agent委任は行わない。
- 新しい通常PTY6診断（early-name-baseline/34821）は全観測を採取してterminal0、成功判定ではない。Nativeのedit %/#1/%:pは設定内で既存fileを開くが、Rootは名前展開エラーを出して後置openするため画面に3差。readの既定名/%/#1はRootが既存argumentを参照できず、Nativeの2回読込とは保存3差もある。全raw/ACK/元file/終了/復元を別JSONへ保持した。
- Root新1は旧22成功/名前展開エラーの診断付き画面1red、Engine新3は旧15成功/予約名getter欠落の3red。既存startup予約とpending要求のpathをbuffer番号/%/#特殊register・名前lookupのfallbackで使う局所変更後、Root23/Engine18が全成功。実name tableへ先に登録したり本文を開いたりせず、既存disarm/cancel寿命を維持する。CLIをbuildし、同じ6条件を別出力へ実行中。次はreadの最初の物理append境界をNativeの空/失敗/0address/undo等で診断する。
- 名前getter修正後の通常PTY6/3956は、予測どおり明示edit3の全fieldが一致し、read3の保存・表示差だけが残ってterminal0（採取完了、全成功ではない）。引数省略のeditもNativeは既存argumentを開くため追加したRoot1内の3番目の条件が有効red。edit_commandの既定pathも同じgetterへ通してRoot23/Engine18を全成功にした。元25を完全な前置に保って明示edit %/#1/%:p/省略の4条件を追加し、永久29をCIの既存呼出しで実行する。
- 全8gate/1812は1824Rust/失敗0/ignore0でterminal0。813hash（実entry41・clock hook・保存済み1bd3824 CLIを含む）を固定し、新29を含む旧26+1の27群を実行中。元handles/jobs/frozen/collectedと上書き前176JSON/972,342,037bytesは/tmp/rust-vim-startup-ex-names-1bd3824へ保持。新29/20379は全field成功、保存済み1bd3824 CLIのbaseline29/71902は元25全一致/追加4のinitialだけ不一致でterminal1。全27回収まではmain source/observer変更・再buildをしない。
- 独立のread7/25308診断は、read-other/0read/read-self/後続o/undoの保存5差、空read/失敗readは保存一致・表示差を採取した。Native状態10はread後undoでabc、0read後undoでend、どちらもmodified=0/seq_cur=0、redoで全6行・modified=1/seq_cur=1となった。置換後undoは空の先頭行とnext/last/endを保持しmodified=0。空/失敗readは設定中のgetline=[]のままundo header #1を作り、後置open前には本文を読まない。Nativeの全exit0/端末復元と元fileは保持。Insertの「undoで空」規則をread/置換へ共用する案は反証されたため実装しない。
- GDBの独立Native3/44863はu_savecommonと最初のml_append_flags/ml_replace_lenを実stackで採取。readはtop=1/bot=2/newbot=0、0readはtop=0/bot=1/newbot=0、置換はu_savesubからtop=0/bot=2/newbot=2を保存してからopen_buffer条件を満たす物理操作へ入る。現在Coreはbyte Transactionのinverseをundoへ記録するため、単にLoaded全体を同じSaveへ入れるとNativeの保存範囲を再現できない。次はこの範囲と追加行の所有をCoreの純粋な履歴APIとして設計・テストし、filesystemを持ち込まずEngineの準備済み操作へ接続する。
- 次段の独立candidate10/21424はNativeの独立期待を全10通し、Rootは8保存差/2表示差で有効red、全10のinitial/ACK/before_save/raw・元file/両exit/復元を保存した。既存29の成功へ算入せず、実装未完了の回帰として全27回収後に永久化する。read/置換の物理操作・undo・表示と暗黙write/permission/W10は引き続き未完了。
- 最終全27を元handleでterminal0まで回収し、813hash/実entry41の前後一致とruntime SHA保存を確認。名前参照29は全field一致、旧1bd3824 baseline29は追加4のinitialだけ赤/元25一致。新10回帰は独立candidateと初回永久版もNative期待10/Root8保存差・2表示差の全記録を保持した。未使用の幅/Directory/割込分岐を新observerから除いた最終版を別出力で再実行し、Native-only10のterminal0とRootの予測red terminal1を元handleで回収した。既存29/旧26のobserverやcorpus・比較/assertは変更しない。新10はCI未登録の未実装回帰のままであり、[x]は名前参照API/明示editだけとし、file全体やread/置換を閉じない。
- 最終監査PARTIAL_STARTUP_ARGUMENT_NAMES/verification_errors=[]。変更10fileを限定し、Core/View/Root production/一般入力・割込/CI/依存と他のtracked source/testを不変、Root旧22/Engine旧15を完全な前置、元PTY25の全データとobserver本体の全入力/deadline/比較/assertを不変と照合。新29/旧CLI29/前段Native25は全goldとNativeの全fieldを照合し、813の全SHA/実entry41・1824Rust/8gate・最終全27の全terminal0を確認。新10の最終Native-onlyとRoot red、未使用observer分岐を除く前後の両者全field、Native状態10/GDB3も照合した。新scriptだけを足した最終freezeは814hash。UNVERIFIED1は新10の未修正差へ対応し、permission DEFERRED1とfile項目[ ]/計画PARTIAL/全goal activeを保持する。全runtime/metadata/log/raw/制御・診断と旧archive manifest参照を同archiveへSHA付きで保存する。
- archive初回保存は1329file/4,393,450,817bytesを全SHA照合して完了。実runtime813＋新回帰1、前後176JSON、最終27全handle/metadata/log/raw、旧CLI29の4red、新10のcandidate/初回永久/最終のNative-onlyとRoot red、Native状態10/GDB3と次段のundo範囲設計を含む。本追記と最終commit metadataを加えてmanifestを更新する。Root統合の前archiveはmanifest SHAで参照し、過去に失われたrawや未復元の~/.viminfo、未回収assertを復元したとは扱わない。今回の名前参照API/明示editだけをcommitし、read/置換10差・暗黙read/write・permission/W10と全goal active/PARTIALを維持する。


### 最初の物理行操作に対する保存済みundo行範囲（作業中）

- 基点5a454f2。前turnは名前参照のcommit/1824Rust/全27成功・新10回帰と1330file/4,393,451,667bytesのarchiveまで進んだため進捗ありと分類。作業指示/progress/Nativeの保存範囲計画と現在のclean treeを確認し、Coreの既存UndoTree/byte inverseとNative undo.cのue_bot/EMPTY条件を読み直した。Core単位でI/Oを入れず、Root/Engineの10差を修正済みとはしない。
- prepare_line_undo(range,new_end,cursor)とapply_with_line_undo(saved,transactions)の契約を先に定め、13件のうち最初の6件をstubで実行。prepared-lines-core-redはbuild成功/0成功・6失敗で、read undo=abc、0read=end、置換=空先頭行+後続行、原byte保持、後続編集失敗のatomic性、古い予約の全有効redを再現した。undoを空へ合わせるテスト変更は行わない。
- 保存済み行内容/line_count/固定・動的終端・版/Snapshot/headerを所有し、物理Transactionを共有Ropeの作業bufferへ適用後、保存範囲だけを既存headerのinverse/redoへ結ぶ実装は最初の6成功。新7（複数行/marks、保存した原byte、不正range/end、破棄header、後続group、分岐）を追加し13全成功。Root production/Engine/一般Core apply・undo replay/旧tests/CI/依存は保持する。次は全8gateと固定した実本体の既存群・永久10の未修正差を確認し、Core単位だけを検証する。
- 全8gate/50221は1837Rust/失敗0/ignore0でterminal0。816hash/実entry41とclock hookを固定し、新29を含む既存27群を実行中。元handles/frozen/jobs/collectedと上書き前176JSON/972,344,259bytesは/tmp/rust-vim-prepared-lines-core-5a454f2へ保存した。全回収までmain source/observer変更・再buildをしない。永久10/6454は予測どおり8保存差/2表示差でterminal1、Native期待10・元file/全終了/復元を保持しCore成功へ混ぜない。
- この待機中、別のgit archive 5a454f2 workspaceへ現在のCore4fileだけをコピーして、次段Engineの新4回帰を先に書いた。prototype/4020はbuild成功/0成功4失敗。通常read/0readは最初のappendでargumentを要求しない2red、空/失敗readは未読込名の予約を消す2redである。main Engine/Rootは変更しない。sandbox846 source hash、exactなnext-engine-tests.patchとtest source/binary・logを同archiveへ保存し、試作を修正成功とは扱わない。
- 最終全27を元handleで全terminal0まで回収し、816hash/実entry41とruntime816/2,423,916,024bytesの前後SHAを照合した。新29はNative/Mainとも前段5a454f2の全fieldと一致。永久10のNative期待・Root8保存差/2表示差も全fieldが前段と一致し、未修正のまま保持する。Core/旧sourceの監査PARTIAL_PREPARED_LINE_UNDO_CORE_COMPONENT/verification_errors=[]は変更9fileだけ、lib公開名とundo module宣言以外の通常Core apply/UndoTree/replay、Root/Engine/全旧tests/observer/CI/依存を不変と確認。新13/1837Rust/全8gate/27群、次段Engine4redの隔離prototypeと846source SHAを照合し、production caller0とfile項目[ ]/計画PARTIAL/全goal activeを維持する。
- archive初回保存は2110file/4,441,896,034bytesを全SHA照合して完了。main runtime816・前後176JSON・最終全27のhandles/metadata/log/raw、新13のred/green/boundary/全gate、未修正10の全field、次段sandbox846 source/test patchと実binaryを含む。本追記と最終commit metadataを加えmanifestを更新する。前archiveはmanifest SHAで参照し、過去の原本喪失/~/.viminfo未復元/未回収assertを復元したとは扱わない。Core単位だけをcommitし、次は隔離4redをmainへ導入して、元read結果・要求/buffer/window・Ex継続と新APIをEngineへ接続する。全goal active/PARTIALを維持する。


### 起動readの待機・再開と初期報告（作業中）

- 基点6a7f976。前turnはCore13/1837Rust/全27成功・2111file/4,441,897,258bytesの原本保存とcommitまで進捗あり。作業指示/progress/現treeを確認し、保存済みEngine4回帰をmainへ導入して全4の有効redを再現した。通常read/0readはread対象を先に取得し、その最初のappendでargumentの第二Loadを要求する。元PendingLoad/Ex要求・Loaded・PreparedLineUndoをBox付き継続へ所有させ、同じbuffer/windowを照合後に物理Load＋appendをCore APIへ渡す。戻る先は元read要求のEx継続であり、第二Loadの要求へ取り違えない。初期4は全greenになった。
- 空/失敗readはappendしないためargument予約と空headerを保ち、設定終了後の通常openへ回す。成功時はargumentのname/meta/codec/readonlyを保持し、read ++editだけがその後にread対象の設定を適用する。回復/往復変換警告は成功reportより優先する。10新Engineで二段のstale、第一/第二I/Oの取消、argument失敗/未作成、警告と設定所有を検証。追加control-redはEngine9成功/取消第一段1red、Root24成功/空read ACK後のfile報告消失1redだった。第一段read_undoの要求もcancelし、Rootが後置openのfile報告を初期reportと区別してACK後へ保持する形でgreen。
- 初回通常PTY10はread-other/zero/undo/後続o/self/zero-undoが全field一致、空readはACK後footer、未作成readはエラー表示、置換2は保存/表示の差を保持した。未作成readはLoaded.meta=Noneという型上の結果とpathをqueueでRootへ渡し、Sourceのpath/lineを使ったE484初期blank画面とACK後のargument fileinfoへ分けた。旧一般診断のpublic message/assertは変えない。Root追加3を合わせ26・Engine10＋旧Insert18を通した。
- 補助variants初回はfixture作成時の文字列置換が時計自己対照の1000を600へ変えてしまい、Native起動前のassertでterminal1のvoid。変更前script/metadata/tracebackを保存し、Native rawが存在したとは扱わない。v2/88189は6観測を採取（terminal0は採取完了）。argument DOSとbinary noeolは全field一致、read対象DOS/noeolはflag表示差をLoaded.optionsから直した。globalはNativeが未読込時にbodyを実行しないのにRootが実行する保存差、nonbinary noeolは既定fixendoflineの保存差だった。保存済み旧6a CLIの7観測もglobalとplain-noeol対照を含む差を再現し、既存残件として記録する。意図的差異や人待ちへ移さない。
- 元29を完全な前置に、read8（未作成/空/undo/後続操作を含む）＋DOS/noeol3を追加した永久40/70741はNative期待とMainの全frame/cursor/ACK/保存/元file/終了/復元で全一致。既存CIの呼出しから40を実行する。全8gate/77423は1850Rust/失敗0/ignore0でterminal0。818hash/実entry41を固定し旧26＋新40の全27を検証中、元handles/frozen/jobs/collectedと前176JSON/972,342,128bytesは/tmp/rust-vim-startup-read-integration-6a7f976へ保存。全回収までmain source/observer変更・再buildをしない。最終の旧10/13922はread8の全field一致・置換2だけ保存/表示差でterminal1となり、全10のNative/元file/終了/復元は保持した。
- 固定中の独立作業として、新readを含むmain7fileをgit archive 6aの別workspaceへコピーし、次段置換のEx6回帰を作った。Native状態8は通常/空置換も最初の物理操作を起こし、通常undoは空先頭行＋後続行、split置換undoは元argument全4行へ戻り、count-only/抑制nonmatchは未読込かつundo header0という契約を採取した。splitを単一の先頭行保存へ丸める案は反証された。mainの置換にはまだ触れず、Coreのprefix保存＋通常行保存という順序を次段で検証する。

- 初回全27は26成功/UI1失敗で全handleをterminalまで回収した。global-zero-timeのRust post/ACKが保存中のままで、Nativeは期待の二重Already報告/ACK復帰だった。本文/保存/元file/終了/復元は一致。失敗の44観測JSON/log/metadataと既存補助JSONをui-first-failureへ保全し、818hashの前後一致とruntime818/2,428,070,342bytes、後176JSONを保存した。初回UIは後段の遅延対照へ未到達であり、過去のprelude JSONを今回の成功へ数えない。
- directory syncの制御診断では旧6a/現CLIの両方で保存中のpost/ACKと遅れて正しい二重報告を再現した。初回write後の700ms遅延は一時file側でsource可視化前なので予測miss。二段目は狙いのraceを再現したがANSI rawから空白付き文字列を直接検索したoracleが誤り、三段目のCSI除去でもcursor移動による空白を扱えず同assertで失敗した。script各版/log/残るJSON/traceを保存し、初回write側のobservationsは同じ出力への二段目上書きで喪失したことを保持する。最終診断は既知の描画空白を揃えた補助確認でterminal0、これは製品greenや初回原本の復元ではない。observerはsource可視化後の本文cursor復帰を同じ10秒以内で待ち、既存44/全比較と400ms前置save対照を維持し、700ms directory sync下のex-number/global-zero-timeのNative/Main4観測を追加した。単独全44＋両遅延対照を検証中。

- 単独history-fence/99487は44対/元書込前遅延2観測/新directory遅延4観測が全成功でterminal0。旧6aと現CLIの同じdirectory遅延に対するobserver修正後対照も34738で全成功だった。初回27のUI1失敗や補助fixture/oracleの各失敗は別に保持する。
- 最終reviewでstartup_read_doneの物理append省略が通常readのset_change_markも省略していることと、操作終端がread対象2行だけでnested argument追加3行を含まないことを発見。Native通常PTYのread/0read2状態でdot=(2,1)/(1,1)、start=(2,1)/(1,1)、end=(6,1)/(5,1)を採取した。既存Engine10内の該当2へ3markのassertを足し、marks-redは8成功/2失敗の有効red。変更markを非空read共通へ移し、終端にstartup追加行数を加えてmarks-greenは10全成功。Rust sourceを変更したため初回1850gate/818hashの成功を最終本体へ流用せず、新しい全8gate/80304を実行中。完了後に別freezeの27群を全回収する。

- marks後の全8gate/80304は1850Rust/失敗0/ignore0・全8gateがterminal0。freeze補助初回はこのPythonにhashlib.file_digestがないため実行開始前に失敗し、chunk読込のSHAへ直した（検証成功とは数えない）。最終818hash/実entry41をfinal/frozen.jsonへ固定し、元と同じ27群を別metadata/出力名で開始。final/runtime818/2,428,109,919bytesを全SHA照合保存した。全回収までmain source/observer変更・再buildはしない。初回runtime/初回UI失敗とmarks前の40成功は引き続き別に保持する。

- 初回UI原本のmtimeをmetadata開始時刻と照合し、当該history-report-pty.json/log/metadataだけが今回生成で、unexpected JSON（前日）・例外trace（前日）・prelude（今回開始より前）は旧実行のものと確定した。global-zero-timeはobserve内部例外ではなく外側比較assertなので新traceは作られていない。provenance.jsonへ区別を保存し、古い補助JSONを初回失敗のtraceや未到達後段の成功へ数えない。

- 最終freezeのread群/81807はpty-readonly-read-reportのnoncapture/SIGQUIT1条件だけpost/ACK表示差でterminal1。全36の本文/保存/元file/終了/復元は一致し、RootはE53/W10の画面を保持、Nativeはread報告/Enter待ちへ進んでいた。原本をfinal/read-first-failureへ別保存した。後段のfilter/differential等は未到達で、以前の結果へ置換しない。他26群の回収まではsource/observerを変更しない。
- 独立のread遅延probe/26574はsourceの二度目のoffset0 readだけ700ms止め、Native/旧6a/現CLIでそれぞれ一度のbegin/endを記録した。旧observerはISIG解除後の200msだけでpost/ACKを採取するため、Nativeもread報告前のfilename、旧/現Rustは同じE53/W10の未完了画面になった。全3の終了0/復元/元fileを保持し、terminal0はこの観測race再現の成功であり全field一致ではない。次は全27回収後、元12×3/全比較/元待機数値を保って、診断readのhit-enterと通常readの本文cursorへの完了待ちを加え、700ms read遅延の負荷対照を常設する。

- 最終27の残りNormal/77889をterminal0まで回収し、26成功/read1失敗と818hashの前後完全一致・後177JSONを確定。初回27のUI失敗と二度目27のread失敗を区別する。read完了待ちのAST試作/47611はNative/旧6a/現CLIの全fieldが700ms遅延下で一致。全回収/原本保存後にobserver1と専用read遅延Cを追加し、元12×3/打鍵/readonly時間閾値/10秒deadline/全比較を保持して、通常readは本文cursor、診断readはhit-enterを待つ。新4対は独立保存byte・全比較と実遅延traceを持つ。最終819hash/実entry41をafter-read-observerへ固定し、影響read群全体/84681を実行中。Rust sourceと実binaryはmarks後全8gate/全27から不変のため、observerだけの変更でRust gateを重複しない。

- read observer修正後の84681は元36対が全一致したが、新8対の最後のbar/Native保存goldでterminal1。事前に作ったexpectedのbcdefは誤りで、初回final/read-first-failure内のNative noncapture-bar/SIGQUITも今回のNativeもabcdefを保存する。filename診断がbar継続を止めるためである。partial（最初の3対全比較成功＋最後のNative）/script/metadata/logをbar-oracle-failureへ保存した。既存36のassert/Native入力を変えず、新しいgoldだけを既存Native原本に従って訂正し、after-read-oracle/frozen.jsonの819hashへ固定。これはfixture/oracle訂正であり、84681を製品回帰や全read群成功とは数えない。後段は未到達のまま保持し、影響read全体を別metadataで再検証する。

- 訂正後の影響read群/7572は元36対・新遅延8観測・実read/filter24対・102全状態/履歴/保存・global969が全成功でterminal0。元の入力/全比較/時間境界を保持した。最終監査PARTIAL_STARTUP_READ_INTEGRATION/verification_errors=[]は変更16fileだけ、Core/View/一般入力/旧tests/CI/依存を不変、Root旧23とPTY旧29の完全な前置・Native/Main全field・独立保存gold、最終819SHA/実entry41、1850Rust/全8gate、初回27のUI1失敗とmarks後27のread1失敗/影響read成功を照合した。監査補助の最初のlib field照合はPathBufと実際のstd::path::PathBufのpattern違いでfalseだったため、実diffの二行だけに合わせた（製品testの失敗ではない）。
- 次段置換のsandboxは基点6aの全tracked source＋新read2/Ex6testの848fileをSHA付きで保存し、4red/2control・Native8状態と実test binary/patchを保持した。置換2/未読込global/nonbinary fixendofline/permission等を本単位の成功へ含めず、file項目[ ]/計画PARTIAL/全goal activeを維持する。実runtime二世代とobserver overlay、各失敗/訂正の原本・全metadata/log/前後JSONと前archive manifest参照を同archiveへ保存し、局所read単位だけをcommitする。

- archive初回保存は3660file/8,922,487,529bytesを全SHA照合して完了。最初のruntime818/2,428,070,342bytes、marks後のruntime818/2,428,109,919bytesと最終observer overlay、変更前176/各段の変更後JSON、2回の27群全handle/metadata/log/raw、read有効red/追加control/marks red、40成功・未実装置換2、遅延probe各版/fixture void/ANSI oracle失敗/追加bar gold誤り、次段置換848sourceと4red/2controlのbinary/Native8状態を含む。本追記・最終commit metadataを加えてmanifestを更新する。古いtrace/preludeの時刻別provenanceと前archive参照を保持し、過去の原本喪失や~/.viminfo未復元/未回収assertを復元したとは扱わない。次は置換の準備済み物理操作の再開へ進み、全goal active/PARTIALを維持する。
