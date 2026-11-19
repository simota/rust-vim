#!/usr/bin/env python3
"""同期:sを本文・cursor・全register/mark・保存byteで固定Vimへ照合する。"""
import json
import re
import shutil
import subprocess
import tempfile
from pathlib import Path
from differential import vim_state

vim = shutil.which('vim')
version = subprocess.check_output([vim, '--version'], text=True)
assert version.startswith('VIM - Vi IMproved 8.2 ')
marks = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789[]^.\'`"<>'
cases = []
for initial, atom in [('ab ab\n  ab\nend', 'ab'), ('日本 日本\n  日本\n末', '日本')]:
    for replacement in ['X', '&', '[&]', r'\0', r'\1', r'\9', r'\r', r'\n', r'\t', r'\b', r'\&\~\\', r'\q']:
        for flags in ['', 'g']:
            cases.append((initial, f':%s/\\({atom}\\)/{replacement}/{flags}\r'))
    for keys in [f':s/{atom}/X/\r', f':s/{atom}/X/g\ru', f':%s/{atom}/X/g\ru\x12',
                 f'G$ma:1s/{atom}/X/\r', f'G$ma:2s/{atom}/X/\ru',
                 f':1,2s/{atom}/X/ 2\r', f':s/{atom}/X/ | s\r',
                 f':s/{atom}/X/ | 2s//Y/\r', f':s/\\({atom}\\)/[\\1]/ | 2s/\\({atom}\\)/~!/\r',
                 f':2s/{atom}/X\r', f':s#{atom}#X#g\r', f':s!{atom}!X!\r',
                 f':s/{atom}/X/gg\r', f':s/{atom}/X/n\r', f':s/NONE/X/e\r']:
        cases.append((initial, keys))
for initial in ['ab', 'a\u0301b', '日本', '', 'a a']:
    for pattern in [r'\zs', '^', '$', 'a*', 'x*', r'.\{-}']:
        cases.append((initial, ':s/' + pattern + '/X/g\r'))
cases += [('FOO Foo foo', ':set ic scs | s/foo/X/g\r'),
          ('FOO Foo foo', ':s/foo/X/gi\r'), ('FOO Foo foo', ':set ic | s/foo/X/gI\r'),
          ('abc', r':s/[a/]/X/g' + '\r'), ('a/b', r':s/a\/b/X/' + '\r'),
          ('a b', ':s/a/~X/ | s/b/~Y/\r')]

# Retain every original case; append field and history boundary witnesses.
for count in range(1, 10):
    text = 'abcdefghi'[:count]
    pattern = ''.join(r'\(' + c + r'\)' for c in text)
    replacement = ''.join('\\' + str(n) for n in range(count, 0, -1))
    cases.append((text, ':s/' + pattern + '/' + replacement + '/\r'))
cases += [('a', ':s/a/  \r'), ('a', ':s/a/ \r'),
          ('a/b|c', ':s/[a/|]/X/g | s/c/Y/\r'),
          ('FOO Foo foo', r':s/foo\C/X/gi' + '\r'),
          ('FOO Foo foo', r':s/foo\c/X/gI' + '\r'),
          ('aa', r':s/\(a\)/[\1]/ | s/a/~!/ | s' + '\r'),
          ('a b', ':s/NONE/X/e | s/b/~/\r'),
          ('a a\n  a\nend', 'G$ma:%s/a/XX/g\ru\x12'),
          ('a a\n  a\nend', 'G$ma:%s/a/\\r/g\ru\x12'),
          ('abc', ':s/a/x\\=/\r')]


# Saved flags and raw fields survive independently of regex execution.
for flags in ['g', 'gg', 'e', 'ge', 'n', 'gn', 'gi', 'gI', 'g#', 'gl', 'gp', 'gcc', 'gnc']:
    for inherited in ['&', '&g', '&gg']:
        cases.append(('A a a\n  a A\nend', ':%s/a/X/' + flags + '\r:%s/[aX]/Y/' + inherited + '\r'))
for tail in ['BAD', '0', 'g BAD', 'g 0', 'e BAD', 'gi BAD']:
    cases.append(('a a a b b', ':s/a/X/\r:s/b/Y/' + tail + '\r:s\r'))
    cases.append(('a a a b b', ':s/a/X/\r:s/b/Y/' + tail + '\r:s//Z/&\r'))
