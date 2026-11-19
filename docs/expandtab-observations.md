# expandtabの先行観測

## 状態

M3のbinary関連設定を進めるための調査記録。41722f3を基点とする作業ツリーで通常Tabと繰り返しの実装を開始した。

固定Vim 8.2.3995（SHA d9409827efd0cabea67f21ded8f95a510bdeb00e7096ba646bb5ac99e132d2fe）を通常modeで動かした。ASCII、Unicode/結合文字/既存Tab、空fileの3開始状態について、scope、通常Tab、位置、引用入力、Backspace、binary、global binary、新buffer、all reset、noma、reloadの177状態を採取した。元fileは全てbyte不変。Native/helperの前後hash/mode一致と保存を確認済み。証跡は `/tmp/rust-vim-expandtab-research-f8a8c01-audit/native1-preserved`。

## 実測

- expandtab/etの初期値はfalse。通常のTabを許可すると、挿入位置から次のtabstop境界まで空白を挿入する。初期位置では8空白、そこで`.`を実行した場合は移動後の列から計算するため1空白だった。
- 直前挿入の`.`レジスタは実際の8空白ではなくTab（byte 9）を保持する。後でnoetにして`.`を実行するとTabを挿入する。展開結果の空白をredo入力へ記録してはいけない。
- Ctrl-Vの後のTabはetでもliteral Tabになり、`.`レジスタはbyte 22,9を保持する。通常のKey::Char Tabと、引用入力由来のNative値を区別する必要がある。
- 既定softtabstop=0/smarttab=falseでは、Tabが作った8空白の後のBackspaceは1空白を消し、7空白となる。`.`レジスタは入力の9,8を保持する。
- `set et`の後の`set bin`はlocal/global双方のetをfalseへ戻す。bin中にetを再設定してから同じbinを設定してもfalseに戻り、nobinでは最初の値を復元した。単純なBoolの保存では足りない。
- `setglobal bin`だけはlocal/global etを変更しなかった。そのままenewするとet=true/bin=trueを継承し、そこでsetlocal nobinを行うとlocal et=falseになった。globalだけの設定とBoth/Local、保存値の初期化と新bufferコピーを分けて調べる必要がある。
- noma中のet/bin/nobinの設定も採取した。ff/fencと同じE21検査をetへ一律に追加しない。

## 読み取った実装入口と未検証点

通常Tabは `insert.rs` で本文の仮想列から次の8列境界までの空白を生成する。本文の文字幅計算は既存のmotionと共有し、画面端による折り返し用の補正は入れない。記録するキーはTabのままなので、繰り返し時に設定と列を再評価する。先行比較ではE518とリテラルTabを確認した。実装後の専用2テストが成功し、ASCII・Unicode・空fileのscope、繰り返し、位置、Backspaceの63状態で本文、カーソル、local/global設定、直前挿入レジスタが一致した。証跡は同auditの expandtab-baseline.json、engine-green1.log、expandtab-comparison1.json。

binary連動は `options.rs` の設定入口と `file_io_options.rs::set_buffer_binary` の読込反映を点検する。固定ソースの `option.c::set_options_bin` ではoffからonで値を保存し、onを再指定した場合も値を無効化する。offへ遷移すると保存値を復元する。明示++bin、globalだけの更新、all reset、新bufferの作成は元177観測に含まれる。引用入力、起動継続、実PTY、全workspace検証も残る。textwidth、wrapmargin、modelineの連動は対応項目に残す。


## binaryの退避と復元

固定Vimの補助観測では、setglobal bin/nobinはローカルbinの状態にかかわらずetを直接更新しなかった。set bin/nobinは直前のローカルbinを基準に両スコープの退避・復元を行う。復元後も以前の退避値を保持し、次にローカルだけbinを入れてからBothで解除すると、その退避値をglobalへ再度復元する。新規bufferは明示設定値を継承し、ローカルの退避値は既定falseから始める。通常reloadではetを再抑止せず、明示++binでは既にbinが有効でもetを抑止する。

退避値は既存のオプション保存領域に置き、公開定義と新規bufferの継承対象から外した。binaryの既定値化をexpandtabより先に処理し、all&が最後にetの既定falseを確定する。先行記録はbinary-red1.log、retained-red1.log。177条件の初回比較は174一致、引用Tabの3不一致もexpandtab-comparison2-first.jsonに保持した。

修正後のEngine/Exは全1618テスト成功。元177条件の再比較も174一致、引用Tabの3不一致が残る。追加のbinary設定51状態は全一致し、読込の入力ファイル2本を保存前後で照合した。結果はengine-ex-binary1.log、expandtab-comparison2.json、binary-extra-comparison.json。


## Insertでの引用

Ctrl-V/Ctrl-Qに続く文字と数値には既存の数値解釈を再利用する。通常Tabと区別するため、解釈結果をNativeキーにして引用印と一緒に挿入履歴に記録する。遅延読込を通る場合も同じ記録を継続へ渡す。直前の挿入レジスタでは引用されたASCII数字を3桁の10進数へ戻す。固定Vimとの元177条件と追加51条件は全一致。通常・引用・繰り返し・binary切替の実PTY5対では保存バイト、終了コード、端末復元、入力ファイルの不変性が一致した。専用8テストと起動遅延読込19テストが通過した。特殊キー名の引用表示は対応・検証の対象に残す。統合後の検証はgates1-status.jsonへ記録する。
