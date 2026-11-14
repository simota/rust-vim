"""NativeのJSON観測値を読み、失敗時は一時fixtureと終了状態を保持する。"""
import json
from pathlib import Path
import shutil
import sys
import tempfile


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
