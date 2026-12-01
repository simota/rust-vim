#!/usr/bin/env python3
"""Compare rust-vim's errorformat parser with Vim's :cgetfile and getqflist()
(docs/quickfix-plan.md, criterion 1). Usage: differential-errorformat.py [-v]

Each case writes an error file (and the files and directories it mentions)
into a fresh directory, parses it in both editors from that directory and
compares every entry: file name, line, end line, column, end column,
virtual-column flag, pattern, module, number, type, text and validity, or
the error number when the format is rejected."""
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DRIVER = os.environ.get('RV_ERRORFORMAT_DRIVER', os.path.join(ROOT, 'target/debug/examples/errorformat-driver'))
VIM = os.environ.get('RV_REFERENCE_VIM') or shutil.which('vim')

DEFAULT_EFM = None  # filled from Vim's own default
GREP_FORMAT = '%f:%l:%m,%f:%l%m,%f  %l%m'

VIM_SCRIPT = r'''
let s:case = json_decode(join(readfile(%(case)s), "\n"))
execute 'cd ' . fnameescape(s:case.directory)
if has_key(s:case, 'efm')
  let &efm = s:case.efm
endif
let s:error = ''
try
  cgetfile errors.txt
catch
  let s:error = matchstr(v:exception, 'E\d\+')
endtry
let s:items = []
for s:e in getqflist()
  let s:e.filename = s:e.bufnr ? fnamemodify(bufname(s:e.bufnr), ':p') : ''
  call add(s:items, s:e)
endfor
call writefile([json_encode({'error': s:error, 'items': s:items})], %(out)s)
qa!
'''


def gcc_output():
    return ('In file included from main.c:3:\n'
            'util.h:4:5: error: unknown type name ‘sizet’\n'
            '    4 | int f(sizet n);\n'
            '      |       ^~~~~\n'
            'main.c: In function ‘main’:\n'
            'main.c:10:12: warning: unused variable ‘x’ [-Wunused-variable]\n'
            '   10 |     int x;\n'
            'main.c:12: undefined reference to `g\'\n'
            'collect2: error: ld returned 1 exit status\n'
            'make: *** [Makefile:2: all] Error 1\n')


RUSTC = ('error[E0308]: mismatched types\n'
         ' --> src/main.rs:2:18\n'
         '  |\n'
         '2 |     let x: u8 = "s";\n'
         '  |            --   ^^^ expected `u8`, found `&str`\n'
         '\n'
         'warning: unused variable: `y`\n'
         ' --> src/lib.rs:7:9\n'
         '  |\n'
         '7 |     let y = 1;\n'
         '\n'
         'error: aborting due to 1 previous error\n')

RUST_EFM = ('%-G,%-Gerror: aborting %.%#,%-Gerror: Could not compile %.%#,'
            '%Eerror: %m,%Eerror[E%n]: %m,%Wwarning: %m,%Inote: %m,%C %#--> %f:%l:%c,%-C%.%#')

MAKE_DIRS = ('make: Entering directory \'%(root)s/lib\'\n'
             'util.c:3: error: bad\n'
             'make[1]: Entering directory \'%(root)s/lib/sub\'\n'
             'deep.c:4:2: error: deeper\n'
             'util.c:5: error: from lib via guess\n'
             'make[1]: Leaving directory \'%(root)s/lib/sub\'\n'
             'util.c:6: error: back in lib\n'
             'make: Leaving directory \'%(root)s/lib\'\n'
             'top.c:1: error: top level\n')


