#!/usr/bin/env python3
"""isfname と isident の原バイト入力と設定結果を固定Vimへ照合する。"""
import importlib.util
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
VIM = shutil.which('vim')
assert subprocess.check_output([VIM, '--version'], text=True).startswith('VIM - Vi IMproved 8.2 ')
DRIVER = Path(os.environ.get('RV_EX_DRIVER', ROOT / 'target/debug/examples/ex-driver')).resolve()
OUTPUT = Path(os.environ.get('RV_CHAR_OPTION_OBSERVATIONS', ROOT / 'target/character-option-bytes.json'))


def native_hex(value):
    return '"' + ''.join('\\x%02x' % b for b in value) + '"'


def over(number):
    return bytes((0xc0 | (number >> 6), 0x80 | (number & 63)))


VALUES = [
    ('standalone-high',b'\xff'), ('standalone-c1',b'\x80'), ('last-legal','ÿ'.encode()),
    ('non-scalar',b'\xed\xa0\x80'), ('beyond-unicode',b'\xf4\x90\x80\x80'),
    ('truncated',b'\xc3'), ('following-raw',b'\xff,\x80'),
    ('overlong-digit',over(ord('7'))), ('overlong-comma',over(ord(','))),
    ('overlong-range',b'a'+over(ord('-'))+b'c'), ('overlong-caret',over(ord('^'))+b'a'),
    ('overlong-comma-separator',b'a'+over(ord(','))+b'b'),
    ('overlong-whitespace',b'a,'+over(ord(' '))+b'b'),
    ('overlong-caret-single',over(ord('^'))), ('overlong-nul',over(0)),
    ('overlong-alpha',over(ord('@'))), ('overlong-alpha-range',over(ord('@'))+b'-@'),
    ('overlong-start',over(ord('7'))+b'-90'), ('overlong-end',b'10-'+over(ord('7'))),
    ('large-wrap',b'4294967393'), ('large-range',b'4294967393-4294967395'),
    ('long-max',b'9223372036854775807'), ('long-overflow',b'9223372036854775808'),
    ('unsigned-overflow',b'18446744073709551616'), ('minus-one-range',b'50-4294967295'),
    ('combined-codepoint',b'a\xcc\x81'), ('letter-separator-escaped',b'a,\\ b'),
]
OPTIONS = ('isfname', 'isident')
records = []
with tempfile.TemporaryDirectory(prefix='rv-char-option-') as directory:
    cwd=Path(directory)
    (cwd/'input').write_bytes(b'test\n')
    for option in OPTIONS:
        for name, value in VALUES:
            command = f'set {option}='.encode() + value + b' | set report=17'
            script = f'''
function! Bytes(text)
    return map(range(strlen(a:text)), {{_, at -> char2nr(strpart(a:text,at,1),1)}})
endfunction
let error=""
try
call execute({native_hex(command)})
catch
    let error=matchstr(v:exception, 'E[0-9]\\+')
endtry
call writefile([json_encode({{'value': Bytes(&{option}), 'report': &report, 'error': error}})], 'native.json')
qa!
'''
            (cwd / 'test.vim').write_text(script)
            subprocess.run([VIM, '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-es', '-S', 'test.vim'],
                           cwd=cwd, check=True, capture_output=True, stdin=subprocess.DEVNULL, timeout=10)
            native = json.loads((cwd / 'native.json').read_text())
            program = {
                'commands': [], 'byte_commands': [list(command)], 'observed_options': [option, 'report'],
                'observe_option_bytes': True, 'observe_message': True,
            }
            (cwd / 'program.json').write_text(json.dumps(program))
            result = json.loads(subprocess.check_output(
                [DRIVER, 'input', 'program.json', '--commands'], cwd=cwd, timeout=10,
            ))
            rust = {
                'value': result['options'][option]['local'], 'report': result['options']['report']['local'],
                'error': (result['message'] or '').partition(':')[0],
            }
            records.append({'option': option, 'case': name, 'input': list(value),
                            'native': native, 'rust': rust, 'match': native == rust})
OUTPUT.parent.mkdir(parents=True, exist_ok=True)
OUTPUT.write_text(json.dumps(records))
assert len(records) == 54 and all(row['match'] for row in records), [
    row for row in records if not row['match']
][:8]
print(f'Character table options: {len(records)} Native/Root pairs matched', flush=True)

observer = Path(__file__).with_name('pty-global-read-report.py')
spec = importlib.util.spec_from_file_location('report', observer)
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.OTHER = b'unused\n'
completion_output = OUTPUT.with_name(OUTPUT.stem + '-completion.json')
completion = []
body = b'alpha\nnext\nlast\n'
completion_cases = ('overlong-digit', 'combined-codepoint', 'standalone-high',
                    'overlong-comma', 'large-range', 'overlong-end')
for option in OPTIONS:
    name_bytes = option.encode()
    for name, value in VALUES:
        if name not in completion_cases:
            continue
        prelude = b':set wildmenu\r:set ' + name_bytes + b'=' + value + b'\r'
        command = b':set ' + name_bytes + b'='
        case = (f'{option}-{name}', body, prelude, command, False)
        keys = [b'\t', b'\r', b':set ' + name_bytes + b'?\r']
        row = {'option': option, 'case': name, 'value': list(value)}
        for side, native in [('native', True), ('rust', False)]:
            observed = report.observe(case, b'', native, following=keys)
            assert observed['source'] == observed['saved'] == list(body)
            row[side] = observed
        fields = ('post', 'acknowledged', 'following', 'source', 'saved', 'exit', 'restored')
        row['differences'] = [key for key in fields if row['native'][key] != row['rust'][key]]
        completion.append(row)
        completion_output.write_text(json.dumps(completion))
assert len(completion) == 12 and not any(row['differences'] for row in completion), [
    (row['option'], row['case'], row['differences']) for row in completion if row['differences']
]
print(f'Character table option completion: {len(completion)} Native/Main PTY pairs matched', flush=True)
