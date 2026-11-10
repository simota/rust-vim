#!/usr/bin/env python3
"""Insert単独ESCの仮表示と遅着端末コードの復帰を固定Nativeへ比較する。"""
import importlib.util
import json
from pathlib import Path

SPEC = importlib.util.spec_from_file_location(
    'read_report', Path(__file__).with_name('pty-global-read-report.py'))
REPORT = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(REPORT)
REPORT.OTHER = b'unused\n'
observations = []
fixtures = [
    ('zero', b'abc\n', b'i', b'ZZabc\n', (0, 0)),
    ('ascii', b'abc\n', b'A', b'abcZZ\n', (2, 0)),
    ('tab', b'\tX\n', b'li', b'\tZZX\n', (7, 0)),
    ('wide', '界X\n'.encode(), b'li', '界ZZX\n'.encode(), (0, 0)),
    ('wrap', b'a' * 80 + b'X\n', b'$i', b'a' * 80 + b'ZZX\n', (79, 0)),
    ('recording', b'abc\n', b'qaA', b'abcZZ\n', (2, 0)),
]
for label, original, enter, expected, cursor in fixtures:
    for recovery in [True, False]:
        case = (f'{label}-{recovery}', original, b':set noro\r:imap <M-x> Z\r', enter, False)
        following = ([b'\x1b', b'x', b'Z', b'\x1b', b'\x0c'] if recovery else
                     [b'\x1b', b'', b'', b'', b'', b'', b'\x0c'])
        results = []
        for native in [True, False]:
            result = REPORT.observe(case, b'', native, following=following,
                                    startup_ready=lambda screen: screen['rows'][0] != '',
                                    terminal_codes=[([242, 248], [27, 120])])
            assert bytes(result['saved']) == (expected if recovery else original), (case[0], native, result['saved'])
            assert bytes(result['source']) == original
            first = result['following'][0]['screen']
            assert first['cursor'] == list(cursor), (case[0], native, first)
            assert first['rows'][-1] == ('recording @a' if label == 'recording' else '')
            if recovery:
                assert result['following'][1]['screen']['rows'][-1].startswith('-- INSERT --')
            results.append(result)
        native, actual = results
        differences = [key for key in ['saved', 'source', 'exit', 'restored'] if native[key] != actual[key]]
        for phase in ['post', 'acknowledged']:
            if native[phase] != actual[phase]:
                differences.append(phase)
        for index, (n, a) in enumerate(zip(native['following'], actual['following'])):
            if n['screen'] != a['screen']:
                differences.append(f'following.{index}')
        observations.append({'label': case[0], 'native': native, 'rust': actual, 'differences': differences})
        (REPORT.ROOT / 'target/insert-escape-preview-pty.json').write_text(json.dumps({
            'vim_version': REPORT.VERSION, 'observations': observations}))
        print(case[0], differences, flush=True)
assert len(observations) == 12
assert not any(row['differences'] for row in observations), [
    (row['label'], row['differences']) for row in observations if row['differences']]
print('Insert Escape preview: 12 Main/Native PTY pairs matched', flush=True)
