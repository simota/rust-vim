#!/usr/bin/env python3
"""定義済み環境変数の前処理をNativeの実保存先へ照合する。"""
import json
import os
from pathlib import Path
import subprocess
import tempfile

assert subprocess.check_output(['vim', '--version'], text=True).startswith('VIM - Vi IMproved 8.2 ')
count = 0
for value in ['plain', '日本', 'with space', 'a-b', 'x_y']:
    environment = {**os.environ, 'RV_PATH_TEST': value}
    names = ['p-$RV_PATH_TEST', 'p-${RV_PATH_TEST}', 'p-$RV_PATH_TEST-end', 'p-${RV_PATH_TEST}-end']
    actual = json.loads(subprocess.check_output(['target/debug/examples/environment-driver', *names], env=environment, text=True))
    for name, rust in zip(names, actual):
        with tempfile.TemporaryDirectory(prefix='rust-vim-env-') as directory:
            script = "call setline(1, 'X')\nexecute " + json.dumps('write ' + name) + '\nqa!\n'
            subprocess.run(['vim', '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-es'], cwd=directory,
                           input=script, text=True, env=environment, check=True, timeout=10)
            files = list(Path(directory).iterdir())
            assert len(files) == 1
            assert os.fsencode(files[0].name) == bytes(rust), (name, value, files, rust)
            assert files[0].read_bytes() == b'X\n'
            count += 1
print(f'Filename environment preprocessing: {count} destinations matched Vim 8.2')


VIM_SCRIPT = """
execute readfile('command', 'b')[0]
call writefile(getline(1, '$'), 'buffer')
qa!
"""
EX_CASES = (
    ('$RV_PREFIX~/target', 'prefix<home>/target'),
    ('${RV_PREFIX}~/target', 'prefix<home>/target'),
    ('$RV_PREFIX$RV_SECOND~/target', 'prefixother<home>/target'),
    ('$RV_ABSOLUTE~/target', '<absolute><home>/target'),
    ('literal$RV_PREFIX~/target', 'literalprefix~/target'),
    ('$RV_PREFIX/~/target', 'prefix/~/target'),
    (r'$RV_PREFIX\~/target', 'prefix~/target'),
    ('$RV_EMPTY~/target', '~/target'),
)
DRIVER = Path('target/debug/examples/ex-driver').resolve()


def compare_ex(verb, argument, destination, root, env):
    source = root / 'source'
    target = root / destination
    later = root / 'later'
    original = b'original\n'
    read = b'destination\n'
    source.write_bytes(original)
    target.parent.mkdir(parents=True, exist_ok=True)
    if verb in ('read', 'edit'):
        target.write_bytes(read)
    command = f'{verb} {argument} | write later'
    (root / 'command').write_text(command, encoding='utf-8')
    (root / 'probe.vim').write_text(VIM_SCRIPT, encoding='utf-8')
    subprocess.run(['vim', '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-es',
                    '-S', 'probe.vim', 'source'], cwd=root, env=env,
                   capture_output=True, check=True, timeout=10)
    expected = read if verb == 'edit' else original + read if verb == 'read' else original
    saved = read if verb in ('edit', 'read') else original
    assert target.read_bytes() == saved and source.read_bytes() == original, command
    if verb == 'wq':
        assert not later.exists() and not (root / 'buffer').exists(), command
    else:
        assert (root / 'buffer').read_bytes() == later.read_bytes() == expected, command
        later.unlink()
    if verb in ('write', 'wq'):
        target.unlink()
    (root / 'program').write_text(json.dumps(dict(commands=[command], observe_quit=True)),
                                  encoding='utf-8')
    result = subprocess.check_output([DRIVER, 'source', 'program', '--commands'],
                                     cwd=root, env=env, timeout=10)
    state = json.loads(result)
    actual = state['text'].encode() + b'\n'
    assert state['quit'] == (verb == 'wq'), command
    assert actual == expected and source.read_bytes() == original, (command, destination, expected, actual)
    assert target.read_bytes() == saved, (command, destination)
    if verb == 'wq':
        assert not later.exists(), command
    else:
        assert later.read_bytes() == expected, (command, destination)


count = 0
for home_name in ('home', 'home with spaces'):
    for argument, destination in EX_CASES:
        for verb in ('edit', 'read', 'write', 'wq'):
            with tempfile.TemporaryDirectory(prefix='rust-vim-ex-env-') as directory:
                root = Path(directory).resolve()
                home = root / home_name
                home.mkdir()
                absolute = root / 'absolute'
                environment = dict(os.environ, HOME=str(home), SHELL='/bin/sh', LC_ALL='C.UTF-8',
                                   RV_PREFIX='prefix', RV_SECOND='other', RV_ABSOLUTE=str(absolute),
                                   RV_EMPTY='')
                resolved = destination.replace('<home>', str(home)).replace('<absolute>', str(absolute))
                compare_ex(verb, argument, resolved, root, environment)
                count += 1
print(f'Filename environment expansion and Ex continuation: {count} cases matched Vim 8.2')
