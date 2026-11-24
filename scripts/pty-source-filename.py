#!/usr/bin/env python3
"""Compare filename variables and their diagnostics in a real terminal."""
import fcntl
import importlib.util
import json
import os
from pathlib import Path
import pty
import pwd
import select
import signal
import struct
import subprocess
import tempfile
import termios
import time

spec = importlib.util.spec_from_file_location('observer', Path(__file__).with_name('pty-global-read-report.py'))
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.OTHER = b'unused\n'
output = Path(os.environ.get('RV_SOURCE_FILENAME_PTY', 'target/source-filename-pty.json'))
output.parent.mkdir(parents=True, exist_ok=True)

def startup(native, command_line, variable_source, script, inputs, link, arguments=(), steps=(), history=None, use_default_history=False, variables=None):
    with tempfile.TemporaryDirectory(prefix='rv-source-file-') as directory:
        root = Path(directory)
        path = root / os.fsdecode(variable_source)
        path.parent.mkdir(exist_ok=True)
        path.write_bytes(script)
        for name, content in inputs.items():
            path = root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(content)
        capture = root / 'capture-args'
        if capture.is_file():
            capture.chmod(0o755)
        if link:
            (root / link[0]).symlink_to(root / link[1])
        if native:
            args = [report.VIM, '-N', '-n', '--noplugin']
            if not use_default_history:
                args.extend(('-i', history or 'NONE'))
        else:
            args = [report.BINARY]
            if history is not None:
                args.extend(('-i', history))
        args.extend(('-u', os.fsdecode(command_line)))
        args.extend(os.fsdecode(argument) for argument in arguments)
        master, slave = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
        initial = termios.tcgetattr(slave)
        def own_terminal():
            os.setsid()
            fcntl.ioctl(0, termios.TIOCSCTTY, 0)
        child_env = {**os.environ, 'TERM': 'xterm-256color', 'HOME': str(root), **(variables or {})}
        process = subprocess.Popen(args, cwd=root, stdin=slave, stdout=slave, stderr=slave,
                                   env=child_env, preexec_fn=own_terminal)
        data = bytearray()
        confirmations = 0
        observed_footers = []
        try:
            stop = time.monotonic() + 10
            while process.poll() is None:
                if select.select([master], [], [], .05)[0]:
                    try:
                        data.extend(os.read(master, 65536))
                    except OSError:
                        if process.poll() is None:
                            raise
                plain = report.plain(data)
                shown = plain.count(b'Press ENTER or type command to continue')
                ready = False
                if steps:
                    marker = steps[0][0]
                    if isinstance(marker, bytes):
                        ready = marker in plain
                    elif marker.split(maxsplit=1)[0].encode() in plain:
                        screen = json.loads(subprocess.check_output([report.SCREEN], input=bytes(data), timeout=10))
                        footer = ''.join(screen['footer']).rstrip()
                        ready = marker in footer
                        if ready:
                            observed_footers.append(footer)
                if ready and process.poll() is None:
                    os.write(master, steps[0][1])
                    steps = steps[1:]
                    confirmations = shown
                elif shown > confirmations and process.poll() is None:
                    os.write(master, b'\r')
                    confirmations = shown
                assert time.monotonic() < stop, (args,bytes(data[-1500:]))
            while select.select([master], [], [], 0)[0]:
                try:
                    data.extend(os.read(master, 65536))
                except OSError:
                    break
            witness = root/'captured'
            assert not steps, (args, steps, bytes(data[-1500:]))
            return {'exit':process.wait(),'restored':termios.tcgetattr(slave)==initial,
                    'captured':list(witness.read_bytes().replace(os.fsencode(root),b'<cwd>')) if witness.exists() else None,
                    'raw':list(data), 'observed_footers': observed_footers}
        finally:
            if process.poll() is None:
                process.send_signal(signal.SIGKILL)
                process.wait()
            os.close(master)
            os.close(slave)

