#!/usr/bin/env python3
"""通常globの実パス列挙をVimと比較する。"""
import json
from pathlib import Path
import subprocess
import tempfile

assert subprocess.check_output(['vim', '--version'], text=True).startswith('VIM - Vi IMproved 8.2 ')
with tempfile.TemporaryDirectory(prefix='rust-vim-glob-paths-') as directory:
    root = Path(directory)
    (root / 'dir/sub').mkdir(parents=True)
    for name in ['dir/a.rs', 'dir/b.rs', 'dir/日.rs', 'dir/.hidden', 'dir/sub/c.rs', 'literal*']:
        (root / name).touch()
    (root / 'link').symlink_to('dir', target_is_directory=True)
    (root / 'broken').symlink_to('missing')
    patterns = ['', '*', '?', 'dir/*', 'dir/*.rs', 'dir/*/', 'dir/*/*.rs', 'dir/.*', 'dir/.',
                './dir/*.rs', 'dir//*.rs', 'dir/sub/../*.rs', 'missing/*', 'dir/a.rs', 'missing',
                'link/*.rs', 'broken', 'broken/', r'literal\*', 'dir/[ab].rs', 'dir/[^a]*']
    patterns += ['dir/[[:alpha:]].rs', 'dir/[^[:digit:]]*.rs', 'dir/[[:print:]].rs']
    patterns += [directory + '/' + pattern for pattern in patterns[1:]]
    script = ('let out=[]\nfor p in ' + json.dumps(patterns, ensure_ascii=False)
              + "\ncall add(out,glob(p,0,1))\nendfor\ncall writefile([json_encode(out)],'result')\nqa!\n")
    subprocess.run(['vim', '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-es'], cwd=directory, input=script, text=True, check=True, timeout=10)
    expected = json.loads((root / 'result').read_text())
    (root / 'result').unlink()
    actual = json.loads(subprocess.check_output(['target/debug/examples/glob-path-driver', directory, *patterns], text=True))
    assert len(actual) == len(expected) == len(patterns)
    for pattern, native, rust in zip(patterns, expected, actual):
        assert [p.encode() for p in native] == [bytes(p) for p in rust], (pattern, native, rust)
print(f'Glob path expansion: {len(patterns)} path lists matched Vim 8.2')
