# パーサのファジング

Linuxでnightly-2026-11-06とcargo-fuzz 0.13.2を使う。ASanとdebug assertion/overflow checkを有効にしたcargo-fuzzの既定ビルドで、正規表現ASTとExの純粋なパーサを検査する。検索実行やOSのI/Oはこのtargetへ含めない。

```sh
rustup toolchain install nightly-2026-11-06 --profile minimal
cargo +nightly-2026-11-06 install cargo-fuzz --version 0.13.2 --locked
python3 scripts/fuzz.py regex_parser
python3 scripts/fuzz.py ex_parser
```

それぞれ最低1800秒実行する。`RV_FUZZ_SECONDS`で増やせるが、1800秒未満は拒否する。最大入力は16 KiB、各入力の期限は10秒、RSS上限は1024 MiB。UTF-8文字列を受け取るAPIなので、不正なUTF-8入力は処理対象外とする。構文エラーの返却は正常であり、panic・sanitizerエラー・宣言した不変条件の破れを失敗とする。固定seedはtargetごとに異なる。

`seeds/`は追跡する初期入力、`corpus/`は実行時に増える入力、`artifacts/`は失敗の再現入力。実行時corpusは追跡しないが、削除や縮小はスクリプトで行わずCI artifactにも保存する。結果JSONとログは`target/fuzz-results/<target>/`へ保存する。JSONは終了コードだけでなくlibFuzzer自身の実行秒数が要求を満たすことと、lockfileが変わらないことも確認する。

再現は`cargo +nightly-2026-11-06 fuzz run <target> <artifactファイル> --fuzz-dir fuzz -- -runs=1`で行う。これは固定入力の再実行であり、30分のファジングの代わりにはしない。
