#!/usr/bin/env python3
"""CIとローカル差分検証がDockerfileと同じVim 8.2.3995を使うことを確かめる。"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--vim', type=Path, help='検証する実行ファイル。既定はPATHのvim。')
    args = parser.parse_args()
    executable = args.vim or shutil.which('vim')
    if executable is None:
        raise SystemExit('Vim reference: vim was not found in PATH')
    executable = Path(executable).resolve(strict=True)
    sha256 = hashlib.sha256(executable.read_bytes()).hexdigest()
    mode = executable.stat().st_mode
    version = subprocess.check_output([executable, '--version'], text=True)
    errors = []
    if not version.startswith('VIM - Vi IMproved 8.2 '):
        errors.append('expected Vim 8.2')
    if 'Included patches: 1-3995' not in version.splitlines():
        errors.append('expected exactly patches 1-3995 from Dockerfile; select that vim in PATH')
    initial = b'a a\na a\na a\nend\n'
    expected = b'X a\nX a\nX a\nend\n'
    observations = []
    for count in [2, 2147483646, 2147483647, 2147483648]:
        with tempfile.TemporaryDirectory(prefix='rv-vim-reference-') as directory:
            root = Path(directory)
            source = root / 'input'
            source.write_bytes(initial)
            run = subprocess.run(
                [executable, '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-es',
                 str(source), '-c', 'normal! gg0', '-c', f's/a/X/ {count}',
                 '-c', "call writefile([v:errmsg], 'error')", '-c', 'wq!'],
                cwd=root, capture_output=True, timeout=10)
            diagnostic = (root / 'error').read_text().strip()
            saved = source.read_bytes()
            wanted = b'X a\nX a\na a\nend\n' if count == 2 else expected
            matched = run.returncode == 0 and diagnostic == '' and saved == wanted
            observations.append({'count': count, 'exit': run.returncode,
                                 'diagnostic': diagnostic, 'saved': list(saved),
                                 'expected': list(wanted), 'matched': matched})
            if not matched:
                errors.append(f'count {count}: behavior differs from upstream 8.2.3995')
    if hashlib.sha256(executable.read_bytes()).hexdigest() != sha256 or executable.stat().st_mode != mode:
        errors.append('reference executable changed during the checks')
    output = Path(os.environ.get('RV_VIM_REFERENCE_OBSERVATIONS', 'target/vim-reference.json'))
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text(json.dumps({'executable': str(executable),
                                  'sha256': sha256, 'mode': mode,
                                  'version': version, 'observations': observations,
                                  'errors': errors}, ensure_ascii=False, indent=2))
    if errors:
        raise SystemExit('Vim reference: ' + '; '.join(errors))
    print('Vim reference: upstream 8.2.3995 version and 4 saved-byte controls matched')


if __name__ == '__main__':
    main()
