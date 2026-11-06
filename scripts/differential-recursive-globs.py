#!/usr/bin/env python3
"""再帰globの候補・重複・区切り・リンクの扱いをVim 8.2と照合する。"""
import json
from pathlib import Path
import subprocess
import tempfile

assert subprocess.check_output(['vim', '--version'], text=True).startswith('VIM - Vi IMproved 8.2 ')
driver = str(Path('target/debug/examples/glob-path-driver').resolve())


def compare(root, patterns):
    script = ('let out=[]\nfor p in ' + json.dumps(patterns, ensure_ascii=False)
              + "\ncall add(out,glob(p,0,1))\nendfor\ncall writefile([json_encode(out)],'result')\nqa!\n")
    subprocess.run(['vim', '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-es'], cwd=root,
                   input=script, text=True, check=True, timeout=10)
    expected = json.loads((root / 'result').read_text())
    (root / 'result').unlink()
    actual = json.loads(subprocess.check_output([driver, str(root), *patterns], text=True, timeout=10))
    assert len(actual) == len(expected) == len(patterns)
    for pattern, native, rust in zip(patterns, expected, actual):
        assert [p.encode() for p in native] == [bytes(p) for p in rust], (pattern, native, rust)
    return len(patterns)


with tempfile.TemporaryDirectory(prefix='rust-vim-recursive-') as directory:
    root = Path(directory)
    for name in ['dir/sub/deep', 'foo/sub', 'top', 'dir/.hide']:
        (root / name).mkdir(parents=True)
    for name in ['root.rs', 'dir/a.rs', 'dir/sub/b.rs', 'dir/sub/deep/c.rs',
                 'foo/x', 'foo/sub/y', 'dir/.hide/hidden.rs']:
        (root / name).touch()
    (root / 'alias').symlink_to('dir', target_is_directory=True)
    (root / 'broken').symlink_to('missing')
    patterns = ['**', '**/', '**/*.rs', 'dir/**', 'dir/**/', 'dir/**/b.rs', '**/**/b.rs',
                '**//b.rs', './**/*.rs', 'dir/**/../a.rs', 'dir/**2', 'dir/**2/*',
                'dir/s**', 'dir/s**/*.rs', '**foo', 'f**/y', 'f**/*', 'dir/***/b.rs',
                r'dir/\**', 'dir/**/.hide/*', 'dir/**/.*', 'dir/**//*.rs', '**//',
                'dir/**//', '**/./b.rs', '**/missing*', 'dir/**/**/c.rs', '**/[^a]*.rs']
    patterns += [directory + '/' + pattern for pattern in patterns]
    count = compare(root, patterns)
with tempfile.TemporaryDirectory(prefix='rust-vim-recursive-loop-') as directory:
    root = Path(directory)
    (root / 'leaf').touch()
    (root / 'again').symlink_to('.', target_is_directory=True)
    count += compare(root, ['**', '**/', '**/leaf', 'again/**/leaf'])
with tempfile.TemporaryDirectory(prefix='rust-vim-recursive-depth-') as directory:
    root = Path(directory)
    current = root
    (root / 'leaf').touch()
    for depth in range(1, 105):
        current = current / 'd'
        current.mkdir()
        if depth in [100, 101, 102, 104]:
            (current / 'leaf').touch()
    count += compare(root, ['**/leaf', '**/', 'd/**/leaf', '**/d/leaf'])
print(f'Recursive glob expansion: {count} path lists including duplicates and symlink loops matched Vim 8.2')
