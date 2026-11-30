#!/usr/bin/env python3
"""global readの可変reportとACK後の全画面をNative/Mainで厳密に比較する。"""
import fcntl
import json
import os
from pathlib import Path
import pty
import re
import resource
import signal
import select
import shutil
import struct
import subprocess
import tempfile
import termios
import time

ROOT = Path(__file__).resolve().parents[1]
VIM = shutil.which('vim')
VERSION = subprocess.check_output([VIM, '--version'], text=True)
assert VERSION.startswith('VIM - Vi IMproved 8.2 ')
BINARY = str(Path(os.environ.get('RV_BIN', ROOT / 'target/debug/rust-vim')).resolve())
SCREEN = str(Path(os.environ.get('RV_COMMAND_SCREEN', ROOT / 'target/debug/examples/command-screen')).resolve())
WRAP_SCREEN = str(Path(os.environ.get('RV_COMMAND_WRAP_SCREEN', ROOT / 'target/debug/examples/command-wrap-screen')).resolve())
WARNING = 'W10: Warning: Changing a readonly file'
TEXT = b'abcdef\nnext\nlast\n'


def plain(raw):
    return re.sub(rb'\x1b\[[0-?]*[ -/]*[@-~]', b'', raw)


def observe(case, signal_byte, native, following=(), ready=None, startup_ready=None, terminal_codes=(), following_ready=None, settle_command_escape=True, acknowledgement=b'\r', initial_size=(24, 80), cleanup=b'', cwd=None, startup_config=None, attribute_cells=(), cursor_visibility=False, disable_viminfo=False, target_files=(), expected_source=None, following_local_modes=False, source_path=None, following_markers=None, child_env=None, wait_for_raw=False):
    label, original, prelude, command = case[:4]
    warning_expected = len(case) == 4 or case[4]
    answers = after = b''
    with tempfile.TemporaryDirectory(prefix='rv-w10-sub-pty-') as directory:
        source = source_path if source_path is not None else Path(directory) / 'source'
        saved = Path(directory) / 'saved'
        source.write_bytes(original)
        other = Path(directory) / 'other'
        other.write_bytes(OTHER)
        command = command.replace(b'<other>', os.fsencode(other))
        source.chmod(0o644)
        master, slave = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', *initial_size, 0, 0))
        before = termios.tcgetattr(slave)
        raw = bytearray()
        geometry = [(0, *initial_size)]

        def own_terminal():
            resource.setrlimit(resource.RLIMIT_CORE, (0, 0))
            os.setsid()
            fcntl.ioctl(0, termios.TIOCSCTTY, 0)
            assert os.tcgetpgrp(0) == os.getpgrp()

        config = str(startup_config) if startup_config is not None else 'NONE'
        args = [VIM, '--cmd', 'set backspace=indent,eol,start', '-Nu', config, '-N', '-n', '-i', 'NONE'] if native else [BINARY]
        if not native and startup_config is not None:
            args += ['-u', config]
        if not native and disable_viminfo:
            args += ['-i', 'NONE']
        if terminal_codes:
            if native:
                quoted = lambda data: '"' + ''.join('\\x%02x' % byte for byte in data) + '"'
                for name, value in terminal_codes:
                    args += ['-c', 'call setbufvar(bufnr("%"),' + quoted(b'&t_' + bytes(name)) + ',' + quoted(value) + ')']
            else:
                protocol = Path(directory) / 'terminal-codes.json'
                protocol.write_text(json.dumps(terminal_codes))
                args = [str(ROOT / 'target/debug/examples/terminal-app-driver'), str(protocol)]
        process = subprocess.Popen(args + [str(source)], stdin=slave, stdout=slave,
                                   stderr=slave, preexec_fn=own_terminal,
                                   env={**os.environ, 'TERM': 'xterm-256color', **(child_env or {})}, cwd=cwd)

        def pump(duration):
            end = time.monotonic() + duration
            while time.monotonic() < end:
                if select.select([master], [], [], min(.01, max(0, end - time.monotonic())))[0]:
                    raw.extend(os.read(master, 65536))

        def wait(predicate):
            end = time.monotonic() + 10
            while not predicate():
                if process.poll() is not None:
                    assert predicate(), bytes(raw[-1500:])
                    return
                assert time.monotonic() < end, bytes(raw[-1500:])
                pump(.02)

        def normalize_row(row):
            text = ''.join(row).rstrip().replace(directory, '<root>')
            if len(geometry) > 1:
                nonce = Path(directory).name[-8:]
                for length in range(8, 0, -1):
                    for filename in ['other', 'source']:
                        text = text.replace(nonce[-length:] + '/' + filename,
                                            'TMPID000'[-length:] + '/' + filename)
            return text

        def screen():
            if len(geometry) == 1 and initial_size == (24, 80):
                cell_args = [f'--cell={row},{col}' for row, col in attribute_cells]
                screen_args = [SCREEN, '--full', *cell_args]
                if cursor_visibility:
                    screen_args.append('--cursor-visibility')
                full = json.loads(subprocess.check_output(screen_args,
                                                          input=bytes(raw), timeout=10))
            else:
                full = json.loads(subprocess.check_output([WRAP_SCREEN], input=json.dumps([list(raw),geometry]).encode(), timeout=10))
            snapshot = {'cursor': full['cursor'], 'rows': [normalize_row(row) for row in full['grid']]}
            if attribute_cells:
                snapshot['cells'] = full['cells']
            if cursor_visibility:
                snapshot['cursor_visible'] = full['cursor_visible']
            return snapshot

        try:
            wait(lambda: (original.split(b'\n')[0] in plain(raw) if startup_ready is None else startup_ready(screen()))
                 and not termios.tcgetattr(slave)[3] & termios.ISIG)
            os.write(master, prelude)
            pump(.2)
            original = source.read_bytes()
            offset = len(raw)
            start = time.monotonic()
            os.write(master, command)
            if answers:
                pump(.12)
                os.write(master, answers)
            if warning_expected:
                wait(lambda: WARNING.encode() in plain(raw[offset:]) and termios.tcgetattr(slave)[3] & termios.ISIG)
                pump(.12)
                during = screen()
                attributes = termios.tcgetattr(slave)
                assert not attributes[3] & (termios.ICANON | termios.ECHO)
                assert attributes[3] & termios.ISIG
                assert source.read_bytes() == original
                if signal_byte:
                    os.write(master, signal_byte)
                wait(lambda: not termios.tcgetattr(slave)[3] & termios.ISIG)
                resumed = time.monotonic() - start
                assert (resumed < .8 if signal_byte else .8 < resumed < 2.5), resumed
                pump(.2)
            else:
                pump(.2)
                if wait_for_raw:
                    wait(lambda: not termios.tcgetattr(slave)[3] & termios.ISIG)
                assert WARNING.encode() not in plain(raw[offset:])
                assert not termios.tcgetattr(slave)[3] & termios.ISIG
                during = None
                resumed = time.monotonic() - start
            if after and signal_byte != b'\x03':
                os.write(master, after)
                pump(.2)
            if settle_command_escape and b'\x1b' in command and signal_byte != b'\x03':
                pump(1.1)
            if len(case) > 5 and case[5]:
                os.write(master, case[5])
                pump(1.1 if b'\x1b' in case[5] else .2)
            if ready is not None:
                wait(lambda: ready(screen()))
                pump(.1)
            post = screen()
            # hit-enterだけに応答し、通常状態へ余計な移動キーを入れない。
            prompt = 'Press ENTER or type command to continue'
            width = geometry[-1][2]
            prompt_rows = [prompt[i:i + width].rstrip() for i in range(0, len(prompt), width)]
            prompt_end = post['cursor'][1] + 1
            if ('Press ENTER' in post['rows'][-1]
                    or post['rows'][max(0, prompt_end - len(prompt_rows)):prompt_end] == prompt_rows):
                os.write(master, acknowledgement)
                pump(.2)
            acknowledged = screen()
            subsequent = []
            for index, keys in enumerate(following):
                if isinstance(keys, float):
                    pump(keys)
                    subsequent.append({'screen': screen()})
                    continue
                if isinstance(keys, tuple):
                    # 実変更のkernel通知と明示signalを重ねない。
                    changed = tuple(geometry[-1][1:]) != keys
                    rows, cols = keys
                    geometry.append((len(raw), rows, cols))
                    fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', rows, cols, 0, 0))
                    if not changed:
                        process.send_signal(signal.SIGWINCH)
                    pump(.25)
                    subsequent.append({'resize': [rows,cols], 'screen': screen()})
                    continue
                if isinstance(keys, int):
                    process.send_signal(keys)
                    pump(.25)
                    assert process.poll() is None, (keys, process.returncode, bytes(raw[-1500:]))
                    subsequent.append({'signal': int(keys), 'keys': [], 'screen': screen()})
                    continue
                if callable(keys):
                    keys = keys(screen())
                step_start = len(raw)
                os.write(master, keys)
                pump(.25)
                if following_markers is not None and index in following_markers:
                    marker = following_markers[index]
                    if isinstance(marker, bytes):
                        marker = re.compile(re.escape(marker))
                    wait(lambda: marker.search(raw, step_start) is not None)
                if following_ready is not None and keys in following_ready:
                    wait(lambda: following_ready[keys](screen()))
                phase = {'keys': list(keys), 'screen': screen()}
                if following_local_modes:
                    frame_flags = termios.tcgetattr(slave)[3]
                    phase['local_modes'] = {name: bool(frame_flags & getattr(termios, name))
                                            for name in ('ICANON', 'ISIG', 'ECHO')}
                subsequent.append(phase)
            if cleanup:
                os.write(master, cleanup)
                pump(.2)
            os.write(master, (':wq! ++enc=utf-8 ' + str(saved) + '\r').encode())
            wait(lambda: process.poll() is not None)
            row = {'native': native, 'label': label, 'signal': list(signal_byte),
                   'during': during, 'post': post, 'acknowledged': acknowledged,
                   'following': subsequent,
                   'seconds': resumed, 'saved': list(saved.read_bytes()),
                   'source': list(source.read_bytes()), 'exit': process.wait(),
                   'restored': termios.tcgetattr(slave) == before, 'raw': list(raw)}
            assert row['exit'] == 0 and row['restored']
            assert source.read_bytes() == (original if expected_source is None else expected_source)
            if target_files:
                paths = {name: Path(directory) / name for name in target_files}
                row['targets'] = {name: list(path.read_bytes()) if path.is_file() else None
                                  for name, path in paths.items()}
            return row
        except BaseException:
            (ROOT / 'target/global-read-report-pty-unexpected.json').write_text(json.dumps({
                'label': label, 'signal': list(signal_byte), 'native': native,
                'exit': process.poll(), 'raw': list(raw),
            }))
            raise
        finally:
            if process.poll() is None:
                process.kill()
                process.wait()
            os.close(master)
            os.close(slave)

