#!/usr/bin/env python3
"""shellの値・照会・部分失敗をVim 8.2と照合する。"""
import json
import os
from pathlib import Path
import subprocess
import tempfile

assert subprocess.check_output(['vim', '--version'], text=True).startswith('VIM - Vi IMproved 8.2 ')
driver = str(Path('target/debug/examples/shell-option-driver').resolve())
cases = ['set sh=/bin/sh', 'set shell:/bin/false', 'set sh=',
         'set sh=abc | set shell+=def', 'set sh=abc | set sh^=pre',
         'set sh=abcabc | set sh-=ab', 'set sh=abc | set sh-=missing',
         r'set sh=/path\ with\ space/sh', 'set sh=/other/sh | set sh&',
         'set sh=/bin/false | set sh?', 'set sh=/bin/sh | set shell',
         'set sh=/first/sh unknown=x', 'set sh=/first/sh | set unknown=x',
         'set sh=/bin/sh | set sh+=', 'set sh=/bin/sh | set sh-=']
cases = [(command, 'shell') for command in cases]
cases += [(command, 'shellcmdflag') for command in [
    'set shcf=-ec', r'set shcf=-c\ -e', 'set shcf=',
    'set shcf=-ec | set shcf&', 'set shcf=-ec | set shcf?',
    'set shcf=-c | set shcf+=e', 'set shcf=-c | set shcf^=x',
    'set shcf=-ec | set shcf-=e',
]]
for name, alias in [('shellquote', 'shq'), ('shellxquote', 'sxq'), ('shellxescape', 'sxe')]:
    cases += [(command, name) for command in [
        'set ' + alias + "='", 'set ' + alias + '=(',
        'set ' + alias + '=x | set ' + alias + '?',
        'set ' + alias + '=x | set ' + alias + '&',
        'set ' + alias + '=a | set ' + alias + '+=b',
        'set ' + alias + '=ab | set ' + alias + '-=a',
    ]]
cases += [(command, 'shell') for command in [r'set sh=\ ', r'set sh=\ /bin/sh', r'set sh= | set sh^=\ ']]
with tempfile.TemporaryDirectory(prefix='rust-vim-shell-options-') as directory:
    root = Path(directory)
    for command, name in cases:
        script = ("let v:errmsg=''\nredir => output\nsilent! execute " + json.dumps(command)
                  + "\nredir END\ncall writefile([json_encode([&" + name + ", v:errmsg != '', output])], 'state')\nqa!\n")
        (root / 'commands.vim').write_text(script)
        subprocess.run(['vim', '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-es', '-S', 'commands.vim'], cwd=root,
                       text=True, env=os.environ, timeout=10)
        value, failed, message = json.loads((root / 'state').read_text())
        expected = [list(value.encode()), bool(failed), None if failed or not message else message.strip('\n')]
        actual = json.loads(subprocess.check_output([driver, command, name], text=True, timeout=10))
        assert actual == expected, (command, expected, actual)
print(f'Shell options: {len(cases)} values/query/error states matched Vim 8.2')
