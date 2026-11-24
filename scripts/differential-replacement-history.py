#!/usr/bin/env python3
"""置換履歴、全後方参照、literal/引用CRを全状態とfile bytesで比較する。"""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
from differential import vim_state

ROOT = Path(__file__).resolve().parents[1]
DRIVER = ROOT / 'target/debug/examples/ex-driver'
OUTPUT = Path(os.environ.get('RV_REPLACEMENT_OBSERVATIONS', ROOT / 'target/replacement-history-differential.json'))
OUTPUT.parent.mkdir(parents=True, exist_ok=True)
VIM = shutil.which('vim')
VERSION = subprocess.check_output([VIM, '--version'], text=True)
assert VERSION.startswith('VIM - Vi IMproved 8.2 ')
REGISTERS = '"0123456789-abcdefghijklmnopqrstuvwxyz.:/%#'
MARKS = 'abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789[]^.' + chr(39) + chr(96) + '"<>'
cases = []
for previous in ['&', r'\1', r'\r', r'\~', r'\\', '~Q']:
    for replacement in ['[&]', r'\2\1', r'\r', '~', r'\~', r'\\~', r'\\\~', r'\u~', r'~\r~', r'\1&\9']:
        keys = r':%s/\(a\)\(b\)/' + previous + '/g\r' + r':%s/\(c\)\(d\)/' + replacement + '/g\r' + r':%s/./~/g' + '\r'
        cases.append({'label': 'history-' + str(len(cases)), 'initial': 'ab cd ab cd\n ab cd', 'keys': keys, 'previous': previous, 'replacement': replacement})
for group in range(1, 10):
    capture = '\\' + str(group)
    pattern = ''.join(r'\(' + c + r'\)' for c in 'abcdefghi')
    for replacement, suffix in [('[' + capture + ']', ''), ('[' + capture + '&]', ''), (r'\u' + capture, ''), (capture + r'\r' + capture, ''), ('<' + capture + '>', 'u'), ('<' + capture + '>', 'u\x12')]:
        cases.append({'label': 'capture-' + str(len(cases)), 'initial': 'abcdefghi abcdefghi\n  abcdefghi', 'keys': ':%s/' + pattern + '/' + replacement + '/g\r' + suffix, 'group': group})
source_cases = [
    ('literal-cr', 'abc', ['s/b/\r/']),
    ('quoted-cr', 'abc', ['s/b/\\\r/']),
    ('literal-cr-between-text', 'abc', ['s/b/X\rY/']),
    ('case-literal-cr', 'abc', ['s/b/\\u\rQ/']),
    ('literal-cr-history', 'abc', ['s/b/\r/', '%s/a/~/']),
    ('capture-cr', 'a\rb', [r's/\(.\)/\1/g']),
]
for save in [False, True]:
    for label, initial, commands in source_cases:
        cases.append({'label': label + ('-saved' if save else ''), 'initial': initial, 'commands': commands + (['write!'] if save else []), 'setup': ["normal! m'"], 'saved': save})


def quote(text):
    return "'" + text.replace("'", "''") + "'"


def native_commands(source, commands, output):
    capture = "let g:s={'raw_lines':getline(1,'$'),'cursor':getpos('.')[1:2],'registers':{},'marks':{}}"
    for name in REGISTERS:
        capture += ' | let g:s.registers[' + quote(name) + ']=[getreg(' + quote(name) + '),getregtype(' + quote(name) + '),getreg(' + quote(name) + ',1,1)]'
    for name in MARKS:
        capture += ' | let g:s.marks[' + quote(name) + ']=getpos(' + quote("'" + name) + ')[1:2]'
    error = output.with_name('native-error')
    capture += ' | call writefile([json_encode(g:s)],' + quote(str(output)) + ') | call writefile([v:errmsg],' + quote(str(error)) + ')'
    argv = [VIM, '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-es', str(source)]
    for command in commands:
        argv += ['-c', command]
    run = subprocess.run(argv + ['-c', capture, '-c', 'qa!'], capture_output=True, timeout=10)
    assert run.returncode == 0 and error.read_text().strip() == '', (run.returncode, run.stderr, error.read_text())
    state = json.loads(output.read_text())
    state['text'] = '\n'.join(line.replace('\n', '\0') for line in state.pop('raw_lines'))
    for name, (text, kind, lines) in state['registers'].items():
        if name not in '.:/%#':
            text = '\n'.join(line.replace('\n', '\0') for line in lines) + ('\n' if kind == 'V' else '')
        state['registers'][name] = [text, kind]
    return state


