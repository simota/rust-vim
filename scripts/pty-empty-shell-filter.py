#!/usr/bin/env python3
"""空の shell によるフィルターの画面と保存結果を固定Vimと照合する。"""
import importlib.util
import itertools
import json
import os
from pathlib import Path
import re
import tempfile


spec = importlib.util.spec_from_file_location(
    'observer', Path(__file__).with_name('pty-global-read-report.py'))
observer = importlib.util.module_from_spec(spec)
spec.loader.exec_module(observer)
observer.OTHER = b'other\n'
output = Path(os.environ.get('RV_EMPTY_SHELL_FILTER_PTY_OBSERVATIONS',
                             observer.ROOT / 'target/empty-shell-filter-pty.json'))
body = b'first\nsecond\nthird\n'
diagnostic = "E91: 'shell' option is empty"
prompt = 'Press ENTER or type command to continue'
tempname = re.compile(r'/tmp/(?:v\w{6}/\d+|rust-vim-filter-\w{6}/output)')
commands = {
    'read': b'2r !printf ran > attempted',
    'write': b'2w !cat > attempted',
    'replace': b'2!cat > attempted',
    'replace-all': b'%!cat > attempted',
}
cases = list(itertools.product(commands, (True, False), (b'', b'silent ', b'silent! '), (b'',)))
cases += list(itertools.product(commands, (True, False), (b'silent! ',), (b'\x16\nset nu',)))
fields = ('post', 'acknowledged', 'following', 'source', 'saved', 'exit', 'restored')


def completed(screen, errors_shown, tail):
    rows = screen['rows']
    if errors_shown:
        return diagnostic in rows and prompt in rows
    if rows[-1] or screen['cursor'][1] == len(rows) - 1:
        return False
    return not tail or rows[0].startswith('  1')


results = []
output.parent.mkdir(parents=True, exist_ok=True)
with tempfile.TemporaryDirectory(prefix='rv-empty-filter-pty-') as directory:
    root = Path(directory)
    for mode, temporary, modifier, tail in cases:
        name = [mode, temporary, modifier.decode().strip(), bool(tail)]
        setup = b':set sh= shcf=/bin/sh\\ -c' + (b'' if temporary else b' noshelltemp') + b'\rgg'
        case = (str(name), body, setup, b':' + modifier + commands[mode] + tail + b'\r', False)
        record = {'name': name}
        errors_shown = modifier != b'silent! '
        for label, native in [('native', True), ('rust', False)]:
            result = observer.observe(case, b'', native, following=[b':set nu?\r'], cwd=root,
                                      ready=lambda screen: completed(screen, errors_shown, tail),
                                      disable_viminfo=True)
            for phase in (result['post'], result['acknowledged'], result['following'][0]['screen']):
                phase['rows'] = [tempname.sub('<filter output>', row) for row in phase['rows']]
            record[label] = {key: result[key] for key in fields}
            record[label]['side_effect'] = (root / 'attempted').exists()
            (root / 'attempted').unlink(missing_ok=True)
        results.append(record)
        output.write_text(json.dumps(results, ensure_ascii=False))
        expected = record['native']
        assert (diagnostic in expected['post']['rows']) == errors_shown, record
        assert (prompt in expected['post']['rows']) == errors_shown, record
        assert ("E485: Can't read file <filter output>" in expected['post']['rows']) == (
            errors_shown and temporary and mode != 'write'), record
        assert expected['following'][0]['screen']['rows'][-1].strip() == (
            'number' if tail else 'nonumber'), record
        saved = body if temporary else {'replace': b'first\nthird\n', 'replace-all': b''}.get(mode, body)
        assert expected['source'] == list(body) and expected['saved'] == list(saved), record
        assert not expected['side_effect'] and expected['exit'] == 0 and expected['restored'], record
        print(name, [key for key in expected if expected[key] != record['rust'][key]], flush=True)

assert len(results) == 32 and all(record['native'] == record['rust'] for record in results)
