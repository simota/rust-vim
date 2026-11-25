#!/usr/bin/env python3
"""起動設定内の確認置換を、同じ回答＋EnterでNative/Main比較する。"""
import fcntl
import hashlib
import json
import os
from pathlib import Path
import pty
import re
import select
import signal
import shutil
import struct
import subprocess
import termios
import tempfile
import time

ROOT = Path(__file__).resolve().parents[1]
VIM = shutil.which('vim')
VERSION = subprocess.check_output([VIM, '--version'], text=True)
assert VERSION.startswith('VIM - Vi IMproved 8.2 ')
BINARY = str(Path(os.environ.get('RV_BIN', ROOT / 'target/debug/rust-vim')).resolve())
SCREEN = str(ROOT / 'target/debug/examples/command-wrap-screen')
OUTPUT = Path(os.environ.get('RV_STARTUP_CONFIRM_OBSERVATIONS', ROOT / 'target/startup-confirm-pty.json'))
OUTPUT.parent.mkdir(parents=True, exist_ok=True)
CLOCK = OUTPUT.with_name(OUTPUT.stem + '-clock.so')
subprocess.run(['cc', '-Wall', '-Wextra', '-Werror', '-shared', '-fPIC', str(ROOT / 'scripts/support/startup-wall-clock.c'), '-ldl', '-o', str(CLOCK)], check=True)
READ_GATE = OUTPUT.with_name(OUTPUT.stem + '-read-gate.so')
subprocess.run(['cc', '-Wall', '-Wextra', '-Werror', '-shared', '-fPIC', str(ROOT / 'scripts/support/pause-startup-read.c'), '-ldl', '-o', str(READ_GATE)], check=True)
subprocess.run(['python3', '-c', 'import time; assert time.time() == 1000; before = time.monotonic(); time.sleep(.02); assert time.monotonic() - before >= .02'], env={**os.environ, 'LD_PRELOAD': str(CLOCK)}, check=True)
TEXT = b'abc\nnext\nlast\nend\n'
CASES = [(key, b's/^/Z/c\n', key.encode(), TEXT if key in ['n', 'q'] else b'Z\nnext\nlast\nend\n') for key in ['y', 'n', 'q', 'a', 'l']]
CASES += [
    ('undo', b's/^/Z/c\nnormal! u\n', b'y', b'\nnext\nlast\nend\n'),
    ('split', br's/^/Z\rY/c' + b'\n', b'y', b'Z\nY\nnext\nlast\nend\n'),
    ('split-undo', br's/^/Z\rY/c' + b'\nnormal! u\n', b'y', TEXT),
]
CASES.append(('io-first', b'edit! @SOURCE@\ns/^/Z/c\n', b'y', b'Zabc\nnext\nlast\nend\n'))
CASES.append(('generated-first', b'normal! iX\ns/^/Z/c\n', b'y', b'ZX\nnext\nlast\nend\n'))
CASES.append(('signal-question', b's/^/Z/c\nset ic\n', b'', TEXT))
CASES.append(('signal-question-tail', b's/^/Z/c\nnormal! iBAD\n', b'', TEXT))
CASES.append(('signal-question-byte', b's/^/Z/c\nnormal! iBAD\n', b'', TEXT))

def claim_terminal():
    os.setsid()
    fcntl.ioctl(0, termios.TIOCSCTTY, 0)

CASES.append(('signal-question-command', b's/^/Z/c\nnormal! iBAD\n', b'', b'Qabc\nnext\nlast\nend\n'))
CASES.append(('signal-question-command-unicode', b's/^/Z/c\nnormal! iBAD\n', b'', '界abc\nnext\nlast\nend\n'.encode()))
CASES += [
    ('replacement-wide', 's/^/界/c\n'.encode(), b'y', '界\nnext\nlast\nend\n'.encode()),
    ('replacement-combining', 's/^/é/c\n'.encode(), b'y', 'é\nnext\nlast\nend\n'.encode()),
    ('replacement-ambiguous', 's/^/Ω/c\n'.encode(), b'y', 'Ω\nnext\nlast\nend\n'.encode()),
    ('replacement-ambiguous-double', 'set ambw=double\ns/^/Ω/c\n'.encode(), b'y', 'Ω\nnext\nlast\nend\n'.encode()),
]
for label, replacement in [('lam-alef', 'لا'), ('beh-triple', 'ببب'), ('persian', 'پچژکگی')]:
    CASES.append(('replacement-arabic-' + label, ('s/^/' + replacement + '/c\n').encode(),
                  b'y', (replacement + '\nnext\nlast\nend\n').encode()))
CASES.append(('replacement-wrap', b's/^/' + b'X'*60 + b'/c\n', b'y', b'X'*60 + b'\nnext\nlast\nend\n'))
for label, prefix, replacement in [
    ('replacement-wrap-wide', '', '界'*30),
    ('replacement-wrap-combining', '', 'é'*60),
    ('replacement-wrap-ambiguous', '', 'Ω'*60),
    ('replacement-wrap-ambiguous-double', 'set ambw=double\n', 'Ω'*60),
]:
    CASES.append((label, (prefix+'s/^/'+replacement+'/c\n').encode(), b'y', (replacement+'\nnext\nlast\nend\n').encode()))
