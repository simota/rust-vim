#!/usr/bin/env python3
"""fileencodingsの候補順、BOM、bad policyとfile/tempfile出力をVimへ照合する。"""
from pathlib import Path
import hashlib
import itertools
import json
import os
import re
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
VIM = Path(os.environ.get('RV_REFERENCE_VIM') or shutil.which('vim')).resolve()
DRIVER = ROOT / 'target/debug/examples/ex-driver'
OUTPUT = Path(os.environ.get('RV_FILE_ENCODING_LIST_OBSERVATIONS', ROOT / 'target/file-encoding-lists.json'))
ENCODINGS = ['', 'utf-8', 'cp932', 'latin1,utf-8', 'utf-8,latin1', 'unknown,cp932',
             ',cp932', 'utf-8,,cp932', 'utf-8,', 'ucs-bom,cp932', 'ucs-bom,latin1',
             'ucs-bom,utf-8', 'latin1,ucs-bom', 'UTF8', 'euc-jp,cp932',
             'utf-8,cp932,euc-jp,latin1']
DATA = {
    'empty': b'', 'ascii': b'A\nB\n', 'dos': b'A\r\nB\r\n', 'utf8': 'café\n'.encode(),
    'cp932': '日本\n'.encode('cp932'), 'euc-jp': '日本\n'.encode('euc-jp'),
    'bad': b'A\xffB\n', 'utf8bom': b'\xef\xbb\xbfA\xffB\n',
    'utf16': b'\xff\xfeA\0\n\0', 'utf16bad': b'\xff\xfeA\0B',
    'partial': b'A\xe3\x81', 'legacy': b'\xed\xa0\x80\n',
}
MODES = ['edit! body', 'read body', 'read ++edit body', 'read !cat body',
         'read ++edit !cat body', '%!cat body']
CASES = []
for encodings, (name, body), mode in itertools.product(ENCODINGS, DATA.items(), MODES):
    CASES.append((name, body, ['edit! ++enc=utf-8 base', 'set fencs=' + encodings, mode]))
for encodings, name, bad in itertools.product(
        ['', 'utf-8', 'utf-8,latin1', 'ucs-bom,latin1', 'ucs-bom,utf-8', 'latin1,ucs-bom'],
        ['bad', 'utf8bom', 'utf16', 'utf16bad'], ['', ' ++bad=keep', ' ++bad=drop', ' ++bad=X']):
    CASES.append((name, DATA[name], ['set fencs=' + encodings, 'edit!' + bad + ' body']))
for operator in ['+=utf-8', '^=utf-8', '-=utf-8']:
    CASES.append(('cp932', DATA['cp932'], ['set fencs=utf-8,cp932,utf-8', 'set fencs' + operator, 'edit! body']))
assert len(CASES) == 1251
for fenc, encodings, name, mode in itertools.product(
        ['utf-8', 'latin1', 'cp932', ''], ['', ',', 'unknown', 'utf-8'],
        ['ascii', 'utf8', 'cp932', 'bad'], ['read ++edit body', 'read body', 'edit! body']):
    CASES.append((name, DATA[name], ['edit! ++enc=utf-8 base', 'set fenc=' + fenc, 'set fencs=' + encodings, mode]))
for local, global_value, mode in itertools.product(
        ['utf-8', 'latin1', 'cp932', ''], ['utf-8', 'latin1', 'cp932', ''],
        ['edit! body', 'read ++edit body', '%!cat body']):
    CASES.append(('cp932', DATA['cp932'], ['edit! ++enc=utf-8 base', 'setlocal fenc=' + local,
                 'setglobal fenc=' + global_value, 'set fencs=', mode]))
for mode in ['edit!', 'edit! body', 'edit! ./body']:
    CASES.append(('cp932', DATA['cp932'], ['edit! ++enc=cp932 body', 'setlocal fenc=cp932',
                 'setglobal fenc=latin1', 'set fencs=', mode]))
for encodings, body, mode in itertools.product(
        ['ucs-bom,latin1', 'utf-8,latin1'], [DATA['utf16'], b'\xef\xbb\xbfB\n'],
        ['read body', 'read ++edit body']):
    CASES.append(('read-bom', body, ['edit! ++enc=utf-8 base', 'set fencs=' + encodings, mode]))
