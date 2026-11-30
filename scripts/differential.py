#!/usr/bin/env python3
"""Vim 8.2をptyで打鍵し、同期エンジンと状態を比較する。"""
import argparse
import fcntl
import json
import os
from pathlib import Path
import pty
import select
import struct
import subprocess
import tempfile
import termios
import time


def vim_quote(value):
    return "'" + str(value).replace("'", "''") + "'"


def vim_state(initial, keys, directory, initial_marks=None, initial_registers=None, observed_registers="", file_history=None, script_input=None, observed_marks="", clear_observation_range=False):
    source, ready, output = (directory / name for name in ('input', 'ready', 'state.json'))
    source.write_text(initial)
    vim_source = directory / 'vim-input'
    vim_source.write_text(initial + ('\n' if initial else ''))
    mark_commands = []
    for path in file_history or []:
        mark_commands.append(f"execute 'edit ' . fnameescape({vim_quote(path)})")
    for name, text, kind in initial_registers or []:
        value = text.split('\n') if kind.startswith('\x16') else text
        mark_commands.append(f'call setreg({vim_quote(name)}, {json.dumps(value, ensure_ascii=False)}, {json.dumps(kind)})')
    for name, line, byte in initial_marks or []:
        mark_commands.append(f'call setpos("\'{name}", [0,{line+1},{byte+1},0])')
    if script_input is not None:
        # nr2char(0)は空文字になるため、NULキーはVimのK_ZEROで配送する。
        expression = ' . '.join(r'"\x80\xffX"' if c == '\0' else
                                'nr2char(' + str(ord(c)) + ')' if ord(c) < 32 else vim_quote(c)
                                for c in 'normal! ' + script_input)
        mark_commands.append('execute ' + expression)
    mark_commands = ['-c', ' | '.join(mark_commands)] if mark_commands else []

    def wait_file(path, retry=None):
        deadline = time.monotonic() + 10
        last_sent = time.monotonic()
        while not path.exists() or not path.read_bytes().endswith(b'\n'):
            if process.poll() is not None:
                raise AssertionError(f'Vim exited: {process.returncode}')
            if time.monotonic() > deadline:
                raise TimeoutError(f'Vim output missing: {path}')
            if select.select([master], [], [], .01)[0]:
                os.read(master, 65536)
            # Ctrl-C may flush an observation command sent before Vim settles.
            if retry is not None and time.monotonic() - last_sent >= .25:
                os.write(master, retry)
                last_sent = time.monotonic()

    process = None
    master, slave = pty.openpty()
    try:
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
        process = subprocess.Popen(
            ['vim', '-u', 'NONE', '-N', '-n', '-i', 'NONE', '--cmd', 'set backspace=indent,eol,start',
             '-c', 'set encoding=utf-8', *mark_commands, '-c', f'call writefile(["ready"], {vim_quote(ready)})', str(vim_source)],
            stdin=slave, stdout=slave, stderr=slave,
            env={**os.environ, 'TERM': 'xterm-256color'})
        wait_file(ready)
        for key in keys:
            # CPR is consumed as a terminal response, separating Escape from SS3 prefixes
            # without a timeout that adds a recorded <Nop> in Vim's vgetorpeek().
            payload = b'\x1b\x1b[0;0R' if key == '\x1b' else key.encode()
            os.write(master, payload)
            # :normalや-sを使わず、別々の端末入力として配送する。
            time.sleep(.01)
        registers = '"0123456789-abcdefghijklmnopqrstuvwxyz' + observed_registers
        expression = "{'raw_lines':getline(1,'$'),'cursor':getpos('.')[1:2],'registers':{},'marks':{}}"
        retry_observation = '\x03' in keys
        command = ':\x15' if clear_observation_range else ':'
        if retry_observation:
            command += f'if !filereadable({vim_quote(output)}) | '
        command += 'let g:state=' + expression
        for register in registers:
            quoted = vim_quote(register)
            command += f' | let g:state.registers[{quoted}]=[getreg({quoted}),getregtype({quoted}),getreg({quoted},1,1)]'
        for name in 'abcdefghijklmnopqrstuvwxyz' + observed_marks:
            position = vim_quote("'" + name)
            command += f' | let g:state.marks[{vim_quote(name)}]=getpos({position})[1:2]'
        command += f' | call writefile([json_encode(g:state)],{vim_quote(output)})'
        if retry_observation:
            command += ' | endif'
        command += '\r'
        os.write(master, command.encode())
        wait_file(output, command.encode() if retry_observation else None)
        state = json.loads(output.read_text())
        # Vimの行内NLはファイル中のNUL。行配列から区別を保って採取する。
        state['text'] = '\n'.join(line.replace('\n', '\0') for line in state.pop('raw_lines'))
        for register, (text, kind, rows) in state['registers'].items():
            if register not in '.:/%#':
                text = '\n'.join(row.replace('\n', '\0') for row in rows)
                if kind == 'V':
                    text += '\n'
            state['registers'][register] = [text, kind]
        os.write(master, b':qa!\r')
        process.wait(timeout=5)
        assert process.returncode == 0
        return state
    finally:
        try:
            if process is not None and process.poll() is None:
                process.kill()
                process.wait()
        finally:
            os.close(master)
            os.close(slave)