for label, replacement in [('io-long-question', 'X'*60), ('io-long-question-wide', '界'*30)]:
    CASES.append((label, ('edit! @SOURCE@\ns/^/'+replacement+'/c\n').encode(), b'y', (replacement+'abc\nnext\nlast\nend\n').encode()))
CASES += [
    ('io-tab-question', b'edit! @SOURCE@\nnormal! i\tX\ns/^/Z/c\n', b'y', b'Z\tXabc\nnext\nlast\nend\n'),
    ('io-number-question', b'edit! @SOURCE@\nset nu\ns/^/Z/c\n', b'y', b'Zabc\nnext\nlast\nend\n'),
    ('io-tab-number-question', b'edit! @SOURCE@\nnormal! i\tX\nset nu\ns/^/Z/c\n', b'y', b'Z\tXabc\nnext\nlast\nend\n'),
]
for label, inserted in [('io-leading-space', ' X'), ('io-space-gap-six', 'X'+' '*6+'Y'), ('io-space-gap-seven', 'X'+' '*7+'Y')]:
    CASES.append((label, ('edit! @SOURCE@\nnormal! i'+inserted+'\n1s/^/Z/c\n').encode(), b'y', ('Z'+inserted+'abc\nnext\nlast\nend\n').encode()))
for spaces in [4, 5]:
    CASES.append(('io-next-row-spaces-'+str(spaces), ('edit! @SOURCE@\nnormal! j0i'+' '*spaces+'X\n1s/^/Z/c\n').encode(), b'y', ('Zabc\n'+' '*spaces+'Xnext\nlast\nend\n').encode()))
for spaces in [4, 5]:
    replacement = 'X'*60
    CASES.append(('io-long-next-row-spaces-'+str(spaces), ('edit! @SOURCE@\nnormal! j0i'+' '*spaces+'X\n1s/^/'+replacement+'/c\n').encode(), b'y', (replacement+'abc\n'+' '*spaces+'Xnext\nlast\nend\n').encode()))
assert len(CASES) == 39
RAW_FILE_UNITS = [('ascii',b'A'),('ff',bytes.fromhex('ff')),('surrogate',bytes.fromhex('eda080')),('above',bytes.fromhex('f4908080')),('five',bytes.fromhex('f888808080')),('six',bytes.fromhex('fdbfbfbfbfbf')),('arabic','بلا'.encode())]
RAW_FILE_NAMES = { 'filename-'+name+'-'+str(io_first): unit for name,unit in RAW_FILE_UNITS for io_first in [False,True] }
CASES += [('filename-'+name+'-'+str(io_first), (b'edit! $RAW_REPORT_SOURCE\n' if io_first else b'')+b's/^/Z/c\n', b'y', (b'Zabc' if io_first else b'Z')+b'\nnext\nlast\nend\n') for name,unit in RAW_FILE_UNITS for io_first in [False,True]]
LONG_PRINT = b'Z' * 1025
PRINT_CONFIRMATIONS = {
    'print-confirm-short': (b's/^/Z/cp\n', b'y', b'Z', 0, b'Z'),
    'print-confirm-long': (b's/^/' + LONG_PRINT + b'/cp\n', b'y', LONG_PRINT, 1024, b'Z'),
    'print-confirm-next-line': (b's/^/' + LONG_PRINT + b'/c\np\n', b'y', LONG_PRINT, 1024, b'Z'),
    'print-confirm-bar': (b's/^/' + LONG_PRINT + b'/c | p\n', b'y', LONG_PRINT, 1024, b'Z'),
    'print-confirm-cancel': (b's/^/' + LONG_PRINT + b'/cp\n', b'n', b'abc', 0, b''),
}
CASES += [(label, config, answer, first + b'\nnext\nlast\nend\n')
          for label, (config, answer, first, _, _) in PRINT_CONFIRMATIONS.items()]
PRINT_BEFORE_CONFIRMATION = {
    'short-print-before-confirm': (b'Z', b'\n', 80, 0, b'Z'),
    'full-print-before-confirm': (b'Z' * 1024, b'\n', 80, 0, b'Z' * 1024),
    'long-print-before-confirm': (LONG_PRINT, b'\n', 80, 1024, b'Z'),
    'narrow-print-before-confirm': (LONG_PRINT, b'\n', 40, 1024, b'Z'),
    'huge-print-before-confirm': (b'Z' * 2049, b'\n', 80, 2048, b'Z'),
    'multiple-prints-before-confirm': (LONG_PRINT, b'\n2p\n', 80, 1024, b'Znext'),
    'bar-print-before-confirm': (LONG_PRINT, b' | ', 80, 1024, b'Z'),
}
CASES += [(label, b's/^/' + first + b'/p' + separator + b'2s/^/Y/c\n', b'y',
           first + b'\nYnext\nlast\nend\n')
          for label, (first, separator, _, _, _) in PRINT_BEFORE_CONFIRMATION.items()]
