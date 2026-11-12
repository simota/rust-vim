#!/usr/bin/env python3
"""置換件数の未解決診断。基準版差と巨大long加算の全入力・差を保存する。"""
import json
import os
from pathlib import Path
import subprocess
import hashlib
import shutil
import sys
import tempfile

sys.dont_write_bytecode = True
from mapping_reference import native_state

cases = []
initial = 'a a\na a\na a\nend'
for prefix in ['s/a/X/', '2s/a/X/', '1,2s/a/X/']:
    for flags, count in [('', '0'), ('e', '0'), ('', '2'), ('e', '2')]:
        cases.append({'label': 'count', 'initial': initial,
                      'keys': ':' + prefix + flags + ' ' + count + '\r'})
for prefix in ['s/a/X/', '2s/a/X/', '1,2s/a/X/']:
    for flags in ['', 'e', 'g', 'n']:
        for count in ['-1', '9999999999999999999999999', '1x',
                      '0 | s/a/Z/', '2 | s/a/Z/']:
            cases.append({'label': 'count-boundaries', 'initial': initial,
                          'keys': ':' + prefix + flags + ' ' + count + '\r'})
for flags in ['n', 'nn', 'l', '#', 'p', 'gn', 'nl', 'n#', '&n', '&l', '&#', 'g#']:
    cases.append({'label': 'repeat-flags', 'initial': initial,
                  'keys': ':s/a/X/\rj:s ' + flags + '\r'})
for prefix in ['s/a/X/', '2s/a/X/', '1,2s/a/X/']:
    for flags in ['', 'e']:
        for count in ['9223372036854775808', '18446744073709551615']:
            for tail in ['', ' | s/a/Z/']:
                cases.append({'label': 'signed-overflow', 'initial': initial,
                              'keys': ':' + prefix + flags + ' ' + count + tail + '\r',
                              'expected': initial})
for flags in ['', 'e']:
    for count in ['9223372036854775806', '9223372036854775807']:
        cases.append({'label': 'signed-limit', 'initial': initial,
                      'keys': ':s/a/X/' + flags + ' ' + count + '\r',
                      'expected': 'X a\nX a\nX a\nend'})
assert len(cases) == 112


def main():
    version = subprocess.check_output(['vim', '--version'], text=True)
    assert version.startswith('VIM - Vi IMproved 8.2 ')
    executable = str(Path(shutil.which('vim')).resolve())
    native_sha256 = hashlib.sha256(Path(executable).read_bytes()).hexdigest()
    output = Path(os.environ.get('RV_SUBSTITUTE_COUNT_OBSERVATIONS', 'target/substitute-count-probe.jsonl'))
    output.parent.mkdir(parents=True, exist_ok=True)
    failures = []
    with output.open('w') as results:
        for index, case in enumerate(cases):
            with tempfile.TemporaryDirectory(prefix='rv-substitute-count-') as directory:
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
                       'vim_version': version, 'vim_executable': executable, 'vim_sha256': native_sha256,
                       'observer_exit': json.loads((root / 'observer-exit.json').read_text()),
                       'native_meta': json.loads((root / 'timer-meta').read_text())}
                differences = [field for field in native.keys() | rust.keys() if native.get(field) != rust.get(field)]
                if original != row['rust_file']:
                    differences.append('file_bytes')
                if 'expected' in case:
                    row['prior_expectation_matched'] = native['text'] == case['expected']
                    row['prior_expectation_scope'] = 'rejected patched-Vim hypothesis; not the canonical oracle'
                row['differences'] = differences
                results.write(json.dumps(row, ensure_ascii=False) + '\n')
                results.flush()
                if differences:
                    failures.append((index, differences))
            if index % 25 == 0:
                print(index, len(cases), 'failures', len(failures), flush=True)
    assert not failures, failures
    print('Substitute counts:', len(cases), 'states/file bytes matched', flush=True)


if __name__ == '__main__':
    main()
