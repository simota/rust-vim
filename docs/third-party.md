# 第三者由来のデータと挙動

`crates/rv-core/src/character.rs` の文字分類区間と絵文字区間は、Vim v8.2.3995の `src/mbyte.c`（utf_class_buf / emoji_all）から取得した。Rust側の走査処理は本プロジェクトで実装した。元のライセンス文は `licenses/Vim.txt` に収録する。

取得元: https://github.com/vim/vim/tree/v8.2.3995 。Dockerfileに固定したアーカイブと同じSHA-256のソースを使用する。分類データの更新は基準Vimを変更するときに差分テストと合わせて行う。

`numberwidth` の設定範囲、本文とEx印字の番号幅、本文幅がなくなったときの描画は、同じ固定ソースの `src/option.c`（set_num_option）、`src/screen.c`（number_width）、`src/move.c`（curs_columns）、`src/misc1.c`（plines_win_nofold）、`src/ex_cmds.c`（print_line_no_prefix）を参照した。元のライセンス文は `licenses/Vim.txt` に保持する。

`showmode` の既定値とマクロ記録の表示は、同じ固定ソースの `src/optiondefs.h` と `src/screen.c`（showmode）を参照した。無効時のフッターの保持と読み取り専用警告は固定Vimとの実端末比較で照合する。

`ruler` の既定形式、表示上の幅、出力のEnter確認は同じ固定ソースの `src/drawscreen.c`（win_redr_ruler）、`src/buffer.c`（col_print、get_rel_pos）、`src/screen.c`（comp_col）、`src/message.c`（msg_check）を参照した。元のライセンス文は `licenses/Vim.txt` に保持する。 折り返したEx入力後のファイル報告は、同じ固定ソースの `src/message.c`（msg_may_trunc、trunc_string）と実端末の出力順を参照した。

`crates/rv-engine/src/text_object.rs` は、同じ固定ソースの `src/textobject.c`（current_word/current_quote/current_block）、`src/misc2.c`（inc/incl/dec/decl）、`src/search.c`（findmatchlimit）の既定オプションでの挙動を基準にRustで実装した。字句走査の状態遷移と選択・失敗規則を参照し、元のライセンス文を同じ `licenses/Vim.txt` に保持する。実際の内容・カーソル・レジスタ・マークはpty上のVimとの差分でも検証する。

`crates/rv-engine/src/block_put.rs` と `register.rs` の矩形貼り付け・大文字追記は、同じ固定ソースの `src/register.c`（do_put/op_yank/str_to_reg）、`src/charset.c`（win_nolbr_chartabsize/getvcol）、`src/mbyte.c`（utf_char2cells/utf_ptr2cells）の規則を参照してRustで実装した。UTF-8バイト単位の補完、折り返し端の追加セル、オペレータと事前設定の追記規則の違いも含む。元のライセンス文は `licenses/Vim.txt` に保持し、pty差分で全状態を照合する。

`crates/rust-vim/src/clipboard/codec.rs` は固定Vimの `src/clipboard.c`（clip_convert_selection/clip_yank_selection/clip_x11_convert_selection_cb/clip_x11_request_selection_cb）、`src/register.c`（str_to_reg）、`src/mbyte.c`（utf_ptr2cells_len/utf_char2cells）を参照し、型付きX11形式・行末・バイト単位の幅をRustで実装した。元のライセンス文は `licenses/Vim.txt` に保持する。X11処理はx11rb 0.13.2の接続/プロトコルAPIで実装し、native Vimとの全状態・公開形式の差分を隔離Xvfb上で実行する。

`crates/rv-engine/src/special_register.rs`、`insert.rs`、`put.rs` の特殊値と挿入履歴の再生は、同じ固定ソースの `src/register.c`（get_spec_reg/do_put/valid_yank_reg/write_reg_contents_ex）と `src/edit.c`（stuff_inserted/get_last_insert_save）の挙動を参照してRustで実装した。生キーのBackspace表現、特殊値内のLF、代替名と書込先の違いを含む。元のライセンス文は `licenses/Vim.txt` に保持し、pty差分で内容・カーソル・レジスタ・マークを照合する。

