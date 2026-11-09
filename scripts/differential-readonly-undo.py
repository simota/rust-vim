#!/usr/bin/env python3
"""Normal undo/redoのW10中断をNativeの全状態と保存byteへ照合する。"""
import json
import subprocess
import tempfile
from pathlib import Path

from readonly_reference import ROOT, VERSION, MARKS, native as native_warning_state

CASES = []
for prelude in [
    '',
    ':set noro\rx:w\r:set ro\r',
    ':set noro\rxxx:w\r:set ro\r',
    ':set noro\rxxx3u:set ro\r',
    ':set noro\rxxx:w\ru:w\r:set ro\r',
]:
    for command in ['u', '2u', '9u', '\x12', '2\x12', '9\x12']:
        for interrupted in [False, True]:
            CASES.append({'prelude': prelude, 'command': command, 'interrupted': interrupted})
assert len(CASES) == 60
rows, failures = [], []
output = ROOT / 'target/readonly-undo-differential.json'
for index, case in enumerate(CASES):
    with tempfile.TemporaryDirectory(prefix='rv-w10-normal-history-') as directory:
        root = Path(directory)
        initial = 'abcdef\nnext'
        native, error, screen, raw = native_warning_state(
            initial, case['prelude'], case['command'], '', '', case['interrupted'], root, normal=True)
        source = root / 'source'
        native_file = list(source.read_bytes())
        history = native['history']
        native['history'] = {key: history[key] for key in ['seq_cur', 'seq_last', 'save_cur', 'save_last']}
        source.write_text(initial + '\n')
        program = {'commands': [], 'startup_cursor': True,
                   'keys': ':set ro\r' + case['prelude'] + case['command'],
                   'physical_keys': True, 'setup_as_keys': True, 'key_delay_ms': 10,
                   'interrupt_readonly_warning': case['interrupted'],
                   'observed_registers': '.:/%#', 'observed_marks': MARKS,
                   'observe_modified': True, 'time_steps': {}}
        (root / 'program').write_text(json.dumps(program))
        actual = json.loads(subprocess.check_output([
            str(ROOT / 'target/debug/examples/ex-driver'), str(source), str(root / 'program'), '--commands'],
            text=True, timeout=10))
        actual['history'] = {key: actual['history'][key] for key in native['history']}
        differences = [key for key in native if native[key] != actual[key]]
        if list(source.read_bytes()) != native_file:
            differences.append('saved_file')
        row = {'input': case, 'native': native, 'rust': actual, 'differences': differences,
               'native_file': native_file, 'rust_file': list(source.read_bytes()),
               'native_history': history, 'native_error': error, 'native_screen': screen, 'native_raw': raw}
        rows.append(row)
        if differences:
            failures.append(row)
            if len(failures) == 1:
                (ROOT / 'target/readonly-undo-first-failure.json').write_text(json.dumps(row, ensure_ascii=False))
        output.write_text(json.dumps({'vim_version': VERSION, 'observations': rows,
                                      'failures': failures}, ensure_ascii=False))
        if index % 5 == 0 or differences:
            print('readonly undo', index + 1, '/', len(CASES), differences, flush=True)
assert len(rows) == 60
assert not failures, [(row['input'], row['differences']) for row in failures]
print('Readonly undo: 60 full states/undo counters/saved bytes matched', flush=True)
