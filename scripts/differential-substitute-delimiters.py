#!/usr/bin/env python3
"""引用区切りの置換を検索履歴・全状態・保存byteまでNativeと照合する。"""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

sys.dont_write_bytecode = True
from mapping_reference import native_state

cases = []
for delimiter, expected in [('/', 'X Y a b'), ('?', 'X Y a b'), ('&', 'X b Y b')]:
    cases.append({'label': 'independent-' + delimiter, 'initial': 'a b a b',
                  'keys': '/b\r:s/a/X/\r:s\\' + delimiter + 'Y' + delimiter + '\r',
                  'expected': expected})
for delimiter in '/?&':
    replacements = ['Y', '[&]', r'\r', r'\~', r'\\', 'A|B', 'A"B', 'A\\' + delimiter + 'B']
    for replacement in replacements:
        for flags in ['', 'g', 'r', '&g']:
            for suffix in ['', 'u', 'u\x12', ':w\r']:
                cases.append({'label': 'fields', 'initial': 'a b a b\n a b a b\nend',
                              'delimiter': delimiter, 'replacement': replacement,
                              'flags': flags, 'suffix': suffix,
                              'keys': '/b\r:s/a/X/g\r:%s\\' + delimiter + replacement + delimiter + flags + '\r' + suffix})
assert len(cases) == 387
for prefix in ['/b\r:s/a/X/g\r/\r', '/b\r:s/a/X/g\rn', '/b\r:s/a/X/g\rN',
               '/b\r:s/a/X/g\r:/a/\r', '/b\r:s/a/X/g\r:g/b/p\r',
               ':s/a/X/\r', '/b\r', '/z\r:s/a/X/\r', '/b\r:s/a/X/\r/\x1b']:
    for delimiter in '/?&':
        for suffix in ['', ':s\r']:
            cases.append({'label': 'pattern-slots', 'initial': 'a b a b\n a b a b\nend',
                          'prefix': prefix, 'delimiter': delimiter, 'suffix': suffix,
                          'keys': prefix + ':%s\\' + delimiter + 'Y' + delimiter + '\r' + suffix})
for delimiter in '/?&':
    for replacement in ['[|]', 'A"B', 'A\\' + delimiter + 'B']:
        for tail in ['', ' | set nu']:
            cases.append({'label': 'replacement-boundary', 'initial': 'a b a b',
                          'keys': '/b\r:s/a/X/\r:s\\' + delimiter + replacement + delimiter + tail + '\r'})
    cases.append({'label': 'omitted-close', 'initial': 'a b a b',
                  'keys': '/b\r:s/a/X/\r:s\\' + delimiter + 'A|B\r'})
for invalid in ['\\', '\\xYx', '\\xYx | set nu']:
    cases.append({'label': 'invalid-backslash', 'initial': 'a b a b',
                  'keys': ':s/a/X/\r:s' + invalid + '\r'})
assert len(cases) == 465


def main():
    assert subprocess.check_output(['vim', '--version'], text=True).startswith('VIM - Vi IMproved 8.2 ')
    output = Path(os.environ.get('RV_SUBSTITUTE_DELIMITER_OBSERVATIONS', 'target/substitute-delimiters.jsonl'))
    output.parent.mkdir(parents=True, exist_ok=True)
    failures = []
    with output.open('w') as results:
        for index, case in enumerate(cases):
            with tempfile.TemporaryDirectory(prefix='rv-substitute-delimiter-') as directory:
                root = Path(directory)
                native = native_state(case['initial'], '', case['keys'], root,
                                      observed_options=['number'], finish_normal_observation=True)
                source = root / 'vim-input'
                original = list(source.read_bytes())
                source.write_text(case['initial'] + '\n')
                program = {'commands': [], 'keys': case['keys'] + '\x1b', 'key_delay_ms': 10,
                           'physical_keys': True, 'setup_as_keys': True, 'observed_options': ['number']}
                (root / 'program').write_text(json.dumps(program))
                run = subprocess.run(['target/debug/examples/ex-driver', str(source), str(root / 'program'), '--commands'],
                                     capture_output=True, text=True, timeout=10)
                assert run.returncode == 0, (index, run.stderr)
                rust = json.loads(run.stdout)
                row = {'case': index, 'input': case, 'native': native, 'rust': rust,
                       'native_file': original, 'rust_file': list(source.read_bytes()),
                       'observer_exit': json.loads((root / 'observer-exit.json').read_text()),
                       'native_meta': json.loads((root / 'timer-meta').read_text())}
                differences = [field for field in native.keys() | rust.keys() if native.get(field) != rust.get(field)]
                if original != row['rust_file']:
                    differences.append('file_bytes')
                if 'expected' in case:
                    assert native['text'] == case['expected'], (index, native['text'], case['expected'])
                row['differences'] = differences
                results.write(json.dumps(row, ensure_ascii=False) + '\n')
                results.flush()
                if differences:
                    failures.append((index, differences))
            if index % 25 == 0:
                print(index, len(cases), 'failures', len(failures), flush=True)
    assert not failures, failures
    print('Substitute quoted delimiters:', len(cases), 'states/file bytes matched', flush=True)


if __name__ == '__main__':
    main()