`crates/rv-core/src/undo.rs` と `lib.rs` の履歴・分岐・マーク交換は、同じ固定Vimの `src/undo.c`（u_savecommon/u_undoredo/u_undo/u_redo）の挙動を参照し、既存のバイト差分へ適応してRustで実装した。行数が同じ場合にマーク調整を行わない規則と、空バッファの1行を含む。元のライセンス文は `licenses/Vim.txt` に保持し、pty上のVimとのマーク差分を追加する。

`crates/rv-engine/src/undo.rs` の復元とcoreのHistoryChangeは固定Vimの `src/undo.c`（u_undoredo/u_undo/undo_time）を参照し、差分ノードの行範囲へ適応した。オペレータがundo位置を保存する時点は `src/normal.c`（nv_lineop）、`src/ops.c`（操作範囲の整列/op_delete/op_change）、`src/change.c`（del_lines）の処理を参照した。元のライセンス文は `licenses/Vim.txt` に保持する。

空バッファと既存の空行の区別は、同じ固定ソースの `src/memline.c`（ML_EMPTYの初期化、文字置換、最後の行の削除）と `src/bufwrite.c` の空バッファ保存の規則を参照し、Snapshotと差分履歴へ状態を適応した。元のライセンス文は `licenses/Vim.txt` に保持し、実ptyの保存バイト列14件で検証する。


`crates/rv-engine/src/repeat.rs`、`insert.rs`、`input.rs`のカウント付き挿入・変更の反復・失敗時の入力破棄は、固定Vim 8.2.3995の `src/getchar.c`（start_redo/start_redo_ins/flush_buffers）、`src/edit.c`（ins_esc/stuff_inserted）、`src/normal.c`（nv_dot/clearopbeep/nv_lineop）、`src/misc1.c`（beep_flush）の挙動を参照した。読取専用レジスタを拒否する順序は `src/ops.c`（do_pending_operator/op_delete/op_change）を参照し、既存Command・入力キュー・Transactionへ適応してRustで実装した。元のライセンス文は `licenses/Vim.txt` に保持する。


マクロの記録・レジスタ保存・展開は固定Vim 8.2.3995の `src/getchar.c`（gotchars/get_recorded）、`src/register.c`（do_record/stuff_yank/do_execreg/get_yank_register）、`src/normal.c`（nv_record/nv_at/nv_optrans）を参照した。単語モーションの成功/失敗は `src/textobject.c`（fwd_word/bck_word/end_word）、左右/上下/CR/LFの失敗規則は `src/normal.c` の処理を参照して既存Walkerへ適応した。文字と特殊キーの区別、特殊`.`のバイト列表示は `src/map.c`（vim_strsave_escape_csi/vim_unescape_csi）と `src/edit.c`（add_char2buf）を参照し、UTF-8本文と特殊キー位置/Key値でRustへ適応した。元のライセンス文は `licenses/Vim.txt` に保持する。

コマンド行の生成入力と履歴の区別は、同じ固定ソースの `src/ex_getln.c`（getcmdlineのsome_key_typed/new_last_cmdline）を参照し、既存の仮Ex入力へ適応した。元のライセンス文は `licenses/Vim.txt` に保持する。

NULキーのK_ZERO表現と特殊キーのバイト列は、同じ固定ソースの `src/keymap.h` と `src/getchar.c`（add_char_buff/get_recorded）も参照した。元のライセンス文は `licenses/Vim.txt` に保持する。