PRINT_BEFORE_CONFIRMATION['generated-print-before-confirm'] = (b'abc', b'\n', 80, 0, b'abc')
CASES.append(('generated-print-before-confirm', b'normal! iabc\np\ns/^/Y/c\n', b'y', b'Yabc\n'))
GENERATED_PRINTS = {'generated-print-before-confirm'}
for length in (1023, 1024, 1025, 1040, 2049):
    for cols in (40, 80, 160):
        label = f'generated-print-{length}-{cols}'
        body = b'Z' * length
        flushed = (length - 1) // 1024 * 1024
        GENERATED_PRINTS.add(label)
        PRINT_BEFORE_CONFIRMATION[label] = (body, b'\n', cols, flushed, body[flushed:])
        CASES.append((label, b'normal! i' + body + b'\np\ns/^/Y/c\n', b'y', b'Y' + body + b'\n'))
for name, text in [('spaces', 'ab cd  ef ' * 120), ('wide', '界' * 365), ('combining', 'zé' * 280)]:
    body = text.encode()
    flushed = (len(body) - 1) // 1024 * 1024
    for cols in (80, 160):
        label = f'generated-print-{name}-{cols}'
        GENERATED_PRINTS.add(label)
        PRINT_BEFORE_CONFIRMATION[label] = (body, b'\n', cols, flushed, body[flushed:])
        CASES.append((label, b'normal! i' + body + b'\np\ns/^/Y/c\n', b'y', b'Y' + body + b'\n'))
FILE_DRAW_PRINTS = set()
file_draw_cases = [(length, 160, False) for length in (3, 1024, 1025, 2049)]
file_draw_cases += [(1025, 160, True), (1024, 40, True), (1025, 40, True), (2049, 80, True)]
for length, cols, edited in file_draw_cases:
    label = f'file-print-{length}-{cols}' + ('-edited' if edited else '')
    body = b'Z' * length
    flushed = (length - 1) // 1024 * 1024
    FILE_DRAW_PRINTS.add(label)
    PRINT_BEFORE_CONFIRMATION[label] = (body, b'\n', cols, flushed, body[flushed:])
    command = b'edit! @SOURCE@\ns/.*/' if edited else b's/^/'
    config = command + body + b'/p\n2s/^/Y/c\n'
    CASES.append((label, config, b'y', body + b'\nYnext\nlast\nend\n'))
FILE_CONFIRM_WIDTHS = {}
for length, cols in [(3, 160), (1025, 40), (2049, 80)]:
    label = f'file-confirm-{length}-{cols}'
    body = b'Z' * length
    FILE_CONFIRM_WIDTHS[label] = cols
    config = b'edit! @SOURCE@\ns/.*/' + body + b'/\n2s/^/Y/c\n'
    CASES.append((label, config, b'y', body + b'\nYnext\nlast\nend\n'))
GENERATED_CONFIRM_WIDTHS = {}
for length, cols in [(3, 160), (1025, 80), (1025, 160), (2049, 80)]:
    label = f'generated-confirm-{length}-{cols}'
    body = b'Z' * length
    GENERATED_CONFIRM_WIDTHS[label] = cols
    CASES.append((label, b'normal! i' + body + b'\ns/^/Y/c\n', b'y', b'Y' + body + b'\n'))
XTERM_CONFIRMATIONS = set()
COOKED_BYTE_CONFIRMATIONS = set()
for length, cols, number in [(3, 80, False), (760, 80, False), (1023, 160, False),
                             (1025, 160, False), (1025, 160, True)]:
    label = f'xterm-confirm-{length}-{cols}' + ('-number' if number else '')
    body = b'Z' * length
    config = b'set number\n' if number else b''
    XTERM_CONFIRMATIONS.add(label)
    COOKED_BYTE_CONFIRMATIONS.add(label)
    GENERATED_CONFIRM_WIDTHS[label] = cols
    CASES.append((label, config + b'normal! i' + body + b'\ns/^/Y/c\n', b'y', b'Y' + body + b'\n'))
for colors, length, cols, edited in [(1, 1025, 40, True), (1, 1025, 160, False),
                                    (8, 1025, 160, False), (16, 1025, 80, False),
                                    (17, 1025, 160, False), (88, 1025, 160, False),
                                    (256, 3, 160, True)]:
    label = f'color-confirm-{colors}-{length}-{cols}'
    config = f'set t_Co={colors}\n'.encode()
    body = b'Z' * length
    if edited:
        FILE_CONFIRM_WIDTHS[label] = cols
        config += b'edit! @SOURCE@\ns/.*/' + body + b'/\n2s/^/Y/c\n'
        expected = body + b'\nYnext\nlast\nend\n'
    else:
        GENERATED_CONFIRM_WIDTHS[label] = cols
        COOKED_BYTE_CONFIRMATIONS.add(label)
        config += b'normal! i' + body + b'\ns/^/Y/c\n'
        expected = b'Y' + body + b'\n'
    CASES.append((label, config, b'y', expected))
