#!/usr/bin/env python3
"""Normal編集のW10中断をNativeの全状態と保存byteへ照合する。"""
import json
import subprocess
import tempfile
from pathlib import Path

from readonly_reference import ROOT, VERSION, MARKS, native as native_warning_state

CASES = []
OPERATIONS = [('', command) for command in [
    'dd', 'dw', 'd$', 'dG', 'ccZ\x1b', 'cwZ\x1b', 'c$Z\x1b',
    'sZ\x1b', 'CZ\x1b', 'SZ\x1b', 'J', '2J', 'rX', '~', 'guw', 'gUw', 'g~~']]
OPERATIONS += [('yy', 'p'), ('yy', 'P'), ('x:w\r', '.')]
for prelude, command in OPERATIONS:
    for interrupted in [False, True]:
        CASES.append({'prelude': ':set noro\r' + prelude + ':set ro\r',
                      'command': command, 'interrupted': interrupted})
assert len(CASES) == 40
for initial in ['  foo bar\n   baz\nlast', '日本語\n次の行\n終', '\nnext\nlast', '']:
    for prelude, command in [('', 'dd'), ('', 'dw'), ('', 'ccZ\x1b'), ('', 'cwZ\x1b'),
                             ('', 'd$'), ('', '2dd'), ('j', 'dk'), ('j', 'dgg'),
                             ('', 'ciwZ\x1b'), ('', 'rX'), ('yy', 'p'), ('yy', 'P')]:
        for interrupted in [False, True]:
            CASES.append({'initial': initial, 'prelude': ':set noro\r' + prelude + ':set ro\r',
                          'command': command, 'interrupted': interrupted})
assert len(CASES) == 136
for prelude, command in [
    ('yl', 'p'), ('yl', 'P'), ('y$', 'p'), ('y$', 'P'),
    ('"ayy', '"ap'), ('"ayy', '"aP'), ('"ayl', '"ap'), ('"ayl', '"aP'),
    ('', '"_dw'), ('', '"_ccZ\x1b'), ('', '"_x'), ('', '"_p'),
    ('', 'vld'), ('', 'vlcZ\x1b'), ('', 'Vd'), ('', 'VcZ\x1b'),
    ('', 'd/next\r'), ('', 'c/next\rZ\x1b'),
    ('', ':normal! dd\r'), ('', ':normal! cwZ\x1b\r'),
    ('', ':g/./normal! dd\r'), ('', ':g/./normal! gUw\r'),
    (':nnoremap Q dd\r', 'Q'), (':nnoremap Q cwZ<Esc>\r', 'Q'),
]:
    for interrupted in [False, True]:
        CASES.append({'prelude': ':set noro\r' + prelude + ':set ro\r',
                      'command': command, 'interrupted': interrupted})
assert len(CASES) == 184
rows, failures = [], []
output = ROOT / 'target/readonly-normal-edits-differential.json'
for index, case in enumerate(CASES):
    with tempfile.TemporaryDirectory(prefix='rv-w10-normal-history-') as directory:
        root = Path(directory)
        initial = case.get('initial', 'abcdef\nnext\nlast')
        native, error, screen, raw = native_warning_state(
            initial, case['prelude'], case['command'], '', '', case['interrupted'], root, normal=True, warning_expected=None)
        source = root / 'source'
        native_file = list(source.read_bytes())
        history = native['history']
        native['history'] = {key: history[key] for key in ['seq_cur', 'seq_last', 'save_cur', 'save_last']}
        native['readonly_warnings'] = int(b'W10: Warning:' in bytes(raw))
        source.write_text(initial + '\n')
        program = {'commands': [], 'startup_cursor': True,
                   'keys': ':set ro\r' + case['prelude'] + case['command'],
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
                (ROOT / 'target/readonly-normal-edits-first-failure.json').write_text(json.dumps(row, ensure_ascii=False))
        output.write_text(json.dumps({'vim_version': VERSION, 'observations': rows,
                                      'failures': failures}, ensure_ascii=False))
        if index % 5 == 0 or differences:
            print('readonly normal edits', index + 1, '/', len(CASES), differences, flush=True)
assert len(rows) == 184
assert not failures, [(row['input'], row['differences']) for row in failures]
print('Readonly normal edits: 184 full states/undo counters/saved bytes matched', flush=True)