協調再生の反復準備と物理中断は固定Vim 8.2.3995の `src/normal.c`（nv_at）、`src/getchar.c`（vgetorpeekのgot_int/flush_buffers/gotchars）、`src/main.c`（main_loopの中断後vgetc）、`src/edit.c`（ins_escのcount抑制）を参照した。再生の中断可能な準備を単一入力キューのsegmentとEvent/Effectによる協調実行へ適応し、保存キーCtrl-Cとは区別する。元のライセンス文は `licenses/Vim.txt` に保持する。

ByteTextの原バイト・Unicodeの区別、クリップボードのUTF-8原バイト、C1/未復号バイトの表示幅とファイル変換は、固定Vim 8.2のgetreg/getpos/strtrans/strdisplaywidth、隔離X11のUTF8_STRING/_VIMENC_TEXT、各fencでの保存結果を参照して独立に実装した。マークの列維持は既存MarkPolicyとundoのVim参照箇所へ適応した。文字列の部分復号と原バイト位置の保持自体はRust標準ライブラリで実装し、新しい依存は加えていない。


Visualの選択拡張は固定Vim 8.2.3995のsrc/textobject.c（current_word/current_quote/current_block）、形状の反復とカウント再選択はsrc/ops.c（do_pending_operator）とsrc/normal.c（nv_visual）、列の境界はsrc/misc2.c（coladvance2）を参照してRustのCursor/Line/入力キューへ適応した。Visualのマーク追従と履歴はsrc/mark.c（one_adjust_nodel/mark_col_adjust）とsrc/undo.c（u_undoredo）も参照した。元のライセンス文はlicenses/Vim.txtに保持する。反転属性の設定/解除とFrameの交差判定はcrosstermの公開APIを使った独自実装で、Vimの端末出力のセル属性は結合文字の選択範囲の観測に使った。

特殊/ファイル/PCマークは固定Vim 8.2.3995のsrc/mark.c（setmark_pos/getmark_buf_fnum/one_adjust/one_adjust_nodel/checkpcmark）とsrc/normal.c（nv_cursormark/nv_right）を参照してWindow/BufferId/共通入力キューへ適応した。操作マークと空undo予約はsrc/register.c（op_yank/do_put）、src/undo.c（u_save/u_undoredo）、変更位置はsrc/change.c（changed_common）、Insert終了位置はsrc/edit.cを参照した。rのカウント/改行/レジスタは実行結果を観測して独立に実装した。元ライセンスはlicenses/Vim.txtに保持する。


生成反例のundo保存範囲は固定Vim 8.2.3995のsrc/undo.c（u_savecommon/u_undoredo）、src/ops.c（op_delete）、src/change.c（open_line）、src/register.c（do_put）を参照し、TransactionのUndoSaveと既存の行範囲metadataへ適応した。Visualの方向と明示マーク、未設定markの希望列はsrc/mark.cとsrc/normal.c（nv_cursormark）も参照した。CPRによるEscape配送はsrc/term.c（handle_csi/handle_u7_response）、timeout Nopの診断はsrc/getchar.c（vgetorpeek/gotchars）を参照した。元ライセンスはlicenses/Vim.txtに保持する。


Exのコマンド名、省略形とbar/comment属性は固定Vim8.2.3995のsrc/ex_cmds.hおよびruntime/docの仕様を参照し、fullcommand()の255観測で確認した。構文走査と未解決Address/RangeSpecはRustの借用文字列とchecked演算で実装した。:read!のpipeとescapeした末尾空白は実Vimの実行で確認した。参照元のライセンス文はlicenses/Vim.txtに保持する。


再読込のundoとmark保持は固定Vim8.2.3995のsrc/ex_cmds.c（do_ecmd）、src/fileio.c（READ_KEEP_UNDO）、src/undo.c（u_find_first_changed）と実ptyの:e!/undo観測を参照した。Rustでは全Edit/逆Editを持つ既存TransactionへReload方針を追加し、native/internal列変換を再利用している。参照元ライセンスはlicenses/Vim.txtに保持する。


