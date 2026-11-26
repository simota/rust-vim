#!/usr/bin/env python3
"""Compare shortmess options and file report formatting with Vim 8.2."""
import importlib.util
import json
import os
from pathlib import Path
import tempfile

spec = importlib.util.spec_from_file_location('report', Path(__file__).with_name('pty-global-read-report.py'))
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.OTHER = b'unused\n'
output = Path(os.environ.get('RV_SHORTMESS_OBSERVATIONS', 'target/shortmess-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)
original = b'alpha\n'
long_name = b'prefix-12345678901234.txt'
# Each case has an independent expected report or option value.
cases = [
    ('default', b'', b':set shm?', 'shortmess=filnxtToOS', original),
    ('deduplicate', b':set shm=llttllii\r:set shm+=i\r', b':set shm?', 'shortmess=tli', original),
    ('invalid', b':set shm=al\r:silent! set shm=Z\r', b':set shm?', 'shortmess=al', original),
    ('vi-reset', b':set shm&vi\r', b':set shm?', 'shortmess=S', original),
    ('vim-reset', b':set shm&vi\r:set shm&vim\r', b':set shm?', 'shortmess=filnxtToOS', original),
    ('global', b':setlocal shm=a\r', b':setglobal shm?', 'shortmess=a', original),
    ('startup-long', b'', b'', '"<root>/source" 1 line, 6 bytes', original),
    ('edit-long', b':set shm=\r', b':e incomplete', '"incomplete" [Incomplete last line] 1 line, 1 byte', b'x'),
    ('edit-aggregate', b':set shm=a\r', b':e incomplete', '"incomplete" [noeol] 1L, 1B', b'x'),
    ('edit-readonly', b':set shm=ral\r', b':e incomplete', '"incomplete" [RO][noeol] 1L, 1B', b'x'),
    ('edit-dos', b':set shm=\r', b':e dos', '"dos" [dos format] 2 lines, 6 bytes', b'a\r\nb\r\n'),
    ('edit-new', b':set shm=\r', b':e missing', '"missing" [New File]', b''),
    ('read-long', b':set shm=\r', b':r one', '"one" 1 line, 2 bytes', b'alpha\nz\n'),
    ('write-long', b':set shm=\r', b':w created', '"created" [New File] 1 line, 6 bytes written', original),
    ('write-short', b':set shm=aw\r', b':w created', '"created" [New] 1L, 6B [w]', original),
    ('write-omit', b':set shm=aW\r', b':w created', '"created" [New] 1L, 6B', original),
    ('append-short', b':set shm=aw\r', b':w >> sink', '"sink" 1L, 6B [a]', original),
    ('startup-fileinfo-hidden', b'', b'', '', original),
    ('startup-fileinfo-insert', b'', b'', '', b'Z\n'),
    ('startup-fileinfo-open', b'', b'', '', b'alpha\nZ\n'),
    ('startup-fileinfo-substitute', b'', b'', '', b'Y\n'),
    ('fileinfo-edit', b':set shm+=F\r', b':e one', ':e one', b'z\n'),
    ('fileinfo-new', b':set shm+=F\r', b':e missing', ':e missing', b''),
    ('fileinfo-reload', b':set shm+=F\rx', b':e!', ':e!', original),
    ('fileinfo-restore', b':set shm+=F\r:set shm-=F\r', b':e one', '"one" 1L, 2B', b'z\n'),
    ('fileinfo-read', b':set shm+=F\r', b':r one', '"one" 1L, 2B', b'alpha\nz\n'),
    ('fileinfo-write', b':set shm+=F\r', b':w created', '"created" [New] 1L, 6B written', original),
    ('fileinfo-unsaved', b':set shm+=F\rx', b':e one',
     'E37: No write since last change (add ! to override)', b'lpha\n'),
    ('fileinfo-glob', b':set shm+=F\r', b':e prefix-*.txt', ':e prefix-*.txt', b'z\n'),
    ('fileinfo-wrapped', b':set shm+=F\r', b':e ' + long_name, '', b'z\n'),
]
fileinfo_startup_commands = {
    'startup-fileinfo-hidden': (b'', 0, 'alpha'),
    'startup-fileinfo-insert': (b'normal! iZ\n', 0, 'Z'),
    'startup-fileinfo-open': (b'normal! oZ\n', 1, 'Z'),
    'startup-fileinfo-substitute': (b'normal! iZ\ns/Z/Y/\n', 0, 'Y'),
}
loaded_body = {
    'edit-long': (0, 'x'),
    'edit-aggregate': (0, 'x'),
    'edit-readonly': (0, 'x'),
    'edit-dos': (0, 'a'),
    'edit-new': (0, ''),
    'fileinfo-edit': (0, 'z'),
    'fileinfo-restore': (0, 'z'),
    'fileinfo-new': (0, ''),
    'fileinfo-reload': (0, 'alpha'),
    'fileinfo-read': (1, 'z'),
    'fileinfo-glob': (0, 'z'),
    'fileinfo-wrapped': (0, 'z'),
}
width_cases = {
    'width-edit-middle-40': (40, b'T', b'e', '"prefix-12345678901234.txt" 1L, 6B'),
    'width-read-middle-40': (40, b'T', b'r', '"prefix-12345678901234.txt" 1L, 6B'),
    'width-write-middle-40': (40, b'T', b'w!', '"prefix-12345678901234.txt" 1L, 6B written'),
    'width-edit-start-24': (24, b't', b'e', '<x-12345678901234.txt" 1L, 6B'),
    'width-read-start-24': (24, b't', b'r', '<x-12345678901234.txt" 1L, 6B'),
    'width-write-start-24': (24, b't', b'w!', '<78901234.txt" 1L, 6B written'),
    'width-read-start-interrupt-20': (20, b't', b'r', '<78901234.txt" 1L, 6B'),
    'width-read-start-interrupt-24': (24, b't', b'r', '<x-12345678901234.txt" 1L, 6B'),
    'width-edit-none-24': (24, b'', b'e', '"prefix-12345678901234.txt" 1L, 6B'),
    'width-read-none-24': (24, b'', b'r', '"prefix-12345678901234.txt" 1L, 6B'),
    'width-write-none-24': (24, b'', b'w!', '"prefix-12345678901234.txt" 1L, 6B written'),
    'width-edit-none-40': (40, b'', b'e', '"prefix-12345678901234.txt" 1L, 6B'),
}
prompt = 'Press ENTER or type command to continue'
for label, (columns, flags, command, _) in width_cases.items():
    cases.append((label, b':set ruler shm=filnx' + flags + b'oOS\r', b':' + command + b' ' + long_name,
                  prompt[(len(prompt) - 1) // columns * columns:],
                  original * 2 if command == b'r' else original))


def file_report_ready(screen):
    rows = screen['rows']
    return 'PressENTERortypecommandtocontinue' in ''.join(rows).replace(' ', '') or rows[-1].startswith(('<', '...'))


def saved_report_ready(screen):
    footer = screen['rows'][-1]
    return 'L,' in footer or ' line,' in footer


results = []
for label, prelude, command, footer, expected in cases:
    width_case = width_cases.get(label)
    columns = width_case[0] if width_case else 24 if label == 'fileinfo-wrapped' else 160
    following = [b'\x03', b'\r', b'\x0c'] if '-interrupt-' in label else [b'\x0c']
    ready = None
    if width_case:
        ready = file_report_ready
    elif label.startswith(('write-', 'append-')) or label == 'fileinfo-write':
        ready = saved_report_ready
    elif label in loaded_body:
        row, text = loaded_body[label]
        ready = lambda screen: screen['rows'][row] == text
    sides = []
    for native in (True, False):
        with tempfile.TemporaryDirectory(prefix='rv-shortmess-') as directory:
            root = Path(directory)
            (root / 'incomplete').write_bytes(b'x')
            if label == 'edit-readonly':
                (root / 'incomplete').chmod(0o444)
            (root / 'dos').write_bytes(b'a\r\nb\r\n')
            (root / 'one').write_bytes(b'z\n')
            (root / 'sink').write_bytes(b'prefix')
            if width_case:
                (root / os.fsdecode(long_name)).write_bytes(original)
            elif label in ('fileinfo-glob', 'fileinfo-wrapped'):
                (root / os.fsdecode(long_name)).write_bytes(b'z\n')
            config = None
            startup_ready = None
            if label.startswith('startup-'):
                config = root / 'vimrc'
                if label in fileinfo_startup_commands:
                    command_tail, startup_row, startup_text = fileinfo_startup_commands[label]
                    config.write_bytes(b'set shm+=F\n' + command_tail)
                    startup_ready = lambda screen: screen['rows'][startup_row] == startup_text
                else:
                    config.write_bytes(b'set shm=\n')
            observation = report.observe((label, original, prelude, command + b'\r' if command else b'', False),
                                         b'', native, following=following, cwd=root,
                                         initial_size=(24, columns), disable_viminfo=True,
                                         ready=ready,
                                         startup_config=config,
                                         startup_ready=startup_ready,
                                         cleanup=b':set binary\r' if command.endswith(b'incomplete') else b'')
            observation['created'] = list((root / 'created').read_bytes()) if (root / 'created').exists() else None
            observation['sink'] = list((root / 'sink').read_bytes())
            if width_case:
                assert (root / os.fsdecode(long_name)).read_bytes() == original
            sides.append(observation)
    native, rust = sides
    assert native['post']['rows'][-1].strip() == footer, (label, native['post'])
    if width_case:
        rows = native['post']['rows']
        prompt_rows = (len(prompt) + width_case[0] - 1) // width_case[0]
        expected_report = width_case[3]
        message_rows = (len(expected_report) + width_case[0] - 1) // width_case[0]
        expected_rows = [expected_report[i:i + width_case[0]].rstrip() for i in range(0, len(expected_report), width_case[0])]
        assert rows[-prompt_rows - message_rows:-prompt_rows] == expected_rows, (label, rows)
    assert bytes(native['saved']) == expected, (label, native['saved'])
    assert bytes(native['source']) == original and native['exit'] == 0 and native['restored']
    if label.startswith('write-') or label == 'fileinfo-write':
        assert bytes(native['created']) == original
    if label.startswith('append-'):
        assert bytes(native['sink']) == b'prefix' + original
    fields = ('post', 'acknowledged', 'following', 'source', 'saved', 'created', 'sink', 'exit', 'restored')
    differences = [key for key in fields if native[key] != rust[key]]
    results.append({'label': label, 'native': native, 'rust': rust, 'differences': differences})
    output.write_text(json.dumps(results, ensure_ascii=False))
    print(label, differences, flush=True)
assert len(results) == len(cases) and not any(row['differences'] for row in results)