default = b'folder space/init.vim'
cases = [
    ('read-source-path',default,default,b'0r <sfile>:h/payload.txt\nw! captured\nq!\n',
      {'folder space/payload.txt':b'PAYLOAD\n'},None,b'PAYLOAD\n\n'),
    ('same-line-after-read',default,default,b'" first\n0r <sfile>:h/payload.txt | 0r <slnum>.txt\nw! captured\nq!\n',
      {'folder space/payload.txt':b'PAYLOAD\n','2.txt':b'LINE TWO\n'},None,b'LINE TWO\nPAYLOAD\n\n'),
    ('source-file-line',default,default,b'" first\n0r <sflnum>.txt\nw! captured\nq!\n',
      {'2.txt':b'FIRST PHYSICAL LINE\n'},None,b'FIRST PHYSICAL LINE\n\n'),
    ('source-meta',default,default,b'" first\n!echo "<sfile>" "<slnum>" "<sflnum>" "<SID>" "<stack>" > captured\nq!\n',
      {},None,b'<cwd>/folder space/init.vim 2 2 <SNR>1_ <cwd>/folder space/init.vim[2]\n'),
    ('directory-link',b'linked/init.vim',b'real/init.vim',b'!echo "<sfile>" > captured\nq!\n',
      {},('linked','real'),b'<cwd>/real/init.vim\n'),
    ('file-link',b'linked.vim',b'real/init.vim',b'!echo "<sfile>" > captured\nq!\n',
      {},('linked.vim','real/init.vim'),b'<cwd>/linked.vim\n'),
    ('raw-name',b'raw\xff.vim',b'raw\xff.vim',b'!echo "<sfile>" > captured\nq!\n',{},None,b'<cwd>/raw\xff.vim\n'),
    ('continued-shell-line',default,default,
      b'" first\n!echo "<slnum>"\n  "\\ middle comment\n  \\ "<sfile>:t" > captured\nq!\n',
      {},None,b'2 init.vim\n'),
    ('continued-file-line',default,default,
      b'" first\n0r\n \\ <sflnum>.txt\nw! captured\nq!\n',
      {'2.txt':b'FIRST PHYSICAL LINE\n'},None,b'FIRST PHYSICAL LINE\n\n'),
    ('cpoptions-controlled-lines',default,default,
      b'set cpo+=C\n!echo first > captured\n \\ wrong >> captured\nset cpo-=C\n'
      b'!echo "<slnum>"\n \\ last >> captured\nq!\n',{},None,b'first\n5 last\n'),
]
rows = []
for label, config, path, script, inputs, link, expected in cases:
    row = {'name':label}
    for side,native in [('native',True),('rust',False)]:
        row[side] = startup(native,config,path,script,inputs,link)
    for side in ('native','rust'):
        assert row[side]['exit'] == 0 and row[side]['restored'], (label, side, row[side])
    row['differences'] = [field for field in ('exit','restored','captured') if row['native'][field]!=row['rust'][field]]
    assert bytes(row['native']['captured']) == expected, (label, row['native']['captured'], row['rust']['captured'])
    rows.append(row)
    output.write_text(json.dumps(rows))
    print(label,row['differences'],flush=True)

capture_script = b'#!/bin/sh\nprintf "%s\\000" "$@" > captured\n'
for label, arguments, script, steps, inputs, expected in [
    ('single-startup-argument', (b'a b.txt',), b'!./capture-args ##\nq!\n',
     (), {'capture-args': capture_script}, b'a b.txt\0'),
    ('raw-startup-arguments', (b'a b.txt', b'raw\xff.txt', b'tick`and\\slash.txt'),
     b'!./capture-args ##\nq!\n', (), {'capture-args': capture_script},
     b'a b.txt\0raw\xff.txt\0tick`and\\slash.txt\0'),
    ('read-combined-startup-name', (b'a b.txt', b'raw\xff[1].txt'),
     b'0r ##<.payload\nw! captured\nq!\n', (),
     {os.fsdecode(b'a b.txt raw\xff[1].payload'): b'COMBINED\n'}, b'COMBINED\nBODY\n'),
    ('complete-startup-glob', (b'a[1].txt',), b'',
     ((b'BODY', b':e ##\t'), (b'a1.txt', b'\r:w! captured\r:q!\r')),
     {'a1.txt': b'GLOB\n'}, b'GLOB\n'),
]:
    inputs = {os.fsdecode(argument): b'BODY\n' for argument in arguments} | inputs
    row = {'name': label}
    for side, native in [('native', True), ('rust', False)]:
        row[side] = startup(native, default, default, script, inputs, None, arguments, steps)
        assert row[side]['exit'] == 0 and row[side]['restored'], (label, side, row[side])
    row['differences'] = [
        side for side in ('native', 'rust') if row[side]['captured'] != list(expected)
    ]
    rows.append(row)
    output.write_text(json.dumps(rows))
    print(label, row['differences'], flush=True)