for name, options, length, cols, edited in [
    ('default-display', b't_cd=\x1b[J', 1025, 160, False),
    ('explicit-display', b't_cd=\x1b[0J', 1025, 160, False),
    ('empty-display', b't_cd=', 3, 160, False),
    ('empty-line', b't_ce=', 1025, 40, True),
    ('empty-both', b't_cd= t_ce=', 1025, 160, False),
    ('read-empty-display', b't_cd=', 1025, 40, True),
    ('monochrome-empty-both', b't_Co=1 t_cd= t_ce=', 1025, 40, True),
]:
    label = f'erase-confirm-{name}'
    config = b'set ' + options + b'\n'
    body = b'Z' * length
    if edited:
        FILE_CONFIRM_WIDTHS[label] = cols
        config += b'edit! @SOURCE@\ns/.*/' + body + b'/\n2s/^/Y/c\n'
        expected = body + b'\nYnext\nlast\nend\n'
    else:
        GENERATED_CONFIRM_WIDTHS[label] = cols
        COOKED_BYTE_CONFIRMATIONS.add(label)
        config += b'normal! i' + body + b'\ns/^/Y/c\n'
        expected = b'Y' + body + b'\n'
    CASES.append((label, config, b'y', expected))
CURSOR_SHOW_DISABLED = set()
for name, options, length, cols in [
    ('default-hide', b't_vi=\x1b[?25l', 1025, 160),
    ('default-show', b't_ve=\x1b[?25h', 1025, 80),
    ('empty-hide', b't_vi=', 3, 160),
    ('empty-show', b't_ve=', 1025, 160),
    ('empty-both', b't_vi= t_ve=', 1025, 160),
    ('blink-hide', b't_vi=\x1b[?12l\x1b[?25l', 1025, 160),
]:
    label = f'cursor-confirm-{name}'
    if options.endswith(b't_ve='):
        CURSOR_SHOW_DISABLED.add(label)
    GENERATED_CONFIRM_WIDTHS[label] = cols
    COOKED_BYTE_CONFIRMATIONS.add(label)
    body = b'Z' * length
    config = b'set ' + options + b'\nnormal! i' + body + b'\ns/^/Y/c\n'
    CASES.append((label, config, b'y', b'Y' + body + b'\n'))
for name, options, length, cols in [
    ('default-position', b't_cm=\x1b[%i%p1%d;%p2%dH', 1025, 160),
    ('padded-position', b't_cm=\x1b[?12l\x1b[%i%p1%02d;%p2%03dH', 1025, 160),
    ('default-reset', b't_me=\x1b[m number', 1025, 160),
    ('custom-reset', b't_me=\x1b[0;0m number', 1025, 160),
    ('restore-reset', b't_me=\x1b[0;0m t_me& number', 1025, 160),
    ('replace-by-empty-reset', b't_me=\x1b[0;0m t_me= number', 1025, 160),
    ('empty-reset', b't_me= number', 1025, 160),
    ('custom-bold', b't_Co=8 t_md=\x1b[1;1m', 1025, 160),
    ('empty-bold', b't_Co=8 t_md=', 1025, 160),
    ('default-reverse', b't_mr=\x1b[7m', 3, 160),
]:
    label = f'attribute-confirm-{name}'
    GENERATED_CONFIRM_WIDTHS[label] = cols
    COOKED_BYTE_CONFIRMATIONS.add(label)
    body = b'Z' * length
    config = b'set ' + options + b'\nnormal! i' + body + b'\ns/^/Y/c\n'
    CASES.append((label, config, b'y', b'Y' + body + b'\n'))
for name, options, length, cols in [
    ('foreground', b't_AF=\x1b[38;5;%p1%dm', 1025, 160),
    ('background', b't_AB=\x1b[48;5;%p1%dm', 1025, 80),
    ('empty-foreground', b't_AF=', 3, 160),
    ('empty-background', b't_AB=', 1025, 160),
    ('foreground-and-number', b'number t_AF=\x1b[38;5;%p1%03dm', 1025, 160),
    ('foreground-fallback', b't_AF= t_Sf=\x1b[38;5;%p1%03dm', 1025, 160),
    ('background-fallback', b't_AB= t_Sb=\x1b[48;5;%p1%03dm', 3, 160),
]:
    label = f'palette-confirm-{name}'
    GENERATED_CONFIRM_WIDTHS[label] = cols
    COOKED_BYTE_CONFIRMATIONS.add(label)
    body = b'Z' * length
    config = b'set ' + options + b'\nnormal! i' + body + b'\ns/^/Y/c\n'
    CASES.append((label, config, b'y', b'Y' + body + b'\n'))
for name, options, length, cols in [
    ('default', b'', 1025, 160),
    ('background', b' t_AB=\x1b[48;5;%p1%03dm', 1025, 160),
    ('empty-background', b' t_AB=', 1025, 160),
    ('short', b'', 3, 80),
]:
    label = f'highlight-confirm-{name}'
    GENERATED_CONFIRM_WIDTHS[label] = cols
    COOKED_BYTE_CONFIRMATIONS.add(label)
    body = b'Z' * length
    config = b'set hlsearch' + options + b'\nnormal! i' + body + b'\ns/ZZ/YY/c\n'
    CASES.append((label, config, b'y', b'YY' + body[2:] + b'\n'))
