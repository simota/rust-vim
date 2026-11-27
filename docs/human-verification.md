# 人の確認待ち

## M0 CI

次の項目は実際のCI実行を伴うため `[ ]` のまま残す。

- CIイメージでVim 8.2を固定
- 毎コミットの `cargo test` をCIで実行
- CI上でVimとの比較が1件通る

ローカルでは、`a88eaf5` の新規クローンで固定Vim 8.2.3995を使い、`sh scripts/ci.sh` が終了コード0で完走した。ビルド、整形、Clippy、Rustテスト2,995件、保存の障害注入、端末試験、固定Vimとの差分テストを実行した。DockerfileはVim 8.2.3995のソースをSHA-256で固定し、同じCIスクリプトを使用する。[全CIの検証記録](../target/verification/release-a88eaf54a71a1b2a7749e5f5c33fb33e9a82c516/ci.log)

参照版の補足: 旧ローカル実行の/usr/bin/vimはUbuntu security patch付きだった。上流3995と件数境界が異なるため、現在はscripts/ci.shの先頭でcheck-vim-reference.pyがpatch範囲1-3995と保存byte対照を要求する。Dockerfileと同じSHAのソースからビルドしたvimをPATHへ選ぶ。Ubuntu版の過去の成功はその版での証拠として残し、上流版の全CI成功へ読み替えない。上流版での全CI再検証はローカルで行う残作業であり、新たな人待ち項目ではない。

Unicodeシェル変換のCI試験は、fixtureの採取時と参照実行ファイルのハッシュが異なる場合、対象の実行ファイルで同じ版・保存バイト検査を行う。実行パス、ハッシュ、属性を検査結果と照合し、756件の固定期待値、保存保護、実行前後のハッシュ検査を適用する。単独実行では採取時のハッシュを要求し、CIと同じ検査を使う場合は `--verify-reference-build` を明示する。

ローカルでは、`a88eaf5` の追跡ファイルからDockerfileをビルドした。依存関係とVimのレイヤはキャッシュを再利用した。イメージ内の追跡ファイル1,560件のハッシュがコミットと一致し、固定Vim 8.2.3995で保存バイトの基準4件が一致した。制御端末と `TERM` を外したコンテナでRustテスト2,995件が通過し、失敗・無視は0だった。[Docker検証記録](../target/verification/release-a88eaf54a71a1b2a7749e5f5c33fb33e9a82c516/docker/)

`9e5daca` のローカルDocker検証では、UID 0で同コミットの実行ファイルとスクリプトを起動し、保存エラー29件と読込エラー99件を照合した。子プロセスをUID/GID 65534に落とした状態で、診断、保存結果と検証用ファイルの権限が一致した。[権限テストの記録](../target/verification/release-9e5dacad1b11df7a3b148512e9d50402310c0831/exact-preflight/container-permissions/container-root-complete.tsv)

2026-11-16のローカル全CI追補: 固定30d7062の元jobはencoding名比較757件のassertで終了1となった。source1144/runtime39/helper5の最終監査差異0で、全CI成功ではない。fenc/空本文は全757一致・Native error0だが、Rootの正常な[New]報告を空と要求していた。NormalのNative PTYで正常報告を採取する候補は元757入力を全成功し、元batchのinput/fenc/error/textとの同一性も要求した。恒久scriptへ反映し、現行版でも元757失敗→757全一致と標準2319Rustを検証した。その後、`a88eaf5` のローカル全CIで同じ比較が通過した。

人の手順: GitHub ActionsのCIワークフローを実行し、docker buildとdocker runの成功、固定Vimの版、保存バイトの基準試験、差分テストの成功をログで確認する。自動実行の確認には以後の各コミットで同じジョブが起動することも確認する。この作業ではpush・外部公開は行わない。

## M1 夜間性能計測

- 夜間の性能計測をCIで実行

代替検証: `.github/workflows/nightly.yml` を作成し、同じ `sh scripts/bench.sh` をローカルで実行してexit 0。release・全featureで、3種の100 MBファイルを含む全10条件×100件の性能ゲートとCriterionの全10条件の統計計測を通過した。最大の起動2.993 ms、開く時間219.110 ms、入力の最大p99 0.715 ms。詳細と全サンプルはperformance.md/performance-indexed.jsonに記録した。

人の手順: GitHub Actionsの `Nightly performance` を手動またはスケジュールで実行する。ジョブ成功とperformance artifact内のobservations.jsonが全10条件・各100件以上・passed=trueであること、Criterionの結果があることを確認する。スケジュールは18:17 UTC（翌日03:17 JST）。この作業ではワークフローを実行・送信していない。

