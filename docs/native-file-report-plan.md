# 元byte file報告の修正計画

状態: T2 / PARTIAL。全goalはM0–M5とリリース条件のまま。質問・外部送信・subagentは既存の作業指示に従い行わない。

## 決定と根拠

起動/edit/read/writeの名前をPathの元OS byteからByteTextへ渡し、報告全文もByteTextで所有する。screenには既存CommandLineEcho::message_echo、termcap前には未shapeのNative変換を使う。文字列化を最後まで遅らせる。MessageLineは元byteと表示投影を持つ既存の境界として使う。PathBufと実I/O先は変更しない。

- inspected: loading/startup_read.rsのfile_report_nameでHOME短縮後にPath::displayを使い、loading.rsの報告生成前に元byteを失う。options.rsのTextCursorMessageはbytes/display/linesを既に所有するが完全な物理echoはない。
- executed: main-firstの4差と旧Main対照。追加collect-startup.pyは14領域×幅80/40/20の42対を全採取し、30対のinitial/movedに差、全42の元file/終了/TTY/再描画は一致。red/に元Source/実runtime/helper/全出力をhash・属性付きで保存した。
- inspected: 固定上流vim-message.c:941のmsg_may_truncは先にbyte長を調べ、vim_strsizeで全幅を計算、先頭からmb_ptr2cellsを引きmb_ptr2lenで進み、残幅がroom未満となるまで削る。mbyte.c:1617のutf_ptr2cellsは単独不正byte/過長NULを4セルとする。表示後Stringの幅では再現できない。

String名だけNative表示へ置換する案は元byteの退避・printf・長さを失うため採らない。新たな描画器を作る案は既存NativeScreenと重複するため採らない。既存String public APIはwrapperとして残し、Rootはtyped APIへ移す。

## 順と検証

1. 原byteの名前/報告生成、左省略、TextCursorMessage内の物理echoを接続する。先行42のNative画面をfixtureとして固定し、旧実装で失敗するtestを追加してから実装する。
2. startup read/insert/put/substituteの退避、Root config、確認/printf/割込の実consumerをtyped報告へ移す。String wrapperをRootでは使わない。
3. read/write/range/global/readonly報告の同じ損失を接続し、元の報告/ACK/警告優先/古いID/解除を維持する。初期4例のみで完了とはしない。
4. 元Main20、追加42、既存startup/edit/read/設定/確認PTY、必須fmt/clippy/全testを通す。比較中はsource/runtime/helperを固定し、前後監査を行う。

前提が誤りとなる条件は、Nativeの幅またはprintfが既存formatter/NativeScreenと異なること。先行42と設定内read/confirmの追加Native観測で確認し、異なれば原因を調べてから変更する。

## 状態と図

```mermaid
flowchart LR
  P[PathBuf元byte] --> H[HOME prefix短縮]
  H --> B[ByteText名前＋suffix]
  B --> T[Native幅で左省略]
  T --> R[所有する報告ByteText]
  R --> M[MessageLineと物理echo]
  M --> V[View]
  R --> S[startup継続とRoot config]
  S --> F[printf用未shapeの出力]
```

```mermaid
sequenceDiagram
  participant IO
  participant E as Editor
  participant S as Startup
  participant V as View/Tui
  IO->>E: request ID + Loaded
  E->>E: 所有ID/警告優先を検査
  E->>E: 元byte全文を生成
  E->>S: typed報告をtake
  alt 通常画面
    E->>V: 現messageと一致する物理echo
  else 初期確認
    S->>V: typed報告のprintf
  else 古い応答/警告優先
    E->>E: 既存の無視/警告を維持
  end
```

除外は実I/Oの名前変更、filename構文の再設計、別M4/M5機能。これらを全goalの範囲外にはしない。open: 上の実装・全検証はUNVERIFIED。実装後にこの計画の各状態を実行結果へ更新する。

## 第1段階の実行結果

