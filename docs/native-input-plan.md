# 原バイトのEx Normal入力（作業中の計画）

目標は、原バイト付き`+command`を既存のEx処理へ渡し、Normal本文ではNativeの文字値へ復号して、挿入・置換・再生まで保持すること。全体のM0〜M5目標やM3親の完了条件は縮めない。

`/tmp/rust-vim-raw-plus-1dd9d7f`のNative18観測では、setは元byteを保持するが、Normalの挿入とrはFFをC3BF、overlong slashをslashへ変換し、surrogate・Unicode上限超過・5byte値も保持した。現行driverの12観測ではUTF8の2対照だけが一致した。

`Key::Char(char)`と`Command::Replace.replacement: char`（rv-engineのlib.rs/parser.rs）、`execute_normal_text`のstr（ex_normal.rs）が表せる範囲を越える。BodyをStringへ変換したりU+FFFDへ置き換えたりするとNativeと違う結果になる。

Coreに0〜0x7fffffffの`NativeCodepoint`を置く。既存の`ByteText::from_native_codepoint`と検証・符号化を共有する。通常のcharキーを保ちつつ非scalarキーを追加し、置換の文字値も同じ型へ接続する。u32を無検査で渡す案は、範囲外値を作れるため採らない。挿入専用の迂回はrの6観測を満たさないため採らない。

流れは、Ex ByteText → plus語の引用除去 → set等は元byte／NormalはNative文字値へ復号 → 所有入力キュー → 挿入・置換 → Buffer::applyと記録・再生。I/O完了・取消・外側barの所有は既存のplus継続を使う。

実装順序は次のとおり。この順序の説明は実装後に削り、採用理由と実観測を残す。

1. Coreの文字値と既存ByteText変換の共通化は実装済み。Native由来の符号化vectorと上限拒否、新2test/全2321Rustで検証済み。
2. キー・挿入・r・再生へ接続し、通常charの元テストを保ってNativeの挿入/r観測を比較する。
3. Ex NormalのByteText入口と診断を接続し、load後にraw plusを実行する。早期拒否は下流が動いてから除く。
4. 型・保存・全状態・実PTY、標準gate、I/O境界を検証する。型を追加しただけではraw plus完了にしない。

この設計は「setにもNormalと同じ文字復号を適用すべき」と判明したら誤りになる。現在の6領域×2経路の実byte観測は両者の違いを示す。検索番地や未知commandの原byte診断も元byteが必要で、Normal入力型だけで解決したとは扱わない。

作業範囲から、参照版/backend変更、テスト削減、入力の一律lossy変換、未対応の既知差異への分類は除く。未接続の経路と親MVP・最新全CIは引き続き未完了として扱う。
