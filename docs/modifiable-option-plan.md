# modifiable/maの実装計画（v2・事前点検対象）

状態はPARTIAL。modifiedの最終比較と保存・コミットを完了してから製品sourceを変更する。ユーザーの作業指示に従い質問せず、固定Vim 8.2.3995の実測で判断する。M3親、M4–M5、リリース条件をこの機能へ縮小しない。

## 問いと根拠

問いは「どの既存入口で、本文・register・undo・I/Oの副作用を始める前にE21を返すか」。CoreのTransactionを一律拒否するとNativeが許す履歴移動まで止めるため採らない。基点の製品commitは04627b6。

- native1: 17系列146状態。native2: 先頭cursorを明示し23系列201状態。本文、scope、ma/modified、形式、register、mark、undo/save、診断、子の起動を記録。元fileのbyteを保持し固定Native/helperを前後照合・保存した。
- native-pty1: Insert拒否、undo拒否、許可される履歴移動、readの子を起動しないこと、global値の新buffer継承、編集不可のcopy保存の6条件。全て終了0・元file保持・termios復元。
- native-pty2: Visual d/c/p/>/yの5条件でtimerのmode/cursor観測を併用。d/c/>は拒否後Normal、pはVisualを保持、yは許可されNormal。p/>は現parserが扱わず、Visualの決定済みMVPにも含めない補助観測として区別する。既存実装済みのVisual lowercaseは別途回帰を加える。
- native-pty3: Insert中のtimer設定、read子稼働中のtimer設定の2条件。前者はma=falseでもInsertを維持、後者のcallbackはread適用後に初めて走った。read中にNativeで設定を割り込ませた証拠とはしない。
- native-pty4: Escを含めない単独X入力でもE21となり、本文不変・mode=iを維持することを確認。EscでNormalへ戻して終了0/termios復元。直前の2条件をこの単独入力の証拠と混同しない。

## 形

RegistryへBuffer Boolのmodifiable/ma（既定true）を足す。現在値・global値・alias/toggle/default/<と新しいbufferへの継承には既存optionの仕組みを使う。CoreやSnapshotへUI optionを追加しない。

Editorに`pub fn ensure_modifiable(&self) -> Result<(), String>`を置く。現在bufferのBoolを読み、falseなら固定のE21診断を返す。許可状態の書込先は既存buffer_optionsだけとする。Normalでのメッセージ所有、Exの元command byteを付ける診断は既存のMessageLine/Ex報告を使い分ける。Exの早期検査とEngine公開入口での検査は同じAPIを使い、別々の許可状態を持たない。

| 入口 | 検査場所と順序 |
| --- | --- |
| Normal i/a/I/A/o/O、u/Ctrl-R | input.rsのexecute_normal_commandでbegin_change/readonly警告前。本文が空でもInsertとundoはE21 |
| Delete/Change/case、put、join | operator.rs、normal_case.rs、normal_join.rs、put.rsの解決済み操作。最終行J、logical-emptyのx/dd/r、文字のない~はNativeのno-opを保つ。既存LF-only fileのx/ddと、空bufferのgUU/gu操作はE21。register/mark/undo/readonly警告前に検査し、putは空registerよりE21が先 |
| Visual d/cと実装済みcase | visual.rsで選択の終端処理と開始cursorを保持して拒否。yankとmotionは許可。拒否でInsertへ入らない |
| 既にInsert中の編集 | Esc/arrow等を許可。insert_keyでarrow後のundo/recording再開前、insert_key_with_policyでrange解決後・本文変更前に検査する。E21後もInsertを保持し、拒否キーをinsert記録に追加しない |
| Ex delete/copy/move/readと範囲filter | executor.rsのcommand判定後、最終range検証とfilename解決・I/O開始前。Engineのline_operation/line_transfer/loading/shell公開入口でも検査して直接呼出しの副作用を防ぐ |
| Ex通常undo | undo.rsの通常undo入口でreadonly警告より前。絶対番号のundoとearlier/later、g-/g+はNative同様に許可する |
| substitute | compile_substitutionでprepare_substitute_textの後、pattern/search保存とregex compileより前に検査する。拒否でもreplacementとflagsは保存し、patternは前値を保つ。nなら許可。特別なsubstitute_joinはpattern保存を保ち、run_prepared_substitute_joinのcount<2 no-opの後、readonly/undo前に検査する。global自体を拒否せずbody側で検査 |
| ff/fenc setter | Local/Bothの更新前、名前の正規化・値検証より前。値が同じでもE21。Global更新とqueryは許可。eol/bin/modの設定は許可 |

