#!/usr/bin/env python3
"""大小変換後の保存を比較し、設計で定めたLatin1拒否2件は両結果を検証する。"""
import json
from pathlib import Path
import shutil
import subprocess
import tempfile

vim = shutil.which('vim')
version = subprocess.check_output([vim, '--version'], text=True)
assert version.startswith('VIM - Vi IMproved 8.2 ')
cases = [(initial, r'%s/\(.\)/' + control + r'\1/g')
         for initial in [b'\xffa\n', b'a\x80b\n', b'\0a\n']
         for control in [r'\u', r'\U', r'\l', r'\L']]
observations = []
differences = []
for index, (initial, command) in enumerate(cases):
    with tempfile.TemporaryDirectory(prefix='rust-vim-case-bytes-') as directory:
        root = Path(directory)
        source = root / 'input'
        source.write_bytes(initial)
        native = subprocess.run([vim, '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-es',
            '--cmd', 'set fencs=utf-8,cp932,euc-jp,latin1', str(source), '-c', command,
            '-c', "call writefile([json_encode(getline(1,'$'))], 'native-lines')", '-c', 'wq!'],
            cwd=root, capture_output=True, timeout=10)
        assert native.returncode == 0, (index, native.stderr)
        native_text = '\n'.join(line.replace('\n', '\0') for line in json.loads((root / 'native-lines').read_text()))
        expected = source.read_bytes()
        source.write_bytes(initial)
        (root / 'keys').write_text(':' + command + '\r:w!\r')
        actual = json.loads(subprocess.check_output(['target/debug/examples/ex-driver', str(source), str(root / 'keys')], text=True))
        saved = source.read_bytes()
        assert actual['text'] == native_text, index
        designed = index in [0, 1]
        if designed:
            assert initial == b'\xffa\n' and command in [r'%s/\(.\)/\u\1/g', r'%s/\(.\)/\U\1/g']
            assert native_text == 'ŸA' and expected == b'\xbfA\n' and saved == initial, index
        else:
            assert saved == expected, (index, expected, saved)
        result = {'case': index, 'input': list(initial), 'command': command,
                  'native_text': native_text, 'rust_text': actual['text'],
                  'native_bytes': list(expected), 'rust_bytes': list(saved),
                  'designed_latin1_refusal': designed}
        observations.append(result)
        if designed:
            differences.append(result)
assert len(observations) == 12 and len(differences) == 2
Path('target/substitute-case-bytes.json').write_text(json.dumps({'vim_version': version,
    'vim_executable': vim, 'observations': observations, 'designed_differences': differences}, ensure_ascii=False, indent=2))
print('Substitute case bytes: 12 buffer results and 10 saves matched; 2 designed Latin1 refusals verified')
