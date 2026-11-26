#!/usr/bin/env python3
"""input termcode現在値補完をBig Vim 8.2の実端末画面と比較する。"""
from pathlib import Path
import hashlib
import importlib.util
import json
import os
import shutil
import subprocess

reference = Path(os.environ.get('RV_COMPLETION_VIM') or shutil.which('vim')).resolve()
version = subprocess.check_output([str(reference), '--version'], text=True)
assert version.startswith('VIM - Vi IMproved 8.2 ') and 'Big version without GUI' in version
os.environ['PATH'] = str(reference.parent) + os.pathsep + os.environ['PATH']
spec = importlib.util.spec_from_file_location('report', Path(__file__).with_name('pty-global-read-report.py'))
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.OTHER = b'unused\n'
output = Path(os.environ.get('RV_TERMINAL_COMPLETION_PTY_OBSERVATIONS', 'target/terminal-completion-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)
output.with_suffix('.reference.json').write_text(json.dumps({
    'path': str(reference), 'sha': hashlib.sha256(reference.read_bytes()).hexdigest(), 'version': version,
}))
cases = [('operator-' + str(i), b':set t_xy=ABC\r', b':set t_xy' + op)
         for i, op in enumerate([b'=', b':', b'+=', b'^=', b'-='])]
cases += [('scope-' + str(i), b':set t_xy=ABC\r', b':' + command + b' t_xy=')
          for i, command in enumerate([b'setlocal', b'setglobal'])]
cases += [
    ('bracket', b':set t_xy=ABC\r', b':set <t_xy>='),
    ('up', b':set <Up>=ABC\r', b':set <Up>='),
    ('empty', b':set t_xy=\r', b':set t_xy='),
    ('missing', b'', b':set t_xy='),
    ('nonempty', b':set t_xy=ABC\r', b':set t_xy=X'),
    ('backslash', b':set t_xy=A\\B\r', b':set t_xy='),
    ('space', b':set t_xy=A\\ B\r', b':set t_xy='),
    ('bar', b':set t_xy=A\\|B\r', b':set t_xy='),
    ('quote', b':set t_xy=A\\"B\r', b':set t_xy='),
    ('boolean-prefix', b':set t_xy=ABC\r', b':set not_xy='),
    ('middle', b':set t_xy=ABC\r', b':set t_xy=tail\x1b[D\x1b[D\x1b[D\x1b[D'),
]

cases += [('terminal-escape-' + str(count) + '-' + str(delimiter[0]),
           b':set t_xy=A' + b'\\' * count + delimiter + b'B\r', b':set t_xy=')
          for count in range(2, 6) for delimiter in [b'|', b'"']]
cases += [('ordinary-escape-' + str(count) + '-' + str(delimiter[0]),
           b':set srr=A' + b'\\' * count + delimiter + b'B\r', b':set srr=')
          for count in range(1, 6) for delimiter in [b'|', b'"']]

for key in (b'ku', b'k1', b'F1', b'K1'):
    terminal_option = b't_' + key
    for option in (terminal_option, b'<' + terminal_option + b'>'):
        cases.append((
            'cleared-' + option.decode(), b':set ' + terminal_option + b'=\r',
            b':set ' + option + b'=',
            [b'\t', b'\x1b', b':set ' + terminal_option + b'?\r', b'\r', b'\x1b\x0c'],
        ))
cases += [
    ('cleared-named-up', b':set t_ku=\r', b':set <Up>=',
     [b'\t', b'\x1b', b':set t_ku?\r', b'\r', b'\x1b\x0c']),
    ('cleared-list-up', b':set t_ku=\r', b':setlocal <t_ku>=',
     [b'\x04', b'\x1b', b':set t_ku?\r', b'\r', b'\x1b\x0c']),
    ('cleared-nonempty-up', b':set t_ku=\r', b':setglobal <t_ku>=X',
     [b'\t', b'\x1b', b':set t_ku?\r', b'\r', b'\x1b\x0c']),
]
cases += [
    ('named-punctuation', b':set t_ku=INPUT\r', b':set <Up-extra>='),
    ('named-case-and-punctuation', b':set t_ku=INPUT\r', b':setlocal <uP?extra>:'),
    ('named-utf8-terminator', b':set t_k1=INPUT\r', ':setglobal <F1é>+='.encode()),
    ('named-identifier-suffix', b':set t_ku=INPUT\r', b':set <Up_extra>='),
    ('named-unknown-prefix', b':set t_ku=INPUT\r', b':set <foo-Up>='),
    ('bare-input-before-output', b':set <*t_ce>=INPUT\r', b':set t_ce='),
    ('bare-input-before-output-scope', b':set <*t_ce>=INPUT\r', b':setglobal t_ce^='),
    ('bracket-input-before-output', b':set <*t_ce>=INPUT\r', b':set <t_ce>='),
    ('cleared-input-output-fallback', b':set <*t_ce>=INPUT\r:set <*t_ce>=\r', b':set t_ce='),
    ('bare-output-fallback', b'', b':set t_ce='),
]

# Recorded with the fixed Vim 8.2.3995.
fixed = json.loads(Path(__file__).with_name('terminal-value-completion-native.json').read_text(encoding='utf-8'))
rows = []
for name, prelude, command, *steps in cases:
    row = {'name': name, 'prelude': list(prelude), 'command': list(command)}
    for side, native in [('native', True), ('rust', False)]:
        row[side] = report.observe((name, b'alpha\nnext\nlast\n', prelude, command, False), b'', native,
                                  following=steps[0] if steps else [b'\t', b'\t', b'\x1b\x0c'],
                                  settle_command_escape=False)
        output.write_text(json.dumps(rows + [row]))
    row['differences'] = [key for key in ['post', 'acknowledged', 'following', 'source', 'saved', 'exit', 'restored']
                          if row['native'][key] != row['rust'][key]]
    rows.append(row)
    output.write_text(json.dumps(rows))
    print(name, row['differences'], flush=True)
    fields = ('post', 'acknowledged', 'following', 'saved', 'source', 'exit', 'restored')
    expected_state = fixed.pop(name)
    for editor in ('native', 'rust'):
        snapshot = {field: row[editor][field] for field in fields}
        assert snapshot == expected_state, ('fixed terminal-value-completion', name, editor, expected_state, snapshot)
    for side in ['native', 'rust']:
        assert row[side]['source'] == row[side]['saved'] == list(b'alpha\nnext\nlast\n')
        assert row[side]['exit'] == 0 and row[side]['restored']
assert len(rows) == 57 and not any(row['differences'] for row in rows)
assert not fixed, ('unused fixed terminal observations', list(fixed))
