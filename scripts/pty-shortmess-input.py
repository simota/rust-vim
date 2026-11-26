#!/usr/bin/env python3
"""Compare shortmess search warnings and recording labels with Vim 8.2."""
import importlib.util
import json
import os
from pathlib import Path

spec = importlib.util.spec_from_file_location('report', Path(__file__).with_name('pty-global-read-report.py'))
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.OTHER = b'unused\n'
output = Path(os.environ.get('RV_SHORTMESS_INPUT_OBSERVATIONS', 'target/shortmess-input-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)
body = b'alpha\nbeta\nalpha\n'
inserted = b'XXalpha\nbeta\nalpha\n'
timeout = b':set ttimeout ttimeoutlen=20\r'
cases = [
    ('forward', b':set shm+=s\rG', b'/beta\r', [b'n', b'N'], ['/beta', '/beta', '?beta'], body),
    ('backward', b':set shm+=s\r', b'?beta\r', [b'n', b'N'], ['?beta', '?beta', '/beta'], body),
    ('repeat', b':set shm+=s\r/beta\r', b'n', [b'N', b'n'], ['/beta', '?beta', '/beta'], body),
    ('address', b':set shm+=s\rG', b':/beta/\r', [b'j'], [':/beta/', ':/beta/'], body),
    ('warning', b':set shm-=s\rG', b'/beta\r', [], ['search hit BOTTOM, continuing at TOP'], body),
    ('macro', timeout + b':set shm+=q\r', b'qa', [b'iX', b'\x1b', b'q', b'@a'],
     ['recording', '-- INSERT --recording', 'recording', '', ''], inserted),
    ('macro-nosmd', timeout + b':set nosmd shm+=q\r', b'qa', [b'iX', b'\x1b', b'q', b'@a'],
     ['recording', 'recording', 'recording', '', ''], inserted),
    ('macro-ruler', timeout + b':set ru shm+=q\r', b'qa', [b'iX', b'\x1b', b'q', b'@a'],
     ['recording', '-- INSERT --recording', 'recording', '', ''], inserted),
    ('macro-default', timeout + b':set shm+=q\r:set shm-=q\r', b'qa', [b'iX', b'\x1b', b'q', b'@a'],
     ['recording @a', '-- INSERT --recording @a', 'recording @a', '', ''], inserted),
]
# Recorded with the fixed Vim 8.2.3995.
fixed = json.loads(Path(__file__).with_name('shortmess-input-native.json').read_text(encoding='utf-8'))
results = []


def record(label, native, rust):
    fields = ('post', 'acknowledged', 'following', 'saved', 'source', 'exit', 'restored')
    differences = [key for key in fields if native[key] != rust[key]]
    results.append({'label': label, 'native': native, 'rust': rust, 'differences': differences})
    output.write_text(json.dumps(results, ensure_ascii=False))
    print(label, differences, flush=True)
    expected_state = fixed.pop(label)
    for editor, result in [('native', native), ('rust', rust)]:
        snapshot = {field: result[field] for field in fields}
        assert snapshot == expected_state, ('fixed shortmess-input', label, editor, expected_state, snapshot)


for label, prelude, keys, following, footers, expected in cases:
    case = (label, body, prelude, keys, False)
    native, rust = [report.observe(case, b'', side, disable_viminfo=True, following=following)
                    for side in (True, False)]
    frames = [native['post']] + [phase['screen'] for phase in native['following']]
    assert [frame['rows'][-1][:62].rstrip() for frame in frames] == footers, (label, frames)
    assert bytes(native['saved']) == expected and bytes(native['source']) == body
    record(label, native, rust)

search_count_cases = [
    ('count-forward', b'alpha alpha\nbeta\nalpha\n', b'', b'/alpha\r',
     [b'n', b'n', b'N'], [('/alpha', '[2/3]'), ('/alpha', '[3/3]'),
                          ('/alpha', 'W [1/3]'), ('?alpha', 'W [3/3]')], 80),
    ('count-backward', b'alpha alpha\nbeta\nalpha\n', b'', b'?alpha\r',
     [b'n', b'N'], [('?alpha', 'W [3/3]'), ('?alpha', '[2/3]'), ('/alpha', '[3/3]')], 80),
    ('count-wrap-hidden', b'alpha alpha\nbeta\nalpha\n', b':set shm+=s\r', b'?alpha\r',
     [b'n'], [('?alpha', '[3/3]'), ('?alpha', '[2/3]')], 80),
    ('count-ruler-off', b'alpha alpha\nbeta\nalpha\n', b':set noru\r', b'/alpha\r',
     [b'n'], [('/alpha', '[2/3]'), ('/alpha', '[3/3]')], 80),
    ('count-width-24', b'alpha alpha\nbeta\nalpha\n', b'', b'/alpha\r',
     [b'n'], [('/alpha', '[2/3]'), ('/alpha', '[3/3]')], 24),
    ('count-offset', b'alpha alpha\nbeta\nalpha\n', b'', b'/alpha/+1\r',
     [b'n'], [('/alpha/+1', '[2/3]'), ('/alpha/+1', '[3/3]')], 80),
    ('count-multiple', b'alpha alpha\nbeta\nalpha\n', b'', b'2/alpha\r',
     [b'2n'], [('/alpha', '[3/3]'), ('/alpha', 'W [2/3]')], 80),
    ('count-limit', b'alpha\n' * 105, b'', b'/alpha\r',
     [b'G', b'?alpha\r'], [('/alpha', '[2/>99]'), ('', ''), ('?alpha', '[>99/>99]')], 80),
    ('count-narrow', b'alpha alpha\nbeta\nalpha\n', b'', b'/alpha\r',
     [b'n'], [('/alp..', '[2/3]'), ('/alp..', '[3/3]')], 12),
    ('count-same-position', b'alpha\nbeta\n', b'', b'/alpha\r',
     [b'n'], [('/alpha', '[1/1]'), ('/alpha', '[1/1]')], 80),
    ('count-overlapping', b'ababa\naba\n', b'', b'/aba\r',
     [b'n'], [('/aba', '[2/2]'), ('/aba', 'W [1/2]')], 80),
    ('count-end-offset', b'alpha alpha\nbeta\nalpha\n', b'', b'/alpha/e+1\r',
     [b'n'], [('/alpha/e+1', '[1/3]'), ('/alpha/e+1', '[2/3]')], 80),
    ('count-before-first', b'alpha alpha\nbeta\nalpha\n', b'', b'/beta/-1\r',
     [b'n'], [('/beta/+-1', ''), ('/beta/+-1', '')], 80),
    ('count-ex-address', b'alpha alpha\nbeta\nalpha\n', b'', b':/alpha/\r',
     [b'j'], [(':/alpha/', ''), (':/alpha/', '')], 80),
    ('count-ruler', b'alpha alpha\nbeta\nalpha\n', b':set ru\r', b'/alpha\r', [b'n'],
     [('/alpha' + '[2/3]'.rjust(54) + '  1,7           All', ''),
      ('/alpha' + '[3/3]'.rjust(54) + '  3,1           All', '')], 80),
    ('count-ruler-narrow', b'alpha alpha\nbeta\nalpha\n', b':set ru\r', b'/alpha\r',
     [b'n'], [('[2/3]       1,7     All', ''), ('[3/3]       3,1     All', '')], 24),
    ('count-wide-character', '界 界\n界\n'.encode(), b'', '/界\r'.encode(),
     [b'n'], [('/界' + ' ' * 13 + '[2/3]', ''), ('/界' + ' ' * 13 + '[3/3]', '')], 24),
]
for label, content, prelude, keys, following, footers, cols in search_count_cases:
    case = (label, content, b':set shm-=S\r' + prelude, keys, False)
    native, rust = [report.observe(case, b'', side, disable_viminfo=True, following=following,
                                   initial_size=(24, cols)) for side in (True, False)]
    frames = [native['post']] + [phase['screen'] for phase in native['following']]
    assert [frame['rows'][-1] for frame in frames] == [
        start + end.rjust(cols - 2 - len(start)) if end else start for start, end in footers
    ], (label, frames)
    assert bytes(native['saved']) == content and bytes(native['source']) == content
    record(label, native, rust)

wrapped_cases = [
    ('wrap-before-edge', b'/', b'', 22, 24, b'', False),
    ('wrap-at-edge', b'/', b'', 23, 24, b'', True),
    ('wrap-overflow', b'/', b'', 26, 24, b'', True),
    ('wrap-two-lines', b'/', b'', 48, 24, b'', True),
    ('wrap-default', b'/', b'', 26, 24, b':set shm+=S\r', True),
    ('wrap-backward', b'?', b'', 26, 24, b'', True),
    ('wrap-offset', b'/', b'/+1', 26, 24, b'', True),
    ('wrap-nomatch', b'/', b'Q', 26, 24, b'', True),
    ('wrap-ruler', b'/', b'', 26, 24, b':set ru\r', True),
    ('wrap-width-40', b'/', b'', 41, 40, b'', True),
    ('wrap-incsearch', b'/', b'', 26, 24, b':set is\r', True),
]
for label, prefix, suffix, length, cols, setup, prompt in wrapped_cases:
    pattern = b'x' * length
    content = b'start\n' + pattern + b'\nnext\n' + pattern + b'\nlast\n'
    case = (label, content, b':set shm-=S\r' + setup, prefix + pattern + suffix + b'\r', False)
    following = [] if label == 'wrap-nomatch' else [b'n']
    native, rust = [report.observe(case, b'', side, disable_viminfo=True, following=following,
                                   initial_size=(24, cols)) for side in (True, False)]
    assert any('Press ENTER' in row for row in native['post']['rows']) == prompt
    if label == 'wrap-nomatch':
        assert 'E486: Pattern not found:' in native['post']['rows']
        assert native['acknowledged']['cursor'] == [0, 0]
    assert bytes(native['saved']) == content and bytes(native['source']) == content
    record(label, native, rust)

missing = b'x' * 26
repeat_error_cases = [
    ('failure-long-n', b':set shm-=S\r', b'/' + missing + b'\r', [b'n', b'\r'], 24, 'E486'),
    ('failure-long-N', b':set shm-=S\r', b'/' + missing + b'\r', [b'N', b'\r'], 24, 'E486'),
    ('failure-hidden-wrap', b':set shm+=s\r', b'?' + missing + b'\r', [b'2n', b'\r'], 24, 'E486'),
    ('failure-no-wrap-forward', b':set nowrapscan\r', b'/' + missing + b'\r', [b'n', b'\r'], 24, 'E385'),
    ('failure-no-wrap-backward', b':set nowrapscan\r', b'/' + missing + b'\r', [b'N', b'\r'], 24, 'E384'),
    ('failure-short-recover', b':set shm+=s\r', b'/absent\r', [b'n', b'/next\r'], 80, 'E486'),
    ('failure-short-no-wrap', b':set nowrapscan\r', b'/Q\r', [b'n', b'N'], 80, 'E385'),
    ('failure-ruler', b':set shm+=s ru\r', b'/Q\r', [b'n', b'\r'], 40, 'E486'),
    ('failure-exact-width', b':set shm+=s\r', b'/absent\r', [b'n', b'\r'], 31, 'E486'),
    ('failure-no-pattern', b':set shm+=s\r', b'n', [b'N'], 80, 'E35'),
    ('failure-regex', b':set shm+=s\r', b'/\\(\r', [b'n'], 80, 'E54'),
    ('failure-width-40', b':set shm+=s\r', b'/' + missing * 2 + b'\r', [b'n', b'\r'], 40, 'E486'),
]
for label, setup, keys, following, cols, error in repeat_error_cases:
    content = b'start\nnext\nlast\n'
    case = (label, content, setup, keys, False)
    native, rust = [report.observe(case, b'', side, disable_viminfo=True, following=following,
                                   initial_size=(24, cols)) for side in (True, False)]
    rows = native['following'][0]['screen']['rows']
    assert any(row.startswith(error + ':') for row in rows), (label, rows)
    assert any('Press ENTER' in row for row in rows) == (b'\r' in following), (label, rows)
    assert bytes(native['saved']) == content and bytes(native['source']) == content
    record(label, native, rust)

change_cases = [
    ('change-before-edge', b'/', 22, 24, b''),
    ('change-at-edge', b'/', 23, 24, b':set shm-=S\r'),
    ('change-overflow', b'/', 26, 24, b':set shm-=S\r'),
    ('change-default', b'/', 26, 24, b''),
    ('change-width-40', b'/', 41, 40, b':set shm-=S\r'),
    ('change-backward', b'?', 26, 24, b':set shm-=S\rG'),
    ('change-incsearch', b'/', 26, 24, b':set shm-=S is\r'),
    ('change-hidden-mode', b'/', 26, 24, b':set nosmd\r'),
]
for label, motion, length, cols, setup in change_cases:
    pattern = b'x' * length
    content = b'\n'.join([b'start', pattern, b'next', pattern, b'last', b''])
    saved_lines = content.split(b'\n')
    saved_lines[0 if motion == b'/' else 3] = b' Z'
    case = (label, content, timeout + setup, b'c' + motion + pattern + b'\r', False)
    native, rust = [report.observe(case, b'', side, disable_viminfo=True, following=[b' ', b'Z', b'\x1b'],
                                   acknowledgement=b'', initial_size=(24, cols)) for side in (True, False)]
    assert not any('Press ENTER' in row for row in native['post']['rows'])
    assert native['post']['rows'][-1] == ('' if label == 'change-hidden-mode' else '-- INSERT --')
    assert bytes(native['saved']) == b'\n'.join(saved_lines) and bytes(native['source']) == content
    record(label, native, rust)

delete_cases = [
    ('delete-one', 24, 26, 1, b':set shm-=S report=0\r', b'', '1 line less'),
    ('delete-three', 24, 26, 3, b':set shm-=S\r', b'', '3 fewer lines'),
    ('delete-report-threshold', 24, 26, 3, b':set shm-=S report=3\r', b'', ''),
    ('delete-default', 24, 26, 3, b'', b'', '3 fewer lines'),
    ('delete-wide', 40, 41, 3, b':set shm-=S\r', b'', '3 fewer lines'),
    ('delete-multirow', 24, 48, 3, b':set shm-=S\r', b'', '3 fewer lines'),
    ('delete-offset', 24, 26, 1, b':set shm-=S report=0\r', b'/+1', '3 fewer lines'),
    ('delete-at-edge', 24, 23, 1, b':set shm-=S report=0\r', b'', '1 line less'),
    ('delete-narrow', 12, 14, 3, b':set shm-=S\r', b'', '3 fewer line\ns'),
]
for label, cols, length, count, setup, suffix, message in delete_cases:
    pattern = b'x' * length
    tail = pattern + b'\nnext\n' + pattern + b'\nlast\n'
    content = b''.join(f'pre{i}\n'.encode() for i in range(count)) + tail
    expected = pattern + b'\nlast\n' if suffix else tail
    case = (label, content, timeout + setup, b'd/' + pattern + suffix + b'\r', False)
    native, rust = [report.observe(case, b'', side, disable_viminfo=True, following=[b'\x0c'],
                                   initial_size=(24, cols)) for side in (True, False)]
    rows = native['post']['rows']
    assert any('Press ENTER' in row for row in rows), (label, rows)
    if message:
        assert message in '\n'.join(rows), (label, rows)
    else:
        assert not any('fewer lines' in row for row in rows), (label, rows)
    assert bytes(native['saved']) == expected and bytes(native['source']) == content
    record(label, native, rust)

yank_pattern = b'x' * 26
yank_body = b'\n'.join([b'start', yank_pattern, b'next', yank_pattern, b'last', b''])
yank_cases = [
    ('yank-one', 80, b':set report=0\r', b'yy', '1 line yanked'),
    ('yank-three', 80, b'gg', b'3yy', '3 lines yanked'),
    ('yank-threshold', 80, b':set report=2\r', b'2yy', ':set report=2'),
    ('yank-single-line-characterwise', 80, b':set report=0\r', b'yw', ':set report=0'),
    ('yank-multi-line-characterwise', 80, b':set report=0\r', b'lyj', '2 lines yanked'),
    ('yank-visual-line', 80, b':set report=0\r', b'Vjy', '2 lines yanked'),
    ('yank-visual-characterwise', 80, b':set report=0\r', b'vjy', '2 lines yanked'),
    ('yank-named', 80, b':set report=0\r', b'"a2yy', '2 lines yanked into "a'),
    ('yank-append', 80, b':set report=0\r', b'"A2yy', '2 lines yanked into "A'),
    ('yank-explicit-unnamed', 80, b':set report=0\r', b'""yy', '1 line yanked into ""'),
    ('yank-black-hole', 80, b':set report=0\r', b'"_3yy', ':set report=0'),
    ('yank-silent-normal', 80, b':set report=0\r', b':silent normal! 3yy\r', ':silent normal! 3yy'),
    ('yank-generated-normal', 80, b':set report=0\r', b':normal! 3yy\r', '3 lines yanked'),
    ('yank-silent-mapping', 80, b':nnoremap <silent> q 3yy\r', b'q', '3 lines yanked'),
    ('yank-search-count', 24, b':set shm-=S report=0\r', b'y/' + yank_pattern + b'\r', '1 line yanked'),
    ('yank-search-default', 24, b':set report=0\r', b'y/' + yank_pattern + b'\r', '1 line yanked'),
    ('yank-search-paste', 24, b':set shm-=S report=0\r', b'"ay/' + yank_pattern + b'\r', '1 line yanked into "a'),
    ('yank-search-threshold', 24, b'gg', b'y/' + yank_pattern + b'\r', 'and to continue'),
    ('yank-search-narrow', 12, b':set shm-=S report=0\r', b'y/' + b'x' * 12 + b'\r', '1 li...nked'),
    ('yank-ruler', 24, b':set report=0 ru\r', b'"a3yy', '3...a       1,1     All'),
    ('yank-no-truncate', 20, b':set report=0 shm-=T\r', b'"a3yy', 'command to continue'),
    ('yank-no-truncate-exact', 13, b':set report=0 shm-=T\r', b'yy', ''),
]
for label, cols, setup, keys, footer in yank_cases:
    case = (label, yank_body, setup, keys, False)
    pastes = label == 'yank-search-paste'
    native, rust = [report.observe(case, b'', side, disable_viminfo=True, following=[b'"ap'] if pastes else [],
                                   initial_size=(24, cols)) for side in (True, False)]
    assert native['post']['rows'][-1] == footer, (label, native['post'])
    if label.startswith('yank-no-truncate') or label == 'yank-search-threshold':
        assert any('Press ENTER' in row for row in native['post']['rows'])
    assert bytes(native['saved']) == (b'start\n' + yank_body if pastes else yank_body)
    assert bytes(native['source']) == yank_body
    record(label, native, rust)

yank_a = '2 lines yanked into "a'
enter_prompt = 'Press ENTER or type command to continue'
enter_24 = ('Press ENTER or type comm', 'and to continue')
enter_20 = ('Press ENTER or type', 'command to continue')
yank_a_20 = ('2 lines yanked into', '"a')
ex_yank_cases = [
    ('ex-yank-range', 80, b'', b':1,2y a', (yank_a,)),
    ('ex-yank-threshold', 80, b':set report=2\r', b':1,2y a', (':1,2y a',)),
    ('ex-yank-before-set', 80, b'', b':1,2y a|set report?', (yank_a, '  report=0', enter_prompt)),
    ('ex-yank-after-set', 80, b'', b':set report?|1,2y a', ('  report=0', yank_a, enter_prompt)),
    ('ex-yank-before-print', 80, b'', b':1,2y a|3p', (yank_a, 'next', enter_prompt)),
    ('ex-yank-after-print', 80, b'', b':3p|1,2y a', ('next', yank_a, enter_prompt)),
    ('ex-yank-narrow', 20, b'', b':1,2y a', ('2 lines yanked into', '"a', *enter_20)),
    ('ex-yank-ruler', 24, b':set ru\r', b':1,2y a', (yank_a, *enter_24)),
    ('ex-yank-silent', 80, b'', b':silent 1,2y a', (':silent 1,2y a',)),
    ('ex-yank-count-at-eof', 80, b'', b':4y A 99', ('2 lines yanked into "A',)),
    ('ex-yank-black-hole', 80, b'', b':1,2y _', (':1,2y _',)),
    ('ex-yank-silent-chain', 80, b'', b':silent 1,2y a|set report?', ('  report=0',)),
    ('ex-yank-two', 80, b'', b':1,2y a|3,5y b', (yank_a, '3 lines yanked into "b', enter_prompt)),
    ('ex-yank-narrow-before-set', 24, b'', b':1,2y a|set report?', (yank_a, '  report=0', *enter_24)),
    ('ex-yank-narrow-after-set', 24, b'', b':set report?|1,2y a', ('  report=0', yank_a, *enter_24)),
    ('ex-yank-wrapped-before-set', 20, b'', b':1,2y a|set report?', (*yank_a_20, '  report=0', *enter_20)),
    ('ex-yank-wrapped-after-set', 20, b'', b':set report?|1,2y a', ('  report=0', *yank_a_20, *enter_20)),
    ('ex-yank-wrapped-before-print', 20, b'', b':1,2y a|3p', (*yank_a_20, 'next', *enter_20)),
    ('ex-yank-wrapped-after-print', 20, b'', b':3p|1,2y a', ('next', *yank_a_20, *enter_20)),
    ('ex-yank-exact', 22, b':set shm-=T\r', b':1,2y a',
     (yank_a, '', 'Press ENTER or type co', 'mmand to continue')),
    ('ex-yank-silent-second', 80, b'', b':1,2y a|silent 4,5y b', (yank_a,)),
    ('ex-yank-keep-cursor', 80, b'G', b':1,2y a', (yank_a,)),
]
for label, cols, setup, keys, footer_rows in ex_yank_cases:
    case = (label, yank_body, b':set report=0\r' + setup, keys + b'\r', False)
    pastes = label == 'ex-yank-range'
    native, rust = [report.observe(case, b'', side, disable_viminfo=True, following=[b'"ap'] if pastes else [],
                                   initial_size=(24, cols)) for side in (True, False)]
    assert native['post']['rows'][-len(footer_rows):] == list(footer_rows), (label, native['post'])
    expected = b'start\nstart\n' + yank_pattern + b'\n' + yank_body[len(b'start\n'):] if pastes else yank_body
    assert bytes(native['saved']) == expected and bytes(native['source']) == yank_body
    record(label, native, rust)
assert len(results) == sum(map(len, (cases, search_count_cases, wrapped_cases, repeat_error_cases,
                                    change_cases, delete_cases, yank_cases, ex_yank_cases)))
assert not any(row['differences'] for row in results)
assert not fixed, ('unused fixed terminal observations', list(fixed))
