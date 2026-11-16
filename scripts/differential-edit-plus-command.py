#!/usr/bin/env python3
""":edit +commandのload後実行と外側barを固定Vimの全状態へ照合する。"""
import json
import os
from pathlib import Path
import subprocess
import tempfile
from mapping_reference import native_state


initial = "OLD\nOLD2\nOLD3"
body = b"first\n  second\nlast\n"
options = ["number", "shiftwidth", "report"]
cases = [
    ("last", "+", ""),
    ("line", "+2", ""),
    ("large", "+99", ""),
    ("zero", "+0", ""),
    ("search", "+/second", ""),
    ("set", r"+set\ nu", ""),
    ("normal", r"+normal!\ x", ""),
    ("outer", r"+set\ nu", " | set report=9"),
    ("inner-bar", r"+set\ nu|set\ sw=3", " | set report=9"),
    ("normal-tail", r"+normal!\ x", " | set report=9"),
    ("normal-pipe", r"+normal!\ x|x", " | set report=9"),
    ("old-position", r"+set\ nu", ""),
    ("global", r"+g/first/normal!\ x", " | set report=9"),
    ("inner-error", "+bogus", " | set report=9"),
]
output = Path(os.environ.get("RV_EDIT_PLUS_OBSERVATIONS", "target/edit-plus-command.json"))
output.parent.mkdir(parents=True, exist_ok=True)
rows = []
for name, plus, tail in cases:
    with tempfile.TemporaryDirectory(prefix="rust-vim-edit-plus-") as temp:
        root = Path(temp)
        target = root / "new"
        target.write_bytes(body)
        keys = ("G" if name == "old-position" else "") + f":edit {plus} {target}{tail}\r"
        native = native_state(initial, "", keys, root, observed_options=options,
                              finish_normal_observation=True)
        original = root / "vim-input"
        native_files = [list(original.read_bytes()), list(target.read_bytes())]
        original.write_bytes((initial + "\n").encode())
        target.write_bytes(body)
        program = {"commands": [], "keys": keys, "physical_keys": True,
                   "key_delay_ms": 10, "observed_options": options}
        program_path = root / "program.json"
        program_path.write_text(json.dumps(program))
        result = subprocess.run(["target/debug/examples/ex-driver", str(original),
                                 str(program_path), "--commands"], capture_output=True,
                                text=True, timeout=10)
        assert result.returncode == 0, (name, result.stderr)
        rust = json.loads(result.stdout)
        row = {"case": name, "keys": keys, "native": native, "rust": rust,
               "native_files": native_files,
               "rust_files": [list(original.read_bytes()), list(target.read_bytes())]}
        rows.append(row)
        output.write_text(json.dumps(rows, ensure_ascii=False))
        assert native == rust, row
        assert row["native_files"] == row["rust_files"], row
        print(name, "matched", flush=True)
assert len(rows) == 14
print(f"Edit plus command: {len(rows)} complete states and file bytes matched Vim 8.2")