def cases():
    out = []

    def add(efm, text, files=(), dirs=(), default=False):
        out.append(dict(efm=None if default else efm, text=text, files=list(files), dirs=list(dirs)))

    files = ['a.c', 'b.c', 'main.c', 'util.h', 'src/main.rs', 'src/lib.rs', 'lib/util.c',
             'lib/sub/deep.c', 'top.c', 'x y.txt', 'dir:with/colon.c', '日本語.txt']
    dirs = ['lib/sub', 'src', 'dir:with']
    # The default errorformat on gcc, grep, make and miscellaneous lines.
    defaults = [gcc_output(), 'a.c:3:5: error: bad\nb.c:10: warning: meh\n', 'a.c(12): msg\n',
                '"a.c", line 4: syntax\n', '"a.c", line 4.7: error x\n', 'a.c|3| quickfix style\n',
                'random text\n\nmore\n', 'x y.txt:2:file with space\n', '日本語.txt:1:2:テキスト\n',
                'a.c:1:2:3: odd\n', 'dir:with/colon.c:5: colon in path\n', MAKE_DIRS,
                'Making all in lib\nutil.c:2: in lib\n', 'gmake[2]: *** [x.c:3: y] Error 1\n',
                'a.c:7: (Each undeclared identifier is reported only once\n',
                '  from a.c:3,\n', 'a.c:3:5: windows\r\n', '﻿a.c:1: bom\n', 'a.c:0: zero line\n',
                'a.c:99999999999: huge\n', 'A.C:3: upper\n']
    for text in defaults:
        add(None, text, files, dirs, default=True)
    # grepformat on grep -n style output.
    for text in ['a.c:3:int main\nb.c:10:    return 0;\n', 'a.c:3:has:colons:inside\n',
                 'x y.txt:1:space name\n', '日本語.txt:2:日本\n', 'a.c:3\n', 'a.c  4 two spaces\n',
                 'Binary file a.out matches\n', 'a.c:3:\n', 'dir:with/colon.c:9:x\n', 'no match\n']:
        add(GREP_FORMAT, text, files, dirs)
    # Single conversions.
    singles = [
        ('%f:%l:%c:%m', ['a.c:3:5:msg', 'a.c:3:x:msg', 'a.c:3::m', ':3:5:m', 'a.c:3:5:']),
        ('%f(%l) : %m', ['a.c(3) : msg', 'a.c(3): msg', 'A.C(3) : X']),
        ('%f|%l col %c| %m', ['a.c|3 col 4| msg', 'a.c|3| msg']),
        ('%f:%l:%v:%m', ['a.c:3:9:tab col', 'a.c:3:1:x']),
        ('%f:%l:%p^', ['a.c:3:    ^', 'a.c:3:\t^', 'a.c:3:--.^', 'a.c:3:^', 'a.c:3: \t ^']),
        ('%f:%l: %t%*[^:]: %m', ['a.c:3: error: x', 'a.c:3: Warning: y', 'a.c:3: note: z', 'a.c:3: info: i',
                                 'a.c:3: xyz: q', 'a.c:3: 1: w']),
        ('%f:%l: %trror %n: %m', ['a.c:3: error 42: bad', 'a.c:3: Error 7: x', 'a.c:3: error x: y']),
        ('%f:%l: %t%n %m', ['a.c:1: w12 hmm', 'a.c:1: E0 x', 'a.c:1: n3 y']),
        ('%f:%s', ['a.c:int main', 'a.c:a.b*c', 'a.c:x\\y', 'a.c:']),
        ('%o:%l:%m', ['mod:3:x', 'Some::Mod:5:y']),
        ('%f:%l-%e:%c-%k:%m', ['a.c:3-5:2-4:range', 'a.c:3-:2-4:x']),
        ('%f:%l:%m%>', ['a.c:3:msg']),
        ('%f %l %m', ['a.c 3 msg', 'a.c 3', 'x y.txt 2 hi']),
        ('%f:%l%%%m', ['a.c:3%msg', 'a.c:3msg']),
        ('%*\\d %f:%l:%m', ['12 a.c:3:m', 'x a.c:3:m']),
        ('%*[a-z]: %f:%l:%m', ['cc: a.c:3:m', 'CC: a.c:3:m', '12: a.c:3:m']),
        ('%f\\, line %l: %m', ['a.c, line 3: m']),
        ('%f.%l.%m', ['a.c.3.m', 'abc.3.m']),
        ('[%f] %l %m', ['[a.c] 3 m', 'a.c 3 m']),
        ('%f:%l:%m$', ['a.c:3:m$', 'a.c:3:m']),
        ('%f~%l~%m', ['a.c~3~m']),
        ('%f:%l: %#warning %m', ['a.c:3:   warning x', 'a.c:3: warning y', 'a.c:3:warning z']),
        ('%f:%l:%c%.%#', ['a.c:3:4 trailing', 'a.c:3:4']),
        ('%\\s%#%f:%l:%m', ['   a.c:3:m', 'a.c:3:m']),
        ('%f:%l:%m,%f:%m', ['a.c:3:m', 'a.c:only', 'a.c']),
        ('%m', ['anything', '']),
        ('%f', ['a.c', 'missing.c']),
        ('%l', ['3', 'x']),
        ('%f%*\\s%l%*\\s%m', ['a.c  3   m', 'a.c\t3\tm']),
        ('%f\\%%l', ['a.c%3']),
    ]
    for efm, lines in singles:
        for line in lines:
            add(efm, line + '\n', files, dirs)
        add(efm, '\n'.join(lines) + '\n', files, dirs)
    # %- and %+ prefixes and %G.
    for efm in ['%-Gnoise%.%#,%f:%l:%m', '%+Gkeep%.%#,%f:%l:%m', '%-G%.%#warning%.%#,%f:%l:%m',
                '%f:%l:%m,%-G%.%#', '%+Ecustom %m,%f:%l:%m', '%-Eskip %m,%C%m,%f:%l:%m',
                '%+G%.%#', '%-G,%f:%l:%m']:
        add(efm, 'noise line\nkeep this\na.c:3:warning w\nb.c:4:error e\ncustom thing\nskip x\n  cont\n\n'
                 'a.c:5:m\n', files, dirs)
    # Multi-line formats.
    multis = [
        ('%E%f:%l: error,%C  %m,%Z', 'a.c:3: error\n  first\n  second\n\nb.c:4: error\n  x\n\n'),
        ('%W%f:%l: warning,%C%m,%Z--', 'a.c:3: warning\nline one\nline two\n--\na.c:9: x\n'),
        ('%A%f:%l:%m,%C%\\s%m,%Z%m', 'a.c:3:start\n cont\nend\nb.c:1:alone\n'),
        ('%Eerror %n,%C%f:%l:%c,%Z%m', 'error 5\na.c:3:4\nthe message\nerror 6\nb.c:1:1\nmsg2\n'),
        ('%Eerror,%C%f:%l,%C%m,%Z', 'error\nb.c:7\ntext a\ntext b\n\n'),
        ('%I%f:%l: info %m,%N%f:%l: note %m,%C%m', 'a.c:1: info i\nmore\na.c:2: note n\nmore2\n'),
        ('%C%m,%f:%l:%m', 'stray continuation\na.c:3:m\nnext\n'),
        ('%-E%f:%l: hidden,%C%m,%Z,%f:%l:%m', 'a.c:3: hidden\ncont\n\nb.c:4:shown\n'),
        ('%E%f:%l: %t%*[^:]: %m,%C%m,%Z', 'a.c:3: Warning: w\nmore\n\n'),
        (RUST_EFM, RUSTC),
        ('%E%f:%l:%c: error: %m,%C%m,%Z', 'a.c:3:4: error: x\n\ta\n\tb\n\n'),
        ('%E%f:%l: error,%C  %m,%Z,%E%f:%l: second,%C%m', 'a.c:3: error\nnot two spaces\n\n'),
    ]
    for efm, text in multis:
        add(efm, text, files, dirs)
    # Directory and file stacks.
    for efm in [None, '%DEntering %f,%XLeaving %f,%f:%l:%m', '%D%*\\a[%*\\d]: Entering directory %*[`\']%f\','
                '%X%*\\a[%*\\d]: Leaving directory %*[`\']%f\',%D%*\\a: Entering directory %*[`\']%f\','
                '%X%*\\a: Leaving directory %*[`\']%f\',%f:%l:%c: %m,%f:%l: %m']:
        add(efm, MAKE_DIRS, files, dirs, default=efm is None)
    add('%DEntering %f,%XLeaving %f,%f:%l:%m',
        'Entering lib\nutil.c:1:a\nEntering sub\ndeep.c:2:b\nLeaving sub\nutil.c:3:c\nLeaving lib\n'
        'Entering src\nmain.rs:1:d\nEntering nowhere\nmain.rs:2:e\nLeaving nowhere\n', files, dirs)
    add('%DEntering %f,%f:%l:%m', 'Entering\na.c:1:x\n', files, dirs)
    add('%DEntering %f,%f:%l:%m', 'Entering lib\nmissing.c:1:x\nutil.c:2:y\n', files, dirs)
    for efm in ['%P[%f],%Q[end],%l:%m', '%P%f,%Q,%l:%c:%m', '%O%f,%l:%m', '%P%f:%r,%l:%m', '%O%f%r,%l:%m']:
        add(efm, '[a.c]\n3:msg one\n4:5:msg two\n[end]\n7:after\nb.c\n2:3:m\n\n9:x\nmissing.c\n1:y\n'
                 'a.c:1:tail\n', files, dirs)
    # Invalid formats.
    for efm in ['%f:%l:%f', '%l:%l', '%Dx%l', '%Px%c', '%r %m', '%*[abc', '%*d', '%Y%m', '%f%y', '',
                ',', ' %f:%l:%m', '%f:%l:%m,', '%', '%\\', '%-', '%+X%f', '%Ox%m']:
        add(efm, 'a.c:3:m\n[a.c]\n', files, dirs)
    # Case: the matching always ignores case.
    add('%f: ERROR %l %m', 'a.c: error 3 x\na.c: Error 4 y\n', files, dirs)
    add('%f:%l:%m', 'A.C:3:upper\n', files, dirs)
    # Many files and long lines.
    add('%f:%l:%c:%m', ''.join('a.c:%d:%d:%s\n' % (i, i % 7, 'x' * (i * 13)) for i in range(1, 60)), files, dirs)
    add('%f:%l:%m', '', files, dirs)
    add('%f:%l:%m', 'a.c:3:m', files, dirs)
    add('%f:%l:%m', '\n\n\n', files, dirs)
    add('%f:%l:%m', 'a.c:3:with\ttab\n', files, dirs)
    add('%f:%l:%m', '~/a.c:3:home\n$HOME/a.c:4:env\n', files, dirs)
    add('%f:%l:%m', '/abs/path.c:3:absolute\n', files, dirs)
    add('%f:%l:%m', './a.c:3:dot\n../a.c:4:up\n', files, dirs)
    # Outputs of real tools with the formats their compiler plugins use.
    python = ('Traceback (most recent call last):\n  File "a.c", line 3, in <module>\n    main()\n'
              '  File "b.c", line 10, in main\n    raise ValueError("x")\nValueError: x\n')
    tools = [
        ('%C %.%#,%A  File "%f"\\, line %l%.%#,%Z%[%^ ]%\\@=%m', python),
        ('%f(%l\\,%c): %trror TS%n: %m,%f(%l\\,%c): %tarning TS%n: %m',
         'a.c(3,5): error TS2304: Cannot find name.\nb.c(1,1): warning TS6133: unused.\nother\n'),
        ('%f:%l:%c: %m', 'a.c:3:5: undefined: x\n# pkg\nb.c:10:2: syntax error\n'),
        ('%f:%l:%c: %t%*[^:]: %m', 'a.c:3:5: error: e\na.c:4:1: warning: w\na.c:5:2: note: n\n'),
        ('%E%f:%l:%c: error: %m,%W%f:%l:%c: warning: %m,%-C%.%#,%-G%.%#', gcc_output()),
        ('%f:%l:%c: %m,%-G%\\s%#%\\d%# |%.%#,%-G%.%#', gcc_output()),
        ('%f|%l| %m,%f|%l col %c| %m,%f|| %m', 'a.c|3| x\nb.c|4 col 2| y\nmain.c|| z\n|| w\n'),
        ('%f:%l:%c:%t:%m', 'a.c:1:2:E:e\na.c:1:2:W:w\na.c:1:2:x:x\na.c:1:2:\t:tab\n'),
        ('%f:%l: %m%>,%C%m', 'a.c:3: first\n  more\n'),
        ('%>%f:%l:%m,%-G%.%#', 'a.c:3:m\njunk\n'),
    ]
    # Real cargo 1.97 output for a type error in src/main.rs.
    cargo_short = ("src/main.rs:2:17: error[E0308]: mismatched types: expected `u8`, found `&str`\n"
                   "error: could not compile `scratch` (bin \"scratch\") due to 1 previous error\n")
    cargo_long = ("   Compiling scratch v0.1.0 (/home/user/scratch-crate)\nerror[E0308]: mismatched types\n"
                  " --> src/main.rs:2:17\n  |\n2 |     let x: u8 = \"s\";\n"
                  "  |            --   ^^^ expected `u8`, found `&str`\n  |            |\n"
                  "  |            expected due to this\n\n"
                  "For more information about this error, try `rustc --explain E0308`.\n"
                  "error: could not compile `scratch` (bin \"scratch\") due to 1 previous error\n")
    tools += [(None, cargo_short), (None, cargo_long), (RUST_EFM, cargo_long), (RUST_EFM, cargo_short)]
    for efm, text in tools:
        add(efm, text, files, dirs, default=efm is None)
    # Order matters: Vim takes the first format that matches.
    pool = ['%f:%l:%c:%m', '%f:%l:%m', '%f(%l):%m', '%-G%.%#warn%.%#', '%+G%.%#', '%f|%l| %m',
            '%E%f:%l:%c: error: %m', '%Z', '%C%m', '%m', '%f %l', '%Dmake: Entering %f']
    mixed = ('a.c:3:5: error: e\nb.c:4: warn here\nmain.c(9): paren\ntop.c|2| bar\n\nmake: Entering lib\n'
             'util.c 7\n  continued\nplain\n')
    for first in pool:
        for second in pool:
            if first != second:
                add(first + ',' + second, mixed, files, dirs)
    return out


