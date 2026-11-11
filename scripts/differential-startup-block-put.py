#!/usr/bin/env python3
"""未読込argumentへの矩形putをNativeの設定内状態と実保存byteへ比較する。"""
import fcntl
import json
import os
from pathlib import Path
import pty
import select
import shutil
import struct
import subprocess
import tempfile
import termios
import time

ROOT = Path(__file__).resolve().parents[1]
VIM = shutil.which('vim')
VERSION = subprocess.check_output([VIM, '--version'], text=True)
assert VERSION.startswith('VIM - Vi IMproved 8.2 ')
OUTPUT = Path(os.environ.get('RV_STARTUP_BLOCK_OBSERVATIONS', ROOT / 'target/startup-block-put-differential.json'))
OUTPUT.parent.mkdir(parents=True, exist_ok=True)
TEXT = b'abc\nnext\nlast\nend\n'
CASES = [
    ('after', 'Z\nY', 1, 'p', [], TEXT),
    ('before', 'Z\nY', 1, 'P', [], TEXT),
    ('count', 'Z\nY', 1, '2p', [], TEXT),
    ('three', 'Z\nY\nX', 1, 'p', [], TEXT),
    ('empty-first', '\nY', 1, 'p', [], TEXT),
    ('empty-only', '', 1, 'p', [], TEXT),
    ('tab', '\t\nY', 8, 'p', [], TEXT),
    ('single', '·\nY', 6, '2p', ['set ambiwidth=single'], TEXT),
    ('double', '·\nY', 6, '2p', ['set ambiwidth=double'], TEXT),
    ('undo', 'Z\nY', 1, 'p', [], TEXT),
    ('redo', 'Z\nY', 1, 'p', [], TEXT),
    ('dos', 'Z\nY', 1, 'p', [], TEXT.replace(b'\n', b'\r\n')),
    ('binary-noeol', 'Z\nY', 1, 'p', ['set bin'], b'abc'),
]
observations = []
for label, text, width, keys, setup, original in CASES:
    with tempfile.TemporaryDirectory(prefix='rv-startup-block-') as directory:
        root = Path(directory)
        source, saved, state, rc = [root / name for name in ['source', 'native-saved', 'state', 'rc']]
        source.write_bytes(original)
        commands = setup + ['normal! "a' + keys] + (['normal! u'] if label in ['undo', 'redo'] else []) + (['normal! \x12'] if label == 'redo' else [])
        native_setup = 'call setreg("a", ' + json.dumps(text.split('\n'), ensure_ascii=False) + ', "\\<C-V>' + str(width) + '")\n'
        capture = '''call writefile([json_encode({'text': join(getline(1,'$'), "\\n"), 'cursor': [line('.'),col('.')], 'marks': {'.': getpos("'.")[1:2], '[': getpos("'[")[1:2], ']': getpos("']")[1:2]}, 'modified': &modified, 'file_options': {'ff': &ff, 'fenc': &fenc, 'eol': &eol, 'bomb': &bomb}})], '@STATE@')\n'''
        config = native_setup + '\n'.join(commands) + '\n' + capture.replace('@STATE@', str(state)) + 'write! ' + str(saved) + '\n'
        rc.write_text(config)
        master, slave = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
        before = termios.tcgetattr(slave)
        raw = bytearray()
        process = subprocess.Popen([VIM, '-Nu', str(rc), '-N', '-n', '-i', 'NONE', str(source), '-c', 'qa!'], stdin=slave, stdout=slave, stderr=slave, env={**os.environ, 'HOME': directory, 'TERM': 'xterm-256color'})
        try:
            deadline = time.monotonic() + 10
            acknowledged = False
            while process.poll() is None:
                assert time.monotonic() < deadline, label
                if select.select([master], [], [], .01)[0]:
                    raw.extend(os.read(master, 65536))
                if not acknowledged and b'Press ENTER' in raw:
                    os.write(master, b'\r')
                    acknowledged = True
            assert process.wait() == 0 and termios.tcgetattr(slave) == before
            native = json.loads(state.read_text())
            native_saved = list(saved.read_bytes())
            program = {'defer_startup_argument': True, 'registers': [['a', text, '\x16' + str(width)]], 'commands': commands, 'observe_modified': True, 'observe_file_options': True}
            def rust_run(program):
                path = root / 'program'
                path.write_text(json.dumps(program, ensure_ascii=False))
                run = subprocess.run([str(ROOT / 'target/debug/examples/ex-driver'), str(source), str(path), '--commands'], capture_output=True, text=True, timeout=10)
                assert run.returncode == 0, (label, run.stderr)
                return json.loads(run.stdout)
            rust = rust_run(program)
            actual = {key: rust[key] for key in ['text', 'cursor', 'modified', 'file_options']}
            actual['modified'] = int(actual['modified'])
            actual['marks'] = {key: rust['marks'][key] for key in ['.', '[', ']']}
            rust_saved_path = root / 'rust-saved'
            rust_save = rust_run({**program, 'commands': commands + ['write! ' + str(rust_saved_path)]})
            rust_saved = list(rust_saved_path.read_bytes())
            row = {'label': label, 'register': [text, width], 'commands': commands, 'input': list(original), 'native_config': list(rc.read_bytes()), 'native': native, 'rust': actual, 'rust_after_save': rust_save, 'native_saved': native_saved, 'rust_saved': rust_saved, 'source': list(source.read_bytes()), 'native_raw': list(raw), 'exit': process.returncode, 'restored': True}
            row['differences'] = [key for key in native if native[key] != actual[key]] + ([] if native_saved == rust_saved else ['saved'])
            observations.append(row)
            OUTPUT.write_text(json.dumps({'vim_version': VERSION, 'observations': observations, 'failures': [r['label'] for r in observations if r['differences']]}, ensure_ascii=False))
            assert source.read_bytes() == original
            print(label, row['differences'], flush=True)
        except BaseException:
            OUTPUT.with_name(OUTPUT.stem + '-unexpected.json').write_text(json.dumps({'previous': observations, 'label': label, 'config': list(rc.read_bytes()), 'raw': list(raw)}, ensure_ascii=False))
            raise
        finally:
            if process.poll() is None:
                process.kill()
                process.wait()
            os.close(master)
            os.close(slave)
assert len(observations) == len(CASES) == 13
assert not any(row['differences'] for row in observations)
print('Startup block puts: 13 Native states and independent saved-byte comparisons passed', flush=True)