`crates/rv-core/src/keyword.rs` のiskeywordの字句/範囲/除外とLatin1の@展開は、固定Vim8.2.3995のsrc/charset.c（init_chartab）とsrc/misc1.c（skip_to_option_part）の規則を参照し、32 byteのRustの文字表として実装した。文字表への所属とutf_class_bufの文字種は区別し、Unicodeの分類区間は同じcharacter.rsで共有する。元ライセンスはlicenses/Vim.txtに保持する。設定の受理と全Latin1/Unicode代表の所属・分類は実Vimの代入結果とcharclass/\kで照合する。`crates/rv-engine/src/filename_characters.rs` の `isfname` と `isident` の字句、合成文字、端点の数値変換も同版の `src/charset.c`（init_chartab、getdigits）と `src/mbyte.c`（mb_ptr2char_adv）を参照し、既存のByteTextで実装した。

`crates/rv-core/src/composing.rs` の290区間は固定Vim8.2.3995のsrc/mbyte.c（utf_iscomposingのcombining表）に由来する。単語境界で基底文字を参照する規則はsrc/regexp.c（reg_prev_class）、src/mbyte.c（utf_head_off）、src/regexp_nfa.c（NFA_BOW/NFA_EOW）を参照してRustのロープ走査と生成アサーションへ適応した。元ライセンスはlicenses/Vim.txtに保持する。NFAの生成と文字遷移にはregex-cursorが公開するregex-automataのThompson NFAを使い、独自の正規表現パーサや文字遷移表を追加しない。

`crates/rv-regex/src/ast.rs` のcollectionの終端/引用/19種のPOSIX名は固定Vim8.2.3995のsrc/regexp.c（skip_anyof、get_char_class、REGEXP_INRANGE/REGEXP_ABBR、peekchr）を参照した。改行クラス・末尾ハイフン・Named class直前の未完の範囲と非ASCII引用の再走査はsrc/regexp_nfa.c（nfa_regatom、nfa_do_multibyte）と実Nativeの検索結果からRustのASTへ適応した。元ライセンスはlicenses/Vim.txtに保持する。

生のLF/NULとcollectionの範囲は、固定Vim8.2.3995のruntime/doc/pattern.txt（NL-used-for-Nul）とsrc/regexp_nfa.c（collectionのNL/範囲処理）の文字表現を参照し、SnapshotのNULへ適応した。Native比較のsubmatch(n,1)の各要素内のNLはbuffer内NUL、要素間は行境界として復号し、実際のcaptureとbyte位置へ照合する。元ライセンスはlicenses/Vim.txtに保持する。

構成原子と共有する入力ステップは固定Vim8.2.3995のsrc/regexp_nfa.c（nfa_do_multibyte、NFA_MATCH、NFA_COMPOSING、NFA_ANY、collection、regular characterのclen）を参照し、regex-automataの公開NFAのguard付き実行へ適応した。構成列の長さとArabic結合はsrc/mbyte.c（utfc_ptr2len/utf_composinglike）とsrc/arabic.c（arabic_maycombine/arabic_combine）を参照した。元ライセンスはlicenses/Vim.txtに保持する。fancyのアサーション生成とmeta候補探索に原文のC処理をコピーせず、UTF-8のSnapshot byte位置へ照合する。

`crates/rv-engine/src/substitute/case_data.rs` の大小文字変換区間は、固定Vim 8.2.3995のsrc/mbyte.c（toUpper/toLower）からscripts/generate-substitute-case.pyで生成する。元ソースのSHA-256を生成物へ記録し、--checkで再生成を照合できる。case.rsの一文字/継続変換と、直接書いた結合列・捕捉の改行/CR/backslashの扱いはsrc/regexp.c（vim_regsub_both/do_upper/do_Upper/do_lower/do_Lower）を参照してRustのByteTextへ適応した。元ライセンスはlicenses/Vim.txtに保持する。