- `native_file_reports.rs`の先行testはFFの名前で旧String投影を検出してexit101。新しい生成/左省略/物理echoでは42例が成功した。
- `first-runtime`のMain42は全一致。元20のfive/writeは保存完了前に画面を採取してexit1。元helper/入力/全画面/raw/eventを保存し、writtenのoffsetが最初のCtrl-Lより後であること、Rootも保存中表示であることを確認した。
- 観測の完了条件だけを補った`second-runtime`では42＋20が全一致。Source1207/runtime4/helper3の前後差異0。両実行の全Source/実runtime/helperを各preservedへ保存した。
- 恒久2scriptと元byteのtake/Resize解除assertを追加後、Rootの標準10commandと恒久位置からのNative比較は実行中。従って最新版全体の受入はまだUNVERIFIED。
- 第2/3段階は未実装。旧String public wrapperをRoot configが呼ぶ状態、startup_substituteとread/write/range側の元byte消失は残る。初期4差の解消をfile報告全体やM3の完了へ読み替えない。

## 第2段階で判明した起動の状態境界

追加の環境変数経由edit後確認は、Rootと最初のtyped継続実装の双方で6対差。`startup_terminal::poll_with_input`はContinueInput/LoadFile/LoadFileConfiguredだけを待ち、ExpandFilenameで戻る。その後appがTerminal::enterを行うため、後続の確認がNativeのcooked入力ではなくraw入力になる。ASCII対照を加えた14対では旧Rootのio-first7対が同じ差となり、元byteに限定されない原因であることを確認した。

隔離修正では通常appと起動でfilename workerのsubmit処理を共有し、起動中のExpandOption/CompleteFilename/ExpandFilename/ModifyFilename/ResolveFilenameの所有request IDの完了を待つ。CancelFilenameは同じregistryへ流し、割込時は既存Startup::handleへ戻す。通常端末の開始を急がず、後続の質問/Loadへ起動ループ内で進む。

```mermaid
stateDiagram-v2
  [*] --> Source
  Source --> Filename: 名前解決を要求
  Filename --> Source: 所有IDの完了
  Filename --> Cancel: SIGINT
  Cancel --> Source: 既存の中断処理と取消効果
  Source --> Load: ファイル読込要求
  Load --> Source: 所有IDの完了
  Source --> CookedQuestion: 起動中の確認
  CookedQuestion --> Source: 回答とEnter
  Source --> Terminal: 起動処理完了
```

`config3`の14対では旧Rootが7対差/exit1、修正後の隔離Mainが全14一致/exit0。両Source/runtime/helperの前後差異0で、全観測と隔離実装をconfig3-preservedへ保存した。一般診断の改行はfile名中の制御文字と区別し、既存MessageLineで保持する。新しい一般診断改行testとraw file名の起動履歴testを含むconfig31testは全成功。

恒久起動確認は元39をそのまま残して14を加えた53対へ拡張。隔離worktreeで全標準gates2実行中、成功後のみNative12群を起動する。全受入・Rootへの持ち戻し・第3段階は未達。Root docsを正とし、隔離worktreeへコピーした古いdocsを進捗判断に使わない。

## 起動/edit部分のRoot受入

Root持ち戻しと診断後報告の修正後、標準gates3は全10command0・2389Rust/failed0/ignored0。Root実runtimeのNative4は起動53/起動42/Main20/config11/起動IO割込の5群が全0、source1210/runtime41/helper2監査差異0。新しい実driverでもfilename136のgolden/再Native/driverが全一致した。全Source/実runtime/helper・5群・gates3をroot-final-preservedへ保存した。

これは第1/2段階の受入であり、第3段階を完了にしない。追加I/O42の17表示差とrange/global/readonly/失敗経路、全producer表示交差は未解決として保持する。

## 原byte状態と出力byteの区別

