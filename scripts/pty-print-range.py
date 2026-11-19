#!/usr/bin/env python3
"""通常の範囲printとページ終了/継続の全画面・保存を比較する。"""
from pathlib import Path
import importlib.util
import json
import tempfile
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

body = b'First\n  Second\nThird\n'
raw = b'First\nA\xffB\nThird\n'
long_body = b''.join(f'L{i:02}\n'.encode() for i in range(1, 41))
resume = [b' ', b'\r', b'\x0c']
cancel = [b'q', b'\r', b'\x0c']
chains = [
    ('two-print', body, b':1p | 2p\r', [], body),
    ('setting-before-print', body, b':set report? | 2p\r', [], body),
    ('setting-after-print', body, b':1p | set report?\r', [], body),
    ('range-after-short', body, b':1p | 2,3p\r', [], body),
    ('range-before-short', body, b':1,2p | 3p\r', [], body),
    ('substitute-after-print', body, b':1p | 2s/Second/Change/p\r', [], body.replace(b'Second', b'Change')),
    ('raw-two-print', raw, b':1p | 2p\r', [], raw),
    ('raw-print-setting', raw, b':2p | set report?\r', [], raw),
    ('page-resume-print', long_body, b':1,39p | 40p\r', resume, long_body),
    ('page-cancel-print', long_body, b':1,39p | 40p\r', cancel, long_body),
    ('page-resume-set', long_body, b':1,40p | set report?\r', resume, long_body),
    ('page-resume-substitute', long_body, b':1,39p | 40s/L40/End/p\r', resume, long_body.replace(b'L40', b'End')),
    ('split-two-pages', long_body, b':1,24p | 25,40p\r', resume, long_body),
    ('page-after-short', long_body, b':1p | 2,40p\r', resume, long_body),
]
report.OTHER = b'Added\n'
read_body = body.replace(b'Second\n', b'Second\nAdded\n')
raw_global = b'F\xc0\xaairst\n  Second\nThird\n'
chains.extend([
    ('print-global-multi', body, b':1p | 2,3g/^/p\r', [], body),
    ('setting-global-multi', body, b':set report? | 2,3g/^/p\r', [], body),
    ('print-global-single', body, b':1p | g/Second/p\r', [], body),
    ('print-vglobal-single', body, br':1p | v/First\|Third/p' + b'\r', [], body),
    ('print-global-default', body, b':1p | 2,3g/^/\r', [], body),
    ('range-global-multi', body, b':1,2p | 2,3g/^/p\r', [], body),
    ('global-no-match', body, b':1p | g/NoMatch/p\r', [], body),
    ('global-read-after-print', body, b':1p | 2g/^/r <other>\r', [], read_body),
    ('global-read-print-after-print', body, b':1p | 2g/^/r <other> | p\r', [], read_body),
    ('short-before-global-page', long_body, b':1p | 2,40g/^/p\r', resume, long_body),
    ('page-before-global', long_body, b':1,39p | 40g/^/p\r', resume, long_body),
    ('cancel-page-before-global', long_body, b':1,39p | 40g/^/p\r', [b'q', b'\x0c'], long_body),
    ('raw-print-global', raw_global, b':1p | g/Second/p\r', [], raw_global),
])
eof_read_body = body + report.OTHER
chains.extend([
    ('read-single-print', body, b':2r <other> | 3p\r', [], read_body),
    ('read-range-print', body, b':2r <other> | 3,4p\r', [], read_body),
    ('read-setting', body, b':2r <other> | set report?\r', [], read_body),
    ('read-print-setting', body, b':2r <other> | 3p | set report?\r', [], read_body),
    ('read-silent-setting', body, b':2r <other> | set nonumber\r', [], read_body),
    ('read-eof-print', body, b':3r <other> | 4p\r', [], eof_read_body),
    ('read-eof-silent-setting', body, b':3r <other> | set nonumber\r', [], eof_read_body),
    ('read-no-output', body, b':2r <other> | normal! 0\r', [], read_body),
    ('print-read-only', body, b':1p | 2r <other>\r', [], read_body),
    ('print-read-range', body, b':1p | 2r <other> | 3,4p\r', [], read_body),
])
deleted_second = body.replace(b'  Second\n', b'')
edited_second = body.replace(b'  Second\n', b' Second\n')
chains.extend([
    ('global-option-one', body, b':1p | 2g/^/set report?\r', [], body),
    ('global-option-multiple', body, b':1p | 2,3g/^/set report?\r', [], body),
    ('global-option-alone', body, b':2g/^/set report?\r', [], body),
    ('global-delete-report-alone', body, b':set report=0 | g/Second/d\r', [], deleted_second),
    ('global-option-multiple-alone', body, b':2,3g/^/set report?\r', [], body),
    ('global-option-before-print', body, b':1p | 2,3g/^/set report? | p\r', [], body),
    ('global-option-after-print', body, b':1p | 2,3g/^/p | set report?\r', [], body),
    ('global-setting-silent', body, b':1p | g/^/set nonumber\r', [], body),
    ('global-normal-motion', body, b':1p | g/^/normal! 0\r', [], body),
    ('global-normal-edit', body, b':1p | g/Second/normal! x\r', [], edited_second),
    ('global-delete', body, b':1p | g/Second/d\r', [], deleted_second),
    ('global-yank', body, b':1p | g/Second/y\r', [], body),
    ('global-delete-after-range', body, b':1,2p | g/Second/d\r', [], deleted_second),
    ('global-delete-report', body, b':set report=0 | 1p | g/Second/d\r', [], deleted_second),
    ('global-option-page', long_body, b':1p | 2,40g/^/set report?\r', resume, long_body),
    ('global-option-page-cancel', long_body, b':1p | 2,40g/^/set report?\r', [b'q', b'\x0c'], long_body),
    ('read-before-global', body, b':2r <other> | 3,4g/^/p\r', [], read_body),
    ('print-read-before-global', body, b':1p | 2r <other> | 3,4g/^/p\r', [], read_body),
    ('read-before-global-setting', body, b':2r <other> | 3g/^/set report?\r', [], read_body),
])
read_in_long_body = long_body[:4] + report.OTHER + long_body[4:]
chains.extend([
    ('page-read-print', long_body, b':1,39p | 1r <other> | 2p\r', resume, read_in_long_body),
    ('page-read-only', long_body, b':1,39p | 1r <other>\r', resume, read_in_long_body),
    ('page-read-eof-print', long_body, b':1,39p | 40r <other> | 41p\r', resume, long_body + report.OTHER),
    ('page-read-setting', long_body, b':1,39p | 1r <other> | set report?\r', resume, read_in_long_body),
    ('page-read-cancel', long_body, b':1,39p | 1r <other> | 2p\r', [b'q', b'\x0c'], long_body),
])
repeat_middle = b'First\n  Second\nAdded\nLater\nThird\n'
chains.extend([
    ('read-repeat-print', body, b':2r first | 3r second | 3,4p\r', [], repeat_middle),
    ('read-repeat-setting', body, b':2r first | 3r second | set report?\r', [], repeat_middle),
    ('read-repeat-eof-print', body, b':3r first | 4r second | 4,5p\r', [], body + b'Added\nLater\n'),
])
wrap_read = b':' + b' ' * 85
chains.extend([
    ('read-wrap-print', body, wrap_read + b'2r first | 3p\r', [], read_body),
    ('read-wrap-range', body, wrap_read + b'2r first | 3,4p\r', [], read_body),
    ('read-wrap-repeat-print', body, wrap_read + b'2r first | 3r second | 3,4p\r', [], repeat_middle),
    ('read-wrap-repeat-setting', body, wrap_read + b'2r first | 3r second | set report?\r', [], repeat_middle),
    ('read-wrap-normal', body, wrap_read + b'2r first | normal! 0\r', [], read_body),
    ('read-wrap-repeat-normal', body, wrap_read + b'2r first | 3r second | normal! 0\r', [], repeat_middle),
    ('read-wrap-edit-normal', body, wrap_read + b'2r first | normal! x\r', [], read_body.replace(b'Added', b'dded')),
    ('read-wrap-delete-normal', body, wrap_read + b'2r first | normal! dd\r', [], body),
    ('read-wrap-two-rows', body, wrap_read + b' ' * 80 + b'2r first | set report?\r', [], read_body),
])
def chain_read_ready(label):
    if label.startswith('page-read-'):
        return lambda screen: '-- More --' in screen['rows'][-1]
    if label.startswith('read-wrap-') and label.endswith('-normal'):
        name = 'second' if label == 'read-wrap-repeat-normal' else 'first'
        return lambda screen: screen['rows'][-1] == f'"{name}" 1L, 6B'
    if label in {
        'global-read-print-after-print', 'read-single-print', 'read-range-print',
        'read-setting', 'read-print-setting', 'read-eof-print', 'print-read-range',
        'read-before-global', 'print-read-before-global', 'read-before-global-setting',
    } or label.startswith(('read-repeat-', 'read-wrap-')):
        return lambda screen: 'Press ENTER' in screen['rows'][-1]
    if label in {'read-silent-setting', 'read-eof-silent-setting'}:
        return lambda screen: screen['rows'][-1] == '"<root>/other" 1L, 6B' and 'Added' in screen['rows'][:-1]
    if label in {'read-no-output', 'print-read-only', 'global-read-after-print'}:
        return lambda screen: 'Added' in screen['rows'][:-1]
    return None


