#!/usr/bin/env python3
"""シェル実行前のコマンド表示と、子プロセスに渡す原バイトを照合する。"""
import importlib.util
import json
import os
from pathlib import Path
import subprocess
import tempfile


os.environ.pop('NO_COLOR', None)
spec = importlib.util.spec_from_file_location(
    'observer', Path(__file__).with_name('pty-global-read-report.py'))
observer = importlib.util.module_from_spec(spec)
spec.loader.exec_module(observer)
observer.OTHER = b'other\n'
output = Path(os.environ.get('RV_SHELL_COMMAND_ECHO_OBSERVATIONS',
                             observer.ROOT / 'target/shell-command-echo-pty.json'))
leave = b'\x1b[?1049l'
text = b'alpha\nbeta\n'
cases = [
    ('plain', b'', b':!run alpha', ':!run alpha', b'run alpha'),
    ('spaces', b'', b':!  run alpha  ', ':!  run alpha', b'  run alpha  '),
    ('shellquote', b':set shq=\\"\r', b':!run alpha', ':!"run alpha"', b'"run alpha"'),
    ('shellxquote', b':set shq=\\" sxq=(\r', b':!run alpha', ':!"run alpha"', b'("run alpha")'),
    ('tab', b'', b':!run a\x16\tb', ':!run a^Ib', b'run a\tb'),
    ('escape', b'', b':!run a\x16\x1bb', ':!run a^[b', b'run a\x1bb'),
    ('carriage-return', b'', b':!run a\x16\rb', ':!run a^Mb', b'run a\rb'),
    ('carriage-return-mac', b':set ff=mac\r', b':!run a\x16\rb', ':!run a^Jb', b'run a\rb'),
    ('newline', b'', b':!run a\\\x16\nb', ':!run a^@b', b'run a\nb'),
    ('unicode', b'', ':!run 文字é'.encode(), ':!run 文字é', 'run 文字é'.encode()),
    ('silent', b'', b':silent !run alpha', None, b'run alpha'),
    ('silent-bang', b'', b':silent! !run alpha', None, b'run alpha'),
]

results = []
output.parent.mkdir(parents=True, exist_ok=True)
with tempfile.TemporaryDirectory(prefix='rv-shell-command-echo-') as directory:
    root = Path(directory)
    shell = root / 'shell'
    argv = root / 'argv'
    shell.write_text('#!/bin/sh\nprintf "%s" "$2" > argv\n')
    shell.chmod(0o700)
    for name, options, command, echo, argument in cases:
        record = {'name': name}
        cell_options = []
        if echo is not None and '^' in echo:
            column = echo.index('^')
            cell_options = [f'--cell=23,{index}' for index in (column, column + 1)]
        for label, native in [('native', True), ('rust', False)]:
            argv.unlink(missing_ok=True)
            case = (name, text, f':set sh={shell}\r'.encode() + options, command + b'\r', False)
            result = observer.observe(case, b'', native, following=[b'j'], cwd=root,
                                      disable_viminfo=True,
                                      cleanup=b':set ff=unix\r' if name.endswith('-mac') else b'')
            raw = bytes(result['raw'])
            boundary = raw.index(leave)
            screen = json.loads(subprocess.check_output([observer.SCREEN, *cell_options],
                                                        input=raw[:boundary], timeout=10))
            footer = ''.join(screen['footer']).rstrip()
            record[label] = {
                'echo': footer if ':!' in footer else None,
                'cells': screen.get('cells'),
                'argument': list(argv.read_bytes()) if argv.exists() else None,
                **{key: result[key] for key in ('following', 'saved', 'source', 'exit', 'restored')},
            }
        results.append(record)
        output.write_text(json.dumps(results, ensure_ascii=False))
        print(name, [key for key in record['native'] if record['native'][key] != record['rust'][key]],
              flush=True)
        assert record['native']['echo'] == echo, record
        assert record['native']['argument'] == list(argument), record
        assert record['native']['source'] == record['native']['saved'] == list(text), record
        assert record['native']['exit'] == 0 and record['native']['restored'], record

assert all(record['native'] == record['rust'] for record in results)
print(f'External shell command echo and argv matched in {len(results)} PTY cases.')