固定Nativeの追加probeでは、FF名のv:statusmsgは元FFを含むが、redirは<ff>へ変換されたbyteを含む。5byte値は両方で元byteを保ち、Arabicのstatus/redirは未shapeのbyteである（message-bytes/status-vs-redir.json）。従って、Editorのfile message_bytesと退避する報告は元byte、printf/画面/収集された出力の投影はそのconsumerで行う。新しいraw保持testを、redirの見た目へ合わせて書き換えない。rangeの完了出力をtyped化するときも、この2つを混同せずNativeから採取する。

## 第3段階: 通常I/Oと逆順範囲

通常read/writeの報告はByteTextで生成し、保存の成功報告も既存Native echoを使う。逆順範囲のCompletionReportはByteText、退避するquestionsはMessageLineへ移し、一般診断の改行と元byteを混同しない。外へ収集するrange完了byteだけはNativeの未shape変換を通す。global/readonlyと失敗経路の残るString生成はこの段階の完了へ含めない。

- Native基線: 通常42と逆順範囲28の双方が17表示差で失敗。データ/保存/終了/TTYは全一致。
- 最初の修正: 通常42は全一致、逆順28は5/6byte値のread/write4差を残した。全Source/runtime/helperと結果をio-runtime1-preservedへ保存。
- 追加原因: Nativeの確認文→file名opening→完了報告のlogical/physicalキャッシュを捨てると、確認文から残るeが失われる。既存CommandLineEchoで同じ順序を実行してNativeのeを再現した。PendingRangeConfirmationがfile_echoを所有し、完了文に一致するときだけ再利用する。ID/取消/古い応答の既存規則は変更しない。
- 新しい統合testは28 Native入力についてwriteの初期化通知有無も検証する42条件。通常I/Oの新testは42入力。既存範囲/保存/読込も成功。Native再比較は通常42/範囲28/既存81が全0・監査差異0。
- 恒久scripts/pty-native-file-io-report.pyは同じ70対の全phase/元file/独立保存/終了/TTYと実行物hashを比較し、CIへ追加。恒久位置の70も全一致。標準gates4は全10command0・2391Rust/failed0/ignored0。

最新runtimeのNative7群はio-runtime4で進行中。全群成功と最終実runtimeの保存は未達。global/readonly/失敗経路、startupの一般messages退避など、残るconsumerは引き続き扱う。M3親や全goalを完了にしない。


## readonly通常readの次の修正

- executed: special-io-baselineの28対ではglobal14・readonly2の表示差を保存済み。Nativeの5/6byte名では、globalのcommand→opening→報告が `"~/inputtail" a3L, 16B`、readonlyのW10→opening→報告が `"~/inputtail" C[readonly] 3L, 16B` になる。単なるHOME短縮だけではglobalのキャッシュ差を解決しない。
- executed: context-echo-probeはRootの固定rlibを読み、出力だけを/tmpに作成した。既存CommandLineEcho::message_echoで各背景からopeningを描き、repaint_messageで報告へ移ると両方のNative表示に一致した。比較中のRoot source/runtimeは変更していない。
- executed: readonly-native-redは14領域のNative fixtureを使用し、現在の固定rlibでfiveの期待Cが失われてexit101。元byte報告と本文も同じtestで確認する。根拠は/tmp/rust-vim-native-file-report-ecc2e98/readonly-native-red.log。
- 予測: PendingLoad.read_warningが真の成功readだけ、W10→元byte opening→完了報告のechoを引き継げば、同じ14領域が成功する。新しいフラグは作らず、既存request IDの所有・古い応答・取消・警告優先を維持する。通常read以外のglobal/readonly履歴は別の残作業として保持する。
- UNVERIFIED: 上の製品修正、元14対のPTY再比較、関連readonly/範囲testと標準gate。io-runtime5の全群終了・保存まではRoot source/runtimeを固定する。


## 通常I/O・逆順範囲の最終受入