## M3 夜間パーサファジング

リリース候補の代替検証では、固定 `920f13e` の正規表現・ExパーサをASan付きで各1,801秒実行した。2,087,417回と18,680,013回を処理し、終了値は両方0、失敗artifactは0。ターゲット、パーサの実行時ソース、ロックファイルは現行候補と一致した。[ローカル実測](../target/verification/fuzz-920f13eb14c3be5ee8c2a9aaddb316b3d2d1e617/)。

- 正規表現とExのパーサを夜間CIで実行

初回の代替検証（履歴）: `.github/workflows/fuzz.yml`と同じ`python3 scripts/fuzz.py <target>`をLinuxで各1801秒実行し、両方passed/終了コード0。regex_parserは6,158,417回、ex_parserは12,307,322回、最大RSS799/514 MiB、失敗artifactは各0。ASanとdebug assertion/overflow checkを使い、source/target/lockのhash、実行条件と結果を`target/fuzz-results/`へ保存した。実行器は1800秒未満の設定を拒否し、固定入力の再現を30分の成功とは数えない。初期seed32件と、更新されたcorpusを保持する。最初に見つかったAST根の深さ制限違反は回帰テストと同じseedを残して修正し、その後の30分実行で検証した。

2026-11-16の再検証: commit `9f11802` の独立checkoutで、元の30分・16 KiB・入力10秒・RSS1024 MiB制限とseed/target/assertを変えず逐次実行した。

| target | libFuzzer実行秒 | 実行回数 | 最大RSS | 失敗artifact |
| --- | ---: | ---: | ---: | ---: |
| regex_parser | 1801 | 8,043,311 | 676 MiB | 0 |
| ex_parser | 1801 | 21,829,461 | 518 MiB | 0 |

両方passed/終了0、ASan/debug assertionの実build flagsと実行ELFを確認した。source1146file・実行物2・監督helper・lockは不変。初期corpusの41,563/23,704件は全て欠落/変更0で保持し、新規968/2031件をRootのcorpusにも追加した。最終corpusは42,531/25,735件。この受入時点のe78f492までのsource差分はEngineのfilename registerとExの実行処理だけで、当時のparser定義/target/lockには変更がない。最新commit全体のCIと夜間remote実行の確認は別である。全source・実行物・最終corpus・結果・生logを[再検証の証跡](../target/verification/parser-fuzz-9f11802.tar.gz)へ保存した（SHA256 `4ef6767a55658d99d7ad2e899094e3f691a16ba1b137e9d9fa5682c06870f4e0`）。同一archiveを`/tmp/rust-vim-evidence-cache/`にも保持する。

追補: `:edit +command` の単語を外側のbar/commentより先に走査する修正でEx parser定義を変更した。上記9f11802の成功は履歴として保持し、この変更後のファジング受入とはしない。91f1729の独立コピーで同じ元30分ずつの再実行が両方成功した。regexは1801秒/6,902,799回/peak670MiB、Exは1801秒/16,916,406回/peak531MiB、両終了0・artifact0・lock不変。source1150/runtime2/helperの前後監査差異0、元corpus42,531/25,735件は全hashで欠落/変更0を確認し、増分857/2425fileをRootへ非破壊追加した。最終corpusは43,388/28,160件。実targetのbuild fingerprintでASan/debug assertions、同じ実ELFでASan/coverage symbolを確認した。証跡は[91f1729の全検証](../target/verification/parser-fuzz-91f1729.tar.gz)（39,290,454byte、SHA256 `40d5dd04eb8c47acee56c1e6be189c32e7fe78238fc646e323852ca96e5f0150`）と同一cacheに保持する。さらに後のload後実行変更を、この固定91f1729の受入へ読み替えない。

2026-11-17の再検証: filenameのraw検索・置換構文を含むcommit `cbd7b06` の独立worktreeで、元の各30分・最大16 KiB・入力10秒・RSS1024 MiBと固定seedを維持して逐次実行した。regexは1801秒/2,120,500回/peak645MiB、Exは1801秒/54,600,477回/peak577MiB、両終了0・artifact0・lock不変。固定source1210と初期corpus（regex47,937/Ex32,026にfilename pattern34を追加）は全hash/属性で欠落/変更0。実ELF2個のASan symbolを確認した。build fingerprintがこのcheckoutに存在しないため、debug assertionsの設定は実commandの-O/--releaseなしとインストール済みcargo-fuzz0.13.2の設定sourceから確認し、そのsourceも保存した。実binaryの検査と設定sourceの根拠を区別する。