def normalized_rows(screen, during):
    rows = [re.sub(r'-?\d+ seconds? ago', '<age> ago', row) for row in screen['rows']]
    # 既存の常設status行だけを、ACKに使われていないとき除く。
    if during or 'Press ENTER' not in rows[-1]:
        rows = rows[:22] + rows[23:]
    return rows



def main():
    global OTHER
    rows = []
    output = ROOT / 'target/global-read-report-pty.json'
    for report in [0, 1, 2, 3, 10]:
        for count in [1, 2, 3]:
            OTHER = b'added\n' * count
            case = (f'global-read-report{report}-lines{count}', TEXT,
                    f':set ro report={report}\r'.encode(), b':g/^a/read <other>\r', True)
            read_report = f'"<root>/other" [readonly] {count}L, {len(OTHER)}B'

            def ready(screen):
                rows = screen['rows']
                return read_report in rows and rows[-1] == 'Press ENTER or type command to continue'

            native = observe(case, b'', True, ready=ready)
            actual = observe(case, b'', False, ready=ready)
            expected = b'abcdef\n' + OTHER + b'next\nlast\n'
            assert bytes(native['saved']) == expected and bytes(actual['saved']) == expected
            differences = [key for key in ['saved', 'source', 'exit', 'restored'] if native[key] != actual[key]]
            for phase in ['during', 'post', 'acknowledged']:
                if native[phase]['cursor'] != actual[phase]['cursor']:
                    differences.append(phase + '.cursor')
                if normalized_rows(native[phase], phase == 'during') != normalized_rows(actual[phase], phase == 'during'):
                    differences.append(phase + '.rows')
            rows.append({'report': report, 'count': count, 'native': native, 'rust': actual, 'differences': differences})
            output.write_text(json.dumps({'vim_version': VERSION, 'observations': rows}))
            print(report, count, differences, flush=True)
    assert len(rows) == 15
    assert not any(row['differences'] for row in rows), [(row['report'], row['count'], row['differences']) for row in rows if row['differences']]
    print('Global read report: 15 Main/Native PTY pairs matched', flush=True)


if __name__ == '__main__':
    main()
