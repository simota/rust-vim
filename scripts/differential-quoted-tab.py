#!/usr/bin/env python3
"""Ctrl-V引用Tabの履歴・逆順range回答・保存をNativeの全状態と照合する。"""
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
output = Path(os.environ.get('RV_QUOTED_TAB_OBSERVATIONS', repository / 'target/quoted-tab.json'))
output.parent.mkdir(parents=True, exist_ok=True)
initial = b'alpha\n beta\nlast\n'
rows = []
with tempfile.TemporaryDirectory(prefix='rv-reversed-') as directory:
    root = Path(os.environ.get('RV_QUOTED_TAB_FIXTURE', directory))
    root.mkdir(parents=True, exist_ok=True)
    payload, destination = root / 'payload', root / 'written'
    payload.write_bytes(b'added\n')
    tails = [prefix+'bogus' for prefix in ['', '  ', '\t', ':', ': \t']]
    cases = [('prefix', f'3,1write {destination} | {tail}', answer)
             for tail in tails for answer in ['y', 'n', 'Yy']]
    assert len(cases) == 15
    try:
        for index, (group, command, answer) in enumerate(cases):
            case_root = root / str(index)
            case_root.mkdir(exist_ok=True)
            keys = ':' + command + '\r' + answer
            destination.unlink(missing_ok=True)
            native = native_state(initial.decode().rstrip('\n'), '', keys, case_root,
                                  observed_options=['nu'], capture_messages=True, finish_normal_observation=True, key_steps={i:b'\x16\t' for i,ch in enumerate(keys) if ch=='\t'})
            metadata = json.loads((case_root / 'observer-exit.json').read_text())
            native_file = list((case_root / 'vim-input').read_bytes())
            native_destination = list(destination.read_bytes()) if destination.exists() else None
            destination.unlink(missing_ok=True)
            source = case_root / 'vim-input'
            source.write_bytes(initial)
            program = case_root / 'program.json'
            program.write_text(json.dumps({'commands': [], 'keys': keys.replace('\t','\x16\t') + '\x1b',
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
            expected_destination = list(initial) if command.startswith(f'3,1write {destination} |') and answer in ['y', 'Yy'] else None
            differences = [key for key in native if native[key] != rust.get(key)]
            if native_file != rust_file or native_file != list(initial):
                differences.append('file')
            if native_destination != rust_destination or native_destination != expected_destination:
                differences.append('destination')
            rows.append({'case': index, 'group': group, 'command': command,
                'response': answer, 'keys': keys, 'quoted_tabs': True, 'native_meta': metadata,
                'native': native, 'rust': rust, 'native_file': native_file,
                'rust_file': rust_file, 'native_destination': native_destination,
                'rust_destination': rust_destination, 'native_exit': metadata['exit'],
                'rust_exit': run.returncode, 'differences': differences})
            output.write_text(json.dumps(rows))
            assert metadata['mode'] == 'n', (index, metadata)
        assert not any(row['differences'] for row in rows), [(row['case'], row['differences']) for row in rows if row['differences']]
    except BaseException:
        archive_parent = None if output.parent.resolve().is_relative_to(root.resolve()) else output.parent
        shutil.copytree(root, Path(tempfile.mkdtemp(prefix='quoted-tab-failure-', dir=archive_parent)), dirs_exist_ok=True)
        raise
    finally:
        output.write_text(json.dumps(rows))
print('Unknown tail prefixes: 15 complete states/diagnostics/original and destination files matched Vim 8.2', flush=True)
