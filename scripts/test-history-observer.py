#!/usr/bin/env python3
"""最終Enterが未配送でもtimerが入力途中を採取しないことを実Nativeで検証する。"""
import json
import os
from pathlib import Path
import tempfile
import time
from mapping_reference import native_state, quote


def observe(complete):
    with tempfile.TemporaryDirectory(prefix='rust-vim-history-observer-') as directory:
        root = Path(directory)
        marker = root / 'callback-ready'
        original_write, original_text = os.write, Path.write_text
        pending = []
        enters = 0
        released = False

        def write(fd, data):
            nonlocal enters
            if data == b'\r':
                enters += 1
            if enters >= 3 and not released:
                pending.append((fd, data))
                return len(data)
            return original_write(fd, data)

        def wait(path):
            deadline = time.monotonic() + 10
            while not path.exists() or not path.read_bytes().endswith(b'\n'):
                assert time.monotonic() < deadline, ('callback did not run', complete, path)
                time.sleep(.01)

        def write_text(path, data, *args, **kwargs):
            nonlocal released
            if path.name == 'observer.vim':
                # Signal after the request check, before the optional completion guard.
                lines = data.splitlines()
                lines.insert(2, "call writefile(['ready'], " + quote(marker) + ')')
                data = '\n'.join(lines) + '\n'
            result = original_text(path, data, *args, **kwargs)
            if path.name == 'timer-request':
                wait(marker)
                if not complete:
                    wait(root / 'timer-state')
                else:
                    assert not (root / 'timer-state').exists(), 'input was observed before final Enter'
                released = True
                for fd, chunk in pending:
                    original_write(fd, chunk)
            return result

        try:
            os.write, Path.write_text = write, write_text
            state = native_state('abcdef\nnext', '', 'x:w\rx:w\rx:earlier 1f\r', root,
                                 finish_normal_observation=complete)
        finally:
            os.write, Path.write_text = original_write, original_text
        metadata = json.loads((root / 'observer-exit.json').read_text())
        assert len(state['registers']) == 43 and len(state['marks']) == 71
        return {'complete': complete, 'state': state, 'metadata': metadata,
                'held_payload': [list(chunk) for _, chunk in pending]}


observations = [observe(False), observe(True)]
legacy, complete = observations
assert legacy['held_payload'] == complete['held_payload'] == [[13], [27, 27, 91, 48, 59, 48, 82]]
assert legacy['metadata']['mode'] == 'c'
assert legacy['state']['registers'][':'][0] == 'w'
assert legacy['state']['text'] == 'def\nnext'
assert complete['metadata']['mode'] == 'n'
assert complete['state']['registers'][':'][0] == 'earlier 1f'
assert complete['state']['text'] == 'cdef\nnext'
output = Path(os.environ.get('RV_HISTORY_OBSERVER_EVIDENCE', 'target/history-observer.json'))
output.write_text(json.dumps(observations, ensure_ascii=False, indent=2) + '\n')
print('History observer: delayed final Enter distinguishes premature and complete states; TTY restored')
