#!/usr/bin/env python3
"""Rustの保存先テストが使う修飾子fixtureを、基準Vimへ再照合する。"""
import json
import os
from pathlib import Path
import subprocess
import tempfile

assert subprocess.check_output(['vim', '--version'], text=True).startswith('VIM - Vi IMproved 8.2 ')
rows = [row.split('\t') for row in Path('crates/rv-ex/tests/fixtures/filename-modifiers.tsv').read_text().splitlines()]
with tempfile.TemporaryDirectory(prefix='rust-vim-filename-fixtures-') as directory:
    script = ('let results = []\nfor row in ' + json.dumps(rows, ensure_ascii=False)
              + "\ncall add(results, fnamemodify(row[0], row[1]))\nendfor\n"
              + "call writefile([json_encode(results)], 'results')\nqa!\n")
    subprocess.run(['vim', '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-es'],
                   cwd=directory, input=script, text=True, check=True, timeout=10)
    actual = json.loads((Path(directory) / 'results').read_text())
assert len(actual) == len(rows)
for (name, modifiers, expected), result in zip(rows, actual):
    # fnamemodifyは未消費suffixを捨てるが、Exは残す（pty-exでも検証）。
    if modifiers == ':t:h' and result:
        result += ':h'
    assert result == expected, (name, modifiers, expected, result)
print(f'Filename modifier fixtures: {len(rows)} values matched Vim 8.2')

# An unresolved login is tried by the configured shell. With /bin/sh a
# matching literal directory is a valid expansion and adds its separator.
missing = '~__rust_vim_nonexistent_login_for_modifier_glob_test__'
names = [missing, missing + '/', missing + ' dir/leaf', missing + '/file',
         missing + '/./file', missing + '_absent', '~0/file']
modifiers = [':p', ':.', ':~', ':p:.', ':p:~']
driver = Path(os.environ.get('RV_MODIFIER_DRIVER', 'target/debug/examples/filename-modifier-driver')).resolve()
with tempfile.TemporaryDirectory(prefix='rust-vim-modifier-tilde-') as directory:
    home = Path(directory) / 'home'
    cwd = home / 'work'
    (cwd / missing).mkdir(parents=True)
    cases = [[name, modifier] for modifier in modifiers for name in names]
    script = ('let results = []\nfor row in ' + json.dumps(cases)
              + "\ncall add(results, fnamemodify(row[0], row[1]))\nendfor\n"
              + "call writefile([json_encode(results)], 'results')\nqa!\n")
    environment = {**os.environ, 'HOME': str(home), 'SHELL': '/bin/sh'}
    subprocess.run(['vim', '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-es'],
                   cwd=cwd, input=script, text=True, check=True, timeout=10, env=environment)
    expected = json.loads((cwd / 'results').read_text())
    actual = []
    for modifier in modifiers:
        result = subprocess.check_output([driver, str(cwd), str(home), modifier, *names],
                                         cwd=cwd, env=environment, timeout=10)
        for value, used in json.loads(result):
            assert used == len(modifier)
            actual.append(os.fsdecode(bytes(value)))
    for case, left, right in zip(cases, expected, actual, strict=True):
        assert left == right, (case, left, right)
print(f'Filename modifier tilde fallback: {len(cases)} values matched Vim 8.2')