for token in ('<sfile>','<slnum>','<sflnum>','<SID>','<stack>','<afile>','<abuf>','<amatch>','#<1','#<-1'):
    case = (token,b'BODY\n',b'',f':read {token} | set number\r'.encode(),False)
    row = {'name':token}
    for side,native in [('native',True),('rust',False)]:
        row[side] = report.observe(case,b'',native,disable_viminfo=token.startswith('#<'))
        assert row[side]['exit']==0 and row[side]['restored']
        assert bytes(row[side]['source']) == bytes(row[side]['saved']) == b'BODY\n'
    row['differences'] = [field for field in ('post','acknowledged','source','saved','exit','restored')
                          if row['native'][field]!=row['rust'][field]]
    rows.append(row)
    output.write_text(json.dumps(rows))
    print(token,row['differences'],flush=True)

oldfiles = b'# File history\n*encoding=utf-8\n\n> raw\xff.txt\n\n> two space.txt\n\n> three.txt\n'
for label, history, script, steps, expected in [
    ('oldfile-read', 'history', b'', ((b'BODY', b':0r #<1\r:w! captured\r:q!\r'),), b'RAW\nBODY\n'),
    ('oldfile-default', None, b'', ((b'BODY', b':0r #<1\r:w! captured\r:q!\r'),), b'RAW\nBODY\n'),
    ('oldfile-viminfo-name', None, b"set vi='100,nother-history\n",
     ((b'BODY', b':0r #<1\r:w! captured\r:q!\r'),), b'THREE\nBODY\n'),
    ('oldfile-viminfo-explicit-priority', 'history', b"set vi='100,nother-history\n",
     ((b'BODY', b':0r #<1\r:w! captured\r:q!\r'),), b'RAW\nBODY\n'),
    ('oldfile-viminfofile-from-config', 'NONE', b'set vif=other-history\n',
     ((b'BODY', b':0r #<1\r:w! captured\r:q!\r'),), b'THREE\nBODY\n'),
    ('oldfile-viminfo-empty', 'history', b'set vi=\n',
     ((b'BODY', b':0r #<1\r'), ('E684: list index out of range: 1', b'\x0c:q!\r')), None),
    ('oldfile-viminfofile-bulk-reset', 'other-history', b'set all&\n',
     ((b'BODY', b':0r #<1\r:w! captured\r:q!\r'),), b'RAW\nBODY\n'),
    ('oldfile-negative', 'history', b'', ((b'BODY', b':0r #<-1\r:w! captured\r:q!\r'),), b'TWO\nBODY\n'),
    ('oldfile-shell', 'history', b'set shell=./capture-args\n',
     ((b'BODY', b':!echo #<1:t\r'), (b'ENTER or type command to continue', b'\r:q!\r')), b'-c\0echo raw\xff.txt\0'),
    ('oldfile-tab', 'history', b'', ((b'BODY', b':e #<2\t'), (b'space.txt', b'\r:w! captured\r:q!\r')), b'TWO\n'),
    ('oldfiles-deferred-until-after-config', 'history', b'!./capture-args #<1\n', ((b'BODY', b':q!\r'),), None),
]:
    inputs = {'history': oldfiles, '.viminfo': oldfiles, 'other-history': b'> three.txt\n',
              'start.txt': b'BODY\n', os.fsdecode(b'raw\xff.txt'): b'RAW\n',
              'two space.txt': b'TWO\n', 'three.txt': b'THREE\n', 'capture-args': capture_script}
    row = {'name': label}
    for side, native in [('native', True), ('rust', False)]:
        row[side] = startup(native, default, default, script, inputs, None, (b'start.txt',), steps, history,
                            use_default_history=history is None)
        assert row[side]['exit'] == 0 and row[side]['restored'], (label, side, row[side])
        if expected is None:
            error = 'E684: list index out of range: 1'
            assert (error.encode() in report.plain(bytes(row[side]['raw']))
                    or any(error in footer for footer in row[side]['observed_footers'])), (label, side)
    captured = None if expected is None else list(expected)
    row['differences'] = [side for side in ('native', 'rust') if row[side]['captured'] != captured]
    rows.append(row)
    output.write_text(json.dumps(rows))
    print(label, row['differences'], flush=True)

