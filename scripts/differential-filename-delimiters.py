#!/usr/bin/env python3
"""filename修飾子の264境界と旧拒否入力を実Vimの保存先・shell argvへ比較する。"""
from pathlib import Path
import hashlib
import json
import os
import shlex
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
VIM = Path(os.environ.get('RV_REFERENCE_VIM') or shutil.which('vim')).resolve()
DRIVER = ROOT / 'target/debug/examples/ex-driver'
FIXTURE = ROOT / 'crates/rv-ex/tests/fixtures/native_filename_delimiters.tsv'
OUTPUT = Path(os.environ.get('RV_FILENAME_DELIMITER_OBSERVATIONS', ROOT / 'target/filename-delimiters.json'))
OUTPUT.parent.mkdir(parents=True, exist_ok=True)
VERSION = subprocess.check_output([str(VIM), '--version'], text=True)
assert VERSION.startswith('VIM - Vi IMproved 8.2 ') and 'Included patches: 1-3995\n' in VERSION


def fingerprint(path):
    return {'sha256': hashlib.sha256(path.read_bytes()).hexdigest(), 'mode': path.stat().st_mode}


def files(directory, original):
    return {os.fsencode(path.name).hex(): list(path.read_bytes())
            for path in directory.iterdir() if os.fsencode(path.name) != original}


fingerprints = {str(f): fingerprint(f) for f in [VIM, DRIVER, FIXTURE, Path(__file__)]}
cases = []
for line in FIXTURE.read_text().splitlines():
    if not line.startswith('#'):
        modifier, expected = [bytes.fromhex(value) for value in line.split('\t')]
        cases.append((b'foo', b'old\n', modifier, expected))
assert len(cases) == 264
cases.append((b'a.foo', b'body\n', b':s\xffa\xffX\xff', b'a.foo:s\xffa\xffX\xff'))
rows = []
try:
    with tempfile.TemporaryDirectory(prefix='rv-filename-delimiters-') as directory:
        work = Path(directory)
        writer = work / 'argv.py'
        writer.write_text('import os,json,sys\nfrom pathlib import Path\n'
                          'Path(sys.argv[1]).write_text(json.dumps([list(os.fsencode(a)) for a in sys.argv[2:]]))\n')
        for index, (original, body, modifier, expected) in enumerate(cases):
            row = {'original': list(original), 'modifier': list(modifier), 'expected': list(expected)}
            for side, native in [('native', True), ('rust', False)]:
                case = work / f'{index}-{side}'
                case.mkdir()
                source = case / os.fsdecode(original)
                source.write_bytes(body)
                before = fingerprint(source)
                argv = work / f'argv-{index}-{side}.json'
                write = b'write! %' + modifier
                shell = (b'!/usr/bin/python3 ' + shlex.quote(str(writer)).encode() + b' '
                         + shlex.quote(str(argv)).encode() + b' %' + modifier)
                env = {**os.environ, 'SHELL': '/bin/sh'}
                if native:
                    control = work / f'control-{index}'
                    (work / 'file-command').write_bytes(write)
                    (work / 'shell-command').write_bytes(shell)
                    probe = work / 'probe.vim'
                    probe.write_text('set encoding=utf-8 nobackup nowritebackup nofsync\n'
                                     + 'edit ' + os.fsdecode(original) + '\n'
                                     + "let v:errmsg=''\n"
                                     + "silent! execute readfile('" + str(work / 'file-command') + "','b')[0]\n"
                                     + "call writefile([v:errmsg],'" + str(control) + "-write','b')\n"
                                     + "let v:errmsg=''\n"
                                     + "silent! execute readfile('" + str(work / 'shell-command') + "','b')[0]\n"
                                     + "call writefile([v:errmsg],'" + str(control) + "-shell','b')\n"
                                     + "call writefile([expand('%')],'" + str(control) + "-name','b')\n"
                                     + "call writefile([printf('%d,%d,%d',line('.'),col('.'),v:shell_error)],'" + str(control) + "-state','b')\nqa!\n")
                    proc = subprocess.run([str(VIM), '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-es',
                                           '-S', str(probe)], cwd=case, env=env, capture_output=True, timeout=15)
                    errors = [list(Path(str(control) + suffix).read_bytes()) for suffix in ['-write', '-shell']]
                    cursor = list(map(int, Path(str(control) + '-state').read_text().split(',')))
                    assert not any(errors) and cursor[2] == 0, (index, errors, cursor, proc.stderr)
                    name = list(Path(str(control) + '-name').read_bytes())
                    cursor = cursor[:2]
                else:
                    program = {'commands': [], 'byte_commands': [list(write), list(shell)],
                               'observe_register_bytes': True, 'observe_message': True}
                    (work / 'program.json').write_text(json.dumps(program))
                    proc = subprocess.run([str(DRIVER), os.fsdecode(original), str(work / 'program.json'), '--commands'],
                                          cwd=case, env=env, capture_output=True, timeout=15)
                    assert proc.returncode == 0, (index, proc.stderr)
                    state = json.loads(proc.stdout)
                    name = state['register_bytes']['%'][0]
                    cursor = state['cursor']
                    row['rust_state'] = state
                row[side] = {'files': files(case, original), 'argv': json.loads(argv.read_bytes()),
                             'name': name, 'cursor': cursor, 'exit': proc.returncode,
                             'original': list(source.read_bytes())}
                assert fingerprint(source) == before and source.read_bytes() == body
                assert proc.returncode == 0
            row['matched'] = (row['native'] == row['rust']
                              and row['native']['files'] == {expected.hex(): list(body)}
                              and row['native']['argv'] == [list(expected)]
                              and row['native']['name'] == list(original))
            rows.append(row)
            OUTPUT.write_text(json.dumps({'fingerprints': fingerprints, 'vim_version': VERSION, 'rows': rows}))
finally:
    OUTPUT.write_text(json.dumps({'fingerprints': fingerprints, 'vim_version': VERSION, 'rows': rows}))
    assert all(fingerprint(Path(name)) == value for name, value in fingerprints.items())
assert len(rows) == 265
failures = [index for index, row in enumerate(rows) if not row['matched']]
assert not failures, failures
print('Filename delimiter boundaries: 265 Native/ex-driver file bags, shell argv and cursor states matched', flush=True)
