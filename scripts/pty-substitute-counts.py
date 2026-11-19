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
    count_only_cases(report)


def count_only_cases(report):
    body = b'head\n  k k\nmiddle\n  last\n'
    cases = [
        ('kelvin-end', b'a a\nk\n', b'', '%s/K/&/gin'),
        ('long-s-end', b's\nx\ns\n', b'', r'%s/ſ/\0/gin'),
        ('kelvin-unmodifiable', b'k\n', b':set noma\r', '%s/K/X/gin'),
        ('kelvin-print', body, b'G$', '%s/K/&/ginp'),
        ('kelvin-numbered', body, b'G$', '%s/K/&/gin#'),
        ('kelvin-list', body, b'G$', '%s/K/&/ginl'),
        ('regular-print', body, b'G$', r'%s/\(k\)/&/gnp'),
        ('multiline-print', body, b'G$', r'%s/\n/\r/gnp'),
        ('kelvin-following', b'a a\nk\n', b'', r'%s/K/\0/gin | set report?'),
        ('kelvin-print-following', b'a a\nk\n', b'', r'%s/K/\0/ginp | set report?'),
        ('global-below-threshold', b'a\nk\nk\n', b'', r'g/k/s/K/\0/gin'),
        ('global-below-threshold-print', b'a\nk\nk\n', b'', r'g/k/s/K/\0/ginp'),
        ('global-aggregate', b'a\nk\nk\nk\n', b'', r'g/k/s/k/\0/gn'),
    ]
    output = Path(os.environ.get('RV_SUBSTITUTE_COUNT_ONLY_PTY_OBSERVATIONS',
                                 ROOT / 'target/substitute-count-only-pty.json'))
    output.parent.mkdir(parents=True, exist_ok=True)
    observations = []
    fields = ('during', 'post', 'acknowledged', 'following', 'source', 'saved', 'exit', 'restored')
    for label, original, prelude, command in cases:
        case = (label, original, prelude, b':' + command.encode() + b'\r', False)
        cleanup = b':set ma\r' if label == 'kelvin-unmodifiable' else b''
        native, rust = [report.observe(case, b'', native, following=[b'j', b'\x0c'],
                                       disable_viminfo=True, cleanup=cleanup)
                        for native in (True, False)]
        differences = [field for field in fields if native[field] != rust[field]]
        observations.append({'label': label, 'native': native, 'rust': rust,
                             'differences': differences})
        output.write_text(json.dumps({'vim_version': report.VERSION, 'observations': observations}))
        for result in (native, rust):
            assert bytes(result['saved']) == bytes(result['source']) == original, label
            assert result['exit'] == 0 and result['restored'], label
        print(label, differences, flush=True)
    assert not any(row['differences'] for row in observations)
    print(f'Substitute count-only: {len(observations)} Native/Main PTY pairs matched')


if __name__ == '__main__':
    main()
