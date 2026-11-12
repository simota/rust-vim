# 人の確認待ち

## M0 CI

次の項目は実際のCI実行を伴うため `[ ]` のまま残す。

- CIイメージでVim 8.2を固定
- 毎コミットの `cargo test` をCIで実行
- CI上でVimとの比較が1件通る

代替検証: ローカルのVim 8.2で `sh scripts/ci.sh` が成功。ビルド・fmt・clippy・全テスト・pty smoke・差分3件を含む。DockerfileはVim v8.2.3995のソースをSHA-256で固定し、同じスクリプトを実行する。Docker上の結果はprogressに記録する。

参照版の補足: 旧ローカル実行の/usr/bin/vimはUbuntu security patch付きだった。上流3995と件数境界が異なるため、現在はscripts/ci.shの先頭でcheck-vim-reference.pyがpatch範囲1-3995と保存byte対照を要求する。Dockerfileと同じSHAのソースからビルドしたvimをPATHへ選ぶ。Ubuntu版の過去の成功はその版での証拠として残し、上流版の全CI成功へ読み替えない。上流版での全CI再検証はローカルで行う残作業であり、新たな人待ち項目ではない。

追加回帰の確認点: `scripts/differential-write-errors.py`はroot実行で権限失敗を迂回しないよう、検証子プロセスをUID/GID65534へ落とす。ローカルUID1000では元fixture/別fixtureの各29件を検証したが、UID0分岐自体は未実走。既存のDocker/CI実行時にこの29件と全fixture/file/権限比較の成功も確認する。新しい人待ちカテゴリではなく、上記CI/container確認の一部とする。

人の手順: GitHub ActionsのCIワークフローを実行し、docker buildとdocker runの成功、Vimバージョンと差分3件の成功をログで確認する。自動実行の確認には以後の各コミットで同じジョブが起動することも確認する。この作業ではpush・外部公開は行わない。

主要端末の手動確認と夜間ファジングは、対応する実装とローカル検証が済んだ時点で追記する。

## M1 夜間性能計測

- 夜間の性能計測をCIで実行

代替検証: `.github/workflows/nightly.yml` を作成し、同じ `sh scripts/bench.sh` をローカルで実行してexit 0。release・全featureで、3種の100 MBファイルを含む全10条件×100件の性能ゲートとCriterionの全10条件の統計計測を通過した。最大の起動2.993 ms、開く時間219.110 ms、入力の最大p99 0.715 ms。詳細と全サンプルはperformance.md/performance-indexed.jsonに記録した。

人の手順: GitHub Actionsの `Nightly performance` を手動またはスケジュールで実行する。ジョブ成功とperformance artifact内のobservations.jsonが全10条件・各100件以上・passed=trueであること、Criterionの結果があることを確認する。スケジュールは18:17 UTC（翌日03:17 JST）。この作業ではワークフローを実行・送信していない。

## M3 夜間パーサファジング

- 正規表現とExのパーサを夜間CIで実行

代替検証: `.github/workflows/fuzz.yml`と同じ`python3 scripts/fuzz.py <target>`をLinuxで各1801秒実行し、両方passed/終了コード0。regex_parserは6,158,417回、ex_parserは12,307,322回、最大RSS799/514 MiB、失敗artifactは各0。ASanとdebug assertion/overflow checkを使い、source/target/lockのhash、実行条件と結果を`target/fuzz-results/`へ保存した。実行器は1800秒未満の設定を拒否し、固定入力の再現を30分の成功とは数えない。初期seed32件と、更新されたcorpusを保持する。最初に見つかったAST根の深さ制限違反は回帰テストと同じseedを残して修正し、その後の30分実行で検証した。

人の手順: GitHub Actionsの`Nightly parser fuzzing`を手動またはスケジュールで実行し、両matrix jobの成功を確認する。artifactのresult.jsonでstatus=passed、returncode=0、fuzz_seconds>=1800、lock_unchanged=trueを確認し、run.logとcorpus/artifactsも保存されていることを確かめる。スケジュールは18:47 UTC（翌日03:47 JST）。この作業では外部のworkflow起動やpushを行っていない。
