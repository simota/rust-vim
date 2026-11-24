#!/usr/bin/env python3
"""Compare numeric-quoted mappings through the interactive Ex line."""
import importlib.util
import os
from pathlib import Path
from tempfile import TemporaryDirectory

SPEC = importlib.util.spec_from_file_location(
    "read_report", Path(__file__).with_name("pty-global-read-report.py")
)
report = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(report)
report.OTHER = b"unused\n"
BODY = b"alpha\nnext\n"


def compare(label, digits, raw):
    quote = b"\x16" + digits
    commands = [
        b":imap Q " + quote + b"\r",
        b":inoremap " + quote + b" Z\r",
        b":inoremap W " + quote + b"\r",
        b"iQW\x1b",
        b":iunmap " + quote + b"\r",
        b"0iQ\x1b",
        b"\x0c",
    ]
    native, rust = [
        report.observe((label, BODY, b"", b"gg0", False), b"", native,
                       following=commands, disable_viminfo=True)
        for native in (True, False)
    ]
    expected = raw + b"Z" + raw + BODY
    assert bytes(native["saved"]) == bytes(rust["saved"]) == expected, (label, expected)
    assert native["following"] == rust["following"], label
    print(label, "frame/cursor/save/TTY matched", flush=True)


if __name__ == "__main__":
    with TemporaryDirectory(prefix="rv-map-raw-home-") as home:
        os.environ["HOME"] = home
        compare("surrogate", b"uD800", b"\xed\xa0\x80")
        compare("above Unicode", b"U00110000", b"\xf4\x90\x80\x80")
        compare("five-byte value", b"U00200000", b"\xf8\x88\x80\x80\x80")
        compare("six-byte value", b"U04000000", b"\xfc\x84\x80\x80\x80\x80")
