#!/usr/bin/env python3
"""Compare filename references and unconsumed modifier text through real file I/O."""
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

vim = shutil.which('vim')
version = subprocess.check_output([vim, '--version'], text=True)
assert 'Included patches: 1-3995' in version.splitlines()
driver = Path('target/debug/examples/ex-driver').resolve()
output = Path(os.environ.get('RV_FILENAME_REFERENCE_OBSERVATIONS',
                             'target/filename-references-differential.json'))
output.parent.mkdir(parents=True, exist_ok=True)
original = b'original\n'
other = b'alternate\n'
destination = b'destination\n'
setup = ['edit alternate.txt', 'edit input.txt']
expressions = [
    ('%:', 'input.txt:'),
    ('%:unknown', 'input.txt:unknown'),
    ('%:zz:h', 'input.txt:zz:h'),
    ('%:zz%:t', 'input.txt:zzinput.txt'),
    ('%:p:zz', 'input.txt:zz'),
    ('%:t:zz', 'input.txt:zz'),
    ('#0:unknown', 'alternate.txt:unknown'),
    ('#0001:unknown', 'input.txt:unknown'),
    ('#4294967296:unknown', 'alternate.txt:unknown'),
    ('#4294967297:unknown', 'input.txt:unknown'),
    ('#4294967298:t.copy', 'alternate.txt.copy'),
    ('#+1:t.copy', 'input.txt+1:t.copy'),
    ('# 1:t.copy', 'input.txt 1:t.copy'),
    ('#-0:t.copy', 'alternate.txt.copy'),
    ('#-:t.copy', 'alternate.txt-:t.copy'),
    ('#-4294967295:t.copy', 'input.txt.copy'),
    ('#-9223372036854775809:t.copy', 'alternate.txt.copy'),
    ('#-1:t.copy', None),
    ('# 9:t.copy', None),
    ('#2147483648:t.copy', None),
    ('#9223372036854775808:t.copy', None),
]
cases = [('write', expression, name) for expression, name in expressions]
cases += [(command, expression, name) for command in ('edit', 'read', 'write >>')
          for expression, name in (expressions[1], expressions[9], expressions[16], expressions[17])]


def observe(command, name, creates_target, native):
    with tempfile.TemporaryDirectory(prefix='rv-filename-reference-') as temporary:
        directory = Path(temporary)
        (directory / 'input.txt').write_bytes(original)
        (directory / 'alternate.txt').write_bytes(other)
        if name and not creates_target:
            (directory / name).write_bytes(destination)
        if native:
            args = [vim, '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-es', 'input.txt']
            commands = setup + ["let v:errmsg=''", command,
                "call writefile([json_encode([join(getline(1,'$'),\"\n\"),v:errmsg])], 'state')",
                'qa!']
            for item in commands:
                args.extend(['-c', item])
            result = subprocess.run(args, cwd=directory, capture_output=True, timeout=10)
            assert result.returncode in (0, 1), result.stderr
            text, error = json.loads((directory / 'state').read_text())
        else:
            (directory / 'program').write_text(json.dumps({
                'commands': setup + [command], 'observe_message': True,
            }))
            result = subprocess.check_output([driver, 'input.txt', 'program', '--commands'],
                                             cwd=directory, text=True, timeout=10)
            state = json.loads(result)
            text, error = state['text'], state['message']
        diagnostic = re.search(r'\bE\d+:', error or '')
        return {
            'text': text,
            'error': diagnostic.group() if diagnostic else None,
            'files': {path.name: list(path.read_bytes()) for path in directory.iterdir()
                      if path.name not in ('state', 'program')},
        }


observations = []
for command, expression, name in cases:
    line = command + ' ' + expression
    native, rust = [observe(line, name, command == 'write', side) for side in (True, False)]
    observations.append({'command': line, 'native': native, 'rust': rust})
    output.write_text(json.dumps({'vim_version': version, 'observations': observations}))
    expected_files = {'input.txt': list(original), 'alternate.txt': list(other)}
    expected_text = 'original'
    if name:
        expected_files[name] = list({'write': original, 'write >>': destination + original}
                                    .get(command, destination))
        expected_text = {'edit': 'destination', 'read': 'original\ndestination'}.get(
            command, expected_text)
    expected = {'text': expected_text, 'error': None if name else 'E194:', 'files': expected_files}
    assert native == rust == expected, (line, native, rust, expected)

print(f'Filename references: {len(observations)} buffer states, diagnostics and file bytes matched')
