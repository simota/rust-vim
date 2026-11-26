#!/usr/bin/env python3
"""Compare Insert terminal input with and without esckeys against Vim 8.2."""
import importlib.util
import json
import os
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from tempfile import TemporaryDirectory

SPEC = importlib.util.spec_from_file_location(
    "read_report", Path(__file__).with_name("pty-global-read-report.py")
)
report = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(report)
report.OTHER = b"unused\n"

TEXT = b"alpha\nabcdef\n"
LEFT = b"\x1b[D"
RIGHT = b"\x1b[C"
ESC = b"\x1b"
# Recorded with the fixed Vim 8.2.3995.
FIXED_ESCAPE = json.loads(Path(__file__).with_name("esckeys-native.json").read_text(encoding="utf-8"))
assert set(FIXED_ESCAPE) == {"disabled-application", "disabled-function", "disabled-split-csi"}

INSERT = [b"0l", b"iX"]
STAY = b"alpha\naXbcdef\n"
MOVE = b"alpha\naYXbcdef\n"

CASES = [
    ("default-left", "", [*INSERT, LEFT, b"Y", ESC], MOVE),
    ("disabled-right", "", [b":set noek\r", *INSERT, RIGHT, b"Y", ESC], STAY),
    ("disabled-batch", "set noek\n", [b"0liX\x1b[CY\x1b"], STAY),
    ("disabled-split-csi", "", [b":set noek\r", *INSERT, b"\x1b[", b"C", b"Y", ESC], STAY),
    ("disabled-application", "set noek\n", [*INSERT, b"\x1bOD", b"Y", ESC], b"alpha\nDY\naXbcdef\n"),
    ("disabled-function", "set noesckeys\n", [*INSERT, b"\x1bOP", b"Y", ESC], b"alpha\nPY\naXbcdef\n"),
    ("disabled-quoted", "set noek\n", [*INSERT, b"\x16", LEFT, b"Y", ESC], b"alpha\naX\x1b[DYbcdef\n"),
    ("disabled-mapping", "set noek\ninoremap Q <Left>\n", [*INSERT, b"QY", ESC], MOVE),
    ("disabled-escape-map", "set noek\ninoremap <Esc> @\n", [*INSERT, LEFT, b"Y", b"\x03"], b"alpha\naX@[DYbcdef\n"),
    ("disabled-other-binding", "set noek\nset <Left>=uvw\n", [*INSERT, b"uvw", b"Y", ESC], MOVE),
    ("normal-left", "set noek\n", [b"0l", LEFT, b"iZ", ESC], b"alpha\nZabcdef\n"),
    ("command-left", "set noek\n", [b":set histoy=8", LEFT * 3, b"r\r", b":set history?\r"], TEXT),
    ("disabled-modifier", "set noek\n", [*INSERT, b"\x1b[27;5;118~", b"Y", ESC], b"alpha\naxBCDEF\n"),
    ("reset-vi", "set ek&vi\n", [*INSERT, RIGHT, b"Y", ESC], STAY),
    ("reset-vim", "set noek ek&vim\n", [*INSERT, LEFT, b"Y", ESC], MOVE),
    ("disabled-left", "set noek\n", [*INSERT, LEFT, b"Y", ESC], STAY),
]


def compare(case):
    label, config, keys, saved = case
    with TemporaryDirectory(prefix="rv-esckeys-config-") as directory:
        path = Path(directory) / "init.vim"
        path.write_text(config, encoding="utf-8")
        native, rust = [
            report.observe(
                (label, TEXT, b"", b"G", False),
                b"",
                native,
                following=[*keys, b"\x0c"],
                startup_config=path,
                disable_viminfo=True,
            )
            for native in (True, False)
        ]
    assert bytes(native["saved"]) == bytes(rust["saved"]) == saved, (
        label, bytes(native["saved"]), bytes(rust["saved"]), saved
    )
    if label in FIXED_ESCAPE:
        expected = FIXED_ESCAPE[label]
        for side, observation in [("Vim", native), ("rust-vim", rust)]:
            assert observation["following"] == expected, (
                "fixed Insert Escape screens", label, side, expected, observation["following"]
            )
    differences = []
    for phase, (expected, actual) in enumerate(zip(native["following"], rust["following"], strict=True)):
        if expected == actual:
            continue
        assert label == "disabled-left" and phase in (2, 3, 4), (label, phase, expected, actual)
        expected_footer = expected["screen"]["rows"].pop()
        actual_footer = actual["screen"]["rows"].pop()
        assert expected_footer == "E388: Couldn't find definition", (label, phase, expected_footer)
        assert actual_footer == "", (label, phase, actual_footer)
        assert expected == actual, (label, phase, expected, actual)
        differences.append(phase)
    if label == "command-left":
        assert "history=8" in rust["following"][3]["screen"]["rows"][-1]
    print(label, f"Vim [D diagnostic differs at phases {differences}" if differences else "matched")


def main():
    with TemporaryDirectory(prefix="rv-esckeys-home-") as home:
        os.environ["HOME"] = home
        with ThreadPoolExecutor(max_workers=4) as executor:
            list(executor.map(compare, CASES))


if __name__ == "__main__":
    main()
