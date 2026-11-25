#!/usr/bin/env python3
"""cpoptionsのnで番号欄を使用しない折り返しを固定Vimと比較する。"""
import importlib.util
from pathlib import Path
import tempfile

spec = importlib.util.spec_from_file_location(
    "narrow", Path(__file__).with_name("pty-narrow-terminal.py")
)
narrow = importlib.util.module_from_spec(spec)
spec.loader.exec_module(narrow)

texts = {
    "ascii": b"first\nABCDEFGHIJKLMNOabcdefghijklmnopqrstuvwx0123456789\nlast\n",
    "wide": ("first\n" + "A\t界BC\t" * 6 + "END\nlast\n").encode(),
    "indexed": ("first\n" + "A\t界BC\t" * 260 + "END\nlast\n").encode(),
}
motion_text = ("first\n" + "".join(
    "A\t界BC" * (line % 3 + 3) + f"end{line}\n" for line in range(1, 34)
)).encode()

with tempfile.TemporaryDirectory(prefix="rv-number-continuation-") as directory:
    root = Path(directory)
    config = root / "settings.vim"
    source = root / "source"
    results = []

    def compare(label, body, width, height, flags, command, sequence, prelude=b""):
        config.write_text(f"set shortmess+=F number ttimeoutlen=20 ts=4 {flags}\n")
        differences = narrow.mode_differences(
            width, label, prelude, command, sequence, b"",
            saved=body, startup_config=config, height=height, cwd=root,
            body=body, source_path=source,
            startup_ready=lambda screen: any("first" in row for row in screen["rows"]),
        )
        results.append((label, width, differences))
        print(label, width, differences, flush=True)

    for width in (12, 16, 24):
        for kind, body in texts.items():
            for label, flags, command in (
                ("startup", "cpoptions+=n", b"j$"),
                ("toggle", "", b":set cpoptions+=n\r"),
                ("default", "", b"j$"),
            ):
                compare(
                    f"{kind}-{label}", body, width, 16, flags, command,
                    [b"0", b"j", b"k", b"$", b"\x0c", (16, width + 4), b"\x0c"],
                )

    for width in (12, 16, 24):
        enable, disable = b":set cpo+=n\r", b":set cpo-=n\r"
        for label, flags, first, second in (
            ("enable-clipped", "", enable, disable),
            ("disable-clipped", "cpoptions+=n", disable, enable),
        ):
            compare(
                label, texts["indexed"], width, 16, flags, first,
                [b"\x0c", second, b"\x0c"], prelude=b"j$",
            )

    for width in (20, 32):
        for flags in ("", "cpoptions+=n"):
            for label, command, sequence in (
                ("down", b"\x04", [b"\x04", b"2\x04", b"\x15", b"\x0c"]),
                ("up", b"G", [b"\x15", b"2\x15", b"\x04", b"\x0c"]),
                ("confirm", b":2s/end/END/gc\r", [b"\x05", b"\x05", b"\x19", b"q", b"\x0c"]),
            ):
                compare(f"{label}-{flags or 'default'}", motion_text, width, 12, flags, command, sequence)

assert len(results) == 45
assert not any(differences for _, _, differences in results), results
