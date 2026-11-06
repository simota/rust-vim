#!/usr/bin/env python3
"""Ex move/copyを全状態と元ファイルのバイト保持で照合する。"""
import json
from pathlib import Path
import subprocess
import tempfile
from differential import vim_state

marks = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789[]^.\'`"<>'
prefix = 'j$mamAG$mb'
cases = [(initial, prefix + ':' + span + command + destination + '\r')
         for initial in ['A\n  B\nC\n  D\nE', '日\n  é\n末', '']
         for command in ['m', 't'] for span in ['', '0', '1', '$', '%', '1,2']
         for destination in ['0', '1', '2', '$']]
cases += [(initial, prefix + ':' + command + '\r' + suffix)
          for initial in ['A\n  B\nC\n  D\nE', '日\n  é\n末']
          for command in ['2,3m0', '1m$', '2,3t2', '1,2t$', '2,3m$', '2m$', '1,2m$']
          for suffix in ['u', 'u\x12']]
cases += [('alpha\n  beta\nend column', prefix + ':' + command + '\r')
          for command in ["1t'a", "1m'a+1", '1m.', '1t.+1', '1;2t.', '1;2m$',
                          '1t2 extra', '1m2x', '1t2p', '1t2l', '1t2#', '1t2lp#',
                          'm', 't!0', '1m9', '2;9m0', '2;3m9', '1t2 | 1m$',
                          '1co2', '1copy2', '1cop2', '1move$']]
for index, (initial, keys) in enumerate(cases):
    with tempfile.TemporaryDirectory(prefix='rust-vim-transfer-') as directory:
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
            Path('/tmp/rust-vim-transfer-failure.json').write_text(json.dumps(report, indent=2))
            raise AssertionError(report)
print(f'Ex line transfer: {len(cases)} complete states and unchanged file bytes matched Vim 8.2')
