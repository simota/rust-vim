#!/usr/bin/env python3
"""Compare mapping definitions and generated input containing native bytes."""
import json
import os
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

DRIVER = Path("target/debug/examples/ex-driver").resolve()
BODY = b"abc\n"
VIM_SCRIPT = rb"""set enc=utf-8 nobackup nowritebackup nofsync
for cmd in readfile('commands', 'b')
    execute cmd
endfor
redir => listing
silent imap
redir END
call writefile([listing], 'listing', 'b')
call feedkeys("iQW".nr2char(255)."\<Esc>", 'xt')
silent write! saved
qa!
"""
VALUES = (
    b"\x80", b"\x9f", b"\xff", b"A\xa9", b"\xc0\xaf", b"\xed\xa0\x80",
    b"\xf4\x90\x80\x80", b"\xf8\x88\x80\x80\x80", b"\xfc\x84\x80\x80\x80\x80",
    "ÿ".encode(),
)


def test_case(value, remove, quoted):
    literal = (b"\x16" if quoted else b"") + value
    commands = [b"imap Q " + literal, b"inoremap " + literal + b" Z", b"inoremap W " + literal]
    if remove:
        commands.append(b"iunmap " + literal)
    if value == b"\xff":
        commands.append("inoremap ÿ Y".encode())
    compare(commands, (value, remove, quoted))


def test_termcode(name, modifier):
    terminal = b"t_" + name
    key = b"<" + modifier + terminal + b">"
    commands = [b"set " + terminal + b"=CODE", b"inoremap " + key + b" Z", b"imap Q " + key]
    compare(commands, (name, modifier))


def compare(commands, label):
    with TemporaryDirectory(prefix="rv-raw-map-") as directory:
        root = Path(directory)
        env = dict(os.environ, HOME=directory, LC_ALL="C.UTF-8")
        (root / "source").write_bytes(BODY)
        (root / "commands").write_bytes(b"\n".join(commands) + b"\n")
        (root / "script").write_bytes(VIM_SCRIPT)
        subprocess.run(
            ["vim", "-Nu", "NONE", "-N", "-n", "-i", "NONE", "-es", "-S", "script", "source"],
            cwd=root, env=env, capture_output=True, check=True, timeout=10,
        )
        saved = root / "saved"
        expected_body = saved.read_bytes()
        expected_listing = (root / "listing").read_bytes().lstrip(b"\0").replace(b"\0", b"\n")
        assert (root / "source").read_bytes() == BODY
        saved.unlink()
        (root / "program").write_text(json.dumps({
            "commands": [],
            "byte_commands": [list(cmd) for cmd in [*commands, b"imap"]],
            "keys": "iQWÿ\x1b:w! saved\r",
        }), encoding="utf-8")
        state = json.loads(subprocess.check_output(
            [DRIVER, "source", "program", "--commands"], cwd=root, env=env, timeout=10,
        ))
        listing = bytes(state["byte_command_output"][-1])
        assert saved.read_bytes() == expected_body, (label, expected_body, saved.read_bytes())
        assert listing == expected_listing, (label, expected_listing, listing)
        assert (root / "source").read_bytes() == BODY


if __name__ == "__main__":
    assert subprocess.check_output(["vim", "--version"], text=True).startswith("VIM - Vi IMproved 8.2 ")
    for value in VALUES:
        for remove in (False, True):
            for quoted in (False, True):
                test_case(value, remove, quoted)
    print(f"{4 * len(VALUES)} raw mapping listings and saves matched Vim 8.2")
    names = (b"\xffa", b"a\xff", b"\xff\x80", "ÿ".encode(), b"zz")
    for name in names:
        for modifier in (b"", b"M-", b"T-"):
            test_termcode(name, modifier)
    print(f"{3 * len(names)} raw termcode mapping listings and saves matched Vim 8.2")
