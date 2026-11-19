# 既知の差異

| 項目 | 再現キー列 | rust-vimの仕様と理由 |
| --- | --- | --- |
| fileencodingsの既定値 | `:set fileencodings?<CR>`、`:set fencs&<CR>` | 設計のファイルI/O節に従い`utf-8,cp932,euc-jp,latin1`を使う。固定Vimのcompiled defaultは`ucs-bom,utf-8,default,latin1`で、各々の`&`/`&vi`/`&vim`は自身の既定へ戻る。日本語のCP932/EUC-JP候補を既定で選ぶという設計判断を守るため。判定アルゴリズムの差分比較では両側へ同じ候補列を明示する |
| 矩形選択 | `Ctrl-V` | 1.0の対象外（ユーザー決定）。Blockwise貼り付けは対象 |
| 起動設定の不正UTF-8 | `printf '0r raw\377.txt\n' > init.vim` で設定を作り、同じ元バイトの名前 `raw\xff.txt` を用意して `-u init.vim` で起動 | 固定Vimはそのファイルを読み込む。rust-vimは設定ファイルをUTF-8に限定する設計に従い、その行を診断して次の行へ進む |
| 国旗の削除 | `🇯🇵` の先頭で `x` | 拡張書記素全体を削除。Vimは前半のみ。UAX #29を採用 |
| ZWJ絵文字の削除 | `👨‍👩` の先頭で `x` | 拡張書記素全体を削除。Vimは先頭絵文字のみ。UAX #29を採用 |
| Latin1で表現できない文字の保存 | 元byteが`ff 61 0a`のファイルで`:%s/\(.\)/\U\1/g<CR>:w!<CR>`（`\u`も同様） | 変換後の本文は双方`ŸA`。固定Vimは`bf 41 0a`を書き、本実装は元byteを保って保存を拒否する。設計のファイルI/O節が、`:w!`でも表現不可の場合は元ファイルを変更しないと定めているため |
| UCS-2で表現できない文字の保存 | UTF-8の`😀`を開き`:w! ++enc=ucs-2 output<CR>`（`ucs-2le`も同様） | 固定Vimは下位16bitの`f6 00`を書き、CONVERSION ERRORを表示する。本実装は表現不可を拒否して既存targetを保つ。設計の全codec共通の表現不可拒否を適用するため |
| Latin1保存での未完UTF8の原byte | `41 c0`を`:e ++enc=utf-8 ++bad=keep source<CR>:w! ++enc=latin1 output<CR>` | 固定Vimは検査passの残留列とin-place変換で`c0 c0`を書く。本実装は本文のASCII `41`と未復号単独byte `c0`を対応する1byteずつ書き、`41 c0`を保つ。設計のByteText由来とLatin1の1byte対応を守るため。`41 f0 80 80`でも固定Vimは`f0 80 80 00`となるが本実装は原列を保つ |
| 変換検査後の保存先破壊 | `41 f0 80 80`を`:e ++enc=utf-8 ++bad=keep source<CR>:w! ++enc=koi8-r output<CR>`（UTF-7/ISO-2022-JPも同様） | 固定Vimは第2passでE513になり既存outputを0byteへ切り詰める。本実装は全変換を保存先変更前に行い、error時は既存outputを保つ。設計の原子的保存と書込失敗時の元データ保持を適用するため |
| VimL式マッピング | `:nmap <expr> Q "x"<CR>` | 明示的に拒否する。設計の非目標にVimL処理系と既存Vimプラグインの互換が含まれるため |
| 最終行の改行がないファイルの保存 | 末尾改行のない`A`を開き`:w!<CR>` | 設計のファイルI/O節どおり、末尾改行の有無を保持する。Vim既定のfixendoflineは改行を補うため、byte差分ではNativeにnofixeolを明示する。`scripts/differential-file-format-eof.py`でunix/dos/macの双方の出力を固定する |

上記は仕様であり、未実装機能を許容するリストではない。

検証: `scripts/differential.py` の指定差異2件は、Vimの削除内容（`🇯` / `👨`）とrust-vimの削除内容（`🇯🇵` / `👨‍👩`）を固定して、残ったテキスト・カーソル・全対象レジスタを比較する。分類全体のスキップは行わない。

Latin1の差は`scripts/differential-substitute-case-bytes.py`で、元入力、双方の変換後本文、Nativeの出力byte、本実装の元byte保持を2件ごと固定して検証する。他10件の保存byteは厳密一致を要求する。未解決の読込やNativeの不安定な結果は、この差へ含めない。

追加codecの保存差分では、上記の表現不可拒否・単独原byteの1byte対応・変換失敗時のtarget保持をそれぞれ独立した期待値として検証する。Nativeの元byte、error、本文/設定を全件保持し、他の条件の不一致をこの分類へ含めない。