observations = []
coverage = {str(group): sum(case.get('group') == group for case in cases) for group in range(1, 10)}
assert all(count >= 5 for count in coverage.values())
driver_sha256 = hashlib.sha256(DRIVER.read_bytes()).hexdigest()
for index, case in enumerate(cases):
    with tempfile.TemporaryDirectory(prefix='rv-replacement-history-') as directory:
        root = Path(directory)
        source = root / ('vim-input' if 'keys' in case else 'source')
        if 'keys' in case:
            native = vim_state(case['initial'], case['keys'], root, observed_registers='.:/%#', observed_marks=MARKS[26:])
            program = case['keys']
            extra = []
        else:
            source.write_text(case['initial'] + '\n')
            commands = case['setup'] + case['commands']
            native = native_commands(source, commands, root / 'state')
            program = json.dumps({'commands': commands})
            extra = ['--commands']
        native_file = source.read_bytes()
        source.write_text(case['initial'] + '\n')
        (root / 'program').write_text(program)
        actual = json.loads(subprocess.check_output([str(DRIVER), str(source), str(root / 'program'), *extra], text=True, timeout=10))
        result = {**case, 'native': native, 'rust': actual, 'native_file': list(native_file), 'rust_file': list(source.read_bytes())}
        result['matched'] = native == actual and result['native_file'] == result['rust_file']
        observations.append(result)
        OUTPUT.write_text(json.dumps({'vim_version': VERSION, 'driver_sha256': driver_sha256, 'capture_coverage': coverage, 'observations': observations}, ensure_ascii=False))
        print(index, case['label'], result['matched'], flush=True)
assert len(observations) == 126
assert all(result['matched'] for result in observations)
print('Replacement history: 126 complete states and file bytes matched Vim 8.2', flush=True)


def check_case_fold_boundary(initial, pattern, reported_end, literal, split):
    with tempfile.TemporaryDirectory(prefix='rv-replacement-boundary-') as directory:
        root = Path(directory)
        source = root / 'source'
        encoded = initial.encode()
        original = encoded + b'\n'
        source.write_bytes(original)
        count_command = f'%s/{pattern}//gin'
        count_message = '1 match on 1 line'
        damaged_capture = 'E43: Damaged match string'
        state_path = root / 'native'
        folded = quote(r'\c' + pattern)
        grouped = quote(r'\c\(' + pattern + r'\)')
        # Ask Vim for numeric offsets and a count without copying the invalid capture.
        capture = (
            f'let s = getline(1) | let offsets = [match(s, {folded}), matchend(s, {folded}),'
            f' matchend(s, {grouped})] | let count_report = trim(execute({quote(count_command)}))'
            f' | call writefile([json_encode([offsets, count_report, v:errmsg])], {quote(str(state_path))})'
        )
        subprocess.run([VIM, '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-es', str(source),
                        '-c', capture, '-c', 'qa!'],
                       check=True, capture_output=True, timeout=10)
        native = json.loads(state_path.read_text())
        assert native == [[0, reported_end, 1], count_message, ''], (initial, native)
        assert reported_end > len(encoded) or (
            reported_end < len(encoded) and encoded[reported_end] & 0xc0 == 0x80
        )
        assert source.read_bytes() == original

        for index, (replacement, expected, diagnostic) in enumerate((
            ('X', literal, None),
            ('&', original, damaged_capture),
            (r'\0', original, damaged_capture),
            (r'\r', split, None),
        )):
            command = f'%s/{pattern}/{replacement}/gi'
            program, saved = root / 'program', root / f'saved-{index}'
            program.write_text(json.dumps({
                'observe_command_messages': True,
                'commands': [count_command, command, f'write! {saved}'],
            }))
            actual = json.loads(subprocess.check_output(
                [str(DRIVER), str(source), str(program), '--commands'], text=True, timeout=10))
            result = saved.read_bytes()
            assert actual['command_messages'][:2] == [count_message, diagnostic], (command, actual)
            assert result == expected and source.read_bytes() == original, (initial, command, result, expected)
            yield {'initial': initial, 'command': command, 'native': native,
                   'rust_messages': actual['command_messages'][:2], 'rust_file': list(result)}


boundary_observations = [
    row
    for case in [
        ('k', 'K', 3, b'X\n', b'\n\n'),
        ('s', 'ſ', 2, b'X\n', b'\n\n'),
        ('kKX', 'K', 3, b'X\xaaX\n', b'\n\xaaX\n'),
    ]
    for row in check_case_fold_boundary(*case)
]
assert len(boundary_observations) == 12
assert hashlib.sha256(DRIVER.read_bytes()).hexdigest() == driver_sha256
OUTPUT.write_text(json.dumps({
    'vim_version': VERSION, 'driver_sha256': driver_sha256, 'capture_coverage': coverage,
    'observations': observations, 'case_fold_boundaries': boundary_observations,
}, ensure_ascii=False))
print('Replacement boundaries: 12 fixed offsets, diagnostics and saved byte sequences verified', flush=True)