既に開始したI/Oは要求IDの所有を維持し、新しいma設定だけで取り消さない。read/filterは開始前に拒否する。readonlyの承認待ちはI/O開始前なので、既存resume経路が上記の操作入口へ戻るときに再検査する。入力中や遅延応答のケースはEngineテストへ固定し、同じbuffer以外のflagを使って判定しない。

## 先行失敗と受入

1. Registry不足のgetter/setter、Normal/Ex/Insert、undo例外、メタデータ、Visual、read/filterの子を出さないことを先行失敗へする。元Native記録の実装済みMVPを恒久差分へ移し、prefixとempty/noeol/new-fileも保持する。
2. UI経由だけでなくEngine公開APIのEffect未発行・undo/register/mark/body不変を検証する。count-only substituteと履歴移動が許可される対照も含める。
3. 標準チェックと固定Native差分・実PTYを通し、既存modified392/PTY7・readonly・undo・read/filter・形式/codecを回帰する。未対応のNative補助コマンドを一致件数へ数えない。
4. source/runtime/helperを不変監査して全証跡を保存してから受入する。M3親や全goalは残す。

反証条件: yank/履歴移動/count-onlyまで止める、E21前にregister/undo/子が変化する、readonly警告がE21より先に出る、Insert中の拒否でmodeが変わる、readonlyやmodifiedとmaを同じflagにする、拒否で元byteを失う。該当する場合は局所的なif追加で押し切らず、入口と継続の所有を再点検する。


## v2で解決した境界

native3/4/5/6の38/21/21/17状態で、個別optionのff!はE488、noffはE474がE21より先になること、同じff値やff&はE21となることを確認した。Exのword構文チェックは維持し、typed setterのff/fenc値検証より前へ検査を置く。

一般置換では、既存A→Bをundoした後、編集不可でB→Zが拒否され、再許可後の%sはA→Zとなる。replacementだけが更新されpattern=Aは保持される。初回の拒否だけでは再使用するpatternが成立しない。specialな%s/\n//は拒否前にpatternを保存し、1行/空bufferならE21なしで成功する。両者を同じ場所のguardに統合しない。

Core/UndoTree、Bufferのlogical-emptyと本文版は変更しない。既存readやfilterがI/O開始へ進んだ後の応答は要求IDへ所有させる。承認待ちreadonlyの再開は元操作入口の検査を通す。Native read中のtimer設定を再現できたとは主張せず、既存の要求所有という規則からこの順序を選ぶ。

Native補助観測のR/Visual p/Visual shift/未実装Exはそのまま保存し、現MVP実装の受入件数へ加えない。既存parserが提供する操作の拒否を実装し、新しい編集コマンドは追加しない。M3全体に残る機能は別途すべて続ける。


## Native7によるEx順序の追加点検（実装前）

新規22状態で、検索番地のlookupはE21より先だが数値の境界と逆順確認はE21より後になること、delete!もE477よりE21が先になることを確認した。filterでは境界のE16がE21より先で、逆順に対するE21は本文変更前に出る。通常undoと異なり0undo/1undoも絶対番号として許可される。Exのguardはこれらを既存address評価/元byte診断/bar停止と合わせて点検してから実装する。v2の事前点検HTMLは当時のsnapshotとして保持し、このExの追加境界を無条件に実装済み/検証済みとは扱わない。


## 825条件比較からの追加診断

- batch1は825条件中67不一致、全source/runtime不変で失敗を保存した。42はstring optionのE21をE474へ潰す診断、12は拒否putの操作mark、6は拒否初回置換後のE33、3は無名edit!のE32、2はExmode再読込cursor、2は空へのread mark。条件/比較fieldを削らず修正する。
- 先の「register/mark/undo前」はputのmarkを例外とする。Nativeの拒否putは現在cursorへ両操作markを設定し、本文/register/undoを変えない。新Engine回帰をredからgreenにした。
- Native8/9の通常try/execute/catchではbar/comment/末尾空白を含む元command全体のE21、逆filter E493を確認した。silent!では逆範囲の扱いが違うため通常実行の根拠に混ぜない。
- native-pty6/7はread-emptyの期待本文に到達せず失敗し保存した。同じ失敗が2回続いたため観測を診断へ変更した。pty8（timer）とpty9（明示callback）は共にread後['', 'XYZ']、mark行2を記録した。batchの本文XYZとの差は未解決で、Rootの本文挿入仕様を推測で変えない。reloadでは両方cursor行1を確認した。

