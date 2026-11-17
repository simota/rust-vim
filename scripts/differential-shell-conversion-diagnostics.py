#!/usr/bin/env python3
"""Shell用tempfileの変換失敗をNativeの全診断・本文・未起動へ照合する。"""
from pathlib import Path
import hashlib
import json
import os
import re
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
VIM = Path(os.environ.get('RV_REFERENCE_VIM') or shutil.which('vim')).resolve()
DRIVER = ROOT / 'target/debug/examples/ex-driver'
OUTPUT = Path(os.environ.get('RV_SHELL_CONVERSION_OBSERVATIONS', ROOT / 'target/shell-conversion-diagnostics.json'))
OUTPUT.parent.mkdir(parents=True, exist_ok=True)
VERSION = subprocess.check_output([str(VIM), '--version'], text=True)
assert VERSION.startswith('VIM - Vi IMproved 8.2 ') and 'Included patches: 1-3995\n' in VERSION
PROBE = """set enc=utf-8 fencs=utf-8,cp932,euc-jp,latin1 stmp shell=/bin/sh nobackup nowritebackup nofsync
silent! execute readfile('edit-command','b')[0]
silent! execute readfile('normal-command','b')[0]
let v:errmsg=''
redir => captured
silent! execute readfile('operation-command','b')[0]
redir END
call writefile(split(captured,nr2char(10),1),'report','b')
call writefile([&fenc],'fenc','b')
call writefile(getline(1,'$'),'text','b')
qa!
"""


def fingerprint(path):
    return {'sha256': hashlib.sha256(path.read_bytes()).hexdigest(), 'mode': path.stat().st_mode}


def diagnostic(raw, probe=None):
    context = [] if probe is None else [
        b'Error detected while processing command line..script ' + os.fsencode(probe) + b':',
        b'line    6:',
    ]
    lines = [line for line in raw.split(b'\n') if line and line not in context]
    if not lines:
        return b''
    assert lines[0].startswith(b'"'), raw
    path = lines[0].split(b'"')[1]
    assert os.path.isabs(path), raw
    value = b'\n'.join(lines)
    assert value.count(path) == 2, raw
    return value.replace(path, b'<input>')


fingerprints = {str(path): fingerprint(path) for path in [VIM, DRIVER, Path(__file__)]}
rows = []
try:
    with tempfile.TemporaryDirectory(prefix='rv-shell-conversion-') as directory:
        work = Path(directory)
        for locale in ['C', 'C.UTF-8']:
            cases = [(b'ascii', 'AあB'), (b'latin1', 'AあB'), (b'cp932', 'A😀B'),
                     (b'euc-jp', 'A😀B'), (b'ucs-2', 'A😀B'), (b'unknown', 'AあB')]
            if locale == 'C':
                cases += [(b'\xff', 'AあB'), ('ÿ'.encode(), 'AあB')]
            environment = {**os.environ, 'LC_ALL': locale, 'LANGUAGE': 'C', 'SHELL': '/bin/sh'}
            for name, text in cases:
                for mode in ['write', 'replace']:
                    row = {'locale': locale, 'name': list(name), 'text': text, 'mode': mode}
                    rows.append(row)
                    operation = b'write ++enc=' + name + b' !cat > invoked' if mode == 'write' else b'1,$!cat > invoked'
                    commands = [b'edit! ++enc=' + name + b' missing', b'normal! i' + text.encode(), operation]
                    for side in ['native', 'rust']:
                        case = work / f'{len(rows)-1}-{side}'
                        case.mkdir()
                        (case / 'base').write_bytes(b'')
                        before = fingerprint(case / 'base')
                        if side == 'native':
                            for key, command in zip(['edit', 'normal', 'operation'], commands):
                                (case / (key + '-command')).write_bytes(command)
                            probe = case / 'probe.vim'
                            probe.write_text(PROBE)
                            result = subprocess.run([str(VIM), '-Nu', 'NONE', '-N', '-n', '-i', 'NONE',
                                                     '-es', '-S', 'probe.vim'], cwd=case,
                                                    env=environment, capture_output=True, timeout=15)
                            assert result.returncode == 0, (row, result.stderr)
                            report = (case / 'report').read_bytes()
                            row[side] = {'report': list(report)}
                            row[side].update({'diagnostic': list(diagnostic(report, probe)),
                                         'text': list((case / 'text').read_bytes()),
                                         'fenc': list((case / 'fenc').read_bytes())})
                        else:
                            (case / 'program.json').write_text(json.dumps({
                                'commands': ['set stmp shell=/bin/sh'],
                                'byte_commands': [list(command) for command in commands],
                                'observe_file_encoding_bytes': True}))
                            result = subprocess.run([str(DRIVER), 'base', 'program.json', '--commands'],
                                                    cwd=case, env=environment, capture_output=True, timeout=15)
                            assert result.returncode == 0, (row, result.stderr)
                            state = json.loads(result.stdout)
                            report = bytes(state['byte_command_output'][-1])
                            row[side] = {'state': state, 'report': list(report)}
                            if row['native']['diagnostic']:
                                canonical = diagnostic(report)
                            else:
                                assert not re.search(rb'E[0-9]+:', report), row
                                canonical = b''
                            row[side].update({'diagnostic': list(canonical),
                                         'text': list(state['text'].encode()), 'fenc': state['file_encoding_bytes']})
                        assert fingerprint(case / 'base') == before, row
                        assert not (case / 'missing').exists(), row
                        row[side]['child_input'] = list((case / 'invoked').read_bytes()) if (case / 'invoked').exists() else None
                    native, rust = row['native'], row['rust']
                    assert native['text'] == rust['text'], row
                    assert native['child_input'] == rust['child_input'], row
                    if native['diagnostic']:
                        assert native['child_input'] is None and native['text'] == list(text.encode()), row
                    assert native['fenc'] == rust['fenc'], row
                    assert native['diagnostic'] == rust['diagnostic'], row
                    row['matched'] = True
            print('Shell conversion diagnostics:', locale, len(cases)*2, 'matched', flush=True)
finally:
    OUTPUT.write_text(json.dumps({'fingerprints': fingerprints, 'vim_version': VERSION, 'rows': rows}))
    assert all(fingerprint(Path(path)) == expected for path, expected in fingerprints.items())
assert len(rows) == 28 and all(row['matched'] for row in rows)
