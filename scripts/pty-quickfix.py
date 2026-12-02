#!/usr/bin/env python3
"""Compare quickfix commands with Vim in a real 80x24 terminal
(docs/quickfix-plan.md, criteria 2-5). Usage: pty-quickfix.py [-v] [case ...]

Every case starts both editors on a fresh copy of the same small project,
sends the same keys step by step and compares the whole screen text and the
cursor after each step, then the saved files. Temporary file names of
:make/:grep differ between the editors and are masked."""
import errno
import fcntl
import json
import os
from pathlib import Path
import pty
import re
import select
import shutil
import struct
import subprocess
import sys
import tempfile
import termios
import time

ROOT = Path(__file__).resolve().parents[1]
DECODER = ROOT / 'target/debug/examples/command-screen'
RUST_VIM = Path(os.environ.get('RV_BINARY', ROOT / 'target/debug/rust-vim'))
VIM = os.environ.get('RV_REFERENCE_VIM') or shutil.which('vim')
TEMP = re.compile(r'/tmp/[^\s/]+/\d+')

PROJECT = {
    'a.c': 'int main(void)\n{\n    int value = 1;\n    return value;\n}\n',
    'b.c': 'static int helper;\nint value_b = 2;\nvoid f(void) { value_b++; }\n',
    'c.h': 'extern int value;\n',
    'err': 'a.c:3: first\njunk line\na.c:4:12: second\nb.c:2: warning: third\nb.c:9: beyond\n'
           'missing.c:1: nofile\na.c:1:1: back to a\n',
    'positions': 'a.c:2:1: first\na.c:3:5: value\na.c:3:9: name\na.c:4:5: return\n',
    'long': 'a.c:2: ' + 'a very long message that keeps going ' * 4 + 'end\n',
    'none': 'junk\nmore junk\n',
    'Makefile': 'all:\n\t@echo "a.c:3:9: error: wrong value"\n\t@echo "b.c:2: warning: unused"\n'
                '\t@false\nclean:\n\t@echo nothing to do\nargs:\n\t@echo "c.h:1: from args $(X)"\n',
}

# Options from a configuration file (criterion 6).
CONFIG = ('set makeprg=make\\ args\\ X=from-config\n'
          'set errorformat=%f:%l:\\ from\\ args\\ %m\n'
          'set grepformat=%f:%l:%m grepprg=grep\\ -n\\ $*\\ /dev/null shellpipe=2>&1\\|\\ tee\n')

E = '\x1b'
CR = '\r'


def cmd(text):
    return ':' + text + CR


def nav(*commands):
    return [cmd('cfile err')] + [cmd(c) for c in commands]


CASES = {}
CASES['detached-list'] = [cmd('cgetfile err | copen'), '\x17T', cmd('cc 4'),
                          cmd('close | cclose'), cmd('copen')]
# Navigation through a list read with :cfile.
for name, commands in {
    'cfile': [],
    'cnext': ['cnext'],
    'cnext-x2': ['cnext', 'cnext'],
    'cnext-to-other-file': ['cnext', 'cnext'],
    'cnext-past-end': ['clast', 'cnext'],
    'cnext-count': ['cnext 3'],
    'count-cnext': ['2cnext'],
    'cnext-count-past-end': ['cnext 99'],
    'cprevious': ['clast', 'cprevious'],
    'cNext': ['clast', 'cNext'],
    'cprevious-at-start': ['cprevious'],
    'cc-invalid-entry': ['cc 2'],
    'cc-number': ['cc 4'],
    'cc-too-big': ['cc 99'],
    'cc-zero': ['cc 0'],
    'count-cc': ['5cc'],
    'cc-current': ['cnext', 'cc'],
    'cfirst': ['clast', 'cfirst'],
    'crewind-count': ['crewind 3'],
    'clast': ['clast'],
    'clast-count': ['clast 4'],
    'cnfile': ['cnfile'],
    'cnfile-x2': ['cnfile', 'cnfile'],
    'cpfile': ['clast', 'cpfile'],
    'cNfile': ['clast', 'cNfile'],
    'missing-file': ['cc 6'],
    'abbreviations': ['cn', 'cp', 'cla', 'cr'],
    'clist': ['clist'],
    'clist-bang': ['clist!'],
    'clist-range': ['clist 2,4'],
    'clist-negative': ['clist -2,'],
    'clist-plus': ['cnext', 'clist +2'],
    'clist-current': ['cnext', 'cnext', 'clist'],
}.items():
    CASES['nav-' + name] = nav(*commands)