ファイル復号の不完全なUTF-8末尾は固定Vim 8.2.3995のsrc/fileio.c（conv_rest/incomplete_tailとbad_char_behavior）を参照した。CP932/EUC-JPの受理範囲と通貨記号は、設計と同じ読込候補順で動かした固定Linux Vimの復号metadata・内部byte・実保存byteから検証し、encoding_rsのWindows互換差を補う。元ライセンスはlicenses/Vim.txtに保持する。

標準EUC-JPのJIS X0208記号6値は固定Linux Vimの復号結果へ対応させ、JIS X0212の逆引きはencoding_rsの公開decoderから遅延構築する。既存の符号化結果が標準の復号へ戻る場合はその経路を使い、戻らない場合は標準領域/補助漢字集合へ切り替える。scripts/differential-euc-jp.pyで全17,672区点の復号・実保存byteを固定Vimへ照合し、Windows拡張への置換を成功として許容しない。


非正規UTF8の描画と希望桁は、固定Vim 8.2.3995のsrc/drawline.c（overlong ASCII/非印字文字の表示）、src/charset.c（getvcol/win_chartabsizeのタブと先行セル）、src/mbyte.c（utf_ptr2cells/utf_char2cells）の挙動と、screenstring/winline/wincolの実画面観測を参照してRustで実装した。元ライセンスはlicenses/Vim.txtに保持する。EngineのTextCellsとViewの2種類の座標は既存Frame/表示索引へ適応し、保存本文や原バイトを置換しない。比較用には既存TUIテストで使うvt100 0.15の公開APIをRootのdev依存からも利用し、実際の端末出力を観測する。新しいpackage/versionは追加していない。

非正規ASCIIのUTF-8候補受理、BOMの棄却時の再読込、BOMだけの空ファイルは、固定Vim 8.2.3995のsrc/fileio.cのreadfileと、元65,792入力および追加1,294入力の実ファイル観測を参照した。Rustの復号はstd::strの検証と既存ByteTextの原バイト保持を組み合わせ、BOMを除去する候補を限定する。元ライセンスはlicenses/Vim.txtに保持する。

非正規ASCIIの検索は、固定Vim 8.2.3995のsrc/regexp_nfa.c（nfa_get_regstart、curcと行末遷移）、src/regexp.c/src/strings.c（ASCII候補のbyte走査）、src/search.cとsrc/evalfunc.c（SEARCH_COLとsearchposのzフラグ）を参照した。NFAは既存RustのContext/Thompson実行へ文字値と格納範囲を適応し、全体の正規化は行わない。元ライセンスはlicenses/Vim.txtに保持する。

置換捕捉の再符号化と引用は、固定Vim 8.2.3995のsrc/regexp.cのvim_regsub_bothと、src/ex_cmds.cのCAR分割/バックスラッシュ除去を参照した。Rustでは既存StateとReplacementの中間出力・最終出力へ適応し、元のByteTextや検索captureを変更しない。元ライセンスはlicenses/Vim.txtに保持する。

:normalの反復/入力待ち/モード復元は、固定Vim 8.2.3995のsrc/ex_docmd.cのex_normal/save_current_state/exec_normalと、src/normal.cの挙動を参照した。NULキーのNative比較ツールはsrc/keymap.hのK_SPECIAL/KS_ZERO/KE_FILLERを参照する。Rustでは既存InputQueue/Undoへ完了アクションを適応した。元ライセンスはlicenses/Vim.txtに保持する。

:global/:vglobalの2パス・再帰条件・行印・undo・一致なしの扱いは、固定Vim 8.2.3995のsrc/ex_cmds.cのex_global/global_exe/global_exe_one/do_move、src/memline.cのml_setmarked/ml_firstmarked/ml_clearmarked、src/search.cのsearch_regcompを参照した。Rustの一時行集合と入力キューの継続へ適応し、元ライセンスをlicenses/Vim.txtに保持する。

