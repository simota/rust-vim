#!/usr/bin/env python3
"""Compare paging caused by an Insert mode announcement."""
import importlib.util
from pathlib import Path


spec = importlib.util.spec_from_file_location(
    "report", Path(__file__).with_name("pty-global-read-report.py")
)
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.OTHER = b"other\n"

BODY = b"alpha\nabcdefghijklmno\nlast\n"
CASES = [
    ("escape", (6, 12), [b"i", b"1", b"2", b"\x1b:"], b"1"),
    ("quit", (6, 12), [b"i", b"1", b"q", b"2", b"\x1b:"], b"1"),
    ("interrupt", (6, 12), [b"i", b"1", b"\x03", b"2", b"\x1b:"], b"1"),
    ("ex", (6, 12), [b"i", b"1", b":", b"\x1b"], b"1"),
    ("line", (6, 12), [b"i", b"1", b"\r", b"2", b"\x1b:"], b"12"),
    ("page", (6, 12), [b"i", b"1", b" ", b"2", b"\x1b:"], b"12"),
    ("half page", (6, 12), [b"i", b"1", b"d", b"2", b"\x1b:"], b"12"),
    ("last page", (6, 12), [b"i", b"1", b"G", b"2", b"\x1b:"], b"12"),
    ("back at first page", (6, 12), [b"i", b"1", b"k", b" ", b"2", b"\x1b:"], b"12"),
    ("first page", (6, 12), [b"i", b"1", b"g", b" ", b"2", b"\x1b:"], b"12"),
    ("larger page", (8, 12), [b"i", b"1", b"2", b"3", b"\x1b:"], b"12"),
    ("long burst", (6, 12), [b"i" + b"1" * 200 + b"\x1b:"], b"1" * 200),
    ("narrow terminal", (6, 10), [b"i", b"1", b"\r", b"2", b"\x1b:"], b"12"),
    ("resize taller", (6, 12), [b"i", b"1", (8, 12), b" ", b"2", b"\x1b:"], b"12"),
    ("resize wider", (6, 12), [b"i", b"1", (6, 16), b" ", b"2", b"\x1b:"], b"12"),
]


def main():
    failures = []
    for label, size, keys, prefix in CASES:
        actual = [
            report.observe((label, BODY, b"", b"G", False), b"", native,
                           following=[*keys, b"\x1b\x0c"], initial_size=size,
                           disable_viminfo=True)
            for native in (True, False)
        ]
        native, rust = actual
        saved = BODY.removesuffix(b"last\n") + prefix + b"last\n"
        assert bytes(native["saved"]) == saved, label
        differences = [
            index for index, (reference, product) in enumerate(zip(native["following"], rust["following"]))
            if reference["screen"] != product["screen"]
        ]
        writes_match = bytes(rust["saved"]) == saved
        print(label, differences, writes_match, flush=True)
        if differences or not writes_match:
            failures.append((label, differences, writes_match))
    assert not failures, failures


if __name__ == "__main__":
    main()
