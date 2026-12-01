#!/usr/bin/env python3
"""A real editing session with the quickfix list (docs/quickfix-plan.md,
criterion 5): rename a variable used in three files by stepping through
:grep matches, then fix the errors a :make step reports in two files until
it reports nothing, saving as it goes. Runs rust-vim and Vim with the same
keys in an 80x24 terminal and compares every screen and the saved files.
Usage: pty-quickfix-session.py [-v]"""
import importlib.util
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location('pty_quickfix', HERE / 'pty-quickfix.py')
qf = importlib.util.module_from_spec(spec)
spec.loader.exec_module(qf)

qf.PROJECT.clear()
qf.PROJECT.update({
    'a.c': '#include "c.h"\n\nint total = 0;\n\nvoid add(int n)\n{\n    total += n;\n    BAD;\n}\n',
    'b.c': '#include "c.h"\n\nint report(void)\n{\n    return total;\n}\n',
    'c.c': '#include "c.h"\n\nvoid reset(void)\n{\n    total = 0; BAD;\n}\n\nint unrelated_totals;\n',
    'c.h': 'extern int total;\n',
    # The "compiler": every line with BAD is an error, in file:line: form.
    'Makefile': 'all:\n\t@! grep -n "BAD" a.c b.c c.c | sed "s/$$/ <- error: bad statement/"\n',
})

CR, E = qf.CR, qf.E
cmd = qf.cmd
STEPS = [
    cmd('grep -w total *.c *.h'), CR,
    # Rename every match, saving before moving to another file.
    cmd('s/\\<total\\>/sum/g'), cmd('update'), cmd('cnext'),
    cmd('s/\\<total\\>/sum/g'), cmd('update'), cmd('cnext'),
    cmd('s/\\<total\\>/sum/g'), cmd('update'), cmd('cnext'),
    cmd('s/\\<total\\>/sum/g'), cmd('update'), cmd('cnext'),
    cmd('s/\\<total\\>/sum/g'), cmd('update'), cmd('cnext'),
    cmd('clist'), CR,
    # Build, fix what it reports, build again.
    cmd('make'), CR,
    'dd', cmd('update'), cmd('cnext'),
    'f;lD', cmd('update'), cmd('copen'), cmd('wincmd p'),
    cmd('make'), CR,
    cmd('cclose'),
]


def main():
    verbose = '-v' in sys.argv
    vim = qf.run('session', STEPS, True)
    rust = qf.run('session', STEPS, False)
    problems = [at for at, (e, a) in enumerate(zip(vim['steps'], rust['steps'])) if e != a]
    if len(vim['steps']) != len(rust['steps']):
        problems.append('steps')
    if vim['files'] != rust['files']:
        problems.append('files')
    for at in problems:
        if at in ('steps', 'files'):
            continue
        e, a = vim['steps'][at], rust['steps'][at]
        print('step', at, repr(e['keys']), 'cursor vim', e['cursor'], 'rust-vim', a['cursor'])
        if verbose:
            for row, (el, al) in enumerate(zip(e['lines'], a['lines'])):
                if el != al:
                    print('   %2d vim     |%s|' % (row, el))
                    print('   %2d rust-vim|%s|' % (row, al))
    if 'files' in problems:
        for name in sorted(set(vim['files']) | set(rust['files'])):
            if vim['files'].get(name) != rust['files'].get(name):
                print('file', name, repr(vim['files'].get(name)), repr(rust['files'].get(name)))
    saved = {name: rust['files'][name] for name in ('a.c', 'b.c', 'c.c', 'c.h')}
    renamed = all('total' not in saved[name].replace('unrelated_totals', '') for name in saved)
    fixed = all('BAD' not in text for text in saved.values())
    print('steps compared: %d, mismatching: %d; files equal: %s; renamed: %s; errors fixed: %s'
          % (len(vim['steps']), len([p for p in problems if p not in ('steps', 'files')]),
             'files' not in problems, renamed, fixed))
    sys.exit(0 if not problems and renamed and fixed else 1)


if __name__ == '__main__':
    main()
