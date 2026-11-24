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
]
results = []
for label, prelude, command, footer, expected in cases:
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
            config = None
            if label.startswith('startup-'):
                config = root / 'vimrc'
                config.write_bytes(b'set shm=\n')
            observation = report.observe((label, original, prelude, command + b'\r' if command else b'', False),
                                         b'', native, following=[b'\x0c'], cwd=root,
                                         initial_size=(24, 160), disable_viminfo=True,
                                         startup_config=config,
                                         cleanup=b':set binary\r' if command.endswith(b'incomplete') else b'')
            observation['created'] = list((root / 'created').read_bytes()) if (root / 'created').exists() else None
            observation['sink'] = list((root / 'sink').read_bytes())
            sides.append(observation)
    native, rust = sides
    assert native['post']['rows'][-1].strip() == footer, (label, native['post'])
    assert bytes(native['saved']) == expected, (label, native['saved'])
    assert bytes(native['source']) == original and native['exit'] == 0 and native['restored']
    if label.startswith('write-'):
        assert bytes(native['created']) == original
    if label.startswith('append-'):
        assert bytes(native['sink']) == b'prefix' + original
    fields = ('post', 'acknowledged', 'following', 'source', 'saved', 'created', 'sink', 'exit', 'restored')
    differences = [key for key in fields if native[key] != rust[key]]
    results.append({'label': label, 'native': native, 'rust': rust, 'differences': differences})
    output.write_text(json.dumps(results, ensure_ascii=False))
    print(label, differences, flush=True)
assert len(results) == len(cases) and not any(row['differences'] for row in results)
