#!/usr/bin/env python3
"""filterの実write/fsync/close失敗と完了前の子起動をNativeへ照合する。"""
import json
import os
from pathlib import Path
import subprocess
import tempfile
from unittest import mock

import readonly_reference as reference

ROOT = reference.ROOT
FAULTS = ['write', 'partial', 'fsync', 'close', 'write+fsync', 'write+close', 'fsync+close', 'partial+fsync']
CASES = [(command, readonly, fault) for command in ['%!cat', '1!cat', '1write !cat']
         for readonly in [True, False] for fault in ['write', 'partial']]
for fault in FAULTS:
    for command in ['1!cat', '1write !cat', '%!cat']:
        for readonly in [True, False]:
            case = (command, readonly, fault)
            if case not in CASES:
                CASES.append(case)
assert len(CASES) == 48
CASES = [(*case, False) for case in CASES]
CASES += [(command, True, fault, True) for command in ['1!cat', '1write !cat'] for fault in ['write', 'fsync']]
assert len(CASES) == 52
CASES += [(command, readonly, fault, False) for command in ['g/^a/1!cat', 'g/^a/1write !cat']
          for readonly in [True, False] for fault in ['write', 'fsync', 'close']]
assert len(CASES) == 64
INITIAL = 'abcdef\nnext\nlast'
rows, failures = [], []
output = ROOT / 'target/filter-input-failures-differential.json'
real_popen = subprocess.Popen


def trace(path):
    return [dict(zip(['stage', 'action', 'pid', 'count', 'path'], line.split('\t', 4)))
            for line in path.read_text().splitlines()] if path.exists() else []


with tempfile.TemporaryDirectory(prefix='rv-filter-input-shim-') as build:
    library = Path(build) / 'fault.so'
    subprocess.run(['cc', '-shared', '-fPIC', '-Wall', '-Wextra', '-Werror',
                    str(ROOT / 'crates/rust-vim/tests/support/filter_input_failure.c'),
                    '-ldl', '-o', str(library)], check=True)
    for command, readonly, fault, no_eol in CASES:
        with tempfile.TemporaryDirectory(prefix='rv-filter-input-') as directory:
            root = Path(directory)
            native_trace, rust_trace = root / 'native-trace', root / 'rust-trace'
            child = root / 'child'
            script = command + '; touch ' + str(child)
            prelude = '' if readonly else ':set noro\r'
            after = ''
            if no_eol:
                (root / 'marker').write_bytes(b'marker')
                prelude = ':set noro\r:0read ' + str(root / 'marker') + '\r:set bin ro\r'
                after = ':1write! ++bin ' + str(root / 'copy') + '\r'


            def native_popen(args, *rest, **kwargs):
                if isinstance(args, (list, tuple)) and args and Path(args[0]).resolve() == Path(reference.VIM).resolve():
                    args = list(args)
                    args[1:1] = ['--cmd', "let g:tmp=tempname() | let $RV_TEST_NATIVE_FILTER_DIR=fnamemodify(g:tmp, ':h')"]
                    kwargs['env'] = {**kwargs.get('env', os.environ), 'LD_PRELOAD': str(library),
                                     'RV_TEST_FILTER_INPUT_FAULT': fault, 'RV_TEST_FILTER_INPUT_TRACE': str(native_trace)}
                return real_popen(args, *rest, **kwargs)

            with mock.patch.object(subprocess, 'Popen', native_popen):
                expected, error, screen, raw = reference.native(
                    INITIAL, prelude, script, '', after, False, root, warning_expected=False)
            assert not child.exists(), (command, readonly, fault, 'Native child')
            native_calls = trace(native_trace)
            expected_steps = [('write', 'partial'), ('write', 'fail')] if 'partial' in fault else [('write', 'fail' if 'write' in fault else 'pass')]
            expected_steps += [('fsync', 'fail' if 'fsync' in fault else 'pass'), ('close', 'fail' if 'close' in fault else 'pass')]
            assert [(call['stage'], call['action']) for call in native_calls] == expected_steps, (command, fault, native_calls)
            assert len({call['pid'] for call in native_calls}) == 1
            native_path = native_calls[0]['path']
            assert error == "E482: Can't create file " + native_path
            expected_error = 'E512: Close failed' if 'close' in fault else ('E667: Fsync failed' if 'fsync' in fault else 'E514: write error (file system full?)')
            assert expected_error.encode() in bytes(raw), (fault, [''.join(row).rstrip() for row in screen['grid']])
            assert b'WARNING: Original file may be lost or damaged' in bytes(raw)
            original = list((root / 'source').read_bytes())
            native_saved = list((root / 'copy').read_bytes()) if no_eol else None
            (root / 'copy').unlink(missing_ok=True)
            expected['readonly_warnings'] = 0
            source = root / 'source'
            source.write_text(INITIAL + '\n')
            program = {'commands': [], 'startup_cursor': True,
                       'keys': ':set ro\r' + prelude + ':' + script + '\r' + after,
                       'physical_keys': True, 'setup_as_keys': True, 'key_delay_ms': 10,
                       'observed_registers': '.:/%#', 'observed_marks': reference.MARKS,
                       'observe_modified': True, 'observe_readonly_warnings': True, 'time_steps': {}}
            (root / 'program').write_text(json.dumps(program))
            stdout = subprocess.check_output([
                str(ROOT / 'target/debug/examples/ex-driver'), str(source), str(root / 'program'), '--commands'],
                env={**os.environ, 'LD_PRELOAD': str(library), 'RV_TEST_FILTER_INPUT_FAULT': fault,
                     'RV_TEST_FILTER_INPUT_TRACE': str(rust_trace)}, text=True, timeout=10)
            actual = json.loads(stdout.splitlines()[-1])
            calls = trace(rust_trace)
            for state in [expected, actual]:
                state['history'] = {key: state['history'][key] for key in ['seq_cur', 'seq_last', 'save_cur', 'save_last']}
            differences = [key for key in expected if expected[key] != actual[key]]
            rust_saved = list((root / 'copy').read_bytes()) if no_eol else None
            if rust_saved != native_saved:
                differences.append('saved_file')
            if child.exists():
                differences.append('child_started')
            if [(call['stage'], call['action']) for call in calls] != expected_steps:
                differences.append('input_io_sequence')
            if list(source.read_bytes()) != original:
                differences.append('source_file')
            if calls and Path(calls[0]['path']).parent.exists():
                differences.append('private_directory_leaked')
            row = {'command': command, 'readonly': readonly, 'fault': fault, 'script': script,
                   'native': expected, 'rust': actual, 'differences': differences, 'native_error': error,
                   'native_screen': screen, 'native_raw': raw, 'native_calls': native_calls, 'calls': calls,
                   'native_file': original, 'rust_file': list(source.read_bytes()),
                   'rust_child': child.exists(), 'rust_stdout': stdout, 'no_eol': no_eol, 'native_saved': native_saved, 'rust_saved': rust_saved}
            rows.append(row)
            if differences:
                failures.append(row)
            output.write_text(json.dumps({'vim_version': reference.VERSION, 'observations': rows, 'failures': failures}, ensure_ascii=False))
            print('filter input', command, readonly, fault, differences, flush=True)
assert len(rows) == 64
assert not failures, [(row['command'], row['readonly'], row['fault'], row['differences']) for row in failures]
print('Filter input: 64 injected write/fsync/close sequences matched full states and source bytes')
