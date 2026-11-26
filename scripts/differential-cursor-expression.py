#!/usr/bin/env python3
"""Exのカーソル下の名前・単語・式を固定Vimの引数と診断へ照合する。"""
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
VIM = shutil.which('vim')
assert subprocess.check_output([VIM, '--version'], text=True).startswith('VIM - Vi IMproved 8.2 ')
DRIVER = Path(os.environ.get('RV_EX_DRIVER', ROOT / 'target/debug/examples/ex-driver')).resolve()
OUTPUT = Path(os.environ.get('RV_CURSOR_EXPRESSION_OBSERVATIONS',
                             ROOT / 'target/cursor-expression.json'))
LINES = [
    'a.b.c', 'obj->member->leaf', 'obj.method()', 'a[1]',
    'obj.field[a + index[2]].next', 'a[t [i] + j]', '[x]', 'a]  x',
    '.top', ' .top', 'left :: right', '(item)', '???', '   ', '',
    '日本語.部分', 'café[値].名', 'e\u0301.field', '😀.value',
    'عربي.لا', 'a\u00a0b', '\u0301 x', '一.カタカナ',
]
RAW_LINES = [
    b'obj.\xffleaf', b'a[\xa0].x', b'var.\xed\xa0\x80', b'a.\xc1\xad',
    b'a.\xc0\xa0', b'a.\x00.foo', b'a\x00b', b'a[\x00].b',
]
FILENAME_LINES = [
    'https://example.test:81/a?item=x&next=y', r'http:\\example.test',
    'a.\u0301b', 'a\tb',
]


def argv_at(path):
    return ([list(arg) for arg in path.read_bytes().split(b'\0')[:-1]]
            if path.is_file() else None)


# Recorded with the fixed Vim 8.2.3995.
fixed = json.loads(Path(__file__).with_name('cursor-expression-native.json').read_text(encoding='utf-8'))
records = []
OUTPUT.parent.mkdir(parents=True, exist_ok=True)
with tempfile.TemporaryDirectory(prefix='rv-cursor-expression-') as directory:
    root = Path(directory)
    shell = root / 'capture-sh'
    shell.write_text("#!/bin/sh\nprintf '%s\\0' \"$@\" > argv\n")
    shell.chmod(0o755)
    tokens = ('<cexpr>', '<cword>', '<cWORD>')
    cases = [(text, index, token) for text in LINES for index in range(max(1, len(text)))
             for token in tokens]
    cases += [('obj.member', 5, argument)
              for token in tokens
              for argument in (token + ':r', token + '<.bak', rf'\{token}')]
    cases += [(line, index, token) for line in RAW_LINES for index in range(6)
              for token in tokens]
    cases += [(text, index, '<cfile>') for text in LINES + FILENAME_LINES
              for index in range(max(1, len(text)))]
    cases += [('obj.member', 5, argument)
              for argument in ('<cfile>:r', '<cfile><.bak', r'\<cfile>')]
    cases += [(line, index, '<cfile>') for line in RAW_LINES for index in range(6)]
    cases = [(text, index, argument, []) for text, index, argument in cases]
    cases += [(text, index, '<cfile>', [setting])
              for text, setting in (
                  ('éfile.txt', 'set isfname+=^192-255'),
                  ('xéfile.txt', 'set isfname+=^192-255'),
                  (r'file\part.txt', 'set isfname+=92'),
                  ('file' + chr(92), 'set isfname+=92'),
              ) for index in range(len(text))]
    for text, index, argument, settings in cases:
        raw = isinstance(text, bytes)
        body = text if raw else text.encode()
        (root / 'input').write_bytes(body + b'\n')
        file_argument = '++enc=utf-8 input' if raw else 'input'
        move = '0' + (f'{index}l' if index else '')
        shell_setting = f'set shell={shell}'
        command = '!echo ' + argument
        setup = [*settings, 'normal! ' + move]
        commands = [shell_setting, *setup, command]
        (root / 'probe.vim').write_text(
            '\n'.join([shell_setting, f'edit {file_argument}', *setup, 'let v:errmsg=""'])
            + f'\nsilent! {command}\ncall writefile([json_encode([v:errmsg, &modified])],'
            '"error.json")\nqa!\n'
        )
        (root / 'argv').unlink(missing_ok=True)
        subprocess.run([VIM, '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-es', '-S', 'probe.vim'],
                       cwd=root, stdin=subprocess.DEVNULL, capture_output=True, timeout=10, check=True)
        error, modified = json.loads((root / 'error.json').read_text())
        native = {'argv': argv_at(root / 'argv'), 'error': error, 'modified': bool(modified)}
        (root / 'argv').unlink(missing_ok=True)
        if raw:
            commands.insert(0, f'edit! {file_argument}')
        (root / 'program.json').write_text(json.dumps({
            'commands': commands, 'setup_as_keys': True, 'observe_message': True,
            'observe_modified': True,
        }))
        actual = json.loads(subprocess.check_output(
            [DRIVER, 'input', 'program.json', '--commands'], cwd=root, text=True, timeout=10,
        ))
        if not raw:
            assert actual['text'] == text
        assert not native['modified'] and (root / 'input').read_bytes() == body + b'\n'
        rust = {'argv': argv_at(root / 'argv'), 'error': (actual['message'] or '').strip(),
                'modified': actual['modified']}
        fixture = fixed[len(records)]
        assert fixture['input'] == [list(text) if raw else text, index, argument, settings]
        for editor, state in (('native', native), ('rust', rust)):
            assert state == fixture['state'], ('fixed cursor-expression', len(records), editor, fixture['state'], state)
        records.append({'text': list(text) if raw else text, 'index': index,
                        'argument': argument, 'settings': settings, 'native': native,
                        'rust': rust, 'match': native == rust})
    OUTPUT.write_text(json.dumps(records, ensure_ascii=False))
assert all(row['match'] for row in records), [row for row in records if not row['match']][:8]
print(f'Cursor text: {len(records)} Native/Root argv and diagnostic pairs matched', flush=True)
assert len(fixed) == len(records), ('unused fixed cursor cases', len(fixed), len(records))
