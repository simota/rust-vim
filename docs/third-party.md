# 第三者由来のデータ

`crates/rv-engine/src/word.rs` の文字分類区間と絵文字区間は、Vim v8.2.3995の `src/mbyte.c`（utf_class_buf / emoji_all）から取得した。Rust側の走査処理は本プロジェクトで実装した。元のライセンス文は `licenses/Vim.txt` に収録する。

取得元: https://github.com/vim/vim/tree/v8.2.3995 。Dockerfileに固定したアーカイブと同じSHA-256のソースを使用する。分類データの更新は基準Vimを変更するときに差分テストと合わせて行う。
