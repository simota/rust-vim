#!/usr/bin/env python3
"""起動時のカーソル照会と表示をPTY上の固定Vimと比較する。"""
from dataclasses import dataclass
import errno
import fcntl
import json
import os
from pathlib import Path
import pty
import select
import shutil
import struct
import subprocess
import tempfile
import termios
import time

ROOT = Path(__file__).resolve().parents[1]
REFERENCE = shutil.which("vim")
assert subprocess.check_output([REFERENCE, "--version"]).startswith(b"VIM - Vi IMproved 8.2 ")
PRODUCT = Path(os.environ.get("RV_BIN", ROOT / "target/debug/rust-vim")).resolve()
SCREEN = Path(os.environ.get("RV_WRAP_SCREEN", ROOT / "target/debug/examples/command-wrap-screen"))
OUTPUT = Path(os.environ.get("RV_QUERY_OUTPUT", ROOT / "target/startup-terminal-query.json"))
AMBIGUOUS = "A▽B\nsecond\n".encode()
DENSE = b"".join(f"row-{line:02}\n".encode() for line in range(1, 37))
REQUEST = b"\x1b[6n"

@dataclass(frozen=True)
class Case:
    width: int
    setting: str
    answer: int | None
    body: bytes = AMBIGUOUS
    keys: bytes = b"2l"
    confirmation: bool = False
    before_response: bytes = b""
    after_response: bytes = b""
    edited: bool = False


def observe(binary, native, root, case):
    width, setting, answer = case.width, case.setting, case.answer
    body, keys, confirmation = case.body, case.keys, case.confirmation
    sends_typeahead = bool(case.before_response or case.after_response)
    name = "long-file-name-for-a-startup-file-report-confirmation" if confirmation else "source"
    source = root / name
    source.write_bytes(body)
    config = root / "settings.vim"
    report = "shortmess-=t" if confirmation else "shortmess+=F"
    mapping = "nnoremap <F3> l\n" if sends_typeahead else ""
    config.write_text(f"set {report} ttimeoutlen=20 {setting}\n{mapping}")
    master, slave = pty.openpty()
    fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack("HHHH", 24, width, 0, 0))
    original_tty = termios.tcgetattr(slave)
    args = (["-Nu", str(config), "-N", "-n"] if native else ["-u", str(config)])
    process = subprocess.Popen(
        [binary, *args, "-i", "NONE", name], cwd=root, stdin=slave, stdout=slave, stderr=slave,
        env={**os.environ, "TERM":"xterm-256color", "HOME": str(root)},
    )
    raw = bytearray()
    search_from = 0
    probes = []
    def pump(duration):
        nonlocal search_from
        until = time.monotonic() + duration
        while time.monotonic() < until:
            if not select.select([master], [], [], .02)[0]:
                continue
            try:
                packet = os.read(master, 65536)
            except OSError as error:
                if error.errno == errno.EIO:
                    return
                raise
            if not packet:
                return
            raw.extend(packet)
            while (found := raw.find(REQUEST, search_from)) >= 0:
                payload = bytes(raw[search_from:found])
                search_from = found + len(REQUEST)
                row = 2 if "▽".encode() in payload else 3
                probes.append(row)
                if answer:
                    col = answer if row == 2 else 1
                    reply = f"\x1b[{row};{col}R".encode()
                    if row == 2:
                        reply = case.before_response + reply + case.after_response
                    os.write(master, reply)
    def capture():
        # The decoder treats ▽ as single-width. These responders report a
        # physical width of two cells, which the fixed-width glyph represents.
        stream = bytes(raw)
        if sends_typeahead:
            stream = stream.replace("▽".encode(), "界".encode())
        payload = json.dumps([list(stream), [[0, 24, width]]]).encode()
        grid = json.loads(subprocess.check_output([SCREEN], input=payload, timeout=5))
        rows = ["".join(row).rstrip() for row in grid["grid"]]
        if sends_typeahead:
            rows = [row.replace("界", "▽") for row in rows]
        return {"rows": rows, "cursor": grid["cursor"]}
    try:
        deadline = time.monotonic() + 4
        while b"\x1b[?25h" not in raw and time.monotonic() < deadline:
            assert process.poll() is None
            pump(.03)
        assert b"\x1b[?25h" in raw, bytes(raw[-250:])
        pump(.15)
        initial = capture()
        confirmed = None
        if confirmation:
            os.write(master, b"\r")
            pump(.2)
            confirmed = capture()
        os.write(master, keys)
        pump(.18)
        motion = capture()
        os.write(master, b":wq\r" if case.edited else b":q!\r")
        deadline = time.monotonic() + 4
        while process.poll() is None and time.monotonic() < deadline:
            pump(.03)
        assert process.poll() == 0, raw
        assert termios.tcgetattr(slave) == original_tty
        saved = source.read_bytes()
        assert saved == (b"Z" + body if case.edited else body), saved
        return {"probes": probes, "initial": initial, "confirmed": confirmed, "motion": motion}
    finally:
        if process.poll() is None:
            process.kill()
            process.wait()
        os.close(master)
        os.close(slave)

def main():
    result = []
    setups = (("", 2), ("", 3), ("ambiwidth=single", 3), ("t_u7=", 3), ("", None))
    cases = [Case(width, setting, answer)
             for width in (10, 40) for setting, answer in setups]
    cases += [Case(width, "noesckeys", 3) for width in (10, 40)]
    cases += [Case(width, "number " + setting, None, DENSE, b"\x0c")
              for width in (8, 9, 10, 11, 12)
              for setting in ("", "ambiwidth=single", "t_u7=")]
    cases += [Case(width, setting, answer, confirmation=True)
              for width in (8, 10, 40) for setting, answer in setups]
    typeahead = ((b"2l", False), (b"iZ\x1b", True), (b"\x1bOR", False))
    for width in (8, 10, 11, 12, 40):
        for keys, edited in typeahead:
            cases.append(Case(width, "", 3, keys=b"0", before_response=keys, edited=edited))
            cases.append(Case(width, "", 3, keys=b"0", after_response=keys, edited=edited))
    with tempfile.TemporaryDirectory(prefix="rv-probe-response-") as directory:
        for case in cases:
            expected, actual = [
                observe(binary, native, Path(directory), case)
                for binary, native in ((REFERENCE, True), (PRODUCT, False))
            ]
            differences = [field for field in expected if expected[field] != actual[field]]
            row = {"width": case.width, "setting": case.setting, "answer": case.answer,
                   "confirmation": case.confirmation,
                   "before_response": list(case.before_response),
                   "after_response": list(case.after_response),
                   "native": expected, "rust": actual, "differences": differences}
            result.append(row)
            OUTPUT.write_text(json.dumps(result, ensure_ascii=False, indent=2))
            print(case.width, case.setting, case.answer, case.confirmation,
                  repr(case.before_response), repr(case.after_response), differences, flush=True)
    assert len(result) == 72
    assert not any(row["differences"] for row in result), result


if __name__ == "__main__":
    main()
