#!/usr/bin/env python3
"""fileformatsの候補・所有・変換境界を各途中状態までVimへ照合する。"""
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
OUTPUT = Path(os.environ.get('RV_FILE_FORMAT_LIST_OBSERVATIONS', ROOT / 'target/file-format-lists.json'))
CASES = []


def add(name, body, commands, base=None):
    # Native Ex edit leaves the cursor at EOF; make that position explicit on both sides.
    adapted = []
    for command in commands:
        adapted.append(command)
        if command.startswith('edit'):
            adapted.append('normal! G')
    CASES.append((name, body, body if base is None else base, adapted))


DATA = {'empty': b'', 'none': b'AB', 'lf': b'A\nB\n', 'dos': b'A\r\nB\r\n',
        'mac': b'A\rB\r', 'dos-unix': b'A\r\nB\n', 'unix-dos': b'A\nB\r\n',
        'mac-unix': b'A\rB\n', 'more-mac': b'A\rB\rC\n', 'unix-mac': b'A\nB\rC\r', 'nul': b'A\0B\r\n'}
VALUES = ['', 'unix', 'dos', 'mac', 'unix,dos', 'dos,unix', 'unix,mac', 'mac,unix',
          'dos,mac', 'mac,dos', 'unix,dos,mac', 'mac,dos,unix', 'unix,unix', 'unix,',
          'unix,,dos', ',dos', 'UNIX', 'unknown']
for formats, (name, body), mode in itertools.product(
        VALUES, DATA.items(), ['enew!', 'edit! body', 'edit! base', 'read body', 'read ++edit body']):
    commands = ['edit! ++enc=utf-8 ++ff=unix base', 'setlocal ff=mac',
                'setglobal ff=dos', 'set ffs=' + formats, mode]
    for count in range(1, len(commands) + 1):
        add(name, body, commands[:count])
assert len(CASES) == 4950
for local, glob, mode in itertools.product(
        ['', 'unix', 'dos', 'mac'], ['', 'unix', 'dos', 'mac'],
        ['edit! body', 'read ++edit body', 'read body', 'edit! base', 'enew!', 'read ++edit !cat body', '%!cat body']):
    add('empty-scope', DATA['dos'], ['set fencs=utf-8 shelltemp', 'edit ++ff=unix base',
        'setlocal ff=' + local, 'setglobal ff=' + glob, 'set ffs=', mode])
for local, glob, formats, command in itertools.product(
        [False, True], [False, True], ['', 'mac', 'unix,dos'],
        ['edit! body', 'edit! ++bin body', 'edit! ++bin ++ff=mac body',
         'read ++edit ++bin body', 'read ++edit ++bin ++ff=mac body', 'enew!']):
    add('priority', DATA['dos'], ['set fencs=utf-8', 'edit base', 'setlocal ff=mac',
        'setglobal ff=dos', 'setlocal ' + ('bin' if local else 'nobin'),
        'setglobal ' + ('bin' if glob else 'nobin'), 'set ffs=' + formats, command], b'A\n')
PROFILES = [('nl-22k', lambda c: c * 22000 + '\r\n'), ('nl-33k', lambda c: c * 33000 + '\r\n'),
            ('nl-66k', lambda c: c * 66000 + '\r\n'),
            ('mac-then-lf', lambda c: 'A\rB\rC\n' + c * 66000 + '\n' * 20),
            ('unix-then-cr', lambda c: 'A\rB\nC\n' + c * 66000 + '\r' * 20)]
for (name, codec, char), (profile, make), formats in itertools.product(
        [('utf-8', 'utf-8', '日'), ('cp932', 'cp932', '日'), ('utf-16le', 'utf-16le', 'X'), ('latin1', 'latin1', 'é')],
        PROFILES, ['unix,dos', 'unix,mac', 'unix,dos,mac', 'mac,dos,unix']):
    add(profile, make(char).encode(codec), ['set ffs=' + formats, 'edit ++enc=' + name + ' body'])


def boundary_counts(last_dos):
    # Retain both endpoints and every input from the original binary-search probes.
    lo, hi = 0, 70000
    result = [lo, hi]
    while hi - lo > 1:
        mid = (lo + hi) // 2
        result.append(mid)
        if mid <= last_dos:
            lo = mid
        else:
            hi = mid
    return result


for name, codec, char, limit in [
        ('utf-8', 'utf-8', '日', 21844), ('utf-8', 'utf-8', 'X', 65534),
        ('cp932', 'cp932', '日', 4095), ('cp932', 'cp932', 'X', 8190),
        ('euc-jp', 'euc_jp', '日', 4095), ('latin1', 'latin1', 'é', 32766), ('latin1', 'latin1', 'X', 32766),
        ('utf-16le', 'utf-16le', 'X', 21843), ('utf-16le', 'utf-16le', '日', 21843),
        ('utf-16', 'utf-16be', 'X', 21843), ('ucs-2le', 'utf-16le', 'X', 21843),
        ('ucs-4le', 'utf-32le', 'X', 10920), ('ucs-4', 'utf-32be', 'X', 10920)]:
    for count in boundary_counts(limit):
        add('conversion-boundary', (char * count + '\r\n').encode(codec), ['edit ++enc=' + name + ' body'])
