# 人の確認待ち

## M0 CI

次の項目は実際のCI実行を伴うため `[ ]` のまま残す。

- CIイメージでVim 8.2を固定
- 毎コミットの `cargo test` をCIで実行
- CI上でVimとの比較が1件通る

代替検証: ローカルのVim 8.2で `sh scripts/ci.sh` が成功。ビルド・fmt・clippy・全テスト・pty smoke・差分3件を含む。DockerfileはVim v8.2.3995のソースをSHA-256で固定し、同じスクリプトを実行する。Docker上の結果はprogressに記録する。

人の手順: GitHub ActionsのCIワークフローを実行し、docker buildとdocker runの成功、Vimバージョンと差分3件の成功をログで確認する。自動実行の確認には以後の各コミットで同じジョブが起動することも確認する。この作業ではpush・外部公開は行わない。

夜間実行と主要端末の手動確認は、対応する実装とローカル検証が済んだ時点で追記する。
