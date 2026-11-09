#!/usr/bin/env python3
"""時刻採取を有効にしてもNativeの編集状態/colonを変えないことを対比較する。"""
import json
import tempfile
from pathlib import Path
from readonly_reference import ROOT, VERSION, native

CASES = [
    ('', 'earlier 1f', True),
    (':set noro\rxxx:w\r:set ro\r', 'earlier 0f', True),
    (':set noro\rxxx:w\r:edit {other}\r:edit {source}\r:set ro\r', 'later 1f', False),
    ('', 'earlier 9', True),
    (':set noro\rx:w\r:set ro\r', 'earlier 9', True),
    (':set noro\rxxx:w\r:set ro\r', 'earlier 9', True),
    (':set noro\rxxx3u:set ro\r', 'earlier 9', True),
    (':set noro\rxxx:w\ru:w\r:set ro\r', 'earlier 9', True),
    (':set noro\rxxxuux:w\r:set ro\r', 'earlier 9', True),
    (':set noro\rxxxuux:w\r2g-:w\r:set ro\r', 'earlier 9', True),
    (':set noro\rxxx:w\r:edit {other}\r:edit {source}\r:set ro\r', 'earlier 9', True),
    (':set noro\rxxx:w\r:edit {other}\r:edit {source}\rx:w\r:set ro\r', 'earlier 9', True),
    (':set noro\rxxx:w\r:edit {other}\r:edit {source}\rxux:w\r:set ro\r', 'earlier 9', True),
    (':set noro\rxxx:w\r:edit {other}\r:edit {source}\rxux:w\r2g-:w\r:set ro\r', 'earlier 9', True),
]
assert len(CASES) == 14
rows = []
for prelude, command, warning in CASES:
    pair = []
    for capture in [False, True]:
        with tempfile.TemporaryDirectory(prefix='rv-clock-observer-') as directory:
            root = Path(directory)
            state, error, screen, raw = native(
                'abcdef\nnext', prelude.format(source=root / 'source', other=root / 'other'),
                command, '', '', False, root, warning_expected=warning, capture_setup=capture)
            setup = state.pop('setup', None)
            assert (setup is not None) == capture
            if setup is not None:
                assert setup['colon'] == 'set ro'
            for register in ['%', '#']:
                state['registers'][register][0] = state['registers'][register][0].replace(str(root), 'TEMP')
            state['history'] = {key: state['history'][key] for key in ['seq_cur', 'seq_last', 'save_cur', 'save_last']}
            pair.append({'state': state, 'error': error, 'setup': setup, 'screen': screen, 'raw': raw})
    assert pair[0]['state'] == pair[1]['state'] and pair[0]['error'] == pair[1]['error'], pair
    rows.append({'prelude': prelude, 'command': command, 'pair': pair})
    (ROOT / 'target/readonly-clock-observer.json').write_text(json.dumps({'vim_version': VERSION, 'observations': rows}))
    print('readonly clock observer', len(rows), '/ 14 matched', flush=True)
assert len(rows) == 14
print('Readonly clock observer: 14 Native pairs preserve full state/4 counters/colon', flush=True)
