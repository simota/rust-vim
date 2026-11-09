#!/usr/bin/env python3
"""Ex行編集のW10中断をNativeの全状態と保存byteへ照合する。"""
import json
import subprocess
import tempfile
from pathlib import Path

from readonly_reference import ROOT, VERSION, MARKS, native as native_warning_state

CASES = []
for command in ['delete', '%delete', '2delete', 'delete a', 'yank', '1move$', '1copy$', '1move1']:
    for interrupted in [False, True]:
        CASES.append({'prelude': '', 'command': command, 'interrupted': interrupted})
assert len(CASES) == 16
for initial in ['  abc\n   def\nlast', '日本語\n次の行\n終', '\nnext\nlast', '', 'a\nb\nc\nd\ne']:
    for command in ['delete', '%delete', 'yank', '1move$', '$move0', '1copy$', '$copy0', '1move1']:
        for interrupted in [False, True]:
            CASES.append({'initial': initial, 'prelude': '', 'command': command, 'interrupted': interrupted})
assert len(CASES) == 96
for prelude, command in [
    ('', 'delete _'), ('', 'delete a 2'), ('', '2,3delete'),
    ('', '1copy$|normal! x'), ('', '1move$|normal! x'), ('', 'delete|normal! x'),
    ('', 'g/./delete'), ('', 'g/^a/copy$'), ('', 'g/^a/move$'),
    (':nnoremap Q :delete<CR>\r', 'normal Q'),
    (':set noro\rGma2Gmbgg:set ro\r', '$move0'),
    (':set noro\rGma2Gmbgg:set ro\r', '1move$'),
]:
    for interrupted in [False, True]:
        CASES.append({'prelude': prelude, 'command': command, 'interrupted': interrupted})
assert len(CASES) == 120
for command in ['1move$', '$move0', '2copy0', '2delete']:
    for after in ['u', 'u\x12', ':w!\ru', ':w!\ru\x12']:
        CASES.append({'prelude': ':set noro\rGma2Gmbgg:set ro\r', 'command': command,
                      'interrupted': True, 'after_interrupt': after})
assert len(CASES) == 136
for command in ['1copy$p', '1copy$l', '1copy$#', '1move$p', '1move$l', '1move$#']:
    for interrupted in [False, True]:
        CASES.append({'prelude': '', 'command': command, 'interrupted': interrupted})
assert len(CASES) == 148
rows, failures = [], []
output = ROOT / 'target/readonly-ex-lines-differential.json'
for index, case in enumerate(CASES):
    with tempfile.TemporaryDirectory(prefix='rv-w10-ex-lines-') as directory:
        root = Path(directory)
        initial = case.get('initial', 'abcdef\nnext\nlast')
        native, error, screen, raw = native_warning_state(
            initial, case['prelude'], case['command'], '', '', case['interrupted'], root, normal=False, warning_expected=None,
            after_interrupt=case.get('after_interrupt', ''))
        source = root / 'source'
        native_file = list(source.read_bytes())
        history = native['history']
        native['history'] = {key: history[key] for key in ['seq_cur', 'seq_last', 'save_cur', 'save_last']}
        native['readonly_warnings'] = int(b'W10: Warning:' in bytes(raw))
        source.write_text(initial + '\n')
        program = {'commands': [], 'startup_cursor': True,
                   'keys': ':set ro\r' + case['prelude'] + ':' + case['command'] + '\r' + case.get('after_interrupt', ''),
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
        if list(source.read_bytes()) != native_file:
            differences.append('saved_file')
        row = {'input': case, 'native': native, 'rust': actual, 'differences': differences,
               'native_file': native_file, 'rust_file': list(source.read_bytes()),
               'native_history': history, 'native_error': error, 'native_screen': screen, 'native_raw': raw}
        rows.append(row)
        if differences:
            failures.append(row)
            if len(failures) == 1:
                (ROOT / 'target/readonly-ex-lines-first-failure.json').write_text(json.dumps(row, ensure_ascii=False))
        output.write_text(json.dumps({'vim_version': VERSION, 'observations': rows,
                                      'failures': failures}, ensure_ascii=False))
        if index % 5 == 0 or differences:
            print('readonly Ex lines', index + 1, '/', len(CASES), differences, flush=True)
assert len(rows) == 148
assert not failures, [(row['input'], row['differences']) for row in failures]
print('Readonly Ex lines: 148 full states/undo counters/saved bytes matched', flush=True)
