#!/usr/bin/env python3
"""Compare the output, cursor, and continuation of Ex print arguments."""
import importlib.util
import json
import os
from pathlib import Path

path = Path(__file__).with_name('pty-global-read-report.py')
spec = importlib.util.spec_from_file_location('print_observer', path)
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.OTHER = b'unused\n'

body = b'alpha\n\tbeta\n gamma\ndelta\nepsilon\nzeta\n'
commands = [
    b'p2', b'1,2p 2', b'1,2p 0', b'p 0 x', b'p -1', b'%p 2', b'0p 3',
    b'99p bad', b'99p!', b'p#l', b'p 2 l #', b'p 2g | set number',
    b'p 2 | set number', b'p \x16\xff', b'1,2list', b'2nu 2 l', b'1,2#',
    b'p 2 | 3p', b'/MISSING/p bad', b'p 2\x16|set number', b'p \\" comment',
    b'g/beta/p2#', b'g/alpha/l',
]
output = Path(os.environ.get('RV_PRINT_ARGUMENTS_PTY', 'target/print-arguments-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)
observations = []
for command in commands:
    label = repr(command)
    sample = (label, body, b'03l', b':' + command + b'\r', False)
    native = report.observe(sample, b'', True)
    rust = report.observe(sample, b'', False)
    fields = ('post', 'acknowledged', 'source', 'saved', 'exit', 'restored')
    differences = [field for field in fields if native[field] != rust[field]]
    observations.append({'label': label, 'input': list(command), 'native': native,
                         'rust': rust, 'differences': differences})
    output.write_text(json.dumps(observations))
    for observed in (native, rust):
        assert bytes(observed['source']) == bytes(observed['saved']) == body, label
        assert observed['exit'] == 0 and observed['restored'], label
    print(label, differences, flush=True)

assert len(observations) == 23
assert not any(row['differences'] for row in observations)
