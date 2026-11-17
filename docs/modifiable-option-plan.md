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
