#!/usr/bin/env python3
"""通常の範囲printとページ終了/継続の全画面・保存を比較する。"""
from pathlib import Path
import importlib.util
import json
path = Path(__file__).with_name('pty-command-line-wrap-resize.py')
spec = importlib.util.spec_from_file_location('resize_observer', path)
r = importlib.util.module_from_spec(spec)
spec.loader.exec_module(r)
ROOT = r.ROOT
r.ROOT = ROOT / 'target/print-range-observer'
(r.ROOT / 'target').mkdir(parents=True, exist_ok=True)
def text(count):
    return b'abcdef\n' + b''.join(f'L{i:02}\n'.encode() for i in range(1, count))
fixtures = [
    ('single', text(3), b':2p\r', [b'\x0c']),
    ('indented', b'abcdef\n \tsecond\nlast\n', b':2p\r', [b'\x0c']),
    ('previous-context', text(5), b'j2l:4p\r', [b"''", b'\x0c']),
    ('first-two', text(3), b':1,2p\r', [b'\r', b'\x0c']),
    ('middle', text(5), b':2,4print\r', [b'\r', b'\x0c']),
    ('twenty', text(20), b':%p\r', [b'\r', b'\x0c']),
    ('forty-quit', text(40), b':%p\r', [b'q', b'\x0c']),
    ('forty-space', text(40), b':%p\r', [b' ', b'\r', b'\x0c']),
    ('sixty-quit', text(60), b':%p\r', [b'q', b'\x0c']),
    ('sixty-space-quit', text(60), b':%p\r', [b' ', b'q', b'\x0c']),
    ('display', b'abcdef\n \tA\x01B\n' + '界e\u0301\nlast\n'.encode(), b':2,3p\r', [b'\r', b'\x0c']),
]
fixtures += [(f'single-{length}', b'abcdef\n' + b'x' * length + b'\nlast\n', b':2p\r', [b'\r', b'\x0c'])
             for length in [79, 80, 81]]
fixtures += [('single-wide', b'abcdef\n' + ('界' * 40).encode() + b'\nlast\n', b':2p\r', [b'\r', b'\x0c'])]
fixtures += [(label, b'abcdef\n' + value.encode() + b'\nlast\n', b':2p\r', [b'\r', b'\x0c'])
             for label, value in [('wide-edge', 'x' * 79 + '界'),
                                  ('wide-edge-full', 'x' * 79 + '界' + 'x' * 78),
                                  ('two-full', 'x' * 160)]]
results = []
for label, original, command, steps in fixtures:
    r.TEXT = original
    result = {'label': label}
    for key, native in [('native', True), ('rust', False)]:
        result[key] = r.observe(label, native, (24, 80), command, steps)
    result['differences'] = [key for key in ['snapshots', 'saved', 'source', 'exit', 'restored']
                             if result['native'][key] != result['rust'][key]]
    results.append(result)
    (ROOT / 'target/print-range-pty.json').write_text(json.dumps({'observations': results}))
    print(label, result['differences'], flush=True)
assert len(results) == 18
assert not any(row['differences'] for row in results)
print('Print range: 18 Main/Native full-screen, saved-byte and terminal-restoration pairs matched', flush=True)

path = Path(__file__).with_name('pty-global-read-report.py')
spec = importlib.util.spec_from_file_location('report_observer', path)
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.OTHER = b'unused\n'
report.ROOT = ROOT / 'target/print-range-extras-observer'
(report.ROOT / 'target').mkdir(parents=True, exist_ok=True)
extra = []
for label, original, command, steps, expected in [
    ('empty', b'', b':print\r', [b'\x0c'], b''),
    ('bar-quit', text(40), b':%p|normal! x\r', [b'q', b'\x0c'], text(40)),
    ('bar-space', text(40), b':%p|normal! x\r', [b' ', b'\r', b'\x0c'], text(40).replace(b'L39\n', b'39\n')),
]:
    result = {'label': label}
    for key, native in [('native', True), ('rust', False)]:
        ready = (lambda screen: screen['rows'][0] == '' and screen['rows'][1] == '~') if not original else None
        result[key] = report.observe((label, original, b':set noro\r', command, False), b'', native,
                                     following=steps, startup_ready=ready)
    result['differences'] = [key for key in ['saved', 'source', 'exit', 'restored', 'post', 'acknowledged', 'following']
                             if result['native'][key] != result['rust'][key]]
    extra.append(result)
    (ROOT / 'target/print-range-extras-pty.json').write_text(json.dumps({'observations': extra}))
    for key in ['native', 'rust']:
        assert bytes(result[key]['saved']) == expected and bytes(result[key]['source']) == original
    print(label, result['differences'], flush=True)
assert len(extra) == 3
assert not any(row['differences'] for row in extra)
print('Print range: 18 ordinary and 3 empty/continuation Main/Native pairs matched', flush=True)
