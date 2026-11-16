# Native pattern計画の事前点検

対象は`native-pattern-plan.md`。規則は元byteと文字値と幅を分けること、native値の正確な一致を確認すること、既存の検索履歴/非同期所有を保つこと。実装はまだ未検証であり、ここでは設計上の接続を点検した。

## 依存とデータの図

```text
Exのsource ─slice→ EngineのByteText履歴 ─compile→ Regex
                   ↑ 再利用時も元byte             ↓
Core::ByteText/NativeCodepoint ←─ 字句処理/AST ─→ Atom predicate
Core::Snapshot ────────────────────────────────→ WordNfa
```

既存のEx→Engine→Regex→Coreの向きに収まり、Coreから上位へ型やcallbackを持ち込まない。WordNfaのContext.aliasは元のu32値を持つが、Atom.non_scalarの2bitだけではexact/rangeを区別できない。計画は値predicateを追加してこの情報落ちを避ける。

## 字句状態と幅の図

```text
元byte位置 p → 文字値 c と列長 plen
    ├─ canonical幅 == plen・先頭が非結合文字 → 通常atom → 次の元位置
    └─ 幅が異なる/結合文字 → composing列 → 元位置 p+plen
引用では p はbackslash位置 → 再解析される元byteが残る場合がある
```

Native12件の先行観測と32件のfixtureで、この分岐が必要と実行確認した。FFをÿへ変換するだけでは結合文字の2対照を壊す。C0 AAを`*`へ変換するだけでも一致なし/一文字一致の違いを壊す。計画は元位置と列長を別に持つため、この2つの誤った簡略化を除ける。具体的なAST/字句実装の正しさは次のred/greenで確認する。

## 一致判定と失敗の図

```text
scalar用の内部program ─候補→ Native文字値predicate ─確定→ 正しい元範囲
                               └ 不一致 → 次の候補
compile error ─元byte診断→ 履歴更新規則を保持して停止
```

fancy経路は現在raw Snapshotのときcoordinatorへ入る。Native patternだけがあり本文が通常Unicodeの場合も、内部の`.`等で誤って受理しないようcoordinatorを必要とする。計画の第4項はこの交差を明記した。実行上限、capture、lookaroundへのpredicate伝播は実装時に検証が必要。正/負の集合と範囲内外の10件は、2bit maskやany-characterでの誤受理を検出するために残す。

## 継続の図

```text
Ex +word → Load待ち → 成功 → 内側の所有入力 → 外側bar
                   └ 失敗/割込 → 取消（外側へ誤って進まない）
```

既存のLoad/Normal/ExContinuationを使い、新しい独立queueは作らない。単なるparser成功を理由にraw plus guardを外す経路は計画にない。単純な時系列処理なので新しい並行状態機械は不要だが、既存の遅着/confirm/割込/取消との接続は元テストで検証する。

図の範囲は依存、元byteの流れ、字句状態、候補/一致/失敗、Load継続。UIの新画面や新I/Oはないため、その図は不要。静的な事前点検は完了、実装・性能・全テスト・最新fuzzの受入は未検証のまま残す。


## a6cfde2で見つかった検索所有境界の追補

上の事前点検後、ライブラリ32条件は639787eで受入済み。Engineの追加実観測では検索register/Normal入力/番地の元byte規則が異なり、RootのNormal/番地12比較に9差が残る。Stringのままのhighlight要求/previous_patternと保存検索も読んで確認した。

```text
入力ByteText → 検索ByteText ─→ 同期検索
      │             └要求ByteText → worker → 取消/版/ID確認 → 描画
      └保存入力ByteText → Nativeキー → dot変更
Exのsource → 番地sliceByteText → 同期検索 → 元byte診断/既存ACK
```

cacheのキーだけをStringのまま残すと、同じproxy表示でも由来が違うpatternの要求を再利用しうる。入力だけ直すと、workerのprevious_patternやdotで再び元byteを失う。追補計画は全所有境界をByteTextへ揃え、診断だけを表示Stringへ分ける。workerへI/OやEditorの可変参照を持ち込まない。

実行時の正しさは未検証。新しい要求の取消/遅着と同じ版で違う本文、検索失敗と空pattern、offset/連結、operatorのdotを受入へ含める。元のstr wrapperと通常Unicodeの比較、raw plus guardの解除順も維持する。この追補を理由に完了印や既知差異を増やさない。
