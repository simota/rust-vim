#!/usr/bin/env python3
"""無名バッファのファイル名展開を固定Vimの端末と保存バイトで確かめる。"""
import importlib.util
import json
import os
from pathlib import Path
import tempfile

helper = Path(__file__).with_name('pty-global-read-report.py')
spec = importlib.util.spec_from_file_location('report', helper)
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.OTHER = b'independent\n'
output = Path(os.environ.get('RV_UNNAMED_FILE_OPERATIONS',
                             report.ROOT / 'target/unnamed-filename-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)

initial = b'abc\nnext\nlast\n'
unnamed = b':enew\r'
changed = unnamed + b':normal! iX\r'
edited = b'X\n'
part = b'added\n'
written = '"{cwd}/out" [New] 1L, 2B written'
loaded = '"{cwd}/part" 1L, 6B'
empty_name = 'E499: Empty file name for \'%\' or \'#\', only works with ":p:h"'
missing_alternate = "E194: No alternate file name to substitute for '#'"
no_filename = 'E32: No file name'
acknowledgement = 'Press ENTER or type command to continue'
cases = [
    ('write-current', changed, b':write %:p:h/out\r', written, edited, edited),
    ('write-number', changed, b':write #2:p:h/out\r', written, edited, edited),
    ('write-current-space', changed, b':write %:p:h/out\r', written, edited, edited),
    ('read-current', changed, b':read %:p:h/part\r', loaded, edited + part, None),
    ('read-adopts', changed + b':set cpo+=f\r', b':read %:p:h/part\r', loaded, edited + part, None),
    ('read-adopts-no-a', changed + b':set cpo-=a cpo+=f\r',
     b':read %:p:h/part\r', loaded, edited + part, None),
    ('edit-current', unnamed, b':edit %:p:h/part\r', loaded, part, None),
    ('invalid-current', changed, b':write %:p/out\r', empty_name, edited, None),
    ('missing-number', changed, b':write #99\r', missing_alternate, edited, None),
    ('missing-alternate', b'gg', b':write #\r', missing_alternate, initial, None),
    ('missing-alternate-zero', b'gg', b':write #0\r', missing_alternate, initial, None),
    ('read-unnamed', unnamed, b':read\r', no_filename, b'', None),
    ('read-unnamed-readonly', unnamed + b':set ro\r', b':read\r', acknowledgement, b'', None),
]

rows = []
for name, prelude, command, footer, expected, expected_output in cases:
    row = {'name': name}
    warning = name == 'read-unnamed-readonly'
    write_back = name.startswith('read-adopts')
    for side, native in [('native', True), ('rust', False)]:
        with tempfile.TemporaryDirectory(prefix='rv-unnamed-name-') as directory:
            cwd = Path(directory)
            if name == 'write-current-space':
                cwd = cwd / 'two words'
                cwd.mkdir()
            (cwd / 'part').write_bytes(part)
            expected_footer = footer.format(cwd=cwd)
            value = report.observe(
                (name, initial, prelude, command, warning), b'', native, cwd=cwd,
                ready=lambda screen: screen['rows'][-1] == expected_footer,
                following=[b':write!\r'] if write_back else (),
            )
            if warning:
                assert value['post']['rows'][-3:] == [report.WARNING, no_filename, acknowledgement]
            target = cwd / 'out'
            contents = target.read_bytes() if target.is_file() else None
            assert (cwd / 'part').read_bytes() == (expected if write_back else part), (name, side)
            assert bytes(value['saved']) == expected, (name, side)
            assert contents == expected_output, (name, side, contents)
            assert bytes(value['source']) == initial, (name, side)
            assert value['exit'] == 0 and value['restored'], (name, side)
            for phase in ('post', 'acknowledged'):
                value[phase]['rows'] = [line.replace(str(cwd), '<cwd>')
                                        for line in value[phase]['rows']]
            row[side] = value
    fields = ('post', 'acknowledged', 'source', 'saved', 'exit', 'restored')
    row['differences'] = [field for field in fields if row['native'][field] != row['rust'][field]]
    rows.append(row)
    output.write_text(json.dumps(rows, ensure_ascii=False))
    print(name, row['differences'], flush=True)
assert not any(row['differences'] for row in rows)
print(f'Unnamed filenames: {len(rows)} Native/Main PTY pairs matched', flush=True)
