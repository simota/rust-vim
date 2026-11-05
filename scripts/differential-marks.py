#!/usr/bin/env python3
"""coreの編集通知をVim 8.2の端末操作と比較する。M2のキー文法とは独立。"""
import json
from pathlib import Path
import subprocess
import tempfile
import sys
sys.dont_write_bytecode = True
from differential import vim_state


def marks_for(initial):
    positions = []
    for row, line in enumerate(initial.split('\n')):
        byte = 0
        positions.append((row, byte))
        for char in line:
            byte += len(char.encode())
            positions.append((row, byte))
    assert len(positions) <= 26
    return [[chr(97 + i), row, byte] for i, (row, byte) in enumerate(positions)]


def step(policy, start, end, text, lines=None):
    result = {'policy': policy, 'edits': [[start, end, text]]}
    if lines is not None:
        result['lines'] = lines
    return result


def compare(initial, keys, steps):
    for suffix, history in [('', []), ('u', ['undo']),
                            ('u\x12', ['undo', 'redo']),
                            ('u\x12u', ['undo', 'redo', 'undo'])]:
        compare_history(initial, keys + suffix, steps, history)


def compare_history(initial, keys, steps, history, after_marks=None):
    marks = marks_for(initial)
    with tempfile.TemporaryDirectory(prefix='rust-vim-marks-') as directory:
        directory = Path(directory)
        expected = vim_state(initial, keys, directory, marks)
        fixture = directory / 'transaction.json'
        fixture.write_text(json.dumps({'initial': initial, 'marks': marks, 'steps': steps, 'history': history, 'after_marks': after_marks or []}))
        actual = json.loads(subprocess.check_output(
            ['target/debug/examples/mark-driver', str(fixture)], text=True))
        expected = {key: expected[key] for key in ['text', 'marks']}
        assert actual == expected, {'initial': initial, 'keys': repr(keys),
                                    'steps': steps, 'vim': expected, 'core': actual}


if __name__ == '__main__':
    version = subprocess.check_output(['vim', '--version'], text=True).splitlines()[0]
    assert version.startswith('VIM - Vi IMproved 8.2 '), version
    count = 0
    for initial in ['abc\n  def\nxyz', '日\n\t本語\n終', 'a \n b\nx',
                    '\ndef\nx', 'abc\n\nxyz', 'abc\n  \nxyz']:
        for keys in ['J', 'gJ', '3J']:
            current = initial
            steps = []
            for _ in range(2 if keys == '3J' else 1):
                first, second, *rest = current.split('\n')
                keep = second if keys == 'gJ' else second.lstrip(' \t')
                indent = len(second.encode()) - len(keep.encode())
                separator = (' ' if keys != 'gJ' and first and keep
                             and not first.endswith((' ', '\t')) else '')
                start = len(first.encode())
                steps.append(step('join', start, start + 1 + indent, separator))
                current = '\n'.join([first + separator + keep, *rest])
            compare(initial, keys, steps)
            count += 1
    for initial in ['abc\ndef\nxyz', '日\n本語\n終', 'abc\n\nxyz',
                    'abc\n', '\n', 'abc', '']:
        lines = initial.split('\n')
        offsets = [0]
        for line in lines:
            offsets.append(offsets[-1] + len(line.encode()) + 1)
        for at, deleted, keys in [(0, 1, 'dd'), (len(lines) - 1, 1, 'Gdd'),
                                  (0, len(lines), 'dG')]:
            if initial:
                start = offsets[at] if at + deleted < len(lines) or at == 0 else offsets[at] - 1
                end = offsets[at + deleted] if at + deleted < len(lines) else len(initial.encode())
                steps = [step('lines', start, end, '', [at, deleted, 0])]
            else:
                steps = [step('text', 0, 0, '')]
            compare(initial, keys, steps)
            count += 1
        for at in range(len(lines) + 1):
            if at == len(lines):
                offset, text, keys = len(initial.encode()), '\nNEW', 'GoNEW\x1b'
            else:
                offset, text, keys = offsets[at], 'NEW\n', 'j' * at + 'ONEW\x1b'
            compare(initial, keys, [step('lines', offset, offset, text, [at, 0, 1])])
            count += 1
    for keys, end in [('lvjld', 7), ('lvjjd', 12)]:
        compare('abc\n  def\nxyz', keys, [step('text', 1, end, '')])
        count += 1
    after_marks = [['a', 0, 1], ['z', 0, 1], ['y', 1, 1]]
    commands = ''.join(':call setpos("\'' + name + '", [0,' + str(row + 1) + ',' + str(byte + 1) + ',0])\r'
                       for name, row, byte in after_marks)
    for suffix, history in [('', []), ('u', ['undo']),
                            ('u\x12', ['undo', 'redo']),
                            ('u\x12u', ['undo', 'redo', 'undo'])]:
        compare_history('abc\ndef', 'x' + commands + suffix,
                        [step('text', 0, 1, '')], history, after_marks)
    print(f'mark transactions: {count} text/line/join cases and {count * 3} undo/redo cases + 4 marks set after editing matched Vim 8.2')
