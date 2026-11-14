# Buffer::applyへの内部編集集約案（改訂2）

計画のみ。製品基点8dff288、文書基点f5c8aec。原案のgeneric署名は最小コンパイル例で反証され、そのまま実装しない。証跡は`/tmp/rust-vim-buffer-apply-f5c8aec`。原案と旧事前審査snapshotも同所およびGit履歴へ保存した。

## 保持するもの

全ての物理変更を`Buffer::apply`へ通す。設計書160行の`apply(Transaction) -> ChangeNotice`、Transactionの既存field、既存UndoSave3値の意味、本文/原byte/marks/通知/版/履歴と不正Transactionの原子性を保持する。Bufferへ記録停止flagを足さない。M4/M5やNative未確定障害の修正は範囲外。

既存入口はCore lib.rs:457、検証kernelは478–938、迂回する既存2経路はundo.rs:845とundo/prepared_lines.rs:98。後者は169–182で履歴を結んで一括公開する（inspected）。

## 選択

- applyと検証kernelをCoreの非公開子moduleへ移し、raw methodはそこでprivateにする。兄弟moduleからのraw呼出しを型検査で拒否する。
- `UndoSave`へ、公開opaqueトークンをpayloadに持つ内部用variantを追加する。トークンのfieldと生成関数は子module内に閉じ、Default/公開constructor/公開factoryを設けない。Core内の2経路だけがprivate関数でTransactionをその指定へ変換する。
- 公開applyの引数はTransactionのまま。内部指定では通常のcursor/marks履歴準備とrecordを省略し、旧rawと同じ検証/公開と通知返却だけを行う。通常3値の処理順は移動だけにする。
- prepared batchの入力がContinueである既存検査は変えず、検査後の作業bufferへの適用直前だけ内部指定へ変換する。返す通知、予約header、undo再生後の保存marks/EMPTY処理は変えない。

## 実行した反証と互換性コスト

Rust 1.92.0で最小例を10回コンパイルし、全て登録した予測に一致した（executed）。具体Transaction署名では通常/into/型付き関数pointerが通る。原案のgeneric署名は明示Transactionとpointerが通る一方、`.apply(tx.into())`でE0283となる。子module private kernelの兄弟アクセスはE0624となる。

トークン案は具体署名の通常/into/pointerが通り、外部crateのfield初期化をE0451、内部constructor参照をE0603で拒否した。ただし公開enumへのvariant追加は既存3値だけの網羅matchをE0004にする。これは互換性コストであり、「全API互換」とは主張しない。既知のworkspaceのundo_save読取先はCore applyとprepared batchで、履歴記録側は既存値の比較で処理する。実crate全buildで再確認する。公開済みの外部consumer/ABIを前提にしない現計画では、設計書の具体署名と呼出し推論、外部から履歴を迂回できないことを優先する。既知の外部consumerが判明したらこの選択を再検討する。

## 他案

- generic ApplyRequest：新型1個で済むがinto推論が変わり、原案の中止条件に当たったため不採用。
- Bufferの記録停止flag：公開APIの変更は避けられるが、panic/再入時の復元と状態を増やすため不採用。
- payloadなしの公開UndoSave値：少ない変更だがCore外へ履歴迂回の権限を渡すため不採用。
- 改訂案：公開enumのvariantとopaque型1個を増やす費用がある。Core lib/undo/prepared-lines、新kernel module、境界検査とgoldenが対象で、主なdiffは既存kernelの移動になる。

## 実装前後の検証

#TODO(agent): UNVERIFIED — 最小例は通過したが、実Coreへの組込み・内部2経路のgolden・外部権限/兄弟private境界の実crate検査・全gate/Native回帰は未実行。改訂した視点を事前審査し、実crateのbaseline/goldenと境界redを得てから製品を変更する。

1. 通常apply・undo/redo・prepared batchの全byte/marks/通知/版/履歴/保存状態と、後続不正Edit/終端不正/stale予約を現行実装で確認する。元兄弟raw経路がcompileできることを境界redとして示す。
2. kernelを移動して2経路を共通入口へ接続する。兄弟raw拒否と外部トークン生成拒否、通常Transaction/into/pointer受理を実crateで検証する。
3. Core/Engine/Exの関連履歴・起動遅延load・置換/行操作、fmt/clippy/workspace全testと実runtime再build、固定Native回帰・公開型/依存の横断監査を実行する。元ケース/期限/fieldを保持し、成功まで完了印を付けない。

実装後は選択理由と実測証拠だけを残し、手順・署名の重複・未実行markerと役目を終えた事前審査snapshotを削除する。