VIEWPORT_CASES = {}
for lines, target, rows, cols, highlights, wrapped_lines in [
    (45, 24, 24, 80, False, False),
    (45, 35, 24, 80, True, False),
    (45, 35, 12, 40, False, False),
    (70, 70, 24, 160, False, False),
    (45, 35, 24, 40, False, True),
]:
    source = b''.join(
        f'line {line:02} '.encode()
        + (b'x' * 60 if wrapped_lines and line % 3 == 0 else b'')
        + b'ZZ\n'
        for line in range(1, lines + 1)
    )
    saved_lines = source.splitlines(keepends=True)
    saved_lines[target - 1] = saved_lines[target - 1].replace(b'ZZ', b'YY')
    expected = b''.join(saved_lines)
    for suffix, modifier in [('', b''), ('-silent', b'silent ')]:
        label = f'viewport-confirm-{lines}-{target}-{rows}-{cols}{suffix}'
        VIEWPORT_CASES[label] = source, rows
        FILE_CONFIRM_WIDTHS[label] = cols
        config = (b'set hlsearch\n' if highlights else b'') + modifier + b'edit! @SOURCE@\n'
        config += f'{target}s/ZZ/YY/c\n'.encode()
        CASES.append((label, config, b'y', expected))
READONLY_CONFIRMATIONS = {
    'readonly-confirm-yes': (b's/^/Z/c\n', b'y', b'Z\nnext\nlast\nend\n', True, False),
    'readonly-confirm-no': (b's/^/Z/c\n', b'n', TEXT, False, False),
    'readonly-confirm-all': (b's/^/Z/c\n', b'a', b'Z\nnext\nlast\nend\n', True, False),
    'readonly-confirm-last': (b's/^/Z/c\n', b'l', b'Z\nnext\nlast\nend\n', True, False),
    'readonly-confirm-write-next-line': (b's/^/Z/c\nwrite\n', b'y', b'Z\nnext\nlast\nend\n', True, True),
    'readonly-confirm-write-same-line': (b's/^/Z/c | write\n', b'y', b'Z\nnext\nlast\nend\n', True, True),
    'readonly-confirm-explicit-next-line': (b'edit! @SOURCE@\ns/^/Z/c\nwrite\n', b'y', b'Zabc\nnext\nlast\nend\n', True, True),
    'readonly-confirm-explicit-same-line': (b'silent edit! @SOURCE@\ns/^/Z/c | write\n', b'y', b'Zabc\nnext\nlast\nend\n', True, True),
}
for modifier in (b'silent', b'silent!'):
    for prefix, opening, accepted in (
        ('argument', b'', b'Z\nnext\nlast\nend\n'),
        ('explicit', b'edit! @SOURCE@\n', b'Zabc\nnext\nlast\nend\n'),
    ):
        for answer in (b'y', b'n'):
            label = f'silent-confirm-{prefix}-{modifier.decode()}-{answer.decode()}'
            config = opening + modifier + b' s/^/Z/c\n'
            case = (config, answer, accepted if answer == b'y' else TEXT, False, False)
            READONLY_CONFIRMATIONS[label] = case
            READONLY_CONFIRMATIONS[label + '-eof'] = case
READONLY_CONFIRMATIONS.update({
    'silent-confirm-carriage-return-mapping': (b'nnoremap <CR> G\nsilent s/^/Z/c\n', b'n', TEXT, False, False),
    'silent-confirm-line-feed-mapping': (b'nnoremap <NL> G\nsilent s/^/Z/c\n', b'n', TEXT, False, False),
    'silent-confirm-extra-key': (b'silent s/^/Z/c\n', b'yG', b'Z\nnext\nlast\nend\n', False, False),
    'silent-confirm-two-questions': (b'silent s/^/Z/c\nsilent! 2s/^/Y/c\n', b'yy', b'Z\nYnext\nlast\nend\n', False, False),
})
for modifier in (b'silent', b'silent!'):
    for prefix, opening in (('argument', b''), ('explicit', b'edit! @SOURCE@\n')):
        for geometry in ('standard', 'narrow', 'raw-name'):
            for interrupt in ('signal', 'byte'):
                label = f'silent-confirm-interrupt-{prefix}-{modifier.decode()}-{geometry}-{interrupt}'
                config = opening + modifier + b' s/^/Z/c\nnormal! iBAD\n'
                READONLY_CONFIRMATIONS[label] = (config, b'', TEXT, False, False)
CASES += [(label, config, answer, expected)
          for label, (config, answer, expected, _, _) in READONLY_CONFIRMATIONS.items()]
# Screens and prompt state recorded with Vim 8.2.3995.
fixed = json.loads(Path(__file__).with_name('startup-confirm-native.json').read_text(encoding='utf-8'))
fixed_fields = ('initial', 'before_enter', 'canonical', 'echo', 'question_before_enter',
                'ready', 'before_acknowledgement', 'acknowledgements')
