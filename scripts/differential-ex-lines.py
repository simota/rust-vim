#!/usr/bin/env python3
"""Ex delete/yankを本文・cursor・全register/mark・保存バイトで照合する。"""
import json
from pathlib import Path
import subprocess
import tempfile
from differential import vim_state

marks = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789[]^.\'`"<>'
cases = [(initial, 'G$ma:' + span + command + suffix + '\r')
         for initial in ['A\n  B\nC\n  D\nE', '日\n  é\n末']
         for command in ['d', 'y']
         for span in ['', '0', '1', '$', '%', '1,2']
         for suffix in ['', ' a', ' _', ' 2']]
cases += [(initial, keys) for initial in ['A\n  B\nC\nD\nE', '日\n  é\n末']
          for keys in [':2,3d\ru', ':2,3d\ru\x12', 'G$:1d\ru', ':d | d\ru',
                       ':y a | 2y A\r', ':d | y a\r', ':0d 2\r', ':0y 2\r',
                       ':d 0\r', ':y 2 a\r', ':d!\r', ':y!\r', ':d %\r', ':y :\r',
                       'G$:1;.+1y\r', 'G$:1;.+1d\ru', ':1y #\r', ':1d -\r',
                       ':1y a2\r', ':1d a 100\r', ':1d 1\'0\r', ':y "comment\r',
                       ':2;9y\r', ':2;3y :\r', ':2;3d 0\r', ':2;3d!\r',
                       ':1d 9223372036854775807\r',
                       'iX\x1b:2d\r.', 'iX\x1b:2y\r.']]
cases += [('', ':' + command + suffix + '\r') for command in ['d', 'y']
          for suffix in ['', ' a', ' _', ' 2']]
cases += [('alpha\n  beta\nend column', keys) for keys in [
    'G$:1y\r', 'G$:1d\r', 'G$:2d\ru', 'G$:1;2y\r', 'G$:2;8y\r',
    'G$:2;3y :\r', 'G$:1d | 1y\r', 'G$:1y a | 2y A\r',
]]
for index, (initial, keys) in enumerate(cases):
    with tempfile.TemporaryDirectory(prefix='rust-vim-ex-lines-') as directory:
        root = Path(directory)
        expected = vim_state(initial, keys, root, observed_registers='.:/%#', observed_marks=marks)
        source = root / 'vim-input'
        expected_file = source.read_bytes()
        source.write_text(initial + ('\n' if initial else ''))
        key_file = root / 'keys'
        key_file.write_text(keys)
        actual = json.loads(subprocess.check_output([
            'target/debug/examples/ex-driver', str(source), str(key_file)
        ], text=True, timeout=10))
        if actual != expected or source.read_bytes() != expected_file:
            report = {'case': index, 'initial': initial, 'keys': keys, 'vim': expected, 'rust': actual}
            Path('/tmp/rust-vim-ex-lines-failure.json').write_text(json.dumps(report, indent=2))
            raise AssertionError(report)
print(f'Ex line operators: {len(cases)} complete states and unchanged file bytes matched Vim 8.2')
