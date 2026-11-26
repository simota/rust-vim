#!/usr/bin/env python3
"""Compare file reports before and after command-line wrapping with Vim."""
import importlib.util
import json
import os
from pathlib import Path
import tempfile

spec = importlib.util.spec_from_file_location('report', Path(__file__).with_name('pty-global-read-report.py'))
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.OTHER = b'unused\n'
output = Path(os.environ.get('RV_FILE_REPORT_WIDTH_OBSERVATIONS', 'target/file-report-width-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)
body = b'abcdef\nnext\nlast\n'
short_name = b'prefix-12345678901234.txt'
tiny_name = b'a'
long_name = b'file-report-name-that-approaches-the-right-side.txt'
wide_name = '報告の幅を広げる全角ファイル名と末尾.txt'.encode()
cases = [
    ('plain-edit', 40, b'ru', b'e ', short_name),
    ('plain-write', 40, b'ru', b'w! ', short_name),
    ('plain-read', 40, b'ru', b'r ', short_name),
    ('plain-statusline', 80, b'ru ls=2', b'e ', long_name),
    ('wrapped-edit', 50, b'ru', b'e ', long_name),
    ('wrapped-read', 40, b'ru', b'r ', long_name),
    ('wrapped-edit-without-ruler', 40, b'noru', b'e ', long_name),
    ('wrapped-read-without-ruler', 40, b'noru', b'r ', long_name),
    ('wrapped-wide', 30, b'noru', b'e ', wide_name),
    ('no-footer-space', 18, b'ru', b'e ', short_name),
    ('no-footer-space-read', 18, b'ru', b'r ', short_name),
    ('no-footer-space-command-line', 18, b'ru', b'e ', short_name),
    ('no-footer-space-read-command-line', 18, b'ru', b'r ', short_name),
    ('no-footer-space-wrapped-command-line', 18, b'ru', b'e ', short_name),
    ('no-footer-space-submit-command-line', 18, b'ru', b'e ', short_name),
    ('no-footer-space-interrupt', 18, b'ru', b'e ', short_name),
    ('no-footer-space-read-interrupt', 18, b'ru', b'r ', short_name),
    ('no-footer-space-short-interrupt', 20, b'ru', b'e ', short_name),
    ('no-footer-space-short-read-interrupt', 21, b'ru', b'r ', short_name),
    ('no-footer-space-direct-ex', 18, b'ru', b'e ', short_name),
    ('no-footer-space-direct-forward', 18, b'ru', b'e ', short_name),
    ('no-footer-space-direct-backward', 21, b'ru', b'r ', short_name),
    ('no-footer-space-direct-submit', 18, b'ru', b'e ', short_name),
    ('no-footer-space-direct-match', 18, b'ru', b'e ', short_name),
    ('no-footer-space-direct-wrapsearch', 18, b'ru', b'e ', short_name),
    ('no-footer-space-direct-miss', 18, b'ru', b'e ', short_name),
    ('no-footer-space-direct-error', 18, b'ru', b'e ', short_name),
    ('no-footer-space-direct-preview', 18, b'ru is', b'e ', short_name),
    ('no-footer-space-short-direct-match', 21, b'ru', b'e ', short_name),
    ('no-footer-space-direct-backspace', 18, b'ru', b'e ', short_name),
    ('no-footer-space-direct-interrupted', 18, b'ru', b'e ', short_name),
    ('no-footer-space-direct-wrapped', 18, b'ru', b'e ', short_name),
    ('no-footer-space-search-cancel', 18, b'ru', b'e ', short_name),
    ('no-footer-space-search-match', 18, b'ru', b'e ', short_name),
    ('no-footer-space-search-backward', 18, b'ru', b'e ', short_name),
    ('no-footer-space-search-miss', 18, b'ru', b'r ', short_name),
    ('no-footer-space-search-suppressed-miss', 18, b'ru shm+=s', b'r ', short_name),
    ('no-footer-space-search-suppressed-backward', 18, b'ru shm+=s', b'e ', short_name),
    ('no-footer-space-search-wrap', 18, b'ru', b'e ', short_name),
    ('no-footer-space-search-preview', 18, b'ru is', b'e ', short_name),
    ('no-footer-space-short-search-match', 21, b'ru', b'e ', short_name),
    ('no-footer-space-short-search-backward', 21, b'ru', b'e ', short_name),
    ('no-footer-space-short-search-miss', 20, b'ru', b'e ', short_name),
    ('no-footer-space-search-longmatch', 18, b'ru', b'e ', short_name),
    ('no-footer-space-search-interrupt', 18, b'ru', b'e ', short_name),
    ('no-footer-space-search-resize', 18, b'ru', b'e ', short_name),
    ('one-footer-cell', 20, b'ru', b'e ', short_name),
    ('two-footer-cells', 21, b'ru', b'e ', short_name),
    ('three-footer-cells', 22, b'ru', b'e ', short_name),
    ('footer-interrupt-edit-22', 22, b'ru', b'e ', short_name),
    ('footer-interrupt-read-22', 22, b'ru', b'r ', short_name),
    ('footer-interrupt-edit-23', 23, b'ru', b'e ', short_name),
    ('footer-interrupt-edit-24', 24, b'ru', b'e ', short_name),
    ('footer-interrupt-edit-26', 26, b'ru', b'e ', short_name),
    ('footer-interrupt-read-30', 30, b'ru', b'r ', short_name),
    ('footer-interrupt-edit-40', 40, b'ru', b'e ', short_name),
    ('plain-edit-no-footer-space', 18, b'ru', b'e ', tiny_name),
    ('plain-write-no-footer-space', 18, b'ru', b'w! ', tiny_name),
    ('wrapped-write', 50, b'ru', b'w! ', long_name),
    ('wrapped-write-truncated', 40, b'ru', b'w! ', long_name),
    ('wrapped-write-without-ruler', 40, b'noru', b'w! ', long_name),
    ('wrapped-write-no-footer-space', 18, b'ru', b'w! ', long_name),
    ('wrapped-write-short-report', 80, b'noru', b'w! ' + b' ' * 83, tiny_name),
    ('wrapped-edit-expanded', 40, b'ru', b'e ' + b' ' * 41, short_name),
    ('wrapped-read-expanded', 40, b'ru', b'r ' + b' ' * 41, short_name),
    ('wrapped-write-expanded', 40, b'ru', b'w! ' + b' ' * 41, short_name),
]

# Recorded with the fixed Vim 8.2.3995.
fixed = json.loads(Path(__file__).with_name('file-report-width-native.json').read_text(encoding='utf-8'))
observations = []
with tempfile.TemporaryDirectory(prefix='rv-file-report-width-') as directory:
    cwd = Path(directory)
    for name in {short_name, tiny_name, long_name, wide_name}:
        (cwd / os.fsdecode(name)).write_bytes(body)
    for label, columns, options, command, filename in cases:
        argument = b'prefix-*.txt' if label.endswith('-expanded') else filename
        prelude = b':set ' + options + b'\r'
        if label.endswith('-command-line') or '-direct-' in label or '-search-' in label:
            prelude = b':set ttimeout ttimeoutlen=20\r' + prelude
        case = (label, body, prelude, b':' + command + argument + b'\r', False)
        ready = None
        if label.startswith(('wrapped-write', 'no-footer-space')) or label in {
            'one-footer-cell', 'two-footer-cells',
            'plain-edit-no-footer-space', 'plain-write-no-footer-space',
        }:
            ready = lambda screen: 'PressENTERortypecommandtocontinue' in ''.join(screen['rows']).replace(' ', '')
        elif command.startswith(b'w'):
            ready = lambda screen: 'written' in screen['rows'][-1]
        elif label == 'wrapped-wide':
            ready = lambda screen: screen['rows'][-1].endswith(f'{len(body)}B')
        elif label.startswith('footer-interrupt-'):
            if label == 'footer-interrupt-read-30':
                ready = lambda screen: screen['rows'][5] == 'last'
            else:
                ready = lambda screen: screen['rows'][-1].startswith(('<', '"', '...'))
        following = [b'\x0c']
        acknowledgement = b'\r'
        if label.endswith('-command-line'):
            if '-submit-' in label:
                following = [b':', b'normal j', b'\r']
            else:
                text = b'"' + b'x' * 20 if '-wrapped-' in label else b'se'
                following = [b':', text, b'\x1b', b'\x0c']
        elif label.endswith('-interrupt') and '-search-' not in label:
            following = [b'\x03', b'\r']
        elif label.startswith('footer-interrupt-'):
            following = [b'\x03', b'j', b'\x0c']
        elif '-direct-' in label:
            acknowledgement, following = {
                'ex': (b':', [b'se', b'\x1b', b':', b'\x1b', b'j']),
                'forward': (b'/', [b'next', b'\x1b', b'j']),
                'backward': (b'?', [b'last', b'\x1b', b'\x0c']),
                'submit': (b':', [b'2', b'\r', b'j']),
                'match': (b'/', [b'next', b'\r', b'\r', b'j']),
                'wrapsearch': (b'?', [b'last', b'\r', b'\r', b'j']),
                'miss': (b'/', [b'miss', b'\r', b'\r', b'j']),
                'error': (b':', [b'wrong', b'\r', b'\r', b'j']),
                'preview': (b'/', [b'next', b'\x1b', b'j']),
                'backspace': (b':', [b'\x08', b'j']),
                'interrupted': (b'/', [b'next', b'\x03', b'j']),
                'wrapped': (b':', [b'"' + b'a' * 30, b'\x1b', b'j']),
            }[label.rsplit('-', 1)[1]]
        elif '-search-' in label:
            following = {
                'cancel': [b'/', b'next', b'\x1b'],
                'match': [b'/', b'next', b'\r', b'\r'],
                'backward': [b'?', b'last', b'\r', b'\r'],
                'miss': [b'/', b'miss', b'\r', b'\r'],
                'suppressed-miss': [b'/', b'miss', b'\r', b'\r'],
                'suppressed-backward': [b'?', b'last', b'\r', b'\r'],
                'wrap': [b'/', b'x' * 18, b'x' * 20, b'x' * 22, b'x' * 20, b'\x1b'],
                'preview': [b'/', b'next', b'\x1b'],
                'longmatch': [b'/', b'\\m' * 40 + b'next', b'\r', b'\r'],
                'interrupt': [b'/', b'next', b'\x03', b'j'],
                'resize': [b'/', b'next', (24, 30), b'\x1b', b'j'],
            }[label.split('-search-', 1)[1]]
        results = []
        for side in (True, False):
            target = cwd / os.fsdecode(filename)
            if command.startswith(b'w'):
                target.write_bytes(b'previous content\n')
            results.append(report.observe(case, b'', side, following=following, cwd=cwd,
                                          initial_size=(24, columns), ready=ready,
                                          acknowledgement=acknowledgement))
            assert target.read_bytes() == body
        native, rust = results
        expected = body.replace(b'abcdef\n', b'abcdef\n' + body, 1) if command.startswith(b'r ') else body
        for side in (native, rust):
            assert bytes(side['source']) == body
            assert bytes(side['saved']) == expected
        fields = ('post', 'acknowledged', 'following', 'saved', 'source', 'exit', 'restored')
        differences = [key for key in fields if native[key] != rust[key]]
        observations.append({'label': label, 'native': native, 'rust': rust, 'differences': differences})
        output.write_text(json.dumps(observations, ensure_ascii=False))
        print(label, differences, flush=True)
        expected_state = fixed.pop(label)
        for editor, result in zip(('native', 'rust'), results, strict=True):
            snapshot = {field: result[field] for field in fields}
            assert snapshot == expected_state, ('fixed file-report width', label, editor, expected_state, snapshot)
assert len(observations) == len(cases) and not any(row['differences'] for row in observations)
assert not fixed, ('unused fixed observations', list(fixed))
