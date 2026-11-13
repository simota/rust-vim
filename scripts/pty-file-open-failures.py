#!/usr/bin/env python3
"""open失敗99条件の診断・readonly警告・後続編集/保存を実端末で比較する。"""
from pathlib import Path
import hashlib
import importlib.util
import json
import os
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
reference = Path(os.environ.get('RV_COMPLETION_VIM') or shutil.which('vim')).resolve()
output = Path(os.environ.get('RV_OPEN_FAILURE_PTY_OBSERVATIONS', ROOT / 'target/file-open-failures-pty.json')).resolve()
output.parent.mkdir(parents=True, exist_ok=True)
native_only = os.environ.get('RV_OPEN_FAILURE_PTY_NATIVE_ONLY') == '1'
if os.geteuid() == 0:
    with tempfile.TemporaryDirectory(prefix='rv-open-failure-child-') as directory:
        child_root = Path(directory)
        child_root.chmod(0o700)
        os.chown(child_root, 65534, 65534)
        env = {**os.environ, 'RV_COMPLETION_VIM':str(reference),
               'RV_OPEN_FAILURE_PTY_OBSERVATIONS':str(child_root / 'observations.json')}
        run = subprocess.run([sys.executable, str(Path(__file__).resolve())], env=env, user=65534, group=65534)
        for path in child_root.glob('observations*.json'):
            suffix = path.name[len('observations'):]
            shutil.copy2(path, output.with_name(output.stem + suffix))
        unexpected = child_root / 'observer/target/global-read-report-pty-unexpected.json'
        if unexpected.exists():
            shutil.copy2(unexpected, output.with_suffix('.unexpected.json'))
        raise SystemExit(run.returncode)
version = subprocess.check_output([str(reference), '--version'], text=True)
assert version.startswith('VIM - Vi IMproved 8.2 ') and 'Big version without GUI' in version
spec = importlib.util.spec_from_file_location('report', Path(__file__).with_name('pty-global-read-report.py'))
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.VIM = str(reference)
report.OTHER = b'unused\n'
fixtures = ROOT / 'crates/rust-vim/tests/fixtures'
cases = json.loads((fixtures / 'file_open_failures_native.json').read_text())
entries = json.loads((fixtures / 'file_open_failures_files.json').read_text())
assert len(cases) == 99
output.with_suffix('.reference.json').write_text(json.dumps({'path':str(reference), 'sha':hashlib.sha256(reference.read_bytes()).hexdigest(), 'version':version}))

def settle(screen):
    return b'\r' if 'Press ENTER' in screen['rows'][-1] else b''

with tempfile.TemporaryDirectory(prefix='rv-open-failure-pty-') as directory:
    root = Path(directory)
    fixture = root / 'fixture'
    fixture.mkdir()
    observer = root / 'observer/target'
    observer.mkdir(parents=True)
    report.ROOT = observer.parent
    fds = {}
    for name, entry in entries.items():
        path = fixture / name
        path.parent.mkdir(parents=True, exist_ok=True)
        if 'target' in entry:
            path.symlink_to(entry['target'])
        elif entry['data'] is None:
            path.mkdir(exist_ok=True)
            fds[name] = os.open(path, os.O_RDONLY | os.O_DIRECTORY)
        else:
            path.write_bytes(bytes(entry['data']))
            fds[name] = os.open(path, os.O_RDONLY)
    for directories in [False, True]:
        for name, entry in entries.items():
            if 'target' not in entry and (entry['data'] is None) == directories:
                (fixture / name).chmod(entry['mode'] & 0o7777)

    def archive():
        result = {}
        for name, entry in entries.items():
            if 'target' in entry:
                result[name] = {'mode':(fixture / name).lstat().st_mode, 'target':os.readlink(fixture / name)}
            else:
                meta = os.fstat(fds[name])
                data = os.pread(fds[name], meta.st_size, 0) if entry['data'] is not None else None
                result[name] = {'mode':meta.st_mode, 'data':list(data) if data is not None else None,
                                'sha':hashlib.sha256(data).hexdigest() if data is not None else None}
        return result

    before = archive()
    assert before == entries
    output.with_suffix('.fixture-before.json').write_text(json.dumps(before))
    rows = []
    try:
        for index, native in enumerate(cases):
            case = native['input']
            warning = case['setup'] == 'set ro' and case['verb'].startswith('read')
            prelude = b':set noro\r' + ((':' + case['setup'] + '\r').encode() if case['setup'] else b'')
            command = (':' + case['verb'] + ' fixture/' + case['path'] + '\r').encode()
            expected = b'PTY ' + ('\n'.join(native['body']) + '\n').encode()
            row = {'index':index, 'input':case, 'prelude':list(prelude), 'command':list(command),
                   'warning_expected':warning, 'expected_saved':list(expected)}
            os.environ.clear()
            os.environ.update({'PATH':'/usr/bin:/bin', 'TERM':'xterm-256color', 'LC_ALL':'C.UTF-8'})
            for side, is_native in ([('native',True)] if native_only else [('native',True),('rust',False)]):
                row[side] = report.observe((f'open-failure-{index}',b'current\nnext\n',prelude,command,warning), b'',is_native,
                                           following=[settle,b'ggIPTY \x1b\x0c'],cwd=root)
                output.write_text(json.dumps(rows + [row]))
            row['differences'] = [] if native_only else [field for field in ['during','post','acknowledged','following','source','saved','exit','restored']
                if row['native'][field] != row['rust'][field]]
            for side in (['native'] if native_only else ['native','rust']):
                if row[side]['saved'] != list(expected): row['differences'].append('expected_saved.' + side)
                assert row[side]['source'] == list(b'current\nnext\n') and row[side]['exit'] == 0 and row[side]['restored']
                assert (row[side]['during'] is not None) == warning
            rows.append(row)
            output.write_text(json.dumps(rows))
            print(index,row['differences'],flush=True)
        after = archive()
        output.with_suffix('.fixture-after.json').write_text(json.dumps(after))
        assert before == after
        assert len(rows) == 99 and not any(row['differences'] for row in rows)
    finally:
        output.with_suffix('.fixture-finally.json').write_text(json.dumps(archive()))
        unexpected = observer / 'global-read-report-pty-unexpected.json'
        if unexpected.exists(): shutil.copy2(unexpected, output.with_suffix('.unexpected.json'))
        for fd in fds.values(): os.close(fd)
        for name in ['blocked','search-only']: (fixture / name).chmod(0o700)