results = []
with tempfile.TemporaryDirectory(prefix='rv-relative-read-chain-') as read_directory:
    (Path(read_directory) / 'first').write_bytes(b'Added\n')
    (Path(read_directory) / 'second').write_bytes(b'Later\n')
    for label, original, command, steps, expected in chains:
        result = {'label': label}
        ready = None if steps else lambda screen: screen['rows'][4] == '~'
        page_ready = chain_read_ready(label)
        relative_read = label.startswith(('read-repeat-', 'read-wrap-'))
        for side, native in [('native', True), ('rust', False)]:
            observation = report.observe((label, original, b':edit! ++bin %\r', command, False),
                                         b'', native, following=steps, startup_ready=ready, ready=page_ready,
                                         cwd=read_directory if relative_read else None)
            assert bytes(observation['saved']) == expected and bytes(observation['source']) == original
            result[side] = observation
        result['differences'] = [
            key for key in ['post', 'acknowledged', 'following', 'saved', 'source', 'exit', 'restored']
            if result['native'][key] != result['rust'][key]
        ]
        results.append(result)
        print(label, result['differences'], flush=True)
(ROOT / 'target/print-chain-pty.json').write_text(json.dumps({'observations': results}))
assert len(results) == 73
assert not any(row['differences'] for row in results)
print(f'Print chains: {len(results)} Main/Native PTY pairs matched', flush=True)