Visual小文字化の消費byte数・ASCII先頭byte書換とUTF8置換の区別は、固定Vim 8.2.3995のsrc/ops.cのop_tilde/swapchars/swapcharを参照した。大小文字表は既存の固定Native表を共用し、一時行印と異なり元byteの由来を保持する。

確認付き置換の元行保持・暫定表示・回答/改行挿入/undo同期は、固定Vim 8.2.3995のsrc/ex_cmds.cのdo_subとsrc/getchar.cの入力時undo同期を参照した。Ctrl-E/Ctrl-Yの表示制限はsrc/move.cのscrollup_clamp/scrolldown_clampを参照し、engineの保留状態と要求ID、viewの行高計測へ適応した。元ライセンスはlicenses/Vim.txtに保持する。

`crates/rv-ex/src/options/terminal_codes/names.rs` の2 byteキー名は、同じ固定Vimの `src/misc2.c` のkey_names_tableからcanonicalな先頭名を取得した。show_one_termcodeの17 byte欄と既存の非表示文字分類を使い、設定済みコードの照会をRustで実装する。元のライセンス文は `licenses/Vim.txt` に保持する。

`crates/rust-vim/src/input/reset_profile.rs` は固定Vim 8.2 Linux xterm-256colorのtermcap reset結果(入力188コード)を、組み込みtermcap優先・ローカルtermcapのfallbackを含めて取得した。`crates/rv-ex/src/options/terminal_codes/modifiers.rs` は同じVimの `src/misc2.c` のmodifier_keys_tableから得た75変換を使用する。既存キー名表にない基底名もNativeどおり修飾付きt_xx表記で表示する。元ライセンスは `licenses/Vim.txt`、再検証は実PTYのNative差分を使う。

`crates/rv-ex/src/options/terminal_codes/lookup.rs` は同じ固定Vim 8.2.3995のsrc/misc2.cのkey_names_table(別名の先頭一致)とmodifier_keys_table(順序を保持した75変換)を用いる。find_special_key/simplify_key/extract_modifiersの修飾名・数値・字句解析をRustの所有termcodeへ適応した。元ライセンスは `licenses/Vim.txt` に保持する。

`crates/rv-engine/src/terminal_key.rs` は固定Vim 8.2.3995のsrc/misc2.cのmodifier_keys_table(75変換)とhandle_x_keys、src/term.cのcheck_termcode/modifiers2keycodeの順序を参照する。ExのKEEP_X_KEYを保ちながらEngineとRootで変換を共有する。記録コード内LFのレジスタ行表現とputは同じVimの実観測で検証し、元ライセンスを `licenses/Vim.txt` に保持する。

Home/End群のモード別動作は固定Vim 8.2.3995のsrc/normal.cのnv_home/nv_end/nv_goto、src/edit.cのins_home/ins_end/start_arrow_common、src/ex_getln.cのHome/EndおよびCtrl-B/E、src/ops.cのprep_redo呼出しを参照する。未マップキーの識別子と残modifierを保持してRustの既存motion/insert/command-lineへ適応し、元ライセンスを `licenses/Vim.txt` に保持する。

mapのraw名に含む>の字句境界とT-修飾は、固定Vim 8.2.3995のmaparg/str2listと実PTYから検証した。setのoption-value境界を維持し、mappingはキー名の実際の閉じ括弧を使う。T-の記録バイト16をEx/Rootへ適用し、Nativeと同じ生register byteを保持する。

作業中の文字modifierの主表現/簡約表現は固定Vim 8.2.3995のsrc/misc2.cのextract_modifiers/find_special_keyと、Native maparg/str2list/raw register bytesを参照する。Key::Modifiedは残るmodifierとUnicode文字を保持し、macroのNative modifier prefixへ接続する。raw mapping先行順序は同版src/getchar.cのhandle_mappingを参照し、Rootへの適応は未完了。元ライセンスはlicenses/Vim.txtへ保持する。

