#!/usr/bin/env python3
"""readonly保存のE45・コピー・強制解除と既存の符号化保護を比較する。"""
import hashlib
import itertools
import json
import shutil
import subprocess
import tempfile
from pathlib import Path

vim = Path(shutil.which('vim'))
assert subprocess.check_output([str(vim), '--version'], text=True).splitlines()[1] == 'Included patches: 1-3995'
rows = []
failures = []
cases = [(text, codec, target, force, 0o644, 'set ro') for text, codec, target, force in itertools.product(['abc', '😀'], ['utf-8', 'euc-jp', 'latin1', 'not-a-codec'], ['source', 'copy', 'absent/copy'], [False, True])]
cases += [('abc', 'utf-8', 'source', force, 0o464, setup) for setup, force in itertools.product(['set noro', 'set ro'], [False, True])]
for text, codec, target, force, mode, setup in cases:
    with tempfile.TemporaryDirectory(prefix='rv-readonly-write-diff-') as directory:
        root = Path(directory)
        original = (text + '\n').encode()
        source = root / 'source'
        destination = root / target
        source.write_bytes(original)
        source.chmod(mode)
        command = 'write' + ('!' if force else '') + ' ++enc=' + codec + ' ' + target
        (root / 'probe').write_text('set enc=utf-8 fencs=utf-8 nofsync nobackup nowritebackup\n' + setup + '\nlet v:errmsg=""\nredir => output\nsilent! unsilent ' + command + '\nredir END\ncall writefile([json_encode({"ro":&ro,"global":&g:ro,"error":v:errmsg,"output":output,"text":getline(1,"$")})],"result")\nqa!\n')
        native = subprocess.run([str(vim), '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-es', '-S', 'probe', 'source'], cwd=root, capture_output=True)
        assert native.returncode == 0, native.stderr
        reference = json.loads((root / 'result').read_text())
        native_saved = list(destination.read_bytes()) if destination.exists() else None
        native_source = list(source.read_bytes())
        if target == 'copy' and destination.exists():
            destination.unlink()
        source.chmod(0o644)
        source.write_bytes(original)
        source.chmod(mode)
        program = root / 'program'
        program.write_text(json.dumps({
            'commands': [setup, 'write' + ('!' if force else '') + ' ++enc=' + codec + ' ' + str(destination)],
            'observed_options': ['ro'],
            'observe_command_messages': True,
        }))
        actual = json.loads(subprocess.check_output(['target/debug/examples/ex-driver', str(source), str(program), '--commands'], text=True))
        rust_message = actual['command_messages'][-1]
        rust_saved = list(destination.read_bytes()) if destination.exists() else None
        rust_source = list(source.read_bytes())
        expected_report = None
        if not reference['error']:
            report = reference['output'].splitlines()[-1]
            prefix = '"' + target + '"'
            assert report.startswith(prefix)
            expected_report = '"' + str(destination) + '"' + report[len(prefix):]
        rust_error = bool(rust_message) and rust_message != expected_report
        policy = 'Native readonly state and bytes'
        if text == '😀' and codec == 'latin1' and not reference['error']:
            policy = 'existing strict Latin1 protection'
            byte_match = (rust_error and rust_saved == (list(original) if target == 'source' else None) and rust_source == list(original))
        elif text == '😀' and codec == 'euc-jp' and 'E513' in reference['error']:
            policy = 'existing atomic conversion failure protection'
            byte_match = (rust_error and rust_saved == (list(original) if target == 'source' else None) and rust_source == list(original))
        else:
            byte_match = (rust_saved == native_saved and rust_source == native_source and rust_error == bool(reference['error'])
                          and (bool(reference['error']) or rust_message == expected_report))
        matched = (byte_match and actual['text'] == '\n'.join(reference['text']) == text
                   and actual['options']['ro'] == {'local': reference['ro'], 'global': reference['global']}
                   and all(code not in reference['error'] or code in (rust_message or '')
                           for code in ('E45:', 'E212:')))
        row = {'case': [text, codec, target, force], 'mode': mode, 'setup': setup, 'native': reference, 'native_saved': native_saved,
               'native_source': native_source, 'rust': actual, 'rust_saved': rust_saved,
               'rust_source': rust_source, 'policy': policy, 'matched': matched}
        rows.append(row)
        if not matched:
            failures.append(row)
Path('/tmp/rust-vim-file-readonly-write-differential.json').write_text(json.dumps({
    'reference': str(vim.resolve()), 'sha256': hashlib.sha256(vim.read_bytes()).hexdigest(),
    'observed': len(rows), 'observations': rows, 'failures': failures,
}, ensure_ascii=False))
print('Readonly file writes:', len(rows), 'observations, failures', len(failures))
assert len(rows) == 52 and not failures
