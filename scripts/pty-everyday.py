#!/usr/bin/env python3
"""Edit a Rust file in a real 80x24 terminal with the everyday vocabulary
(docs/everyday-vocabulary-plan.md), once in rust-vim and once in the
reference Vim, and compare the saved bytes and the screen at checkpoints:
the top line and cursor row after scrolling, and the Insert completion menu.

Usage: pty-everyday.py  (needs target/debug/rust-vim, the command-screen
example, and `vim` on PATH; RV_REFERENCE_VIM overrides the Vim binary)."""
import fcntl
import json
import os
from pathlib import Path
import pty
import select
import struct
import subprocess
import sys
import tempfile
import termios
import time

ROOT = Path(__file__).resolve().parent.parent
EDITOR = ROOT / 'target/debug/rust-vim'
DECODER = ROOT / 'target/debug/examples/command-screen'
VIM = os.environ.get('RV_REFERENCE_VIM', 'vim')

SOURCE = '''use std::collections::HashMap;

fn parse_config(input: &str) -> HashMap<String, String> {
    let mut values = HashMap::new();
    for line in input.lines() {
        if let Some((key, value)) = line.split_once('=') {
            values.insert(key.trim().to_string(), value.trim().to_string());
        }
    }
    values
}

fn main() {
    let config = parse_config("name = rust-vim\\nversion = 1");
    let retries = 3;
    let timeout_seconds = 30;
    println!("{:?} {} {}", config, retries, timeout_seconds);
}

''' + ''.join(f'// filler line {n}\n' for n in range(1, 61))

SETTINGS = 'set ai sw=4 sts=4 et nojoinspaces'

# (keys, checkpoint): a checkpoint records the screen after the keys.
STEPS = [
    ('gg', None),
    # Find, repeat find and change to a character.
    ('/fn main\r', None),
    ('jf(', None),
    ('ci"name = editor\x1b', None),
    # Ctrl-A on numbers, then repeat.
    ('j$F3\x01', None),
    ('j0f3\x0110\x18', None),
    # Jump to the matching brace and indent the block.
    ('k0f{%', None),
    ('>%', None),
    ('<%>>', None),
    # Open a line below with autoindent, delete a word with Ctrl-W, complete a word.
    ('/retries\r', None),
    ('oconfig retri\x17let attempts = retr\x0e', 'completion-one'),
    ('\x1b', None),
    ('olet total = val\x0e\x0e', 'completion-menu'),
    (' + attempts;\x1b', None),
    # Text objects and paragraph motions.
    ('gg}', None),
    ('j$di(', None),
    ('jyap}P', None),
    # Identifier search and word-end motions.
    ('gg/values\r*', None),
    ('geE', None),
    # Scrolling: page down, half page back, line scrolling, cursor at top.
    ('gg\x06', 'page-down'),
    ('\x06\x02', 'page-back'),
    ('\x05\x05\x19', 'scroll-lines'),
    ('40Gzt', 'z-top'),
    ('zz', 'z-middle'),
    ('L', 'screen-bottom'),
    # Replace mode, Visual operations and gv.
    ('ggjRUSE\x1b', None),
    ('j0vjJ', None),
    ('Vj>gv<', None),
    ('Gdap', None),
    ('ggdd', None),
    (':wq\r', None),
]


def run(command, path):
    master, slave = pty.openpty()
    fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
    child = subprocess.Popen(
        command + [str(path)], cwd=path.parent, stdin=slave, stdout=slave, stderr=slave,
        env={**os.environ, 'TERM': 'xterm-256color', 'LC_ALL': 'C.UTF-8'})
    os.close(slave)
    raw = bytearray()

    def settle(quiet=.35, limit=8):
        deadline = time.monotonic() + limit
        last = time.monotonic()
        while time.monotonic() < deadline:
            if select.select([master], [], [], .05)[0]:
                try:
                    chunk = os.read(master, 65536)
                except OSError:
                    return
                if not chunk:
                    return
                raw.extend(chunk)
                last = time.monotonic()
            elif time.monotonic() - last >= quiet:
                return

    def screen():
        state = json.loads(subprocess.check_output([DECODER, '--full'], input=bytes(raw), timeout=5))
        return {'lines': [''.join(row).rstrip() for row in state['grid']], 'cursor': state['cursor']}

    screens = {}
    settle(.6)
    for keys, checkpoint in STEPS:
        for c in keys:
            os.write(master, c.encode())
            time.sleep(.02)
        settle()
        if checkpoint:
            screens[checkpoint] = screen()
    child.wait(timeout=10)
    os.close(master)
    return screens, path.read_bytes()


def main():
    with tempfile.TemporaryDirectory(prefix='rv-everyday-') as directory:
        base = Path(directory)
        ours = base / 'ours' / 'main.rs'
        theirs = base / 'vim' / 'main.rs'
        for path in (ours, theirs):
            path.parent.mkdir()
            path.write_text(SOURCE)
        config = base / 'init.vim'
        config.write_text(SETTINGS + '\n')
        our_screens, our_bytes = run([str(EDITOR), '-u', str(config), '-i', 'NONE'], ours)
        vim_screens, vim_bytes = run(
            [VIM, '-u', 'NONE', '-N', '-i', 'NONE', '-n', '--cmd', 'set backspace=indent,eol,start',
             '--cmd', SETTINGS], theirs)
    failures = []
    if our_bytes != vim_bytes:
        failures.append(('saved bytes', vim_bytes.decode(), our_bytes.decode()))
    for name, vim_screen in vim_screens.items():
        ours_screen = our_screens[name]
        # Text rows only: the bottom row holds mode and message text that differs by design.
        if name.startswith('completion'):
            continue
        if ours_screen['lines'][:22] != vim_screen['lines'][:22] or ours_screen['cursor'] != vim_screen['cursor']:
            failures.append((name, vim_screen, ours_screen))
    # The completion menu: with more than one match rust-vim shows the
    # candidates on the rows below the cursor, starting near the word.
    menu = our_screens['completion-menu']
    row = menu['cursor'][1]
    rows = menu['lines'][row + 1:row + 3]
    if not (len(rows) == 2 and ' values ' in rows[0] + ' ' and ' value ' in rows[1] + ' '):
        failures.append(('completion menu not shown', vim_screens['completion-menu'], menu))
    vim_rows = vim_screens['completion-menu']['lines'][row + 1:row + 3]
    if [r.strip() for r in rows] != [r.strip() for r in vim_rows]:
        failures.append(('completion menu items differ from Vim', vim_rows, rows))
    single = our_screens['completion-one']
    after = single['lines'][single['cursor'][1] + 1]
    vim_after = vim_screens['completion-one']['lines'][single['cursor'][1] + 1]
    if after != vim_after:
        failures.append(('menu shown for a single match', vim_after, after))
    if len(our_bytes) < len(SOURCE) // 2:
        failures.append(('the session lost most of the file', len(SOURCE), len(our_bytes)))
    for name, expected, actual in failures:
        print(f'MISMATCH {name}\n  vim:      {expected}\n  rust-vim: {actual}')
    print(f'{len(failures)} mismatches; {len(vim_screens)} screens and {len(our_bytes)} saved bytes compared')
    sys.exit(1 if failures else 0)


if __name__ == '__main__':
    main()