CASES['nav-from-cursor'] = [
    cmd('cfile positions'), 'G', cmd('cabo'), cmd('caf'), cmd('2cbe'), cmd('caf'), 'rX', cmd('update'),
    cmd('2cbel'), cmd('cbelow'), cmd('cc'), cmd('copen'),
]
CASES['batch-entries'] = nav('silent 1,3cdo s/value/score/ge | update')
CASES['grep-batch'] = [cmd('grep value *.c'), CR, cmd('silent cdo s/value/score/ge | update')]
CASES['vimgrep-batch'] = [cmd(r'vimgrep /\<value\>/j *.[ch] | copen'), CR,
                         cmd('silent cdo s/value/score/ge | update')]
CASES['vimgrep-add'] = [cmd('vimgrep /helper/j *.c'), cmd('vimgrepadd /value/gj c.h'),
                       cmd('copen'), 'j' + CR]
CASES['vimgrep-unsaved'] = ['ggiuncommitted ' + E + cmd('vimgrep /uncommitted/j % | copen')]
CASES['vimgrep-jump'] = [cmd('vimgrep /helper/ *.c'), cmd('copen')]
CASES['batch-files'] = nav('silent 1,2cfdo %s/value/score/ge | update')
CASES['filter-batch'] = nav('Cfilter /third/', 'silent cdo s/value/score/ge | update',
                            'colder', 'cc 1')
CASES['filter-review'] = [
    cmd('cfile err'), cmd('cc 4'), cmd('Cfilter /a\\.c/'), cmd('clast'),
    cmd('Cfilter! /second/'), cmd('cfirst'), 'rX', cmd('update'),
    cmd('colder'), cmd('colder'), cmd('cc'),
]
CASES['filter-last-search'] = [
    cmd('cfile positions'), '/value' + CR, cmd('Cfilter //'), cmd('cc'),
    cmd('Cfilter! /value/'), cmd('cn'), cmd('colder'), cmd('cc'),
]
CASES['nav-ctrl-o'] = nav('cnext', 'cnext') + ['\x0f', '\x0f']
CASES['nav-then-edit'] = nav('cnext') + ['x', cmd('cnext')]
CASES['bar-continuation'] = [cmd('cfile err | cnext')]
CASES['cgetfile'] = [cmd('cgetfile err'), cmd('cc')]
CASES['cgetfile-clist'] = [cmd('cgetfile err'), cmd('clist')]
CASES['cfile-no-valid'] = [cmd('cfile none'), cmd('cnext')]
CASES['cfile-missing'] = [cmd('cfile nonexist')]
CASES['empty-list'] = [cmd('cnext')]
CASES['empty-clist'] = [cmd('clist')]
CASES['long-message'] = [cmd('cfile long')]
CASES['cbuffer'] = [cmd('edit err'), cmd('cbuffer')]
CASES['cgetbuffer-range'] = [cmd('edit err'), cmd('3,4cgetbuffer'), cmd('clist')]
# Unsaved changes.
CASES['modified-refused'] = [cmd('cfile err'), 'x', cmd('cc 4')]
CASES['modified-same-file'] = [cmd('cfile err'), 'x', cmd('cnext')]
CASES['modified-forced'] = [cmd('cfile err'), 'x', cmd('cc! 4'), cmd('cc 1')]
CASES['modified-hidden'] = [cmd('set hidden'), cmd('cfile err'), 'x', cmd('cc 4'), cmd('cc 1')]
CASES['modified-autowrite'] = [cmd('set autowrite'), cmd('cfile err'), 'x', cmd('cc 4')]
# :make
CASES['make'] = [cmd('make'), CR]
CASES['make-bang'] = [cmd('make!'), CR, cmd('clist')]
CASES['make-args'] = [cmd('make args X=1'), CR]
CASES['make-clean'] = [cmd('make clean'), CR, CR, cmd('cnext')]
CASES['makeprg-dollar'] = [cmd('set makeprg=make\\ $*\\ X=2'), cmd('make args'), CR]
CASES['makeprg-percent'] = [cmd('set makeprg=echo\\ %:3:\\ in\\ the\\ current\\ file'), cmd('make'), CR]
CASES['make-then-cnext'] = [cmd('make'), CR, cmd('cnext'), cmd('clist')]
CASES['make-autowrite'] = [cmd('set autowrite'), 'x', cmd('make'), CR, CR]
CASES['make-errorformat'] = [cmd('set efm=%f:%l:%c:\\ %t%*[^:]:\\ %m,%f:%l:\\ %t%*[^:]:\\ %m'), cmd('make'), CR,
                             cmd('cnext')]