observations = []
PAUSED_READS = {'io-first', 'file-print-1025-160-edited', 'viewport-confirm-45-35-12-40', 'viewport-confirm-45-35-12-40-silent'}
for label, config, answer, expected in CASES:
    row = {'label': label, 'config': list(config), 'answer': list(answer), 'expected': list(expected)}
    silent_interrupt = label.startswith('silent-confirm-interrupt-')
    narrow_interrupt = silent_interrupt and '-narrow-' in label
    raw_config_name = silent_interrupt and '-raw-name-' in label
    interrupt_byte = label == 'signal-question-byte' or silent_interrupt and label.endswith('-byte')
    for who, binary, native in [('native', VIM, True), ('rust', BINARY, False)]:
        with tempfile.TemporaryDirectory(prefix='rv-startup-confirm-pty-') as directory:
            root = Path(directory)
            source, rc, saved = root / (os.fsdecode(b'input'+RAW_FILE_NAMES[label]) if label in RAW_FILE_NAMES else 'source'), root / 'init.vim', root / 'saved'
            if raw_config_name:
                rc = root / os.fsdecode(b'init\xff.vim')
            original, rows = VIEWPORT_CASES.get(label, (TEXT, 24))
            source.write_bytes(original)
            if label in READONLY_CONFIRMATIONS:
                source.chmod(0o444)
            rc.write_bytes(config.replace(b'@SOURCE@', os.fsencode(source)))
            master, slave = pty.openpty()
            cols = (
                40 if narrow_interrupt
                else PRINT_BEFORE_CONFIRMATION[label][2] if label in PRINT_BEFORE_CONFIRMATION
                else FILE_CONFIRM_WIDTHS.get(label, GENERATED_CONFIRM_WIDTHS.get(label, 80))
            )
            fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', rows, cols, 0, 0))
            before = termios.tcgetattr(slave)
            config_name = rc.name if narrow_interrupt else str(rc)
            args = [binary, '-Nu', config_name, '-N', '-n', '-i', 'NONE'] if native else [binary, '-u', config_name]
            if label not in GENERATED_PRINTS and label not in GENERATED_CONFIRM_WIDTHS:
                args.append(str(source))
            term = 'xterm' if label in XTERM_CONFIRMATIONS else 'xterm-256color'
            env = {**os.environ, 'HOME': directory, 'TERM': term, 'LD_PRELOAD': str(CLOCK), 'RAW_REPORT_SOURCE': str(source)}
            if label in PAUSED_READS:
                gate = {'PATH': source, 'ARMED': root / 'armed', 'WAITING': root / 'waiting', 'RELEASE': root / 'release'}
                gate['ARMED'].touch()
                env.update({f'RV_PAUSE_READ_{name}': str(path) for name, path in gate.items()})
                env['LD_PRELOAD'] += f':{READ_GATE}'
            process = subprocess.Popen(args, stdin=slave, stdout=slave, stderr=slave, env=env,
                                       cwd=root if narrow_interrupt else None,
                                       preexec_fn=claim_terminal if interrupt_byte else None)
            raw, events = bytearray(), []
            def pump(seconds):
                end = time.monotonic() + seconds
                while time.monotonic() < end:
                    if select.select([master], [], [], min(.01, max(0, end-time.monotonic())))[0]:
                        raw.extend(os.read(master, 65536))
            def screen():
                stream = raw
                if silent_interrupt:
                    # Mask the temporary directory before interpreting its line wraps.
                    path_bytes = os.fsencode(directory)
                    stream = raw.replace(path_bytes, b'/' + b'_' * (len(path_bytes) - 1))
                data = json.loads(subprocess.check_output([SCREEN], input=json.dumps([list(stream), [[0, rows, cols]]]).encode(), timeout=10))
                return {'cursor': data['cursor'], 'rows': [''.join(line).rstrip().replace(directory, '<root>') for line in data['grid']]}
            def question(frame):
                if label.startswith('silent-confirm-'):
                    return b'\x1b[?25h' in raw
                if label in PRINT_CONFIRMATIONS:
                    return any('replace with ' in line for line in frame['rows'])
                if label in PRINT_BEFORE_CONFIRMATION:
                    return b'replace with Y (y/n/a/q/l/^E/^Y)?' in raw
                if label in CURSOR_SHOW_DISABLED:
                    return b'\x1b[24;34H' in raw
                if label in FILE_CONFIRM_WIDTHS or label in GENERATED_CONFIRM_WIDTHS:
                    return b'\x1b[?25h' in raw
                return any('^E/^Y)?' in line for line in frame['rows'])
            try:
                if label in PAUSED_READS:
                    deadline = time.monotonic() + 10
                    while not gate['WAITING'].exists():
                        assert process.poll() is None and time.monotonic() < deadline, (label, who, screen())
                        pump(.02)
                    filename = b'"~/source" '
                    silent = label.endswith('-silent')
                    while not silent and filename not in raw and time.monotonic() < deadline:
                        pump(.02)
                    pump(.04)
                    blocked_read = list(raw)
                    assert (filename in raw) != silent and b'replace with ' not in raw, (label, who, bytes(raw))
                    gate['RELEASE'].touch()
                deadline = time.monotonic() + 10
                while not question(screen()):
                    assert time.monotonic() < deadline, (label, who, screen())
                    pump(.02)
                pump(.15)
                initial = screen()
                if label in PAUSED_READS:
                    if silent:
                        assert filename not in raw, (label, who, bytes(raw))
                    else:
                        before_question, question_bytes, _ = bytes(raw).partition(b'replace with ')
                        assert question_bytes, (label, who, bytes(raw))
                        report = re.search(re.escape(filename) + rb'\d+L, \d+B', before_question)
                        assert report and filename in before_question[:report.start()], (label, who, before_question)
                flags = termios.tcgetattr(slave)[3]
                canonical, echo = bool(flags & termios.ICANON), bool(flags & termios.ECHO)
                events.append({'input': list(answer), 'raw_size': len(raw), 'lflag': flags})
                os.write(master, answer)
                pump(.15)
                before_enter = screen()
                terminator = b'\x04' if label.startswith('silent-confirm-') and label.endswith('-eof') else b'\r'
                events.append({'input': list(terminator), 'raw_size': len(raw)})
                if label.startswith('signal-question') or silent_interrupt:
                    events[-1] = {'signal': 'SIGINT', 'raw_size': len(raw)}
                    if interrupt_byte:
                        events[-1] = {'input': [3], 'controlling_terminal': True, 'raw_size': len(raw)}
                        os.write(master, b'\x03')
                    else:
                        os.kill(process.pid, signal.SIGINT)
                    pump(.15)
                    events.append({'input': [13], 'after_signal': True, 'raw_size': len(raw)})
                    os.write(master, b'\r')
                    if silent_interrupt:
                        deadline = time.monotonic() + 10
                        channel = Path(f'/proc/{process.pid}/wchan')
                        while (b'Interrupt: Press ENTER or type command to continue' not in raw
                               or not any(wait in channel.read_text() for wait in ('select', 'poll'))):
                            assert process.poll() is None and time.monotonic() < deadline, (label, who, screen())
                            pump(.02)
                        interrupted_frame = screen()
                        config_path = os.fsencode(rc).replace(b'\xff', b'<ff>') if raw_config_name else os.fsencode(rc)
                        assert b'Error detected while processing ' + config_path + b':' in raw, (label, who)
                        events.append({'input': [13], 'after_interrupt_diagnostic': True, 'raw_size': len(raw)})
                        os.write(master, b'\r')
                else:
                    os.write(master, terminator)
                pump(.3)
                deadline = time.monotonic() + 10
                def after_response():
                    _, alternate, display = raw.partition(b'\x1b[?1049h')
                    if label in READONLY_CONFIRMATIONS:
                        # This fixture's canonical newline also acknowledges the cooked warning.
                        return bool(alternate and b'\x1b[?25h' in display)
                    if label in CURSOR_SHOW_DISABLED:
                        if alternate and any(line.startswith('YZZ') for line in screen()['rows']):
                            return True
                    elif b'\x1b[?25h' in display:
                        return True
                    return any('Press ENTER' in line for line in screen()['rows'])
                while not after_response():
                    assert time.monotonic() < deadline, (label, who, screen())
                    pump(.02)
                before_acknowledgement = screen()
                acknowledgements = []
                deadline = time.monotonic() + 10
                while any('Press ENTER' in line for line in screen()['rows']):
                    assert time.monotonic() < deadline, (label, who, screen())
                    command = ':normal! i界\r'.encode() if label == 'signal-question-command-unicode' else b':normal! iQ\r'
                    os.write(master, command if label.startswith('signal-question-command') and not acknowledgements else b'\r')
                    pump(.15)
                    acknowledgements.append(screen())
                ready = screen()
                os.write(master, (':wq! ++enc=utf-8 ' + str(saved) + '\r').encode())
                deadline = time.monotonic() + 10
                while process.poll() is None:
                    assert time.monotonic() < deadline, (label, who, screen())
                    pump(.02)
                if label in PRINT_CONFIRMATIONS or label in PRINT_BEFORE_CONFIRMATION:
                    pump(.05)
                    start = events[-1]['raw_size']
                    cooked, alternate, _ = bytes(raw[start:]).partition(b'\x1b[?1049h')
                    if label in PRINT_CONFIRMATIONS:
                        _, _, _, flushed, remaining = PRINT_CONFIRMATIONS[label]
                        assert cooked.count(b'Z') == flushed, (label, who)
                    else:
                        body, _, _, flushed, remaining = PRINT_BEFORE_CONFIRMATION[label]
                        printed, question_bytes, _ = bytes(raw[:events[0]['raw_size']]).partition(
                            b'replace with Y (y/n/a/q/l/^E/^Y)?')
                        assert question_bytes, (label, who, printed)
                        if label in GENERATED_PRINTS:
                            assert printed.partition(b'\x1b')[0] == body[:flushed], (label, who, printed)
                        elif label in FILE_DRAW_PRINTS:
                            _, report, after_report = printed.partition(b'4L, 18B')
                            _, newline, output = after_report.partition(b'\n')
                            assert report and newline and output.partition(b'\x1b')[0] == body[:flushed], (label, who, printed)
                        else:
                            assert printed.count(b'Z') == flushed, (label, who, printed)
                        assert b'Z' not in cooked, (label, who)
                    assert alternate and not acknowledgements, (label, who)
                    if answer == b'y':
                        assert b'Press ENTER or type command to continue' in cooked, (label, who)
                    output = bytes(raw).rpartition(b'\x1b[?1049l')[2]
                    output = re.sub(rb'\x1b\[[0-?]*[ -/]*[@-~]', b'', output)
                    assert output.lstrip(b'\r\n') == remaining, (label, who, output)
                row[who] = {'initial': initial, 'before_enter': before_enter, 'canonical': canonical, 'echo': echo, 'question_before_enter': question(before_enter), 'ready': ready, 'before_acknowledgement': before_acknowledgement, 'acknowledgements': acknowledgements, 'saved': list(saved.read_bytes()), 'source': list(source.read_bytes()), 'exit': process.wait(), 'restored': termios.tcgetattr(slave) == before, 'events': events, 'raw': list(raw), 'binary_sha256': hashlib.sha256(Path(binary).read_bytes()).hexdigest()}
                if label in PAUSED_READS:
                    row[who]['blocked_read'] = blocked_read
                if label in READONLY_CONFIRMATIONS:
                    _, _, _, warn, write_error = READONLY_CONFIRMATIONS[label]
                    cooked, alternate, _ = bytes(raw[events[-1]['raw_size']:]).partition(b'\x1b[?1049h')
                    markers = [b'W10: Warning: Changing a readonly file', b'E45:']
                    position = [cooked.find(marker) for marker in markers]
                    line = 2 if label.startswith('readonly-confirm-explicit') else 1
                    warning_line = f'line {line:4}:'.encode()
                    next_line = f'line {line + 1:4}:'.encode()
                    if alternate == b'' or [index >= 0 for index in position] != [warn, write_error]:
                        row[who]['readonly_diagnostics'] = cooked.decode('utf-8', errors='replace')
                    elif warn and (
                        cooked.count(b'Error detected while processing ') != 1
                        or (next_line in cooked) != label.endswith('next-line')
                        or not 0 <= cooked.find(warning_line) < position[0]
                        or write_error and not position[0] < position[1]
                        or cooked.find(b'Press ENTER or type command to continue') <= max(position)
                    ):
                        row[who]['readonly_diagnostics'] = cooked.decode('utf-8', errors='replace')
                if label.startswith('silent-confirm-'):
                    assert b'replace with ' not in raw[:events[0]['raw_size']], (label, who)
                    assert b'Press ENTER' not in cooked and b'"~/source"' not in cooked, (label, who, cooked)
                if silent_interrupt:
                    row[who]['interrupted_frame'] = interrupted_frame
                OUTPUT.with_name(OUTPUT.stem + '-partial.json').write_text(json.dumps({'previous': observations, 'current': row}))
                assert row[who]['exit'] == 0 and row[who]['restored']
                assert bytes(row[who]['source']) == original
                assert bytes(row[who]['saved']) == expected
                if native:
                    assert canonical and echo and question(before_enter)
            except BaseException:
                OUTPUT.with_name(OUTPUT.stem + '-unexpected.json').write_text(json.dumps({'previous': observations, 'current': row, 'who': who, 'events': events, 'raw': list(raw), 'screen': screen()}))
                raise
            finally:
                if process.poll() is None:
                    process.kill()
                    process.wait()
                os.close(master)
                os.close(slave)
    row['differences'] = [key for key in ['initial', 'before_enter', 'canonical', 'echo', 'question_before_enter', 'ready', 'before_acknowledgement', 'acknowledgements', 'saved', 'source', 'exit', 'restored'] if row['native'][key] != row['rust'][key]]
    if silent_interrupt and row['native']['interrupted_frame'] != row['rust']['interrupted_frame']:
        row['differences'].append('interrupted_frame')
    if label in COOKED_BYTE_CONFIRMATIONS:
        native, rust = row['native'], row['rust']
        if native['raw'][:native['events'][0]['raw_size']] != rust['raw'][:rust['events'][0]['raw_size']]:
            row['differences'].append('buffered_startup_bytes')
    for who in ('native', 'rust'):
        if 'readonly_diagnostics' in row[who]:
            row['differences'].append(f'{who}_readonly_diagnostics')
    if label == 'erase-confirm-empty-line':
        for who in ('native', 'rust'):
            data = row[who]
            if b'\x1b[K' in bytes(data['raw'][:data['events'][0]['raw_size']]):
                row['differences'].append(f'{who}_disabled_line_erase')
    fixed_case = fixed.pop(label)
    expected_fields = set(fixed_fields)
    if silent_interrupt:
        expected_fields.add('interrupted_frame')
    if label in COOKED_BYTE_CONFIRMATIONS:
        expected_fields.add('buffered_startup_bytes')
    assert set(fixed_case) == expected_fields, (label, expected_fields, set(fixed_case))
    for who in ('native', 'rust'):
        for field, expected_value in fixed_case.items():
            if field == 'buffered_startup_bytes':
                current = row[who]['raw'][:row[who]['events'][0]['raw_size']]
            else:
                current = row[who][field]
            assert current == expected_value, ("fixed startup confirmation", label, who,
                                              field, expected_value, current)
    observations.append(row)
    OUTPUT.write_text(json.dumps({'vim_version': VERSION, 'clock_sha256': hashlib.sha256(CLOCK.read_bytes()).hexdigest(), 'observations': observations}))
    print(label, row['differences'], flush=True)
assert len(observations) == 53 + len(PRINT_CONFIRMATIONS) + len(PRINT_BEFORE_CONFIRMATION) + len(FILE_CONFIRM_WIDTHS) + len(GENERATED_CONFIRM_WIDTHS) + len(READONLY_CONFIRMATIONS)
assert not any(row['differences'] for row in observations)
assert not fixed, ('unused fixed startup confirmations', list(fixed))
print(f'Startup confirmations: {len(observations)} complete Native/Main comparisons passed', flush=True)
