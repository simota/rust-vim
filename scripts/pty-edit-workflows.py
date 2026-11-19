#!/usr/bin/env python3
"""検索から編集・置換・保存までを固定Vimとの実端末で比較する。"""
import importlib.util
import json
import os
from pathlib import Path
import re
import sys

sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location(
    'report', Path(__file__).with_name('pty-global-read-report.py'))
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.OTHER = b''

ORIGINAL = 'head\nTODO one\n日本 TODO two\nTODO three\ntail\n'
CASES = [
    ('forward-search-change', b'/TODO\r', [b'n', b'cwDONE', b'\x1b'],
     ORIGINAL.replace('日本 TODO', '日本 DONE')),
    ('backward-search-change', b'G?TODO\r', [b'n', b'N', b'ciwDONE', b'\x1b'],
     ORIGINAL.replace('TODO three', 'DONE three')),
    ('range-undo-redo', b':2,3s/TODO/DONE/g\r', [b'u', b'\x12'],
     ORIGINAL.replace('TODO', 'DONE', 2)),
    ('unicode-capture-rescan', r':%s/\(日本\) TODO/\1 完了/g'.encode() + b'\r', ['/完了\r'.encode()],
     ORIGINAL.replace('日本 TODO', '日本 完了')),
    ('review-replacements', b':%s/TODO/DONE/gc\r', [b'n', b'y', b'q'],
     ORIGINAL.replace('日本 TODO', '日本 DONE')),
    ('no-match-then-correct', b':%s/MISSING/DONE/g\r', [b':%s/TODO/DONE/g\r'],
     ORIGINAL.replace('TODO', 'DONE')),
    ('multiline-replacement', br':3,4s/two\nTODO/two\rNEW/' + b'\r', [],
     ORIGINAL.replace('TODO three', 'NEW three')),
    ('search-address-comma', b':/TODO/,+1s/TODO/READY/g\r', [], ORIGINAL.replace('TODO', 'READY', 1)),
    ('search-address-semicolon', b':/TODO/;+1s/TODO/READY/g\r', [],
     ORIGINAL.replace('TODO', 'READY', 2)),
]


def screen_sequence(observation):
    screens = [observation['post'], observation['acknowledged'],
               *(step['screen'] for step in observation['following'])]
    return [{**screen, 'rows': [re.sub(r'-?\d+ seconds? ago', '<age> ago', row)
                               for row in screen['rows']]} for screen in screens]


def main():
    output = Path(os.environ.get('RV_EDIT_WORKFLOW_OBSERVATIONS', 'target/edit-workflows-pty.json'))
    output.parent.mkdir(parents=True, exist_ok=True)
    original = ORIGINAL.encode()
    observations = []
    for name, command, following, expected in CASES:
        case = (name, original, b'', command, False)
        results = {
            side: report.observe(case, b'', native, following=following,
                                 following_ready={b'\x1b': lambda screen: 'INSERT' not in screen['rows'][-1]},
                                 startup_config='NONE', disable_viminfo=True, settle_command_escape=False)
            for side, native in [('native', True), ('rust', False)]
        }
        observations.append({'name': name, **results})
        output.write_text(json.dumps(observations))
        for side, result in results.items():
            assert bytes(result['saved']) == expected.encode(), (name, side, result['saved'], expected)
            assert bytes(result['source']) == original and result['exit'] == 0 and result['restored'], (name, side)
            if b'\x1b' in following:
                frames = result['following']
                assert '-- INSERT --' == frames[-2]['screen']['rows'][-1], (name, side)
                assert frames[-1]['screen']['rows'][-1] == '', (name, side)
        native = screen_sequence(results['native'])
        rust = screen_sequence(results['rust'])
        for index, (left, right) in enumerate(zip(native, rust, strict=True)):
            assert left == right, (name, index, left, right)
        print(name, flush=True)
    print(f'Edit workflows: {len(observations)} Main/Native PTY pairs matched')


if __name__ == '__main__':
    main()
