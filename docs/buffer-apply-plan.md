# Buffer::applyへの内部編集集約

通常編集、Undo/Redoの再生、準備済み行操作の物理変更を、具体的な`Transaction`を受け取る`Buffer::apply`へ集約した。本文を変更する検証kernelはCoreの非公開`apply`子module内のprivate methodであり、兄弟moduleから直接呼べない。新しいBufferをSnapshotから初期化する処理と、全編集を検証した作業Bufferの一括公開は維持する。

内部の2経路は、公開constructorやDefaultを持たないopaqueトークンを使って`UndoSave::Unrecorded`を指定する。通常のcursor/marks履歴準備と新規recordを省略する指定であり、本文・原byte・marks・版・通知の検証と公開は通常編集と同じkernelを通る。準備済み行操作のContinue入力検査、一つの履歴への集約、後続不正Editや不正終端で一切公開しない原子性を保つ。Bufferへ記録停止flagは追加しない。

具体的な署名は、既存の通常呼出し・`.into()`の型推論・型付き関数pointerを保つために選んだ。原generic案は最小コンパイル例のE0283で反証された。公開enumへのvariant追加は、従来3値だけの網羅matchをE0004にする互換性コストがある。既存3値の意味は変えず、外部から履歴を迂回できないことを優先した。公開済み外部consumerが判明した場合はこの選択を見直す。詳細は`decisions.md`に記録している。

実Coreの検証では、変更前に通った兄弟raw呼出しが変更後E0624、外部field初期化がE0451、内部constructor参照がE0603で拒否された。通常Transaction・独自Fromからのinto・関数pointerは受理された。Coreの関連テストは156件から163件へ増え、通知・原byte・marks・履歴・Undo/Redo・保存状態と不正な一括変更を検証した。通常編集の準備とrecord、およびraw kernelの内容が移動前とbyte単位で同一であることも確認した。

最新の作業ツリー全体では標準8チェックが成功し、Rustテスト2,290件、失敗0・ignore0。固定Big Vim 8.2に対する元17群と直接16の全18実行が終了コード0で完了した。元の手書き4,120件（4,118一致と既定grapheme差異2件）、固定seedの生成10,000件、履歴490/時間410/global969/normal1,288、起動時編集・保存・確認と実端末の回帰を維持した。検証途中で見つかった空Visual Changeと起動割込後表示の既存障害は別の修正として扱い、元の失敗も保存した。

境界と機械移動の証跡は`/tmp/rust-vim-buffer-apply-7122a2f`、最終回帰は`/tmp/rust-vim-startup-interrupt-e9c0998/attempt2/regressions`。Core5ファイルは境界検証時と同一で、最終監査1,082点のsource/runtime/helper/固定Native SHA/modeは全一致した。依存manifestに変更はなく、追加公開型のpayloadはprivateなunitだけで、Rope等を公開APIへ露出しない。これは共通入口の受入記録であり、Editor::handle全経路のI/O非実行やM3〜M5、最新cloneの全CI・性能・fuzz完了の証明ではない。