assert len(CASES) == 1502
for body, bad, mode in itertools.product(
        [b'\xef\xbb\xbf', b'\xff\xfe', b'\xfe\xff', b'\xff\xfe\0\0', b'\0\0\xfe\xff', b'\xff', b'\xef\xbb\xbf\xff'],
        ['', ' ++bad=drop'], ['edit!{bad} body', 'read ++edit{bad} body', 'read ++edit{bad} !cat body']):
    CASES.append(('converted-empty', body, ['edit! ++enc=utf-8 base', 'set fencs=ucs-bom,utf-8', mode.format(bad=bad)]))
for encodings, mode in itertools.product(
        ['utf-8,cp932,euc-jp,latin1', 'ucs-bom,utf-8'],
        ['edit! ++bad=drop body', 'read ++edit ++bad=drop body', 'read ++edit ++bad=drop !cat body']):
    CASES.append(('partial-bom-empty', b'\xef\xbb\xbf\xe3\x81', ['edit! ++enc=utf-8 base', 'set fencs=' + encodings, mode]))
assert len(CASES) == 1550


def fingerprint(path):
    return {'sha256': hashlib.sha256(path.read_bytes()).hexdigest(), 'mode': path.stat().st_mode}


def errors(message):
    return re.findall(r'(?m)^E[0-9]+:', message)


before = {str(path): fingerprint(path) for path in [VIM, DRIVER, Path(__file__)]}
rows = []
OUTPUT.parent.mkdir(parents=True, exist_ok=True)
try:
    with tempfile.TemporaryDirectory(prefix='rv-file-encoding-lists-') as directory:
        work = Path(directory)
        for index, (name, body, commands) in enumerate(CASES):
            sides = {}
            for side in ['native', 'rust']:
                case = work / f'{index}-{side}'
                case.mkdir()
                (case / 'base').write_bytes(b'\xef\xbb\xbfA\n')
                (case / 'body').write_bytes(body)
                if side == 'native':
                    (case / 'commands').write_text('\n'.join(commands))
                    (case / 'probe').write_text("""set enc=utf-8 fencs=utf-8,cp932,euc-jp,latin1 ffs=unix,dos shelltemp
let errors=[]
for command in readfile('commands','b')
 let v:errmsg=''
 silent! execute command
 call add(errors,v:errmsg)
endfor
let points=[]
let first=1
for line in getline(1,'$')
 if !first | call add(points,10) | endif
 let first=0
 call extend(points,map(str2list(line,1),'v:val==10 ? 0 : v:val'))
endfor
call writefile([json_encode({'ff':&ff,'fenc':&fenc,'eol':&eol,'bomb':&bomb,'fencs':&fencs,'modified':&modified,'points':points,'errors':errors})],'state')
qa!
""")
                    result = subprocess.run([str(VIM), '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-es', '-S', 'probe'], cwd=case, capture_output=True, timeout=15)
                    assert result.returncode == 0, (index, side, result.stderr)
                    actual = json.loads((case / 'state').read_bytes())
                    actual['errors'] = [errors(message) for message in actual['errors']]
                    actual['modified'] = bool(actual['modified'])
                else:
                    (case / 'program').write_text(json.dumps({'commands': [], 'byte_commands': [list(command.encode()) for command in commands], 'observe_file_options': True, 'observe_modified': True, 'observe_native_codepoints': True, 'observed_options': ['fencs']}))
                    result = subprocess.run([str(DRIVER), '', 'program', '--commands'], cwd=case, capture_output=True, timeout=15)
                    assert result.returncode == 0, (index, side, result.stderr)
                    state = json.loads(result.stdout)
                    actual = {**state['file_options'], 'fencs': state['options']['fencs']['global'], 'modified': state['modified'], 'points': state['text'], 'errors': [errors(bytes(message).decode(errors='replace')) for message in state['byte_command_output']]}
                assert (case / 'base').read_bytes() == b'\xef\xbb\xbfA\n', (index, side, 'base changed')
                assert (case / 'body').read_bytes() == body, (index, side, 'body changed')
                sides[side] = actual
            rows.append({'name': name, 'input': list(body), 'commands': commands, **sides, 'matched': sides['native'] == sides['rust']})
            if index % 100 == 0:
                print('File encoding lists', index, len(CASES), flush=True)
    failures = [row for row in rows if not row['matched']]
    assert not failures, failures[:12]
finally:
    integrity_errors = [name for name, value in before.items() if fingerprint(Path(name)) != value]
    OUTPUT.write_text(json.dumps({'cases': len(rows), 'expected_cases': len(CASES), 'observations': rows, 'integrity_errors': integrity_errors}, ensure_ascii=False, indent=2))
    assert not integrity_errors, integrity_errors
print('File encoding lists', len(rows), 'matched', flush=True)
