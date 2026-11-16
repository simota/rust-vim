# filename置換計画の事前点検

対象は`native-filename-syntax-plan.md`改訂3。初版/改訂2のsheetは保存する。T2 / inspected＋Native136 executed。製品実装は未検証。ユーザーの「質問せず判断」に従ってNativeを判断基準とする。外部refute・委譲は行わない。

## 依存と所有

```mermaid
flowchart TD
  A[Ex元command ByteText] --> B[filename または shell展開]
  C[補完pattern ByteText] --> D[共通modifier parser 新接続]
  B --> D
  D --> E[pattern / replacement ByteText 新接続]
  E --> F[Engine文字列置換 新API]
  F --> G[既存Regex compile_string_text]
  F --> H[既存Replacement string_mode]
  F --> I[既存FilenameSubstitution 値と診断]
```

現存箱はplanの根拠節にある各ファイルを読んだ。parserとAPIの新しい線だけが未実装。攻撃: str sliceからByteTextを作り直すとFFとUnicodeの区別が失われる。対策は元suffixのsliceを所有し、ByteTextを全3入口から渡すこと。raw位置を別持ちしない（不変条件: 元byte保持）。

## offsetと許可範囲

```mermaid
flowchart LR
  A[元suffix storage offset] --> B[ASCII構文を走査]
  B --> C[pattern / replacement span]
  C --> D[元sliceでByteTextを抽出]
  B --> E[消費rawの位置検査]
  E -->|field外| X[従来エラー]
  E -->|field内| F[置換実行]
  F --> G[元usedでcommandを前進]
```

攻撃: raw delimiterまで許可するとNativeのbyte区切りと現strのchar走査が食い違う。planはraw許可をpattern/replacement内に限定し、delimiterを実行前に拒否する。出力名の長さをusedへ流すと続く`:t`やbarが欠落するため、usedは元storage offsetだけとする。両方ともplanへ明記済み。UTF8のdelimiter途中を一般対応したことにはしない。

## I/O継続

```mermaid
sequenceDiagram
  participant E as Ex parser
  participant P as 既存pending command
  participant R as Root file I/O
  E->>P: 元ByteText commandとresolvedを保存
  E->>R: 既存ModifyFilename pathとASCII modifiers
  R->>P: request ID付きpath
  alt ID一致
    P->>E: 元commandと追加resolvedで再開
    E->>E: 元field sliceから置換を再実行
  else stale
    P->>P: 既存規則で無視
  end
```

`rv-engine/src/ex.rs:598`の元command所有を確認。攻撃: Ioへの退避でsuffixのraw位置が消える経路。planはIo要求のmodifiersへraw構文を混ぜず、元commandの再parseを維持する。補完でも元suffixと解決済みpathを保持するので同じ規則になる。取消・stale・失敗・複数path要求の順序は新しい状態機械を作らず既存testに加えて検査する（実装時UNVERIFIED）。

## 値と診断の失敗経路

```mermaid
flowchart TD
  A[文字列置換] --> B{regex compile}
  B -->|成功| C[値byteを置換]
  B -->|回復可能なE54等| D[元値とNative診断を保持]
  B -->|未対応構文| E[従来Err]
  C --> F[後続modifier]
  D --> F
  F --> G{結果が空か}
  G -->|空| E
  G -->|値あり| H[値と診断を呼出元へ返す]
```

攻撃: Native process exit1を136全件の採取失敗と誤認した。実測で130/131番だけがE54、他134番は診断なし、136すべて値を返すことを確認した。oracleはエラー位置と全文も固定し、processの成功だけで同値を判定しない。回復エラーを値なしへ変える新driverは不適合なので、typed byte入力時には値と診断を両方返す必要がある。旧str driver出力形式は維持する。

全4viewと所有/offset/継続/診断のseamを点検した。永続schema・network・新threadのviewはplanに変更がなく不要。設計上の未解決rank1–3は0。実装/全入力交差/実Main受入はUNVERIFIEDであり、事前点検の成功を製品成功へ読み替えない。


## 比較と次実装の隔離

```mermaid
flowchart LR
  A[Root 本文replacementの最終source] -->|copy2とSHA属性一致| B[filename独立worktree]
  C[既存followup sourceとruntime固定] --> D[同じNative19監督]
  B --> E[独立target Rust build 1本]
  E --> F[次Engine136 golden]
  D --> G[19群終了と監査]
  G --> H[Root本文replacement受入commit]
  F --> I[次実装と別検証]
  H --> J[次変更だけをRootへ持ち戻す]
  I --> J
```

攻撃: 次buildが比較中の実行物を上書きする、あるいは先行修正を前段の受入結果へ混ぜる。targetとworktreeを分離し、Root持ち戻しを受入後に限定する。`source-before.json`が次変更の基線で、本文19群は別のsource/runtime manifestを保持する。Root/既存followupへbuildしない限り同じ実行物に書込みはない。初回の独立test開始前に他Rust build不在をOSで確認した。全5viewを点検し、変更したのは順序と隔離だけで、前4viewのAPI/値/失敗契約は同一。次実装と全体受入はUNVERIFIED。


## patternと入力の過長byteの歩進

```mermaid
flowchart LR
  A[pattern C181] --> B[既存parserのcanonical Aと継続81]
  C[input C181] --> D[物理groupは2byte]
  D --> E[canonical幅1で継続81へ進む 新修正]
  B --> F[基底と継続値のmembership照合]
  E --> F
  F --> G[元2byteのspanとcapture]
  H[raw NUL pattern] --> I[式を終端 新修正]
  I --> J[空pattern または未閉じcaptureのE54]
```

攻撃: pattern側を物理幅へ直すと過長starと結合記号のNative期待を破る。初回の幅補正を既存6testが反証したため撤回し、上流NFAの入力側clen/canonical歩進に合わせた。新136と追加48に加え既存Native32/負lookahead/全852が成功。旧matcher対照も再compileを確認して非0となる（counterfactual-matcher.json）。raw NULで早期終端するとcapture内ではNative E54となり、式外では空patternとして全Native136の期待を保つ。全6viewを点検済み、実装の実Main/driver/全標準gateの受入はUNVERIFIED。
