#!/usr/bin/env python3
"""逆順行範囲の回答・再開・ファイル診断をNativeの全状態と照合する。"""
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

from mapping_reference import native_state

assert subprocess.check_output(['vim', '--version'], text=True).startswith('VIM - Vi IMproved 8.2 ')
repository = Path(__file__).resolve().parents[1]
driver = repository / 'target/debug/examples/ex-driver'
output = Path(os.environ.get('RV_REVERSED_RANGE_OBSERVATIONS', 'target/reversed-range.json'))
output.parent.mkdir(parents=True, exist_ok=True)
initial = b'alpha\n beta\nlast\n'
rows = []
with tempfile.TemporaryDirectory(prefix='rv-reversed-') as directory:
    root = Path(os.environ.get('RV_REVERSED_RANGE_FIXTURE', directory))
    root.mkdir(parents=True, exist_ok=True)
    payload, destination = root / 'payload', root / 'written'
    payload.write_bytes(b'added\n')
    original = ['3,1delete', '3,1delete | set nu', '3,1print',
                '3,1read ++ff=bad missing', '99,1read ++ff=bad missing', '3;1delete']
    asynchronous = ['set nu? | 3,1delete', 'set nu? | 3,1read ++ff=bad missing',
                    f'3,1read {payload}', f'3,1read {root / "missing"}',
                    f'3,1read {payload} | set nu', f'3,1read {payload} | 1print']
    ownership = [f'2,1read {payload}', f'3,1read {payload}*',
                 f'set nu? | 3,1read {payload}', '?.?;?.?delete', f'3,1write {destination}']
    continued = [f'3,1write {destination} | {tail}' for tail in ['set nu', 'set nu?', '1print', '1,2print', 'bogus', f'read {payload}']]
    cases = [(group, command, answer)
             for group, commands, answers in [
                 ('original', original, ['y', 'n', '\x1b', '\x03', 'Yn']),
                 ('async', asynchronous, ['y', 'n', 'Yn']),
                 ('ownership', ownership, ['y', 'n', 'Yy']),
                 ('continued', continued, ['y', 'n', 'Yy'])]
             for command in commands for answer in answers]
    assert len(cases) == 81
    try:
        for index, (group, command, answer) in enumerate(cases):
            case_root = root / str(index)
            case_root.mkdir(exist_ok=True)
            keys = ':' + command + '\r' + answer
            destination.unlink(missing_ok=True)
            native = native_state(initial.decode().rstrip('\n'), '', keys, case_root,
                                  observed_options=['nu'], capture_messages=True, finish_normal_observation=True)
            metadata = json.loads((case_root / 'observer-exit.json').read_text())
            native_file = list((case_root / 'vim-input').read_bytes())
            native_destination = list(destination.read_bytes()) if destination.exists() else None
            destination.unlink(missing_ok=True)
            source = case_root / 'vim-input'
            source.write_bytes(initial)
            program = case_root / 'program.json'
            program.write_text(json.dumps({'commands': [], 'keys': keys + '\x1b',
                'physical_keys': True, 'observe_output': True,
                'observe_range_confirmation': True, 'observed_options': ['nu']}))
            run = subprocess.run([str(driver), str(source), str(program), '--commands'],
                                 capture_output=True, text=True, timeout=10)
            (case_root / 'rust-stdout').write_text(run.stdout)
            (case_root / 'rust-stderr').write_text(run.stderr)
            assert run.returncode == 0, (index, run.returncode, run.stderr)
            rust = json.loads(run.stdout)
            rust_file = list(source.read_bytes())
            rust_destination = list(destination.read_bytes()) if destination.exists() else None
            writes_destination = command == f'3,1write {destination}' or command.startswith(f'3,1write {destination} | ')
            expected_destination = list(initial) if writes_destination and answer in ['y', 'Yy'] else None
            differences = [key for key in native if native[key] != rust.get(key)]
            if native_file != rust_file or native_file != list(initial):
                differences.append('file')
            if native_destination != rust_destination or native_destination != expected_destination:
                differences.append('destination')
            rows.append({'case': index, 'group': group, 'command': command,
                'response': answer, 'keys': keys, 'native_meta': metadata,
                'native': native, 'rust': rust, 'native_file': native_file,
                'rust_file': rust_file, 'native_destination': native_destination,
                'rust_destination': rust_destination, 'native_exit': metadata['exit'],
                'rust_exit': run.returncode, 'differences': differences})
            output.write_text(json.dumps(rows))
            assert metadata['mode'] == 'n', (index, metadata)
        assert not any(row['differences'] for row in rows), [(row['case'], row['differences']) for row in rows if row['differences']]
    except BaseException:
        shutil.copytree(root, Path(tempfile.mkdtemp(prefix='reversed-range-failure-', dir=output.parent)), dirs_exist_ok=True)
        raise
    finally:
        output.write_text(json.dumps(rows))
print('Reversed range: 81 complete states/diagnostics/original and destination files matched Vim 8.2', flush=True)
