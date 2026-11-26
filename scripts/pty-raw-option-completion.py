#!/usr/bin/env python3
"""raw option現在値補完をBig Vim 8.2の実端末画面と比較する。"""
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
output = Path(os.environ.get('RV_RAW_COMPLETION_PTY_OBSERVATIONS', 'target/raw-completion-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)
output.with_suffix('.reference.json').write_text(json.dumps({
    'path': str(reference), 'sha': hashlib.sha256(reference.read_bytes()).hexdigest(), 'version': version,
}))
payloads = [b'\xff', b'\x80', b'\xc3\xbf', b'\xff\xc3\xbf', b'x\xfe\xffY', b'\xc0\xaf', b'\xff\xcc\x81', b'A\tB', b'\xff\xcc\x81Y', b'\xff\xcc\x81\xcc\x82Y', b'\xc3\xbf\xcc\x81Y', b'\xc0\xaf\xcc\x81Y', b'\x80\xcc\x81Y', b'\xff\xcc\x81YZ', b'\xff\xcc\x81Y\xffQ', b'\xff\xcc\x81\xe6\xbc\xa2Z', b'\xff\xcc\x81\xff\xcc\x81Z']
cases = [(str(index),payload,b':set sh=',[b'\t',b'\t',b'\x1b\x0c']) for index,payload in enumerate(payloads)]
cases += [('fe', b'\xfe', b':set sh=', [b'\t', b'\t', b'\x1b\x0c']), ('overlong-A', b'\xc1\x81', b':set sh=', [b'\t', b'\t', b'\x1b\x0c']), ('overlong-space', b'\xc0\xa0', b':set sh=', [b'\t', b'\t', b'\x1b\x0c']), ('overlong-zero', b'\xc0\x80', b':set sh=', [b'\t', b'\t', b'\x1b\x0c']), ('surrogate', b'\xed\xa0\x80', b':set sh=', [b'\t', b'\t', b'\x1b\x0c']), ('above-unicode', b'\xf4\x90\x80\x80', b':set sh=', [b'\t', b'\t', b'\x1b\x0c']), ('five-byte', b'\xf8\x88\x80\x80\x80', b':set sh=', [b'\t', b'\t', b'\x1b\x0c']), ('six-byte', b'\xfd\xbf\xbf\xbf\xbf\xbf', b':set sh=', [b'\t', b'\t', b'\x1b\x0c']), ('escaped', b'\xff \t\\"|Y', b':set sh=', [b'\t', b'\t', b'\x1b\x0c']), ('newline', b'\xff\nY', b':set sh=', [b'\t', b'\t', b'\x1b\x0c']), ('truncated', b'\xe2\x82', b':set sh=', [b'\t', b'\t', b'\x1b\x0c']), ('edit-ff', b'\xffY', b':set sh=', [b'\t', b'\x1b[D', b'X', b'\x7f', b'\x1b\x0c']), ('execute-ff', b'\xffY', b':set sh=', [b'\t', b'\r', b':set sh?\r', b'\x1b\x0c']), ('history-ff', b'\xffY', b':set sh=', [b'\t', b'\x1b\x0c', b':', b'\x1b[A', b'\r', b'\x1b\x0c']), ('edit-alias', b'\xc0\xafY', b':set sh=', [b'\t', b'\x1b[D', b'X', b'\x7f', b'\x1b\x0c']), ('execute-alias', b'\xc0\xafY', b':set sh=', [b'\t', b'\r', b':set sh?\r', b'\x1b\x0c']), ('history-alias', b'\xc0\xafY', b':set sh=', [b'\t', b'\x1b\x0c', b':', b'\x1b[A', b'\r', b'\x1b\x0c']), ('edit-composing', b'\xff\xcc\x81Y', b':set sh=', [b'\t', b'\x1b[D', b'X', b'\x7f', b'\x1b\x0c']), ('execute-composing', b'\xff\xcc\x81Y', b':set sh=', [b'\t', b'\r', b':set sh?\r', b'\x1b\x0c']), ('history-composing', b'\xff\xcc\x81Y', b':set sh=', [b'\t', b'\x1b\x0c', b':', b'\x1b[A', b'\r', b'\x1b\x0c']), ('edit-unicode', b'\xc3\xbf\xcc\x81Y', b':set sh=', [b'\t', b'\x1b[D', b'X', b'\x7f', b'\x1b\x0c']), ('execute-unicode', b'\xc3\xbf\xcc\x81Y', b':set sh=', [b'\t', b'\r', b':set sh?\r', b'\x1b\x0c']), ('history-unicode', b'\xc3\xbf\xcc\x81Y', b':set sh=', [b'\t', b'\x1b\x0c', b':', b'\x1b[A', b'\r', b'\x1b\x0c']), ('resize-ff', b'\xff', b':set sh=', [b'\t', (24, 40), (24, 80), b'\x1b\x0c']), ('resize-composing', b'\xff\xcc\x81Y', b':set sh=', [b'\t', (24, 40), (24, 80), b'\x1b\x0c'])]
assert len(cases) == 42
cases = [(*case, b'/tmp/rv-raw-shell/') for case in cases]
cases += [('transport-five', b'\xf8\x88\x80\x80\x80', b':set sh=', [b'\t', b'\t', b'\x1b\x0c'], b'/tmp/rv-raw-shell/'), ('transport-suffix', b'\xf8\x88\x80\x80\x80Y', b':set sh=', [b'\t', b'\t', b'\x1b\x0c'], b'/tmp/rv-raw-shell/'), ('transport-pair', b'\xf8\x88\x80\x80\x80\xf8\x88\x80\x80\x80', b':set sh=', [b'\t', b'\t', b'\x1b\x0c'], b'/tmp/rv-raw-shell/'), ('transport-invalid', b'\xf8\x88\x80\x80\x80\xffY', b':set sh=', [b'\t', b'\t', b'\x1b\x0c'], b'/tmp/rv-raw-shell/'), ('transport-composing-prefix', b'\xff\xcc\x81\xf8\x88\x80\x80\x80', b':set sh=', [b'\t', b'\t', b'\x1b\x0c'], b'/tmp/rv-raw-shell/'), ('transport-composing-suffix', b'\xf8\x88\x80\x80\x80\xff\xcc\x81Y', b':set sh=', [b'\t', b'\t', b'\x1b\x0c'], b'/tmp/rv-raw-shell/'), ('transport-ambiguous', b'\xf8\x88\x80\x80\x80\xc3\xa9Y', b':set sh=', [b'\t', b'\t', b'\x1b\x0c'], b'/tmp/rv-raw-shell/'), ('transport-wide', b'\xf8\x88\x80\x80\x80\xe6\xbc\xa2Y', b':set sh=', [b'\t', b'\t', b'\x1b\x0c'], b'/tmp/rv-raw-shell/'), ('transport-pair-suffix', b'\xf8\x88\x80\x80\x80\xf8\x88\x80\x80\x80Y', b':set sh=', [b'\t', b'\t', b'\x1b\x0c'], b'/tmp/rv-raw-shell/'), ('transport-six-suffix', b'\xfd\xbf\xbf\xbf\xbf\xbfY', b':set sh=', [b'\t', b'\t', b'\x1b\x0c'], b'/tmp/rv-raw-shell/'), ('bare-five', b'\xf8\x88\x80\x80\x80', b':set sh=', [b'\t', b'\t', b'\x1b\x0c'], b''), ('bare-six', b'\xfd\xbf\xbf\xbf\xbf\xbf', b':set sh=', [b'\t', b'\t', b'\x1b\x0c'], b''), ('transport-emoji', b'\xf8\x88\x80\x80\x80\xf0\x9f\x99\x82Y', b':set sh=', [b'\t', b'\t', b'\x1b\x0c'], b'/tmp/rv-raw-shell/'), ('transport-blank', b'\xf8\x88\x80\x80\x80\xc0\xa0', b':set sh=', [b'\t', b'\t', b'\x1b\x0c'], b'')]
assert len(cases) == 56
for name, value in [('five', b'U00200000'), ('six', b'U04000000')]:
    cases.extend([
        (f'quoted-{name}-space-split', b'', b':set srr=',
         [b'\x16', value, b' ', b'x', b'\x1b\x0c'], b'/bin/sh'),
        (f'quoted-{name}-space-batch', b'', b':set srr=',
         [b'\x16' + value + b' x', b'\x1b\x0c'], b'/bin/sh'),
        (f'quoted-{name}-space-wrap', b'', b':set srr=' + b'a' * 68,
         [b'\x16' + value, b' ', b'xy', b'\x1b\x0c'], b'/bin/sh'),
    ])
# Recorded with the fixed Vim 8.2.3995.
fixed = json.loads(Path(__file__).with_name('raw-option-completion-native.json').read_text(encoding='utf-8'))
rows = []
for name, payload, command, following, prefix in cases:
    os.environ['SHELL'] = os.fsdecode(prefix + payload)
    prelude = b''
    row = {'name': name, 'payload': list(payload), 'shell': list(os.fsencode(os.environ['SHELL'])), 'prelude': list(prelude), 'command': list(command)}
    for side, native in [('native', True), ('rust', False)]:
        row[side] = report.observe((name, b'alpha\nnext\nlast\n', prelude, command, False), b'', native,
                                  following=following, settle_command_escape=False)
        output.write_text(json.dumps(rows + [row]))
    row['differences'] = [key for key in ['post', 'acknowledged', 'following', 'source', 'saved', 'exit', 'restored']
                          if row['native'][key] != row['rust'][key]]
    rows.append(row)
    output.write_text(json.dumps(rows))
    print(name, row['differences'], flush=True)
    expected = fixed.pop(name)
    for editor in ('native', 'rust'):
        observed = {field: row[editor][field] for field in ('post', 'acknowledged', 'following', 'source', 'saved', 'exit', 'restored')}
        assert observed == expected, ('fixed raw-option-completion', name, editor, expected, observed)
    for side in ['native', 'rust']:
        assert row[side]['source'] == row[side]['saved'] == list(b'alpha\nnext\nlast\n')
        assert row[side]['exit'] == 0 and row[side]['restored']
assert len(rows) == 62 and not any(row['differences'] for row in rows)
assert not fixed, ('unused fixed raw option observations', list(fixed))