def compare(initial, keys, known_deletion=None, initial_marks=None, initial_registers=None, observed_registers="", file_history=None, source=None, observed_marks=""):
    with tempfile.TemporaryDirectory(prefix='rust-vim-diff-') as temp:
        directory = Path(temp)
        paths = [str(directory) + '/' + name for name in file_history or []]
        for path in paths:
            Path(path).write_text(initial + ('\n' if initial else ''))
        expected = vim_state(initial, "" if source else keys, directory, initial_marks, initial_registers, observed_registers, paths, keys if source else None, observed_marks)
        key_file = directory / 'keys'
        key_file.write_text(keys)
        mark_file = directory / 'marks.json'
        mark_file.write_text(json.dumps(initial_marks or []))
        register_file = directory / 'registers.json'
        register_file.write_text(json.dumps(initial_registers or []))
        history_file = directory / 'history.json'
        history_file.write_text(json.dumps(paths))
        try:
            actual = json.loads(subprocess.check_output(
                [os.environ.get('RV_DIFF_DRIVER', 'target/debug/examples/diff-driver'), str(directory / 'input'), str(key_file), str(mark_file), str(register_file), observed_registers, str(history_file), source or "", observed_marks], text=True, timeout=10))
        except subprocess.CalledProcessError as error:
            raise AssertionError({'initial': initial, 'keys': repr(keys), 'driver_exit': error.returncode}) from error
        if known_deletion is not None:
            vim_deleted, rust_deleted = known_deletion
            assert keys == 'x'
            assert expected['text'] == initial[len(vim_deleted):]
            assert expected['cursor'] == [1, 1]
            for name in ['"', '-']:
                assert expected['registers'][name] == [vim_deleted, 'v']
                expected['registers'][name] = [rust_deleted, 'v']
            expected['text'] = initial[len(rust_deleted):]
        assert actual == expected, {'initial': initial, 'keys': repr(keys), 'vim': expected, 'rust-vim': actual}


def text_object_cases():
    groups = [
        (['', 'one  two.three', 'one\n\n two', '日本語 カタカナ', '\tfoo bar ', '  '],
         ['', 'l', '$', 'j'], ['', '2', '3'], ['iw', 'aw']),
        (['pre "a\\"b" post', '"one" xx "two"', 'pre ""  tail', 'odd "broken', '\\"a" tail', '"\u0301a"'],
         ['', 'l', '5l', '$'], ['', '2'], ['i"', 'a"']),
        (['x (a(b)c) y', '(\n  a\n  )', '()', 'x (a) (b)', '(a\\)b)', '(a( b)', '(\n\n)', '("a)b") tail', "(')') tail", '("a)b) tail', '("a\\\n)b") tail'],
         ['', 'l', '5l', '$', 'j'], ['', '2'], ['i(', 'a(']),
    ]
    return [(initial, prefix + op + count + obj + ('X\x1b' if op == 'c' else ''))
            for texts, prefixes, counts, objects in groups for initial in texts
            for prefix in prefixes for op in ['d', 'c', 'y']
            for count in counts for obj in objects]


