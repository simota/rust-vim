#!/usr/bin/env python3
"""Compare marks across actual Ex shell filters with Vim 8.2."""
import json
import os
from pathlib import Path
import subprocess
import tempfile

import readonly_reference as reference

output = Path(os.environ.get('RV_FILTER_MARK_OBSERVATIONS', 'target/filter-marks-differential.json'))
output.parent.mkdir(parents=True, exist_ok=True)
body = 'head\nalpha\nbeta\ntrail\nend'
marks = 'gg0maj0lmbmcj0lmdmEj0lmegg'
remove_marks = ':set cpo+=R\r'
commands = ('2,3!cat', r"2,3!printf 'first\n'", r"2,3!printf 'first\nsecond\nthird\n'", '2,3!true')
cases = [
    (f'{label}-{index}', setup, modifier + command, '')
    for label, setup, modifier in (
        ('default', '', 'silent '),
        ('remove', remove_marks, 'silent '),
        ('keep', remove_marks, 'silent keepmarks '),
        ('keep-short', remove_marks + ':set noshelltemp\r', 'kee silent '),
    )
    for index, command in enumerate(commands)
]
cases += [
    (label + '-later', setup, command, ':silent undo\r:silent later 1\r')
    for label, setup, command, _ in cases
]
cases += [
    ('keep-yank', ':set report=0\r', 'keepmarks 2,3y a', ''),
    ('expand', remove_marks, 'silent keepmarks 2,3!cat %', ''),
    ('outer-global', remove_marks, 'keepmarks global/^alpha$/silent 2,3!cat', ''),
    ('inner-global', remove_marks, 'global/^alpha$/silent keepmarks 2,3!cat', ''),
    ('scope', remove_marks, 'keepmarks 2,3y a | silent 2,3!cat', ''),
    ('remove-undo', remove_marks, 'silent 2,3!cat', ':silent undo\r'),
    ('keep-undo', remove_marks, 'silent keepmarks 2,3!cat', ':silent undo\r'),
]
fields = ('text', 'cursor', 'marks', 'registers')
fixed = json.loads(Path(__file__).with_name('filter-marks-native.json').read_text(encoding='utf-8'))
rows = []
for label, setup, command, after in cases:
    prelude = ':set noro\r' + marks + setup
    keys = ':set ro\r' + prelude + ':' + command + '\r' + after
    with tempfile.TemporaryDirectory(prefix='rv-filter-marks-') as directory:
        root = Path(directory)
        native, error, _, _ = reference.native(body, prelude, command, '', after, False, root,
                                               warning_expected=False)
        native = {key: native[key] for key in fields}
        assert not error, (label, error)
        source = root / 'source'
        expected = fixed.pop(label)
        expected['registers']['%'][0] = str(root / expected['registers']['%'][0])
        assert native == expected, ('fixed Vim filter marks', label, expected, native)
        original = body.encode() + b'\n'
        assert source.read_bytes() == original
        key_file = root / 'keys'
        key_file.write_text(keys)
        rust = json.loads(subprocess.check_output(
            ['target/debug/examples/ex-driver', str(source), str(key_file)], text=True, timeout=10))
        assert source.read_bytes() == original
    differences = [key for key in native if native[key] != rust[key]]
    if native.keys() != rust.keys():
        differences.append('fields')
    rows.append({'label': label, 'keys': keys, 'native': native, 'rust': rust,
                 'differences': differences})
    output.write_text(json.dumps(rows, ensure_ascii=False))
    print(label, differences, flush=True)
assert len(rows) == len(cases) and not any(row['differences'] for row in rows)
assert not fixed, ('unused fixed filter cases', list(fixed))
