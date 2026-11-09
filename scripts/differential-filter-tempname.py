#!/usr/bin/env python3
"""実tempdir作成失敗のE483/undo/mark/警告/元fileをNativeへ比較する。"""
import json
import os
from pathlib import Path
import subprocess
import tempfile
from unittest import mock

import readonly_reference as reference

ROOT = reference.ROOT
CASES = [(command, readonly) for command in ['%!cat', 'read !printf X'] for readonly in [True, False]]
CASES += [(command, readonly) for command in ['write !cat', 'read !true', '0read !true', '1!cat', 'g/^a/read !printf X']
          for readonly in [True, False]]
assert len(CASES) == 14
INITIAL = 'abcdef\nnext\nlast'
real_popen = subprocess.Popen
rows, failures = [], []
output = ROOT / 'target/filter-tempname-differential.json'
with tempfile.TemporaryDirectory(prefix='rv-filter-tempname-shim-') as build:
    library = Path(build) / 'deny.so'
    subprocess.run(['cc', '-shared', '-fPIC', '-Wall', '-Wextra', '-Werror',
                    str(ROOT / 'crates/rust-vim/tests/support/filter_tempname_deny.c'),
                    '-ldl', '-o', str(library)], check=True)
    for command, readonly in CASES:
        with tempfile.TemporaryDirectory(prefix='rv-filter-tempname-') as directory:
            root = Path(directory)
            native_trace, trace = root / 'native-denied', root / 'denied'
            prelude = '' if readonly else ':set noro\r'

            def native_popen(args, *rest, **kwargs):
                if isinstance(args, (list, tuple)) and args and Path(args[0]).resolve() == Path(reference.VIM).resolve():
                    kwargs['env'] = {**kwargs.get('env', os.environ), 'LD_PRELOAD': str(library),
                                     'RV_TEST_TEMPDIR_DENY': '1', 'RV_TEST_TEMPDIR_TRACE': str(native_trace)}
                return real_popen(args, *rest, **kwargs)

            with mock.patch.object(subprocess, 'Popen', native_popen):
                expected, error, screen, raw = reference.native(
                    INITIAL, prelude, command, '', '', False, root, warning_expected=False)
            assert error == "E483: Can't get temp file name", (command, readonly, error)
            expected['readonly_warnings'] = 0
            original = list((root / 'source').read_bytes())
            source = root / 'source'
            source.write_text(INITIAL + '\n')
            program = {'commands': [], 'startup_cursor': True,
                       'keys': ':set ro\r' + prelude + ':' + command + '\r',
                       'physical_keys': True, 'setup_as_keys': True, 'key_delay_ms': 10,
                       'observed_registers': '.:/%#', 'observed_marks': reference.MARKS,
                       'observe_modified': True, 'observe_readonly_warnings': True, 'time_steps': {}}
            (root / 'program').write_text(json.dumps(program))
            actual = json.loads(subprocess.check_output([
                str(ROOT / 'target/debug/examples/ex-driver'), str(source), str(root / 'program'), '--commands'],
                env={**os.environ, 'LD_PRELOAD': str(library), 'RV_TEST_TEMPDIR_DENY': '1',
                     'RV_TEST_TEMPDIR_TRACE': str(trace)}, text=True, timeout=10))
            for state in [expected, actual]:
                state['history'] = {key: state['history'][key] for key in ['seq_cur', 'seq_last', 'save_cur', 'save_last']}
                assert state['history']['seq_cur'] == state['history']['seq_last'] == 0
                assert not state['modified'] and state['readonly_warnings'] == 0
            native_denied, denied = native_trace.read_text().splitlines(), trace.read_text().splitlines()
            assert native_denied and all(line.startswith('mkdtemp ') for line in native_denied)
            assert len(denied) == 1 and '/rust-vim-filter-' in denied[0]
            assert not Path(denied[0].split(' ', 1)[1]).exists()
            differences = [key for key in expected if expected[key] != actual[key]]
            if list(source.read_bytes()) != original:
                differences.append('source_file')
            row = {'command': command, 'readonly': readonly, 'native': expected, 'rust': actual,
                   'differences': differences, 'native_error': error, 'native_screen': screen, 'native_raw': raw,
                   'native_denied': native_denied, 'denied': denied,
                   'native_file': original, 'rust_file': list(source.read_bytes())}
            rows.append(row)
            if differences:
                failures.append(row)
            output.write_text(json.dumps({'vim_version': reference.VERSION, 'observations': rows, 'failures': failures}, ensure_ascii=False))
            print('tempname', command, readonly, differences, flush=True)
assert len(rows) == 14 and not failures, failures
print('Filter tempname: 14 injected E483 failures matched full states and source bytes')
