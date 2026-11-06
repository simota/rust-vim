#!/usr/bin/env python3
"""shellcmdflagのargvと実Exの全状態・保存内容をVim 8.2へ照合する。"""
import json
import os
from pathlib import Path
import subprocess
import tempfile
from differential import vim_state

driver = str(Path('target/debug/examples/ex-driver').resolve())
flags = ['-c', '-c -e', '-ec', '-c   -e', '-c\t-e', '', ' -c', '-c "two words"']
for flag in flags:
    with tempfile.TemporaryDirectory(prefix='.rv-shcf-', dir=Path.cwd()) as directory:
        root = Path(directory)
        wrapper = root / 'wrapper-sh'
        wrapper.write_text('#!/bin/sh\nprintf \'%s\\0\' "$@" > argv\nexec /bin/sh "$@"\n')
        wrapper.chmod(0o755)
        escaped = ''.join('\\' + c if c in ' \t\\"' else c for c in flag)
        keys = ':set sh=' + str(wrapper) + ' shcf=' + escaped + ' | w `true`\r'
        previous = Path.cwd()
        try:
            os.chdir(root)
            expected = vim_state('X', keys, root, observed_registers='.:/%#', observed_marks='ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789[]^.\'`"<>')
            native_args = (root / 'argv').read_bytes().split(b'\0')[:-1]
            excluded = {'input', 'ready', 'state.json', 'keys', 'argv'}
            expected_files = {p.name: p.read_bytes() for p in root.iterdir() if p.is_file() and p.name not in excluded}
            for p in root.iterdir():
                if p.is_file() and p != wrapper: p.unlink()
            (root / 'vim-input').write_text('X\n')
            (root / 'keys').write_text(keys)
            actual = json.loads(subprocess.check_output([driver, str(root / 'vim-input'), str(root / 'keys')], text=True, timeout=10))
            rust_args = (root / 'argv').read_bytes().split(b'\0')[:-1]
            actual_files = {p.name: p.read_bytes() for p in root.iterdir() if p.is_file() and p.name not in excluded}
            assert native_args[:-1] == rust_args[:-1] and len(native_args) == len(rust_args), (flag, native_args, rust_args)
            assert actual == expected and actual_files == expected_files, (flag, expected, actual, expected_files, actual_files)
        finally:
            os.chdir(previous)
print(f'Shell command flags: {len(flags)} argv/full-state/file-bag cases matched Vim 8.2')
