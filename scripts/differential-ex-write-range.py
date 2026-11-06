#!/usr/bin/env python3
"""範囲保存の全状態と保存バイトをVimと照合する。"""
import json
import subprocess
import tempfile
from pathlib import Path
from differential import vim_state

cases = [('a\nb\nc', '', 'iX\x1b:' + span + command + '\r')
         for span in ['0', '1', '2', '3', '1,2', '2,3', '1,$', '%']
         for command in ['w {file}', 'w! %', 'w %']]
cases += [(initial, '', ':1w {file}\r') for initial in ['', '\n', '日\né\n末']]
for index, (initial, content, template) in enumerate(cases):
    with tempfile.TemporaryDirectory(prefix='rust-vim-read-') as temp:
        root = Path(temp)
        target = root / 'other'
        # 別名への保存先は新規ファイル。
        keys = template.format(file=target)
        expected = vim_state(initial, keys, root, observed_registers='.:/%#',
                             observed_marks='ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789[]^.\'`"<>')
        expected_files = {p.name: p.read_bytes() for p in [root / 'vim-input', target] if p.exists()}
        (root / 'vim-input').write_text(initial + ('\n' if initial else ''))
        if target.exists(): target.unlink()
        (root / 'keys').write_text(keys)
        actual = json.loads(subprocess.check_output([
            'target/debug/examples/ex-driver', str(root / 'vim-input'), str(root / 'keys')
        ], text=True, timeout=10))
        actual_files = {p.name: p.read_bytes() for p in [root / 'vim-input', target] if p.exists()}
        assert actual_files == expected_files, (index, actual_files, expected_files)
        if actual != expected:
            report = {'case': index, 'initial': initial, 'file': content, 'keys': keys,
                      'vim': expected, 'rust': actual}
            Path('/tmp/rust-vim-write-range-failure.json').write_text(json.dumps(report, indent=2))
            raise AssertionError(report)
print(f'Ex write range: {len(cases)} complete states matched Vim 8.2')
