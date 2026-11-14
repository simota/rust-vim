# rust-vim向けの固定設定

fancy-regex 0.20.0の配布crateをローカルに保持します。元archiveのSHA-256は `20ed7f62ce0ae0da1a8b93c3c7104ab7e0760a74491e097c701fff966e945390` です。元のLICENSEとソースを保持し、実処理の変更は `src/compile.rs` の `options_to_raconfig` にある `RaConfig::new().pool_capacity(1)` の1行です。このAPIを持つ`regex-automata` 0.4.18を最低版にし、vendorの単体テスト用lockも同版へ合わせています。プロジェクト本体の解決版は元から0.4.18です。

既定pool容量のCPU数照会はLinuxのcgroupファイルを読み、同期・I/OなしのEditor内で起こります。明示容量にするとその照会を行わずにpoolを構築できます。容量1はpoolのキャッシュライン数で、複数スレッドでの競合に影響し得ます。照合規則やバックトラック上限の設定は変えていません。

`crates/rust-vim/tests/editor_handle_io.rs` が、冷えた検索/置換をfd I/O禁止下で検証します。依存更新時はこの差分と元配布内容を再照合します。
