#!/usr/bin/env python3
"""範囲保存の全状態と保存バイトをVimと照合する。"""
import json
import re
import subprocess
import tempfile
from pathlib import Path
from differential import vim_state

cases = [('a\nb\nc', '', 'iX\x1b:' + span + command + '\r')
         for span in ['0', '1', '2', '3', '1,2', '2,3', '1,$', '%']
         for command in ['w {file}', 'w! %', 'w %']]
cases += [(initial, '', ':1w {file}\r') for initial in ['', '\n', '日\né\n末']]
for index, (initial, content, template) in enumerate(cases):
    with tempfile.TemporaryDirectory(prefix='rust-vim-read-') as temp:
        root = Path(temp)
        target = root / 'other'
        # 別名への保存先は新規ファイル。
        keys = template.format(file=target)
        expected = vim_state(initial, keys, root, observed_registers='.:/%#',
                             observed_marks='ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789[]^.\'`"<>')
        expected_files = {p.name: p.read_bytes() for p in [root / 'vim-input', target] if p.exists()}
        (root / 'vim-input').write_text(initial + ('\n' if initial else ''))
        if target.exists(): target.unlink()
        (root / 'keys').write_text(keys)
        actual = json.loads(subprocess.check_output([
            'target/debug/examples/ex-driver', str(root / 'vim-input'), str(root / 'keys')
        ], text=True, timeout=10))
        actual_files = {p.name: p.read_bytes() for p in [root / 'vim-input', target] if p.exists()}
        assert actual_files == expected_files, (index, actual_files, expected_files)
        if actual != expected:
            report = {'case': index, 'initial': initial, 'file': content, 'keys': keys,
                      'vim': expected, 'rust': actual}
            Path('/tmp/rust-vim-write-range-failure.json').write_text(json.dumps(report, indent=2))
            raise AssertionError(report)
print(f'Ex write range: {len(cases)} complete states matched Vim 8.2')


def observe_alias_write(root, native, target, command, readonly, known_target=None):
    source = root / 'source'
    source.write_bytes(b'first\nnext\n')
    (root / 'nested').mkdir()
    (root / 'soft').symlink_to('source')
    (root / 'hard').hardlink_to(source)
    (root / 'other').write_bytes(b'other\n')
    destination = str(source) if target == 'absolute' else target
    original_inode = source.stat().st_ino
    setup = []
    if known_target is not None:
        setup.extend(['edit other', 'edit source'])
        if known_target in ('soft', 'hard'):
            link = '-s ' if known_target == 'soft' else ''
            setup.append(f'silent !/bin/rm other && /bin/ln {link}source other')
    setup.append('normal! iZ')
    if readonly:
        setup.append('set readonly')
    write = f'{command} {destination} | set number'
    if native:
        script = root / 'observe.vim'
        script.write_text('\n'.join([
            *setup, 'try', 'execute ' + json.dumps(write), 'catch',
            'let g:write_error = v:exception', 'endtry',
            'call writefile([json_encode([&modified, &number, getreg("%"), getreg("#"),'
            ' get(g:, "write_error", "")])], "state")',
            'q!',
        ]) + '\n')
        subprocess.run(['vim', '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '--not-a-term',
                        '-S', script, 'source'], cwd=root, capture_output=True, timeout=10,
                       check=True)
        modified, number, current, alternate, message = json.loads((root / 'state').read_text())
    else:
        program = root / 'program.json'
        program.write_text(json.dumps({
            'commands': [*setup, write], 'observed_options': ['number'],
            'observe_modified': True, 'observe_message': True,
        }))
        driver = Path('target/debug/examples/ex-driver').resolve()
        result = json.loads(subprocess.check_output(
            [driver, 'source', 'program.json', '--commands'], cwd=root, timeout=10,
        ))
        modified = result['modified']
        number = result['options']['number']['local']
        current = result['registers']['%'][0]
        alternate = result['registers']['#'][0]
        message = result['message'] or ''
    error = re.search(r'\bE\d+:', message)
    return {
        'modified': bool(modified), 'number': number, 'current': current, 'alternate': alternate,
        'error': error[0] if error else None, 'source': source.read_bytes(),
        'destination': (root / destination).read_bytes(),
        'inode': source.stat().st_ino == original_inode,
        'symlink': (root / 'soft').is_symlink(),
        'hardlink': (root / 'hard').stat().st_ino == source.stat().st_ino,
        'destination_link': (root / destination).is_symlink(),
        'destination_inode': (root / destination).stat().st_ino == source.stat().st_ino,
    }


alias_cases = [(target, command, False, None)
               for target in ['source', './source', 'absolute', 'nested/../source', 'soft', 'hard', 'other']
               for command in ['w', 'w!']]
alias_cases += [(target, command, readonly, None)
                for target in ['soft', 'hard']
                for command, readonly in [('w', True), ('1w', False), ('1w!', False), ('w >>', False)]]
alias_cases += [('other', command, False, known_target)
                for known_target in ['unrelated', 'soft', 'hard']
                for command in ['w', 'w!']]

# Observed with Vim 8.2.3995, including saved bytes and inode relationships.
records = json.loads(Path(__file__).with_name('ex-write-alias-native.json').read_text(encoding='utf-8'))
fixed_aliases = {tuple(row['case']): row['state'] for row in records}
assert len(fixed_aliases) == len(records), 'duplicate write-alias cases'
for target, command, readonly, known_target in alias_cases:
    with tempfile.TemporaryDirectory(prefix='rv-write-alias-') as directory:
        root = Path(directory)
        sides = [root / 'native', root / 'rust']
        for side in sides:
            side.mkdir()
        expected = observe_alias_write(sides[0], True, target, command, readonly, known_target)
        actual = observe_alias_write(sides[1], False, target, command, readonly, known_target)
    case = (target, command, readonly, known_target)
    fixed = fixed_aliases.pop(case)
    fixed['source'] = bytes(fixed['source'])
    fixed['destination'] = bytes(fixed['destination'])
    assert expected == fixed, ('fixed Vim write alias', case, fixed, expected)
    assert actual == expected, (case, expected, actual)
assert not fixed_aliases, ('unused write-alias cases', list(fixed_aliases))
print(f'Ex write aliases: {len(alias_cases)} states, target bytes and links matched Vim 8.2')