for keys in [':s/a/X/\r/b\r:s r\r', ':s/a/X/\r/b\r:s r\r/a\r:s\r',
             ':s/a/X/g\r/b\r:s r\r', ':s/a/X/\r/b\r:s r\ru\x12',
             ':s/a/X/\r:s/X/Y/&r\r', ':s/a/X/g\r:s//Y/&gg\r']:
    cases.append(('a b a b\n  a b', keys))


for tail in ['e 0', 'ge 0', 'gne 0', 'ei 0']:
    cases.append(('a a a b b', ':s/a/X/\r:s/b/Y/' + tail + '\r:s\r'))
    cases.append(('a a a b b', ':s/a/X/\r:s/b/Y/' + tail + '\r:s//Z/&\r'))


for tail in ['s | s', 's|s', 's | set nu', 's|set nu', 's | s | set nu', 's|s|set nu']:
    cases.append(('a a a', ':s/a/X/e 0 | ' + tail + '\r'))

# Multiline traversal, reported ranges, virtual EOF, captures and undo metadata.
for initial, pattern in [('a\nb\nc', r'\n'), ('a\nb\nb', r'a\nb\|b'),
                         ('a\nb\nc', r'a\nb'), ('a\nb\nc', r'a\n\zsb'),
                         ('a\nb\nc', r'a\ze\nb'), ('a\nb\nc', r'\_[ab]\+'),
                         ('a\nb\nc', r'\_.*')]:
    for span, flags in [('%', ''), ('%', 'g'), ('1', 'g'), ('%', 'n'), ('%', 'gn')]:
        command = ':' + span + 's/' + pattern + '/X/' + flags + '\r'
        for suffix in ['', 'u', 'u\x12']:
            cases.append((initial, 'G$ma' + command + suffix))
for initial in ['a', 'a\nb', '']:
    for replacement in [',', r'\r', '&', r'[\0]']:
        cases.append((initial, ':%s/\\n/' + replacement + '/g\r'))

for pattern in [r'\(日\)\n\(本\)', r'\n\zs', r'\n\ze', r'a\|b\nc', r'\_s*', r'\_.*\zs']:
    for replacement in ['X', r'\r', r'[\1&\2]']:
        for flags in ['', 'g']:
            initial = '日\n本\na b\nc'
            cases.append((initial, 'G$ma:%s/' + pattern + '/' + replacement + '/' + flags + '\r'))

for pattern in [r'a\nb\nc', r'a\n\zsb', r'a\ze\nb', r'\_.\+']:
    for replacement in ['X', r'\rY']:
        for suffix in ['', 'u', 'u\x12']:
            cases.append(('a\nb\nc\ntail',
                          'ggma mAjmbmBjmc mCvgg\x1b:%s/' + pattern + '/' + replacement + '/g\r' + suffix))

for initial in ['a\nb\nc', '日\n本\n末', '\na\n', '']:
    for span in ['%', '1']:
        for flags in ['', 'g', 'p', 'l', '#', 'g ', 'gg', '&']:
            for suffix in ['', 'u', 'u\x12']:
                cases.append((initial, 'G$ma:' + span + 's/\\n//' + flags + '\r' + suffix))
for command in [r's/a/X/g | %s/\n//', r's/a/X/n | %s/\n//g',
                r's/a/X/g | %s/\n// | s/b/~/', r's/a/X/ | %s/\n// | s',
                r's/a/X/g | %s/\n//g | s/b/Y/&', r's/a/X/g | %s/\n//g  | s/b/Y/&']:
    cases.append(('a a\nb b\nc', ':' + command + '\r'))

for initial in ['a\nbb\nlongword', 'abc\n\n', ' \n日本\n  tail']:
    for span in ['%', '1', '$']:
        for suffix in ['', 'u', 'u\x12']:
            cases.append((initial, 'G$ma:' + span + 's/\\n//g\r' + suffix))

for tail in ['|set ic', '"note', ' "note', 'g|set ic', 'g"note', 'g "note',
             'g"note|s/a/Q/', '"note|s/a/Q/']:
    for suffix in ['', 'u', 'u\x12']:
        cases.append(('a\nb\nc', 'G$ma:%s/\\n//' + tail + '\r' + suffix))

for initial in ['longword\nb', 'longword\n日']:
    cases.append((initial, 'gg$ma:$s/\\n//g\r'))

