#!/usr/bin/env python3
"""Compare literal line breaks in shell commands and their following Ex commands."""
import importlib.util
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

from native_observation import read_native_json, run_with_idle_stdin

VIM = shutil.which('vim')
assert subprocess.check_output([VIM, '--version'], text=True).startswith('VIM - Vi IMproved 8.2 ')
DRIVER = Path(os.environ.get('RV_EX_DRIVER', 'target/debug/examples/ex-driver')).resolve()
OUTPUT = Path(os.environ.get('RV_SHELL_NEWLINE_OBSERVATIONS', 'target/shell-newlines.json'))
INITIAL = b'aaa\nbbb\n'
CASES = {
    'bang': b'!printf X > child\nset nu',
    'filter': b'1!tr a A\nset nu',
    'read': b"r !printf 'X\\n'\nset nu",
    'read-force': b"r! printf 'X\\n'\nset nu",
    'read-option': b"r ++ff=unix !printf 'X\\n'\nset nu",
    'write': b'w !cat > child\nset nu',
    'escaped': b'!printf A > child\\\nprintf B >> child',
    'escaped-in-quote': b"!printf 'A\\\nB' > child",
    'escaped-raw-byte': b"!printf 'A\xff\\\nB' > child\nset nu",
    'pipe': b'!printf X | cat > child\nset nu',
    'status': b'!false\nset nu',
    'child-int': b'!kill -INT $$\nset nu',
    'child-term': b'!kill -TERM $$\nset nu',
    'silent-status': b'silent !false\nset nu',
    'no-history': b'!!\nset nu',
    'filter-status': b"1!printf 'X\\n'; exit 7\nset nu",
    'filter-interrupted-child': b"1!printf 'X\\n'; kill -INT $$\nset nu",
    'read-status': b"r !printf 'X\\n'; exit 7\nset nu",
    'write-status': b'w !cat > child; exit 7\nset nu',
    'chain': b'!printf A > child\n!printf B >> child\nset nu',
    'blank-line': b'!true\n\nset nu',
    'empty-read': b'r !\nset nu',
    'empty-write': b'w !\nset nu',
    'empty-read-force': b'r!\nset nu',
    'silent-missing': b'silent! !!\nset nu',
    'absolute-name': b'r !cat %:p\nset nu',
    'chain-after-name-expansion': b'r !cat %:p\n!printf Z > child\nset nu',
}
NATIVE = r'''
execute readfile('setup')[0]
call cursor(1, 1)
let failure = ''
try
  execute join(readfile('command', 'b'), "\n")
catch
  let failure = v:exception
endtry
call writefile([json_encode({'number': &l:number, 'cursor': [line('.'), col('.')],
      \ 'error': substitute(failure, '^Vim([^)]*):', '', '')})], 'state')
silent write!
qa!
'''


def file_bytes(path):
    return list(path.read_bytes()) if path.exists() else None


def compare(root, setup, command):
    source, child = root / 'buffer', root / 'child'
    source.write_bytes(INITIAL)
    (root / 'setup').write_text(setup + '\n')
    (root / 'command').write_bytes(command)
    (root / 'observe.vim').write_text(NATIVE)
    run_reference = run_with_idle_stdin if setup.endswith(' noshelltemp') else subprocess.run
    process = run_reference([VIM, '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-es', 'buffer', '-S', 'observe.vim'],
                            check=True, cwd=root, capture_output=True, timeout=10)
    native = read_native_json(root / 'state', process, {'setup': setup, 'command': list(command)})
    native.update(saved=file_bytes(source), child=file_bytes(child))

    child.unlink(missing_ok=True)
    source.write_bytes(INITIAL)
    program = root / 'program'
    program.write_text(json.dumps({
        'commands': [setup],
        'byte_commands': [list(command), list(b'write!')],
        'observed_options': ['number'],
    }))
    result = json.loads(subprocess.check_output(
        [str(DRIVER), str(source), str(program), '--commands'], cwd=root, timeout=10))
    report = bytes(result['byte_command_output'][0])
    # This field measures Ex command errors. The child exit report is a separate UI result.
    rust = {
        'number': result['options']['number']['local'],
        'cursor': result['cursor'],
        'error': report.decode() if re.match(rb'E[0-9]+:', report) else '',
        'saved': file_bytes(source),
        'child': file_bytes(child),
    }
    return native, rust


def compare_terminal():
    path = Path(__file__).with_name('pty-global-read-report.py')
    spec = importlib.util.spec_from_file_location('observer', path)
    observer = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(observer)
    observer.OTHER = b'unused\n'
    results = []
    for name, command, expected in (
        ('bang', b':!printf X\x16\nset nu\r', INITIAL),
        ('read', b":r !printf 'X\\n'\x16\nset nu\r", b'aaa\nX\nbbb\n'),
    ):
        case = (name, INITIAL, b'', command, False)
        result = {'label': name, 'input': list(command)}
        for side, native in (('native', True), ('rust', False)):
            state = observer.observe(case, b'', native, following=[b'\x0c'], disable_viminfo=True)
            assert state['exit'] == 0 and state['restored'], (name, side, state)
            assert bytes(state['source']) == INITIAL and bytes(state['saved']) == expected, (name, side)
            assert state['following'][0]['screen']['rows'][0] == '  1 aaa', (name, side)
            result[side] = state
        result['differences'] = [
            key for key in ('post', 'acknowledged', 'following', 'saved', 'source', 'exit', 'restored')
            if result['native'][key] != result['rust'][key]
        ]
        results.append(result)
    return results


rows = []
for backend in ('shelltemp', 'noshelltemp'):
    for label, command in CASES.items():
        with tempfile.TemporaryDirectory(prefix='rv-shell-newline-') as directory:
            native, rust = compare(Path(directory), f'set shell=/bin/sh {backend}', command)
        rows.append({
            'label': label, 'backend': backend, 'command': list(command), 'native': native, 'rust': rust,
            'differences': [key for key in native if native[key] != rust[key]],
        })
assert len(rows) == 54
OUTPUT.parent.mkdir(parents=True, exist_ok=True)
OUTPUT.write_text(json.dumps({'headless': rows}, indent=2))
assert all(not row['differences'] for row in rows), [
    (row['backend'], row['label'], row['differences']) for row in rows if row['differences']
]
terminals = compare_terminal()
OUTPUT.write_text(json.dumps({'headless': rows, 'terminals': terminals}, indent=2))
assert not any(row['differences'] for row in terminals)
print(f'Shell newlines: {len(rows)} states and {len(terminals)} PTY pairs matched Vim 8.2')
