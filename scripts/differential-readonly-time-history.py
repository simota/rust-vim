#!/usr/bin/env python3
"""Ex earlier/laterのW10境界と中断をNativeの全状態と保存byteへ照合する。"""
import json
import subprocess
import tempfile
from pathlib import Path

from readonly_reference import ROOT, VERSION, MARKS, native as native_warning_state

PRELUDES = [
    '',
    ':set noro\rx:w\r:set ro\r',
    ':set noro\rxxx:w\r:set ro\r',
    ':set noro\rxxx3u:set ro\r',
    ':set noro\rxxx:w\ru:w\r:set ro\r',
    ':set noro\rxxxuux:w\r:set ro\r',
    ':set noro\rxxxuux:w\r2g-:w\r:set ro\r',
    ':set noro\rxxx:w\r:edit {other}\r:edit {source}\r:set ro\r',
    ':set noro\rxxx:w\r:edit {other}\r:edit {source}\rx:w\r:set ro\r',
    ':set noro\rxxx:w\r:edit {other}\r:edit {source}\rxux:w\r:set ro\r',
    ':set noro\rxxx:w\r:edit {other}\r:edit {source}\rxux:w\r2g-:w\r:set ro\r',
]
CASES = [{'prelude': prelude, 'command': command, 'interrupted': interrupted, 'warning_expected': None}
         for prelude in PRELUDES
         for command in ['earlier 1s', 'earlier 0s', 'earlier 9s', 'later 1s', 'later 0s', 'later 9s']
         for interrupted in [False, True]]
assert len(CASES) == 132
CASES.extend({'prelude': prelude, 'command': command, 'interrupted': interrupted, 'warning_expected': None}
             for prelude in [PRELUDES[i] for i in [0, 2, 3]]
             for command in ['earlier 1m', 'earlier 1h', 'earlier 1d', 'later 1m', 'later 1h', 'later 1d']
             for interrupted in [False, True])
CASES.extend({'prelude': PRELUDES[2], 'command': command, 'interrupted': interrupted, 'warning_expected': None}
             for command in ['earlier 1s|normal! x', 'earlier 0s|normal! x', 'global/./earlier 1s', 'global/./earlier 0s']
             for interrupted in [False, True])
assert len(CASES) == 176

def timestamps(entries):
    result = {}
    for entry in entries:
        result[entry['seq']] = entry['time']
        result.update(timestamps(entry.get('alt', [])))
    return result

rows, failures = [], []
output = ROOT / 'target/readonly-time-history-differential.json'
for index, case in enumerate(CASES):
    with tempfile.TemporaryDirectory(prefix='rv-w10-normal-history-') as directory:
        root = Path(directory)
        initial = 'abcdef\nnext'
        prelude = case['prelude'].format(source=root / 'source', other=root / 'other')
        native, error, screen, raw = native_warning_state(
            initial, prelude, case['command'], '', '', case['interrupted'], root, normal=False,
            warning_expected=case['warning_expected'], capture_setup=True)
        setup = native.pop('setup')
        native_warning = b'W10: Warning:' in bytes(raw)
        prefix = ':set ro\r' + prelude
        header_times = timestamps(setup['history']['entries'])
        base_time = min(header_times.values(), default=setup['history']['time_cur'] - 1 if setup['history']['time_cur'] else setup['now'])
        time_steps = {0: base_time, len(prefix): setup['now']}
        colon, sequence = False, 0
        for position, key in enumerate(prefix):
            if colon:
                if key == '\r':
                    colon = False
            elif key == ':':
                colon = True
            elif key == 'x':
                sequence += 1
                time_steps[position] = header_times.get(sequence, base_time)
        source = root / 'source'
        native_file = list(source.read_bytes())
        history = native['history']
        resume_time = max((stamp for sequence, stamp in timestamps(history['entries']).items()
                           if sequence > setup['history']['seq_last']), default=setup['now'])
        native['history'] = {key: history[key] for key in ['seq_cur', 'seq_last', 'save_cur', 'save_last', 'time_cur']}
        source.write_text(initial + '\n')
        program = {'commands': [], 'startup_cursor': True,
                   'keys': prefix + ':' + case['command'] + '\r',
                   'physical_keys': True, 'setup_as_keys': True, 'key_delay_ms': 10,
                   'interrupt_readonly_warning': case['interrupted'], 'readonly_warning_time': resume_time,
                   'observed_registers': '.:/%#', 'observed_marks': MARKS,
                   'observe_modified': True, 'observe_readonly_warnings': True, 'time_steps': time_steps}
        (root / 'program').write_text(json.dumps(program))
        actual = json.loads(subprocess.check_output([
            str(ROOT / 'target/debug/examples/ex-driver'), str(source), str(root / 'program'), '--commands'],
            text=True, timeout=10))
        actual['history'] = {key: actual['history'][key] for key in native['history']}
        differences = [key for key in native if native[key] != actual[key]]
        warning_count = actual.pop('readonly_warnings')
        if warning_count != int(native_warning):
            differences.append('readonly_warnings')
        if list(source.read_bytes()) != native_file:
            differences.append('saved_file')
        row = {'input': case, 'native': native, 'rust': actual, 'differences': differences,
               'native_file': native_file, 'rust_file': list(source.read_bytes()),
               'warning_count': warning_count, 'native_warning': native_warning, 'native_setup': setup, 'time_steps': time_steps, 'resume_time': resume_time, 'native_history': history, 'native_error': error, 'native_screen': screen, 'native_raw': raw}
        rows.append(row)
        if differences:
            failures.append(row)
            if len(failures) == 1:
                (ROOT / 'target/readonly-time-history-first-failure.json').write_text(json.dumps(row, ensure_ascii=False))
        output.write_text(json.dumps({'vim_version': VERSION, 'observations': rows,
                                      'failures': failures}, ensure_ascii=False))
        if index % 5 == 0 or differences:
            print('readonly history', index + 1, '/', len(CASES), differences, flush=True)
assert len(rows) == 176
assert not failures, [(row['input'], row['differences']) for row in failures]
print('Readonly Ex time history: 176 full states/undo counters/saved bytes matched', flush=True)
