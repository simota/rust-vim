#!/usr/bin/env python3
"""tabstopのスコープ、診断、編集とモーションを固定Vimと比較する。"""
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
vim = shutil.which("vim")
assert subprocess.check_output([vim, "--version"]).startswith(b"VIM - Vi IMproved 8.2 ")
driver = ROOT / "target/debug/examples/ex-driver"
output = Path(os.environ.get("RV_TABSTOP_OUTPUT", ROOT / "target/tabstop-differential.json"))
fixtures = {
    "literal": b"A\tB\nABCDEF\n",
    "mixed": "界e\u0301\tX\nabcdefghi\n".encode(),
}
sequences = {
    "default": [],
    "local": ["setlocal ts=3", "setglobal tabstop=6"],
    "new-buffer": ["setlocal ts=3", "setglobal tabstop=6", "enew!"],
    "restore-window-local": ["set ts=3", "setlocal ts=5", "setlocal ts<"],
    "reset-both": ["set ts=3", "setlocal ts=5", "set ts&"],
    "bad-zero": ["set ts=4", "set ts=0"],
    "bad-negative-local": ["set ts=4", "setlocal ts=-3"],
    "zero-only-global": ["set ts=4", "setglobal ts=0"],
    "vertical": ["set ts=4", "normal! 0llj"],
    "expand-after-wide": ["set ts=4 et", "normal! A\t\x1b"],
    "literal-under-expand": ["set ts=4 et", "normal! A\x16\t\x1b"],
    "repeat": ["set ts=4 et", "normal! A\t\x1b", "set ts=3", "normal! jA", "normal! ."],
    "byte-cap": ["set ts=9999"],
    "wide-int-active": ["set ts=4294967300", "normal! 0llj"],
    "wide-int-zero": ["set ts=4294967296", "normal! 0llj"],
    "bad-shiftwidth": ["set ts=3", "set sw=-3"],
}
probe = r'''
set nofixeol
let failures = []
for command in readfile('commands','b')
  try
    execute command
  catch
    call add(failures, v:exception)
  endtry
endfor
let state = {'text':join(getline(1,'$'),"\n"), 'cursor':getpos('.')[1:2],
      \ 'options':{'ts':{'local':&l:ts,'global':&g:ts},
      \            'sw':{'local':&l:sw,'global':&g:sw}}, 'failures':failures}
call writefile([json_encode(state)], 'state')
qa!
'''
results=[]
with tempfile.TemporaryDirectory(prefix="rv-tabstop-baseline-") as directory:
    root=Path(directory)
    (root/"probe").write_text(probe)
    for fixture, body in fixtures.items():
        for label, sequence in sequences.items():
            commands=[b"edit body", *(command.encode() for command in sequence)]
            (root/"body").write_bytes(body)
            (root/"commands").write_bytes(b"\n".join(commands))
            subprocess.run(
                [vim,"-Nu","NONE","-N","-n","-i","NONE","--not-a-term","-S","probe"],
                cwd=root, env={**os.environ,"HOME":str(root)}, stdin=subprocess.DEVNULL,
                capture_output=True, timeout=10, check=True,
            )
            native=json.loads((root/"state").read_text())
            (root/"program").write_text(json.dumps(
                {"commands":[cmd.decode() for cmd in commands], "time_steps":{},
                 "observe_native_text":True, "observe_command_messages":True,
                 "observed_options":["ts","sw"]}
            ))
            app=subprocess.run([driver,"","program","--commands"], cwd=root,
                               capture_output=True, timeout=10, check=True)
            rust=json.loads(app.stdout)
            actual={key:rust[key] for key in ("text","cursor","options")}
            actual["failures"] = [match.group() for message in rust["command_messages"]
                                  if message and (match := re.match(r"E\d+", message))]
            native["failures"] = [re.search(r"E\d+", message).group()
                                  for message in native["failures"]]
            differences=[key for key in native if actual[key]!=native[key]]
            results.append(dict(fixture=fixture,case=label,native=native,rust=actual,differences=differences))
            print(fixture,label,differences,flush=True)
            output.write_text(json.dumps(results,ensure_ascii=False,indent=2))
assert len(results)==32
assert not any(row["differences"] for row in results), results