Rootの既存corpusを保持し、新規1824/1158fileのみ追加した。最終corpusは49,761/33,184件。全source・実runtime・最終corpus・初期/最終監査・実行結果を[cbd7b06の全検証](../target/verification/parser-fuzz-cbd7b06.tar.gz)へ保存した（64,186,108byte、SHA256 `d8ffcc632cdbdba1ab273d75903ec73fcb21f90c1131382bb0a232f0738ad968`）。archive全84,182entryを再読込し、source/corpus/runtime84,157entryのhash/属性がmanifestと一致した。同一archiveを`/tmp/rust-vim-evidence-cache/`へ保存した。後続のI/O/readonly等の実行処理、最新全CI、夜間remote実行の受入とは区別する。

2026-11-19のローカル再検証では、固定コミット `a4ddea5` の独立checkoutで、前回と同じ入力サイズ・期限・メモリ上限と固定seedを使った。Exパーサは1801秒で19,860,103回、最大RSS 576 MiB。正規表現パーサは1801秒で1,926,258回、最大RSS 577 MiB。両方とも終了コード0、失敗artifactなし、lock不変。実行物のASanとカバレッジのシンボルを確認した。

固定ソース1382件と初期コーパス82,945件は欠落・変更なし。Exに1318件、正規表現に1091件を非破壊で取り込み、最終コーパスは34,502件と50,852件になった。全86,751項目の内容と属性を再読込検証した。アーカイブは49,216,237バイト、SHA-256は `62d7f8b0b2ef95fcf713a87ef0e9b0dd04235504adb6c8cd26740775f1f16dde`。[ローカル再検証の証跡](../target/verification/parser-fuzz-a4ddea5.tar.gz)


2026-11-26のローカル再検証は、固定コミット `0f98e37` の隔離環境で元の固定シード、16 KiB上限、入力10秒、RSS 1,024 MiB、ASanを使った。

| 対象 | 実行時間 | 実行回数 | 最大RSS | 失敗artifact |
| --- | ---: | ---: | ---: | ---: |
| Ex | 1,801秒 | 34,231,536 | 580 MiB | 0 |
| 正規表現 | 1,801秒 | 2,316,058 | 623 MiB | 0 |

両方とも終了値0。初期コーパス85,354件、ソース1,455点、ロックファイルのハッシュが一致した。ローカルの結果JSONと実行ログは `/tmp/rust-vim-m3-final-fuzz-latest` が指すディレクトリにある。

人の手順: GitHub Actionsの`Nightly parser fuzzing`を手動またはスケジュールで実行し、両matrix jobの成功を確認する。artifactのresult.jsonでstatus=passed、returncode=0、fuzz_seconds>=1800、lock_unchanged=trueを確認し、run.logとcorpus/artifactsも保存されていることを確かめる。スケジュールは18:47 UTC（翌日03:47 JST）。この作業では外部のworkflow起動やpushを行っていない。

## M4 端末文字幅

- 主要端末で文字幅を手動確認する

代替検証では `rv-view` の描画スナップショット4件と `rv-tui` の差分描画12件を実行した。全角文字を1セルの文字に置き換える試験では、全描画と差分描画の文字、全角文字の継続セル、色・反転・下線、カーソル位置と表示状態を `vt100` の全セルで比較した。全角文字を含む実端末PTYで `Ctrl-L` と `:redraw!` による画面復元も確認した。

人の手順

1. Linuxで普段使用する端末を開く。xterm系と使用中の別実装の端末でそれぞれ実行し、端末名・版・フォントを記録する。起動前に `stty -g` の出力を控える。
2. UTF-8の一時ファイルに `abc日本語`、U+0065とU+0301を並べた結合文字、幅が曖昧な `·`、絵文字 `🙂` を入れ、`rust-vim -u NONE ファイル名` で開く。狭いウィンドウで全角文字が右端をまたいで折り返すように幅を変える。
3. `:set ambiwidth=single` と `:set ambiwidth=double` で `·` の後のカーソル位置を確認する。通常モードで `l` を押し、全角文字の後半セルや結合文字の途中に止まらないことを確認する。
4. 全角文字を `v` で選び、`c`、`Z`、Escapeで置き換える。後半セルに旧文字や色が残らないこと、`Ctrl-L` と `:redraw!` の前後で本文とカーソルが一致することを確認する。
5. `:q!` で終了し、カーソル表示、代替画面、`stty -g` の出力が起動前の状態に戻ることを確認する。