variables = {'RV_ARGUMENT_NAME': 'expanded', 'RV_ARGUMENT_UNSET': '',
             'RV_ARGUMENT_BYTES': os.fsdecode(b'raw\xff! name')}
for label, arguments, script, steps, inputs, expected in [
    ('argument-environment-read', (b'$RV_ARGUMENT_NAME.txt',),
     b'0r ##\nw! captured\nq!\n', (),
     {'$RV_ARGUMENT_NAME.txt': b'BODY\n', 'expanded.txt': b'ENV\n'}, b'ENV\nBODY\n'),
    ('argument-environment-repeated', (b'$RV_ARGUMENT_NAME.txt',),
     b"!./capture-args '##' '##<.payload'\nq!\n", (), {}, b'expanded.txt\0expanded.payload\0'),
    ('argument-environment-raw', (b'${RV_ARGUMENT_BYTES}.txt',),
     b"!./capture-args '##'\nq!\n", (), {}, b'raw\xff! name.txt\0'),
    ('argument-environment-unset', (b'$RV_ARGUMENT_UNSET.txt',),
     b"!./capture-args '##'\nq!\n", (), {}, b'$RV_ARGUMENT_UNSET.txt\0'),
    ('argument-environment-home', (b'first.txt', b'~/payload.txt'),
     b"!./capture-args '##'\nq!\n", (), {}, b'first.txt <cwd>/payload.txt\0'),
    ('argument-environment-completion', (b'$RV_ARGUMENT_NAME.txt',), b'',
     ((b'BODY', b':e ##\t'), (b'expanded.txt', b'\r:w! captured\r:q!\r')),
     {'$RV_ARGUMENT_NAME.txt': b'BODY\n', 'expanded.txt': b'ENV\n'}, b'ENV\n'),
]:
    inputs = {'capture-args': capture_script, **inputs}
    row = {'name': label}
    for side, native in [('native', True), ('rust', False)]:
        row[side] = startup(native, default, default, script, inputs, None, arguments, steps,
                            variables=variables)
        assert row[side]['exit'] == 0 and row[side]['restored'], (label, side, row[side])
    row['differences'] = [side for side in ('native', 'rust') if row[side]['captured'] != list(expected)]
    rows.append(row)
    output.write_text(json.dumps(rows))
    print(label, row['differences'], flush=True)

def shell_steps(token):
    return (
        (b'BODY', b":!./capture-args '" + token + b"'\r"),
        (b'ENTER or type command to continue', b'\r:q!\r'),
    )


