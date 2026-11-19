#!/usr/bin/env python3
"""Compare ordinary, range, and global :print message bytes with Vim."""
from pathlib import Path
from itertools import product
import hashlib
import json
import os
import shutil
import subprocess
import tempfile

root = Path(__file__).resolve().parents[1]
vim = Path(os.environ.get('RV_REFERENCE_VIM') or shutil.which('vim')).resolve()
driver = root / 'target/debug/examples/ex-driver'
output_path = Path(os.environ.get('RV_RAW_PRINT_OBSERVATIONS', root / 'target/raw-print.json'))
fixtures = {
    'ascii': b'  first\n second\nthird\n',
    'tabs': b'\tfirst\nleft\tright\nx\n',
    'utf8': '日本漢字\ne\u0301_次\n終\n'.encode(),
    'raw-high': b'A\xffB\n\x80end\nlast\n',
    'raw-combining': b'A\x80\xcc\x81B\n\xff\xcc\x81\tend\nlast\n',
    'controls': b'ab\x00cd\n\x01\x1b\x7f\nlast\n',
    'c1-unicode': 'ab\u0085cd\n\u0080_\u009f\nlast\n'.encode(),
    'raw-mix': b'\t\xc3\xbf\xff\tX\n\xe2\x82end\nlast\n',
    'overlong-ascii': b'A\xc0\xaaB\n\xc1\x89end\nlast\n',
    'wide-boundary': ('x' * 79 + '日x\n' + 'a' * 80 + '\nlast\n').encode(),
}
commands = ['p', '2p', '%p', 'g/^/p', '1,2print']
probe = r"""
set nofixeol
edit ++bin body
call cursor(1,1)
let result=execute(readfile('cmds')[0])
let bytes=empty(result) ? [] : map(range(strlen(result)), 'char2nr(strpart(result, v:val, 1), 1)')
let content=join(getline(1,'$'),"\n")
let original=empty(content) ? [] : map(range(strlen(content)), 'char2nr(strpart(content, v:val, 1), 1)')
call writefile([json_encode({'output':bytes,'cursor':getpos('.')[1:2],'body':original})],'state')
qa!
"""
paths = [vim, driver, Path(__file__)]
before = {str(path): hashlib.sha256(path.read_bytes()).hexdigest() for path in paths}
rows = []
with tempfile.TemporaryDirectory(prefix='rv-raw-print-') as name:
    case = Path(name)
    (case / 'probe').write_text(probe)
    for (profile, data), command in product(fixtures.items(), commands):
        (case / 'cmds').write_text(command + '\n')
        (case / 'body').write_bytes(data)
        subprocess.run(
            [str(vim), '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-es', '-S', 'probe'],
            cwd=case, stdin=subprocess.DEVNULL, capture_output=True, timeout=15, check=True,
        )
        native = json.loads((case / 'state').read_bytes())
        cmds = ['edit ++bin body', command]
        program = {
            'commands': [],
            'byte_commands': [list(item.encode()) for item in cmds],
            'byte_times': [1000] * len(cmds),
            'time_steps': {},
            'observe_native_text': True,
        }
        (case / 'program').write_text(json.dumps(program))
        result = subprocess.run(
            [str(driver), '', 'program', '--commands'],
            cwd=case, capture_output=True, timeout=15, check=True,
        )
        actual = json.loads(result.stdout)
        output = bytes(actual['byte_command_output'][-1])
        # Silent Ex redirection separates printed lines with a blank line.
        expected = bytes(native['output']).removeprefix(b'\n').removesuffix(b'\n')
        expected = expected.replace(b'\n\n', b'\n')
        rows.append({
            'profile': profile,
            'command': command,
            'native': native,
            'actual': {'output': list(output), 'cursor': actual['cursor']},
            'text_matched': output == expected,
            'cursor_matched': actual['cursor'] == native['cursor'],
        })
        assert (case / 'body').read_bytes() == data
assert before == {str(path): hashlib.sha256(path.read_bytes()).hexdigest() for path in paths}
output_path.parent.mkdir(parents=True, exist_ok=True)
output_path.write_text(json.dumps(rows, indent=2))
assert len(rows) == 50
differences = [row for row in rows if not row['text_matched'] or not row['cursor_matched']]
assert not differences, differences[:3]
print(f'Raw print: {len(rows)} message-byte and cursor states matched Vim')
