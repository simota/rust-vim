#!/usr/bin/env python3
"""Compare bulk resets through the Ex command entry point."""
import json
import os
import re
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory


DRIVER = Path("target/debug/examples/ex-driver").resolve()
NAMES = (
    "binary cpoptions esckeys expandtab fileformats history laststatus modeline more number "
    "scroll shell shellcmdflag shellredir shiftwidth shortmess smartcase textwidth "
    "viminfo viminfofile wildchar wrapmargin"
).split()
SETUPS = (
    ["set nu sw=4 scs ffs=mac history=12 nosmd nomore noek"],
    ["set ls=2 scr=3", "setglobal scr=7"],
    ["set et tw=12 wm=4 ml paste"],
    ["set et tw=12 wm=4 ml bin"],
    ["set et tw=12 wm=4 ml paste bin"],
    ["set et tw=12 wm=4 ml bin paste"],
)
SCOPES = ("set", "setlocal", "setglobal")
CASES = [
    [*setup, f"{scope} all&"]
    for scope in SCOPES
    for setup in SETUPS
] + [
    ["set nu sw=4 scs", f"{scope} {word}"]
    for scope in SCOPES
    for word in ("all&vi", "all&vim", "all&sw=3 nu", "all&unknown=x sw=3", "allx")
] + [
    ["set vi='10,s8 vif=before", command]
    for command in (
        "set vi&vi", "set vi&vim", "set vi=", "set vi+=h", "set vi-=s8",
        "set vi^=c", "set vi+=s8", "set vi=s8", "set vi='x", "set vi='8x",
        "set vi='8,z", "set vi='8,npath,with,commas",
        "set all&vi='3,h", "set all&vif=after", "set all&vim vif=after",
    )
] + [
    ["set et tw=12 wm=4 paste", f"{scope} all&", *commands]
    for scope in SCOPES
    for commands in (("set nopaste",), ("set paste", "set nopaste"))
]
EXPRESSION = "{" + ",".join(
    f"'{name}': {{'local': &{name}, 'global': &g:{name}}}" for name in NAMES
) + "}"


def native(commands, path, env):
    capture = ["let error = ''"]
    for command in commands:
        capture.extend((
            "try", "execute " + json.dumps(command), "catch",
            r"let error = substitute(v:exception, '^Vim\%(([^)]*)\)\?:', '', '')",
            "endtry",
        ))
    capture.extend((f"call writefile([json_encode([{EXPRESSION}, error])], 'native.json')", "qa!", ""))
    (path / "commands.vim").write_text("\n".join(capture))
    subprocess.run(
        ["vim", "-Nu", "NONE", "-N", "-n", "--not-a-term", "-S", "commands.vim"],
        cwd=path, env=env, capture_output=True, check=True, timeout=10,
    )
    return json.loads((path / "native.json").read_text())


def rust(commands, path, env):
    (path / "rust.json").write_text(json.dumps(dict(
        commands=commands, observed_options=NAMES, observe_command_messages=True,
    )))
    data = json.loads(subprocess.check_output(
        [DRIVER, "", "rust.json", "--commands"], cwd=path, env=env, timeout=10,
    ))
    errors = [msg for msg in data["command_messages"] if msg and re.match(r"^E[0-9]+:", msg)]
    return [data["options"], errors[-1] if errors else ""]


def main():
    assert subprocess.check_output(["vim", "--version"], text=True).startswith("VIM - Vi IMproved 8.2 ")
    failures = []
    for commands in CASES:
        with TemporaryDirectory(prefix="rv-bulk-option-reset-") as temp:
            path = Path(temp)
            env = dict(os.environ, HOME=temp, SHELL="/bin/sh", LC_ALL="C.UTF-8", TERM="xterm-256color")
            expected, actual = native(commands, path, env), rust(commands, path, env)
            if actual != expected:
                differences = {name: (expected[0][name], actual[0][name]) for name in NAMES
                               if expected[0][name] != actual[0][name]}
                failures.append((commands, expected[1], actual[1], differences))
    for failure in failures:
        print(json.dumps(failure), flush=True)
    assert not failures, f"{len(failures)} of {len(CASES)} bulk resets differed"
    print(f"{len(CASES)} bulk resets matched Vim 8.2")


if __name__ == "__main__":
    main()