history_entry = {'history': b'# File history\n*encoding=utf-8\n> $RV_ARGUMENT_NAME.txt\n'}
for label, arguments, script, steps, history, inputs, expected in [
    ('current-file-environment', (b'$RV_ARGUMENT_NAME.txt',), b'', shell_steps(b'%'), None,
     {'$RV_ARGUMENT_NAME.txt': b'BODY\n'}, b'expanded.txt\0'),
    ('oldfile-environment', (b'start.txt',), b'', shell_steps(b'#<1'), 'history',
     {'start.txt': b'BODY\n', **history_entry}, b'expanded.txt\0'),
    ('oldfile-environment-read', (b'start.txt',), b'',
     ((b'BODY', b':0r #<1\r:w! captured\r:q!\r'),), 'history',
     {'start.txt': b'BODY\n', 'expanded.txt': b'ENV\n', **history_entry}, b'ENV\nBODY\n'),
    ('argument-with-explicit-wildcard', (b'a[1]',), b'0r ##*.txt\nw! captured\nq!\n', (), None,
     {'a[1]': b'BODY\n', 'a1.txt': b'WILD\n'}, b'WILD\nBODY\n'),
]:
    inputs = {'capture-args': capture_script, **inputs}
    row = {'name': label}
    for side, native in [('native', True), ('rust', False)]:
        row[side] = startup(native, default, default, script, inputs, None, arguments, steps,
                            history=history, variables=variables)
        assert row[side]['exit'] == 0 and row[side]['restored'], (label, side, row[side])
    row['differences'] = [side for side in ('native', 'rust') if row[side]['captured'] != list(expected)]
    rows.append(row)
    output.write_text(json.dumps(rows))
    print(label, row['differences'], flush=True)

for label, token, argument, name, match, history in [
    ('current-file-wildcards', b'%', b'a[1]', b'a[1]', b'a1.txt', None),
    ('oldfile-wildcards', b'#<1', b'start.txt', b'raw\xff b[1]', b'raw\xff b1.txt', 'history'),
    ('oldfile-braces', b'#<1', b'start.txt', b'a{b,c}[1]', b'ab1.txt', 'history'),
]:
    for mode, suffix, expected in [('literal', b'', b'LITERAL\n'), ('glob', b'*.txt', b'WILD\n')]:
        inputs = {os.fsdecode(name): b'LITERAL\n', os.fsdecode(match): b'WILD\n'}
        if history is not None:
            inputs.update({'history': b'# File history\n*encoding=utf-8\n> ' + name + b'\n',
                           os.fsdecode(argument): b'BODY\n'})
        original = inputs[os.fsdecode(argument)].strip()
        steps = ((original, b':0r ' + token + suffix + b'\r:w! captured\r:q!\r'),)
        row = {'name': f'{label}-{mode}'}
        for side, native in [('native', True), ('rust', False)]:
            row[side] = startup(native, default, default, b'', inputs, None, (argument,), steps, history=history)
            assert row[side]['exit'] == 0 and row[side]['restored'], (label, side, row[side])
        expected_bytes = list(expected + inputs[os.fsdecode(argument)])
        row['differences'] = [side for side in ('native', 'rust') if row[side]['captured'] != expected_bytes]
        rows.append(row)
        output.write_text(json.dumps(rows))
        print(row['name'], row['differences'], flush=True)

