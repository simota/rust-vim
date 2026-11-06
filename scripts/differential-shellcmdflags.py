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
cases = [(flag, '', '', '', '`true`') for flag in flags]
cases += [('-c', quote, escape, shellquote, pattern) for quote, escape, shellquote in [
    ("'", '', ''), ('"', '', ''), ('(', '', ''), ('"(', '', ''),
    ('#', '', ''), ('(abc', '', ''), ('(', '>', ''), ('(', '()', ''),
    ('(', 'é', ''), ('(', '<>|&', ''), ('', '>', "'"), ('(', '>', "'"),
] for pattern in ['`true`', 'pre-`printf suffix`']]
cases = [(*case, 'plain', '') for case in cases]
cases += [('-c', '', '', '', '`true`', form, suffix) for form, suffix in [
    ('plain', ' -e'), ('plain', ' "-e"'), ('plain', ' "argument with space"'),
    ('plain', ' ""'), ('plain', r' argument\ with\ space'),
    ('leading', ' -e'), ('joined', ' -e'), ('quoted', ' -e'),
    ('escaped', ' -e'), ('unclosed', ''),
]]
for flag, quote, escape, shellquote, pattern, form, suffix in cases:
    with tempfile.TemporaryDirectory(prefix='.rv-shcf-', dir=Path.cwd()) as directory:
        root = Path(directory)
        wrapper = root / ('wrapper with space-sh' if form in ['quoted', 'escaped'] else 'wrapper-sh')
        wrapper.write_text('#!/bin/sh\nprintf \'%s\\0\' "$@" > argv\nexec /bin/sh "$@"\n')
        wrapper.chmod(0o755)
        def quoted(value):
            return ''.join('\\' + c if c in ' \t\\"|' else c for c in value)
        program = str(wrapper)
        if form == 'quoted': program = '"' + program + '"'
        elif form == 'escaped': program = program.replace(' ', r'\ ')
        elif form == 'leading': program = ' \t' + program
        elif form == 'joined': program = program[:-2] + '"sh"'
        elif form == 'unclosed': program = '"' + program
        keys = (':set sh=' + quoted(program + suffix) + ' shcf=' + quoted(flag)
                + ' sxq=' + quoted(quote) + ' sxe=' + quoted(escape)
                + ' shq=' + quoted(shellquote) + ' | w ' + pattern + '\r')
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
            if quote:
                ending = ')' if quote.startswith('(') else ')"' if quote.startswith('"(') else quote
                assert native_args[-1].startswith(quote.encode()) and rust_args[-1].startswith(quote.encode()), (quote, native_args, rust_args)
                assert native_args[-1].endswith(ending.encode()) and rust_args[-1].endswith(ending.encode()), (quote, native_args, rust_args)
            assert native_args[:-1] == rust_args[:-1] and len(native_args) == len(rust_args), (flag, native_args, rust_args)
            assert actual == expected and actual_files == expected_files, (flag, expected, actual, expected_files, actual_files)
        finally:
            os.chdir(previous)
print(f'Shell command flags: {len(cases)} argv/quote/full-state/file-bag cases matched Vim 8.2')
