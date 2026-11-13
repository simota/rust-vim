#!/usr/bin/env python3
"""置換件数の元112入力を全画面・ACK・後続編集・独立保存byteで比較する。"""
import importlib.util
import json
import os
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def load_module(name, filename):
    spec = importlib.util.spec_from_file_location(name, ROOT / 'scripts' / filename)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def main():
    report = load_module('report', 'pty-global-read-report.py')
    report.OTHER = b'unused\n'
    corpus = load_module('count_corpus', 'probe-substitute-counts.py')
    fixture = json.loads((ROOT / 'scripts/substitute-counts-native.json').read_text())
    cases = fixture['cases']
    assert len(cases) == len(corpus.cases) == 112
    output = Path(os.environ.get('RV_SUBSTITUTE_COUNT_PTY_OBSERVATIONS', ROOT / 'target/substitute-counts-pty.json'))
    output.parent.mkdir(parents=True, exist_ok=True)
    fields = ['during', 'post', 'acknowledged', 'following', 'source', 'saved', 'exit', 'restored']
    rows = []
    for index, case in enumerate(cases):
        assert case['index'] == index and case['input'] == corpus.cases[index]
        initial = (case['input']['initial'] + '\n').encode()
        command = case['input']['keys'].encode()
        expected = b'PTY ' + case['text'].encode() + b'\n'
        row = {'index': index, 'input': case['input'], 'command': list(command), 'expected_saved': list(expected)}
        for side, native in [('native', True), ('rust', False)]:
            row[side] = report.observe((str(index), initial, b'', command, False), b'', native,
                                       following=[b'ggIPTY \x1b\x0c'])
        row['differences'] = [field for field in fields if row['native'][field] != row['rust'][field]]
        for side in ['native', 'rust']:
            assert row[side]['saved'] == list(expected), (index, side, 'independent save')
            assert row[side]['source'] == list(initial), (index, side, 'source')
            assert row[side]['exit'] == 0 and row[side]['restored'], (index, side, 'exit/TTY')
        rows.append(row)
        output.write_text(json.dumps({'vim_version': report.VERSION, 'observations': rows}))
        print(index, row['differences'], flush=True)
    assert not [row['index'] for row in rows if row['differences']]
    print('Substitute counts: 112 physical frames/ACK/following/save/source/exit/TTY matched')


if __name__ == '__main__':
    main()
