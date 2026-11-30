# 既知の差異

| 項目 | 再現キー列 | rust-vimの仕様と理由 |
| --- | --- | --- |
| 内部エンコーディング | `:set encoding=latin1<CR>` | Vimは内部エンコーディングを変更する。rust-vimはE518を返し、内部処理をUTF-8に固定する。文字コードの変換はファイルの読み書きで扱う |
| VimL式による置換 | `a` が2行あるファイルの先頭で `:s/a/\=toupper(submatch(0))/<CR>`、または `:%s/a/\=toupper(submatch(0))/<CR>` | Vimは式を評価して対象行の `a` を `A` にする。rust-vimは式置換の診断を表示し、本文を保持する。設計でVimLを対象外としているため |
| fileencodingsの既定値 | `:set fileencodings?<CR>`、`:set fencs&<CR>` | 設計のファイルI/O節に従い`utf-8,cp932,euc-jp,latin1`を使う。固定Vimのcompiled defaultは`ucs-bom,utf-8,default,latin1`で、各々の`&`/`&vi`/`&vim`は自身の既定へ戻る。日本語のCP932/EUC-JP候補を既定で選ぶという設計判断を守るため。判定アルゴリズムの差分比較では両側へ同じ候補列を明示する |
| backspaceの既定値 | `tail` で `A<BS>X<Esc>`、空バッファで `ia<CR><BS>b<Esc>` | 既定値をVim 9.1と同じ`indent,eol,start`にし、Insert開始位置や行頭を越えて削除する（`taiX`、`ab`）。固定Vim 8.2.3995のcompiled defaultは空で、`tailX`、`a\nb`になる。設定ファイルなしでも行を越える削除を使えるようにするため（ユーザー決定）。`:set bs=`で固定Vimと同じ挙動になる |
| 矩形選択 | `Ctrl-V` | 1.0の対象外（ユーザー決定）。Blockwise貼り付けは対象 |
| 起動設定の不正UTF-8 | `printf '0r raw\377.txt\nset number\n' > init.vim` と `printf 'found\n' > "$(printf 'raw\377.txt')"` を実行し、本文が1行以上の `input` を同じディレクトリに置いて `-u init.vim input` で起動 | 固定Vimはファイル名に元バイト `ff` を含むファイルを読み込む。rust-vimは設定ファイルをUTF-8に限定する設計に従い、その行を診断して次の行の `set number` を実行する |
| 国旗の削除 | `🇯🇵` の先頭で `x` | 拡張書記素全体を削除。Vimは前半のみ。UAX #29を採用 |
| ZWJ絵文字の削除 | `👨‍👩` の先頭で `x` | 拡張書記素全体を削除。Vimは先頭絵文字のみ。UAX #29を採用 |
| Latin1で表現できない文字の保存 | 元byteが`ff 61 0a`のファイルをLatin1として開き、`:%s/\(.\)/\U\1/g<CR>:w!<CR>`（`\u`も同様） | 変換後の本文は双方`ŸA`。固定Vimは`bf 41 0a`を書き、本実装は元byteを保って保存を拒否する。設計のファイルI/O節が、`:w!`でも表現不可の場合は元ファイルを変更しないと定めているため |
| 大小無視の単一行置換で行末外や文字途中に達する一致 | `k` の行で `:%s/K/X/gi<CR>:w!<CR>`。`s` の行に `ſ` を使う場合や、`kKX` の行で `&` または `\0` を使う場合も該当する | 固定Vimのリテラル探索はパターン側の文字幅から終端を報告し、置換後の保存に行の入力範囲外のバイトが混ざる場合がある。rust-vimは対象行を編集の上限にし、不正な終端の一致全体を捕捉として使うとE43を返す。単一行の置換を実在する入力バイトの範囲に収めるため |
| UCS-2で表現できない文字の保存 | UTF-8の`😀`を開き`:w! ++enc=ucs-2 output<CR>`（`ucs-2le`も同様） | 固定Vimは下位16bitの`f6 00`を書き、CONVERSION ERRORを表示する。本実装は表現不可を拒否して既存targetを保つ。設計の全codec共通の表現不可拒否を適用するため |
| Latin1保存での未完UTF8の原byte | `41 c0`を`:e ++enc=utf-8 ++bad=keep source<CR>:w! ++enc=latin1 output<CR>` | 固定Vimは検査passの残留列とin-place変換で`c0 c0`を書く。本実装は本文のASCII `41`と未復号単独byte `c0`を対応する1byteずつ書き、`41 c0`を保つ。設計のByteText由来とLatin1の1byte対応を守るため。`41 f0 80 80`でも固定Vimは`f0 80 80 00`となるが本実装は原列を保つ |
| 変換検査後の保存先破壊 | `41 f0 80 80`を`:e ++enc=utf-8 ++bad=keep source<CR>:w! ++enc=koi8-r output<CR>`（UTF-7/ISO-2022-JPも同様） | 固定Vimは第2passでE513になり既存outputを0byteへ切り詰める。本実装は全変換を保存先変更前に行い、error時は既存outputを保つ。設計の原子的保存と書込失敗時の元データ保持を適用するため |
| VimL式マッピング | `:nmap <expr> Q "x"<CR>` | 明示的に拒否する。設計の非目標にVimL処理系と既存Vimプラグインの互換が含まれるため |
| 最終行の改行がないファイルの保存 | 末尾改行のない`A`を開き`:w!<CR>` | 設計のファイルI/O節どおり、末尾改行の有無を保持する。Vim既定のfixendoflineは改行を補うため、byte差分ではNativeにnofixeolを明示する。`scripts/differential-file-format-eof.py`でunix/dos/macの双方の出力を固定する |
| 入力端末コードの復元失敗で表示する名前 | `zz` が未登録の端末で `:set t_zz&<CR>` | E436の名前をコードの2バイトに限る。固定Vim 8.2.3995は終端のNULがない2バイト配列を文字列として診断へ渡し、名前の後ろに範囲外の文字が混ざることがある。実端末比較はこの範囲外の文字だけを除き、診断、確認待ち、保存内容、端末復元を照合する |
| 旧内容のバックアップを作れない宛先への追記 | 別ユーザー所有で自分には書き込み権限だけがある既存ファイルを宛先にして `:w >> target \| set number<CR>` または `:w! >> target \| set number<CR>` | 固定Vimは追記し、後続の設定も実行する。rust-vimは旧内容を同期して復元できる場合に追記するため、この条件では保存エラーを出し、旧内容・inode・モードを保持する |
| 強制終了後の未保存編集 | ファイルを開いて `iX<Esc>` を入力し、復元用の記録を同期した状態で強制終了した後、同じファイルを開く | Vimはスワップファイルを使う。rust-vimは設計のファイルI/O節に従い、独自形式の編集ジャーナルを読み、`:recover` によるバッファへの復元を案内する。詳細は[復元手順](recovery.md) |
| LSPホバー | LSPサーバを設定したビルドで、名前付きバッファを開き `:lsphover<CR>` | rust-vimは設計のLSP拡張としてカーソル位置の情報をサーバへ要求する。Vim 8.2の組み込みにはこのコマンドがない |
| Luaフック | Luaプラグインの `BufWrite` を設定して `:w<CR>` | rust-vimは設計に従いLua 5.4のフックを実行する。Vim 8.2の自動コマンドとはプラグインAPIが異なる |
| 構文規則 | `syntax` featureのビルドで `source.rs` を開く | rust-vimはRustのtree-sitter文法を使う。VimLのsyntaxファイルには依存しない |
| Vi互換モード | `:set compatible<CR>` | 固定VimはVi互換モードに切り替わる。rust-vimはE518を返す。設計でVi互換モードを対象外としているため |
| `noesckeys` と左矢印の診断 | `abcdef` の行で `:set noesckeys<CR>0liX` の後に端末から左矢印の元バイト `1b 5b 44`、続けて `Y<Esc>` を送る | 挿入モードを抜け、続く `[D` は通常モードで受け取る。VimはCマクロ定義の検索結果がないためE388を表示する。設計の通常モードの対象操作にCマクロ定義の検索は含まれず、`noesckeys` の互換性はモード遷移、本文、カーソル、保存結果で確認する。`scripts/pty-esckeys.py` は指定の3画面でVimのE388とrust-vimの空欄を個別に固定し、同じ条件の他の観測値も照合する |

上記は仕様であり、未実装機能を許容するリストではない。

検証: `scripts/differential.py` の指定差異2件は、Vimの削除内容（`🇯` / `👨`）とrust-vimの削除内容（`🇯🇵` / `👨‍👩`）を固定して、残ったテキスト・カーソル・全対象レジスタを比較する。分類全体のスキップは行わない。

Latin1の差は`scripts/differential-substitute-case-bytes.py`で、元入力、双方の変換後本文、Nativeの出力byte、本実装の元byte保持を2件ごと固定して検証する。他10件の保存byteは厳密一致を要求する。未解決の読込やNativeの不安定な結果は、この差へ含めない。

単一行置換の境界は `scripts/differential-replacement-history.py` で検証する。固定Vimの数値終端と件数、rust-vimの診断、別名保存の期待byte、元ファイルの保持を12条件で照合する。`scripts/probe-substitute-bytes.py` は元44件の保存byteの厳密比較を続ける。[境界調査と再現条件](native-substitute-boundary.md)

追加codecの保存差分では、上記の表現不可拒否・単独原byteの1byte対応・変換失敗時のtarget保持をそれぞれ独立した期待値として検証する。Nativeの元byte、error、本文/設定を全件保持し、他の条件の不一致をこの分類へ含めない。
