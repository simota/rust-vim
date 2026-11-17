# modified設定の実装準備（仮・未実装）

本書は実装前の仮説と検証順を置く足場である。受入後は決定と理由をdecisionsへ移し、実装手順を重複して残さない。状態: PARTIAL。

対象はM3の`modified`/`mod`設定である。`modifiable`/`ma`による編集拒否は別項目として続ける。M3親や全体の目標からは除かない。ユーザーの作業指示に従い質問はせず、固定Vimの実測を判断基準にする。

## 確認済み

- `Editor::buffer_is_modified`は本文の保存状態・fenc/ff/eolの差・回復状態を合成する（crates/rv-engine/src/saving.rs:112、inspected）。
- `Buffer::matches_saved_state`はundo nodeの`force_modified`と`unreported_state`を既に使っている（crates/rv-core/src/undo.rs:268、inspected）。
- `record_undo_save`は他nodeのflagと保存回数も変更するため、そのまま手動nomodifiedへ転用できない（同492、inspected）。
- Native44系列308状態では、nomodifiedはundo sequenceとsave_cur/save_lastを変えない。単一編集→nomodified→undo→redoでは編集前・編集後とも未変更扱いとなった。通常保存のように比較基準のversionを現在へ移すだけの案は、この観測に一致しない（/tmp/rust-vim-modified-70ca9e0-audit/native1-preserved、executed）。
- fenc/ff/eolの変更後のnomodifiedは、その設定を未変更の基準にする。global/local値は分かれ、global modがtrueでもenewは未変更となる。通常の編集はglobal値を変えない（同上、executed）。
- 現Rootはset mod/nomodifiedをE518で拒否し、Nativeの変更済み状態と2件とも異なる（同root-red1-preserved、executed）。

## 選択

1. 既存保存APIを呼ぶ案は保存回数と過去履歴の意味を変えるので採らない。
2. Engineに別の変更済み集合を作る案は、undo/redo/earlier/laterへ既存状態と二重の追従を要求するので採らない。
3. 既存undo nodeの変更済みflagを操作するCore APIを追加する案を第一候補とする。Core/Engine options/savingと直接の回帰を変更する。新しい永続形式は作らず、通常保存の処理は維持する。採用は下の反証条件を確認してからとする。

API候補は`Buffer::set_modified(&mut self, modified: bool, saved: u64)`。本文version、undo sequence、保存回数を変更しない。nomodifiedは現在nodeのforce flagを下げ、既存の未報告状態によって現在と元の保存状態を共に未変更として扱う。Engineはそのときfenc/ff/eolの保存基準も揃える。option getterは本文編集後の動的な現在値を返し、global値は明示setterだけで変える。

## 反証と順序

- Native Exスクリプトでは複数normalが同じundo groupになったため、実端末で独立した入力の5系列34状態を採取した。編集1をnomodifiedにした後の編集2は別headerとなり、編集1と元の本文へundoした場合は未変更、編集2へredoした場合は変更済みとなった。手動modified→編集→nomodified→undoでは元の手動modifiedが復元する。node単位のforce/unreported flagを使う案と整合する（native-pty3-preserved、executed）。今後の分岐・実保存の試験で足りなければAPI案を見直す。
- 最初の実装可能な一歩はCoreで手動flagを変えた後のundo/redo・保存回数を固定する失敗テスト、およびExのalias/scope/resetの失敗テストである。fileformatsの本体比較・保存・commitが終わるまで製品sourceを編集しない。
- 実装後は動的getter、通常編集、metadata、同名保存・別名コピー・保存失敗と保存待機中の変更を照合する。既存undo/save/Ex比較を維持し、標準検証と実端末比較後にだけ受入する。
- UNVERIFIED: 回復状態と同時進行する保存要求の扱いは既存の安全条件と照合が必要。未検証のままmodified全体を完了扱いにしない。
- DEFERRED: modifiableはff/fencをE21で拒否する一方、eol/bin/modifiedを許すことまでNativeで確認した。編集/Insert/Ex/read/undo全経路の拒否は次の独立した作業とし、目標の残件として維持する。

端末採取の初回native-pty2は、ファイルが作成されてからJSONが書き終わるまでの間に読み取って失敗した。全失敗を保存し、Nativeのwritefile完了後にrenameで公開するnative-pty3では全5系列が終了0・端末復元・元file保持となった。製品の試験ではなく観測器の修正であり、Rootの実装一致はまだ主張しない。
