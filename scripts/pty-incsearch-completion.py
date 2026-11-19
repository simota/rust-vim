#!/usr/bin/env python3
"""検索入力のCtrl-Lを固定Vimの端末画面と比較する。"""

import importlib.util
import json
import os
from pathlib import Path

observer = Path(__file__).resolve().with_name('pty-global-read-report.py')
spec = importlib.util.spec_from_file_location('report', observer)
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.OTHER = b'unused\n'
output = Path(os.environ.get('RV_INCSEARCH_COMPLETION_OBSERVATIONS',
                             report.ROOT / 'target/incsearch-completion-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)

control_l = b'\x0c'
cases = [
    ('slash', 'is', 'alp/next\n', '/alp', [control_l]),
    ('question', 'is', 'alp?next\n', '?alp', [control_l]),
    ('magic', 'is', 'alp[next\n', '/alp', [control_l]),
    ('nomagic', 'is nomagic', 'alp[next\n', '/alp', [control_l]),
    ('smartcase', 'is ic scs', 'alpE\u0301nd\n', '/alp', [control_l]),
    ('end-of-line', 'is', 'alp\nlast\n', '/alp', [control_l]),
    ('no-match', 'is', 'alp\n', '/y', [control_l]),
    ('without-preview', 'nois', 'alph\n', '/alp', [control_l]),
    ('no-pattern', 'is', 'alp\n', '/', [control_l]),
    ('keep-last-match-end', 'is', 'alpx\n', '/alp', [b'y', control_l]),
    ('rapid', 'is', 'alphabet\n', '/al', [b'p\x0ca']),
    ('repeat', 'is', 'alphabet\n', '/alp', [control_l, control_l]),
    ('cursor', 'is', 'alphabet\n', '/alp', [b'\x1b[D', control_l]),
    ('after-clear', 'is', 'alphabet\n', '/alp', [b'\x15', control_l]),
]
results = []
for name, config, body, command, steps in cases:
    original = ('front\n' + body).encode()
    case = (name, original, f':set {config}\r'.encode(), command.encode(), False)
    row = {'name': name}
    for side, native in [('native', True), ('rust', False)]:
        observed = report.observe(case, b'', native, following=steps + [b'\x1b\x0c'],
                                  settle_command_escape=False)
        assert observed['saved'] == observed['source'] == list(original)
        assert observed['exit'] == 0 and observed['restored']
        row[side] = observed
    row['differences'] = [field for field in ('post', 'acknowledged', 'following', 'source',
                          'saved', 'exit', 'restored') if row['native'][field] != row['rust'][field]]
    results.append(row)
    output.write_text(json.dumps(results))
    print(name, row['differences'], flush=True)
assert len(results) == len(cases) and not any(row['differences'] for row in results)
