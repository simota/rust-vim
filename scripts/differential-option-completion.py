#!/usr/bin/env python3
"""option現在値の補完・実行後の全状態と元fileをBig Vimと比較する。"""
from pathlib import Path
import hashlib
import json
import os
import shutil
import subprocess
import tempfile

reference = Path(os.environ.get('RV_COMPLETION_VIM') or shutil.which('vim')).resolve()
version = subprocess.check_output([str(reference), '--version'], text=True)
assert version.startswith('VIM - Vi IMproved 8.2 ') and 'Big version without GUI' in version
os.environ['PATH'] = str(reference.parent) + os.pathsep + os.environ['PATH']
from mapping_reference import native_state

repository = Path(__file__).resolve().parents[1]
driver = repository / 'target/debug/examples/ex-driver'
output = Path(os.environ.get('RV_OPTION_COMPLETION_OBSERVATIONS', 'target/option-completion.json'))
output.parent.mkdir(parents=True, exist_ok=True)
output.with_suffix('.reference.json').write_text(json.dumps({
    'path': str(reference), 'sha': hashlib.sha256(reference.read_bytes()).hexdigest(), 'version': version,
}))
cases = [('operator-' + operator, ':set report' + operator + '\t\r') for operator in ['=', ':', '+=', '^=', '-=']]
cases += [('scope-' + command, ':setglobal sw=7\r:setlocal sw=5\r:' + command + ' sw=\t\r')
          for command in ['set', 'setlocal', 'setglobal']]
cases += [
    ('nondefault', ':set report=19\r:set report=\t\r'),
    ('history', ':set hi=23\r:set hi=\t\r'),
    ('negative', ':set ttm=-1\r:set ttm=\t\r'),
    ('escaped', ':set srr=a\\ b\\\\c\\"d\\|e\r:set srr=\t\r'),
    ('empty', ':set shq=\t\t\r'),
    ('enum', ':set ambw=double\r:set ambw=\t\r'),
    ('numeric-literal', ':set report=2\t\t\x1b'),
    ('boolean-literal', ':set nu=\t\t\x1b'),
    ('unknown-literal', ':set nonexistent=\t\t\x1b'),
    ('boolean-prefix', ':set invreport=\t\x1b'),
    ('bar', ':set nu | set report=\t\r'),
    ('unicode', ':set srr=日本語\r:set srr=\t\r'),
]
assert len(cases) == 20
initial = b'alpha\nnext\nlast\n'
options = ['nu', 'sw', 'report', 'hi', 'ttm', 'srr', 'shq', 'ambw']
rows = []
with tempfile.TemporaryDirectory(prefix='rv-option-completion-') as directory:
    root = Path(os.environ.get('RV_OPTION_COMPLETION_FIXTURE', directory))
    root.mkdir(parents=True, exist_ok=True)
    try:
        for index, (name, keys) in enumerate(cases):
            case_root = root / str(index)
            native = native_state(initial.decode().rstrip('\n'), '', keys, case_root,
                                  observed_options=options, capture_messages=True, finish_normal_observation=True)
            metadata = json.loads((case_root / 'observer-exit.json').read_text())
            source = case_root / 'vim-input'
            native_file = list(source.read_bytes())
            source.write_bytes(initial)
            program = case_root / 'program.json'
            program.write_text(json.dumps({'commands': [], 'keys': keys + '\x1b', 'physical_keys': True,
                'observe_output': True, 'observe_range_confirmation': True, 'observed_options': options}))
            run = subprocess.run([str(driver), str(source), str(program), '--commands'],
                                 capture_output=True, text=True, timeout=10)
            (case_root / 'rust-stdout').write_text(run.stdout)
            (case_root / 'rust-stderr').write_text(run.stderr)
            assert run.returncode == 0, (index, run.returncode, run.stderr)
            rust = json.loads(run.stdout)
            rust_file = list(source.read_bytes())
            differences = [key for key in native if native[key] != rust.get(key)]
            if native_file != rust_file or native_file != list(initial):
                differences.append('file')
            rows.append({'name': name, 'keys': keys, 'native_meta': metadata, 'native': native, 'rust': rust,
                         'native_file': native_file, 'rust_file': rust_file, 'rust_exit': run.returncode,
                         'differences': differences})
            output.write_text(json.dumps(rows))
            print(name, differences, flush=True)
            assert metadata['mode'] == 'n', (index, metadata)
        assert not any(row['differences'] for row in rows)
    except BaseException:
        archive_parent = None if output.parent.resolve().is_relative_to(root.resolve()) else output.parent
        shutil.copytree(root, Path(tempfile.mkdtemp(prefix='option-completion-failure-', dir=archive_parent)),
                        dirs_exist_ok=True)
        raise
    finally:
        output.write_text(json.dumps(rows))
