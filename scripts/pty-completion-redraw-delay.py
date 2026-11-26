#!/usr/bin/env python3
"""E436後の再描画待ち、端末モード、保留入力を固定Vimと比較する。"""
import importlib.util
import json
import os
from pathlib import Path
import time

spec = importlib.util.spec_from_file_location('report', Path(__file__).with_name('pty-global-read-report.py'))
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.OTHER = b'unused\n'
assert 'Big version without GUI' in report.VERSION

output = Path(os.environ.get('RV_COMPLETION_REDRAW_PTY', 'target/completion-redraw-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)

def after_delay(_screen):
    time.sleep(1.15)
    return b''

def shell_chain(command):
    return b'\x15set <t_zz>=Z|' + command + b'\r'

original = b'alpha\nnext\nlast\n'
# Recorded with the fixed Vim 8.2.3995.
fixed = json.loads(Path(__file__).with_name('completion-redraw-delay-native.json').read_text(encoding='utf-8'))
rows = []
for name, following, expected_isig, *geometry in [
    ('assignment', [b'\t', b'\r', after_delay], [False, True, False]),
    ('movement', [b'\t', b'\r', b'j', after_delay], [False, True, True, False]),
    ('interrupt', [b'\t', b'\r', b'\x03', after_delay], [False, True, False, False]),
    ('error-ack', [b'\t', b'Z|set report?\r', after_delay, b'\r'], [False] * 4),
    ('ordinary-redraw', [b'\r', b'j'], [False, False]),
    ('ctrl-d', [b'\x04', b'\r', after_delay], [False, True, False]),
    ('repeated', [b'\t', b'\t', b'\r', after_delay], [False, False, True, False]),
    ('coalesced', [b'\t\r', after_delay], [True, False]),
    ('coalesced-movement', [b'\t\rj', after_delay], [True, False]),
    ('later-option-error', [b'\t', b'Z report?\r', after_delay, b'\r'], [False] * 4),
    ('edited-assignment', [b'\t', b'\x15silent set <t_zz>=Z\r', after_delay], [False, True, False]),
    ('edited-normal', [b'\t', b'\x15set <t_zz>=Z|normal! j\r', after_delay], [False, True, False]),
    ('edited-query', [b'\t', b'\x15set <t_zz>=Z|set report?\r', b'\r'], [False] * 3),
    ('edited-two-queries', [b'\t', b'\x15set <t_zz>=Z|set report? sw?\r', b'\r'], [False] * 3),
    ('silent-shell', [b'\t', shell_chain(b'silent !true'), after_delay], [False, True, False]),
    ('silent-bang-shell', [b'\t', shell_chain(b'silent! !false'), after_delay], [False, True, False]),
    ('silent-shell-movement', [b'\t', shell_chain(b'silent !true'), b'j', after_delay], [False, True, True, False]),
    ('silent-shell-interrupt', [b'\t', shell_chain(b'silent !true'), b'\x03', after_delay], [False, True, False, False]),
    ('silent-shell-output', [b'\t', shell_chain(b'silent !printf child-output'), after_delay], [False, True, False]),
    ('silent-shell-next-command', [b'\t', shell_chain(b'silent !true'), b':set report?\r', after_delay], [False, True, True, False]),
    ('ordinary-shell-ack', [b'\t', shell_chain(b'!true'), b'\r', after_delay], [False] * 4),
    ('silent-shell-without-diagnostic', [shell_chain(b'silent !true'), b'j'], [False, False]),
    ('silent-shell-after-erasing-assignment', [b'\t', b'\x15silent !true\r', after_delay, b'\x0c'], [False, True, False, False]),
    ('silent-shell-edited-movement', [b'\t', b'\x15silent !true\r', b'j', after_delay], [False, True, True, False]),
    ('silent-shell-coalesced', [b'\t' + shell_chain(b'silent !true') + b'j', after_delay], [True, False]),
    ('ordinary-shell-after-erasing-assignment', [b'\t', b'\x15!true\r', b'\r', after_delay], [False] * 4),
    ('silent-shell-after-two-diagnostics', [b'\t', b'\x04', b'\x15silent !true\r', after_delay, b'\x0c'], [False, False, True, False, False]),
    ('cancel-idle', [b'\t', b'\x1b', after_delay, b':set sw?\r'], [False, True, False, False]),
    ('cancel-query', [b'\t', b'\x1b', b':set sw?\r', after_delay], [False, True, True, False]),
    ('cancel-motion', [b'\t', b'\x1b', b'j', after_delay], [False, True, True, False]),
    ('cancel-interrupted', [b'\t', b'\x1b', b'\x03', b'j'], [False, True, False, False]),
    ('cancel-ctrl-c', [b'\t', b'\x03', after_delay], [False, True, False]),
    ('cancel-after-edit', [b'\t', b'x', b'\x1b', after_delay], [False, False, True, False]),
    ('cancel-repeated', [b'\t', b'\t', b'\x1b', after_delay], [False, False, True, False]),
    ('cancel-list', [b'\x04', b'\x1b', after_delay], [False, True, False]),
    ('cancel-coalesced-motion', [b'\t\x1bj', after_delay], [True, False]),
    ('cancel-coalesced-query', [b'\t\x1b:set sw?\r', after_delay], [True, False]),
    ('cancel-interrupt-buffered-motion', [b'\t\x1bj', b'\x03', after_delay], [True, False, False]),
    ('cancel-narrow', [b'\t', b'\x1b', b'j', after_delay], [False, True, True, False], (24, 12)),
    ('cancel-wrapped-repeat', [b'\t', b'\t', b'\x1b', after_delay], [False, False, True, False], (24, 20)),
]:
    row = {'name': name}
    prelude = b':set ttimeout ttimeoutlen=20\r' if name.startswith('cancel-') else b''
    initial_size = geometry[0] if geometry else (24, 80)
    for side, native in [('native', True), ('rust', False)]:
        result = report.observe((name, original, prelude, b':set <t_zz>=', False), b'', native,
                                following=following, following_local_modes=True,
                                settle_command_escape=False, initial_size=initial_size)
        assert bytes(result['source']) == bytes(result['saved']) == original
        assert result['exit'] == 0 and result['restored']
        row[side] = result
    row['differences'] = [key for key in ('post', 'acknowledged', 'following', 'saved', 'restored')
                          if row['native'][key] != row['rust'][key]]
    modes = [phase['local_modes'] for phase in row['native']['following']]
    assert [flags['ISIG'] for flags in modes] == expected_isig, (name, modes)
    assert all(not flags['ICANON'] and not flags['ECHO'] for flags in modes), (name, modes)
    rows.append(row)
    output.write_text(json.dumps(rows))
    print(name, row['differences'], flush=True)
    fields = ('post', 'acknowledged', 'following', 'saved', 'source', 'exit', 'restored')
    expected_state = fixed.pop(name)
    for editor in ('native', 'rust'):
        snapshot = {field: row[editor][field] for field in fields}
        assert snapshot == expected_state, ('fixed completion-redraw-delay', name, editor, expected_state, snapshot)

assert len(rows) == 40 and not any(row['differences'] for row in rows)
assert not fixed, ('unused fixed terminal observations', list(fixed))
