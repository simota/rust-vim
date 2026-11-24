# 固定Vimの置換範囲の境界調査

固定Vim 8.2.3995の単一行置換を対象に、不正な一致終端を調査した。行の境界を守る現在の仕様とその検証は、本ページの末尾に記す。

## 調査対象と同一性

`scripts/probe-substitute-bytes.py` の元44ケースを変更せず、その入力byteとコマンドをすべてGDBで実行した。元スクリプトのケース生成ASTから再生成した44組と観測入力の完全一致を確認した。スクリプトSHA256は `7946cd66b61352f7d1a978372da44ac75e9733a01cb8dfc0813fbecf7ec4d83a`。

参照は既存のVim 8.2.3995 Big ELFを同一byte・modeで独立directoryへコピーしたもの。実行前後のSHA256は `d9409827efd0cabea67f21ded8f95a510bdeb00e7096ba646bb5ac99e132d2fe`。再build、backend変更、基準版変更は行っていない。環境は所有directoryのHOME/TMPDIRとPATH/SHELL/LC_ALL/TERMのみ。GDBの初期化・auto-load・debuginfodを無効にした。

ソースはDockerfileが固定する上流tag `v8.2.3995` のarchive（SHA256 `0ee1c1dd0269939e67a9904174b4f6cc8c1767c415ceb7a836c17a2db5185adb`）から読み出したもの。

## 実測した機構

`src/regexp_nfa.c:5657` の `find_match_text` は、先頭候補を見つけた後の幅 `len2` を入力文字ではなく `MB_CHAR2LEN(regstart)` で初期化する。case0の入力 `k` に `%s/K/X/gi` を実行すると、cleanup直前で `regstart=8490`、`col=0`、`len2=3`、`reg_ic=1`、入力は `6b 00`。NFAのreturnは成功1、start/end列は0/3だった。したがって置換のcopy処理より前に不正な終端が成立している。

| 元case番号 | 観測した終端 |
| --- | --- |
| 0–3 | 1byteの `k` に対して3、行末超過 |
| 8–11 | 1byteの `s` に対して2、行末超過 |
| 16–19 | `kKX` の列3、`K` のUTF-8の途中 |

既存の保存byte不一致10件（0–3、8–11、17、18）はすべてこの12件に含まれる。残り32ケースでは同じ種類の成功終端を検出しなかった。16と19は従来Rustとの保存byteが一致していたケースであり、この調査で不一致へ読み替えない。

`&` / `\0` でE43となる元6件は追加のbreakpointで確認した。`src/regexp.c:2288` の損傷判定時、case1/2は残長2、9/10は1、17/18は−2で、すべて `copy=1`、`*s=0`。文字単位のcopyが不正なbyte終端を通り越し、NULで停止していた。`src/ex_cmds.c:4532` 付近ではend列をcopycolへ渡し、4649付近で残りの文字列を連結するため、行外終端は入力外のメモリを文字列として読む経路にも達する。

## 証跡と限界

証跡は `/tmp/rust-vim-native-boundary-c5082c1/`。`debug/all44-boundaries.json`、`debug/damaged6-boundaries.json`、`debug/analysis.json` と各ケースの生GDBログ・保存fileを保持する。最初の単発診断では起動時の非buffer検索のNULL位置情報を読む観測エラーがあり、そのログも保持した。元44件の本観測ではNULLを除外し、観測エラー0だった。2つの実行前予測はいずれも実測で確認した。

入力外byteの値は安定した期待値にできない。元44比較の入力、assert、失敗結果を診断の証跡として保持する。

## 現在の境界保証

`docs/design.md` の単一行置換と `docs/decisions.md` の2026-11-24の判断に従い、編集は対象行の末尾に収め、不正な範囲全体を参照する置換はE43を返す。この仕様を既知の差異に記録した。恒久試験は固定Vimの `match()` と `matchend()` で数値終端を採取する。括弧付きの正しい1バイト終端も対照にし、件数専用の `n` で双方が一致を1件と数えることを確認する。rust-vimでは同じ3入力の各4置換で、診断、元ファイルの保持、別名保存のバイト列を固定する。[既知の差異](known-differences.md)
