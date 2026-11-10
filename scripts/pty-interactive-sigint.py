#!/usr/bin/env python3
"""通常対話のOS SIGINTを、待機画面・次packet・保存・端末復元までNativeと比較する。"""
import importlib.util
import json
import signal
from pathlib import Path

SPEC = importlib.util.spec_from_file_location('read_report',Path(__file__).with_name('pty-global-read-report.py'))
REPORT = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(REPORT)
ROOT = REPORT.ROOT
REPORT.ROOT = ROOT/'target/interactive-sigint-observer'
(REPORT.ROOT/'target').mkdir(parents=True,exist_ok=True)
REPORT.OTHER = b'unused\n'
TEXT = REPORT.TEXT
cases = [
    ('normal',b'',b'l',b'j',TEXT,1,[]),
    ('packet',b'',b'l',b'jx',TEXT,1,[]),
    ('duplicate',b'',b'l',b'j',TEXT,2,[]),
    ('normal-mapped',b':nmap <C-C> x\r',b'l',b'j',TEXT,1,[]),
    ('insert',b'',b'A',b'Q',TEXT,1,[]),
    ('insert-modified',b'',b'iZ',b'Q',b'Z'+TEXT,1,[]),
    ('insert-mapped',b':imap <C-C> Q\r',b'A',b'Z',TEXT,1,[]),
    ('command',b'',b':set report=9',b'Q',TEXT,1,[]),
    ('command-mapped',b':cmap <C-C> Q\r',b':set report=9',b'Z',TEXT,1,[]),
    ('visual',b'',b'lv',b'x',TEXT,1,[]),
    ('operator',b'',b'd',b'j',TEXT,1,[]),
    ('recording',b'',b'qaiZ',b'Q',b'Z'+TEXT,1,[b'q']),
    *[(f'packet-{size}',b'',b'l',b'x'*size,TEXT,1,[]) for size in [4095,4096,4097,8192]],
    ('readonly-restored',b':set ro\r',b'x',b'j',TEXT[1:],1,[],True),
    ('pipe-restored',b'',b':read !true\r',b'j',TEXT,1,[]),
    ('shell-restored',b'',b':!true\r',b'j',TEXT,1,[],False,b'\r'),
    ('normal-macro',b'qalq0',b'2147483647@a',b'j',TEXT,1,[]),
]
def observe(fixture,native):
    label,prelude,command,packet,expected,count,tail=fixture[:7]
    return REPORT.observe((label,TEXT,b':set noro\r'+prelude,command,fixture[7] if len(fixture)>7 else False,fixture[8] if len(fixture)>8 else b''),b'',native,
        following=[int(signal.SIGINT)]*count+[packet,b'\x0c']+tail)
native_rows=[]
for fixture in cases:
    row=observe(fixture,True);native_rows.append(row)
    (ROOT/'target/interactive-sigint-native.json').write_text(json.dumps(native_rows))
    assert bytes(row['saved']) == fixture[4]
    print('Native',fixture[0],[(x['screen']['cursor'],x['screen']['rows'][-1]) for x in row['following']],flush=True)
observations=[]
for fixture,native in zip(cases,native_rows):
    actual=observe(fixture,False)
    assert len(native['following']) == len(actual['following']) == fixture[5]+2+len(fixture[6])
    if fixture[0] != 'normal-macro':
        for row in [native,actual]:
            assert all(phase['screen']==row['acknowledged'] for phase in row['following'][:fixture[5]])
    differences=[key for key in ['saved','source','exit','restored','during','post','acknowledged'] if native[key]!=actual[key]]
    for index,(n,a) in enumerate(zip(native['following'],actual['following'])):
        if n['screen']!=a['screen']:differences.append(f'following.{index}')
    observations.append({'label':fixture[0],'native':native,'rust':actual,'differences':differences})
    (ROOT/'target/interactive-sigint-pty.json').write_text(json.dumps({'vim_version':REPORT.VERSION,'observations':observations}))
    assert bytes(actual['saved'])==fixture[4]
    assert bytes(actual['source'])==TEXT
    print(fixture[0],differences,flush=True)
assert len(observations)==20
assert not any(row['differences'] for row in observations)
print('Interactive SIGINT: 20 Main/Native PTY pairs matched',flush=True)