case_directories = {'a|b/one.txt': b'LITERAL\n', 'a-prefix/one.txt': b'OTHER\n'}
for label, operand, argument, oldfile, script, candidates, expected, error in [
    ('pipe-glob-prefix', b'#<1*.txt', 'start.txt', b'a|b[1]', b'',
     {'a-unrelated.dat': b'PREFIX\n'}, b'PREFIX\nBODY\n', False),
    ('pipe-glob-suffix', b'#<1*.txt', 'start.txt', b'a|b[1]', b'',
     {'xb1.txt': b'SUFFIX\n', 'b1.txt.bak': b'OTHER\n'}, b'SUFFIX\nBODY\n', False),
    ('pipe-glob-multiple', b'#<1*.txt', 'start.txt', b'a|b[1]', b'',
     {'a-unrelated.dat': b'PREFIX\n', 'b1.txt': b'SUFFIX\n'}, b'BODY\n', True),
    ('pipe-glob-current', b'%*.txt', 'a|b[1]', None, b'',
     {'a|b1.txt': b'MATCH\n'}, b'BODY\n', True),
    ('pipe-glob-arguments', b'##*.txt', 'a|b[1]', None, b'',
     {'a|b1.txt': b'MATCH\n'}, b'MATCH\nBODY\n', False),
    ('pipe-glob-typed', br'a\|b[1]*.txt', 'start.txt', None, b'',
     {'a|b1.txt': b'MATCH\n', 'a-irrelevant.txt': b'OTHER\n'}, b'MATCH\nBODY\n', False),
    ('pipe-glob-literal-directory', b'#<1/*.txt', 'start.txt', b'a|b', b'',
     case_directories, b'LITERAL\nBODY\n', False),
    ('pipe-glob-wildignorecase-directory', b'#<1/*.txt', 'start.txt', b'a|b',
     b'set wic\n', case_directories, b'BODY\n', True),
    ('pipe-glob-fileignorecase-directory', b'#<1/*.txt', 'start.txt', b'a|b',
     b'set fic wic\n', case_directories, b'LITERAL\nBODY\n', False),
]:
    inputs = {argument: b'BODY\n', **candidates}
    history = 'history' if oldfile is not None else None
    if history is not None:
        inputs[history] = b'# File history\n*encoding=utf-8\n> ' + oldfile + b'\n'
    read = b':0r ' + operand + b'\r'
    save_and_quit = b':w! captured\r:q!\r'
    steps = ((b'BODY', read), ('E77: Too many file names', save_and_quit)) if error else ((b'BODY', read + save_and_quit),)
    row = {'name': label}
    for side, native in [('native', True), ('rust', False)]:
        result = startup(native, default, default, script, inputs, None, (os.fsencode(argument),), steps,
                         history=history)
        assert result['exit'] == 0 and result['restored'], (label, side, result)
        result['e77'] = (any('E77: Too many file names' in footer for footer in result['observed_footers'])
                         or b'E77:' in report.plain(bytes(result['raw'])) and not error)
        row[side] = result
    row['differences'] = [side for side in ('native', 'rust')
                          if row[side]['captured'] != list(expected) or row[side]['e77'] != error]
    rows.append(row)
    output.write_text(json.dumps(rows))
    print(label, row['differences'], flush=True)

for label, pattern, matching, literal in [
    ('glob-one-or-more', br'foo\+?.txt', 'fooooX.txt', 'foo+X.txt'),
    ('glob-capture', br'\(foo\)?.txt', 'fooX.txt', '(foo)X.txt'),
    ('glob-optional', br'foo\=?.txt', 'foX.txt', 'foo=X.txt'),
    ('glob-digit', br'item\d?.txt', 'item4X.txt', 'itemdX.txt'),
    ('glob-ignore-case-override', br'\cfoo?.txt', 'FooX.txt', 'cfooX.txt'),
    ('glob-backreference', br'fo\(o\)\1?.txt', 'foooX.txt', 'fo(o)1X.txt'),
    ('glob-space-class', br'foo\s?.txt', 'foo X.txt', 'foosX.txt'),
    ('glob-no-wildcard', br'foo\+.txt', 'foo+.txt', 'fooo.txt'),
    ('glob-literal-backslash', br'foo\\+?.txt', r'foo\+X.txt', 'foooX.txt'),
    ('glob-counted-repeat', br'ab\\\{2\}?.txt', 'abbX.txt', r'ab\{2}X.txt'),
    ('glob-literal-braces', br'ab\{2\}?.txt', 'ab{2}X.txt', 'abbX.txt'),
]:
    inputs = {'start.txt': b'BODY\n', matching: b'MATCH\n', literal: b'OTHER\n'}
    steps = ((b'BODY', b':0r ' + pattern + b'\r:w! captured\r:q!\r'),)
    row = {'name': label}
    for side, native in [('native', True), ('rust', False)]:
        result = startup(native, default, default, b'', inputs, None, (b'start.txt',), steps)
        assert result['exit'] == 0 and result['restored'], (label, side, result)
        row[side] = result
    row['differences'] = [side for side in ('native', 'rust')
                          if row[side]['captured'] != list(b'MATCH\nBODY\n')]
    rows.append(row)
    output.write_text(json.dumps(rows))
    print(label, row['differences'], flush=True)

