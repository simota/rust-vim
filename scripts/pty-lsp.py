#!/usr/bin/env python3
"""実行ファイルと模擬LSPサーバで補完、診断、移動、整形、シンボル検索を確認する。"""
import fcntl
import json
import os
from pathlib import Path
import pty
import re
import select
import struct
import subprocess
import sys
import tempfile
import termios
import time

from pty_wait import wait_for_exit

ROOT = Path(__file__).resolve().parents[1]
BINARY = Path(os.environ.get('RV_BIN', ROOT / 'target/debug/rust-vim')).resolve()
ANSI = re.compile(rb'\x1b\[[0-?]*[ -/]*[@-~]')
SERVER = r'''
import json
import os
import sys
from pathlib import Path

encoding = os.environ['RV_LSP_TEST_ENCODING']
quickfix = os.environ.get('RV_LSP_TEST_QUICKFIX') == '1'
formatting = os.environ.get('RV_LSP_TEST_FORMATTING') == '1'
log = Path(os.environ['RV_LSP_TEST_LOG'])
def event(message):
    with log.open('a', encoding='utf8') as output:
        print(json.dumps(message), file=output, flush=True)

def send(payload):
    message = json.dumps(dict(jsonrpc='2.0', **payload), ensure_ascii=False).encode()
    sys.stdout.buffer.write(f'Content-Length: {len(message)}\r\n\r\n'.encode() + message)
    sys.stdout.buffer.flush()

def response(request, value):
    send(dict(id=request['id'], result=value))

pending = None
completions = []
format_source = ''
while True:
    headers = {}
    while (line := sys.stdin.buffer.readline()) != b'\r\n':
        if not line:
            sys.exit(0)
        name, value = line.decode('ascii').split(':', 1)
        headers[name.lower()] = value.strip()
    message = json.loads(sys.stdin.buffer.read(int(headers["content-length"])))
    method = message.get('method')
    event(message)
    if method == 'initialize':
        caps = dict(hoverProvider=True, completionProvider={},
                    referencesProvider=True, definitionProvider=True,
                    documentSymbolProvider=True, workspaceSymbolProvider=dict(resolveProvider=True),
                    renameProvider=True, codeActionProvider=dict(resolveProvider=True),
                    executeCommandProvider=dict(commands=['applyFix']),
                    documentFormattingProvider=True, documentRangeFormattingProvider=True,
                    textDocumentSync=dict(openClose=True, change=1 if formatting else 2))
        if encoding == 'utf-8':
            caps["positionEncoding"] = encoding
        response(message, dict(capabilities=caps))
    elif method == 'textDocument/didOpen' and quickfix:
        document = message['params']['textDocument']
        first = document['text'].startswith('😀')
        column = (4 if first else 3) if encoding == 'utf-8' else (2 if first else 1)
        def diagnostic(severity, message):
            start = dict(line=0, character=column)
            end = dict(line=0, character=column + 6)
            return dict(range=dict(start=start, end=end), severity=severity, message=message)
        send(dict(method='textDocument/publishDiagnostics', params=dict(
            uri=document['uri'], version=document['version'], diagnostics=[
                diagnostic(1 if first else 2, 'QfFirst' if first else 'QfSecond'),
                diagnostic(4, 'QfHint'),
            ])))
    elif method == 'textDocument/didOpen' and formatting:
        format_source = message['params']['textDocument']['text']
    elif method == 'textDocument/didChange' and formatting:
        format_source = message['params']['contentChanges'][0]['text']
    elif method in ('textDocument/formatting', 'textDocument/rangeFormatting'):
        assert message['params']['options'] == dict(tabSize=3, insertSpaces=True)
        lines = range(3)
        if method.endswith('/rangeFormatting'):
            assert message['params']['range'] == dict(start=dict(line=1, character=0),
                                                     end=dict(line=1, character=8 if encoding == 'utf-8' else 6))
            lines = range(1, 2)
        edits = []
        for line in lines:
            text = format_source.splitlines()[line]
            if '  ' in text:
                prefix = text[:text.index('  ')]
                width = len(prefix.encode()) if encoding == 'utf-8' else len(prefix.encode('utf-16-le')) // 2
                edits.append(dict(range=dict(start=dict(line=line, character=width),
                                             end=dict(line=line, character=width + 2)),
                                  newText=' '))
        if method == 'textDocument/formatting':
            eof = dict(line=2, character=len(format_source.splitlines()[2]))
            edits.append(dict(range=dict(start=eof, end=eof), newText='\r\n'))
        response(message, edits)
    elif method == 'textDocument/documentSymbol':
        line_end = 10 if encoding == 'utf-8' else 8
        start = 4 if encoding == 'utf-8' else 2
        def span(a, b):
            return dict(start=dict(line=0, character=a), end=dict(line=0, character=b))
        child = dict(name='OutlineChild', kind=6, range=span(0, line_end),
                     selectionRange=span(start, line_end))
        response(message, [dict(name='OutlineParent', kind=5, range=span(0, line_end),
                                selectionRange=span(0, start), children=[child])])
    elif method == 'workspace/symbol':
        assert message['params']['query'] == 'test query'
        def symbol(name, path, start):
            return dict(name=name, kind=12, containerName='module',
                        location=dict(uri=path.as_uri(),
                                      range=dict(start=dict(line=0, character=start),
                                                 end=dict(line=0, character=start + 6))))
        target = symbol('WorkspaceTarget', log.parent / 'other file.rs',
                        3 if encoding == 'utf-8' else 1)
        target['data'] = target['location'].pop('range')
        response(message, [
            symbol('OtherTarget', log.parent / 'sample name.rs', 4 if encoding == 'utf-8' else 2),
            target,
        ])
    elif method == 'workspaceSymbol/resolve':
        target = message['params']
        target['location']['range'] = target['data']
        response(message, target)
    elif method == 'textDocument/rename':
        params = message['params']
        def edit(start, text):
            return dict(range=dict(start=dict(line=0, character=start),
                                   end=dict(line=0, character=start + 6)), newText=text)
        assert params['position'] == dict(line=0, character=4 if encoding == 'utf-8' else 2)
        response(message, dict(changes={
            params['textDocument']['uri']: [edit(params['position']['character'], params['newName'])],
            (log.parent / 'other file.rs').as_uri(): [edit(2 if encoding == 'utf-8' else 1, params['newName'])],
        }))
    elif method == 'textDocument/codeAction':
        params = message['params']
        assert params['range']['start'] == dict(line=0, character=0)
        assert params['context']['triggerKind'] == 1
        uri = params['textDocument']['uri']
        response(message, [dict(title='Correct the spelling', kind='quickfix',
                                isPreferred=True, data=dict(uri=uri),
                                command=dict(title='Apply fix', command='applyFix', arguments=[uri])),
                           dict(title='Unavailable repair', kind='quickfix',
                                disabled=dict(reason='Needs another tool'))])
    elif method == 'codeAction/resolve':
        action = message['params']
        assert action['title'] == 'Correct the spelling'
        start = 4 if encoding == 'utf-8' else 2
        edit = dict(range=dict(start=dict(line=0, character=start),
                               end=dict(line=0, character=start + 7)), newText='checked')
        action['edit'] = dict(changes={action['data']['uri']: [edit]})
        response(message, action)
    elif method == 'workspace/executeCommand':
        assert message['params']['command'] == 'applyFix'
        action_command = message
        start = 4 if encoding == 'utf-8' else 2
        replacement = dict(range=dict(start=dict(line=0, character=start),
                                      end=dict(line=0, character=start + 7)), newText='fixed')
        send(dict(id='apply-text', method='workspace/applyEdit', params=dict(
            edit=dict(changes={message['params']['arguments'][0]: [replacement]}))))
    elif method is None and message['id'] == 'apply-text':
        assert message['result'] == dict(applied=True)
        response(action_command, None)
    elif method in ('textDocument/references', 'textDocument/definition'):
        uri = message['params']['textDocument']['uri']
        def location(target, column):
            return dict(uri=target, range=dict(start=dict(line=0, character=column),
                                               end=dict(line=0, character=column + 6)))
        first = location(uri, 4 if encoding == 'utf-8' else 2)
        second = location((log.parent / 'other file.rs').as_uri(), 3 if encoding == 'utf-8' else 1)
        response(message, [first, first, second])
    elif method == 'textDocument/hover':
        if quickfix:
            response(message, {"contents": {"kind":"plaintext","value":"QFREADY"}})
        elif pending is None:
            pending = message
        else:
            response(message, {"contents": {"kind":"plaintext","value":"LSP 新しい応答"}})
    elif method == 'textDocument/didChange' and pending is not None:
        response(pending, {"contents": {"kind":"plaintext","value":"STALE-RESPONSE"}})
    elif method == 'textDocument/completion':
        completions.append(message)
        if len(completions) in (2, 4):
            response(completions[-2], [{"label": "OBSOLETE-CANDIDATE"}])
            def position(column):
                return dict(line=0, character=column)
            start = position(4 if encoding == 'utf-8' else 2)
            end = message['params']['position']
            label = 'choose namespace' if len(completions) == 2 else 'refined result'
            items = [dict(label=label, sortText='02', textEdit=dict(
                insert=dict(start=start, end=end),
                replace=dict(start=start, end=position(end['character'] + 1)),
                newText='namespace'),
                additionalTextEdits=[dict(range=dict(start=position(0), end=position(0)),
                                          newText='use helpers;\n')])]
            if len(completions) == 2:
                items += [
                    dict(label='nameLong', sortText='01', insertText='name_long'),
                    dict(label='unsupported snippet', insertText='$1', insertTextFormat=2),
                ]
            response(message, dict(isIncomplete=False, items=items))
    elif method == 'shutdown':
        response(message, None)
    elif method == 'exit':
        sys.exit(0)
'''


