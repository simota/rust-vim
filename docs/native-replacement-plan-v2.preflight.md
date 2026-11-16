# 原byte置換文字列計画の事前点検（改訂2のsnapshot）

対象はnative-replacement-plan.md。製品実装は未着手。規則はR1「元byte/文字値/描画を分ける」、R2「slot/tilde/非同期を通して元sourceを持つ」、R3「literalとcaptureの規則を混同しない」、R4「未検証経路のguardを外さない」、R5「古い公開str APIとI/O依存方向を保つ」。計画の①〜⑥は全図で同じ順序を表す。

## 使用・依存・データ

```text
使用: str利用者 ──既存wrapper──▶ ① typed Engine [new]
      Exの元source ──③ slice───▶ ① pattern/replacement bytes
      filename string mode ────▶ ① UTF8 wrapper（rawを許可しない）

依存: ③ rv-ex ───▶ ①② rv-engine ───▶ rv-core ByteText
                       │    │
                       │    └──▶ ② 純粋なNativeScreen
                       └───────▶ rv-regex（既存capture）
      ② rv-view / startup_terminal ──▶ Engineの質問
      filesystem I/O ──▶ Root（Engineから依存を増やさない）

データ: 元sourceのbyte
          ↓ ③ parse済み範囲をslice
        ① PreviousSubstitute ──▶ tilde展開/previous_replacement
          ↓ 元unitの先頭byteと全幅
        ① Literal ByteText ──▶ 基底だけ再符号化＋後続slice
        ① Quoted ByteText [new] ──▶ 元基底でgrouping→先頭byte＋元後続slice
          ↓                        ↓
        既存capture経路           finishの引用/行分割
          └─────────▶ 変更済み本文/実保存byte
        元source ──② formatter──▶ logical byte
                         └───────▶ 物理cell＋cursor
```

既存の所在はsubstitute.rs:22,32,195,451、case.rs:75、lib.rs:555、confirm.rs:79,723、ex/substitute.rs:61,141。新規はtyped replacement入口とliteral専用経路。R1/R2/R3/R5を点検した。攻撃例はraw FF/UTF8ÿ、overlong 0、A＋overlong U+0345。全体canonical化やcapture再利用では既にNative252の反例があるため計画はそれらを棄却している。

## 実行順・状態・失敗

```text
順序: ③ Ex parse → ① prepare → compile → 既存候補列挙
                                      ├─同期変更→既存undo
                                      ├─②質問→Typed回答→既存継続
                                      └─readonly/Load→既存要求ID→再開

状態: 待機なし → compile済み
                   ├─不一致→既存E486→後続bar停止
                   ├─質問中→y/n/a/q/l→変更/次候補/終了
                   ├─readonly待ち→応答/割込→既存再開/取消
                   └─Compile失敗→型付き報告→後続bar停止
      質問中/待機中 ──実Ctrl-C──▶ 既存queue取消/確定分保持

失敗: ① compile ──エラー──▶ 既存順で保存したslot/報告を保持
      ① 展開   ──0値─────▶ 置換出力を切る（外側の本文tailは保持）
      ② 描画   ──legacy───▶ physical cellとcursorを別々に照合
      ③ parse  ──未接続raw▶ guardで拒否（本文を変更しない）
      ④⑤ gate ──不一致──▶ source/実行物/失敗を保持、guard解除保留
```

R2/R4を質問→割込→継続と、raw replacement→flagsの境目で攻撃した。先行query/error合成は今回pattern段階のMessageLineを再利用し、ByteTextをStringから再構成しない。状態や要求IDの新しい所有者は増やさない。元のreadonly/Load応答の順序、候補列挙の量子・Ctrl-Cを継承する。

## 入力境界・負荷・構築・証明

```text
入力: 外部byte → 既存parse → ③ pattern/replacement範囲
                           └→ それ以外のrawは拒否
      数値引用/レジスタ入力 → 既存入力変換 → Engine元source
      programmatic入力 → 元source（前者と同じ値とは限らない）

負荷: ① 展開文字列 → 一回のByteText走査 → 元unit/結合slice
      既存regex候補数・入力量子・実行上限を増やさない
      ② 端末幅 → 既存の中央省略 → 幅に応じたcell/位置

構築: ① typed所有/展開/golden
        ↓
      ② 質問/capture/string-mode/readonly回帰
        ↓
      ③ Ex slice/guard/Native252/物理入力
        ↓
      ④標準gate → ⑤固定比較 → ⑥証跡/commit

証明: R1 → ① Native252＋②質問/physical cursor
      R2 → ①履歴＋③再利用/undo/継続/割込
      R3 → ①control/composing＋旧2890/capture/string mode
      R4 → ③negative flags＋④⑤の完了前はguard維持
      R5 → ④旧str利用者/拡張有無build＋依存graph
```