def read_lines(prefix, count, suffix=b''):
    return b''.join(f'{prefix}{index:02}'.encode() + suffix + b'\n' for index in range(count))


read_start = b'First\n'
read_tail = read_lines('T', 2)
binary_prelude = b':edit! ++bin %\r'
redraw = [b'\x0c']
quit_page = [b'q', *redraw]
read_viewports = [
    ('read-viewport-short', 22, read_tail, b'', binary_prelude, redraw),
    ('read-viewport-minimal-scroll', 24, read_tail, b'', binary_prelude, quit_page),
    ('read-viewport-center', 30, read_tail, b'', binary_prelude, quit_page),
    ('read-viewport-deep-background', 30, read_lines('T', 12), b'', binary_prelude, quit_page),
    ('read-viewport-resume', 50, read_lines('T', 12), b'', binary_prelude,
     [b' ', b' ', b'\r', *redraw]),
    ('read-viewport-wrapped-background', 40, b'T' * 165 + b'\nTail\n', b'', binary_prelude, quit_page),
    ('read-viewport-wrapped-print', 40, read_tail, b'x' * 80, binary_prelude, quit_page),
    ('read-viewport-nomore', 40, read_tail, b'', b':edit! ++bin % | set nomore\r', redraw),
    ('read-viewport-numbered', 40, read_tail, b'', b':edit! ++bin % | set number\r', quit_page),
]
results = []
for label, count, tail, suffix, prelude, steps in read_viewports:
    original = read_start + tail
    report.OTHER = read_lines('A', count, suffix)
    expected = read_start + report.OTHER + tail
    command = f':1r <other> | 2,{count + 1}p\r'.encode()
    result = {'label': label}
    ready = (lambda screen: '-- More --' in screen['rows'][-1]) if steps[0] in (b'q', b' ') else None
    for side, native in [('native', True), ('rust', False)]:
        observation = report.observe((label, original, prelude, command, False),
                                     b'', native, following=steps, ready=ready)
        assert bytes(observation['saved']) == expected and bytes(observation['source']) == original
        result[side] = observation
    result['differences'] = [
        key for key in ['post', 'acknowledged', 'following', 'saved', 'source', 'exit', 'restored']
        if result['native'][key] != result['rust'][key]
    ]
    results.append(result)
    print(label, result['differences'], flush=True)
