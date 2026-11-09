#!/usr/bin/env python3
"""silent mappingのW10中断をNativeの全状態と保存byteへ照合する。"""
import json
import subprocess
import tempfile
from pathlib import Path

from readonly_reference import ROOT, VERSION, MARKS, native as native_warning_state

MAPPINGS = [('read-empty', ':read !true<CR>'), ('read-zero-empty', ':0read !true<CR>'),
            ('read', ':read !printf X<CR>'), ('filter-empty', ':%!true<CR>'),
            ('delete', 'x'), ('insert-empty', 'i<Esc>'), ('substitute', ':%s/a/A/g<CR>')]
CASES = [{'kind': kind, 'rhs': rhs, 'interrupted': interrupted}
         for interrupted in [False, True] for kind, rhs in MAPPINGS]
assert len(CASES) == 14
rows, failures = [], []
output = ROOT / 'target/readonly-silent-mapping-differential.json'
for index, case in enumerate(CASES):
    with tempfile.TemporaryDirectory(prefix='rv-w10-read-filter-') as directory:
        root = Path(directory)
        initial = case.get('initial', 'abcdef\nnext\nlast')
        prelude = ':nnoremap <silent> Q ' + case['rhs'] + '\r'
        native, error, screen, raw = native_warning_state(
            initial, prelude, 'Q', '', '', case['interrupted'], root, normal=True)
        source = root / 'source'
        native_file = list(source.read_bytes())
        history = native['history']
        native['history'] = {key: history[key] for key in ['seq_cur', 'seq_last', 'save_cur', 'save_last']}
        native['readonly_warnings'] = int(b'W10: Warning:' in bytes(raw))
        assert native['readonly_warnings'] == 1, case
        source.write_text(initial + '\n')
        program = {'commands': [], 'startup_cursor': True,
                   'keys': ':set ro\r' + prelude + 'Q',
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
                (ROOT / 'target/readonly-silent-mapping-first-failure.json').write_text(json.dumps(row, ensure_ascii=False))
        output.write_text(json.dumps({'vim_version': VERSION, 'observations': rows,
                                      'failures': failures}, ensure_ascii=False))
        if index % 5 == 0 or differences:
            print('readonly silent mapping', index + 1, '/', len(CASES), differences, flush=True)
assert len(rows) == 14
assert not failures, [(row['input'], row['differences']) for row in failures]
print('Readonly silent mappings: 14 full states/undo counters/saved bytes matched', flush=True)
