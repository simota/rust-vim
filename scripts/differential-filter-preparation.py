#!/usr/bin/env python3
"""Native/Rootのfilter input作成失敗を実I/Oへ注入し、全状態と元fileを比較する。"""
import json
import os
from pathlib import Path
import subprocess
import tempfile
from unittest import mock

import readonly_reference as reference

ROOT = reference.ROOT
VIM = Path(reference.VIM).resolve()
CASES = [{'initial': 'abcdef\nnext\nlast', 'readonly': True, 'command': command}
         for command in ['%!cat', '1!cat']]
CASES += [{'initial': 'abcdef\nnext\nlast', 'readonly': False, 'command': command}
          for command in ['%!cat', '1!cat']]
for initial in ['', '日本語\n次の行\n終', '  abc\n   next\nlast']:
    CASES += [{'initial': initial, 'readonly': readonly, 'command': command}
              for readonly in [True, False] for command in ['%!cat', '1!cat']]
CASES += [{'initial': 'abcdef\nnext\nlast', 'readonly': readonly, 'command': command}
          for readonly in [True, False]
          for command in ['g/^a/%!cat', 'g/^a/1!cat']]
assert len(CASES) == 20
rows, failures = [], []
output = ROOT / 'target/filter-preparation-differential.json'
real_popen = subprocess.Popen


def native_popen(args, *rest, **kwargs):
    if isinstance(args, (list, tuple)) and args and Path(args[0]).resolve() == VIM:
        args = list(args)
        args[1:1] = ['--cmd', "let g:tmp=tempname() | let $RV_TEST_NATIVE_FILTER_DIR=fnamemodify(g:tmp, ':h')"]
        kwargs['env'] = {**kwargs.get('env', os.environ), 'LD_PRELOAD': str(library),
                         'RV_TEST_FILTER_DENY': '1', 'RV_TEST_FILTER_TRACE': str(native_trace)}
    return real_popen(args, *rest, **kwargs)


with tempfile.TemporaryDirectory(prefix='rv-filter-preparation-shim-') as build:
    library = Path(build) / 'deny.so'
    subprocess.run(['cc', '-shared', '-fPIC', '-Wall', '-Wextra', '-Werror',
                    str(ROOT / 'crates/rust-vim/tests/support/filter_preparation_deny.c'),
                    '-ldl', '-o', str(library)], check=True)
    for index, case in enumerate(CASES):
        with tempfile.TemporaryDirectory(prefix='rv-filter-preparation-') as directory:
            root = Path(directory)
            prelude = '' if case['readonly'] else ':set noro\r'
            native_trace = root / 'native-denied'
            with mock.patch.object(subprocess, 'Popen', native_popen):
                expected, error, screen, raw = reference.native(
                    case['initial'], prelude, case['command'], '', '', False,
                    root, warning_expected=False)
            assert error.startswith("E482: Can't create file "), (case, error)
            native_denied = native_trace.read_text().splitlines()
            assert len(native_denied) == 1 and error.endswith(native_denied[0]), (case, error, native_denied)
            expected['readonly_warnings'] = 0
            history = expected['history']
            expected['history'] = {k: history[k] for k in ['seq_cur', 'seq_last', 'save_cur', 'save_last']}
            assert expected['history']['seq_cur'] == expected['history']['seq_last'] == 0
            source = root / 'source'
            original = list(source.read_bytes())
            source.write_text(case['initial'] + '\n')
            program = {'commands': [], 'startup_cursor': True,
                       'keys': ':set ro\r' + prelude + ':' + case['command'] + '\r',
                       'physical_keys': True, 'setup_as_keys': True, 'key_delay_ms': 10,
                       'observed_registers': '.:/%#', 'observed_marks': reference.MARKS,
                       'observe_modified': True, 'observe_readonly_warnings': True, 'time_steps': {}}
            (root / 'program').write_text(json.dumps(program))
            trace = root / 'denied'
            actual = json.loads(subprocess.check_output([
                str(ROOT / 'target/debug/examples/ex-driver'), str(source), str(root / 'program'), '--commands'],
                env={**os.environ, 'LD_PRELOAD': str(library), 'RV_TEST_FILTER_DENY': '1',
                     'RV_TEST_FILTER_TRACE': str(trace)}, text=True, timeout=10))
            denied = trace.read_text().splitlines()
            assert len(denied) == 1 and denied[0].endswith('/input'), (case, denied)
            assert not Path(denied[0]).parent.exists(), (case, denied)
            actual['history'] = {k: actual['history'][k] for k in expected['history']}
            differences = [k for k in expected if expected[k] != actual[k]]
            if list(source.read_bytes()) != original:
                differences.append('source_file')
            row = {'input': case, 'native': expected, 'rust': actual, 'differences': differences,
                   'native_history': history, 'native_error': error, 'native_screen': screen,
                   'native_raw': raw, 'native_denied': native_denied, 'denied': denied, 'native_file': original,
                   'rust_file': list(source.read_bytes())}
            rows.append(row)
            if differences:
                failures.append(row)
            output.write_text(json.dumps({'vim_version': reference.VERSION, 'observations': rows, 'failures': failures}, ensure_ascii=False))
            print('filter preparation', index + 1, '/', len(CASES), differences, flush=True)
assert len(rows) == 20
assert not failures, [(r['input'], r['differences']) for r in failures]
print('Filter preparation: 20 injected I/O failures matched Native full states and source bytes')