def prepare(case, root):
    for name in case['dirs']:
        os.makedirs(os.path.join(root, name), exist_ok=True)
    for name in case['files']:
        path = os.path.join(root, name)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, 'w') as handle:
            handle.write('x\n')
    text = case['text'].replace('%(root)s', root)
    with open(os.path.join(root, 'errors.txt'), 'w', newline='') as handle:
        handle.write(text)
    return text


def vim(case, root, home):
    spec = dict(directory=root)
    if case['efm'] is not None:
        spec['efm'] = case['efm']
    case_path, out_path, script = (os.path.join(home, n) for n in ('case.json', 'out.json', 'run.vim'))
    with open(case_path, 'w') as handle:
        json.dump(spec, handle)
    with open(script, 'w') as handle:
        handle.write(VIM_SCRIPT % dict(case=json.dumps(case_path), out=json.dumps(out_path)))
    subprocess.run([VIM, '-u', 'NONE', '-N', '-es', '-i', 'NONE', '-n', '-S', script],
                   env={**os.environ, 'HOME': home}, stdin=subprocess.DEVNULL,
                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=30)
    with open(out_path) as handle:
        result = json.load(handle)
    if result['error']:
        return dict(error=result['error'])
    keys = ['filename', 'module', 'lnum', 'end_lnum', 'col', 'end_col', 'vcol', 'pattern', 'nr', 'type',
            'text', 'valid']
    return [{key: item[key] for key in keys} for item in result['items']]


