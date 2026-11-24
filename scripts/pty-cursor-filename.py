#!/usr/bin/env python3
"""Compare cursor filename expansion in ordinary Ex commands."""
import importlib.util
import json
import os
from pathlib import Path
import tempfile

spec = importlib.util.spec_from_file_location('observe', Path(__file__).with_name('pty-global-read-report.py'))
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.OTHER = b'unused\n'
target = b'TARGET\n'
files = {
    'target.txt': target,
    'folder/one.txt': b'ONE\n',
    'folder/two.txt': b'TWO\n',
    'one.txt': b'BASE\n',
    'word\\ space.txt': b'ESCAPED SPACE\n',
    '@target.txt': b'AT\n',
    'file[1].txt': b'BRACKETS\n',
    'file1.txt': b'GLOB\n',
    'prefix#%': b'NOT RESCANNED\n',
    'é.txt': b'NONASCII\n',
    'target:r.txt': b'COLON\n',
    'target<.txt': b'LESS\n',
    '<cfile>': b'LITERAL\n',
    '<cexpr>': b'LITERAL EXPR\n',
    '<anything>': b'UNKNOWN\n',
    os.fsdecode(b'raw.\xed\xa0\x80.txt'): b'SURROGATE NAME\n',
    os.fsdecode(b'raw.\xc1\xad.dat'): b'OVERLONG NAME\n',
}
cases = [
    ('cfile', b'target.txt\n', b'', b'e <cfile>', target),
    ('cfile-head', b'folder/one.txt\n', b'', b'e <cfile>:h/two.txt', b'TWO\n'),
    ('cfile-tail', b'folder/one.txt\n', b'', b'e <cfile>:t', b'BASE\n'),
    ('cfile-root', b'target.txt.\n', b'', b'e <cfile>:r.txt', target),
    ('cfile-legacy-root', b'target.txt\n', b'', b'e <cfile><.txt', target),
    ('cfile-absolute', b'target.txt\n', b'', b'e <cfile>:p', target),
    ('cfile-left', b'(target.txt)\n', b'7l', b'e <cfile>', target),
    ('cfile-escaped-space', b'word\\ space.txt\n', b'', b'e <cfile>', b'ESCAPED SPACE\n'),
    ('cfile-custom', b'@target.txt\n', b':set isfname+=@-@\r', b'e <cfile>', b'AT\n'),
    ('cfile-special', b'file[1].txt\n', b':set isfname+=91,93\r', b'e <cfile>', b'BRACKETS\n'),
    ('cfile-nothing', b'( )\n', b'', b'e <cfile>|set number', b'( )\n'),
    ('cfile-utf8', 'é.txt\n'.encode(), b'', b'e <cfile>', b'NONASCII\n'),
    ('cword', b'(target.txt)\n', b'', b'e <cword>.txt', target),
    ('cword-suffix', b'target\n', b'', b'e <cword>:r.txt', b'COLON\n'),
    ('cWORD', b'file[1].txt\n', b'', b'e <cWORD>', b'BRACKETS\n'),
    ('cword-nothing', b'a\n   \n', b'j', b'r <cword>|set number', b'a\n   \n'),
    ('cWORD-nothing', b'a\n   \n', b'j', b'r <cWORD>|set number', b'a\n   \n'),
    ('cword-less-tail', b'target\n', b'', b'e <cword><.txt', b'LESS\n'),
    ('quoted-cfile', b'target.txt\n', b'', b'e \\<cfile>', b'LITERAL\n'),
    ('unknown-token', b'target.txt\n', b'', b'e <anything>', b'UNKNOWN\n'),
    ('insert-not-rescanned', b'prefix#%\n', b'', b'e <cfile>', b'NOT RESCANNED\n'),
    ('read', b'target.txt\n', b'', b'r <cfile>', b'target.txt\nTARGET\n'),
    ('write', b'new.txt\n', b'', b'w <cfile>', b'new.txt\n'),
    ('empty-legacy-root', b'.hidden\n', b'', b'e <cfile><.txt', b'.hidden\n'),
    ('empty-extension', b'target\n', b'', b'r <cfile>:e.txt', b'target\n'),
    ('cexpr', b'target.txt\n', b'8l', b'e <cexpr>', target),
    ('cexpr-suffix', b'target\n', b'', b'e <cexpr>:r.txt', b'COLON\n'),
    ('cexpr-less-tail', b'target\n', b'', b'e <cexpr><.txt', b'LESS\n'),
    ('cexpr-read', b'target.txt\n', b'8l', b'r <cexpr>', b'target.txt\nTARGET\n'),
    ('cexpr-nothing', b'a\n   \n', b'j', b'r <cexpr>|set number', b'a\n   \n'),
    ('quoted-cexpr', b'target.txt\n', b'8l', b'e \\<cexpr>', b'LITERAL EXPR\n'),
    ('cfile-raw-edit', b'raw.\xed\xa0\x80.txt\n', b'', b'e <cfile>', b'SURROGATE NAME\n'),
    ('cfile-raw-read', b'raw.\xc1\xad.txt\n', b'', b'r <cfile>:r.dat',
     b'raw.\xc1\xad.txt\nOVERLONG NAME\n'),
]
output = Path(os.environ.get('RV_CURSOR_FILENAME_PTY', 'target/cursor-filename-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)
rows = []
for label, body, prelude, command, saved in cases:
    item = {'name': label}
    for side, native in [('native', True), ('rust', False)]:
        with tempfile.TemporaryDirectory(prefix='rv-cursor-file-') as directory:
            root = Path(directory)
            for name, content in files.items():
                path = root / name
                path.parent.mkdir(exist_ok=True)
                path.write_bytes(content)
            case = (label, body, prelude, b':' + command + b'\r', False)
            # The helper normally waits for the raw first line. Unicode characters
            # can be sent in a separate cursor-addressed span.
            if label.startswith('cfile-raw-'):
                startup = lambda screen: screen['rows'][0].startswith('raw.')
                configuration = root / 'settings.vim'
                configuration.write_text('set fileencodings=utf-8\n')
            else:
                startup = lambda screen: screen['rows'][0] == body.split(b'\n', 1)[0].decode()
                configuration = None
            ready = None
            if label == 'cfile-raw-edit':
                ready = lambda screen: screen['rows'][0] == 'SURROGATE NAME'
            observed = report.observe(case, b'', native, cwd=root, startup_ready=startup,
                                      startup_config=configuration, ready=ready)
            for stage in ('post', 'acknowledged'):
                observed[stage]['rows'] = [line.replace(directory, '<cwd>') for line in observed[stage]['rows']]
            observed['files'] = {str(path.relative_to(root)): list(path.read_bytes())
                                 for path in root.rglob('*') if path.is_file()}
            item[side] = observed
            assert bytes(observed['source']) == body and observed['exit'] == 0 and observed['restored'], label
    keys = ('post', 'acknowledged', 'source', 'saved', 'exit', 'restored', 'files')
    item['differences'] = [key for key in keys if item['native'][key] != item['rust'][key]]
    item['saved_as_expected'] = all(bytes(item[side]['saved']) == saved for side in ('native', 'rust'))
    rows.append(item)
    output.write_text(json.dumps(rows))
    print(label, item['differences'], item['saved_as_expected'], flush=True)

assert len(rows) == 33
assert not any(row['differences'] or not row['saved_as_expected'] for row in rows)
