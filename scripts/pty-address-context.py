#!/usr/bin/env python3
"""負semicolonエラー後の現在行継承と、明示移動/履歴/検索による復帰を比較する。"""
from pathlib import Path
import importlib.util
import json
import re

path = Path(__file__).with_name('pty-global-read-report.py')
spec = importlib.util.spec_from_file_location('report_observer', path)
r = importlib.util.module_from_spec(spec)
spec.loader.exec_module(r)
ROOT = r.ROOT
r.ROOT = ROOT / 'target/address-context-observer'
(r.ROOT / 'target').mkdir(parents=True, exist_ok=True)
r.OTHER = b'unused\n'
TEXT = b'abcdef\n \tsecond\nthird\nfourth\nlast\n'

def settle(screen):
    return b'q' if '-- More --' in screen['rows'][-1] else b'\r' if 'Press ENTER' in screen['rows'][-1] else b''

fixtures = [('direct-print', TEXT, b':-3;.+5\r', [b':print\r', settle])]
fixtures += [(label, TEXT, b':-3;.+5\r', [keys, b':print\r', settle])
             for label, keys in [('j', b'j'), ('k', b'k'), ('h', b'h'), ('l', b'l'),
                                 ('esc', b'\x1b'), ('redraw', b'\x0c'), ('goto', b'1G'), ('insert', b'i\x1b')]]
assert len(fixtures) == 9
fixtures += [(label, TEXT, b':-3;.+5\r', steps) for label, steps in [
    ('down2', [b'2j', b':print\r', settle]), ('down3', [b'3j', b':print\r', settle]),
    ('down4', [b'4j', b':print\r', settle]), ('down999', [b'999j', b':print\r', settle]),
    ('repeat', [b'j', b'j', b'j', b':print\r', settle]),
    ('relative', [b':.+3\r', settle]), ('current', [b':.\r', settle]),
    ('print-first', [b':1print\r', settle]), ('print-whole', [b':%print\r', settle]),
    ('goto-comment', [b':2 "x\r', settle]), ('goto-semi', [b':2;.+1\r', settle]),
    ('option-keeps-context', [b':set noro\r', b':print\r', settle]),
    ('enew', [b':enew!\r', b':print\r', settle]),
    ('search-cancel', [b'/third\x1b', b':print\r', settle]),
    ('search-success', [b'/third\r', b':print\r', settle]),
]]
fixtures += [(label, TEXT, b'x:-3;.+5\r', [command, b':print\r', settle])
             for label, command in [('normal-undo', b'u'), ('ex-undo', b':undo\r')]]

fixtures += [(label, TEXT, b':-3;.+5\r', [command, settle, b':print\r', settle])
             for label, command in [('ex-forward', b':/third/\r'), ('ex-backward', b':?third?\r')]]
fixtures += [('positive-forward', TEXT, b'4j:/third/\r', [settle, b':print\r', settle]),
             ('positive-backward', TEXT, b':?third?\r', [settle, b':print\r', settle])]

# undoの相対時刻だけを同じplaceholderにする。全行/cursor/件数/キーを保持する。
def stable_clock(value):
    if isinstance(value, str):
        return re.sub(r'-?\d+ seconds? ago', '<age> ago', value)
    if isinstance(value, list):
        return [stable_clock(v) for v in value]
    if isinstance(value, dict):
        return {k: stable_clock(v) for k, v in value.items()}
    return value

results = []
for index, (label, original, command, steps) in enumerate(fixtures):
    row = {'label': label}
    expected = b'' if label == 'enew' else original[1:] if label == 'ex-undo' else original
    for key, native in [('native', True), ('rust', False)]:
        row[key] = r.observe((label, original, b':set noro\r', command, False), b'', native,
                             following=[settle] + steps + [b'\x0c', b':1\r'])
        assert bytes(row[key]['saved']) == expected and bytes(row[key]['source']) == original
    def compare(value):
        return stable_clock(value) if label == 'normal-undo' else value
    row['differences'] = [k for k in ['post', 'acknowledged', 'following', 'saved', 'source', 'exit', 'restored']
                          if compare(row['native'][k]) != compare(row['rust'][k])]
    results.append(row)
    (ROOT / 'target/address-context-pty.json').write_text(json.dumps(results))
    print(label, row['differences'], flush=True)
    if index == 8:
        assert len(results) == 9
        assert not any(row['differences'] for row in results)
    if index == 25:
        assert len(results) == 26
        assert not any(row['differences'] for row in results)
assert len(results) == 30
assert not any(row['differences'] for row in results)
print('Address context: original9 and additional21 Main/Native full-screen and independent saved-byte pairs matched', flush=True)
