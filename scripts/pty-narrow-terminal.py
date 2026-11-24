#!/usr/bin/env python3
"""狭い端末の本文とコマンド行を固定版Vimと比較する。"""
import importlib.util
from pathlib import Path
import tempfile


spec = importlib.util.spec_from_file_location(
    "report", Path(__file__).with_name("pty-global-read-report.py")
)
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.OTHER = b"other\n"

WRAPPED = b"alpha\nabcdefghijklmno\nlast\n"
CASES = [
    ("短い本文", b"alpha\nnext\nlast\n", b":", [b"\x1b\x0c"], None),
    ("折り返す本文", WRAPPED, b":", [b"\x1b\x0c"], None),
    ("全角を含む本文", "alpha\naaaaaaa界bcde次\nlast\n".encode(), b":", [b"\x1b\x0c"], None),
    ("Ex入力", b"alpha\nnext\nlast\n", b":edit pre", [b"\x1b\x0c"], None),
    ("寸法変更", WRAPPED, b"j$", [(24, 9), (24, 14), b"\x0c"], None),
    ("モード名なしで編集", WRAPPED, b"j", [b"iX", b"\x1b:", b"\x1b\x0c"],
     b"alpha\nXabcdefghijklmno\nlast\n"),
]


def main():
    failures = []
    for width in (8, 10, 12):
        for label, body, keys, following, edited in CASES:
            with tempfile.TemporaryDirectory(prefix="rv-narrow-") as directory:
                config = Path(directory) / "settings.vim"
                config.write_text("set noshowmode\n")
                case = (label, body, b"", keys, False)
                native, rust = [
                    report.observe(case, b"", side, following=following, initial_size=(24, width),
                                   settle_command_escape=False, startup_config=config,
                                   disable_viminfo=True)
                    for side in (True, False)
                ]
            saved = body if edited is None else edited
            assert bytes(native["saved"]) == bytes(rust["saved"]) == saved, (width, label)
            snapshots = [
                [side["post"]] + [phase["screen"] for phase in side["following"]]
                for side in (native, rust)
            ]
            differences = [
                index for index, (expected, actual) in enumerate(zip(*snapshots))
                if expected != actual
            ]
            print(width, label, differences, flush=True)
            if differences:
                failures.append((width, label, differences))
    assert not failures, failures


if __name__ == "__main__":
    main()
