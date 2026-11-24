#!/usr/bin/env python3
"""Compare mode labels, recording, cursor and saved bytes with fixed Vim."""
import importlib.util
import json
import os
from pathlib import Path
import tempfile

spec = importlib.util.spec_from_file_location('report', Path(__file__).with_name('pty-global-read-report.py'))
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.OTHER = b'unused\n'
output = Path(os.environ.get('RV_SHOWMODE_OBSERVATIONS', 'target/showmode-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)
body = b'abcdef\nnext\nlast\n'
fixtures = [
    ('default-insert', b'', b'i!', b'', b'!' + body),
    ('insert-off', b':set nosmd\r', b'i!', b'', b'!' + body),
    ('paste-off', b':set noshowmode paste\r', b'i!', b'', b'!' + body),
    ('character-visual-off', b':set nosmd\r', b'vll', b'', body),
    ('line-visual-off', b':set nosmd\r', b'Vj', b'', body),
    ('recording-off', b':set nosmd\r', b'qai!', b'q', b'!' + body),
    ('visual-recording-off', b':set nosmd\r', b'qaVj', b'q', body),
    ('local-spelling', b':setlocal nosmd\r', b'i!', b'', b'!' + body),
    ('global-spelling', b':setglobal nosmd\r', b'i!', b'', b'!' + body),
    ('toggle', b':set nosmd smd!\r', b'i!', b'', b'!' + body),
    ('reset', b':set nosmd smd&\r', b'i!', b'', b'!' + body),
    ('readonly-default', b':set readonly\r', b'i!', b'', b'!' + body),
    ('readonly-off', b':set readonly nosmd\r', b'i!', b'', b'!' + body),
    ('query-insert', b':set nosmd\r:set report?\r', b'i!', b'', b'!' + body),
    ('query-visual', b':set nosmd\r:set report?\r', b'Vj', b'', body),
    ('query-open-line', b':set nosmd\r:set report?\r', b'o!', b'', b'abcdef\n!\nnext\nlast\n'),
    ('query-delete-line', b':set nosmd\r:set report?\r', b'dd', b'', b'next\nlast\n'),
    ('print-insert', b':set nosmd\r:2p\r', b'i!', b'', b'abcdef\n!next\nlast\n'),
    ('startup', b'', b'i!', b'', b'!' + body),
]
observations = []
with tempfile.TemporaryDirectory(prefix='rv-showmode-') as directory:
    config = Path(directory) / 'vimrc'
    config.write_text('set noshowmode\n')
    for label, prelude, keys, cleanup, saved in fixtures:
        case = (label, body, prelude, keys, label.startswith('readonly-'))
        startup = config if label == 'startup' else None
        native, rust = [
            report.observe(case, b'', side, following=[b'\x1b\x0c'],
                           cleanup=cleanup, startup_config=startup)
            for side in (True, False)
        ]
        for result in (native, rust):
            assert bytes(result['saved']) == saved and bytes(result['source']) == body
        fields = ('during', 'post', 'acknowledged', 'following', 'saved', 'source', 'exit', 'restored')
        differences = [field for field in fields if native[field] != rust[field]]
        observations.append({'case': label, 'native': native, 'rust': rust, 'differences': differences})
        output.write_text(json.dumps(observations, ensure_ascii=False))
        print(label, differences, flush=True)
assert len(observations) == len(fixtures) and not any(row['differences'] for row in observations)
