#!/usr/bin/env python3
"""環境変数・globの実Ex入口を全状態と保存内容で照合する。"""
import json
import os
from pathlib import Path
import subprocess
import tempfile
from differential import vim_state

driver = str(Path('target/debug/examples/ex-driver').resolve())
os.environ['RV_FILENAME_TEST'] = 'copy'
os.environ['RV_OPTION_SHELL'] = '/bin/sh'
os.environ['RV_OPTION_FALSE'] = '/bin/false'
os.environ['RV_FILENAME_TEST_BRACE_ONE'] = '{out}'
os.environ['RV_FILENAME_TEST_QUOTES'] = "'out'"
os.environ['RV_FILENAME_TEST_EMPTY_COMMAND'] = '`true`'
os.environ['RV_FILENAME_TEST_SLASH_SPACE'] = r'new\ name'

cases = [(initial, command) for initial in ['a\nb', '', '日本\n two']
         for command in [':w out*\r', ':w $RV_FILENAME_TEST\r', ':w {out,new}\r', ':r oth?a\r',
                         ':w oth*\r', ':e! oth?a\r', r':w out\*?' + '\r', ':w ${RV_FILENAME_TEST}.copy\r', ':w $RV_FILENAME_TEST_BRACE_ONE\r',
                         ':w $RV_FILENAME_TEST_QUOTES\r', ':w $RV_FILENAME_TEST_EMPTY_COMMAND\r',
                         ':w $RV_FILENAME_TEST_SLASH_SPACE\r', ':r **/leaf\r', ':e! **/leaf\r',
                         ':w! **/leaf\r', ':set sh=/bin/sh | w `true`\r',
                         ":set sh=/bin/false | w 'shell-output'\r",
                         ':set sh=/missing/sh | w out*\r',
                         ':set sh=/bin/false | set sh& | w `true`\r',
                         ':set shcf=-ec | w `false; printf bad`\r',
                         ':set shcf=-c | w `false; printf bad`\r',
                         ':set shcf=-ec | set shcf& | w `false; printf bad`\r',
                         ':set sxq=( | w `printf quoted`\r',
                         r':set sxq=\" | w `printf quoted`' + '\r',
                         r':set shq=\" | w `printf quoted`' + '\r',
                         ':set sxq=( sxe=> | w `printf quoted`\r',
                         r':set sh=/bin/sh\ -e | w `false; printf bad`' + '\r',
                         r':set sh=/bin/sh\ \"-e\" | w `false; printf bad`' + '\r',
                         r':set sh=/bin/sh\ -c shcf= | w `printf shell-args`' + '\r',
                         r':set sh= shcf=/bin/sh\ -c | w `printf empty-shell`' + '\r',
                         r':set sh=\  shcf=/bin/sh\ -c | w `printf white-shell`' + '\r',
                         r':set sh= | set sh^=\  shcf=/bin/sh\ -c | w `printf retained-white`' + '\r',
                         ":set sh= | w 'literal'\r",
                         ":set sh= | w 'literal' | w second\r",
                         ":set sh= | r 'warn-source' | w second\r",
                         ":set sh= | e! 'warn-source' | w second\r",
                         ":set sh= | w 'missing/file' | w second\r",
                         ":set sh= | w first | w 'literal' | w second\r",
                         ":set sh= | w 'literal'\r\r",
                         ":set sh= | r 'warn-multi'\r\r",
                         ":set sh= | e! 'warn-multi'\r\r",
                         ":set sh= | e! 'warn-multi' | w second\r\r",
                         ':set sh=$RV_OPTION_SHELL | w `printf option-env`\r',
                         ':set sh=${RV_OPTION_SHELL} shcf=-ec | w `false; printf bad`\r',
                         ':set sh=$RV_OPTION_FALSE | w `true`\r',
                         ':set sh=$RV_OPTION_SHELL shcf=-c | w `false; printf option-env`\r'] ]
def seed_files(root, keys):
    if 'warn-multi' in keys:
        (root / "'warn-multi'").write_bytes(b'Y\nZ\n')
    if 'warn-source' in keys:
        (root / "'warn-source'").write_bytes(b'Y\n')
    for name in ['othera', 'otherb']:
        (root / name).write_bytes(b'X\n')
    if '**' in keys:
        (root / 'nested/deeper').mkdir(parents=True, exist_ok=True)
        (root / 'nested/deeper/leaf').write_bytes(b'Y\n')


for index, (initial, keys) in enumerate(cases):
    with tempfile.TemporaryDirectory(prefix='.rv-ex-pattern-', dir=Path.cwd()) as directory:
        root = Path(directory)
        previous = Path.cwd()
        try:
            os.chdir(root)
            seed_files(root, keys)
            expected = vim_state(initial, keys, root, observed_registers='.:/%#', observed_marks='ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789[]^.\'`"<>')
            excluded = {'input', 'ready', 'state.json', 'keys'}
            expected_files = {str(p.relative_to(root)): p.read_bytes() for p in root.rglob('*') if p.is_file() and str(p.relative_to(root)) not in excluded}
            for p in root.rglob('*'):
                if p.is_file(): p.unlink()
            (root / 'vim-input').write_text(initial + ('\n' if initial else ''))
            seed_files(root, keys)
            (root / 'keys').write_text(keys)
            actual = json.loads(subprocess.check_output([driver, str(root / 'vim-input'), str(root / 'keys')], text=True, timeout=10))
            actual_files = {str(p.relative_to(root)): p.read_bytes() for p in root.rglob('*') if p.is_file() and str(p.relative_to(root)) not in excluded}
            if actual != expected or actual_files != expected_files:
                report = {'case': index, 'keys': keys, 'vim': expected, 'rust': actual}
                Path('/tmp/rust-vim-ex-pattern-failure.json').write_text(json.dumps(report, indent=2))
                raise AssertionError((report, actual_files, expected_files))
        finally:
            os.chdir(previous)
print(f'Ex filename patterns: {len(cases)} complete states and file bags matched Vim 8.2')
