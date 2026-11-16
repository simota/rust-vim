# 原バイトのEx Normal入力（作業中の計画）

目標は、原バイト付き`+command`を既存のEx処理へ渡し、Normal本文ではNativeの文字値へ復号して、挿入・置換・再生まで保持すること。全体のM0〜M5目標やM3親の完了条件は縮めない。

`/tmp/rust-vim-raw-plus-1dd9d7f`のNative18観測では、setは元byteを保持するが、Normalの挿入とrはFFをC3BF、overlong slashをslashへ変換し、surrogate・Unicode上限超過・5byte値も保持した。現行driverの12観測ではUTF8の2対照だけが一致した。

`Key::Char(char)`と`Command::Replace.replacement: char`（rv-engineのlib.rs/parser.rs）、`execute_normal_text`のstr（ex_normal.rs）が表せる範囲を越える。BodyをStringへ変換したりU+FFFDへ置き換えたりするとNativeと違う結果になる。

Coreに0〜0x7fffffffの`NativeCodepoint`を置く。既存の`ByteText::from_native_codepoint`と検証・符号化を共有する。通常のcharキーを保ちつつ非scalarキーを追加し、置換の文字値も同じ型へ接続する。u32を無検査で渡す案は、範囲外値を作れるため採らない。挿入専用の迂回はrの6観測を満たさないため採らない。

流れは、Ex ByteText → plus語の引用除去 → set等は元byte／NormalはNative文字値へ復号 → 所有入力キュー → 挿入・置換 → Buffer::applyと記録・再生。I/O完了・取消・外側barの所有は既存のplus継続を使う。

接続済みの範囲と残る境界を以下に記録する。

Coreの文字値と既存ByteText変換の共通化は31a1942で受入済み。次の接続ではキー・挿入・r・dot repeat・マクロ記録/文字列再生と、Ex NormalのByteText入口を実装した。Normalはlegacy UTF8を文字へ復号するが、通常のset等は元byteを保持する。既存のstr入口は互換wrapperとして残す。

非scalarキーを含むmappingの補完候補もByteTextで保持する。一覧の翻訳は補完と異なり、Nativeのmb_unescape（src/mbyte.c）の4byte上限とstr2special（src/message.c）のfallbackに従う。D800/110000/200000/7fffffffの実Native一覧byteと補完候補を保存し、Engine APIで設定したmappingの回帰へ対応付けた。Exの数値キー定義そのものを全領域へ拡張したという受入ではない。

追加5Rust testを含む標準10commandは2326passed/failed0/ignored0。新Native比較は7領域×挿入/rの14件について保存byte・cursor・エラー・dot registerを一致させた。最初の比較はNative silent batchの初期行が末尾、driverが先頭という準備差で14不一致だった。同じNormal commandに元のgg0を追加して開始位置を明示し、全field/領域/期限とsource保護は維持した。元失敗は証跡へ保持する。

残る接続は原byteの診断とload後のraw plus実行。早期拒否はまだ残し、set/Normalの個別成功だけで除かない。未知command・検索番地の原byte診断、コピーしたdot tapeの特殊byte再生、物理入力decoderの全Native領域も、この接続だけで完了とはしない。型・保存・全状態・実PTY、標準gateとI/O境界を元の受入条件で検証し続ける。

次の診断境界をNativeで3件採取した。`+bogus`の後へFF/D800/110000の元byteを付けると、v:errmsgとredirのE492末尾はそのbyteを保持する（`native-plus-error/observations.json`）。したがってStringへ投影したエラーだけでは足りない。EngineにはMessageLineの元byte/表示と、既存file報告へ同じlinesを合成する経路がある。既存の文字列errorとline.textの対応を保ち、単なる原byte拒否の削除で済ませない。

この設計は「setにもNormalと同じ文字復号を適用すべき」と判明したら誤りになる。現在の6領域×2経路の実byte観測は両者の違いを示す。検索番地や未知commandの原byte診断も元byteが必要で、Normal入力型だけで解決したとは扱わない。

作業範囲から、参照版/backend変更、テスト削減、入力の一律lossy変換、未対応の既知差異への分類は除く。未接続の経路と親MVP・最新全CIは引き続き未完了として扱う。

E492の直接/Normal内エラーはbacf08d基点の次の修正でMessageLineへ接続した。元byteの代理文字化を新2Rust testでred→green、Native14と実PTY3で全field一致、旧4群99比較と全2328Rust/標準10commandも成功。一般の原byte診断やraw plus全体の完了とはしない。

検索番地のNative4件ではFF/C3BFが2行目、D800が3行目、110000が4行目へ移り、検索registerは各入力の元byteを保持した。次はsearch_addressとRegex::compileのstr入口、Expr::Literal/ClassItemのcharという境界を接続する。検索本文側がNative文字値を読めることだけでは、patternの非scalarと元byte履歴を表現したことにならない。

検索patternのNative32条件と、元byte位置/文字値/列幅を分ける接続方針を[native-pattern-plan.md](native-pattern-plan.md)へ置いた。これはNative側のgoldenと設計であり、Rustの新入口・検索番地・raw plusの実装完了ではない。
