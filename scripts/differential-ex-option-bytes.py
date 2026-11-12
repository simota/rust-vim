#!/usr/bin/env python3
"""ByteTextのEx代入と環境展開後継続をNativeの全状態・byte報告へ照合する。"""
from pathlib import Path
import hashlib
import fcntl
import pty
import select
import struct
import termios
import time
import json
import os
import shutil
import subprocess
import tempfile

reference = Path(os.environ.get('RV_COMPLETION_VIM') or shutil.which('vim')).resolve()
version = subprocess.check_output([str(reference), '--version'], text=True)
assert version.startswith('VIM - Vi IMproved 8.2 ') and 'Big version without GUI' in version
root = Path(__file__).resolve().parents[1]
output = Path(os.environ.get('RV_EX_OPTION_BYTES_OBSERVATIONS', root / 'target/ex-option-bytes.json'))
output.parent.mkdir(parents=True, exist_ok=True)
output.with_suffix('.reference.json').write_text(json.dumps({'path': str(reference), 'version': version,
    'sha': hashlib.sha256(reference.read_bytes()).hexdigest()}))
cases = [(name, [b'set srr=' + value]) for name, value in [
    ('ff', b'\xff'), ('c1', b'\x80'), ('unicode', 'ÿ'.encode()), ('mixed', b'\xff\xc3\xbf'),
    ('overlong', b'\xc0\xaf'), ('noncanonical-zero', b'\xc0\x80'), ('composing', b'\xff\xcc\x81'),
]]
cases += [
    ('escaped', [b'set srr=\xff\\ \\|\\\"\\\\ | set shq=\x80']),
    ('append', [b'set srr=\xff', b'set srr+=\x80']),
    ('prepend', [b'set srr=\xff', b'set srr^=\xfe']),
    ('remove', [b'set srr=\xff\xc3\xbf', b'set srr-=\xff']),
    ('bar', [b'set report=9 | set srr=\xff | set report=7']),
    ('expansion-word', [b'set sh=$RV_EX_RAW_TEST srr=\xff']),
    ('expansion-bar', [b'set sh=$RV_EX_RAW_TEST | set srr=\xff']),
    ('query-ff', [b'set srr=\xff', b'set srr?']),
    ('query-alias', [b'set srr=\xc0\xaf', b'set srr?']),
    ('error-unknown', [b'set absent=\xff']),
    ('error-enum', [b'set ambw=\xff']),
    ('error-number', [b'set report=\xff']),
    ('error-bool', [b'set nu=\xff']),
]
cases.append(('pager', [b'%print | set srr=\xff']))
cases += [
    ('global-select', [b'global/a/set srr=\xff']),
    ('global-invert', [b'vglobal/a/set srr=\xff']),
    ('global-nested', [b'global/a/global/a/set srr=\xff']),
    ('global-pipe', [b'global/a/|set srr=\xff']),
    ('global-skip', [b'global/absent/set srr=\xff']),
    ('readonly-delete', [b'set ro | 1delete | set srr=\xff']),
    ('readonly-substitute', [b'set ro | s/alpha/ALPHA/ | set srr=\xff']),
    ('substitute', [b's/alpha/ALPHA/ | set srr=\xff']),
    ('history', [b'normal! x', b'undo | set srr=\xff']),
    ('readonly-history', [b'normal! x', b'set ro | undo | set srr=\xff']),
]
assert len(cases) == 31
registers = '"0123456789-abcdefghijklmnopqrstuvwxyz.:/%#'
marks = 'abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789[]^.\'`"<>'
options = ['srr', 'shq', 'sh', 'sw', 'report', 'nu', 'ambw', 'ro']
initial = b'alpha\nnext\nlast\n'
rows = []
quote = lambda value: "'" + str(value).replace("'", "''") + "'"
hex_string = lambda value: '"' + ''.join('\\x%02x' % byte for byte in value) + '"'
environment = {**os.environ, 'TZ': 'UTC0', 'RV_EX_RAW_TEST': os.fsdecode(b'/tmp/ex-raw-\xfe')}
with tempfile.TemporaryDirectory(prefix='rv-ex-option-bytes-') as directory:
    fixture = Path(os.environ.get('RV_EX_OPTION_BYTES_FIXTURE', directory)).resolve()
    fixture.mkdir(parents=True, exist_ok=True)
    try:
        for index, (name, commands) in enumerate(cases):
            case = fixture / str(index)
            case.mkdir(exist_ok=True)
            source, script, result, program = [case / name for name in ['source', 'observer.vim', 'native.json', 'program.json']]
            case_initial = b''.join(f'L{i:02}\n'.encode() for i in range(40)) if name == 'pager' else initial
            source.write_bytes(case_initial)
            body = ['set encoding=utf-8', 'function! Bytes(text)', 'let bytes=[]',
                'for at in range(strlen(a:text)) | call add(bytes,char2nr(strpart(a:text,at,1),1)) | endfor',
                'return bytes', 'endfunction', 'let reports=[]', 'let errors=[]', 'let captures=[]', 'let warnings=[]']
            times = [1000, 2000] if name in ['history', 'readonly-history'] else []
            for command_index, command in enumerate(commands):
                if times:
                    body += ['call test_settime(' + str(times[command_index]) + ')']
                body += ['let v:errmsg=""', 'let v:warningmsg=""', 'let captured=execute(' + hex_string(command) + ',"silent!")',
                    'call add(reports,Bytes(!empty(v:errmsg) ? v:errmsg : !empty(v:warningmsg) ? v:warningmsg : trim(captured,"\\n")))', 'call add(errors,v:errmsg)', 'call add(captures,Bytes(captured))', 'call add(warnings,v:warningmsg)']
            body += ['let result={"text":join(getline(1,"$"),"\\n"),"cursor":getpos(".")[1:2],"register_bytes":{},"marks":{},"options":{},"byte_command_output":reports}']
            for register in registers:
                body += ['let result.register_bytes[' + quote(register) + ']=[Bytes(getreg(' + quote(register) + ')),getregtype(' + quote(register) + ')]']
            for mark in marks:
                body += ['let result.marks[' + quote(mark) + ']=getpos(' + quote("'" + mark) + ')[1:2]']
            for option in options:
                value = lambda scope: ('Bytes(&' + scope + ':' + option + ')' if option in ['srr', 'shq', 'sh', 'ambw'] else '&' + scope + ':' + option)
                body += ['let result.options[' + quote(option) + ']={"local":' + value('l') + ',"global":' + value('g') + '}']
            body += ['call writefile([json_encode(result)],' + quote(result) + ')',
                'call writefile([json_encode(errors)],' + quote(case / 'native-errors.json') + ')',
                'call writefile([json_encode({"captures":captures,"warnings":warnings})],' + quote(case / 'native-reports.json') + ')', 'qa!']
            script.write_text('\n'.join(body) + '\n')
            master, slave = pty.openpty()
            fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
            before = termios.tcgetattr(slave)
            native_raw = bytearray()
            native_run = subprocess.Popen([str(reference), '-Nu', 'NONE', '-N', '-n', '-i', 'NONE',
                                           str(source), '-S', str(script)], stdin=slave, stdout=slave, stderr=slave,
                                          env={**environment, 'TERM': 'xterm-256color'})
            try:
                deadline = time.monotonic() + 10
                while native_run.poll() is None:
                    assert time.monotonic() < deadline, name
                    if select.select([master], [], [], .01)[0]:
                        try: native_raw.extend(os.read(master, 65536))
                        except OSError: break
                native_run.wait(timeout=max(.01, deadline - time.monotonic()))
                native_restored = termios.tcgetattr(slave) == before
                assert native_run.returncode == 0 and native_restored, (name, native_run.returncode)
            finally:
                if native_run.poll() is None: native_run.kill(); native_run.wait()
                (case / 'native-raw').write_bytes(native_raw)
                os.close(master)
                os.close(slave)
            native = json.loads(result.read_text())
            native_file = list(source.read_bytes())
            source.write_bytes(case_initial)
            program.write_text(json.dumps({'commands': [], 'keys': ' ' if name == 'pager' else '', 'byte_commands': [list(command) for command in commands],
                'observed_options': options, 'observe_option_bytes': True, 'observe_register_bytes': True, 'byte_times': times}))
            rust_run = subprocess.run([str(root / 'target/debug/examples/ex-driver'), str(source), str(program), '--commands'],
                                      capture_output=True, text=True, timeout=10, env=environment)
            (case / 'rust-stdout').write_text(rust_run.stdout)
            (case / 'rust-stderr').write_text(rust_run.stderr)
            assert rust_run.returncode == 0, (name, rust_run.returncode, rust_run.stderr)
            rust = json.loads(rust_run.stdout)
            rust_file = list(source.read_bytes())
            differences = [key for key in native if native[key] != rust.get(key)]
            if native_file != rust_file or native_file != list(case_initial):
                differences.append('file')
            rows.append({'name': name, 'commands': [list(command) for command in commands], 'native': native, 'rust': rust,
                'native_file': native_file, 'rust_file': rust_file, 'native_exit': native_run.returncode, 'native_restored': native_restored, 'native_raw': list(native_raw),
                'native_reports': json.loads((case / 'native-reports.json').read_text()),
                'rust_exit': rust_run.returncode, 'native_errors': json.loads((case / 'native-errors.json').read_text()), 'differences': differences})
            output.write_text(json.dumps(rows))
            print(name, differences, flush=True)
        assert not any(row['differences'] for row in rows)
    except BaseException:
        archive_parent = None if output.parent.resolve().is_relative_to(fixture) else output.parent
        shutil.copytree(fixture, Path(tempfile.mkdtemp(prefix='ex-option-bytes-failure-', dir=archive_parent)), dirs_exist_ok=True)
        raise
    finally:
        output.write_text(json.dumps(rows))
