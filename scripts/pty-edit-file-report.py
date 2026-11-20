#!/usr/bin/env python3
"""正常editのfile報告を、元2対と形式/権限/新規fileの10対で比較する。"""
from pathlib import Path
import importlib.util
import json

path = Path(__file__).with_name('pty-global-read-report.py')
spec = importlib.util.spec_from_file_location('report_observer', path)
r = importlib.util.module_from_spec(spec)
spec.loader.exec_module(r)
ROOT = r.ROOT
r.ROOT = ROOT / 'target/edit-file-report-observer'
(r.ROOT / 'target').mkdir(parents=True, exist_ok=True)
r.OTHER = b'unused\n'
TEXT = b'abcdef\n \tsecond\nthird\nfourth\nlast\n'
def settle(screen):
    return b'\r' if 'Press ENTER' in screen['rows'][-1] else b''
results = []
for label, command, steps in [
    ('control', b':edit! %\r', [b':print\r', settle]),
    ('after-negative', b':-3;.+5\r', [b':edit! %\r', b':print\r', settle]),
]:
    row = {'label': label}
    for key, native in [('native', True), ('rust', False)]:
        row[key] = r.observe((label, TEXT, b':set noro\r', command, False), b'', native,
                             following=[settle] + steps + [b'\x0c', b':1\r'])
        (ROOT / 'target/edit-file-report-partial-pty.json').write_text(json.dumps({'previous':results, 'current':row}))
        assert bytes(row[key]['saved']) == TEXT and bytes(row[key]['source']) == TEXT
    row['differences'] = [k for k in ['post', 'acknowledged', 'following', 'saved', 'source', 'exit', 'restored']
                          if row['native'][k] != row['rust'][k]]
    results.append(row)
    (ROOT / 'target/edit-file-report-pty.json').write_text(json.dumps(results))
    print(label, row['differences'], flush=True)
assert len(results) == 2
assert not any(row['differences'] for row in results)

# 元2対/全phaseを先に通してから、読込結果とflagの追加10対へ進む。
variants = [
    ('ascii', b'abcdef\nlast\n', b':set noro\r', b':edit! %\r'),
    ('noeol', b'abcdef\nlast', b':set noro\r', b':edit! %\r'),
    ('empty', b'', b':set noro\r', b':edit! %\r'),
    ('dos', b'abcdef\r\nlast\r\n', b':set noro\r', b':edit! %\r'),
    ('bom', b'\xef\xbb\xbfabcdef\nlast\n', b':set noro\r', b':edit! %\r'),
    ('readonly-reset', b'abcdef\nlast\n', b':set ro\r', b':edit! %\r'),
    ('bom-only', b'\xef\xbb\xbf', b':set noro\r', b':edit! %\r'),
    ('mac', b'abcdef\rlast\r', b':set noro\r', b':edit! ++ff=mac %\r'),
    ('readonly-os', b'abcdef\nlast\n', b':set noro\r', b':edit! %\r'),
    ('missing', b'abcdef\nlast\n', b':set noro\r', b':edit! <other>-missing\r'),
]
for label, original, prelude, command in variants:
    row = {'label': label}
    expected = b'' if label == 'missing' else original
    for key, native in [('native', True), ('rust', False)]:
        ready = (lambda sc: sc['rows'][0] == '' and sc['rows'][1] == '~') if not original or original == b'\xef\xbb\xbf' else (lambda sc: sc['rows'][0].startswith('abcdef'))
        chmod = Path.chmod
        try:
            if label == 'readonly-os':
                Path.chmod = lambda path, mode: chmod(path, 0o444 if path.name == 'source' else mode)
            # noeolの報告を採取した後、保存時の既定fixendoflineをbinaryで抑える。
            steps = [settle, b':print\r', settle] + ([b':set bin\r'] if label == 'noeol' else []) + [b'\x0c', b':1\r']
            row[key] = r.observe((label, original, prelude, command, False), b'', native,
                                 following=steps, startup_ready=ready,
                                 ready=lambda screen: screen['rows'][-1].startswith('"')
                                 and screen['cursor'][1] < len(screen['rows']) - 1)
        finally:
            Path.chmod = chmod
        (ROOT / 'target/edit-file-report-partial-pty.json').write_text(json.dumps({'previous':results, 'current':row}))
        assert bytes(row[key]['saved']) == expected and bytes(row[key]['source']) == original
    row['differences'] = [k for k in ['post', 'acknowledged', 'following', 'saved', 'source', 'exit', 'restored']
                          if row['native'][k] != row['rust'][k]]
    results.append(row)
    (ROOT / 'target/edit-file-report-pty.json').write_text(json.dumps(results))
    print(label, row['differences'], flush=True)
assert len(variants) == 10 and len(results) == 12
assert not any(row['differences'] for row in results)
print('Edit file report: original2 and additional10 Main/Native full-screen and independent byte pairs matched', flush=True)

for cols in [40, 20, 80]:
    label = f'resize-{cols}'
    row = {'label': label}
    for key, native in [('native', True), ('rust', False)]:
        observer_root = r.ROOT
        try:
            # geometry decoderは実際のbuild出力を参照する。
            r.ROOT = ROOT
            row[key] = r.observe((label, TEXT, b':set noro\r', b':edit! %\r', False), b'', native,
                                 following=[settle, (24, cols), b':edit! %\r', b':print\r', settle, b'\x0c', b':1\r'])
        finally:
            r.ROOT = observer_root
        (ROOT / 'target/edit-file-report-partial-pty.json').write_text(json.dumps({'previous':results, 'current':row}))
        assert bytes(row[key]['saved']) == TEXT and bytes(row[key]['source']) == TEXT
    row['differences'] = [k for k in ['post', 'acknowledged', 'following', 'saved', 'source', 'exit', 'restored']
                          if row['native'][k] != row['rust'][k]]
    results.append(row)
    (ROOT / 'target/edit-file-report-pty.json').write_text(json.dumps(results))
    print(label, row['differences'], flush=True)
assert len(results) == 15
assert not any(row['differences'] for row in results)
print('Edit file report: 12 ordinary and 3 resize Main/Native pairs matched', flush=True)