def block_cases():
    puts = [(initial, prefix + '"a' + command, [['a', text, '\x16' + str(width)]])
            for initial in ['', 'abc\nx', 'abc\n\tx', 'abc\n日本', '日本\nabc', '\tabc\nx', 'ab\n\nc']
            for prefix in ['', 'l', '$'] for command in ['p', 'P', '2p', '2P']
            for text, width in [('X\nY', 2), ('X\n', 3), ('日\nx', 4), ('e\u0301\nz', 10),
                                ('\t\nx', 4), ('\t\nx', 12), ('\x01\nx', 3)]]
    appends = [(initial, keys, [['a', text, kind]])
               for initial in ['alpha\nbeta', '日本\n語'] for text in ['a', 'a\nb', '']
               for kind in ['v', 'V', '\x163'] for keys in ['"Ax', '"Ayy', '"Adw', '"Adj', '"Axp']]
    prepared = [('', keys, [['a', old, old_kind], ['A', new, new_kind]])
                for old in ['a', 'a\nb', ''] for old_kind in ['v', 'V', '\x162']
                for new in ['q', 'q\nr', ''] for new_kind in ['v', 'V', '\x163']
                for keys in ['', '"ap']]
    wrapped = [(initial, '79l"a' + command, [['a', 'X\nY', '\x162']])
               for initial in ['a' * 79 + '日x\nabc', 'a' * 79 + 'Xx\n' + 'b' * 79 + '語y',
                               'a' * 79 + '日x\n\tlast']
               for command in ['p', 'P', '2p', '2P']]
    return puts + appends + prepared + wrapped + [('abc', '"a999999999p', [['a', 'X', '\x163']])]


def readonly_cases():
    cases = []
    sessions = ['', 'iabc\x1b', 'iabc\x7f\x1b', 'a日語\x1b', 'OQ\x1b',
                'o\x1b', 'cc\x1b', 'iabc\rZ\x1b', 'iabc\x1bi\x1b', 'iA\x1baX\x1b']
    for initial in ['', 'one\ntwo', '日本 x\n z']:
        for session in sessions:
            for put in ['', '".p', '".P', '".2p', '".2P']:
                cases.append((initial, session + put, '.:/', None, None))
    for initial in ['', 'one\ntwo']:
        for command in [':foo\r', ':  foo  \r', ':foo\r:\r', ':foo\r:bar\x1b', ':  \r']:
            for put in ['', '":p', '":2P']:
                cases.append((initial, command + put, '.:/', None, None))
        for pattern in ['', 'find', 'a\nb', '日本', '\n']:
            for kind in ['v', 'V']:
                for prefix in ['', 'l', '$']:
                    for put in ['"/p', '"/P', '"/2p']:
                        cases.append((initial, prefix + put, '.:/', [['/', pattern, kind]], None))
        for register in '.:%/#':
            for operation in ['yy', 'dd', 'x', 'dw']:
                cases.append((initial, '"' + register + operation, '.:/%#', None, None))
        for history in [[], ['a'], ['a', 'b file'], ['a', 'b file', 'a'], ['a', 'a'], ['a', './a']]:
            for put in ['', '"%p', '"%P', '"#p', '"#P', '"%2p']:
                cases.append((initial, put, '.:/%#', None, history))
    for history in [['a'], ['a', 'b']]:
        for number in ['1', '2']:
            for put in ['"#p', '"#2P']:
                cases.append(('one', put, '.:/%#', [['#', number, 'v']], history))
    return cases


