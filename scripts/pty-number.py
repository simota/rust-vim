#!/usr/bin/env python3
"""曖昧幅を設定した実端末のUnicode入力・上下移動・保存を比較する。"""
import importlib.util,json,os
from pathlib import Path
spec=importlib.util.spec_from_file_location('mapping_pty',Path(__file__).with_name('pty-mapping.py'));helper=importlib.util.module_from_spec(spec);spec.loader.exec_module(helper)
observations=[];output=Path(os.environ.get('RV_NUMBER_PTY_OBSERVATIONS','/tmp/rust-vim-number-pty.json'))
for index,(width,expected) in enumerate([('single','·Ωαabcdef\n023456789\n'),('double','·Ωαabcdef\n013456789\n')]):
 setup='set nu sw=4 ambw='+width;steps=[('i·Ωα'.encode(),0),(b'\x1b',.16),(b'o0123456789',0),(b'\x1b',.16),(b'k0ljx',0)]
 native=helper.run(index,setup,steps,True);actual=helper.run(index,setup,steps,False)
 item={'width':width,'setup':setup,'steps':[(list(keys),delay) for keys,delay in steps],'expected':list(expected.encode()),'native':native,'rust':actual};observations.append(item);output.write_text(json.dumps(observations,ensure_ascii=False));assert native==actual==item['expected'],item
 print('number actual pty',width,'saved bytes/terminal restoration matched',flush=True)

for index,width in enumerate(['single','double'],start=2):
    prefix='a'*75+'·Z';line='0123456789'*9;at=75 if width=='single' else 76
    expected=(prefix+'abcdef\n'+line[:at]+line[at+1:]+'\n').encode()
    setup='set nu sw=4 ambw='+width
    steps=[(('i'+prefix).encode(),0),(b'\x1b',.16),(('o'+line).encode(),0),(b'\x1b',.16),(b'k075ljx',0)]
    native=helper.run(index,setup,steps,True);actual=helper.run(index,setup,steps,False)
    item={'width':width,'setup':setup,'steps':[(list(keys),delay) for keys,delay in steps],'expected':list(expected),'native':native,'rust':actual};observations.append(item);output.write_text(json.dumps(observations,ensure_ascii=False));assert native==actual==item['expected'],item
    print('number actual pty boundary',width,'saved bytes/terminal restoration matched',flush=True)
