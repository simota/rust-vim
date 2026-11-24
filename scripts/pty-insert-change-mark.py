#!/usr/bin/env python3
"""端末の入力単位ごとに最終変更マークと保存結果を比較する。"""
import importlib.util
import json
from pathlib import Path


spec = importlib.util.spec_from_file_location(
    "pty_report", Path(__file__).with_name("pty-global-read-report.py")
)
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.OTHER = b"other\n"

ORIGINAL = b"original\nnext\n"
ESCAPE = b"\x1b"
JUMP = b"gg0`."
CASES = [
    ("一括入力", b"gg0", b"Onew" + ESCAPE, [JUMP], b"new", [0, 0]),
    ("分けた入力", b"gg0", b"On", [b"e", b"w", ESCAPE, JUMP], b"new", [2, 0]),
    ("複数バイト文字", b"gg0", "Oaébc".encode() + ESCAPE, [JUMP], "aébc".encode(), [2, 0]),
    ("100バイトの境界", b"gg0", b"O" + b"x" * 103 + ESCAPE, [JUMP], b"x" * 103, [20, 1]),
    ("挿入マッピング", b":inoremap Z q\r", b"OaZb" + ESCAPE, [JUMP], b"aqb", [0, 0]),
    ("挿入マッピングの接頭辞", b":inoremap ZZ q\r", b"OaZZb" + ESCAPE, [JUMP], b"aqb", [0, 0]),
    ("分けたマッピング入力", b":inoremap ZZ q\r",
     b"OaZ", [b"Zb", ESCAPE, JUMP], b"aqb", [1, 0]),
    ("端末キーのマッピング", b":inoremap <F2> q\r",
     b"Oa\x1bOQbc" + ESCAPE, [JUMP], b"aqbc", [0, 0]),
    ("マッピング内のBackspace", b":inoremap Z <BS>\r",
     b"OabcZde" + ESCAPE, [JUMP], b"abde", [2, 0]),
    ("引用入力", b"gg0", b"Oa\x16bcd" + ESCAPE, [JUMP], b"abcd", [1, 0]),
    ("引用した数値", b"gg0", b"Oa\x16098cd" + ESCAPE, [JUMP], b"abcd", [1, 0]),
    ("Tabによる区切り", b":set et\r", b"Oa\tbc" + ESCAPE, [JUMP], b"a       bc", [8, 0]),
    ("改行による区切り", b"gg0", b"Oa\rbcd" + ESCAPE, [JUMP], b"a\nbcd", [0, 1]),
    ("textwidthの折り返し", b":set tw=5\r", b"Oab cd ef gh" + ESCAPE, [JUMP], b"ab cd\nef gh", [0, 1]),
    ("textwidthを超える単語", b":set tw=5\r", b"Oabcdefgh" + ESCAPE, [JUMP], b"abcdefgh", [7, 0]),
    ("undoとredo", b"gg0", b"Onew" + ESCAPE, [JUMP, b"u", b"\x12", JUMP], b"new", [0, 0]),
]


def main():
    failures = []
    for label, prelude, keys, following, inserted, expected in CASES:
        case = (label, ORIGINAL, prelude, keys, False)
        native, rust = [
            report.observe(case, b"", native, following, disable_viminfo=True)
            for native in (True, False)
        ]
        for result in (native, rust):
            saved = inserted + b"\n" + ORIGINAL
            assert bytes(result["saved"]) == saved, (label, result["native"], result["saved"])
            for phase in result["following"]:
                if bytes(phase["keys"]) in (b"u", b"\x12"):
                    body = ORIGINAL if bytes(phase["keys"]) == b"u" else saved
                    rows = body.decode().splitlines()
                    assert phase["screen"]["rows"][:len(rows)] == rows, (label, phase)
        native_cursors, rust_cursors = [
            [phase["screen"]["cursor"] for phase in result["following"]]
            for result in (native, rust)
        ]
        result = {"case": label, "vim": native_cursors, "rust": rust_cursors}
        print(json.dumps(result, ensure_ascii=False), flush=True)
        assert native_cursors[-1] == expected, result
        if native_cursors != rust_cursors:
            failures.append(label)
    assert not failures, failures


if __name__ == "__main__":
    main()
