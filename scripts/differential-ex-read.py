#!/usr/bin/env python3
""":readの全文・cursor・register・markを実ファイルでVimと照合する。"""
import json
import subprocess
import tempfile
from pathlib import Path
from differential import vim_state

cases = [(initial, content, command + suffix)
         for initial in ['a\nb', '', '日本\n  two']
         for content in ['  X\nY\n', '', 'X']
         for command in [':r {file}\r', ':0r {file}\r', ':$r {file}\r']
         for suffix in ['', 'u', 'u\x12']]
cases += [('a\nb\nc\nd', '  X\nY\n', keys)
          for keys in [':2;.+1r {file}\ru', ':1,.+1r {file}\r',
                       ':r {file} | r {file}\ru', ':r {file}\r:r {file}\ru',
                       'qq:r {file}\rq@qu', ':2;.+1r {file}\r']]
for index, (initial, content, template) in enumerate(cases):
    with tempfile.TemporaryDirectory(prefix='rust-vim-read-') as temp:
        root = Path(temp)
        target = root / 'other'
        target.write_text(content)
        keys = template.format(file=target)
        expected = vim_state(initial, keys, root, observed_registers='.:/%#',
                             observed_marks='ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789[]^.\'`"<>')
        (root / 'keys').write_text(keys)
        actual = json.loads(subprocess.check_output([
            'target/debug/examples/ex-driver', str(root / 'vim-input'), str(root / 'keys')
        ], text=True, timeout=10))
        if actual != expected:
            report = {'case': index, 'initial': initial, 'file': content, 'keys': keys,
                      'vim': expected, 'rust': actual}
            Path('/tmp/rust-vim-read-failure.json').write_text(json.dumps(report, indent=2))
            raise AssertionError(report)
print(f'Ex read: {len(cases)} complete states matched Vim 8.2')
