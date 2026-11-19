#!/usr/bin/env python3
"""gdefault・edcompatible・cpoptionsの置換をVim 8.2と比較する。"""
import importlib.util
import json
import os
from pathlib import Path

path = Path(__file__).resolve().with_name('pty-global-read-report.py')
spec = importlib.util.spec_from_file_location('report', path)
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.OTHER = b'unused\n'
initial = b'a a\na a\n'
confirm = lambda screen: 'replace with ' in screen['rows'][-1]
report_match_count = lambda screen: screen['rows'][-1] == '2 matches on 1 line'
cases = [
    ('gdefault-all', b'gd', b':1s/a/X/\r', None, [], {}, b'X X\na a\n'),
    ('gdefault-toggle', b'gd', b':1s/a/X/g\r', None, [], {}, b'X a\na a\n'),
    ('gdefault-count', b'gd', b':1s/a/X/n\r', report_match_count, [], {}, initial),
    ('gdefault-preserve-flags', b'gd', b':1s/a/X/g\r', None, [b':2&&\r'], {},
     b'X a\nX a\n'),
    ('gdefault-confirm-all', b'gd', b':1s/a/X/c\r', confirm, [b'a'], {}, b'X X\na a\n'),
    ('gdefault-confirm-first', b'gd', b':1s/a/X/gc\r', confirm, [b'a'], {}, b'X a\na a\n'),
    ('edcompatible-confirm-repeat', b'ed', b':1s/a/X/gc\r', confirm,
     [b'a', b':2s/a/Y/\r', b'q'], {b':2s/a/Y/\r': confirm}, b'X X\na a\n'),
    ('edcompatible-confirm-toggle', b'ed', b':1s/a/X/gc\r', confirm,
     [b'a', b':2s/a/Y/c\r'], {}, b'X X\nY Y\n'),
    ('edcompatible-count-clears-confirm', b'ed', b':1s/a/X/gc\r', confirm,
     [b'a', b':2s/a/Y/n\r', b':2s/a/Y/\r'], {b':2s/a/Y/n\r': report_match_count},
     b'X X\nY Y\n'),
    ('cpo-slash-default-literal', b'cpo&vim', b':1s/a/%/\r', None, [], {}, b'% a\na a\n'),
    ('cpo-slash-no-history', b'cpo+=/', b':1s/a/%/\r',
     lambda screen: screen['rows'][-1] == 'E33: No previous substitute regular expression',
     [], {}, initial),
    ('cpo-slash-reuse', b'cpo+=/\r:1s/a/X/g', b':2s/a/%/g\r', None, [], {}, b'X X\nX X\n'),
    ('cpo-slash-reuse-confirm', b'cpo+=/\r:1s/a/X/g', b':2s/a/%/gc\r', confirm,
     [b'a'], {}, b'X X\nX X\n'),
    ('cpo-slash-reuse-empty', b'cpo+=/\r:1s/a//', b':1s/\\n/%/g\r',
     None, [], {}, b' aa a\n'),
    ('repeat-end-column', b'cpo&vim\r:1s/a/XYZ/', b'j$:s\r',
     None, [], {}, b'XYZ a\nXYZ a\n'),
    ('repeat-end-column-and', b'cpo&vim\r:1s/a/XYZ/g', b'j$:&&\r',
     None, [], {}, b'XYZ XYZ\nXYZ XYZ\n'),
    ('repeat-end-column-tilde', b'cpo&vim\r:1s/a/XYZ/', b'j$:~\r',
     None, [], {}, b'XYZ a\nXYZ a\n'),
    ('repeat-end-column-explicit', b'cpo&vim\r:1s/a/XYZ/', b'j$:s//Z/\r',
     None, [], {}, b'XYZ a\nZ a\n'),
    ('repeat-end-column-confirm-one', b'cpo&vim\r:1s/a/XYZ/', b'j$:sc\r',
     confirm, [b'y'], {}, b'XYZ a\nXYZ a\n'),
    ('repeat-end-column-confirm-all', b'cpo&vim\r:1s/a/XYZ/', b'j$:sc\r',
     confirm, [b'a'], {}, b'XYZ a\nXYZ a\n'),
    ('repeat-end-column-count', b'cpo&vim\r:1s/a/XYZ/', b'j$:sgn\r',
     report_match_count, [], {}, b'XYZ a\na a\n'),
    ('normal-ampersand', b'cpo&vim\r:1s/a/X/g', b'j&',
     None, [b':\x1b[A', b'\x1b'], {}, b'X X\nX a\n'),
    ('normal-ampersand-count', b'cpo&vim\r:1s/a/X/g', b'2&',
     None, [], {}, b'X X\nX a\n'),
    ('normal-ampersand-range-error', b'cpo&vim\r:1s/a/X/g', b'j2&',
     lambda screen: any('E16: Invalid range' in row for row in screen['rows']),
     [], {}, b'X X\na a\n'),
    ('normal-ampersand-mapped', b'cpo&vim\r:nnoremap Z &\r:1s/a/X/g', b'jZ',
     None, [b':\x1b[A', b'\x1b'], {}, b'X X\nX a\n'),
    ('normal-ampersand-no-history', b'cpo&vim', b'j&',
     lambda screen: screen['rows'][-1] == 'E33: No previous substitute regular expression',
     [], {}, initial),
    ('normal-g-ampersand', b'cpo&vim\r:1s/a/X/g', b'jg&',
     None, [], {}, b'X X\nX X\n'),
    ('normal-g-ampersand-nomagic', b'cpo&vim\r:1s/a/X/g\r:set nomagic', b'jg&',
     None, [], {}, b'X X\n~ ~\n'),
    ('normal-g-ampersand-no-pattern', b'cpo&vim', b'jg&',
     None, [], {}, initial),
    ('operator-g-ampersand-line-delete', b'cpo&vim\r:1s/a/X/g', b'jdg&',
     None, [], {}, b'X X\n'),
    ('operator-g-ampersand-character-delete', b'cpo&vim\r:1s/a/X/g', b'jldg&',
     None, [], {}, b'X X\n X\n'),
    ('operator-g-ampersand-forced-line', b'cpo&vim\r:1s/a/X/g', b'jldVg&',
     None, [], {}, b'X X\n'),
    ('operator-g-ampersand-yank', b'cpo&vim\r:1s/a/X/g', b'jyg&',
     None, [], {}, b'X X\nX X\n'),
    ('operator-g-ampersand-confirm', b'cpo&vim\r:1s/a/X/gc\ra', b'jdg&',
     confirm, [b'a'], {}, b'X X\n'),
    ('operator-g-ampersand-confirm-quit', b'cpo&vim\r:1s/a/X/gc\ra', b'jdg&',
     confirm, [b'q'], {}, b'X X\n'),
    ('put-at-end-keeps-echo', b'cpo&vim\r:1s/a/X/g', b'jyy',
     None, [b'p'], {}, b'X X\na a\na a\n'),
    ('put-before-end-clears-echo', b'cpo&vim\r:1s/a/X/g', b'jyy',
     None, [b'P'], {}, b'X X\na a\na a\n'),
    ('put-at-report-threshold', b'cpo&vim\r:1s/a/X/g', b'jyy',
     None, [b'2p'], {}, b'X X\na a\na a\na a\n'),
    ('put-above-report-threshold', b'cpo&vim\r:1s/a/X/g', b'jyy',
     None, [b'3p'], {}, b'X X\na a\na a\na a\na a\n'),
    ('put-singular-report', b'cpo&vim\r:1s/a/X/g', b'jyy',
     None, [b':set report=0\r', b'p'], {}, b'X X\na a\na a\n'),
    ('put-silent-mapping-report', b'cpo&vim\r:nnoremap <silent> Z 3p\r:1s/a/X/g', b'jyy',
     None, [b'Z'], {}, b'X X\na a\na a\na a\na a\n'),
    ('silent-normal-put', b'cpo&vim', b'jyy:silent normal! 3p\r',
     None, [b':normal! 3p\r'], {}, b'a a\na a\na a\na a\na a\na a\na a\na a\n'),
    ('silent-normal-abbreviation', b'cpo&vim', b'jyy:sil norm! 3p\r',
     None, [], {}, b'a a\na a\na a\na a\na a\n'),
    ('silent-normal-ranged', b'cpo&vim', b':silent 1,2normal! I>\r',
     None, [], {}, b'>a a\n>a a\n'),
    ('silent-normal-range-before-modifier', b'cpo&vim', b':1,2silent normal! I>\r',
     None, [], {}, initial),
    ('silent-normal-register-error', b'cpo&vim', b':silent normal! px\r',
     None, [], {}, initial),
    ('silent-bang-normal-continues', b'cpo&vim', b':silent! normal! px\r',
     None, [], {}, b' a\na a\n'),
    ('silent-bang-unknown-stops', b'cpo&vim', b':silent! something_unknown|normal! x\r',
     None, [], {}, initial),
    ('silent-bang-invalid-print-continues', b'cpo&vim', b':silent! print 0|normal! x\r',
     None, [], {}, b' a\na a\n'),
    ('silent-print-then-set', b'cpo&vim', b':silent 2print|set report?\r',
     None, [], {}, initial),
    ('silent-substitute-print', b'cpo&vim', b':silent 1s/a/X/gp\r',
     None, [], {}, b'X X\na a\n'),
    ('silent-substitute-count', b'cpo&vim', b':silent %s/a/X/gn | set report?\r',
     None, [], {}, initial),
    ('silent-substitute-count-only', b'cpo&vim', b':silent %s/a/X/gn\r',
     None, [], {}, initial),
    ('silent-substitute-multiline', b'cpo&vim', b':silent %s/a\\na/Y/p\r',
     None, [], {}, b'a Y a\n'),
    ('silent-substitute-join', b'cpo&vim', b':silent 1s/\\n//p\r',
     None, [], {}, b'a aa a\n'),
    ('silent-substitute-error', b'cpo&vim', b':silent %s/nope/X/ | set report?\r',
     None, [], {}, initial),
    ('silent-substitute-bang-error', b'cpo&vim', b':silent! %s/nope/X/ | set report?\r',
     None, [], {}, initial),
    ('silent-substitute-bang-count', b'cpo&vim', b':silent! s/a/X/ 0 | set report?\r',
     None, [], {}, initial),
    ('silent-substitute-bang-range', b'cpo&vim', b':silent! 99s/a/X/ | set report?\r',
     None, [], {}, initial),
    ('silent-substitute-bang-syntax', b'cpo&vim', b':silent! s/a/X/ BAD | set report?\r',
     None, [], {}, initial),
    ('silent-substitute-previous-output', b'cpo&vim', b':1p | silent 2s/a/X/gp | 2p\r',
     None, [], {}, b'a a\nX X\n'),
    ('silent-substitute-repeat-visible', b'cpo&vim', b':silent 1s/a/X/p\r',
     None, [b'j:&&\r'], {}, b'X a\nX a\n'),
    ('silent-substitute-confirm-all', b'cpo&vim', b':silent %s/a/X/gcp\r',
     None, [b'a'], {}, b'X X\nX X\n'),
    ('silent-substitute-confirm-quit', b'cpo&vim', b':silent %s/a/X/gcp\r',
     None, [b'y', b'q'], {}, b'X a\na a\n'),
    ('silent-substitute-confirm-then-ex', b'cpo&vim', b':silent %s/a/X/gcp | set report?\r',
     None, [b'a'], {}, b'X X\nX X\n'),
    ('silent-substitute-confirm-interrupt', b'cpo&vim', b':silent %s/a/X/gcp\r',
     None, [b'\x03'], {}, initial),
    ('silent-substitute-bang-confirm-interrupt', b'cpo&vim', b':silent! %s/a/X/gcp\r',
     None, [b'\x03'], {}, initial),
    ('silent-substitute-confirm-interrupt-after-change', b'cpo&vim report=0',
     b':silent %s/a/X/gcp\r', None, [b'y', b'\x03'], {}, initial),
    ('silent-substitute-confirm-between-prints', b'cpo&vim',
     b':1p | silent %s/a/X/gcp | 2p\r', None, [b'a'], {}, b'X X\nX X\n'),
    ('silent-substitute-confirm-after-print', b'cpo&vim',
     b':1p | silent %s/a/X/gcp\r', None, [b'a'], {}, b'X X\nX X\n'),
    ('silent-substitute-confirm-before-quiet-tail', b'cpo&vim',
     b':1p | silent %s/a/X/gcp | set number\r', None, [b'a'], {}, b'X X\nX X\n'),
    ('silent-substitute-confirm-wrapped', b'cpo&vim',
     b':silent %s/a/replacement-abcdefgh/gcp | set report?\r',
     None, [b'a'], {}, b'replacement-abcdefgh replacement-abcdefgh\n' * 2),
    ('silent-substitute-bang-confirm-wrapped', b'cpo&vim',
     b':silent! %s/a/replacement-abcdefgh/gcp\r', None, [b'\x03'], {}, initial),
    ('silent-substitute-readonly', b'cpo&vim\r:set readonly', b':silent %s/a/X/gp\r',
     None, [], {}, b'X X\nX X\n'),
]
output = Path(os.environ.get('RV_SUBSTITUTE_DEFAULTS_PTY',
                             report.ROOT / 'target/substitute-defaults-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)
records = []
wrapped = {'silent-substitute-confirm-wrapped', 'silent-substitute-bang-confirm-wrapped'}
for name, settings, keys, ready, following, following_ready, expected in cases:
    row = {'name': name, 'expected': list(expected)}
    case = (name, initial, b':set ' + settings + b'\r', keys, False)
    for side, native in [('native', True), ('rust', False)]:
        row[side] = report.observe(case, b'', native, ready=ready,
                                   following=following, following_ready=following_ready,
                                   initial_size=(24, 32 if name in wrapped else 80))
        actual = row[side]
        assert bytes(actual['source']) == initial, (name, side)
        assert actual['exit'] == 0 and actual['restored'], (name, side)
    fields = ('post', 'acknowledged', 'following', 'saved', 'source', 'exit', 'restored')
    row['differences'] = [key for key in fields if row['native'][key] != row['rust'][key]]
    records.append(row)
    output.write_text(json.dumps(records))
    assert bytes(row['native']['saved']) == expected, name
    print(name, row['differences'], flush=True)
assert not any(row['differences'] for row in records)
print(f'substitute defaults: {len(records)} Native/Main PTY pairs matched', flush=True)
