"""NativeのJSON観測値を読み、失敗時は一時fixtureと終了状態を保持する。"""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile


def run_with_idle_stdin(argv, **options):
    """Keep stdin readable but idle while Vim polls during a shell command."""
    read_end, write_end = os.pipe()
    try:
        return subprocess.run(argv, stdin=read_end, **options)
    finally:
        os.close(read_end)
        os.close(write_end)


def read_native_json(path, process, context, *, evidence_parent=None):
    try:
        return json.loads(path.read_text())
    except (OSError, UnicodeError, json.JSONDecodeError) as error:
        evidence = Path(tempfile.mkdtemp(prefix='rust-vim-native-observation-',
                                         dir=evidence_parent))
        shutil.copytree(path.parent, evidence / 'fixture')
        metadata = {'context': context, 'state': str(path), 'argv': process.args,
                    'returncode': process.returncode, 'stdout': list(process.stdout),
                    'stderr': list(process.stderr), 'error': repr(error)}
        (evidence / 'process.json').write_text(json.dumps(metadata, indent=2) + '\n')
        print('Native observation failure evidence:', evidence, file=sys.stderr)
        raise
