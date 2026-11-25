#!/usr/bin/env python3
"""実行ファイルから模擬LSPサーバを起動し、UTF-8/UTF-16と旧応答の処理を確認する。"""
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
log = Path(os.environ['RV_LSP_TEST_LOG'])
def event(message):
    with log.open('a', encoding='utf8') as output:
        print(json.dumps(message), file=output, flush=True)

def response(request, value):
    message = json.dumps(dict(jsonrpc='2.0', id=request['id'], result=value), ensure_ascii=False).encode()
    sys.stdout.buffer.write(f'Content-Length: {len(message)}\r\n\r\n'.encode() + message)
    sys.stdout.buffer.flush()

pending = None
while True:
    headers = {}
    while (line := sys.stdin.buffer.readline()) != b'\r\n':
        if not line:
            sys.exit(0)
        name, value = line.decode('ascii').split(':', 1)
        headers[name.lower()] = value.strip()
    message = json.loads(sys.stdin.buffer.read(int(headers["content-length"])))
    method = message['method']
    event(message)
    if method == 'initialize':
        caps = dict(hoverProvider=True, textDocumentSync=dict(openClose=True, change=2))
        if encoding == 'utf-8':
            caps["positionEncoding"] = encoding
        response(message, dict(capabilities=caps))
    elif method == 'textDocument/hover':
        if pending is None:
            pending = message
        else:
            response(message, {"contents": {"kind":"plaintext","value":"LSP 新しい応答"}})
    elif method == 'textDocument/didChange' and pending is not None:
        response(pending, {"contents": {"kind":"plaintext","value":"STALE-RESPONSE"}})
    elif method == 'shutdown':
        response(message, None)
    elif method == 'exit':
        sys.exit(0)
'''


def check(encoding):
    with tempfile.TemporaryDirectory(prefix='rv-lsp-') as directory:
        root = Path(directory)
        source = root / 'sample name.rs'
        source.write_bytes('😀name\n'.encode())
        server = root / 'server'
        server.write_text(f'#!{sys.executable}\n' + SERVER)
        server.chmod(0o700)
        log = root / 'messages.jsonl'
        master, slave = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
        before = termios.tcgetattr(slave)
        child = subprocess.Popen(
            [BINARY, '-u', 'NONE', source.name], cwd=root, stdin=slave,
            stdout=slave, stderr=slave,
            env={**os.environ, 'TERM': 'xterm-256color', 'HOME': directory, 'TMPDIR': directory,
                 'RUST_VIM_LSP_SERVER': str(server), 'RV_LSP_TEST_LOG': str(log),
                 'RV_LSP_TEST_ENCODING': encoding, 'LC_ALL':'C.UTF-8'},
        )
        output = bytearray()

        def messages():
            return [
                json.loads(line) for line in log.read_bytes().splitlines(keepends=True)
                if line.endswith(b'\n')
            ] if log.exists() else []

        def count(method):
            return sum(message['method'] == method for message in messages())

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
            os.write(master, b'l:lsphover\r')
            until(lambda: count('textDocument/hover') == 1)
            os.write(master, b'A!\x1b0l')
            until(lambda: count('textDocument/didChange') == 1)
            os.write(master, b':lsphover\r')
            until(lambda: '新しい応答'.encode() in ANSI.sub(b'', output))
            assert b'STALE-RESPONSE' not in ANSI.sub(b'', output)
            os.write(master, b'\r:q!\r')
            assert wait_for_exit(child, master, output, timeout=10) == 0
            assert termios.tcgetattr(slave) == before
            assert source.read_bytes() == '😀name\n'.encode()
            sent = messages()
            assert sent[0]['params']['capabilities']['general']['positionEncodings'] == ['utf-8', 'utf-16']
            assert sent[2]['params']['textDocument']['uri'].endswith('sample%20name.rs')
            positions = [m['params']['position']['character'] for m in sent if m['method'] == 'textDocument/hover']
            assert positions == ([4, 4] if encoding == 'utf-8' else [2, 2]), positions
            changes = [m for m in sent if m['method'] == 'textDocument/didChange']
            assert changes[0]['params']['contentChanges'][0]['text'] == '😀name!'
            assert [m['method'] for m in sent[-3:]] == ['textDocument/didClose', 'shutdown', 'exit']
        finally:
            if child.poll() is None:
                child.kill()
                child.wait()
            os.close(master)
            os.close(slave)


for kind in ('utf-8', 'utf-16'):
    check(kind)
    print(f'{kind}: initialized, synced edits, ignored stale hover, displayed current hover, closed server')