入力変換と置換rendererの境界を攻撃した。register/数値のFFはUnicodeÿの質問、programmatic FFは`<ff>`となる実測があり、入力側を同じbyteだと仮定する案は不可。負荷図のO(n)走査は設計であり性能達成の証明ではない。最終の100MB/p99/起動目標は別の未達条件として残す。

## 画面・操作・画面遷移

```text
画面: [1 本文preview/候補強調]
      [2 replace with <元sourceの表示> (y/n/a/q/l/^E/^Y)?]
      [3 物理cursor（表示Stringの長さとは別に照合）]

操作: 1 ← 既存snapshot/候補/確定prefix
      2 ← ② full captionの元byte/Native formatter/背景
      3 ← ② NativeScreen＋通常/起動時の既存位置規則
      y/n/a/q/l/^E/^Y ← 既存Typed応答/要求ID、独自readerを作らない

遷移: 通常本文 → 質問 → 受理/拒否 → 次質問/本文
                     ├─Ctrl-E/Y→既存scroll要求→同じ質問
                     ├─実Ctrl-C→確定分を保って本文へ
                     └─起動時canonical→改行/VEOF→既存ACK→本文

運用: ④⑤失敗 → 原source/runtime/入力/出力を保存
               → 同じ入力で診断 → ①〜③へ戻る
      ⑥ローカルcommit → 次の固定clone全CI（最終完了は別判定）
```

R1/R4を質問中/回答後/ACK/後続編集で攻撃した。programmaticの5/6byte質問は末尾に旧commandの`u`が残る一方、数値/registerは空白となる。物理cellだけでなくcursorまで照合する要件を計画へ含めた。中央省略・readonly・canonicalは既存経路の全回帰を維持する。

## 点検結果

依存、使用、data flow、sequence、states、failure、trust、load、build、proof、screen design/spec/flow、operationsの14視点を上で描いた。永続data lifetime、DB table/ER、networkは、保存format/DB/通信を変更しないため対象外。data lifetimeはメモリ所有についてデータ図で扱う。

最大の未証明点はliteralのgroupingと質問のphysical投影。前者には既存native_string_stepを再利用する具体案とNative252の反証入力がある。後者は既存NativeScreenにcell/cursorの所有があることを読取確認したが、Raw captionへの適用結果は未実行である。計画の①〜②で実測し、③のguard解除の前に解決する。事前点検を実装成功と扱わない。

#TODO(agent): UNVERIFIED — ②のlong/readonly/canonicalを含むlegacy質問描画は未検証。guard解除前にNativeのcell/cursorと比較する。計画・点検はローカルのみで、外部への送信や代理agentによる確認は行っていない。

## 改訂2で閉じた設計欠陥

```text
F1/R1: 元FF（invalid）＋raw結合文字
        ↓ 引用でUnicodeÿへ変換してLiteralに混ぜる [棄却]
       新しいÿを基底として後続を保存してしまう → Nativeと不一致
       元FFをQuotedに保持 → 原境界で区切る → 後続を別処理 [改訂2]

F1/R3: 元lam＋raw alef
        ↓ 引用でLatin文字へ変換してLiteralに混ぜる [棄却]
       Arabicの元連結を失う → alefを誤って再符号化
       Quotedに元groupを保持 → byte変換後も元後続sliceをコピー [改訂2]

F2/R4: 生成中の252行JSON → 先にprobe [誤観測]
       100行部分成功/別readで失敗 → 元結果を保持
       同じgeneratorの実終了 → 全252行/hash固定 → 180対象を照合 [改訂2]
```

F1は初案150条件の4不一致で実証し、Quotedを保持する改訂2の150とescape/結合30の計180で出力byteが全一致した。F2はfixtureの読取順の問題で、条件やassertを弱めず、同じgeneratorの終了と入力hashを先に確認する。元の独立Rust probeと全失敗は/tmp/rust-vim-native-replacements-8fdf8f0へ残す。初案snapshotは同dir/plan-v1にも保持する。

図の14視点は改訂2でも維持し、データ図のQuotedと証明図のNative252/独立literal180を追加した。literalの出力方式だけがexecutedであり、実Engineのslot/履歴/cursorと②のphysical投影/long/readonly/canonicalは未検証。改訂2の③でguardを外す前にこれらを解決する。