controls = [r'\u', r'\l', r'\U', r'\L', r'\u\L', r'\l\U', r'\U\l', r'\L\u',
            r'\u\U', r'\l\L', r'\U\e', r'\L\E', r'\u\9', r'\U\9', r'\u\1', r'\l\0']
for initial in ['aBz', 'ßıſΐﬃİK𐐨', 'İKΣẞ', 'α\u0345', 'a\u0345\u0345', '\u0345a',
                'a\\b', 'a\rb', 'a\tb']:
    literal = initial.replace('\\', r'\\').replace('\r', r'\r').replace('\t', r'\t')
    for control in controls:
        for replacement in [control + literal, control + '&']:
            cases.append((initial, ':s/\\(.*\\)/' + replacement + '/\r'))
for initial in ['a\nb', '\na', 'a\n', '\n']:
    for control in controls[:8]:
        cases.append((initial, ':%s/\\(\\_.*\\)/' + control + '&/\r'))
for suffix in ['', 'u', 'u\x12']:
    cases.append(('a b', r':s/a/\Uab/ | s/b/~/ | s' + '\r' + suffix))

# Every fixed mapping, intervening scalar and range boundary uses Native as oracle.
table_source = Path('crates/rv-engine/src/substitute/case_data.rs').read_text()
for name, control in [('UPPER', r'\U'), ('LOWER', r'\L')]:
    body = re.search(name + r':.*?= &\[(.*?)\];', table_source, re.S).group(1)
    codes = set()
    for first, last, step, offset in re.findall(r'\(0x([0-9a-f]+), 0x([0-9a-f]+), (\d+), (-?\d+)\)', body):
        codes.update(range(int(first, 16) - 1, int(last, 16) + 2))
    initial = ''.join(chr(code) for code in sorted(codes) if 0 <= code <= 0x10ffff and not 0xd800 <= code <= 0xdfff)
    cases.append((initial, ':s/.*/' + control + '&/\r'))

cases += [('x', r':s/x/\U\é/' + '\r'), ('x', r':s/x/\L\α/' + '\r'),
          ('x', r':s/x/\é/' + '\r'), ('x', ':s/x/\\U\\α\u0345/\r'),
          ('\\a', r':s/.*/\u&/' + '\r'), ('\ra', r':s/.*/\u&/' + '\r')]

for initial, command in [
    ('a? a', r's?a\??[&]?'),
    ('a a?', r's?\va\??[&]?'),
    ('a? a', r's?\Va\??[&]?'),
    ('? a', r's?[a\?]?\?&?'),
    ('a a?', r's/a\?/[&]/'),
    ('a? a\na a?', r'1s?a\??[&]? | 2s'),
    ('aa? bb', r's?a\??[&]? | s/b/~?/'),
    ('a b', r's?a\??[&]?e'),
]:
    for suffix in ['', 'u', 'u\x12']:
        cases.append((initial, ':' + command + '\r' + suffix))

failures = []
observations = []
for index, (initial, keys) in enumerate(cases):
    with tempfile.TemporaryDirectory(prefix='rust-vim-substitute-') as directory:
        root = Path(directory)
        native = vim_state(initial, keys, root, observed_registers='.:/%#', observed_marks=marks)
        source = root / 'vim-input'
        native_file = source.read_bytes()
        source.write_text(initial + ('\n' if initial else ''))
        (root / 'keys').write_text(keys)
        rust = json.loads(subprocess.check_output(['target/debug/examples/ex-driver', str(source), str(root / 'keys')], text=True, timeout=10))
        result = {'case': index, 'initial': initial, 'keys': keys, 'vim': native, 'rust': rust,
                  'native_file': list(native_file), 'rust_file': list(source.read_bytes())}
        observations.append(result)
        if native != rust or native_file != source.read_bytes():
            failures.append(result)
        if index % 20 == 0:
            print(f'substitute {index}/{len(cases)}, failures {len(failures)}', flush=True)
Path('target/substitute-differential.json').write_text(json.dumps({'vim_version': version, 'vim_executable': vim, 'cases': cases, 'observed': len(cases), 'observations': observations, 'failures': failures}, ensure_ascii=False, indent=2))
assert not failures, failures[:1]
print(f'Substitute: {len(cases)} complete states and unchanged file bytes matched Vim 8.2')
