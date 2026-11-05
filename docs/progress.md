# 進捗

## 現在

M0の実装とローカル代替検証が完了。次はM1。開始時点には設計文書3件のみで、コードとコミットはなかった。
直前のgoal turnは端末描画とイベントループを追加したためprogress。

## 作業の範囲と検証計画

全体はM0〜M5とリリース検証。今回の単位はworkspaceの雛形と同期EditorのEvent/Effect定義。編集・端末・I/Oの実装完了は主張しない。
予測: Editorの終了とリサイズのテストを実装前に失敗させ、実装後に成功させる。fmt/clippy/workspace testを通す。

## 次の作業

M1のBufferをropeyへ置換し、Edit/Transaction/Buffer::applyとテストを実装する。M0のCI実行項目はhuman-verificationに記録し、ローカルとDockerでの代替検証を通過した。

## 環境

rustc/cargo 1.92.0。ローカル `/usr/bin/vim` は8.2（Debianパッチあり）。外部送信・push・hooks変更は実施しない。

## 直近の検証結果

- 実装前の `cargo test -p rv-engine` は未定義のEditor/Event/Effectで失敗（exit 101）。
- 実装後の `cargo fmt --all --check`、`cargo clippy --workspace --all-targets --all-features -- -D warnings`、`cargo test --workspace --all-features` は全てexit 0。実テスト3件成功。予測どおり。
- `q` のQuit要求はM0の一時的な入口。M1以降のNormal操作とEx入口へ置き換える。
- Event/EffectはKey/Resize/TimerとQuit/SetTimerの骨格のみ。ファイルや拡張イベントの定義、タイマーの実際の配送は未実装なのでチェック項目は未完了のまま。
- 全crateの依存は設計の向きに設定。まだ外部依存なし。最終クローン検証、性能計測、pty検証は未実施。
- 今回はコードと状態文書を新設したためprogress。阻害要因なし。

## 2026-11-05 描画と端末ループ

- Frame/Cell（書記素・幅・スタイル・カーソル）を追加。空バッファとコマンド入力を描画する。コマンド入力は暫定の `:q` のみ実行する。
- crossterm 0.29.0によるraw mode、代替画面、差分描画と復元を実装。入力スレッドとタイマーの完了は単一mpscチャネルへ送る。ワーカーを使うI/Oはまだないため「キー入力、ワーカー完了通知、タイマーの集約」のチェックは未完了。
- 受信イベントを空になるまでまとめて処理し、Effect投入後に描画する。TimerIdを保持する配送テスト、Quitの終了テストあり。
- 予測と結果: rv-view/rv-tui/コマンド入力のテストは未定義APIで失敗（exit 101）し、実装後成功。予測どおり。
- `cargo fmt --all --check`、`cargo clippy --workspace --all-targets --all-features -- -D warnings`、`cargo test --workspace --all-features` はexit 0。テスト計13件。vt100では差分と全描画、リサイズ時の消去、全角文字の上書きを確認。
- `cargo build -p rust-vim` と `python3 scripts/pty-smoke.py` はexit 0。pty上の入力による描画、`:q` 終了、termios属性の完全復元を確認。
- M0のVim差分ハーネスとCI構成は未実装。M1以降、性能、保存、拡張、最終clone検証は未完了。今回もprogress、阻害要因なし。

## 2026-11-05 M0差分ハーネスとCI

- Vimを `-u NONE -N -n -i NONE` でpty起動し、キーを端末経由で個別配送。getpos()/getline()/getreg()/getregtype()をwritefile()でJSONとして採取する。
- rv-engineの同期差分ドライバと、空・ASCII・日本語と複数行の初期化/Escapeの3件で内容・カーソル・レジスタが一致。編集ケースは未検証でありM1/M2で追加する。
- 先行テスト: diff-driverのcheckはEditor::with_text未定義でexit 101、実装後成功。初期Bufferと観測APIを導入。編集APIは未実装。
- 入力・汎用ワーカー・タイマー通知が同一mpscに届くテストを追加。
- `sh scripts/ci.sh` はexit 0。ビルド、fmt、clippy（全target/feature、警告拒否）、全テスト14件、pty smoke、差分3件が成功。
- `docker build -t rust-vim-ci .`、`docker run --rm rust-vim-ci` はexit 0。固定Vim v8.2.3995でも同じCIスクリプトが全て成功。実際のGitHub Actions実行は人の確認待ちとして記録。
- M0横断監査: `cargo tree --workspace --depth 1` で依存が設計の向きで循環なし。`rg`でengineのfs/io/process依存なし、ropey/tokio未導入を確認。Bufferは初期化と読み取りのみで変更経路なし。差分不一致の修正はまだない。
- M0の通過条件はローカルとDockerの代替検証で充足。人の確認待ちは許可されたCI3項目だけ。M1以降、性能、保存、拡張、最終clone検証は未完了。今回もprogress、阻害要因なし。