def case_runs():
    """main専用の全差分条件を、元の順序と呼び出し引数で列挙する。"""
    runs = []

    def add(*args, **kwargs):
        runs.append((args, kwargs))

    cases = [('', '\x1b'), ('hello world', '\x1b'), ('日本語\nsecond line', '\x1b'), ('', 'ihello\x1b'), ('tail', 'i日本語\x1b'), ('', 'ia\nb\x1b'), ('', 'iab\x7fc\x1b')]
    cases += [(initial, entry + 'X\x1b')
              for initial in ['', 'tail', '  tail', '日本語', 'one\ntwo', '  ']
              for entry in ['i', 'a', 'I', 'A', 'o', 'O']]
    cases += [('tail', 'A\x7fX\x1b'), ('', 'ia\n\x7fb\x1b'),
              ('tail', 'a\x7fX\x1b')]
    cases += [('', 'i\tX\x1b')]
    cases += [(initial, keys)
              for initial in ['', 'abcdef\nx\nabcdef', '日本語\nabcd', '  abc\n\n xyz', '\tabc\n0123456789', '  ']
              for keys in ['h', 'lll', 'llh', '$0', '^', 'jjk', 'lllljj', '$jj', 'G', 'Ggg', 'g\x1bl']]
    cases += [(initial, keys)
              for initial in ['', 'one two three', 'one,two...three', 'これは漢字カタカナです',
                              'one\n\ntwo', '  one \t two  ', 'a\n \n\nb', 'éà_x42 -- foo', '漢字abcひらがなカタカナ']
              for keys in ['w', 'ww', 'wwww', 'e', 'ee', 'eeee', '$b', '$bb', 'Gbbbb', 'web', 'wbe', 'llllb']]
    cases += [(initial, keys) for initial in ['a™b😀c', 'abc。漢字、かな'] for keys in ['www', 'eee', '$bbb']]
    cases += [(initial, keys)
              for initial in ['', 'abc', '日本語', 'e\u0301x', 'か\u3099x', 'a\nb', 'abc\n\ndef', '\tabc']
              for keys in ['x', 'xx', '$x', 'lx', 'Gx']]
    cases += [(initial, keys)
              for initial in ['', 'one two three four', 'abcde\nx\nabcde\n  tail',
                              '日e\u0301本語\n\t  tail', '  abc\n\n xyz']
              for keys in ['2l', '20l3h', '2j', 'G2k', '2$', '2$j', '2gg', '2G',
                           '20gg', '20G', '20$', 'Gl2$jk', '2w', '2e', 'G2b', '2x', 'l3x', '$20x']]
    cases += [(initial, keys)
              for initial in ['', 'abc', 'a\nb\nc', '  abc\n\n xyz', '日本\ne\u0301x\ntail', 'a\n', '  ', '\n']
              for keys in ['dd', '2dd', '99dd', 'Gdd', 'yy', '2yy', 'yyp', 'yyP',
                           '2yyG2p', 'ccX\x1b', '2ccX\x1b', 'Gcc\x1b',
                           '\"ayyj\"Add', '\"ayyj\"Ayy', '\"ax\"Ax', 'x\"bx',
                           'x\"\"x', '\"_dd', '\"_yy', '\"1dd\"2p']]
    cases += [(initial, prefix + op + motion + ('X\x1b' if op == 'c' else ''))
              for initial in ['', 'abc def', 'abc\ndef\nghi', '  abc\n\n xyz',
                              '日本語 abc\nひらがな', 'a\n', '\n', '  ']
              for prefix in ['', 'l']
              for op in ['d', 'c', 'y']
              for motion in ['h', 'l', '0', '^', '$', 'w', 'b', 'e', 'j', 'k', 'gg', 'G', '2w', '2e']]
    cases += [('abc def\nghi jkl\n日本語', prefix + op + motion + ('X\x1b' if op == 'c' else ''))
              for prefix in ['G', '$', 'jll'] for op in ['d', 'c', 'y']
              for motion in ['b', '0', 'gg', 'k', '2$', '2w', '2e', '9b']]
    cases += [('foo bar\nbaz', 'wdw'), ('foo bar\nbaz', 'w2dw'),
              ('a b c d e f g h', '2d3w'), ('foo bar', 'ecwX\x1b'),
              ('foo bar', 'eceX\x1b'), ('\na', 'j2cbX\x1b'),
              ('abc', 'l9yb'), ('日本語\nabcd', 'Glygg'),
              ('  日本\nx\nabcdef', '$jykk')]
    cases += [(initial, keys) for initial in ['\n  abc', '\n\tfoo']
              for keys in ['dw', 'cwX\x1b', 'yw', 'd2w', 'c2wX\x1b', 'y2w']]
    cases += [('(a\\\u0301)b)', 'di('), ('"a\\\u0301"b" tail', 'di"')]
    cases += [('x \u0301"y"', 'da"'), ('"y" \u0301x', 'da"'),
              ('("a)b") tail', 'di('), ('("a)b") tail', 'da(')]
    cases += [('前 "日本語" 後', 'ci"改\x1b'), ('前(日本(語)後)終', '5ldi('),
              ('x (a(b)c) y', '5l3di(')]
    cases += text_object_cases()
    for initial, keys in cases:
        add(initial, keys)
    for keys in ['iX\x1b', 'liX\x1b', 'x', 'lx', 'Onew\x1b', 'onew\x1b', 'i\n\x1b', 'ji\n\x1b']:
        add('abc\ndef', keys, initial_marks=[['a', 0, 1], ['b', 1, 1]])
    for initial in ['', 'abc\n', 'abc\n\n']:
        for keys in ['oX\x1b', 'OX\x1b', 'GoX\x1b', 'GOX\x1b']:
            add(initial, keys, initial_marks=[['a', 0, 0], ['b', initial.count('\n'), 0]])
    for keys in ['dd', '2dd', 'Gdd', 'cc\x1b', '2ccX\x1b', 'GccX\x1b',
                 'yyp', 'yyP', '2yyG2p', '\"ayyj\"Add', '\"ax\"Ax', '\"_dd', '99dd', 'ddp']:
        add('abc\ndef\nghi', keys, initial_marks=[['a', 0, 1], ['b', 1, 1], ['c', 2, 1]])
    for keys in ['dw', 'd2w', 'de', 'd2e', 'cwX\x1b', 'c2wX\x1b',
                 'jdb', '$d0', 'Gdgg', 'Gyk', 'jlygg', 'dj', 'dk', 'l2d3w', '\"adw', '\"A2dw']:
        add('abc def\nghi jkl\n日本語', keys, initial_marks=[['a', 0, 1], ['b', 1, 1], ['c', 2, 3]])
    for keys in ['diw', 'daw', 'ciwX\x1b', 'y2iw', 'di"', 'da"', 'ci"X\x1b', 'yi"',
                 'di(', 'da(', 'ci(X\x1b', 'ya(', '2di(', '5ldiw', '5lciwX\x1b', '$di"']:
        add('one "two" (abc\ndef) tail', keys,
                initial_marks=[['a', 0, 1], ['b', 1, 1], ['c', 0, 12]])
    for initial in ['', 'abc', '日本']:
        for text, kind in [('X', 'v'), ('X\nY', 'v'), ('\nX', 'v'), ('X\n', 'V')]:
            for keys in ['\"ap', '\"aP', '\"a2p']:
                add(initial, keys, initial_registers=[['a', text, kind]])
    for initial, marks in [('abc\n\tx\n日z', [['a', 0, 1], ['b', 1, 1], ['c', 2, 3]]),
                           ('a' * 79 + '日x\nabc', [['a', 0, 79], ['b', 1, 1], ['c', 0, 82]])]:
        for keys in ['"ap', '"aP', 'l"a2p', '$"aP', 'G"aP', '"Ax"aP']:
            add(initial, keys, initial_marks=marks, initial_registers=[['a', 'X\nY\nZ\n', '\x162']])
    block_fixtures = block_cases()
    for initial, keys, registers in block_fixtures:
        add(initial, keys, initial_registers=registers)
    readonly_fixtures = readonly_cases()
    for initial, keys, observed, registers, history in readonly_fixtures:
        add(initial, keys, initial_registers=registers, observed_registers=observed, file_history=history)
    add('🇯🇵x', 'x', ('🇯', '🇯🇵'))
    add('👨‍👩x', 'x', ('👨', '👨‍👩'))
    return runs


