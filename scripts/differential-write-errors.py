#!/usr/bin/env python3
"""逆順wq失敗27件と通常Ex/global2件の全状態・診断・独立fileを照合する。"""
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
from mapping_reference import native_state

assert subprocess.check_output(['vim', '--version'], text=True).startswith('VIM - Vi IMproved 8.2 ')
repository = Path(__file__).resolve().parents[1]
output = Path(os.environ.get('RV_WRITE_ERRORS_OBSERVATIONS', repository / 'target/write-errors.json'))
output.parent.mkdir(parents=True, exist_ok=True)
initial = b'alpha\n beta\nlast\n'
rows = []
original_popen = subprocess.Popen
case_root = None
if os.geteuid() == 0:
    def unprivileged_popen(*args, **kwargs):
        source = case_root / 'vim-input'
        if source.exists():
            source.chmod(0o666)
        return original_popen(*args, user=65534, group=65534, extra_groups=[], **kwargs)
    subprocess.Popen = unprivileged_popen
with tempfile.TemporaryDirectory(prefix='rv-write-errors-') as directory:
    root = Path(os.environ.get('RV_WRITE_ERRORS_FIXTURE', directory))
    root.mkdir(parents=True, exist_ok=True)
    if os.geteuid() == 0:
        root.chmod(0o755)
    folder, denied, existing = root / 'directory', root / 'denied', root / 'existing'
    folder.mkdir(exist_ok=True)
    denied.mkdir(exist_ok=True)
    denied.chmod(0o500)
    def files():
        return {'existing': list(existing.read_bytes()),
                'directory': sorted(p.name for p in folder.iterdir()),
                'denied': sorted(p.name for p in denied.iterdir()),
                'missing': (root / 'missing').exists(),
                'denied_mode': denied.stat().st_mode & 0o777}
    targets = [('exists', False, existing), ('directory', False, folder),
               ('directory-force', True, folder), ('missing', False, root / 'missing/file'),
               ('missing-force', True, root / 'missing/file'), ('denied', False, denied / 'file'),
               ('denied-force', True, denied / 'file'), ('exists-tail', False, existing)]
    cases = [(name, f'3,1wq{"!" if force else ""} {target}' + (' | set nu' if name == 'exists-tail' else ''), answer, True)
             for name, force, target in targets for answer in ['y', 'n', 'Yy']]
    cases += [('ordinary', f'wq {existing} | set nu', '', False),
              ('global', f'global/alpha/wq {existing} | set nu', '', False)]
    cases += [('unavailable-copy', f'3,1wq ++enc=not-a-codec {existing}', answer, True) for answer in ['y', 'n', 'Yy']]
    assert len(cases) == 29
    try:
        for index, (kind, command, answer, reversed_range) in enumerate(cases):
            case_root = root / (str(index) if reversed_range else f'context-{index - 24}')
            case_root.mkdir(exist_ok=True)
            if os.geteuid() == 0:
                case_root.chmod(0o777)
            keys = ('' if reversed_range else ':set nonu\r') + ':' + command + '\r' + answer
            existing.write_bytes(b'untouched\n')
            before = files()
            native = native_state(initial.decode().rstrip('\n'), '', keys, case_root,
                                  observed_options=['nu'], capture_messages=True, finish_normal_observation=True)
            metadata = json.loads((case_root / 'observer-exit.json').read_text())
            source = case_root / 'vim-input'
            native_file, native_side = list(source.read_bytes()), files()
            existing.write_bytes(b'untouched\n')
            source.write_bytes(initial)
            program = case_root / 'program.json'
            program.write_text(json.dumps({'commands': [], 'keys': keys + '\x1b', 'physical_keys': True,
                'observe_output': True, 'observe_range_confirmation': reversed_range, 'observed_options': ['nu']}))
            run = subprocess.run([str(repository / 'target/debug/examples/ex-driver'), str(source), str(program), '--commands'],
                                 capture_output=True, text=True, timeout=10)
            (case_root / 'rust-stdout').write_text(run.stdout)
            (case_root / 'rust-stderr').write_text(run.stderr)
            assert run.returncode == 0, (index, run.returncode, run.stderr)
            rust = json.loads(run.stdout)
            row = {'case': index, 'kind': kind, 'command': command, 'response': answer, 'keys': keys,
                   'native_meta': metadata, 'native': native, 'rust': rust, 'native_file': native_file,
                   'rust_file': list(source.read_bytes()), 'before': before, 'native_side': native_side,
                   'rust_side': files(), 'native_exit': metadata['exit'], 'rust_exit': run.returncode}
            row['differences'] = [key for key in native if native[key] != rust.get(key)]
            if row['native_file'] != list(initial) or row['rust_file'] != list(initial):
                row['differences'].append('source')
            if row['native_side'] != before or row['rust_side'] != before:
                row['differences'].append('independent files')
            rows.append(row)
            output.write_text(json.dumps(rows))
            assert metadata['mode'] == 'n', (index, metadata)
        assert len(rows) == 29 and not any(row['differences'] for row in rows), [(row['case'], row['differences']) for row in rows if row['differences']]
    except BaseException:
        archive_parent = output.parent.resolve()
        if archive_parent.is_relative_to(root.resolve()):
            archive_parent = root.resolve().parent
        assert archive_parent != root.resolve(), 'fixture must be a dedicated directory'
        shutil.copytree(root, Path(tempfile.mkdtemp(prefix='write-errors-failure-', dir=archive_parent)), dirs_exist_ok=True)
        raise
    finally:
        output.write_text(json.dumps(rows))
        subprocess.Popen = original_popen
print('Write failures: 29 complete states/diagnostics/independent files and permissions matched Vim 8.2', flush=True)
