#!/usr/bin/env python3
"""隔離X11上で非同期クリップボードと固定Vimの全状態・公開形式を比較する。"""
import json
import os
from pathlib import Path
import select
import shutil
import subprocess
import tempfile

reference = shutil.which(os.environ.get('RV_CLIPBOARD_VIM', 'vim'))
assert reference, 'RV_CLIPBOARD_VIM must identify Vim 8.2 with +clipboard/+X11'
version = subprocess.check_output([reference, '--version'], text=True)
assert version.startswith('VIM - Vi IMproved 8.2 ') and '+clipboard' in version and '+X11' in version, version
source = Path('scripts/differential.py').read_text()
source = source.replace("['vim', '-u'", "[REFERENCE, '-u'", 1)
needle = "        os.write(master, b':qa!\\r')"
assert needle in source
source = source.replace(needle, '        CAPTURE()\n' + needle, 1)
namespace = {'__name__': 'clipboard_reference', 'REFERENCE': reference}
exec(compile(source, 'clipboard_reference', 'exec'), namespace)

with tempfile.TemporaryDirectory(prefix='rust-vim-clipboard-diff-') as temporary:
    temp = Path(temporary)
    with (temp / 'log').open('wb') as log:
        server = subprocess.Popen(['Xvfb', '-displayfd', '1', '-nolisten', 'tcp', '-ac'], stdout=subprocess.PIPE, stderr=log)
        try:
            assert select.select([server.stdout], [], [], 5)[0], 'Xvfb startup timeout'
            display = ':' + server.stdout.readline().decode().strip()
            os.environ.update(DISPLAY=display, XAUTHORITY=str(temp / 'no-authority'), TERM='xterm-256color')
            def seed(selection, data, target):
                subprocess.run(['xclip', '-selection', selection, '-target', target, '-in'], input=data,
                               stdout=log, stderr=log, check=True, timeout=5)
            def wire():
                result = {}
                for selection in ['clipboard', 'primary']:
                    for target in ['UTF8_STRING', '_VIMENC_TEXT']:
                        proc = subprocess.run(['xclip', '-selection', selection, '-target', target, '-out'],
                                              stdout=subprocess.PIPE, stderr=log, timeout=5)
                        result[selection, target] = proc.stdout if proc.returncode == 0 else None
                return result
            def compare(index, initial, keys, selection, data, target):
                case = temp / str(index); case.mkdir()
                before = {'clipboard': (b'untouched', 'UTF8_STRING'), 'primary': (b'untouched', 'UTF8_STRING')}
                before[selection] = data, target
                for name, (value, kind) in before.items(): seed(name, value, kind)
                expected_wire = []
                namespace['CAPTURE'] = lambda: expected_wire.append(wire())
                expected = namespace['vim_state'](initial, keys, case)
                for name, (value, kind) in before.items(): seed(name, value, kind)
                (case / 'keys').write_text(keys)
                (case / 'marks').write_text('[]')
                (case / 'registers').write_text('[]')
                driver = subprocess.Popen(['target/debug/examples/clipboard-driver', str(case / 'input'), str(case / 'keys'),
                                           str(case / 'marks'), str(case / 'registers')], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=log)
                try:
                    assert select.select([driver.stdout], [], [], 10)[0], ('driver timeout', index, keys)
                    actual = json.loads(driver.stdout.readline())
                    assert actual == expected, {'index': index, 'initial': initial, 'keys': keys, 'type': target,
                                                'data_prefix': repr(data[:60]), 'vim': expected, 'rust': actual}
                    assert wire() == expected_wire[0], ('published wire format differs', index, keys)
                    driver.stdin.write(b'\n'); driver.stdin.flush()
                    assert driver.wait(timeout=5) == 0
                finally:
                    if driver.poll() is None: driver.kill(); driver.wait()
                    driver.stdin.close(); driver.stdout.close()
            fixtures = [
                ('UTF8_STRING', b'XY'), ('UTF8_STRING', b'XY\n'),
                ('_VIMENC_TEXT', b'\0utf-8\0XY\n'), ('_VIMENC_TEXT', b'\x01utf-8\0XY\n'),
                ('_VIMENC_TEXT', b'\x02utf-8\0X\nY\n'),
                ('_VIMENC_TEXT', b'\x02utf-8\0' + '日\ne\u0301\n'.encode()),
                ('_VIMENC_TEXT', b'\x02utf-8\0\t\nY\n'),
                ('_VIMENC_TEXT', b'\0cp932\0' + '日本'.encode('cp932')),
                ('_VIMENC_TEXT', b'\0utf-8\0\xef\xbb\xbfX'),
            ]
            count = 0
            for selection, register in [('clipboard', '+'), ('primary', '*')]:
                for prefix in ['', 'l', '$']:
                    for command in ['p', 'P', '2p']:
                        for target, data in fixtures:
                            compare(count, 'abc\nx', prefix + '"' + register + command, selection, data, target); count += 1
            for selection, register in [('clipboard', '+'), ('primary', '*')]:
                for command in ['p.', '2p3.', 'P.u']:
                    for target, data in fixtures:
                        compare(count, 'abc\nx', '"' + register + command, selection, data, target); count += 1
            for keys in ['"+yy', '"*yy', '"+x', '"*x', '"+dd', '"*dd', '"+yyp', '"+yy"+p', '"*yy"*2P']:
                compare(count, 'alpha\nbeta', keys, 'clipboard', b'untouched', 'UTF8_STRING'); count += 1
            for selection, register in [('clipboard', '+'), ('primary', '*')]:
                for repeat in ['', '2']:
                    for target, data in [('UTF8_STRING', b'x'), ('UTF8_STRING', b'iQ\x1b'),
                                         ('_VIMENC_TEXT', b'\x01utf-8\0x\n'),
                                         ('_VIMENC_TEXT', b'\x02utf-8\0iQ\x1b\nx')]:
                        compare(count, 'abc\n  second', repeat + '@' + register + 'iT\x1b', selection, data, target); count += 1
            for selection, register in [('clipboard', '+'), ('primary', '*')]:
                for keys, data in [('1000@' + register, b'iQ\x1b'),
                                   ('@' + register + '\x03', ('@' + register).encode())]:
                    compare(count, 'abc', keys, selection, data, 'UTF8_STRING'); count += 1
            for selection, register in [('clipboard', '+'), ('primary', '*')]:
                for target, data, keys in [
                    ('UTF8_STRING', b'\x80kb', '"' + register + 'p'),
                    ('_VIMENC_TEXT', b'\0utf-8\0\x80kb', '"' + register + 'p'),
                    ('_VIMENC_TEXT', b'\0utf-8\0\xff', '"' + register + 'p$'),
                    ('UTF8_STRING', b'\xfe\xff', '"' + register + 'p'),
                    ('UTF8_STRING', b'i\xfe\xff\x1b', '@' + register),
                    ('UTF8_STRING', b'ix\x80kbY\x1b', '@' + register),
                ]:
                    compare(count, 'abc', keys, selection, data, target); count += 1
            compare(count, 'abc', '"+p', 'clipboard', b'Z' * 1048576, 'UTF8_STRING'); count += 1
            print(f'clipboard differential: {count} complete editor states and published UTF-8/Vim targets matched Vim 8.2 on isolated X11')
        finally:
            server.terminate(); server.wait(timeout=5); server.stdout.close()
