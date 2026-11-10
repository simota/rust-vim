#!/usr/bin/env python3
"""名前を省略したEx範囲の行移動・bar時のprintを全画面で比較する。"""
from pathlib import Path
import importlib.util
import json

path = Path(__file__).with_name('pty-global-read-report.py')
spec = importlib.util.spec_from_file_location('report_observer', path)
r = importlib.util.module_from_spec(spec)
spec.loader.exec_module(r)
ROOT = r.ROOT
r.ROOT = ROOT / 'target/address-only-observer'
(r.ROOT / 'target').mkdir(parents=True, exist_ok=True)
r.OTHER = b'unused\n'
TEXT = b'abcdef\n \tsecond\nthird\nfourth\nlast\n'

def settle(screen):
    return b'q' if '-- More --' in screen['rows'][-1] else b'\r' if 'Press ENTER' in screen['rows'][-1] else b''

fixtures = [
    ('single', TEXT, b':2\r', []), ('range', TEXT, b':1,3\r', []),
    ('whole', TEXT, b':%\r', []), ('zero', TEXT, b':0\r', []),
    ('past-end', TEXT, b':999\r', []), ('reverse', TEXT, b':4,2\r', []),
    ('relative', TEXT, b'j:+2\r', []), ('comment', TEXT, b':2 " comment\r', []),
    ('single-bar', TEXT, b':2|\r', []), ('range-bar', TEXT, b':1,3|\r', []),
    ('default-bar', TEXT, b':|\r', []),
    ('previous-context', TEXT, b'j2l:4\r', [b"''", settle]),
    ('long', b'abcdef\n' + b'x' * 4000 + b'\n', b':2\r', []),
    ('semicolon', TEXT, b':2;+1\r', []), ('empty', b'', b':0\r', []),
    ('past-first', TEXT, b':999,2\r', []),
]
# 遠方gotoのfooterも含め、表示修正側の初回8条件との和集合を保つ。
fixtures.append(('far-goto', b''.join(f'line{i:02}\n'.encode() for i in range(1, 61)), b':50\r', []))
boundaries = [
    ('negative', TEXT, b':-3\r', []), ('negative-first', TEXT, b':-3,2\r', []),
    ('negative-semicolon', TEXT, b':-3;.+5\r', []),
    ('past-semicolon', TEXT, b':999;.-3\r', []), ('zero-search', TEXT, b':0;/abcdef/\r', []),
    ('search', TEXT, b':/third/\r', []), ('search-offset', TEXT, b':/third/+999\r', []),
    ('mark', TEXT, b"jma:'a\r", []), ('u64-max', TEXT, b':18446744073709551615\r', []),
    ('i64-max', TEXT, b':9223372036854775807\r', []),
    ('extra-large', TEXT, b':18446744073709551616\r', []),
    ('missing-search', TEXT, b':/missing/\r', []),
]
results = []
for group, cases in [('ordinary', fixtures), ('boundaries', boundaries)]:
    for label, original, command, steps in cases:
        row = {'label': label, 'group': group}
        for key, native in [('native', True), ('rust', False)]:
            ready = (lambda sc: sc['rows'][0] == '' and sc['rows'][1] == '~') if not original else None
            # Nativeの負semicolonエラー後も、全画面を採取してから保存可能な行へ戻す。
            following = [settle] + steps + [b'\x0c'] + ([b':1\r'] if group == 'boundaries' else [])
            row[key] = r.observe((label, original, b':set noro\r', command, False), b'', native,
                                 following=following, startup_ready=ready)
            assert bytes(row[key]['saved']) == original and bytes(row[key]['source']) == original
        row['differences'] = [k for k in ['post', 'acknowledged', 'following', 'saved', 'source', 'exit', 'restored']
                              if row['native'][k] != row['rust'][k]]
        results.append(row)
        (ROOT / 'target/address-only-pty.json').write_text(json.dumps(results))
        print(label, row['differences'], flush=True)
assert len(fixtures) == 17 and len(boundaries) == 12 and len(results) == 29
assert not any(row['differences'] for row in results)
print('Address-only Ex: 29 Main/Native full-screen and independent saved-byte pairs matched', flush=True)