account = pwd.getpwuid(os.getuid())
with tempfile.TemporaryDirectory(prefix='rv-user-home-') as directory:
    home_operand = os.fsencode('~' + account.pw_name + '/' + os.path.relpath(directory, account.pw_dir))
    (Path(directory) / 'payload.txt').write_bytes(b'NAMED HOME\n')
    (Path(directory) / 'case.TXT').write_bytes(b'FOLDED GLOB\n')
    (Path(directory) / os.fsdecode(b'raw\xff.txt')).write_bytes(b'RAW PATH\n')
    for label, operand, options, inputs, expected in [
        ('direct-user-home', home_operand + b'/payload.txt', b'', {}, b'NAMED HOME\n'),
        ('user-home-glob', home_operand + b'/case.*txt', b'set wic\n', {}, b'FOLDED GLOB\n'),
        ('user-home-raw', home_operand + b'/raw*.txt', b'', {}, b'RAW PATH\n'),
        ('escaped-user-home', br'\~' + os.fsencode(account.pw_name) + b'/file.txt', b'',
         {'~' + account.pw_name + '/file.txt': b'QUOTED\n'}, b'QUOTED\n'),
        ('unknown-user-home', b'~rv-no-such-user-e4fc58f/file.txt', b'',
         {'~rv-no-such-user-e4fc58f/file.txt': b'UNRESOLVED\n'}, b'UNRESOLVED\n'),
        ('numeric-user-home', b'~0/file.txt', b'', {'~0/file.txt': b'NUMERIC\n'}, b'NUMERIC\n'),
        ('embedded-user-home', b'dir/~' + os.fsencode(account.pw_name) + b'/file.txt', b'',
         {'dir/~' + account.pw_name + '/file.txt': b'EMBEDDED\n'}, b'EMBEDDED\n'),
        ('current-home-glob', b'~/case.*txt', b'set wic\n',
         {'case.TXT': b'CURRENT HOME\n'}, b'CURRENT HOME\n'),
    ]:
        row = {'name': label}
        script = b'set shell=/bin/false\n' + options
        steps = ((b'BODY', b':0r ' + operand + b'\r:w! captured\r:q!\r'),)
        for side, native in [('native', True), ('rust', False)]:
            result = startup(native, default, default, script,
                             {'start.txt': b'BODY\n', **inputs}, None, (b'start.txt',), steps)
            assert result['exit'] == 0 and result['restored'], (label, side, result)
            row[side] = result
        row['differences'] = [side for side in ('native', 'rust')
                              if row[side]['captured'] != list(expected + b'BODY\n')]
        rows.append(row)
        output.write_text(json.dumps(rows))
        print(label, row['differences'], flush=True)

for label, prefix, expected in [
    ('register-normalized-path', b'\x12', b'NORMALIZED\n'),
    ('register-literal-path', b'\x12\x12', b'ORIGINAL\n'),
    ('register-literal-control-o-path', b'\x12\x0f', b'ORIGINAL\n'),
]:
    initial = b'BODY\nraw\xff\n'
    inputs = {'start.txt': initial, os.fsdecode(b'raw\xff.txt'): b'ORIGINAL\n',
              'rawÿ.txt': b'NORMALIZED\n'}
    script = b'e ++enc=utf-8 ++bad=keep start.txt\n'
    keys = b'j0y$k0:0r .txt' + b'\x1b[D' * 4 + prefix + b'"\r:w! captured\r:q!\r'
    row = {'name': label}
    for side, native in [('native', True), ('rust', False)]:
        result = startup(native, default, default, script, inputs, None, steps=((b'BODY', keys),))
        assert result['exit'] == 0 and result['restored'], (label, side, result)
        row[side] = result
    row['differences'] = [side for side in ('native', 'rust')
                          if row[side]['captured'] != list(expected + initial)]
    rows.append(row)
    output.write_text(json.dumps(rows))
    print(label, row['differences'], flush=True)