for name, codec, bom, limit in [
        ('utf-8', 'utf-8', b'\xef\xbb\xbf', 65531), ('utf-16le', 'utf-16le', b'\xff\xfe', 21842),
        ('utf-16', 'utf-16be', b'\xfe\xff', 21842), ('ucs-4le', 'utf-32le', b'\xff\xfe\0\0', 10919),
        ('ucs-4', 'utf-32be', b'\0\0\xfe\xff', 10919)]:
    for count, kind in itertools.product([limit, limit + 1], ['forced', 'ucs-bom', 'auto']):
        argument = '' if kind == 'auto' else '++enc=' + ('ucs-bom' if kind == 'ucs-bom' else name) + ' '
        add('bom-header', bom + ('X' * count + '\r\n').encode(codec),
            ['set fencs=ucs-bom,utf-8', 'edit ' + argument + 'body'])
for codec, bom, encodings, command, limit in [
        ('utf-8', b'\xef\xbb\xbf', 'ucs-bom,utf-8', 'edit body', 8187),
        ('utf-16le', b'\xff\xfe', 'ucs-bom,utf-8', 'edit body', 4093),
        ('utf-32le', b'\xff\xfe\0\0', 'ucs-bom,utf-8', 'edit body', 2045),
        ('utf-8', b'', 'ucs-bom,utf-8', 'edit body', 8190),
        ('latin1', b'', 'ucs-bom,latin1', 'edit body', 8190),
        ('utf-8', b'', 'ucs-bom,utf-8', 'edit ++enc=ucs-bom body', 8190)]:
    for count in boundary_counts(limit):
        add('bom-boundary', bom + ('X' * count + '\r\n').encode(codec), ['set fencs=' + encodings, command])
RETRY_DATA = {'ascii-10k': b'X' * 10000 + b'\r\n', 'invalid-10k': b'X' * 10000 + b'\xff\r\n',
              'invalid-40k': b'X' * 40000 + b'\xff\r\n', 'cp932-10k': b'X' * 10000 + b'\x93\xfa\r\n',
              'utf16-bad': b'\xff\xfe' + b'X\0' * 5000 + b'\r\nB'}
for encodings, (name, body) in itertools.product(
        ['utf-8', 'unknown,utf-8', 'ucs-bom,utf-8', 'ucs-bom,unknown,utf-8', 'utf-8,latin1',
         'ucs-bom,latin1', 'ucs-bom,utf-8,latin1', 'utf-8,cp932', 'ucs-bom,cp932', 'latin1'], RETRY_DATA.items()):
    add(name, body, ['set fencs=' + encodings, 'edit body'])
assert len(CASES) == 5636
RESET = ['set ffs=mac', 'set ffs&vi', 'set ffs=mac', 'set ffs&vim', 'set ffs=mac', 'set ffs&']
for count in range(1, len(RESET) + 1):
    add('reset', b'', RESET[:count])
assert len(CASES) == 5642


def fingerprint(path):
    return {'sha256': hashlib.sha256(path.read_bytes()).hexdigest(), 'mode': path.stat().st_mode}


def errors(message):
    return re.findall(r'(?m)^E[0-9]+:', message)


before = {str(path): fingerprint(path) for path in [VIM, DRIVER, Path(__file__)]}
rows = []
OUTPUT.parent.mkdir(parents=True, exist_ok=True)
try:
    for index, (name, body, base, commands) in enumerate(CASES):
        sides = {}
        with tempfile.TemporaryDirectory(prefix='rv-file-format-lists-') as directory:
            work = Path(directory)
            for side in ['native', 'rust']:
                case = work / side
                case.mkdir()
                (case / 'base').write_bytes(base)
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
call writefile([json_encode({'ff':&ff,'global_ff':&g:ff,'fenc':&fenc,'eol':&eol,'bomb':&bomb,'bin':&bin,'ffs':&ffs,'points':points,'errors':errors})],'state')
qa!
""")
                    result = subprocess.run([str(VIM), '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-es', '-S', 'probe'], cwd=case, capture_output=True, timeout=15)
                    assert result.returncode == 0, (index, side, result.stderr)
                    actual = json.loads((case / 'state').read_bytes())
                    actual['errors'] = [errors(message) for message in actual['errors']]
                else:
                    (case / 'program').write_text(json.dumps({'commands': [], 'byte_commands': [list(c.encode()) for c in commands], 'observe_file_options': True, 'observe_native_codepoints': True, 'observed_options': ['ff', 'ffs', 'bin']}))
                    result = subprocess.run([str(DRIVER), '', 'program', '--commands'], cwd=case, capture_output=True, timeout=15)
                    assert result.returncode == 0, (index, side, result.stderr)
                    state = json.loads(result.stdout)
                    actual = {**state['file_options'], 'global_ff': state['options']['ff']['global'], 'bin': state['options']['bin']['local'], 'ffs': state['options']['ffs']['global'], 'points': state['text'], 'errors': [errors(bytes(message).decode(errors='replace')) for message in state['byte_command_output']]}
                assert (case / 'base').read_bytes() == base, (index, side, 'base changed')
                assert (case / 'body').read_bytes() == body, (index, side, 'body changed')
                sides[side] = actual
        rows.append({'name': name, 'input_sha256': hashlib.sha256(body).hexdigest(), 'input_bytes': len(body), 'commands': commands, **sides, 'matched': sides['native'] == sides['rust']})
        if index % 100 == 0:
            print('File format lists', index, len(CASES), flush=True)
    failures = [row for row in rows if not row['matched']]
    assert not failures, failures[:12]
finally:
    integrity_errors = [name for name, value in before.items() if fingerprint(Path(name)) != value]
    OUTPUT.write_text(json.dumps({'cases': len(rows), 'expected_cases': len(CASES), 'observations': rows, 'integrity_errors': integrity_errors}, ensure_ascii=False, indent=2))
    assert not integrity_errors, integrity_errors
print('File format lists', len(rows), 'matched', flush=True)