追加保存エラー回帰の修正後、標準gates5は全10command0・2392Rust/failed0/ignored0。io-runtime5の通常I/O/逆順70・従来逆順81・global-read15・起動53・起動42は全0、source1215/runtime41/helper2監査差異0で終了。全Source/実runtime/helper/結果とgates5をio-runtime5-preservedへ保存した。readonly通常readの上記修正はまだ未実装であり、global/readonly履歴/残る失敗経路と第3段階全体はPARTIALのまま。


## readonly通常readの実装結果

先行14領域testは恒久位置のcargo testでもfiveでexit101を確認。既存read_warningからW10→openingのechoを作り、報告helperで完了文へrepaintすると全14領域と関連Engine5/Ex6targetが成功した（readonly-root-red/green.log、readonly-ex-green.log）。元70対を保持した恒久PTY84対と、readonly read report/filterなどを含むNative8群は、標準gates6/2393Rust成功後に同じRoot runtimeで実行する。gates6実行中であり、この修正は未commit/UNVERIFIEDのまま。global/readonly履歴/失敗経路の全交差は引き続き残る。


## globalの次の先行回帰

/tmpのglobal-native-red.rsはNative14領域から作ったfixtureを使い、現行Rootの固定rlibでtyped command→Load完了を実行した。asciiの履歴表示が/home/fixture/inputAtailとなり、~/inputAtailを期待するassertでexit101。Root source/runtimeは変更していない。次はByteTextで報告を生成し、command→opening→完了報告のechoを既存MessageLineへ保存し、GlobalFrameとhistory/readonlyのconsumerへ元byteと表示を渡す。Stringだけを表示文字列へ置き換えて元byteを失う案は採らない。実装はUNVERIFIEDで、現在のreadonly Native8群と保存が終了してから進める。


## readonly通常readのRoot受入

標準gates6は全10command0・2393Rust/failed0/ignored0。io-runtime6の恒久84、従来逆順81、global read15、readonly read report/filter、file readonly、起動53/42の8群は全exit0、source1217/runtime41/helper2監査差異0。全Source/実runtime/helper/結果とgates6をio-runtime6-preservedへ保存し、監督の終了も確認した。readonly通常readの警告cache修正を受入。global等の残るconsumerを閉じない。


## global/readonly履歴の所有境界

GlobalFrameの履歴とfile報告、HistoryReportのbefore/extraをMessageLineで所有する。readonly用のMessageLinesはtyped行と従来String slice APIの投影を同じconstructor/pushで更新し、既存APIの戻り型を保つ。Viewはdisplayを使い、ページ出力はmessage_linesの元byteを保持する。More設定変更でも所有情報を捨てない。file openingの背景はcommandまたはW10、その後のprintもframeの次のread用echoへ反映する。Printの最終行はreadが置き換え、一般history messageとは区別する。

```mermaid
flowchart LR
  P[Pathの元byte] --> R[HOME短縮したByteText報告]
  R --> E[command/W10/printからの物理echo]
  E --> M[MessageLine 元byteとdisplay]
  M --> G[GlobalFrame]
  G --> H[HistoryReport before/extra]
  G --> O[HistoryOutputとMore]
  H --> D[readonly所有adapter]
  D --> V[View display]
  D --> S[従来String slice API]
  O --> V
```

失敗・取消・古いrequestの処理は既存のID境界を保つ。新しい外部I/Oやparser変更はない。旧String file幅helperは唯一のconsumer移行後に削除した。隔離1669/1670testとNative28→56→9の各runtimeを個別に受入し、Rootへ15fileを反映した。Root全体の受入はUNVERIFIEDで、gates7/2396Rustの後に恒久149・既存globalページャー/readonly/history/起動を同じruntimeで検証する。残る失敗経路/折返し/flags/全producer交差とM3親はPARTIALのまま。


## 次のDOS flagsと折返しreadonly

DOSのglobal/readonly/診断4対は全データ等が一致する一方、read_reportだけ[dos]が欠落していた。先行testを確認し、通常報告の元ByteTextをcloneして共有する最小修正で隔離1671testとNative4対が成功した。Root未反映であり、Root比較中の恒久149/2396Rustへ成功を読み替えない。

