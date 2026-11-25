#!/usr/bin/env python3
"""Compare paging caused by an Insert mode announcement."""
import importlib.util
from pathlib import Path
from tempfile import TemporaryDirectory

from pty_golden import check_frames, load_frames


spec = importlib.util.spec_from_file_location(
    "report", Path(__file__).with_name("pty-global-read-report.py")
)
report = importlib.util.module_from_spec(spec)
spec.loader.exec_module(report)
report.OTHER = b"other\n"

BODY = b"alpha\nabcdefghijklmno\nlast\n"
UNWRAPPED_BODY = b"alpha\nmiddle\nlast\n"
SECOND_PAGE_6 = [b"i", b"1", b"\r", b"2"]
SECOND_PAGE_8 = [b"i", b"1", b"2", b" ", b"3", b"4", b"5", b"6"]
AFTER_HALF_PAGE_8 = [b"i", b"1", b"2", b"d", b"3", b"4"]
PRINT_ACK = [b"i", b"1", b":", b"p\r"]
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
    *[
        (f"back from second page ({key.decode()}, {rows} rows)", (rows, 12),
         [*first, key, b" ", b"7", b"\x1b:"], prefix)
        for key in (b"k", b"g", b"b")
        for rows, first, prefix in (
            (6, SECOND_PAGE_6, b"127"),
            (8, SECOND_PAGE_8, b"1234567" if key == b"k" else b"123456"),
        )
    ],
    ("back and forward one line", (8, 12),
     [*SECOND_PAGE_8, b"k", b"j", b" ", b"7", b"\x1b:"], b"1234567"),
    ("back twice", (8, 12),
     [*SECOND_PAGE_8, b"k", b"k", b" ", b"7", b"\x1b:"], b"1234567"),
    ("replay a full page in parts", (8, 12),
     [*SECOND_PAGE_8, b"b", b"j", b"d", b"G", b"7", b"\x1b:"], b"1234567"),
    ("resize taller while scrolled back", (8, 12),
     [*SECOND_PAGE_8, b"k", (9, 12), b"j", b" ", b"7", b"\x1b:"], b"1234567"),
    ("resize wider while scrolled back", (8, 12),
     [*SECOND_PAGE_8, b"k", (8, 16), b"j", b" ", b"7", b"\x1b:"], b"1234567"),
    ("scroll back on a narrow terminal", (6, 10),
     [*SECOND_PAGE_6, b"k", b" ", b"7", b"\x1b:"], b"127"),
    ("colon during the first redraw", (7, 12), [b"i", b"1", b"2", b":", b"x"], b"1"),
    ("colon after a line advance", (6, 12), [*SECOND_PAGE_6, b":", b"x"], b"1"),
    ("colon after a page advance", (8, 12), [*SECOND_PAGE_8, b":", b"x"], b"12345"),
    ("colon after an even half-page advance", (8, 12),
     [*AFTER_HALF_PAGE_8, b":", b"x"], b"1234"),
    ("line advance completes the interrupted redraw", (6, 12),
     [*SECOND_PAGE_6, b"\r", b"3", b":", b"x"], b"12"),
    ("colon after scrolling to the previous page", (8, 12),
     [*SECOND_PAGE_8, b"b", b":", b"x"], b"12345"),
    ("colon after scrolling back one line", (8, 12),
     [*SECOND_PAGE_8, b"k", b":", b"x"], b"12345"),
    ("quit after scrolling back one line", (8, 12), [*SECOND_PAGE_8, b"k", b"q"], b"123456"),
    ("leave insert after a partial body redraw", (8, 12),
     [*SECOND_PAGE_8, b"k", b" ", b"\x1b:"], b"123456"),
    ("command line keeps the previous page visible", (8, 12),
     [*AFTER_HALF_PAGE_8, b"b", b":", b"x", b"\x1b"], b"1234"),
    ("command line after replaying one line", (8, 12),
     [*AFTER_HALF_PAGE_8, b"k", b"j", b":", b"x", b"\x1b"], b"1234"),
    ("colon after a resize while scrolled back", (8, 12),
     [*SECOND_PAGE_8, b"k", (9, 12), b":", b"x"], b"12345"),
    ("colon during the first redraw on a narrow terminal", (6, 10),
     [*SECOND_PAGE_6, b":", b"x"], b"1"),
    ("colon discards trailing input in the same packet", (8, 12),
     [*SECOND_PAGE_8, b":x", b"x"], b"12345"),
    ("number from the pager", (6, 12), [b"i", b"1", b":", b"set number\r"], b"1"),
    ("number from a previous page", (8, 12),
     [*AFTER_HALF_PAGE_8, b"b", b":", b"set number\r"], b"1234"),
    ("number from normal mode", (6, 12), [b":", b"set number\r"], b""),
    ("number query from the pager", (6, 12),
     [b"i", b"1", b":", b"set number?\r", b"\r"], b"1"),
    ("number query from a previous page", (8, 12),
     [*AFTER_HALF_PAGE_8, b"b", b":", b"set number?\r", b"\r"], b"1234"),
    ("invalid option from the pager", (6, 12),
     [b"i", b"1", b":", b"set badopt\r", b"\r"], b"1"),
    ("short query from normal mode", (6, 12), [b":", b"set nu?\r"], b""),
    ("short query from the pager", (6, 12),
     [b"i", b"1", b":", b"set nu?", b"\r", b"\r"], b"1"),
    ("short query from scrollback", (8, 12),
     [*AFTER_HALF_PAGE_8, b"k", b":", b"set nu?\r", b"\r"], b"1234"),
    ("silent query from the pager", (6, 12), [b"i", b"1", b":", b"sil set nu?\r"], b"1"),
    ("print one line from the pager", (6, 12), [b"i", b"1", b":", b"p\r", b"\r"], b"1"),
    ("print several lines from the pager", (6, 12), [b"i", b"1", b":", b"%p\r", b" "], b"1"),
    ("ruler from the pager", (6, 12), [b"i", b"1", b":", b"set ruler\r"], b"1"),
    ("query and acknowledgement in a single packet", (6, 12),
     [b"i", b"1", b":", b"set nu?\r\r"], b"1"),
    ("query and normal edit in a single packet", (6, 12),
     [b"i", b"1", b":", b"set nu?\rx"], b""),
    ("command from print acknowledgement", (6, 12),
     [*PRINT_ACK, b":", b"set sw=4\r"], b"1"),
    ("query from print acknowledgement", (6, 12),
     [*PRINT_ACK, b":", b"set nu?\r", b"\r"], b"1"),
    ("second query from repeated acknowledgement", (6, 12),
     [*PRINT_ACK, b":", b"set nu?\r", b":", b"set nu?\r", b"\r"], b"1"),
    ("search from print acknowledgement", (6, 12),
     [*PRINT_ACK, b"/", b"last\r", b"\r"], b"1"),
    ("backward search from print acknowledgement", (6, 12),
     [*PRINT_ACK, b"?", b"alpha\r", b"\r"], b"1"),
    ("cancel command from print acknowledgement", (6, 12),
     [*PRINT_ACK, b":", b"set number", b"\x1b\x0c"], b"1"),
    ("cancel search from print acknowledgement", (6, 12),
     [*PRINT_ACK, b"/", b"alpha", b"\x1b\x0c"], b"1"),
    ("command from acknowledgement in one packet", (6, 12),
     [*PRINT_ACK, b":set sw=4\r"], b"1"),
    ("wrap warning from acknowledgement", (6, 12),
     [*PRINT_ACK, b"/", b"alpha\r", b"\r"], b"1"),
    ("search failure from acknowledgement", (6, 12),
     [*PRINT_ACK, b"/", b"absent\r", b"\r", b"\r"], b"1"),
    ("command after resizing an acknowledgement", (6, 12),
     [*PRINT_ACK, (8, 12), b":", b"set nu?\r", b"\r"], b"1"),
    ("search preview clears the acknowledgement screen", (6, 12),
     [*PRINT_ACK, b"/", b"alpha", b"\r", b"\r"], b"1", "set incsearch\n"),
    ("search preview clears the acknowledgement screen without a match", (6, 12),
     [*PRINT_ACK, b"/", b"absent", b"\r", b"\r"], b"1", "set incsearch\n"),
    *[
        (f"{option.decode()} acknowledgement at {cols}x{rows}", (rows, cols),
         [*prefix_keys, b":", b"set " + option + b"?\r", b"\r"], prefix,
         None, UNWRAPPED_BODY if (cols, rows) == (9, 6) else BODY)
        for cols in (9, 10, 11)
        for rows, prefix_keys, prefix in ((6, [b"i", b"1"], b"1"),
                                          (8, [b"i", b"1", b"2"], b"12"))
        for option in (b"nu", b"sw")
    ],
    ("next query after a narrow acknowledgement", (6, 10),
     [*PRINT_ACK, b":", b"set nu?\r", b"\r"], b"1"),
    ("full option page on a narrow terminal", (6, 10),
     [b"i", b"1", b":", b"set nu? nu? nu? nu? nu? nu? nu?\r", b" ", b"\r"], b"1"),
    ("narrow search failure with pager navigation", (6, 10),
     [*PRINT_ACK, b"/", b"absent\r", b"?", b"k", b" ", b"\r"], b"1"),
    ("narrow Unicode search failure", (6, 10),
     [*PRINT_ACK, b"/", "見落とし\r".encode(), b" ", b"\r"], b"1"),
    ("widen a narrow acknowledgement", (6, 10), [*PRINT_ACK, (6, 20), b"\r"], b"1"),
    ("resize while narrow output is waiting for More", (6, 10),
     [*PRINT_ACK, b"/", b"absent\r", (8, 10), b" ", b"\r"], b"1"),
    *[
        (f"replay {description} of narrow output", (6, 10),
         [b"i", b"1", b":", b"set " + b"nu? " * 12 + b"\r",
          b" ", key, b" ", b"G", b"\r"], b"1")
        for key, description in ((b"k", "one row"), (b"b", "one page"))
    ],
    *[
        (f"replay a right-edge row at {cols} columns after {back} steps back", (6, cols),
         [b"i", b"1", b":", b"set " + b"nu? " * initial + b"sw? nu? " * 3 + b"sw? nu?\r",
          b" ", *([b"k"] * back), b"j", b"G", b"\r"], b"1")
        for cols, initial, back in ((10, 0, 1), (10, 5, 2), (11, 5, 2))
    ],
    *[
        (f"start a mixed query above the footer at {cols} columns with {initial} short results",
         (6, cols),
         [b"i", b"1", b":", b"set " + b"nu? " * initial + b"sw? nu? " * 3 + b"sw? nu?\r",
          b" ", b"k", b"j", b"G", b"\r"], b"1")
        for cols in (10, 11)
        for initial in (1, 2)
    ],
    *[
        (f"start a mixed query above the footer on a {cols}x8 terminal", (8, cols),
         [b"i", b"1", b"2", b":", b"set nu? nu? " + b"sw? nu? " * 4 + b"sw? nu?\r", b"G", b"\r"],
         b"12")
        for cols in (9, 10, 11)
    ],
    *[
        (f"keep the body above a short result at {cols} columns after {count} settings",
         (6, cols),
         [b"i", b"1", b":", b"set " + b"sw=8 " * count + b"nu?\r", b"\r"], b"1")
        for cols, count in ((11, 3), (11, 7), (10, 7))
    ],
    *[
        (f"replay the first mixed option page with {key.decode()} at {cols} columns",
         (6, cols),
         [b"i", b"1", b":", b"set " + b"nu? sw? " * 3 + b"nu? sw?\r",
          b" ", key, b" ", b"G", b"\r"], b"1")
        for cols in (10, 11)
        for key in (b"b", b"g")
    ],
    *[
        (f"replay overlaid option text at {cols} columns after {len(back)} steps back",
         (6, cols),
         [b"i", b"1", b":", b"set " + b"nu? " * initial + b"sw? nu? " * 3 + b"sw? nu?\r",
          b" ", *back, forward, b"G", b"\r"], b"1")
        for cols in (10, 11)
        for initial, back, forward in ((3, [b"k"], b"j"), (2, [b"k", b"k"], b" "))
    ],
    *[
        (f"forward replay preserves physical wrap at {cols} columns", (8, cols),
         [b"i", b"1", b"2", b":", b"set " + b"nu? sw? " * 5 + b"nu? sw?\r",
          b" ", b"b", b" ", b"G", b"\r"], b"12")
        for cols in (9, 10, 11)
    ],
    *[
        (f"paging through {count} {option.decode()} queries at {cols} columns", (8, cols),
         [b"i", b"1", b"2", b":", b"set " + b" ".join([b"nu? " + option + b"?"] * count) + b"\r",
          b" ", b"b", b" ", b"G", b"\r"], b"12")
        for cols in (9, 10, 11)
        for option, count in ((b"shm", 3), (b"smd", 4), (b"smd", 5), (b"smd", 6))
    ],
]


