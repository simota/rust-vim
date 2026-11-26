#!/usr/bin/env python3
"""tabstopの設定と位置、表示、印字、保存バイトをPTYで比較する。"""
import importlib.util
import json
from pathlib import Path
import tempfile

spec = importlib.util.spec_from_file_location("narrow", Path(__file__).with_name("pty-narrow-terminal.py"))
narrow = importlib.util.module_from_spec(spec)
spec.loader.exec_module(narrow)
body = b"A\tBC\ndefghijklmnopqrstuvwxyz\nlast\n"
# Recorded with the fixed Vim 8.2.3995.
fixed = {tuple(row["case"]): row["frames"] for row in json.loads(
    Path(__file__).with_name("tabstop-native.json").read_text(encoding="utf-8"))}


def golden_frames(height, width, stop, label):
    return {((height, width), label): fixed.pop((height, width, stop, label))}


results = []
with tempfile.TemporaryDirectory(prefix="rv-tabstop-pty-") as directory:
    temp = Path(directory)
    config = temp/"settings.vim"
    for width in (12,40,80):
        for stop in (3,4,9):
            config.write_text(f"set shortmess+=F ttimeoutlen=20 ts={stop}\n")
            for label, first, following in (
                ("movement", b"0l", [b"j", b"k", b"3|", b"\x0c"]),
                ("print", b":1print\r", [b"\x0c"]),
            ):
                diff=narrow.mode_differences(
                    width,label,b"",first,following,b"",
                    saved=body,startup_config=config,cwd=temp,body=body,
                    startup_ready=lambda frame: "~" in frame["rows"],
                    golden=golden_frames(24, width, stop, label),
                )
                results.append((width, stop, label, diff))
                print(width, stop, label, diff, flush=True)
        config.write_text("set shortmess+=F ttimeoutlen=20\n")
        diff=narrow.mode_differences(
            width,"change",b"",b":set ts=4\r",[b"0l",b"j",b"\x0c"],b"",
            saved=body,startup_config=config,cwd=temp,body=body,
                    startup_ready=lambda frame: "~" in frame["rows"],
                    golden=golden_frames(24, width, 4, "change"),
        )
        results.append((width, 4, "change", diff))
        print(width, "change", diff, flush=True)

    wrapped_body = ("first\n" + "A\t界BC\t" * 7 + "END\nlast\n").encode()
    for width in (12, 24, 40):
        for label, setting in (
            ("default", ""),
            ("number", "number"),
            ("double", "ambiwidth=double"),
            ("status", "number laststatus=2"),
        ):
            config.write_text(f"set shortmess+=F ttimeoutlen=20 {setting}\n")
            diff = narrow.mode_differences(
                width, label, b"j$", b":set ts=4\r",
                [b"0", b"$", b":set ts=9\r", b"\x0c", b"k"], b"",
                saved=wrapped_body, startup_config=config, height=12, cwd=temp,
                body=wrapped_body,
                source_path=temp / "source" if label == "status" else None,
                startup_ready=lambda frame: any("first" in row for row in frame["rows"]),
                golden=golden_frames(12, width, 9, label),
            )
            results.append((width, 9, label, diff))
            print(width, "wrapped", label, diff, flush=True)

assert len(results) == 33
assert not any(diff for _, _, _, diff in results), results
assert not fixed, ("unused fixed tabstop cases", list(fixed))
