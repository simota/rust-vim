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
OUTPUT = Path(os.environ.get(
    'RV_WRITE_DIRECTORY_OBSERVATIONS', report.ROOT / 'target/write-directory-pty.json'))
# Recorded with the fixed Vim 8.2.3995.
FIXED = {(item['case'], item['cols']): item['phases'] for item in json.loads(
    Path(__file__).with_name('write-directory-native.json').read_text(encoding='utf-8'))}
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
    ('force', b'write! directory'),
    ('force-quit', b'wq! directory'),
    ('force-absolute', b'write! <cwd>/directory'),
    ('force-link-slash', b'write! link/'),
    ('force-raw', b'write! $RV_WRITE_DIR_RAW'),
    ('force-range', b'1write! directory'),
    ('force-prior', b'1print | write! directory'),
    ('force-quit-prior', b'1print | wq! directory'),
    ('force-stop-suffix', b'write! directory | 2'),
    ('force-silent', b'silent write! directory'),
    ('force-silent-raw', b'silent write! $RV_WRITE_DIR_RAW'),
    ('force-silent-absolute', b'silent write! <cwd>/directory'),
    ('force-silent-ruler', b'set ruler | silent write! <cwd>/directory'),
    ('force-suppress', b'silent! write! directory'),
    ('force-continue', b'silent! write! directory | 2'),
    ('append', b'write >> directory'),
    ('append-prior', b'1print | write >> directory'),
]


def stable_phases(phases, root):
    root_name = str(root)
    masked = root_name[:-8] + '________'
    result = []
    for phase in phases:
        screen = phase['screen']
        rows = []
        joined = ''.join(screen['rows']).replace(root_name, masked)
        offset = 0
        for row in screen['rows']:
            rows.append(joined[offset:offset + len(row)])
            offset += len(row)
        keys = bytes(phase['keys']).replace(os.fsencode(root_name), os.fsencode(masked))
        result.append({**phase, 'keys': list(keys), 'screen': {**screen, 'rows': rows}})
    return result


def compare(case, answers=()):
    label, command, cols = case
    with TemporaryDirectory(prefix='rv-e17-cwd-', dir='/tmp') as local:
        root = Path(local)
        target = root / 'directory'
        target.mkdir()
        (target / 'protected').write_bytes(b'unchanged\n')
        link = root / 'link'
        link.symlink_to('directory', target_is_directory=True)
        raw_target = root / os.fsdecode(b'raw\xff')
        raw_target.mkdir()
        (raw_target / 'protected').write_bytes(b'raw directory\n')
        command = command.replace(b'<cwd>', os.fsencode(root))
        keys = [b':' + command + b'\r', *answers, b'\r', b'\x1b\x0c']
        completed = {}
        if b'silent!' not in command:
            completed[keys[len(answers)]] = lambda screen: any(
                row.startswith(('E17: ', 'E502: ')) for row in screen['rows'])
        elif command.endswith(b' | 2'):
            completed[keys[0]] = lambda screen: screen['cursor'] == [0, 1]
        observations = []
        for native in (True, False):
            row = report.observe(
                (label, BODY, b'', b'gg0', False), b'', native,
                following=keys, following_ready=completed, cwd=root,
                initial_size=(24, cols), disable_viminfo=True)
            assert bytes(row['saved']) == BODY
            assert (target / 'protected').read_bytes() == b'unchanged\n'
            assert (raw_target / 'protected').read_bytes() == b'raw directory\n'
            assert link.readlink() == Path('directory')
            assert set(root.iterdir()) == {target, link, raw_target}
            observations.append(row['following'])
        expected = FIXED[(label, cols)]
        for editor, phases in zip(('native', 'rust'), observations, strict=True):
            observed = stable_phases(phases, root)
            assert observed == expected, ('fixed directory write', label, cols, editor, expected, observed)
        return {'case': label, 'cols': cols, 'native': observations[0], 'rust': observations[1]}


def main():
    with TemporaryDirectory(prefix='rv-e17-home-') as home:
        os.environ['HOME'] = home
        os.environb[b'RV_WRITE_DIR_RAW'] = b'raw\xff'
        cases = [(label, command, width) for label, command in CASES for width in (55, 100)]
        cases += [('relative-boundary', b'write directory', width) for width in (56, 57)]
        cases.append(('wrapped-command', b'write ' + b'./' * 30 + b'directory', 55))
        cases.append(('force-wrapped', b'write! ' + b'./' * 30 + b'directory', 55))
        reversed_cases = [
            ('copy-reversed', b'2,1write directory'),
            ('copy-quit-reversed', b'2,1wq directory'),
            ('copy-raw-reversed', b'2,1write $RV_WRITE_DIR_RAW'),
            ('copy-quit-raw-reversed', b'2,1wq $RV_WRITE_DIR_RAW'),
            ('force-reversed', b'2,1write! directory'),
            ('force-quit-reversed', b'2,1wq! directory'),
            ('force-raw-reversed', b'2,1write! $RV_WRITE_DIR_RAW'),
            ('force-quit-raw-reversed', b'2,1wq! $RV_WRITE_DIR_RAW'),
            ('force-reversed-no-overwrite', b'set shortmess-=O | 2,1write! directory'),
        ]
        with ThreadPoolExecutor(max_workers=4) as pool:
            rows = list(pool.map(compare, cases))
            rows.extend(pool.map(
                lambda case: compare(case, (b'y',)),
                ((label, command, width) for label, command in reversed_cases
                 for width in (55, 100))))
    OUTPUT.write_text(json.dumps(rows))
    assert set(FIXED) == {(row['case'], row['cols']) for row in rows}
    failures = [(row['case'], row['cols']) for row in rows if row['native'] != row['rust']]
    assert not failures, failures
    print(f'Directory write errors: {len(rows)} Native/Main comparisons passed')


if __name__ == '__main__':
    main()