def check(encoding, scenario='editing'):
    quickfix = scenario == 'diagnostics'
    locations = scenario == 'locations'
    formatting = scenario == 'formatting'
    symbols = scenario == 'symbols'
    refactor = scenario == 'refactor'
    final_eol = '\r\n' if encoding == 'utf-8' else ''
    with tempfile.TemporaryDirectory(prefix='rv-lsp-') as directory:
        root = Path(directory)
        source = root / 'sample name.rs'
        source.write_bytes(('😀broken\n' if quickfix or locations or symbols or refactor else '😀name\n').encode())
        if formatting:
            source.write_bytes(('😀  one\r\n猫  two\r\nkeep  two' + final_eol).encode())
        second = root / ('other file.rs' if locations or symbols or refactor else 'second.rs')
        if refactor:
            second.write_bytes(b'\xe9broken\rkeep\r')
        elif quickfix or locations or symbols:
            second.write_bytes('猫broken\n'.encode())
        server = root / 'server'
        server.write_text(f'#!{sys.executable}\n' + SERVER)
        server.chmod(0o700)
        log = root / 'messages.jsonl'
        master, slave = pty.openpty()
        rows = 16 if locations or symbols else 24
        columns = 64 if locations else 80
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', rows, columns, 0, 0))
        before = termios.tcgetattr(slave)
        child = subprocess.Popen(
            [BINARY, '-u', 'NONE', source.name, *([second.name] if quickfix else [])],
            cwd=root, stdin=slave,
            stdout=slave, stderr=slave,
            env={**os.environ, 'TERM': 'xterm-256color', 'HOME': directory, 'TMPDIR': directory,
                 'RUST_VIM_LSP_SERVER': str(server), 'RV_LSP_TEST_LOG': str(log),
                 'RV_LSP_TEST_ENCODING': encoding, 'RV_LSP_TEST_QUICKFIX': str(int(quickfix)),
                 'RV_LSP_TEST_FORMATTING': str(int(formatting)),
                 'LC_ALL':'C.UTF-8'},
        )
        output = bytearray()

        def messages():
            return [
                json.loads(line) for line in log.read_bytes().splitlines(keepends=True)
                if line.endswith(b'\n')
            ] if log.exists() else []

        def count(method):
            return sum(message.get('method') == method for message in messages())

        def compact_output():
            return ANSI.sub(b'', output).replace(b' ', b'')

        def until(predicate):
            deadline = time.monotonic() + 10
            while time.monotonic() < deadline and child.poll() is None:
                if select.select([master], [], [], .05)[0]:
                    output.extend(os.read(master, 65536))
                if predicate():
                    return
            raise AssertionError((encoding, messages(), ANSI.sub(b'', output)[-1000:]))

        try:
            until(lambda: count('textDocument/didOpen') == 1)
            if symbols:
                os.write(master, b':lspsymbols\r')
                until(lambda: b'[method] OutlineParent / OutlineChild' in ANSI.sub(b'', output))
                os.write(master, b'j\r:lspworkspace test query\r')
                until(lambda: b'| [function] module / WorkspaceTarget' in ANSI.sub(b'', output))
                assert count('textDocument/didOpen') == 1
                assert count('workspaceSymbol/resolve') == 1
                os.write(master, b':Cfilter /WorkspaceTarget/\r\rx:update\r')
                until(lambda: second.read_bytes() == '猫roken\n'.encode())
                assert source.read_bytes() == '😀broken\n'.encode()
                os.write(master, b':qa\r')
                assert wait_for_exit(child, master, output, timeout=10) == 0
                assert termios.tcgetattr(slave) == before
                return
            if refactor:
                os.write(master, b':set fileencodings=utf-8,latin1 fileformats=mac\rl:lsprename renamed\r')
                until(lambda: '2 件のバッファを変更しました'.encode() in ANSI.sub(b'', output))
                assert source.read_bytes() == '😀broken\n'.encode()
                assert second.read_bytes() == b'\xe9broken\rkeep\r'
                os.write(master, b':wall\r')
                until(lambda: source.read_bytes() == '😀renamed\n'.encode()
                      and second.read_bytes() == b'\xe9renamed\rkeep\r')
                os.write(master, b':lspactions\r')
                until(lambda: b'Correctthespelling' in compact_output()
                      and b'Needsanothertool' in compact_output())
                os.write(master, b'\r:lspaction 2\r')
                until(lambda: b'LSP:Needsanother' in compact_output())
                assert count('codeAction/resolve') == 0
                os.write(master, b':lspaction 1\r')
                until(lambda: 'コードアクションを実行しました'.encode() in ANSI.sub(b'', output))
                assert count('codeAction/resolve') == 1
                assert count('workspace/executeCommand') == 1
                seen = messages()
                change = next(index for index, message in enumerate(seen)
                              if message.get('method') == 'textDocument/didChange'
                              and message['params']['contentChanges'][0]['text'] == '😀checked')
                command = next(index for index, message in enumerate(seen)
                               if message.get('method') == 'workspace/executeCommand')
                assert change < command
                os.write(master, b':update\r')
                until(lambda: source.read_bytes() == '😀fixed\n'.encode())
                assert second.read_bytes() == b'\xe9renamed\rkeep\r'
                os.write(master, b':qa\r')
                assert wait_for_exit(child, master, output, timeout=10) == 0
                assert termios.tcgetattr(slave) == before
                return
            if formatting:
                original = source.read_bytes()
                selected = ('😀  one\r\n猫 two\r\nkeep  two' + final_eol).encode()
                formatted = ('😀 one\r\n猫 two\r\nkeep two' + final_eol).encode()
                os.write(master, b':setlocal shiftwidth=3 expandtab\r:lspformatcheck\r')
                until(lambda: '整形が必要です'.encode() in ANSI.sub(b'', output))
                assert source.read_bytes() == original
                assert count('textDocument/didChange') == 0
                os.write(master, b'2GV:lspformat\r')
                until(lambda: count('textDocument/didChange') == 1)
                os.write(master, b':update\r')
                until(lambda: source.read_bytes() == selected)
                os.write(master, b':lspformat\r')
                until(lambda: count('textDocument/didChange') == 2)
                os.write(master, b':update\r')
                until(lambda: source.read_bytes() == formatted)
                os.write(master, b'u:update\r')
                until(lambda: source.read_bytes() == selected)
                os.write(master, b'\x12:update\r')
                until(lambda: source.read_bytes() == formatted)
                os.write(master, b':qa\r')
                assert wait_for_exit(child, master, output, timeout=10) == 0
                assert termios.tcgetattr(slave) == before
                return
            if locations:
                os.write(master, b'l:lspreferences\r')
                until(lambda: b'| reference' in ANSI.sub(b'', output)
                      and b'other file.rs' in ANSI.sub(b'', output))
                assert count('textDocument/didOpen') == 1
                os.write(master, b'\r:lspdefinition!\r')
                until(lambda: count('textDocument/definition') == 1
                      and b'| definition' in ANSI.sub(b'', output))
                os.write(master, b':colder\r:cnext\rx:update\r')
                until(lambda: second.read_bytes() == '猫roken\n'.encode())
                os.write(master, b':cnewer\r:cfirst\rx:update\r')
                until(lambda: source.read_bytes() == '😀roken\n'.encode())
                os.write(master, b':qa\r')
                assert wait_for_exit(child, master, output, timeout=10) == 0
                assert termios.tcgetattr(slave) == before
                return
            if quickfix:
                os.write(master, b':set hidden | next\r')
                until(lambda: count('textDocument/didOpen') == 2)
                os.write(master, b':lsphover\r')
                until(lambda: b'QFREADY' in ANSI.sub(b'', output))
                os.write(master, b'\r:lspquickfix warning | copen\r')
                until(lambda: all(name in ANSI.sub(b'', output) for name in [b'QfFirst', b'QfSecond']))
                assert b'QfHint' not in ANSI.sub(b'', output)
                os.write(master, b'\r:silent cdo s/broken/fixed/ | update\r')
                until(lambda: source.read_bytes() == '😀fixed\n'.encode()
                      and second.read_bytes() == '猫fixed\n'.encode())
                os.write(master, b':qa\r')
                assert wait_for_exit(child, master, output, timeout=10) == 0
                assert termios.tcgetattr(slave) == before
                return
            os.write(master, b'l:lsphover\r')
            until(lambda: count('textDocument/hover') == 1)
            os.write(master, b'A!\x1b0l')
            until(lambda: count('textDocument/didChange') == 1)
            os.write(master, b':lsphover\r')
            until(lambda: '新しい応答'.encode() in ANSI.sub(b'', output))
            assert b'STALE-RESPONSE' not in ANSI.sub(b'', output)
            os.write(master, b'\r$i\x18\x0f')
            until(lambda: count('textDocument/completion') == 1)
            os.write(master, b'\x1b$i\x18\x0f')
            until(lambda: b'choose namespace' in ANSI.sub(b'', output))
            assert b'nameLong' in ANSI.sub(b'', output)
            assert b'unsupported snippet' not in ANSI.sub(b'', output)
            os.write(master, b's')
            until(lambda: count('textDocument/completion') == 3)
            os.write(master, b'p')
            until(lambda: b'refined result' in ANSI.sub(b'', output))
            assert b'OBSOLETE-CANDIDATE' not in ANSI.sub(b'', output)
            os.write(master, b'\r\x1b:wq\r')
            assert wait_for_exit(child, master, output, timeout=10) == 0
            assert termios.tcgetattr(slave) == before
            assert source.read_bytes() == 'use helpers;\n😀namespace!\n'.encode()
            sent = messages()
            assert sent[0]['params']['capabilities']['general']['positionEncodings'] == ['utf-8', 'utf-16']
            assert sent[2]['params']['textDocument']['uri'].endswith('sample%20name.rs')
            positions = [m['params']['position']['character'] for m in sent if m['method'] == 'textDocument/hover']
            assert positions == ([4, 4] if encoding == 'utf-8' else [2, 2]), positions
            changes = [m for m in sent if m['method'] == 'textDocument/didChange']
            assert changes[0]['params']['contentChanges'][0]['text'] == '😀name!'
            requests = [m for m in sent if m['method'] == 'textDocument/completion']
            completion = [m['params'] for m in requests]
            assert [p['position']['character'] for p in completion] == (
                [8, 8, 9, 10] if encoding == 'utf-8' else [6, 6, 7, 8]
            ), completion
            assert all(p['context'] == {'triggerKind': 1} for p in completion)
            cancels = [m['params']['id'] for m in sent if m['method'] == '$/cancelRequest']
            assert cancels == [requests[0]['id'], requests[2]['id']], cancels
            assert [m['method'] for m in sent[-3:]] == ['textDocument/didClose', 'shutdown', 'exit']
        finally:
            if child.poll() is None:
                child.kill()
                child.wait()
            os.close(master)
            os.close(slave)


for kind in ('utf-8', 'utf-16'):
    check(kind)
    print(f'{kind}: synced edits, ignored stale replies, displayed hover and completion, saved the selected edit')
    check(kind, 'diagnostics')
    print(f'{kind}: filtered diagnostics across loaded files, reviewed quickfix, and saved both edits')
    check(kind, 'locations')
    print(f'{kind}: reviewed reference and definition lists, restored both from history, and edited exact columns')
    check(kind, 'formatting')
    print(f'{kind}: checked, formatted a Visual range and the whole file, and saved CRLF through undo and redo')
    check(kind, 'symbols')
    print(f'{kind}: browsed nested file symbols, filtered project symbols, and saved at the selected location')
    check(kind, 'refactor')
    print(f'{kind}: renamed across files and saved the selected code action')
