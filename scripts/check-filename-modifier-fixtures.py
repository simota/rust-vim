#!/usr/bin/env python3
"""Rustの保存先テストが使う修飾子fixtureを、基準Vimへ再照合する。"""
import json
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
