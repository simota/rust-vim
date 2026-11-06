#!/usr/bin/env python3
"""#番号の実Ex入口を全状態と保存バイトでVimへ照合する。"""
import json
import subprocess
import tempfile
from pathlib import Path
from differential import vim_state

cases = [(initial, '', keys)
         for initial in ['a\nb', '', '日本\n  two']
         for keys in [':w #1.copy\r', ':w #01:r.copy\r',
                      ':w %:h/#1:t.copy\r', ':r #1\r',
                      'iX\x1b:e! #1\r', ':w #999\r',
                      ':r % | w #0\r', ':w #99999999999999999999999\r']]
for index, (initial, content, template) in enumerate(cases):
    with tempfile.TemporaryDirectory(prefix='rust-vim-absolute-') as temp:
        root = Path(temp)
        target = root / 'other'
        # 別名への保存先は新規ファイル。
        keys = template.format(file=target)
        expected = vim_state(initial, keys, root, observed_registers='.:/%#',
                             observed_marks='ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789[]^.\'`"<>')
        expected_files = {p.name: p.read_bytes() for p in [root / 'vim-input', target, root / 'vim-input.copy'] if p.exists()}
        (root / 'vim-input').write_text(initial + ('\n' if initial else ''))
        for output in [target, root / 'vim-input.copy']:
            if output.exists(): output.unlink()
        (root / 'keys').write_text(keys)
        actual = json.loads(subprocess.check_output([
            'target/debug/examples/ex-driver', str(root / 'vim-input'), str(root / 'keys')
        ], text=True, timeout=10))
        actual_files = {p.name: p.read_bytes() for p in [root / 'vim-input', target, root / 'vim-input.copy'] if p.exists()}
        assert actual_files == expected_files, (index, actual_files, expected_files)
        if actual != expected:
            report = {'case': index, 'initial': initial, 'file': content, 'keys': keys,
                      'vim': expected, 'rust': actual}
            Path('/tmp/rust-vim-ex-number-failure.json').write_text(json.dumps(report, indent=2))
            raise AssertionError(report)
print(f'Ex numbered filenames: {len(cases)} complete states matched Vim 8.2')
