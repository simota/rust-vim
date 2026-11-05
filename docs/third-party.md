# 第三者由来のデータと挙動

`crates/rv-engine/src/word.rs` の文字分類区間と絵文字区間は、Vim v8.2.3995の `src/mbyte.c`（utf_class_buf / emoji_all）から取得した。Rust側の走査処理は本プロジェクトで実装した。元のライセンス文は `licenses/Vim.txt` に収録する。

取得元: https://github.com/vim/vim/tree/v8.2.3995 。Dockerfileに固定したアーカイブと同じSHA-256のソースを使用する。分類データの更新は基準Vimを変更するときに差分テストと合わせて行う。

`crates/rv-engine/src/text_object.rs` は、同じ固定ソースの `src/textobject.c`（current_word/current_quote/current_block）、`src/misc2.c`（inc/incl/dec/decl）、`src/search.c`（findmatchlimit）の既定オプションでの挙動を基準にRustで実装した。字句走査の状態遷移と選択・失敗規則を参照し、元のライセンス文を同じ `licenses/Vim.txt` に保持する。実際の内容・カーソル・レジスタ・マークはpty上のVimとの差分でも検証する。

`crates/rv-engine/src/block_put.rs` と `register.rs` の矩形貼り付け・大文字追記は、同じ固定ソースの `src/register.c`（do_put/op_yank/str_to_reg）、`src/charset.c`（win_nolbr_chartabsize/getvcol）、`src/mbyte.c`（utf_char2cells/utf_ptr2cells）の規則を参照してRustで実装した。UTF-8バイト単位の補完、折り返し端の追加セル、オペレータと事前設定の追記規則の違いも含む。元のライセンス文は `licenses/Vim.txt` に保持し、pty差分で全状態を照合する。