def main():
    # Fixed Vim 8.2.3995 screens, including the cursor at each input step.
    golden = load_frames(Path(__file__).with_name("mode-pager-native.json"))
    failures = []
    for label, size, keys, prefix, *fixture in CASES:
        settings = fixture[0] if fixture else None
        body = fixture[1] if len(fixture) > 1 else BODY
        with TemporaryDirectory(prefix="rv-mode-pager-") as directory:
            config = None
            if settings:
                config = Path(directory) / "vimrc"
                config.write_text(settings)
            actual = [
                report.observe((label, body, b"", b"G", False), b"", native,
                               following=[*keys, b"\x1b\x0c"], initial_size=size,
                               disable_viminfo=True, startup_config=config)
                for native in (True, False)
            ]
        native, rust = actual
        saved = body.removesuffix(b"last\n") + prefix + b"last\n"
        assert bytes(native["saved"]) == saved, label
        assert len(native["following"]) == len(rust["following"]) == len(keys) + 1, label
        case = (size, label)
        check_frames(
            case,
            golden.pop(case),
            [native["post"]] + [phase["screen"] for phase in native["following"]],
            [rust["post"]] + [phase["screen"] for phase in rust["following"]],
        )
        differences = [
            index for index, (reference, product) in enumerate(zip(native["following"], rust["following"]))
            if reference["screen"] != product["screen"]
        ]
        writes_match = bytes(rust["saved"]) == saved
        print(label, differences, writes_match, flush=True)
        if differences or not writes_match:
            failures.append((label, differences, writes_match))
    assert not failures, failures
    assert not golden, ("unused fixed screen cases", list(golden))


if __name__ == "__main__":
    main()