- readの実行条件差を同梱のvim-8.2.3995 source（/tmp/rust-vim-reference.tar.gz）から確認した。ex_docmd.c:7270付近のex_readはempty && exmode_activeでのみ残った空行を削除する（Historically ex does this but vi doesn't）。pty10の直read/拒否後/query後/missingの4条件も通常modeでは全て['', 'XYZ']/cursor2/操作mark2となった。batchの-esを通常modeの--not-a-termへ変え、825条件と全fieldは保つ。製品も通常modeのreadとして既存空行を保持する。先行unitのmeta欠落は空filefixtureだったためlen4を明示した（red1保存）。Exmode根拠のmark-only回帰はred2へ保存し、通常modeの本文/cursor/mark/変更markを検証するredを追加してから実装した。Core変更なし。

- runtime1は通常modeの元825条件が全一致、PTYはNormal/Visual/history一致後にtyped read診断へscript suffixが付く差を検出した。typed/scriptの既存入力区別を使いsuffixを分け、回帰をredからgreenへした。runtime2はread-childまで一致、Nativeのtyped filter E21はEnter確認を要するため同じ待機をhelperにも明示した。製品の確認待ちも先行unitで不足を再現し、Replace/interactive/nonsilent時だけ既存HistoryOutputで表示する。script側の825診断/非同期要求/readonlyは維持する。各失敗は全source/runtime保存後に修正した。


## undo番地の追加監査（Root比較中の隔離修正）

- Rootのruntime4中に同じ固定Native/Root ex-driverを23/68/94/112条件で調べた。mark/searchのOTHER番地はlookup前のE16、逆順はbang検査後のE493またはTypedの質問、2番地以上は引数countを付けても通常undoのままという契約を確定した。0〜4の単独prefixは本文の行数を越えても履歴番号であり、単純な行範囲validatorへ戻してはいけない。Native ex_docmd.cのget_address/invalid_range/EX_COUNT/ex_undoが根拠。
- /tmp/rust-vim-undo-prefix-f8a8c01をlocal worktreeにし、Rootの固定1285 Source入力をbyte/属性一致で写した。Root比較のSource/runtimeは変更しない。新回帰はmark/search、複数番地+count、逆順source診断、Typed y/n、負番地、count構文の7件。各redを保存し、既存Ex ma12とともに成功した。
- 94条件の先行厳密比較で14差（E488の不十分な診断、+1をusizeとして受け入れること）を固定保存し、先頭ASCII数字と残引数を検査して修正。E488はbar/comment分離後のcommandまで、E493/E16の数値範囲エラーは分離前の全commandを報告し、ByteTextの元byteを保つ共通報告へ接続した。112全条件が全文診断/text/cursor/search/seqで一致した。
- 実端末の逆undoはyで通常undoと後続set nuを実行しEnter確認、nは両方を実行せず通常画面へ戻る。PTY11はy後のACKをhelperが扱えず失敗、PTY12はnにもACKを仮定して失敗し、双方のRaw/画面/Sourceを保持した。PTY13で各分岐を分けて同じ2条件が成功した。
- 隔離版はRootに未反映。Rootの27群完了・保存後に差分だけを統合し、最新Sourceの標準gatesと関連Nativeを検証してからma子項目を受け入れる。M3親/他MVP/M4/M5を閉じない。


## 統合後の診断と継続検証

- 恒久undo-prefix134は元118の全比較fieldをbyte列へ可逆変換して保持し、raw16条件を追加した。raw16先行比較の12差は汎用raw引数拒否であり、undoにASCII countのbyte検査を明示してE488と元byteを返す。既存command_bangのundo!行は元入力/停止/本文assertを残し、固定Nativeが返す完全なSource suffixへ期待値を強化した。global/normalの追加16条件も観測fieldが一致した（補助観測として区別）。
- Root runtime4は10成功後に未完了終了した。次group logなし、source/runtime/helper差異0・全保存完了・OS消滅を確認した。親tool接続が失われた後のstdout断を疑うが元stderrを回収できず原因確定ではない。通常fileへのstdout/stderrと新sessionのpipeline2へ移し、最新Sourceで元27群+undo-prefixの28群をすべて実行する。完了済み10群を27群成功に読み替えない。
- Root統合後のMain12へ逆undo y/n×ma on/offの4対を追加し、最初にy後のEnter確認不足を検出した。単なるfooterではNativeの質問と完了履歴を保持できないため、HistoryReport.beforeへ質問を引き継ぎ、専用背景snapshotも同reportへ所有させた。古い時刻のformatter応答にも所有を保ち、失敗時は後続barを取り消して質問+診断をACKする。Core/UndoTreeは変更しない。新2testは即時・遅延成功/失敗をred→greenで検証した。
- Engine/Ex1613test、ma825/undo-prefix134/Main12の全3群がRootで成功。元runtime5失敗は保存し、runtime6の全1328保存入力を再読込して一致した。最新の標準10と28群の終了・保存までma全体の受入/commitは待つ。