# :grep
CASES['grep'] = [cmd('grep value *.c'), CR]
CASES['grep-bang'] = [cmd('grep! value *.c'), CR, cmd('clist')]
CASES['grep-percent'] = [cmd('grep value %'), CR]
CASES['grep-no-match'] = [cmd('grep nothing_like_this *.c'), CR, cmd('cnext')]
CASES['make-success'] = [cmd('set makeprg=true'), cmd('make'), CR, cmd('cnext')]
CASES['make-quiet-output'] = [cmd('set makeprg=echo\\ Nothing\\ to\\ be\\ done'), cmd('make'), CR, CR, cmd('clist')]
CASES['grep-cnext'] = [cmd('grep value *.c *.h'), CR, cmd('cnext'), cmd('cnext'), cmd('cnext')]
CASES['grepprg'] = [cmd('set grepprg=grep\\ -rn\\ $*\\ .'), cmd('grep helper'), CR]
# Quickfix window.
CASES['copen'] = [cmd('cgetfile err'), cmd('copen')]
CASES['copen-empty'] = [cmd('copen')]
CASES['copen-enter'] = [cmd('cgetfile err'), cmd('copen'), '2j' + CR]
CASES['copen-enter-invalid'] = [cmd('cgetfile err'), cmd('copen'), 'j' + CR]
CASES['copen-enter-other-file'] = [cmd('cgetfile err'), cmd('copen'), '3j' + CR]
CASES['copen-cnext'] = [cmd('cgetfile err'), cmd('copen'), cmd('wincmd k'), cmd('cnext'), cmd('cnext')]
CASES['copen-cnext-inside'] = [cmd('cgetfile err'), cmd('copen'), cmd('cnext')]
CASES['copen-height'] = [cmd('cgetfile err'), cmd('copen 3')]
CASES['copen-again'] = [cmd('cgetfile err'), cmd('copen'), cmd('wincmd k'), cmd('copen')]
CASES['copen-reopen'] = [cmd('cfile err'), cmd('copen'), cmd('cclose'), cmd('copen 4')]
CASES['cclose'] = [cmd('cgetfile err'), cmd('copen'), cmd('cclose')]
CASES['cwindow-open'] = [cmd('cgetfile err'), cmd('cwindow')]
CASES['cwindow-none'] = [cmd('cgetfile none'), cmd('cwindow')]
CASES['cwindow-close'] = [cmd('cgetfile err'), cmd('copen'), cmd('cgetfile none'), cmd('cwindow')]
CASES['copen-new-list'] = [cmd('cgetfile err'), cmd('copen'), cmd('wincmd k'), cmd('cfile long')]
CASES['copen-modify'] = [cmd('cgetfile err'), cmd('copen'), 'x']
CASES['copen-quit'] = [cmd('cgetfile err'), cmd('copen'), cmd('q')]
CASES['make-copen'] = [cmd('make'), CR, cmd('copen')]
CASES['history-restore'] = nav('cn', 'cgetfile none', 'col', 'cc', 'cnew', '1chi')
CASES['history-list'] = nav('cgetfile none', 'chi') + [CR]
CASES['history-window'] = nav('cn', 'copen 3', 'cgetfile none', 'col') + [CR]
CASES['history-grep-make'] = [cmd('grep! value a.c'), CR, cmd('make!'), CR, cmd('col'), cmd('cc')]
CASES['append-file'] = nav('cc 4', 'caddfile err', 'clast')
CASES['append-buffer'] = [cmd(c) for c in ('edit err', '1,2cgetbuffer', '4,5cad', 'clast')]
CASES['append-grep'] = nav('cc 4', 'grepadd! value a.c') + [CR, cmd('clast')]
CASES['append-grep-jump'] = [cmd('cgetfile err'), cmd('edit b.c'), cmd('grepa value %'), CR]
CASES['append-bottom'] = nav('copen 3', 'wincmd k', 'caddf err', 'cbo', 'cc')
CASES['append-window'] = nav('cc 4', 'copen 3', 'wincmd k', 'caddf err', 'clast') + ['A fixed' + E, cmd('write')]
CASES['grep-cwindow'] = [cmd('grep value *.c'), CR, cmd('cwindow'), 'j' + CR]
CASES['config-options'] = [cmd('set makeprg? errorformat? grepformat? grepprg? shellpipe?'), CR, cmd('make'), CR]
CASES['set-default'] = [cmd('set makeprg=foo efm=%m'), cmd('set makeprg& efm&'), cmd('set makeprg? efm?'), CR]
CASES['setlocal-makeprg'] = [cmd('setlocal makeprg=make\\ clean'), cmd('make'), CR, CR, cmd('setlocal makeprg?'),
                             cmd('setglobal makeprg?'), cmd('edit b.c'), cmd('make'), CR]