def selected_cases(cases, shard_index, shard_count):
    if not 1 <= shard_count <= len(cases):
        raise ValueError(f'case shard count must be between 1 and {len(cases)}')
    if not 0 <= shard_index < shard_count:
        raise ValueError('case shard index must be >= 0 and < case shard count')
    return [(index, case) for index, case in enumerate(cases) if index % shard_count == shard_index]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--case-shard-index', type=int, default=0)
    parser.add_argument('--case-shard-count', type=int, default=1)
    parser.add_argument('--list-cases', action='store_true', help='選択されたcase IDをJSONで出力する')
    args = parser.parse_args()
    cases = case_runs()
    try:
        selected = selected_cases(cases, args.case_shard_index, args.case_shard_count)
    except ValueError as error:
        parser.error(str(error))
    if args.list_cases:
        print(json.dumps([index for index, _ in selected]))
        return
    version = subprocess.check_output(['vim', '--version'], text=True).splitlines()[0]
    assert version.startswith('VIM - Vi IMproved 8.2 '), version
    for position, (index, (arguments, options)) in enumerate(selected, 1):
        compare(*arguments, **options)
        if position % 100 == 0:
            print(f'differential: {position}/{len(selected)} matched (case {index})', flush=True)
    print(f'differential: {len(selected)}/{len(cases)} cases matched; '
          f'case shard {args.case_shard_index + 1}/{args.case_shard_count} ({version})')


if __name__ == '__main__':
    main()
