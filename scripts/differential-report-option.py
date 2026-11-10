#!/usr/bin/env python3
"""reportのscope・負値fallback・数値操作をNative Vim 8.2と比較する。"""
import json
import os
from pathlib import Path
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
assert subprocess.check_output(['vim', '--version'], text=True).startswith('VIM - Vi IMproved 8.2 ')
driver = str(ROOT / 'target/debug/examples/shell-option-driver')
cases = ['set report' + suffix for suffix in [
    '?', '=0', '=1', '=2', '=3', '=10', '=010', '=0x10', '=0b10',
    '=-1', '=-9', '=9223372036854775807', '=9223372036854775808',
    '=-9223372036854775809', '+=2', '^=2', '-=2', '-=3', '+=-3',
    '&', '&vi', '&vim', '=+3', '=3x', '!', '=']]
cases += ['setlocal report=3', 'setglobal report=4',
          'set report=0 | set report?', 'set report=3 | setlocal report?',
          'set report=3 | setglobal report?',
          'set report=9223372036854775807 | set report+=1',
          'set report=-1 ic', 'set report=8 | set report&vim | set report?',
          'set report=8 | set report&vi | set report?']
rows = []
with tempfile.TemporaryDirectory(prefix='rv-report-option-') as directory:
    root = Path(directory)
    for command in cases:
        script = ("let v:errmsg=''\nredir => output\nsilent! execute " + json.dumps(command)
                  + "\nredir END\ncall writefile([json_encode([&report, v:errmsg != '', output])], 'state')\nqa!\n")
        (root / 'commands.vim').write_text(script)
        subprocess.run(['vim', '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-es', '-S', 'commands.vim'],
                       cwd=root, env=os.environ, timeout=10)
        value, failed, message = json.loads((root / 'state').read_text())
        expected = [value, bool(failed), None if failed or not message else message.strip('\n')]
        actual = json.loads(subprocess.check_output([driver, command, 'report'], text=True, timeout=10))
        rows.append({'command': command, 'native': expected, 'rust': actual})
        (ROOT / 'target/report-option-differential.json').write_text(json.dumps(rows))
        assert actual == expected, (command, expected, actual)
print(f'Report option: {len(cases)} value/query/error states matched Vim 8.2')
