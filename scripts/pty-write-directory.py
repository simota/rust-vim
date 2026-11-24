#!/usr/bin/env python3
"""ディレクトリへの保存拒否とEnter確認を固定Vimの実端末と照合する。"""
from concurrent.futures import ThreadPoolExecutor
import importlib.util
import json
import os
from pathlib import Path
from tempfile import TemporaryDirectory

SPEC = importlib.util.spec_from_file_location(
    'report', Path(__file__).with_name('pty-global-read-report.py'))
report = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(report)
report.OTHER = b'unused\n'
BODY = b'original\nlast\n'
CASES = [
    ('relative', b'write directory'),
    ('absolute', b'write <cwd>/directory'),
    ('dot-relative', b'write ./directory'),
    ('parent', b'write directory/../directory'),
    ('slash', b'write directory/'),
    ('symlink', b'write link'),
    ('symlink-slash', b'write link/'),
    ('raw', b'write $RV_WRITE_DIR_RAW'),
    ('exit', b'wq directory'),
    ('range', b'1write directory'),
    ('prior-output', b'1print | write directory'),
    ('stop-suffix', b'write directory | 2'),
    ('silent', b'silent write directory'),
    ('suppress', b'silent! write directory'),
    ('suppress-continue', b'silent! write directory | 2'),
]


def compare(case):
    label, command, cols = case
    with TemporaryDirectory(prefix='rv-e17-cwd-') as local:
        root = Path(local)
        target = root / 'directory'
        target.mkdir()
        (target / 'protected').write_bytes(b'unchanged\n')
        link = root / 'link'
        link.symlink_to('directory', target_is_directory=True)
        os.mkdir(os.fsencode(root) + b'/raw\xff')
        command = command.replace(b'<cwd>', os.fsencode(root))
        keys = [b':' + command + b'\r', b'\r', b'\x1b\x0c']
        observations = []
        for native in (True, False):
            row = report.observe(
                (label, BODY, b'', b'gg0', False), b'', native,
                following=keys, cwd=root, initial_size=(24, cols), disable_viminfo=True)
            assert bytes(row['saved']) == BODY
            assert (target / 'protected').read_bytes() == b'unchanged\n'
            assert link.readlink() == Path('directory')
            observations.append(row['following'])
        return {'case': label, 'cols': cols, 'native': observations[0], 'rust': observations[1]}


def main():
    with TemporaryDirectory(prefix='rv-e17-home-') as home:
        os.environ['HOME'] = home
        os.environb[b'RV_WRITE_DIR_RAW'] = b'raw\xff'
        cases = [(label, command, width) for label, command in CASES for width in (55, 100)]
        cases += [('relative-boundary', b'write directory', width) for width in (56, 57)]
        cases.append(('wrapped-command', b'write ' + b'./' * 30 + b'directory', 55))
        with ThreadPoolExecutor(max_workers=4) as pool:
            rows = list(pool.map(compare, cases))
    report.ROOT.joinpath('target/write-directory-pty.json').write_text(json.dumps(rows))
    failures = [(row['case'], row['cols']) for row in rows if row['native'] != row['rust']]
    assert not failures, failures
    print(f'Directory write errors: {len(rows)} Native/Main comparisons passed')


if __name__ == '__main__':
    main()
