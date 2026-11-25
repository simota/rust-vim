#!/usr/bin/env python3
"""空の shell での診断、Enter待ち、Ex継続を固定Vimと比較する。"""
import importlib.util
import json
import os
from pathlib import Path
import tempfile


spec = importlib.util.spec_from_file_location(
    'observer', Path(__file__).with_name('pty-global-read-report.py'))
observer = importlib.util.module_from_spec(spec)
spec.loader.exec_module(observer)
observer.OTHER = b'other\n'
output = Path(os.environ.get('RV_EMPTY_SHELL_OBSERVATIONS',
                             observer.ROOT / 'target/empty-shell-pty.json'))
text = b'first\nsecond\nthird\n'
diagnostic = "E91: 'shell' option is empty"
prompt = 'Press ENTER or type command to continue'
cases = [
    ('plain', b'', b'', b'\r'),
    ('silent', b'silent ', b'', b'\r'),
    ('silent-bang', b'silent! ', b'', b'\r'),
    ('plain-continuation', b'', b'\x16\nset nu', b'\r'),
    ('silent-continuation', b'silent ', b'\x16\nset nu', b'\r'),
    ('silent-bang-continuation', b'silent! ', b'\x16\nset nu', b'\r'),
    ('replayed-edit', b'silent ', b'', b'x'),
]


results = []
output.parent.mkdir(parents=True, exist_ok=True)
with tempfile.TemporaryDirectory(prefix='rv-empty-shell-pty-') as directory:
    root = Path(directory)
    for name, modifier, tail, key in cases:
        case = (name, text, b':set sh= shcf=/bin/sh\\ -c\r',
                b':' + modifier + b'!printf ran > attempted' + tail + b'\r', False)
        record = {'name': name}
        for label, native in [('native', True), ('rust', False)]:
            result = observer.observe(case, b'', native, following=[b':set nu?\r'], cwd=root,
                                      disable_viminfo=True, acknowledgement=key)
            record[label] = {
                k: result[k] for k in ('post', 'acknowledged', 'following', 'source', 'saved',
                                       'exit', 'restored')
            }
            record[label]['side_effect'] = (root / 'attempted').exists()
            (root / 'attempted').unlink(missing_ok=True)
        results.append(record)
        output.write_text(json.dumps(results, ensure_ascii=False))
        native = record['native']
        assert (diagnostic in native['post']['rows']) == (modifier != b'silent! '), record
        assert (prompt in native['post']['rows']) == (modifier != b'silent! '), record
        assert native['following'][0]['screen']['rows'][-1].strip() == (
            'number' if modifier == b'silent! ' and tail else 'nonumber'), record
        assert native['source'] == list(text), record
        assert native['saved'] == list(text[1:] if key == b'x' else text), record
        assert native['exit'] == 0 and native['restored'] and not native['side_effect'], record
        print(name, [key for key in native if native[key] != record['rust'][key]], flush=True)

assert all(record['native'] == record['rust'] for record in results)
print(f'Empty interactive shell matched in {len(results)} PTY cases.')
