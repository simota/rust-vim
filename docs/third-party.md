# 第三者由来のデータと挙動

`crates/rv-engine/src/word.rs` の文字分類区間と絵文字区間は、Vim v8.2.3995の `src/mbyte.c`（utf_class_buf / emoji_all）から取得した。Rust側の走査処理は本プロジェクトで実装した。元のライセンス文は `licenses/Vim.txt` に収録する。

取得元: https://github.com/vim/vim/tree/v8.2.3995 。Dockerfileに固定したアーカイブと同じSHA-256のソースを使用する。分類データの更新は基準Vimを変更するときに差分テストと合わせて行う。

`crates/rv-engine/src/text_object.rs` は、同じ固定ソースの `src/textobject.c`（current_word/current_quote/current_block）、`src/misc2.c`（inc/incl/dec/decl）、`src/search.c`（findmatchlimit）の既定オプションでの挙動を基準にRustで実装した。字句走査の状態遷移と選択・失敗規則を参照し、元のライセンス文を同じ `licenses/Vim.txt` に保持する。実際の内容・カーソル・レジスタ・マークはpty上のVimとの差分でも検証する。

`crates/rv-engine/src/block_put.rs` と `register.rs` の矩形貼り付け・大文字追記は、同じ固定ソースの `src/register.c`（do_put/op_yank/str_to_reg）、`src/charset.c`（win_nolbr_chartabsize/getvcol）、`src/mbyte.c`（utf_char2cells/utf_ptr2cells）の規則を参照してRustで実装した。UTF-8バイト単位の補完、折り返し端の追加セル、オペレータと事前設定の追記規則の違いも含む。元のライセンス文は `licenses/Vim.txt` に保持し、pty差分で全状態を照合する。

`crates/rust-vim/src/clipboard/codec.rs` は固定Vimの `src/clipboard.c`（clip_convert_selection/clip_yank_selection/clip_x11_convert_selection_cb/clip_x11_request_selection_cb）、`src/register.c`（str_to_reg）、`src/mbyte.c`（utf_ptr2cells_len/utf_char2cells）を参照し、型付きX11形式・行末・バイト単位の幅をRustで実装した。元のライセンス文は `licenses/Vim.txt` に保持する。X11処理はx11rb 0.13.2の接続/プロトコルAPIで実装し、native Vimとの全状態・公開形式の差分を隔離Xvfb上で実行する。

`crates/rv-engine/src/special_register.rs`、`insert.rs`、`put.rs` の特殊値と挿入履歴の再生は、同じ固定ソースの `src/register.c`（get_spec_reg/do_put/valid_yank_reg/write_reg_contents_ex）と `src/edit.c`（stuff_inserted/get_last_insert_save）の挙動を参照してRustで実装した。生キーのBackspace表現、特殊値内のLF、代替名と書込先の違いを含む。元のライセンス文は `licenses/Vim.txt` に保持し、pty差分で内容・カーソル・レジスタ・マークを照合する。

`crates/rv-core/src/undo.rs` と `lib.rs` の履歴・分岐・マーク交換は、同じ固定Vimの `src/undo.c`（u_savecommon/u_undoredo/u_undo/u_redo）の挙動を参照し、既存のバイト差分へ適応してRustで実装した。行数が同じ場合にマーク調整を行わない規則と、空バッファの1行を含む。元のライセンス文は `licenses/Vim.txt` に保持し、pty上のVimとのマーク差分を追加する。

`crates/rv-engine/src/undo.rs` の復元とcoreのHistoryChangeは固定Vimの `src/undo.c`（u_undoredo/u_undo/undo_time）を参照し、差分ノードの行範囲へ適応した。オペレータがundo位置を保存する時点は `src/normal.c`（nv_lineop）、`src/ops.c`（操作範囲の整列/op_delete/op_change）、`src/change.c`（del_lines）の処理を参照した。元のライセンス文は `licenses/Vim.txt` に保持する。

空バッファと既存の空行の区別は、同じ固定ソースの `src/memline.c`（ML_EMPTYの初期化、文字置換、最後の行の削除）と `src/bufwrite.c` の空バッファ保存の規則を参照し、Snapshotと差分履歴へ状態を適応した。元のライセンス文は `licenses/Vim.txt` に保持し、実ptyの保存バイト列14件で検証する。


`crates/rv-engine/src/repeat.rs`、`insert.rs`、`input.rs`のカウント付き挿入・変更の反復・失敗時の入力破棄は、固定Vim 8.2.3995の `src/getchar.c`（start_redo/start_redo_ins/flush_buffers）、`src/edit.c`（ins_esc/stuff_inserted）、`src/normal.c`（nv_dot/clearopbeep/nv_lineop）、`src/misc1.c`（beep_flush）の挙動を参照した。読取専用レジスタを拒否する順序は `src/ops.c`（do_pending_operator/op_delete/op_change）を参照し、既存Command・入力キュー・Transactionへ適応してRustで実装した。元のライセンス文は `licenses/Vim.txt` に保持する。
