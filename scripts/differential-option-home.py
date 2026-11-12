#!/usr/bin/env python3
"""展開対象optionのHOME短縮と値の不変性をVim 8.2へ照合する。"""
import json
import os
from pathlib import Path
import subprocess
import tempfile

assert subprocess.check_output(['vim', '--version'], text=True).startswith('VIM - Vi IMproved 8.2 ')
driver = str(Path('target/debug/examples/shell-option-driver').resolve())
output = Path(os.environ.get('RV_OPTION_HOME_OBSERVATIONS', 'target/option-home.json'))
output.parent.mkdir(parents=True, exist_ok=True)
rows = []
with tempfile.TemporaryDirectory(prefix='rv-option-home-') as directory:
    fixture = Path(os.environ.get('RV_HOME_QUERY_FIXTURE', directory)).resolve()
    real, alias = fixture / 'real-home', fixture / 'linked-home'
    real.mkdir(parents=True, exist_ok=True)
    if not alias.is_symlink():
        alias.symlink_to(real, target_is_directory=True)
    assert alias.resolve() == real
    cases = [
        ('tilde', 'set sh=~/tool sh?', None),
        ('home-var', 'set sh=$HOME/tool sh?', None),
        ('bar', 'set sh=~/tool | set sh?', None),
        ('exact', 'set sh=$HOME sh?', None),
        ('prefix', 'set sh=$RV_HOME_QUERY sh?', str(real) + 'x/tool'),
        ('list', 'set sh=$RV_HOME_QUERY sh?', str(real) + '/a, ' + str(alias) + '/b'),
        ('leading', 'set sh=$RV_HOME_QUERY sh?', ' \t' + str(real) + '/a'),
        ('tab-boundary', 'set sh=$RV_HOME_QUERY sh?', str(real) + '\tflag'),
        ('tab-inner', 'set sh=$RV_HOME_QUERY sh?', str(real) + '/a\t' + str(real) + '/b'),
        ('nonexpand', 'set shcf=' + str(real) + '/tool shcf?', None),
    ]
    corpus = [(name, command, value, str(alias)) for name, command, value in cases]
    profiles = [str(real), str(alias) + '/', 'linked-home', '', None, str(fixture / 'missing-home'), '/']
    for home in profiles:
        for name, command, value in cases:
            corpus.append((name, command, value, home))
        for value in [' \tno-home', ', ' + str(real), str(real) + ' ' + str(real), str(real) + ',\t' + str(real)]:
            corpus.append(('separators', 'set sh=$RV_HOME_QUERY sh?', value, home))
    try:
        for index, (name, command, value, home) in enumerate(corpus):
            env = {**os.environ, 'RV_HOME_QUERY': value or ''}
            env.pop('HOME', None)
            if home is not None:
                env['HOME'] = home
            option = 'shellcmdflag' if name == 'nonexpand' else 'shell'
            source = ("let v:errmsg=''\nredir => captured\nsilent! execute " + json.dumps(command)
                      + "\nredir END\ncall writefile([json_encode([&" + option
                      + ",v:errmsg!='',captured])],'state')\nqa!\n")
            (fixture / 'commands.vim').write_text(source)
            native_run = subprocess.run(['vim', '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-es', '-S', 'commands.vim'],
                                        cwd=fixture, env=env, capture_output=True, timeout=10)
            assert native_run.returncode == 0, (index, native_run.stderr)
            stored, failed, message = json.loads((fixture / 'state').read_text())
            expected = [list(stored.encode()), bool(failed), message.strip('\n') or None]
            run = subprocess.run([driver, command, option], cwd=fixture, env=env, capture_output=True, text=True, timeout=10)
            assert run.returncode == 0, (index, run.stderr)
            actual = json.loads(run.stdout)
            rows.append({'case': index, 'name': name, 'command': command, 'home': home, 'value': value,
                         'native': expected, 'rust': actual, 'native_exit': native_run.returncode,
                         'rust_exit': run.returncode, 'differences': [] if expected == actual else ['state']})
    finally:
        output.write_text(json.dumps(rows))
assert len(rows) == 108 and not any(row['differences'] for row in rows), [row for row in rows if row['differences']]
print(f'Option HOME: {len(rows)} complete value/query/error states matched Vim 8.2', flush=True)
