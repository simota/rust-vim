#!/usr/bin/env python3
"""Compare shortmess search warnings and recording labels with Vim 8.2."""
import importlib.util
import json
import os
from pathlib import Path

spec = importlib.util.spec_from_file_location('report', Path(__file__).with_name('pty-global-read-report.py'))
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.OTHER = b'unused\n'
output = Path(os.environ.get('RV_SHORTMESS_INPUT_OBSERVATIONS', 'target/shortmess-input-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)
body = b'alpha\nbeta\nalpha\n'
inserted = b'XXalpha\nbeta\nalpha\n'
timeout = b':set ttimeout ttimeoutlen=20\r'
cases = [
    ('forward', b':set shm+=s\rG', b'/beta\r', [b'n', b'N'], ['/beta', '/beta', '?beta'], body),
    ('backward', b':set shm+=s\r', b'?beta\r', [b'n', b'N'], ['?beta', '?beta', '/beta'], body),
    ('repeat', b':set shm+=s\r/beta\r', b'n', [b'N', b'n'], ['/beta', '?beta', '/beta'], body),
    ('address', b':set shm+=s\rG', b':/beta/\r', [b'j'], [':/beta/', ':/beta/'], body),
    ('warning', b':set shm-=s\rG', b'/beta\r', [], ['search hit BOTTOM, continuing at TOP'], body),
    ('macro', timeout + b':set shm+=q\r', b'qa', [b'iX', b'\x1b', b'q', b'@a'],
     ['recording', '-- INSERT --recording', 'recording', '', ''], inserted),
    ('macro-nosmd', timeout + b':set nosmd shm+=q\r', b'qa', [b'iX', b'\x1b', b'q', b'@a'],
     ['recording', 'recording', 'recording', '', ''], inserted),
    ('macro-ruler', timeout + b':set ru shm+=q\r', b'qa', [b'iX', b'\x1b', b'q', b'@a'],
     ['recording', '-- INSERT --recording', 'recording', '', ''], inserted),
    ('macro-default', timeout + b':set shm+=q\r:set shm-=q\r', b'qa', [b'iX', b'\x1b', b'q', b'@a'],
     ['recording @a', '-- INSERT --recording @a', 'recording @a', '', ''], inserted),
]
results = []
for label, prelude, keys, following, footers, expected in cases:
    case = (label, body, prelude, keys, False)
    native, rust = [report.observe(case, b'', side, disable_viminfo=True, following=following)
                    for side in (True, False)]
    frames = [native['post']] + [phase['screen'] for phase in native['following']]
    assert [frame['rows'][-1][:62].rstrip() for frame in frames] == footers, (label, frames)
    assert bytes(native['saved']) == expected and bytes(native['source']) == body
    fields = ('post', 'acknowledged', 'following', 'saved', 'source', 'exit', 'restored')
    differences = [key for key in fields if native[key] != rust[key]]
    results.append({'label': label, 'native': native, 'rust': rust, 'differences': differences})
    output.write_text(json.dumps(results, ensure_ascii=False))
    print(label, differences, flush=True)
assert len(results) == len(cases) and not any(row['differences'] for row in results)