raw termcode候補の保持とtimeout差は固定Vim 8.2.3995のsrc/getchar.cのhandle_mapping、src/term.cのput_string_in_typebufを参照してRustのInputQueue/Typeaheadへ適応した。定義中のraw列のreplace_termcodesと、物理文字のcheck_simplify_modifier/merge_modifyOtherKeysへの適応は未完了で先行回帰を保持する。元ライセンスはlicenses/Vim.txtへ保持する。

定義時raw置換は同3995のsrc/misc2.c/find_term_bykeys・replace_termcodesを、受信文字の遅延簡約はsrc/getchar.c/check_simplify_modifier・merge_modifyOtherKeysを参照し、RustのEx parser/InputQueueへ適応した。前段で未完了としたこの2経路は回帰と実PTYで確認済み。部分到着/生成termcode等は引き続き未完了である。元ライセンスはlicenses/Vim.txtへ保持する。

生成文字の幅修正は同3995のsrc/getchar.c/ins_typebuf・del_typebuf、star表記はsrc/misc2.c/find_special_keyとsrc/term.c/replace_termcodes、残modifier付きSpaceはsrc/normal.c/nv_rightを参照した。固定3995 debug Nativeのins_typebufをGDBで観測して簡約済みCtrl-Lと未簡約Ctrl-minusの実挿入byteを確かめた。元ライセンスはlicenses/Vim.txtへ保持する。

完成termcode候補と短いmappingの再比較は同3995のsrc/getchar.c/handle_mapping（max_mlen、mp_match_len、KEYLEN_PART_MAPとtimedoutの条件）を参照し、Rust trieの不一致prefix長へ適応した。ASCII/Unicodeとlocal/global/nowaitの実Main対で検証する。部分到着の候補所有は未実装である。元ライセンスはlicenses/Vim.txtへ保持する。


Visual開始時のcommand-line再描画世代は固定Vim 8.2.3995のsrc/normal.c（n_start_visual_mode）とsrc/screen.c（showmode）を参照し、RustのView MessageCache無効化へ適応した。シェルechoのalternate screen切替前後の順序はsrc/ex_cmds.c（do_bang/do_shell）を参照し、Rootのwith_cooked_mode境界へ適応した。元ライセンスはlicenses/Vim.txtへ保持する。


外部ACKの生成/物理応答と再実行は固定Vim 8.2.3995のsrc/message.c（wait_return/no_mapping/allow_keys/safe_vgetc）とsrc/getchar.c（ins_char_typebuf）のKeyTyped/KeyNoremap/cmd_silent保持を参照し、Coreの既存queueとRootのACK境界へ適応した。元ライセンスはlicenses/Vim.txtへ保持する。


引用区切りの置換は固定Vim 8.2.3995のsrc/ex_cmds.c（do_subのvi形式/which_pat/r flag）とsrc/search.c（search_regcomp/save_re_patのRE_SEARCH・RE_SUBST・last_idx）を参照し、Exのbar走査とEditorの既存検索/置換状態へ適応した。元ライセンスはlicenses/Vim.txtへ保持する。

global printのcommand行/先頭非空白は固定Vim 8.2.3995のsrc/ex_docmd.c（ex_print/save_current_state/restore_current_state）とsrc/edit.c（beginline）、globalの表示はsrc/ex_cmds.c（global_exe）を参照した。確認終了位置をclampした先の観測はUbuntu修正版に固有だったため撤回した。上流3995のex_substituteと独立timerを参照して仮想EOLを保持し、中断診断はRustの既存本文cursor報告APIへ渡す。元ライセンスはlicenses/Vim.txtへ保持する。

more/nomoreのACK分類・出力停止は固定Vim 8.2.3995のsrc/message.c（wait_return/do_more_prompt、p_more）とoption既定値のsrc/optiondefs.hを参照してRustの既存HistoryOutputへ適応した。Normal行削除の件数報告は既存global用formatterを共有する。元ライセンスはlicenses/Vim.txtへ保持する。