(ROOT / 'target/print-read-viewport-pty.json').write_text(json.dumps({'observations': results}))
assert len(results) == 9
assert not any(row['differences'] for row in results)
print(f'Print after read: {len(results)} Main/Native PTY pairs matched', flush=True)

read_reports = [
    ('read-report-scroll', b'First\n', 19, b'', b'', False),
    ('read-report-redraw', b'First\n', 20, b'', b'', True),
    ('read-report-wrap-before', b'Q' * 81 + b'\n', 19, b'', b'', True),
    ('read-report-wrap-scroll', b'First\n', 9, b'x' * 80, b'', False),
    ('read-report-wrap-redraw', b'First\n', 10, b'x' * 80, b'', True),
    ('read-report-empty', b'First\n', 0, b'', b'', True),
    ('read-report-then-normal', b'First\n', 40, b'', b' | normal! 0', True),
    ('read-report-numbered', b'First\n', 1, b'', b'', True),
]
results = []
with tempfile.TemporaryDirectory(prefix='rv-read-footer-') as read_directory:
    for label, head, count, suffix, continuation, keep in read_reports:
        inserted = read_lines('A', count, suffix)
        (Path(read_directory) / 'other').write_bytes(inserted)
        original = head + read_tail
        expected = head + inserted + read_tail
        footer = f'"other" {count}L, {len(inserted)}B'
        if keep:
            ready = lambda screen: screen['rows'][-1] == footer
        else:
            ready = lambda screen: any(row.startswith('A00') for row in screen['rows'][:-1])
        command = b':1r other' + continuation + b'\r'
        prelude = b':edit! ++bin % | set number\r' if label == 'read-report-numbered' else binary_prelude
        result = {'label': label}
        for side, native in [('native', True), ('rust', False)]:
            observation = report.observe((label, original, prelude, command, False),
                                         b'', native, ready=ready, cwd=read_directory,
                                         startup_ready=lambda screen: screen['rows'][0].startswith(head[:5].decode()))
            assert bytes(observation['saved']) == expected and bytes(observation['source']) == original
            assert observation['post']['rows'][-1] == (footer if keep else '')
            result[side] = observation
        result['differences'] = [
            key for key in ['post', 'acknowledged', 'following', 'saved', 'source', 'exit', 'restored']
            if result['native'][key] != result['rust'][key]
        ]
        results.append(result)
        print(label, result['differences'], flush=True)
(ROOT / 'target/read-standalone-report-pty.json').write_text(json.dumps({'observations': results}))
assert len(results) == 8
assert not any(row['differences'] for row in results)
print(f'Standalone read reports: {len(results)} Main/Native PTY pairs matched', flush=True)
