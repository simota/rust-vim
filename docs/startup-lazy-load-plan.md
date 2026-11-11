# 起動argumentの遅延読込

状態: PARTIAL。bf9ac28上で原因と通常端末の回帰条件を確定する段階。productionの修正は未着手で、file MVPは未完了のままにする。

## 確認した契約

`Startup::poll`は設定を実行してからargumentを渡し、`Editor::open_startup_file`は既存の変更があると名前とmetaだけを関連付ける。このため`normal! iZ`と既存4行fileでRootはZだけを保存する。Nativeの通常端末はZ/next/last/endを保存する。`scripts/pty-config-created-file.py`が通常端末の11条件と独立の期待byteを保持する。初期/ACK/保存前の画面とrawも保存するが、現段階の判定は保存内容・元file・終了/復元であり、表示一致を証明するものではない。

NativeのGDBで、最初の文字挿入は`memline.c:ml_replace_len`が準備済みの行を受け取った後、行追加は`ml_append_flags`が呼ばれた時点で`open_buffer`へ入ることを確認した。`ins_str`は読込前の行から置換する文字列を作る。`fileio.c`は通常端末では読込後のcursorを先頭行、Exモードでは末尾行へ置く。従ってheadlessの複数コマンド/100文字境界/Unicode後続の値をPTYの期待値へ流用しない。

## 採る形と捨てる案

設定終了後に末尾を足す案は採らない。二つ目の設定コマンド、同じnormal内の後続motion、undoが既に読み込まれた本文へ作用するためである。設定前の通常openも採らない。最初の行置換が読込前に作られる契約を失う。

Engineに起動argumentの未実体化状態を持たせ、最初のNative行操作を「準備済み操作＋継続」として所有してから既存のLoad effectをRootへ渡す形を調べる。概念上は`PendingStartupMutation { request, buffer, prepared_line_operation, continuation }`とする。Coreへfilesystemや待機を入れず、Rootが読込とcodec判定を行う。返ったByteTextへ準備済みの行置換/追加を適用し、buffer/options/metaを関連付けて、同じ設定/normalの続きを再開する。古いrequest、buffer移動、明示editによる取消を識別する。

undoの開始は読込前の空bufferである。読み込んだ本文と最初の変更を一つのundoで戻せることを保持し、既存Bufferを単に置き換えない。Missing argumentでは既存の「設定で作った本文を保持し余分なLoadを外へ出さない」Rootテストを残す。

## 実装前に詰める点

- UNVERIFIED: 既存の`PreparedNativeEdit`/TransactionとNativeの行置換/行追加の対応。byte挿入をLoaded本文へそのまま再生するとZabcになり誤り。
- UNVERIFIED: 初回mutationと入力継続を止める共通境界。`with_context_marks`は同期closureであり、そのまま非同期へ保持できない。各編集後にまとめて合成する代替にはしない。
- UNVERIFIED: 最初のASCII runの100byte境界、Unicode、undo、後続motion、readonly/codec/失敗時の再開。Nativeのバッチ化と読込によるcursor変化を保持する。
- UNVERIFIED: 起動設定中のfile報告/Enter待ち、buffer名の早期参照、設定内read/write/明示editとの所有。保存だけ一致しても完了にしない。

最初の実装可能な単位は、行置換/行追加の準備データと停止/再開のEngineテストを先に作り、RootのLoad応答で既存fileとmissingの二経路を通すことである。次に11条件を通し、同じnormal内の後続motion・入力バッチ・表示を追加する。元のfake missing argument/undo/明示edit優先のassertを変えず、全8gateと既存PTY群を固定した本体で検証する。

反証条件: 設定を一括実行した後の合成で後続コマンドを誤らせる、Nativeの最初の行操作と異なる結果になる、既存のmissing/undo/明示editを壊す、またはCoreへI/Oを持ち込む場合は、この形を実装済みとして扱わない。M4/M5や一般の設定言語拡張は本段階の作業範囲外だが、全goalから除外しない。