row = {'name': 'register-literal-substitute-trailing-byte'}
for side, native in [('native', True), ('rust', False)]:
    trailing = b's/b/Y/g \xff\n'
    steps = (
        (b'BODY', b':s/a/X/\rj0y$k0:\x12\x12"\r'),
        ('E488: Trailing characters: <ff>', b':s\r:w! captured\r:q!\r'),
    )
    result = startup(native, default, default, b'e ++enc=utf-8 ++bad=keep start.txt\n',
                     {'start.txt': b'a a b BODY\n' + trailing}, None, steps=steps)
    assert result['exit'] == 0 and result['restored'], (side, result)
    row[side] = result
row['differences'] = [side for side in ('native', 'rust')
                      if row[side]['captured'] != list(b'X Y b BODY\n' + trailing)]
rows.append(row)
output.write_text(json.dumps(rows))
print(row['name'], row['differences'], flush=True)

for label, payload, prefix, command, filename in [
    ('register-backspace', b'X\x08Y', b'\x12', b'0r ', b'Y.txt'),
    ('register-literal-backspace', b'X\x08Y', b'\x12\x12', b'0r ', b'X\x08Y.txt'),
    ('register-nested', b'X\x12bY', b'\x12', b'0r ', b'XBBY.txt'),
    ('register-delete-prefix', b'X\x150r Y', b'\x12', b'abandoned ', b'Y.txt'),
    ('register-delete-word', '日本\x17Y'.encode(), b'\x12', b'0r ', b'Y.txt'),
]:
    initial = b'BODY\n' + payload + b'\nBB\n'
    inputs = {'start.txt': initial, os.fsdecode(filename): b'MATCH\n'}
    script = b'cnoremap X WRONG\n'
    keys = b'jj0"by$k0y$k0:' + command + prefix + b'".txt\r:w! captured\r:q!\r'
    row = {'name': label}
    for side, native in [('native', True), ('rust', False)]:
        result = startup(native, default, default, script, inputs, None, (b'start.txt',), ((b'BODY', keys),))
        assert result['exit'] == 0 and result['restored'], (label, side, result)
        row[side] = result
    row['differences'] = [side for side in ('native', 'rust')
                          if row[side]['captured'] != list(b'MATCH\n' + initial)]
    rows.append(row)
    output.write_text(json.dumps(rows))
    print(label, row['differences'], flush=True)

initial = b'BODY\n\x08x\n'
deleted = b'ODY\n\x08x\n'
for label, keys, expected in [
    ('empty-ex-typed-backspace', b':\x08x', deleted),
    ('empty-ex-typed-del-byte', b':\x7fx', deleted),
    ('empty-ex-after-delete', b':a\x08\x08x', deleted),
    ('nonempty-ex-cursor-zero', b':a\x1b[D\x08x', initial),
    ('empty-ex-control-w', b':\x17x', initial),
    ('empty-ex-register-backspace', b'j0y$k0:\x12"', deleted),
    ('empty-ex-literal-register', b'j0y$k0:\x12\x12"', initial),
    ('empty-search-backspace', b'/\x08x', deleted),
]:
    row = {'name': label}
    for side, native in [('native', True), ('rust', False)]:
        steps = ((b'BODY', keys + b'\x1b:w! captured\r:q!\r'),)
        result = startup(native, default, default, b'', {'start.txt': initial}, None, (b'start.txt',), steps)
        assert result['exit'] == 0 and result['restored'], (label, side, result)
        row[side] = result
    row['differences'] = [side for side in ('native', 'rust') if row[side]['captured'] != list(expected)]
    rows.append(row)
    output.write_text(json.dumps(rows))
    print(label, row['differences'], flush=True)

assert len(rows)==96 and not any(row['differences'] for row in rows)
