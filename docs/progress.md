# 進捗

## 現在

M0の初期化中。開始時点には設計文書3件のみで、コードとコミットはなかった。
直前のgoal turnは初回のため分類対象なし。

## 作業の範囲と検証計画

全体はM0〜M5とリリース検証。今回の単位はworkspaceの雛形と同期EditorのEvent/Effect定義。編集・端末・I/Oの実装完了は主張しない。
予測: Editorの終了とリサイズのテストを実装前に失敗させ、実装後に成功させる。fmt/clippy/workspace testを通す。

## 次の作業

M0のイベント集約ループ、描画、端末、Vim pty差分ハーネスを順に実装する。M0の通過条件を満たすまでM1には進まない。

## 環境

rustc/cargo 1.92.0。ローカル `/usr/bin/vim` は8.2（Debianパッチあり）。外部送信・push・hooks変更は実施しない。

## 直近の検証結果

- 実装前の `cargo test -p rv-engine` は未定義のEditor/Event/Effectで失敗（exit 101）。
- 実装後の `cargo fmt --all --check`、`cargo clippy --workspace --all-targets --all-features -- -D warnings`、`cargo test --workspace --all-features` は全てexit 0。実テスト3件成功。予測どおり。
- `q` のQuit要求はM0の一時的な入口。M1以降のNormal操作とEx入口へ置き換える。
- Event/EffectはKey/Resize/TimerとQuit/SetTimerの骨格のみ。ファイルや拡張イベントの定義、タイマーの実際の配送は未実装なのでチェック項目は未完了のまま。
- 全crateの依存は設計の向きに設定。まだ外部依存なし。最終クローン検証、性能計測、pty検証は未実施。
- 今回はコードと状態文書を新設したためprogress。阻害要因なし。
