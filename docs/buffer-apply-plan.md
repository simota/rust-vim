# Buffer::applyへの内部編集集約案

計画のみ（製品基点898a3ee、実装・通過判定は未完了）。目的は横断ルールの共通入口を実際の呼出経路と可視性で保ち、現在の履歴・変更通知・失敗時の原子性を変えないこと。CI比較中は製品や観測helperを編集しない。

## 固定条件と確認した根拠

- 通常入口は`crates/rv-core/src/lib.rs:457`。private `apply_raw`は同478から検証し、同931でropeを公開する（inspected）。
- undo再生は`crates/rv-core/src/undo.rs:845`、準備済み行操作は`crates/rv-core/src/undo/prepared_lines.rs:98`で直接rawを使う。後者は同169付近で元undoを作業bufferへ移して履歴を記録する。途中で新しい履歴を記録しない現状を保持する（inspected）。
- Bufferの永続データ形式、Transaction/UndoSaveの意味、カーソル・marks・原byte・版・保存状態、既存期限/ケース/比較フィールドを維持する。新しい利用者向け機能やM4/M5、No-I/O規定の完了は範囲外。

## 選ぶ形

`Buffer::apply`がTransactionから暗黙変換できるCore rootから再exportする公開のopaque入力型`ApplyRequest`を受ける案を選ぶ。型のfieldは非公開、通常の`From<Transaction>`は常に履歴記録を有効にする。履歴を記録しない入力の生成はCore内だけへ限定し、既存の2内部呼出元が使う。既存の`apply(Transaction)`呼出は維持する。

applyと検証kernelをCoreの非公開子moduleへ移し、raw methodはそこでprivateにする。兄弟moduleがrawを直接呼べない構造にし、既知の全編集入口を公開applyへ通す。履歴なしの場合は通常applyの履歴準備/recordを行わず、旧rawと同じ検証・公開を行う。bufferに一時的な記録停止flagを置かない。

```mermaid
flowchart LR
  T[通常Transaction] --> R[履歴あり入力]
  U[Core内部の再生・行編集] --> N[履歴なし入力]
  R --> A[Buffer.apply]
  N --> A
  A --> K[子moduleのprivate検証kernel]
  K --> P[検証完了後だけ本文・版を公開]
  P --> H[通常入力だけ履歴を記録]
```

署名案は`pub fn apply(&mut self, input: impl Into<ApplyRequest>) -> ChangeNotice`。実装コードはこの文書へ重複して置かない。

## 他案と費用

- Buffer上の記録停止flag：変更は少ないが、panic時の復元/再入と中間状態の追加が必要になるため採らない。
- 公開UndoSaveに記録なしvariantを追加：少ない変更で済むが、Core外へ現状ない履歴迂回の権限を公開するため採らない。
- 選択案：Coreのlib/undo/prepared-lines、検証kernelの新moduleとテストが対象。主なdiffは既存kernelの移動。通常呼出の型互換性と移動のレビュー費用がある。外部に公開済みの既知client/ABIを前提にはしない。

## 反証と実装順

#TODO(agent): UNVERIFIED — opaque入力の型推論とmodule内private methodが想定どおり入口を制限できることは未実行。CI終了後、最小compile probeと既存呼出の全buildで先に確かめる。`.apply(tx.into())`や関数pointer等が互換性を壊す、または記録なし経路で旧rawにない履歴/カーソル検証が走るなら、この案をそのまま実装しない。

1. 既存通常apply・undo/redo・準備済み行操作の本文/全byte/marks/通知/版/履歴/保存状態と、不正Transaction後の状態不変を先にgolden化する。新規history-nodeなしの内部経路とCore外の権限制限も検証する。この段落は実装後に実測へのリンクへ置換する。
2. kernelは意味を変えず移動し、通常/内部入力をapplyへ集約する。既存raw直呼出が兄弟moduleからcompileできないことを確認する。完了後はコードを唯一の構造記述とし、この移動手順を削除する。
3. Core/Engine/Exの関連履歴・起動遅延load・置換/行操作回帰、fmt/clippy/workspace全test、実使用runtimeの再buildと固定Native差分を実行する。公開型/依存の横断監査も再実行する。成功するまではチェックリストを閉じない。

実装後に残すのは選択理由と受入証跡だけで、構造・署名・手順の計画部分と上の未実行markerは削除する。