def normalize(entries, root):
    if isinstance(entries, dict):
        found = re.match(r'E\d+', entries['error'])
        return dict(error=found.group(0) if found else 'silent')
    result = []
    for entry in entries:
        entry = dict(entry)
        if entry['filename']:
            entry['filename'] = os.path.normpath(os.path.join(root, entry['filename'])).rstrip('/')
        result.append(entry)
    return result


def run(index_case):
    index, case = index_case
    with tempfile.TemporaryDirectory(prefix='rv-efm-') as directory:
        root = os.path.realpath(os.path.join(directory, 'work'))
        home = os.path.join(directory, 'home')
        os.makedirs(root)
        os.makedirs(home)
        text = prepare(case, root)
        expected = normalize(vim(case, root, home), root)
        efm = case['efm'] if case['efm'] is not None else DEFAULT_EFM
        old_home = os.environ.get('HOME')
        actual = subprocess.run([DRIVER], input=json.dumps([dict(efm=efm, text=text, directory=root)]),
                                capture_output=True, text=True, env={**os.environ, 'HOME': home}, check=True)
        actual = normalize(json.loads(actual.stdout)[0], root)
        if isinstance(expected, list):
            for entry in expected:
                entry['filename'] = entry['filename'].replace(home, '$HOME')
        if isinstance(actual, list):
            for entry in actual:
                entry['filename'] = entry['filename'].replace(home, '$HOME')
        del old_home
        return index, case, expected, actual


def main():
    global DEFAULT_EFM
    DEFAULT_EFM = subprocess.run(
        [VIM, '-u', 'NONE', '-N', '-es', '-i', 'NONE', '-c', 'call writefile([&efm], "/dev/stdout")', '-c', 'qa!'],
        capture_output=True, text=True, stdin=subprocess.DEVNULL).stdout.rstrip('\n')
    verbose = '-v' in sys.argv
    all_cases = cases()
    failures = 0
    with ThreadPoolExecutor(max_workers=os.cpu_count() or 4) as pool:
        for index, case, expected, actual in pool.map(run, enumerate(all_cases)):
            if expected != actual:
                failures += 1
                if verbose or failures <= 10:
                    print('MISMATCH case %d efm=%r text=%r' % (index, case['efm'], case['text'][:200]))
                    print('  vim:     ', json.dumps(expected, ensure_ascii=False)[:1500])
                    print('  rust-vim:', json.dumps(actual, ensure_ascii=False)[:1500])
    print('%d of %d errorformat cases match Vim' % (len(all_cases) - failures, len(all_cases)))
    sys.exit(1 if failures else 0)


if __name__ == '__main__':
    main()
