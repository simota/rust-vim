#!/usr/bin/env python3
""":pの実Ex入口を全状態と保存バイトでVimへ照合する。"""
import json
import subprocess
import tempfile
from pathlib import Path
from differential import vim_state

cases = [(initial, '', keys)
         for initial in ['a\nb', '', '日本\n  two']
         for keys in ['iX\x1b:w %:p\r', 'iX\x1b:w %:p.copy\r',
                      ':w %:p:h/other\r', ':w %:p:h/%:p:t.copy\r',
                      ':r %:p\r', 'iX\x1b:e! %:p\r',
                      ':r %:p | w %:p\r', 'qq:r %:p\rq@qu']]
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
            Path('/tmp/rust-vim-ex-absolute-failure.json').write_text(json.dumps(report, indent=2))
            raise AssertionError(report)
print(f'Ex absolute filenames: {len(cases)} complete states matched Vim 8.2')
