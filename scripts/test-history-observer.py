#!/usr/bin/env python3
"""最終Enterと保存中に届くredoの完了を待って履歴を採取する。"""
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


def observe_timed_redo(complete):
    with tempfile.TemporaryDirectory(prefix='rust-vim-timed-redo-observer-') as directory:
        root = Path(directory)
        marker = quote(root / 'callback-ready')
        original_text = Path.write_text

        def write_text(path, data, *args, **kwargs):
            if path.name == 'observer.vim':
                lines = data.splitlines()
                request = next(i for i, line in enumerate(lines)
                               if line.startswith('if !filereadable('))
                lines.insert(request + 1, f"call writefile(['ready'], {marker})")
                lines.extend([
                    'function! WaitForHistoryObserver()',
                    'let started = reltime()',
                    f'while !filereadable({marker}) && reltimefloat(reltime(started)) < 5.0',
                    'sleep 10m',
                    'endwhile',
                    'endfunction',
                    'autocmd BufWritePost * call WaitForHistoryObserver()',
                ])
                data = '\n'.join(lines) + '\n'
            return original_text(path, data, *args, **kwargs)

        try:
            Path.write_text = write_text
            state = native_state(
                'abcdef\nnext', '', 'xxuiZ\x1buiY\x1b:earlier 10s\r:w\r\x12', root,
                time_steps={0: 1000, 1: 1010, 3: 1020, 7: 1030},
                finish_normal_observation=complete,
            )
        finally:
            Path.write_text = original_text
        metadata = json.loads((root / 'observer-exit.json').read_text())
        return {'complete': complete, 'state': state, 'metadata': metadata,
                'saved': (root / 'vim-input').read_text()}


timed = [observe_timed_redo(False), observe_timed_redo(True)]
before_redo, after_redo = timed
assert before_redo['metadata']['mode'] == after_redo['metadata']['mode'] == 'n'
assert before_redo['state']['text'] == 'bcdef\nnext'
assert before_redo['state']['history']['seq_cur'] == 2
assert before_redo['state']['history']['time_cur'] == 1030
assert after_redo['state']['text'] == 'Zbcdef\nnext'
assert after_redo['state']['history']['seq_cur'] == 3
assert after_redo['state']['history']['time_cur'] == 1020
assert before_redo['saved'] == after_redo['saved'] == 'bcdef\nnext\n'

output = Path(os.environ.get('RV_HISTORY_OBSERVER_EVIDENCE', 'target/history-observer.json'))
output.write_text(json.dumps(observations, ensure_ascii=False, indent=2) + '\n')
timed_output = output.with_name(output.stem + '-timed-redo' + output.suffix)
timed_output.write_text(json.dumps(timed, ensure_ascii=False, indent=2) + '\n')
print('History observer: delayed final Enter and queued redo distinguish premature and complete states; TTY restored')
