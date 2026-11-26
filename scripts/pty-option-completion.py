#!/usr/bin/env python3
"""option名と現在値の補完をBig Vim 8.2の実端末画面と比較する。"""
from pathlib import Path
import hashlib
import importlib.util
import json
import os
import shutil
import subprocess

reference = Path(os.environ.get('RV_COMPLETION_VIM') or shutil.which('vim')).resolve()
version = subprocess.check_output([str(reference), '--version'], text=True)
assert version.startswith('VIM - Vi IMproved 8.2 ') and 'Big version without GUI' in version
os.environ['PATH'] = str(reference.parent) + os.pathsep + os.environ['PATH']
spec = importlib.util.spec_from_file_location('report', Path(__file__).with_name('pty-global-read-report.py'))
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.OTHER = b'unused\n'
output = Path(os.environ.get('RV_OPTION_COMPLETION_PTY_OBSERVATIONS', 'target/option-completion-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)
output.with_suffix('.reference.json').write_text(json.dumps({
    'path': str(reference), 'sha': hashlib.sha256(reference.read_bytes()).hexdigest(), 'version': version,
}))
cases = [
    ('number', b'', b':set report='),
    ('colon', b'', b':set report:'),
    ('plus', b'', b':set report+='),
    ('multiply', b'', b':set report^='),
    ('minus', b'', b':set report-='),
    ('number-nonempty', b'', b':set report=2'),
    ('boolean', b'', b':set nu='),
    ('unknown', b'', b':set nonexistent='),
    ('boolean-prefix', b'', b':set invreport='),
    ('string', b':set srr=a\\ b\\\\c\\"d\\|e\r', b':set srr='),
    ('empty', b':set shq=\r', b':set shq='),
    ('scope-both', b':setglobal sw=7\r:setlocal sw=5\r', b':set sw='),
    ('scope-local', b':setglobal sw=7\r:setlocal sw=5\r', b':setlocal sw='),
    ('scope-global', b':setglobal sw=7\r:setlocal sw=5\r', b':setglobal sw='),
    ('bar', b'', b':set nu | set report='),
    ('string-middle', b':set srr=a\\ b\\\\c\\"d\\|e\\\x16\t' + '日本語'.encode() + b'\r',
     b':set srr=tail\x1b[D\x1b[D\x1b[D\x1b[D'),
    ('wildcard-name', b'', b':set sh*flag'),
    ('wildcard-alias', b'', b':set *fm*'),
    ('wildcard-global', b'', b':setglobal *quote'),
    ('wildcard-boolean', b'', b':set no*case'),
    ('wildcard-invert', b'', b':setlocal inv*wrap*'),
    ('wildcard-two-boolean-prefixes', b'', b':set noinv*wrap'),
    ('wildcard-bar', b'', b':set nu | set sh**flag'),
    ('wildcard-unique-prefix', b'', b':set soft*t*'),
    ('wildcard-no-match', b'', b':set no*report'),
    ('wildcard-value', b'', b':set sh*flag='),
    ('wildcard-ignorecase', b':set ic\r', b':set SH*FLAG'),
    ('wildcard-smartcase', b':set ic scs\r', b':set SH*FLAG'),
    ('wildcard-nomagic', b':set nomagic\r', b':set sh*flag'),
    ('wildcard-termcap', b'', b':set *_Co'),
    ('wildcard-terminal-prefix', b'', b':set t_*'),
    ('wildcard-complete-terminal-code', b'', b':set t_*c'),
    ('wildcard-bracket-termcap', b'', b':set <t_*c'),
    ('wildcard-special-key', b'', b':set *F12'),
    ('wildcard-bracket-key', b'', b':set <f*'),
    ('wildcard-closed-bracket-key', b'', b':set <F*>'),
    ('wildcard-all', b'', b':set *'),
    ('terminal-pattern-question', b'', b':set <F?*'),
    ('terminal-pattern-class', b'', b':setlocal <[fu]*'),
    ('terminal-pattern-dot', b'', b':setglobal <F.2'),
    ('terminal-pattern-after-bar', b'', b':set nu | set <F[12]'),
    ('terminal-pattern-backslash', b'', b':set <F\\?2'),
    ('terminal-pattern-termcap', b'', b':set <[t]_[c]?'),
    ('terminal-pattern-end-anchor', b'', b':set <F1$'),
    ('terminal-pattern-invalid-range', b'', b':set <[z-a]'),
    ('terminal-unknown-key-name', b'', b':set <ThisKeyDoesNotExist>'),
    ('terminal-pattern-boolean', b'', b':set no<F?*'),
    ('terminal-pattern-nomagic', b':set nomagic\r', b':set <F?*'),
    ('terminal-pattern-ignorecase', b':set ic\r', b':set <T_?O'),
    ('terminal-pattern-smartcase', b':set ic scs\r', b':set <T_?O'),
    ('terminal-pattern-key-case', b':set ic scs\r', b':set <[fU]*'),
    ('terminal-missing-code', b'', b':set <t_zz>', [b'\t', b'\t', b'\x0c', b'\x1b\x0c']),
    ('terminal-missing-code-with-value', b'', b':setlocal <t_zZ>=[x]'),
    ('terminal-missing-code-middle', b'', b':set <t_zz>abc\x1b[D\x1b[D\x1b[D',
     [b'\t', b'\x1b\x0c']),
    ('terminal-missing-code-list', b'', b':set <t_zz>', [b'\x04', b'\x1b\x0c']),
    ('terminal-missing-code-edit', b'', b':set nu <t_zz>=', [b'\t', b'x', b'\x7f', b'\x1b\x0c']),
    ('terminal-missing-code-boolean', b'', b':set no<t_zz>='),
    ('terminal-numeric-code', b'', b':setglobal <t_Co>='),
    ('terminal-unbracketed-missing-code', b'', b':set t_zz='),
    ('terminal-existing-output-code', b'', b':set <t_ce>=', [b'\t', b'\x1b\x0c']),
    ('terminal-existing-input-code', b'', b':set <t_ku>=', [b'\t', b'\x1b\x0c']),
    ('terminal-explicit-input-code', b':set t_zz=abc\r', b':set <t_zz>=', [b'\t', b'\x1b\x0c']),
    ('terminal-reload-input-code', b':set t_ku=\r', b':set <t_ku>=', [b'\t', b'\x1b\x0c']),
    ('terminal-diagnostic-wrap-by-key', b'', b':set ' + b'x' * 67 + b' <t_zz>'),
    ('terminal-diagnostic-wrap-at-edge', b'', b':set ' + b'x' * 68 + b' <t_zz>'),
    ('terminal-diagnostic-wrap-one-cell', b'', b':set ' + b'x' * 69 + b' <t_zz>'),
    ('terminal-diagnostic-wrap-three-rows', b'', b':set ' + b'x' * 149 + b' <t_zz>'),
    ('terminal-diagnostic-edit-wrapped', b'', b':set ' + b'x' * 34 + b' <t_zz>',
     [b'\t', b'x', b'\x7f', b'\x1b\x0c'], (24, 40)),
    ('terminal-diagnostic-wrap-message', b'', b':set ' + b'x' * 15 + b' <t_zz>',
     [b'\t', b'\t', b'\x1b\x0c'], (24, 20)),
    ('terminal-diagnostic-wrap-both', b'', b':set <t_zz>',
     [b'\t', b'\t', b'\x1b\x0c'], (24, 12)),
    ('terminal-diagnostic-repeat-at-edge', b'', b':set xxxx <t_zz>',
     [b'\t', b'\t', b'\x1b\x0c'], (24, 20)),
    ('terminal-diagnostic-clamp-to-footer', b'', b':set ' + b'x' * 34 + b' <t_zz>',
     [b'\t', b'\t', b'\x1b\x0c'], (24, 20)),
    ('terminal-diagnostic-wrap-cursor-movement', b'', b':set ' + b'x' * 71 + b' <t_zz>',
     [b'\t', b'\x1b[D', b'x', b'\x1b\x0c']),
    ('input-code-assign', b'', b':set t_zz=ABC', [b'\r']),
    ('input-code-assign-empty', b':set t_zz=ABC\r', b':set t_zz=', [b'\r']),
    ('input-code-assign-different', b':set t_zz=ABC\r', b':set t_zz=DEF', [b'\r']),
    ('input-code-assign-local', b'', b':setlocal t_zz=ABC', [b'\r']),
    ('input-code-assign-global', b'', b':setglobal t_zz=ABC', [b'\r']),
    ('input-code-assign-silent', b'', b':silent set t_zz=ABC', [b'\r']),
    ('input-code-assign-and-option', b'', b':set t_zz=ABC sw=3', [b'\r']),
    ('input-code-complete-and-assign', b':set t_zz=ABC\r', b':set t_zz=', [b'\t', b'\r']),
    ('input-code-complete-and-assign-utf8', b':set <t_\xc3\xa9>=ABC\r', b':set <t_\xc3\xa9>=',
     [b'\t', b'\r']),
    ('input-code-reset', b':set t_ku=ABC\r', b':set t_ku&', [b'\r']),
    ('input-code-assign-and-query', b'', b':set t_zz=ABC t_zz?', [b'\r']),
    ('input-code-assign-before-bar-query', b'', b':set t_zz=ABC|set t_zz?', [b'\r']),
    ('input-code-query-before-assign', b'', b':set report? t_zz=ABC', [b'\r']),
    ('input-code-assign-and-multiple-results', b'', b':set t_zz=ABC t_zz? report?', [b'\r']),
    ('output-code-reset-and-query', b'', b':set t_me& report?', [b'\r']),
    ('termcap-reset-missing-bare', b'', b':set t_zz&', [b'\r', b'\r']),
    ('termcap-reset-missing-bracket', b'', b':set <t_zz>&', [b'\r', b'\r']),
    ('termcap-reset-missing-vi', b':set t_zz=ABC\r', b':set t_zz&vi',
     [b'\r', b'\r', b':set t_zz?\r']),
    ('termcap-reset-missing-vim', b':set t_zz=ABC\r', b':setlocal t_zz&vim',
     [b'\r', b'\r', b':set t_zz?\r']),
    ('termcap-reset-missing-global', b'', b':setglobal t_zZ&', [b'\r', b'\r']),
    ('termcap-reset-missing-silent', b'', b':silent set t_zz&', [b'\r', b'\r']),
    ('termcap-reset-missing-silent-bang', b'', b':silent! set t_zz&|set nu', [b'\r']),
    ('termcap-reset-missing-after-query', b':set t_zz=ABC\r', b':set t_zz? t_zz&',
     [b'\r', b'\r']),
    ('termcap-reset-missing-before-bar', b'', b':set t_zz&|set nu', [b'\r', b'\r']),
    ('completion-error-then-query', b'', b':set <t_zz>', [b'\t', b'\r', b'\r']),
    ('completion-error-list-then-query', b'', b':set <t_zz>', [b'\x04', b'\r', b'\r']),
    ('completion-error-repeated-then-query', b'', b':set <t_zz>', [b'\t', b'\t', b'\r', b'\r']),
    ('completion-error-raw-first', b'', b':set <t_\xffx>=', [b'\t', b'\r', b'\r']),
    ('completion-error-raw-angle', b'', b':set <t_\xff>>=', [b'\t', b'\r', b'\r']),
    ('completion-error-raw-second', b'', b':set <t_x\xff>=', [b'\t', b'\r', b'\r']),
    ('completion-error-edit-then-execute', b'', b':set <t_zz>=', [b'\t', b'x', b'\r', b'\r']),
    ('completion-error-after-option', b'', b':set nu <t_zz>', [b'\t', b'\r', b'\r']),
    ('completion-error-narrow-screen', b'', b':set <t_zz>', [b'\t', b'\r', b'\r'], (24, 40)),
    ('completion-error-next-command', b'', b':set <t_zz>',
     [b'\t', b'\r', b':', b'set <t_zz>?\r', b'\r']),
    ('completion-error-next-raw-command', b'', b':set <t_\xffx>=',
     [b'\t', b'\r', b':set <t_\xffx>?\r', b'\x0c']),
    ('completion-error-next-raw-angle', b'', b':set <t_\xff>>=',
     [b'\t', b'\r', b':set <t_\xff>>?\r', b'\x0c']),
    ('completion-error-next-raw-second', b'', b':set <t_x\xff>=',
     [b'\t', b'\r', b':set <t_x\xff>?\r', b'\x0c']),
    ('completion-error-next-query', b'', b':set <t_zz>',
     [b'\t', b'\r', b':', b'set report?\r', b'\r']),
    ('completion-error-next-no-output', b'', b':set <t_zz>',
     [b'\t', b'\r', b':', b'set nu\r']),
    ('completion-error-next-cancel', b'', b':set <t_zz>',
     [b'\t', b'\r', b':', b'abc\x1b', b'\x0c']),
    ('completion-error-next-wrapped', b'', b':set <t_zz>',
     [b'\t', b'\r', b':' + b'x' * 50, b'\r', b'\r'], (24, 40)),
    ('completion-error-next-print', b'', b':set <t_zz>',
     [b'\t', b'\r', b':1,3p\r', b'\r']),
    ('completion-error-next-repeated', b'', b':set <t_zz>',
     [b'\t', b'\r', b':set report?\r', b':set sw?\r', b'\r']),
    ('completion-error-next-completion', b'', b':set <t_zz>',
     [b'\t', b'\r', b':set <t_zA>\t', b'\r', b'\r']),
    ('completion-error-search-forward', b'', b':set <t_zz>',
     [b'\t', b'\r', b'/', b'next\r', b'\r']),
    ('completion-error-search-backward', b'', b':set <t_zz>',
     [b'\t', b'\r', b'?', b'last\r', b'\r']),
    ('completion-error-search-missing', b'', b':set <t_zz>',
     [b'\t', b'\r', b'/', b'missing\r', b'\r']),
    ('completion-error-search-cancel', b'', b':set <t_zz>',
     [b'\t', b'\r', b'/', b'next\x1b', b'\x0c']),
    ('completion-error-search-nowrap-forward', b':set nowrapscan\r', b':set <t_zz>',
     [b'\t', b'\r', b'/missing\r', b'\r']),
    ('completion-error-search-nowrap-backward', b':set nowrapscan\r', b':set <t_zz>',
     [b'\t', b'\r', b'?missing\r', b'\r']),
    ('completion-error-search-empty', b'', b':set <t_zz>',
     [b'\t', b'\r', b'/\r', b'\r']),
    ('completion-error-search-then-query', b'', b':set <t_zz>',
     [b'\t', b'\r', b'/next\r', b':set report?\r', b'\r']),
    ('completion-error-search-after-query', b'', b':set <t_zz>',
     [b'\t', b'\r', b':set report?\r', b'/next\r', b'\r']),
    ('completion-error-search-raw', b'', b':set <t_zz>',
     [b'\t', b'\r', b'/\xff\r', b'\r']),
    ('completion-error-search-wrapped', b'', b':set <t_zz>',
     [b'\t', b'\r', b'/' + b'x' * 60, b'\r', b'\r'], (24, 40)),
    ('completion-error-search-preview', b':set incsearch\r', b':set <t_zz>',
     [b'\t', b'\r', b'/nex', b't\r', b'\r']),
    ('completion-error-search-preview-miss', b':set incsearch\r', b':set <t_zz>',
     [b'\t', b'\r', b'/none', b'\r', b'\r']),
    ('completion-error-search-batched', b':set incsearch\r', b':set <t_zz>',
     [b'\t', b'\r', b'/next\r', b'\r']),
    ('completion-error-search-batched-miss', b':set incsearch\r', b':set <t_zz>',
     [b'\t', b'\r', b'/none\r', b'\r']),
    ('completion-error-search-invalid-group', b'', b':set <t_zz>',
     [b'\t', b'\r', b'/\\(\r', b'\r']),
    ('completion-error-search-invalid-chain', b'', b':set <t_zz>',
     [b'\t', b'\r', b'/next/;abc\r', b'\r']),
]
transient_reports = {
    'input-code-assign-and-query': b't_zzABC',
    'input-code-assign-before-bar-query': b't_zzABC',
    'input-code-query-before-assign': b'report=2',
    'output-code-reset-and-query': b'report=2',
}

def bound_native_reset_diagnostic(observation, code):
    # Vim passes a two-byte key as a C string when a reset lookup fails.
    # Remove only the bytes outside the key while keeping the row and its suffix.
    prefix = f'E436: No "{code}'
    suffix = '" entry in termcap'
    for phase in observation['following']:
        frame = phase['screen']
        for index, row in enumerate(frame['rows']):
            if row.startswith('E436:'):
                assert row.startswith(prefix) and row.endswith(suffix), (code, 'unexpected E436 row')
                frame['rows'][index] = prefix + suffix

# Recorded with the fixed Vim 8.2.3995.
fixed = json.loads(Path(__file__).with_name('option-completion-native.json').read_text(encoding='utf-8'))
rows = []
for name, prelude, command, *options in cases:
    row = {'name': name, 'prelude': list(prelude), 'command': list(command)}
    following = options[0] if options else [b'\t', b'\t', b'\x1b\x0c']
    initial_size = options[1] if len(options) > 1 else (24, 80)
    for side, native in [('native', True), ('rust', False)]:
        row[side] = report.observe((name, b'alpha\nnext\nlast\n', prelude, command, False), b'', native,
                                  following=following, settle_command_escape=False,
                                  initial_size=initial_size)
        if name.startswith('termcap-reset-missing-'):
            row[side].pop('raw')
            if native:
                code = 'zZ' if name.endswith('-global') else 'zz'
                bound_native_reset_diagnostic(row[side], code)
    row['differences'] = [key for key in ['post', 'acknowledged', 'following', 'source', 'saved', 'exit', 'restored']
                          if row['native'][key] != row['rust'][key]]
    rows.append(row)
    output.write_text(json.dumps(rows))
    print(name, row['differences'], flush=True)
    expected_state = fixed.pop(name)
    for editor in ('native', 'rust'):
        snapshot = {
            field: row[editor][field]
            for field in ('post', 'acknowledged', 'following', 'saved', 'source', 'exit', 'restored')
        }
        assert snapshot == expected_state, ('fixed option completion', name, editor, expected_state, snapshot)
    for side in ['native', 'rust']:
        assert row[side]['source'] == row[side]['saved'] == list(b'alpha\nnext\nlast\n')
        assert row[side]['exit'] == 0 and row[side]['restored']
        if name in transient_reports:
            raw = report.plain(bytes(row[side]['raw'])).replace(b' ', b'')
            assert transient_reports[name] in raw, (name, side)
assert len(rows) == 134 and not any(row['differences'] for row in rows)
assert not fixed, ('unused fixed observations', list(fixed))
