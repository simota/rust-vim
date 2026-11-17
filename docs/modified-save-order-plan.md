# modified設定と保存応答の順序（受入済み）

設計v2のQ1（要求より後の明示設定）とQ2（回復情報と変更済みflagの分離）は実装・先行回帰・全体検証で解決した。確定した規則は[decisions.md](decisions.md#modified設定と保存応答の順序)へ移し、重複する仮の手順は残さない。

新Core10/Engine12/Ex3を含む2489Rustと標準10command、新392状態/実PTY7対を含む全15群が成功。実保存版と手動世代の所有、後の解除/force、同じundo groupの追記、回復完了の保存回数不変、通常保存guard、all resetの基準保持を検証した。全証跡は/tmp/rust-vim-modified-032c5eb-audit/final-evidence1.jsonから辿る。

modifiable、M3親、M4–M5とリリース条件は未完了。