CASES['grep-bar'] = [cmd('grep value a.c | clist'), CR]
CASES['make-bar'] = [cmd('make | clist'), CR]
CASES['make-bar-error'] = [cmd('make | cnext 0'), CR]


def run(case, steps, native):
    with tempfile.TemporaryDirectory(prefix='rv-qf-') as directory:
        root = Path(directory) / 'project'
        root.mkdir()
        for name, text in PROJECT.items():
            (root / name).write_text(text)
        master, slave = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
        config = 'init.vim' if case.startswith('config-') else 'NONE'
        if config != 'NONE':
            (root / config).write_text(CONFIG)
        arguments = ([VIM, '-N', '-u', config, '-n', '-i', 'NONE'] if native
                     else [RUST_VIM, '-u', config, '-i', 'NONE'])
        if native and case.startswith('filter-'):
            arguments += ['-c', 'packadd cfilter']
        child = subprocess.Popen(
            [*arguments, 'a.c'], cwd=root, stdin=slave, stdout=slave, stderr=slave,
            env={**os.environ, 'TERM': 'xterm-256color', 'HOME': directory, 'LC_ALL': 'C.UTF-8',
                 'SHELL': '/bin/sh'},
        )
        raw = bytearray()

        def settle(minimum=0.25, quiet=0.8, limit=10):
            start = last = time.monotonic()
            while time.monotonic() - start < limit:
                if select.select([master], [], [], 0.05)[0]:
                    try:
                        raw.extend(os.read(master, 65536))
                        last = time.monotonic()
                    except OSError as error:
                        if error.errno != errno.EIO:
                            raise
                        break
                elif time.monotonic() - last > quiet and time.monotonic() - start > minimum:
                    break

        def screen():
            state = json.loads(subprocess.check_output([DECODER, '--full'], input=bytes(raw), timeout=5))
            lines = [TEMP.sub('<tmp>', ''.join(row)).rstrip() for row in state['grid']]
            return dict(lines=lines, cursor=state['cursor'])

        observed = []
        try:
            settle(0.5)
            for keys in steps:
                os.write(master, keys.encode())
                settle()
                observed.append(dict(keys=keys, **screen()))
            os.write(master, (E + ':qa!' + CR).encode())
            settle(0.2)
            child.wait(timeout=10)
            files = {name: (root / name).read_text() for name in sorted(os.listdir(root))
                     if (root / name).is_file()}
            return dict(steps=observed, files=files)
        finally:
            if child.poll() is None:
                child.kill()
                child.wait()
            os.close(master)
            os.close(slave)


def main():
    verbose = '-v' in sys.argv
    selected = [name for name in sys.argv[1:] if not name.startswith('-')]
    failures = 0
    total = 0
    for case, steps in CASES.items():
        if selected and case not in selected:
            continue
        total += 1
        vim = run(case, steps, True)
        rust = run(case, steps, False)
        problems = []
        for at, (expected, actual) in enumerate(zip(vim['steps'], rust['steps'])):
            if expected != actual:
                problems.append(at)
        if vim['files'] != rust['files']:
            problems.append('files')
        if problems:
            failures += 1
            print('MISMATCH', case, problems)
            if verbose:
                for at in [p for p in problems if p != 'files']:
                    e, a = vim['steps'][at], rust['steps'][at]
                    print('  step', at, repr(e['keys']), 'cursor vim', e['cursor'], 'rust-vim', a['cursor'])
                    for row, (el, al) in enumerate(zip(e['lines'], a['lines'])):
                        if el != al:
                            print('   %2d vim     |%s|' % (row, el))
                            print('   %2d rust-vim|%s|' % (row, al))
                if 'files' in problems:
                    for name in vim['files']:
                        if vim['files'][name] != rust['files'].get(name):
                            print('   file', name, repr(vim['files'][name]), repr(rust['files'].get(name)))
        else:
            print('ok', case, flush=True)
    print('%d of %d quickfix terminal cases match Vim' % (total - failures, total))
    sys.exit(1 if failures else 0)


if __name__ == '__main__':
    main()
