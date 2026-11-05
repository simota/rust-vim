# 人の確認待ち

## M0 CI

次の項目は実際のCI実行を伴うため `[ ]` のまま残す。

- CIイメージでVim 8.2を固定
- 毎コミットの `cargo test` をCIで実行
- CI上でVimとの比較が1件通る

代替検証: ローカルのVim 8.2で `sh scripts/ci.sh` が成功。ビルド・fmt・clippy・全テスト・pty smoke・差分3件を含む。DockerfileはVim v8.2.3995のソースをSHA-256で固定し、同じスクリプトを実行する。Docker上の結果はprogressに記録する。

人の手順: GitHub ActionsのCIワークフローを実行し、docker buildとdocker runの成功、Vimバージョンと差分3件の成功をログで確認する。自動実行の確認には以後の各コミットで同じジョブが起動することも確認する。この作業ではpush・外部公開は行わない。

主要端末の手動確認と夜間ファジングは、対応する実装とローカル検証が済んだ時点で追記する。

## M1 夜間性能計測

- 夜間の性能計測をCIで実行

代替検証: `.github/workflows/nightly.yml` を作成し、同じ `sh scripts/bench.sh` をローカルで実行してexit 0。release・全featureで、3種の100 MBファイルを含む全10条件×100件の性能ゲートとCriterionの全10条件の統計計測を通過した。最大の起動2.993 ms、開く時間219.110 ms、入力の最大p99 0.715 ms。詳細と全サンプルはperformance.md/performance-indexed.jsonに記録した。

人の手順: GitHub Actionsの `Nightly performance` を手動またはスケジュールで実行する。ジョブ成功とperformance artifact内のobservations.jsonが全10条件・各100件以上・passed=trueであること、Criterionの結果があることを確認する。スケジュールは18:17 UTC（翌日03:17 JST）。この作業ではワークフローを実行・送信していない。
