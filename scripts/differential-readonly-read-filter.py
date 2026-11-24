#!/usr/bin/env python3
"""read/filterのW10中断をNativeの全状態と保存byteへ照合する。"""
import json
import subprocess
import tempfile
from pathlib import Path

from readonly_reference import ROOT, VERSION, MARKS, native as native_warning_state

KINDS = ['read', 'read-zero', 'read-bar', 'read-global', 'read-shell', 'filter-all', 'filter-line', 'read-shell-zero']
CASES = [{'kind': kind, 'interrupted': interrupted} for kind in KINDS for interrupted in [False, True]]
assert len(CASES) == 16
for initial in ['', '日本語\n次の行\n終', '  abc\n   next\nlast']:
    for kind in KINDS:
        for interrupted in [False, True]:
            CASES.append({'kind': kind, 'initial': initial, 'interrupted': interrupted})
assert len(CASES) == 64
for kind in ['read-binary', 'read-encoding', 'read-edit', 'read-missing', 'shell-empty', 'filter-empty', 'pipe-read', 'pipe-filter', 'anonymous']:
    for interrupted in [False, True]:
        CASES.append({'kind': kind, 'interrupted': interrupted})
assert len(CASES) == 82
for kind in ['read-current', 'read-current-bar', 'read-self', 'read-self-bar', 'read-diagnostic', 'read-diagnostic-bar', 'read-resolved', 'read-resolved-bar', 'read-resolved-diagnostic', 'read-resolved-diagnostic-bar']:
    for interrupted in [False, True]:
        CASES.append({'kind': kind, 'interrupted': interrupted})
assert len(CASES) == 102
CASES.extend({'kind': kind, 'interrupted': interrupted, 'no_alternate_read': True}
             for kind in ['read', 'read-self'] for interrupted in [False, True])
assert len(CASES) == 106
CASES.extend({'kind': kind, 'interrupted': interrupted, 'adopt_read_name': True}
             for kind in ('read', 'read-missing', 'read-shell') for interrupted in (False, True))
assert len(CASES) == 112
rows, failures = [], []
output = ROOT / 'target/readonly-read-filter-differential.json'
for index, case in enumerate(CASES):
    with tempfile.TemporaryDirectory(prefix='rv-w10-read-filter-') as directory:
        root = Path(directory)
        initial = case.get('initial', 'abcdef\nnext\nlast')
        other = root / 'other'
        other.write_text('added\nline\n')
        kind = case['kind']
        command = {
            'read': 'read ' + str(other), 'read-zero': '0read ' + str(other),
            'read-bar': 'read ' + str(other) + '|normal! x', 'read-global': 'g/^a/read ' + str(other),
            'read-shell': r"read !printf 'added\n'", 'filter-all': r"%!printf 'added\n'",
            'filter-line': r"1!printf 'added\n'", 'read-shell-zero': r"0read !printf 'added\n'",
            'read-binary': 'read ++bin ' + str(other), 'read-encoding': 'read ++enc=latin1 ' + str(other),
            'read-edit': 'read ++edit ' + str(other), 'read-missing': 'read ' + str(root / 'missing'),
            'shell-empty': 'read !true', 'filter-empty': '%!true',
            'read-current': 'read', 'read-current-bar': 'read|normal! x',
            'read-self': 'read %', 'read-self-bar': 'read %|normal! x',
            'read-diagnostic': r'read %:s/\(/X/', 'read-diagnostic-bar': r'read %:s/\(/X/|normal! x',
            'read-resolved': 'read %:p', 'read-resolved-bar': 'read %:p|normal! x',
            'read-resolved-diagnostic': r'read %:s/\(/X/:p', 'read-resolved-diagnostic-bar': r'read %:s/\(/X/:p|normal! x',
            'pipe-read': r"read !printf 'added\n'", 'pipe-filter': r"%!printf 'added\n'", 'anonymous': 'read',
        }[kind]
        prelude = ':set nostmp\r' if kind.startswith('pipe-') else (':enew\r:set ro\r' if kind == 'anonymous' else '')
        if case.get('no_alternate_read'):
            prelude += ':set cpo-=a\r'
        if case.get('adopt_read_name'):
            prelude += ':enew\r:set ro cpo+=f\r'
        native, error, screen, raw = native_warning_state(
            initial, prelude, command, '', '', case['interrupted'], root, normal=False, warning_expected=(kind != 'read-global' or any(line.startswith('a') for line in initial.split('\n'))),
            after_interrupt=case.get('after_interrupt', ''))
        source = root / 'source'
        native_file = list(source.read_bytes())
        history = native['history']
        native['history'] = {key: history[key] for key in ['seq_cur', 'seq_last', 'save_cur', 'save_last']}
        native['readonly_warnings'] = int(b'W10: Warning:' in bytes(raw))
        source.write_text(initial + '\n')
        program = {'commands': [], 'startup_cursor': True,
                   'keys': ':set ro\r' + prelude + ':' + command + '\r' + case.get('after_interrupt', ''),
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
                (ROOT / 'target/readonly-read-filter-first-failure.json').write_text(json.dumps(row, ensure_ascii=False))
        output.write_text(json.dumps({'vim_version': VERSION, 'observations': rows,
                                      'failures': failures}, ensure_ascii=False))
        if index % 5 == 0 or differences:
            print('readonly read/filter', index + 1, '/', len(CASES), differences, flush=True)
assert len(rows) == len(CASES)
assert not failures, [(row['input'], row['differences']) for row in failures]
print(f'Readonly read/filter: {len(CASES)} full states/undo counters/saved bytes matched', flush=True)