折返しreadonlyは、W10とfile報告の後のACKがなくなる3差を再現した。候補は、finish_wrapped_command_lineが呼ばれる時点ではpending_readonlyであり、pending_loadだけを見るmark_wrapped_file_readがscrollを捨てること。次のT1修正は、既存scrollをReadonlyIntent::ReadFile待機中にも保持し、成功readの編集前backgroundとtyped captionを既存HistoryOutputへ渡し、command_line_scrollとreuse_read_screenでACK/本文を所有する形を検証する。新しい描画器/空診断のsentinel/重複フラグは作らない。通常wrapped readはACKなしを維持する。前提が誤りならNative6対の全画面で反証される。cancel/error/bar/範囲確認との交差はUNVERIFIEDのまま。

```mermaid
stateDiagram-v2
  [*] --> WrappedCommand
  WrappedCommand --> ReadonlyWait: ReadFileを保留しscrollを保持
  ReadonlyWait --> Load: 所有IDの警告完了
  Load --> Report: 成功時に編集前画面とcaptionを所有
  Report --> Ack: 既存HistoryOutput
  Ack --> Normal: Enterで新しい本文を再描画
  ReadonlyWait --> Cancel: 既存取消/古いID規則
  Load --> Error: 既存失敗規則
```


## global部分のRoot受入と次の隔離結果

Root gates7は全10command0・2396Rust/failed0/ignored0。恒久149と既存global pager/readonly/history/起動を含むNative15群がすべて0、source1223/runtime41/helper2監査差異0。全Source/runtime/helper/結果をio-runtime7-preservedへ保存した。global/readonly履歴・診断付きread・print交互の変更を受入する。

折返しreadonlyはscroll保持の先行assertでexit101、保持だけ直すとACK欠落でexit101、既存HistoryOutputへ編集前backgroundとtyped caption/command scrollを渡すと同じ6条件が成功した。隔離全5command/1672RustとNative6対も成功・全保存。DOS4の成功と併せ、次はRootへ反映して2398Rust/恒久159等を受け入れる。Rootへ未反映の成功を現在のRoot全体の受入へ含めない。取消/失敗/bar/範囲確認/その他flags・全raw表示交差とM3親は未達のまま。


## 起動行数の対照とRoot反映

起動時の追加行数は特殊なので、共有報告へ戻す前にNativeのEx/TTYで対照した。%の通常/診断付きreadはどちらも5L、本文は6行。旧Rootの同じtestは診断後だけ3Lとなってexit101、共有ByteTextを使う隔離実装では5Lで成功した。従って既存のstartup追加行数は維持し、重複した特殊報告のcounter欠落も共通化で解消する。エラーになったliteral payload:sという初回対照は別記録として残し、%の診断付き対照と混同しない。

DOS/折返し/起動行数の差分9fileをRootへ反映した。Rootの2399Rustと恒久159等のNative8群・最終保存はUNVERIFIEDで、gates8→io-runtime8→preserve-io8の順に検証する。次の残作業は未検証の取消/失敗/bar/範囲との交差や他のproducer/表示条件。M3親と全goalは未完了のまま。


## DOS/折返し/起動行数のRoot受入

Root gates8全10command0・2399Rust/failed0/ignored0と、恒久159を含むNative8群全0/source1229/runtime41/helper2監査差異0を確認。全Source/実runtime/helper/結果をio-runtime8-preservedへ保存した。取消/失敗/他の継続・全raw表示交差とM3親は未完了。

次のbar継続は、set number自体は反映されるのにfile報告だけ消えるNative3差を再現した。現在のfile_message_echoが所有する非range I/O継続は既存retaining_output入口へ渡し、別のproducerが報告したらその既存所有規則で置き換える。rangeは専用collector/遅延再表示に任せて重ねて保持しない。新6条件/既存11等は隔離testで成功、checks7の5command/1674Rustも成功。実MainのNative6対と他継続の検証、Root反映はUNVERIFIED。
