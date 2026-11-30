#!/usr/bin/env python3
"""Check the LSP feedback loop against a real rust-analyzer in a PTY.

Requires `target/debug/rust-vim` built with the `lsp` feature, the
`command-screen` example, and `rust-analyzer` on PATH (or RV_RUST_ANALYZER).
Checks: diagnostics are drawn and listed, follow inserted lines, can be
stepped through, definitions open other files and Ctrl-O returns, and fixing
the error and saving clears them.
"""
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
EDITOR = ROOT / 'target/debug/rust-vim'
DECODER = ROOT / 'target/debug/examples/command-screen'
SERVER = os.environ.get('RV_RUST_ANALYZER') or shutil.which('rust-analyzer')
# rust-analyzer runs `cargo check` before publishing compiler diagnostics.
DEADLINE = float(os.environ.get('RV_LSP_DEADLINE', '120'))

# Leading cells of `"日本"` on its row; wide characters' continuation
# cells carry no attributes in the decoder.
STRING_CELLS = (18, 19, 21, 23)
MAIN = 'mod util;\n\nfn main() {\n    let _x: u32 = "日本";\n    util::helper();\n}\n'
UTIL = '// helpers\npub fn helper() {}\n'


def main():
    if not SERVER:
        sys.exit('rust-analyzer is required (set RV_RUST_ANALYZER)')
    with tempfile.TemporaryDirectory(prefix='rv-lsp-') as directory:
        root = Path(directory)
        (root / 'src').mkdir()
        (root / 'Cargo.toml').write_text(
            '[package]\nname = "probe"\nversion = "0.1.0"\nedition = "2021"\n')
        (root / 'src/main.rs').write_text(MAIN)
        (root / 'src/util.rs').write_text(UTIL)
        master, slave = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
        original = termios.tcgetattr(slave)
        child = subprocess.Popen(
            [EDITOR, '-u', 'NONE', '-i', 'NONE', 'src/main.rs'],
            cwd=root, stdin=slave, stdout=slave, stderr=slave,
            env={**os.environ, 'TERM': 'xterm-256color', 'LC_ALL': 'C.UTF-8',
                 'RUST_VIM_LSP_SERVER': SERVER},
        )
        raw = bytearray()
        stage = 'startup'

        def receive():
            if select.select([master], [], [], .05)[0]:
                try:
                    raw.extend(os.read(master, 65536))
                except OSError as error:
                    if error.errno != errno.EIO or child.poll() is None:
                        raise

        def screen(*cells):
            arguments = [DECODER, '--full', '--underline', *(f'--cell={r},{c}' for r, c in cells)]
            state = json.loads(subprocess.check_output(arguments, input=bytes(raw), timeout=5))
            state['lines'] = [''.join(row) for row in state['grid']]
            return state

        def underlined(row, columns):
            state = screen(*((row, column) for column in columns))
            return all(cell['underline'] for cell in state['cells'])

        def await_screen(predicate, timeout=10):
            deadline = time.monotonic() + timeout
            while time.monotonic() < deadline and child.poll() is None:
                receive()
                if predicate():
                    for _ in range(3):
                        receive()
                    return screen()
            state = screen()
            raise AssertionError((stage, state['lines'], state['cursor']))

        def keys(text, name=None):
            nonlocal stage
            stage = name or text
            os.write(master, text.encode())

        def footer(prefix):
            return lambda: screen()['lines'][23].startswith(prefix)

        try:
            await_screen(lambda: screen()['lines'][0].startswith('mod util;'))
            # Row 3 is `    let _x: u32 = "日本";`; the string occupies cells 18..24.
            stage = 'diagnostic highlight'
            await_screen(lambda: underlined(3, STRING_CELLS), DEADLINE)
            assert not underlined(3, range(4, 7)), 'unrelated text is underlined'
            print('ok: diagnostic range is highlighted')

            keys(':lspdiagnostics\r')
            listed = await_screen(lambda: any(
                line.startswith('4:19 error: ') for line in screen()['lines']))
            assert any('expected' in line and 'u32' in line for line in listed['lines']), listed['lines']
            print('ok: :lspdiagnostics lists line 4 column 19')
            keys('\r', 'dismiss list')
            await_screen(lambda: screen()['lines'][0].startswith('mod util;'))

            keys('ggO// one\r// two\x1b', 'insert two lines above')
            await_screen(lambda: screen()['lines'][5].startswith('    let _x'))
            stage = 'highlight follows inserted lines'
            await_screen(lambda: underlined(5, STRING_CELLS) and not underlined(3, STRING_CELLS))
            # rust-analyzer re-sends the `cargo check` result, still positioned
            # for the file on disk, under the new version. It must stay put.
            settle = time.monotonic() + 8
            while time.monotonic() < settle:
                receive()
            assert underlined(5, STRING_CELLS) and not underlined(3, STRING_CELLS)
            print('ok: highlight moved with the text and stayed there')

            keys('gg:lspdiagnext\r')
            stepped = await_screen(lambda: screen()['cursor'][1] == 5
                                   and '(1/' in screen()['lines'][23])
            first = stepped['cursor'][0]
            keys(':lspdiagprev\r')
            await_screen(lambda: re.match(r'\((\d+)/\1\) ', screen()['lines'][23])
                         and screen()['cursor'][1] == 5)
            print(f'ok: :lspdiagnext moved to row 5 column {first}; :lspdiagprev wrapped')

            keys('7G010l', 'cursor on helper')
            await_screen(lambda: screen()['cursor'] == [10, 6])
            keys(':lspdefinition\r', 'definition from a modified buffer')
            await_screen(footer('E37: No write since last change'))
            assert screen()['cursor'] == [10, 6]
            print('ok: leaving a modified buffer without hidden is refused with E37')
            keys(':set hidden\r:lspdefinition\r')
            target = await_screen(lambda: screen()['lines'][0].startswith('// helpers')
                                  and screen()['cursor'] == [7, 1])
            assert target['lines'][1].startswith('pub fn helper() {}'), target['lines']
            print('ok: :lspdefinition opened util.rs at helper')
            keys('\x0f', 'Ctrl-O')
            await_screen(lambda: screen()['lines'][0].startswith('// one')
                         and screen()['cursor'] == [10, 6])
            print('ok: Ctrl-O returned to the call site')

            keys('6G018lc4l1\x1b:w\r', 'fix the error and save')
            await_screen(lambda: screen()['lines'][5].startswith('    let _x: u32 = 1;'))
            stage = 'diagnostics cleared after save'
            deadline = time.monotonic() + DEADLINE
            while True:
                keys(':lspdiagnostics\r', stage)
                try:
                    await_screen(footer('LSP: 診断はありません'), 3)
                    break
                except AssertionError:
                    if time.monotonic() > deadline:
                        raise
                    keys('\r', stage)
                    time.sleep(1)
            assert not underlined(5, STRING_CELLS) and not underlined(5, (12, 13, 14))
            print('ok: fixing and saving cleared the diagnostics')

            keys(':q\r', 'quit')
            assert child.wait(timeout=10) == 0
            assert termios.tcgetattr(slave) == original
            assert (root / 'src/main.rs').read_text() == (
                '// one\n// two\n' + MAIN.replace('"日本"', '1'))
        finally:
            if child.poll() is None:
                child.kill()
                child.wait()
            os.close(master)
            os.close(slave)


if __name__ == '__main__':
    main()
