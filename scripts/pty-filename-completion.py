#!/usr/bin/env python3
"""ファイル名候補の実入力・引用・設定・待機を固定Big Vimと比較する。"""
from pathlib import Path
import hashlib
import importlib.util
import json
import os
import shutil
import subprocess
import tempfile

reference = Path(os.environ.get('RV_COMPLETION_VIM') or shutil.which('vim')).resolve()
version = subprocess.check_output([str(reference), '--version'], text=True)
assert version.startswith('VIM - Vi IMproved 8.2 ') and 'Big version without GUI' in version
os.environ['PATH'] = str(reference.parent) + os.pathsep + os.environ['PATH']
spec = importlib.util.spec_from_file_location('report', Path(__file__).with_name('pty-global-read-report.py'))
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.OTHER = b'unused\n'
output = Path(os.environ.get('RV_FILENAME_COMPLETION_PTY_OBSERVATIONS', 'target/filename-completion-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)
output.with_suffix('.reference.json').write_text(json.dumps({
    'path': str(reference), 'sha': hashlib.sha256(reference.read_bytes()).hexdigest(), 'version': version,
}))
# Recorded with the fixed Vim 8.2.3995.
fixed = json.loads(Path(__file__).with_name('filename-completion-native.json').read_text(encoding='utf-8'))


def check_fixed(row, fixture):
    expected = fixed.pop(row['name'])
    # Keep the width of the displayed fixture path and retain the cursor.
    masked = str(fixture)[:-8] + '________'

    def stable(screen):
        return {**screen, 'rows': [line.replace(str(fixture), masked) for line in screen['rows']]}

    for side in ('native', 'rust'):
        observation = row[side]
        snapshot = {field: observation[field] for field in ('source', 'saved', 'exit', 'restored')}
        snapshot['post'] = stable(observation['post'])
        snapshot['acknowledged'] = stable(observation['acknowledged'])
        snapshot['following'] = [{**step, 'screen': stable(step['screen'])}
                                 for step in observation['following']]
        assert snapshot == expected, ('fixed filename completion', row['name'], side, expected, snapshot)


with tempfile.TemporaryDirectory(prefix='rv-filename-completion-fixture-', dir='/tmp') as directory:
    fixture = Path(directory)
    for name in [
        b'alpha', b'alpine', b'Alpha', b'alpha.o', b'alpha.bak', b'.alpha', b'a b',
        b'a|bar', b'a"quote', b"a'apost", b'a%percent', b'a#hash', b'a\\back',
        b'a[bracket]', b'a*star', b'a?question', '日本語'.encode(), b'source', b'bad\xff',
        b'~literal', b'~ spaced', b'~.o',
    ]:
        path = os.fsencode(fixture) + b'/' + name
        with open(path, 'wb') as handle:
            handle.write(b'fixture\n')
    for name in ['adir', 'al-dir', 'dir space', '.hidden-dir', 'adir/deep', '~dir']:
        (fixture / name).mkdir(exist_ok=True)
    for name in ['adir/file', 'dir space/file', '~dir/file']:
        (fixture / name).write_bytes(b'nested\n')
    (fixture / 'numbered').mkdir()
    for name in ['alpha', 'alpha+2', 'alpha:unknown']:
        (fixture / 'numbered' / name).write_bytes(b'alternate\n')
    (fixture / '${PWD}').mkdir()
    (fixture / '${PWD}' / 'alpha literal').write_bytes(b'fixture\n')
    home = fixture / 'home'
    home.mkdir()
    (fixture / 'Cargo.toml').write_bytes(b'fixture\n')
    os.environ['RV_OPTION_FILENAME_FIXTURE'] = str(fixture)
    archive = []
    for path in fixture.rglob('*'):
        data = path.read_bytes() if path.is_file() else None
        archive.append({'relative_bytes': list(os.fsencode(path.relative_to(fixture))),
                        'mode': path.stat().st_mode, 'directory': path.is_dir(),
                        'data': list(data) if data is not None else None,
                        'sha': hashlib.sha256(data).hexdigest() if data is not None else None})
    output.with_suffix('.fixture.json').write_text(json.dumps(archive))
    base = b':cd ' + os.fsencode(fixture) + b'\r'
    cases = [
        ('cycle', b'', b':e al', [b'\t'] * 6),
        ('wildignore', b':set wildignore=*.o\r', b':e al', [b'\t'] * 5),
        ('space', b'', b':e a\\ b', [b'\t']),
        ('raw-file', b'', b':e bad', [b'\t']),
        ('directory', b'', b':e ad', [b'\t', b'\t']),
        ('bar', b'', b':e alpha | e al', [b'\t']),
        ('option-file', b'', b':set shell=al', [b'\t'] * 6),
        ('wildignorecase', b':set wildignorecase\r', b':e al', [b'\t'] * 7),
        ('file-quotes', b'', b':e a*', [b'\t'] * 17),
        ('option-quotes', b'', b':set shell=a*', [b'\t'] * 17),
        ('home', b'', b':e ~/../Cargo.t', [b'\t']),
        ('dollar', b'', b':e $HOME/../Cargo.t', [b'\t']),
        ('escaped-tilde', b'', b':e \\~l', [b'\t']),
        ('escaped-tilde-dir', b'', b':e \\~d', [b'\t', b'\t']),
        ('current-file', b'', b':e %', [b'\t']),
        ('invalid-ignore-brace', b':set wig={\r', b':e al', [b'\t']),
        ('invalid-ignore-range', b':set wig=[z-a]\r', b':e al', [b'\t']),
        ('unknown-posix-ignore', b':set wig=[[:bogus:]]\r', b':e al', [b'\t']),
        ('suffix', b'', b':e alXYZ\x1b[D\x1b[D\x1b[D', [b'\t', b'\t']),
        ('backwards', b'', b':e al', [b'\x1b[Z', b'\x1b[Z']),
        ('queued-input', b'', b':e al\tX', []),
        ('no-match', b'', b':e missing', [b'\t', b'\t']),
        ('edit-options', b'', b':e ++enc=utf-8 al', [b'\t']),
        ('plus-command', b'', b':e +print al', [b'\t']),
        ('write-append', b'', b':w >> al', [b'\t']),
        ('read-file', b'', b':r al', [b'\t']),
        ('write-quit-file', b'', b':wq al', [b'\t']),
        ('write-force-file', b'', b':w! al', [b'\t']),
        ('brace-then-suffix', b':set wig={,*.o\r', b':e al', [b'\t']),
        ('range-then-suffix', b':set wig=[z-a],*.o\r', b':e al', [b'\t']),
        ('range-then-all', b':set wig=[z-a],*\r', b':e al', [b'\t']),
        ('all-before-brace', b':set wig=*,{\r', b':e al', [b'\t', b'\t']),
        ('brace-cycle', b':set wig={\r', b':e al', [b'\t', b'\t']),
    ]
    numbered_prelude = b':edit alpha\r:edit #\r'
    numbered_cases = {
        'buffer-number-wrap': (b'#4294967298', ':e alpha'),
        'negative-buffer-number-wrap': (b'#-4294967294', ':e alpha'),
        'positive-sign-suffix': (b'#+2', ':e alpha+2'),
        'unrecognized-modifier-suffix': (b'#4294967298:unknown', ':e alpha:unknown'),
        'missing-negative-buffer': (b'#-1', ':e #-1'),
    }
    cases.extend((name, numbered_prelude, b':e ' + expression, [b'\t'])
                 for name, (expression, _) in numbered_cases.items())
    assert len(cases) == 38
    shell_prelude = b':set shell=/bin/sh\r'
    cases.extend((name, shell_prelude, command, [b'\t']) for name, command in [
        ('option-braced-literal', b':set shell=${PWD}/al'),
        ('option-local-braced-literal', b':setlocal sh+=${PWD}/al'),
        ('option-global-braced-literal', b':setglobal sh:${PWD}/al'),
        ('option-unexpanded-braces', b':set shell=${RV_OPTION_FILENAME_FIXTURE}/al'),
        ('option-plain-environment', b':set shell=$RV_OPTION_FILENAME_FIXTURE/al'),
        ('edit-braced-literal', b':e ${PWD}/al'),
        ('shell-arg-braced-literal', b':!cat ${PWD}/al'),
    ])
    cursor_cases = {
        'cursor-expression': (b':e <cexpr>', ':e alpha'),
        'cursor-expression-suffix': (b':e <cexpr>.b', ':e alpha.bak'),
        'cursor-filename': (b':e <cfile>', ':e alpha'),
        'cursor-filename-suffix': (b':e <cfile>.b', ':e alpha.bak'),
    }
    cases.extend((name, b'', command, [b'\t'])
                 for name, (command, _) in cursor_cases.items())
    rows = []
    for name, prelude, command, following in cases:
        cwd = fixture / 'numbered' if name in numbered_cases else fixture
        prelude = prelude if name in numbered_cases else base + prelude
        child_env = {'HOME': str(home)} if name in ('home', 'dollar') else None
        row = {'name': name, 'prelude': list(prelude), 'command': list(command),
               'following_keys': [list(keys) for keys in following]}
        for side, native in [('native', True), ('rust', False)]:
            row[side] = report.observe((name, b'alpha\nnext\nlast\n', prelude, command, False),
                                      b'', native, following=following + [b'\x1b\x0c'],
                                      settle_command_escape=False, cwd=cwd, child_env=child_env)
            output.write_text(json.dumps(rows + [row]))
        row['differences'] = [key for key in ['post', 'acknowledged', 'following', 'source', 'saved', 'exit', 'restored']
                              if row['native'][key] != row['rust'][key]]
        rows.append(row)
        output.write_text(json.dumps(rows))
        print(name, row['differences'], flush=True)
        check_fixed(row, fixture)
        for side in ['native', 'rust']:
            assert row[side]['source'] == row[side]['saved'] == list(b'alpha\nnext\nlast\n')
            assert row[side]['exit'] == 0 and row[side]['restored']
            expected = numbered_cases.get(name) or cursor_cases.get(name)
            if expected is not None:
                footer = row[side]['following'][0]['screen']['rows'][-1]
                assert footer == expected[1], (name, side, footer)
    assert len(rows) == 49 and not any(row['differences'] for row in rows)

    # Tab must preserve the filename bytes when the completed command is executed.
    raw_config = fixture / 'raw-cursor.vim'
    raw_config.write_text('set fileencodings=utf-8\n')
    (fixture / 'raw.m.dat').write_bytes(b'INCORRECT ASCII PATH\n')
    for name, suffix in [('cursor-filename-overlong', b'\xc1\xad'),
                         ('cursor-filename-nonscalar', b'\xed\xa0\x80')]:
        body = b'raw.' + suffix + b'\n'
        saved = b'EXACT PATH\n'
        (fixture / os.fsdecode(b'raw.' + suffix + b'.dat')).write_bytes(saved)
        row = {'name': name}
        case = (name, body, b'', b':e <cfile>.da', False)
        for side, native in [('native', True), ('rust', False)]:
            observed = report.observe(
                case, b'', native, cwd=fixture, startup_config=raw_config,
                startup_ready=lambda screen: screen['rows'][0].startswith('raw.'),
                following=(b'\t', b'\r'),
                following_ready={b'\r': lambda screen: screen['rows'][0] == 'EXACT PATH'},
            )
            assert bytes(observed['saved']) == saved, (name, side)
            row[side] = observed
        fields = ('post', 'acknowledged', 'following', 'source', 'saved', 'exit', 'restored')
        row['differences'] = [key for key in fields if row['native'][key] != row['rust'][key]]
        rows.append(row)
        output.write_text(json.dumps(rows))
        print(name, row['differences'], flush=True)
        check_fixed(row, fixture)
    assert len(rows) == 51 and not any(row['differences'] for row in rows)

    # 端末から受け取った完全な非スカラーUTF-8列を補完と実行へ渡す。
    original = b'alpha\nnext\nlast\n'
    selected = b'EXACT PHYSICAL INPUT PATH\n'
    for name, code in [('surrogate', b'\xed\xa0\x80'), ('above-unicode', b'\xf4\x90\x80\x80')]:
        prefix = b'physical-' + code
        (fixture / os.fsdecode(prefix + b'-candidate')).write_bytes(selected)
        for verb, command, following, expected in [
            ('set-shell', b':set sh=' + prefix, (b'\t', b'\r', b':set sh?\r'), original),
            ('edit', b':edit ' + prefix, (b'\t', b'\r'), selected),
        ]:
            label = f'physical-{name}-{verb}'
            row = {'name': label, 'command': list(command)}
            case = (label, original, b'', command, False)
            for side, native in [('native', True), ('rust', False)]:
                row[side] = report.observe(case, b'', native, cwd=fixture, following=following)
            differences = [key for key in fields if row['native'][key] != row['rust'][key]]
            row['differences'] = differences
            rows.append(row)
            output.write_text(json.dumps(rows))
            print(label, differences, flush=True)
            check_fixed(row, fixture)
            for side in ['native', 'rust']:
                observed = row[side]
                after_tab = observed['following'][0]['screen']['rows'][-1]
                assert after_tab.endswith('-candidate'), (label, side, after_tab)
                assert bytes(observed['saved']) == expected, (label, side, observed['saved'])
                assert bytes(observed['source']) == original and observed['restored'], (label, side)
    assert len(rows) == 55 and not any(row['differences'] for row in rows)
    assert not fixed, ('unused fixed filename completion cases', list(fixed))