Select所属データの4 Exコマンドと最小省略は、固定Vim 8.2.3995のsrc/ex_cmds.hとruntime/doc/index.txtを参照した。既存mapping mode/scope処理を用い、元ライセンスはlicenses/Vim.txtへ保持する。

Mapping一覧の列幅/flags/所属とbucket順は固定Vim 8.2.3995のsrc/map.c（showmap/MAP_HASH）を、キー表記とASCII-composing消費はsrc/message.c（str2special/msg_outtrans_special）/src/mbyte.cを参照した。Raw C1のセル保持と翻訳済みtermcode報告の違いは実MainのNative比較で確認し、既存の入力echoとHistoryOutputへ適応した。元ライセンスはlicenses/Vim.txtへ保持する。

非scalarのmapping一覧は、同じ8.2.3995のsrc/mbyte.c（mb_unescapeの4byte上限）とsrc/message.c（str2specialのfallback）を参照し、ByteTextの元byteを保持して既存formatterへ適応した。補完候補は一覧表示と分け、Nativeのgetcompletionから採取した元byteと比較した。元ライセンスはlicenses/Vim.txtへ保持する。


Exの既定Tab補完は固定上流Vim8.2.3995のsrc/cmdexpand.c（context/ExpandOne）、src/ex_getln.c（候補中のキー優先とunique時解放）、src/option.c（名前/短縮名の照合順）、src/ex_docmd.c（command名列挙）を参照し、既存の純粋parserとExHandler/Coreの境界へ適応した。crates/rv-ex/src/completion/commands.txtとoptions.tsvは同版Big/X11の実照会とsrc/optiondefs.hの短縮名から得た名前データ。範囲write後shellのecho/statusとACK後消去は実端末で観測し、既存要求ID/完了eventへ適応した。元ライセンスはlicenses/Vim.txtに保持する。


`crates/rv-ex/src/options/terminal_codes/completion_names.txt`の144キー名とその順序は、固定Big Vim 8.2.3995の`getcompletion('<', 'option')`からtermcap名を除いて記録した。既存OUTPUT_CODESの84名と順序も同じ実行物の`getcompletion('t_', 'option')`に照合した。端末コード名補完はこの固定名とEditorが所有する現在の入力名からRustで生成する。元のライセンス文は`licenses/Vim.txt`に保持する。

`crates/rv-ex/src/cursor_text.rs` の単語・式の切り出しは、固定Vim 8.2.3995の `src/normal.c`（find_ident_at_pos、find_is_eval_item）と `src/ex_docmd.c`（eval_vars）を参照し、既存の文字分類、原バイト位置、ファイル名展開へ適応した。`<cfile>` の原バイト走査は同版の `src/findfile.c`（file_name_in_line）と `src/misc1.c`（path_is_url）を参照した。元のライセンス文は `licenses/Vim.txt` に保持する。

横長の候補メニューを閉じたときのステータス行の扱いは、固定Vim 8.2.3995の `src/cmdexpand.c`（wildmenu_cleanup）と `src/screen.c`（win_redr_status_matches）を参照し、Rustの描画セル保持へ適応した。折り返し後の候補一覧とコマンド行の位置は同じ版の `src/cmdexpand.c`（showmatches）および `src/ex_getln.c`（cmdline_wildchar_complete）も参照した。元のライセンス文は `licenses/Vim.txt` に保持する。

候補一覧のリサイズとページャーの案内表示は、固定Vim 8.2.3995の `src/term.c`（set_shellsize）と `src/message.c`（repeat_message、msg_moremsg）を参照した。

リサイズ後の候補一覧のスクロール履歴は、固定Vim 8.2.3995の `src/message.c`（store_sb_text、disp_sb_line、msg_puts_display）を参照し、候補名と区切りを初回出力時の列から再描画する形へ適応した。

候補一覧より前のEx出力の保持は、同じ `src/message.c` の sb_text_start_cmdline、sb_text_end_cmdline、clear_sb_text を参照した。
