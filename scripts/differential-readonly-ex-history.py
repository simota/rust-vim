#!/usr/bin/env python3
"""Ex earlier/laterのW10境界と中断をNativeの全状態と保存byteへ照合する。"""
import json
import subprocess
import tempfile
from pathlib import Path

from readonly_reference import ROOT, VERSION, MARKS, native as native_warning_state

CASES = []
for prelude, later_available, earlier_available in [
    ('', False, True),
    (':set noro\rx:w\r:set ro\r', False, True),
    (':set noro\rxxx:w\r:set ro\r', False, True),
    (':set noro\rxxx3u:set ro\r', True, True),
    (':set noro\rxxx:w\ru:w\r:set ro\r', True, True),
    (':set noro\rxxxuux:w\r:set ro\r', False, True),
    (':set noro\rxxxuux:w\r2g-:w\r:set ro\r', True, True),
    (':set noro\rxxx:w\r:edit {other}\r:edit {source}\r:set ro\r', False, False),
    (':set noro\rxxx:w\r:edit {other}\r:edit {source}\rx:w\r:set ro\r', False, True),
    (':set noro\rxxx:w\r:edit {other}\r:edit {source}\rxux:w\r:set ro\r', False, True),
    (':set noro\rxxx:w\r:edit {other}\r:edit {source}\rxux:w\r2g-:w\r:set ro\r', True, False),
]:
    for command in ['earlier', 'earlier 2', 'earlier 9', 'earlier 0', 'later', 'later 2', 'later 9', 'later 0']:
        for interrupted in [False, True]:
            CASES.append({'prelude': prelude, 'command': command, 'interrupted': interrupted,
                          'warning_expected': (earlier_available or later_available) if command.endswith(' 0') else ((command.startswith('earlier') and (earlier_available or command.endswith(' 9'))) or (command.startswith('later') and later_available))})
assert len(CASES) == 176
for case in CASES[::16]:
    for interrupted in [False, True]:
        CASES.append({'prelude': case['prelude'], 'command': 'undo',
                      'interrupted': interrupted, 'warning_expected': True})
assert len(CASES) == 198
CASES.extend({'prelude': ':set noro\rxxx:w\r:set ro\r', 'command': command,
              'interrupted': interrupted, 'warning_expected': True}
             for command in ['undo|normal! x', 'earlier 9|normal! x', 'global/./undo', 'global/./earlier 9']
             for interrupted in [False, True])
assert len(CASES) == 206
rows, failures = [], []
output = ROOT / 'target/readonly-ex-history-differential.json'
for index, case in enumerate(CASES):
    with tempfile.TemporaryDirectory(prefix='rv-w10-normal-history-') as directory:
        root = Path(directory)
        initial = 'abcdef\nnext'
        prelude = case['prelude'].format(source=root / 'source', other=root / 'other')
        native, error, screen, raw = native_warning_state(
            initial, prelude, case['command'], '', '', case['interrupted'], root, normal=False,
            warning_expected=case['warning_expected'])
        source = root / 'source'
        native_file = list(source.read_bytes())
        history = native['history']
        native['history'] = {key: history[key] for key in ['seq_cur', 'seq_last', 'save_cur', 'save_last']}
        source.write_text(initial + '\n')
        program = {'commands': [], 'startup_cursor': True,
                   'keys': ':set ro\r' + prelude + ':' + case['command'] + '\r',
                   'physical_keys': True, 'setup_as_keys': True, 'key_delay_ms': 10,
                   'interrupt_readonly_warning': case['interrupted'],
                   'observed_registers': '.:/%#', 'observed_marks': MARKS,
                   'observe_modified': True, 'observe_readonly_warnings': True, 'time_steps': {}}
        (root / 'program').write_text(json.dumps(program))
        actual = json.loads(subprocess.check_output([
            str(ROOT / 'target/debug/examples/ex-driver'), str(source), str(root / 'program'), '--commands'],
            text=True, timeout=10))
        actual['history'] = {key: actual['history'][key] for key in native['history']}
        differences = [key for key in native if native[key] != actual[key]]
        warning_count = actual.pop('readonly_warnings')
        if warning_count != int(case['warning_expected']):
            differences.append('readonly_warnings')
        if list(source.read_bytes()) != native_file:
            differences.append('saved_file')
        row = {'input': case, 'native': native, 'rust': actual, 'differences': differences,
               'native_file': native_file, 'rust_file': list(source.read_bytes()),
               'warning_count': warning_count, 'native_history': history, 'native_error': error, 'native_screen': screen, 'native_raw': raw}
        rows.append(row)
        if differences:
            failures.append(row)
            if len(failures) == 1:
                (ROOT / 'target/readonly-ex-history-first-failure.json').write_text(json.dumps(row, ensure_ascii=False))
        output.write_text(json.dumps({'vim_version': VERSION, 'observations': rows,
                                      'failures': failures}, ensure_ascii=False))
        if index % 5 == 0 or differences:
            print('readonly history', index + 1, '/', len(CASES), differences, flush=True)
assert len(rows) == 206
assert not failures, [(row['input'], row['differences']) for row in failures]
print('Readonly Ex history: 206 full states/undo counters/saved bytes matched', flush=True)
