#!/usr/bin/env python3
"""Bool/Intの全値・照会・部分失敗をNative Vim 8.2と比較する。"""
import json
import os
from pathlib import Path
import subprocess
import tempfile

assert subprocess.check_output(['vim', '--version'], text=True).startswith('VIM - Vi IMproved 8.2 ')
driver = str(Path('target/debug/examples/shell-option-driver').resolve())
names = ['incsearch', 'hlsearch', 'ignorecase', 'smartcase', 'timeout', 'ttimeout', 'timeoutlen', 'ttimeoutlen']
cases = []
for name in ['incsearch', 'is', 'hlsearch', 'hls', 'ignorecase', 'ic', 'smartcase', 'scs', 'timeout', 'to', 'ttimeout']:
    for command in [name, 'no'+name, 'inv'+name, name+'!', 'no'+name+'!', 'inv'+name+'!',
                    name+'?', 'no'+name+'?', 'inv'+name+'?', name+'&', name+'&vi', name+'&vim',
                    name+'=1', name+'+=1', name+'=']:
        cases.append('set '+command)
    cases.append('set '+name+' | set inv'+name+' | set '+name+'?')
for name in ['timeoutlen', 'tm', 'ttimeoutlen', 'ttm']:
    for value in ['0', '8', '-2', '010', '08', '0x10', '0Xff', '0b10', '-0x10',
                  '+3', '', '3x', '1_2', '0b102', '9223372036854775808',
                  '18446744073709551616000000', '-9223372036854775809']:
        cases.append('set '+name+'='+value)
    for suffix in ['+=2', '^=2', '-=2', '+=-2', '^=-2', '-=-2', '?', '', '!', '&', '&vi', '&vim']:
        cases.append('set '+name+suffix)
    cases += ['set '+name+'=9223372036854775807 | set '+name+'+=1',
              'set '+name+'=-9223372036854775808 | set '+name+'-=1',
              'set no'+name+'?', 'set no'+name+'=3', 'set inv'+name]
cases += ['set ic tm=-2 noic', 'set ic tm=17 unknown=x', 'set ic tm=17 noic',
          'set ic? to? noic? invic?', 'set nosh?', 'set invsh?',
          'set sh=$RV_TYPED_SHELL ic tm=17 | set noic ttm=-3',
          'set ic tm=17 sh=$RV_TYPED_SHELL noic tm? ic?',
          'set noic&', 'set invic&vim']
os.environ['RV_TYPED_SHELL'] = '/bin/sh'
with tempfile.TemporaryDirectory(prefix='rust-vim-typed-options-') as directory:
    root = Path(directory)
    expression = '{' + ','.join(json.dumps(name)+': &'+name for name in names) + '}'
    for command in cases:
        script = ("let v:errmsg=''\nredir => output\nsilent! execute " + json.dumps(command)
                  + "\nredir END\ncall writefile([json_encode([" + expression + ", v:errmsg != '', output])], 'state')\nqa!\n")
        (root / 'commands.vim').write_text(script)
        subprocess.run(['vim', '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-es', '-S', 'commands.vim'],
                       cwd=root, env=os.environ, timeout=10)
        values, failed, message = json.loads((root / 'state').read_text())
        expected = [values, bool(failed), None if failed or not message else message.strip('\n')]
        actual = json.loads(subprocess.check_output([driver, command, 'typed'], text=True, timeout=10))
        assert actual == expected, (command, expected, actual)
print(f'Typed options: {len(cases)} complete value bags/query/error states matched Vim 8.2')
