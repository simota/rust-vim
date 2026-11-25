#!/usr/bin/env python3
"""狭い端末の本文とコマンド行を固定版Vimと比較する。"""
import importlib.util
from itertools import chain
import json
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
MODE_CASES = [
    ("InsertからExへ", b"j", [b"iX", b"\x1b:", b"\x1b\x0c"], b"X"),
    ("一括入力からExへ", b"jiX\x1b:", [b"\x1b", b"\x0c"], b"X"),
    ("Insert中の単独Esc", b"j", [b"i", b"X", b"Y", b"\x1b", b":", b"\x1b\x0c"], b"XY"),
]
WRAPPED_INPUT = [
    ("分割したEx入力", b":echo abc", [b"de", b"f", b"ghi", b"123456789", b"\x08", b"\x1b\x0c"]),
    ("一括のEx入力", b":echo abcdefghi", [b"123456789", b"\x1b\x0c"]),
]


def mode_differences(width, label, prelude, keys, following, inserted, saved=None,
                     startup_config=None, height=24, cwd=None, body=WRAPPED, source_path=None,
                     startup_ready=None, golden_frames=None):
    case = (label, body, prelude, keys, False)
    native, rust = [
        report.observe(case, b"", side, following=following, initial_size=(height, width),
                       disable_viminfo=True, startup_config=startup_config, cwd=cwd,
                       source_path=source_path, startup_ready=startup_ready)
        for side in (True, False)
    ]
    if saved is None:
        saved = b"alpha\n" + inserted + b"abcdefghijklmno\nlast\n"
    assert bytes(native["saved"]) == bytes(rust["saved"]) == saved, (width, label)
    snapshots = [
        [side["post"]] + [phase["screen"] for phase in side["following"]]
        for side in (native, rust)
    ]
    if golden_frames is not None:
        for side, frames in zip(("Vim", "rust-vim"), snapshots):
            case_name = (width, label, side)
            assert len(frames) == len(golden_frames), (case_name, len(frames), len(golden_frames))
            for phase, (actual, expected) in enumerate(zip(frames, golden_frames)):
                assert actual == expected, ("行番号欄の固定画面", case_name, phase, expected, actual)
    return [
        i for i, (expected, actual) in enumerate(zip(*snapshots))
        if expected != actual
    ]


def open_line_cases():
    with tempfile.TemporaryDirectory(prefix="rv-open-line-") as directory:
        config = Path(directory) / "settings.vim"
        for width in (8, 10, 12):
            for key, saved in [(b"O", b"alpha\nX\nabcdefghijklmno\nlast\n"),
                               (b"o", b"alpha\nabcdefghijklmno\nX\nlast\n")]:
                for option in ("showmode", "noshowmode"):
                    config.write_text(f"set {option}\n")
                    label = f"{key.decode()} {option}"
                    following = [key, b"X", b"\x1b:", b"\x1b\x0c"]
                    yield width, label, mode_differences(
                        width, label, b"", b"j", following, b"", saved=saved, startup_config=config,
                    )
        for width in (8, 12):
            for key, saved in [(b"O", b"X\n" + WRAPPED),
                               (b"o", WRAPPED.replace(b"alpha\n", b"alpha\nX\n", 1))]:
                config.write_text("set showmode\n")
                label = f"先頭行の{key.decode()}"
                yield width, label, mode_differences(
                    width, label, b"", b"gg", [key, b"X", b"\x1b:", b"\x1b\x0c"], b"",
                    saved=saved, startup_config=config,
                )
        for height, option in [(6, "nomore"), (7, "more")]:
            config.write_text(f"set showmode {option}\n")
            label = f"高さ{height}行で末尾のo"
            yield 12, label, mode_differences(
                12, label, b"", b"G", [b"o", b"X", b"\x1b:", b"\x1b\x0c"], b"",
                saved=WRAPPED + b"X\n", startup_config=config, height=height,
            )


def unique_wildmenu_value_cases():
    with tempfile.TemporaryDirectory(prefix="rv-narrow-wildmenu-") as directory:
        config = Path(directory) / "settings.vim"
        config.write_text("set wildmenu\n")
        for width in (8, 10, 11, 12):
            label = "wildmenuでの現在値補完"
            differences = mode_differences(
                width, label, b"", b":set wildmode=", [b"\t", b"\t", b"\x1b\x0c"],
                b"", saved=WRAPPED, startup_config=config,
            )
            yield width, label, differences


def narrow_completion_cycle_cases():
    with tempfile.TemporaryDirectory(prefix="rv-narrow-completion-") as directory:
        config = Path(directory) / "settings.vim"
        config.write_text("set nowildmenu\n")
        for width in (8, 10, 11):
            label = "補完候補の巡回"
            keys = [b"\t"] * 5 + [b"\x1b[Z", b"\x10", b"\x0e", b"\t\t", b"\t", b"\x1b\x0c"]
            differences = mode_differences(
                width, label, b"", b":set wild", keys, b"", saved=WRAPPED, startup_config=config,
            )
            yield width, label, differences


def batched_completion_cases():
    with tempfile.TemporaryDirectory(prefix="rv-narrow-batch-") as directory:
        config = Path(directory) / "settings.vim"
        config.write_text("set nowildmenu\n")
        for width in (8, 10, 11):
            for label, command, keys in (
                ("Ex入力と初回Tabを一括送信", b":set wild\t", [b"\t\t", b"\x1b[Z"]),
                ("Ex入力の続きをTabと一括送信", b":set ", [b"wild\t", b"\t"]),
            ):
                differences = mode_differences(
                    width, label, b"", command, keys + [b"\x1b\x0c"],
                    b"", saved=WRAPPED, startup_config=config,
                )
                yield width, label, differences


def narrow_wildmenu_cases():
    with tempfile.TemporaryDirectory(prefix="rv-narrow-menu-") as directory:
        config = Path(directory) / "settings.vim"
        config.write_text("set wildmenu\n")
        for width in (8, 10, 11, 12):
            for first_key in (b"", b"\t"):
                if width == 12 and first_key:
                    continue
                label = "横長メニューでの候補巡回" if not first_key else "横長メニューの初回Tabを一括送信"
                keys = [b"\t"] * 5 + [b"\x1b[Z", b"\x10", b"\x0e", b"\t\t", b"\t", b"\x1b\x0c"]
                differences = mode_differences(
                    width, label, b"", b":set wild" + first_key, keys,
                    b"", saved=WRAPPED, startup_config=config,
                )
                yield width, label, differences


def candidate_wrap_cases():
    with tempfile.TemporaryDirectory(prefix="rv-narrow-candidate-") as directory:
        config = Path(directory) / "settings.vim"
        for option in ("nowildmenu", "wildmenu"):
            config.write_text(f"set {option}\n")
            for width in (8, 10, 11):
                label = f"候補入力中の折り返し {option}"
                keys = [b"\t", b"\t", b"\t", b"\x1b[Z", b"\x1b\x0c"]
                differences = mode_differences(
                    width, label, b"", b":set n", keys,
                    b"", saved=WRAPPED, startup_config=config,
                )
                yield width, label, differences


def long_wildmenu_cases():
    with tempfile.TemporaryDirectory(prefix="rv-narrow-long-menu-") as directory:
        root = Path(directory)
        config = root / "settings.vim"
        config.write_text("set wildmenu\n")
        for logical_rows, stem, boundary in (
            (3, "prefix-extra-long-", False),
            (4, "prefix-" + "long-" * 5, False),
            (4, "prefix-" + "long-" * 6, True),
        ):
            fixtures = root / (str(logical_rows) + ("-boundary" if boundary else ""))
            fixtures.mkdir()
            for suffix in ("one", "two", "four" if boundary else "three"):
                name = stem + suffix
                assert len(":edit " + name) // 12 + 1 == logical_rows
                (fixtures / name).write_bytes(WRAPPED)
            for width in (8, 10, 11):
                label = f"横長メニューの候補が{logical_rows}論理行" + ("で右端付近" if boundary else "")
                keys = [b"\t", b"\t", b"\t", b"\x1b[Z", b"\x1b\x0c"]
                differences = mode_differences(
                    width, label, b"", b":edit pre", keys,
                    b"", saved=WRAPPED, startup_config=config, cwd=fixtures,
                )
                yield width, label, differences


def status_wildmenu_cases():
    with tempfile.TemporaryDirectory(prefix="rv-narrow-status-menu-") as directory:
        config = Path(directory) / "settings.vim"
        body = b"alpha\nnext\nlast\n"
        keys = [
            b"\t", b"\x1b", b"\x0c",
            b":se", b"\t", b"\t", b"\x1b", b"\x0c",
            b":se", b"\t", b"\t", b"\x1b[Z", b"\x1b", b"\x0c",
        ]
        for status in (0, 1):
            config.write_text(f"set wildmenu laststatus={status} ttimeoutlen=20\n")
            for width in (8, 10, 11, 12):
                label = f"ステータス行で開く横長メニュー laststatus={status}"
                differences = mode_differences(
                    width, label, b"", b":se", keys, b"",
                    saved=body, startup_config=config, body=body,
                )
                yield width, label, differences


def existing_status_wildmenu_cases():
    with tempfile.TemporaryDirectory(prefix="rv-existing-status-menu-") as directory:
        root = Path(directory)
        config = root / "settings.vim"
        source = root / "fixed-source"
        body = b"alpha\nnext\nlast\n"
        keys = [
            b"\t", b"\t", b"\x1b[Z", b"\x1b", b"\x0c",
            b":se", b"\t", b"\t", b"\x1b", b"\x0c",
        ]
        for option in ("noruler", "ruler"):
            config.write_text(f"set wildmenu laststatus=2 ttimeoutlen=20 {option}\n")
            for width in (8, 10, 11, 12):
                label = f"常設ステータス行で開く横長メニュー {option}"
                differences = mode_differences(
                    width, label, b"", b":se", keys, b"", saved=body,
                    startup_config=config, cwd=root, body=body, source_path=source,
                )
                yield width, label, differences


def body_redraw_cases():
    with tempfile.TemporaryDirectory(prefix="rv-narrow-redraw-") as directory:
        root = Path(directory)
        config = root / "settings.vim"
        source = root / "fixed-source"
        for option, geometries in (
            ("nonumber", [(width, length) for width in (7, 8, 9, 10)
                          for length in (width, width + 1, 12, 13)]),
            ("number", [(8, 4), (8, 5), (8, 8), (8, 9)]),
        ):
            config.write_text(f"set {option} laststatus=2 ruler ttimeoutlen=20\n")
            for width, length in geometries:
                label = f"本文を再描画 {option} {length}セル"
                body = b"abcdefghijklm"[:length] + b"\nnext\nlast\n"
                differences = mode_differences(
                    width, label, b"", b"\x0c", [b":", b"\x1b", b"\x0c"], b"",
                    saved=body, startup_config=config, cwd=root, body=body, source_path=source,
                    startup_ready=lambda frame: "~" in frame["rows"],
                )
                yield width, label, differences
        config.write_text("set nonumber laststatus=2 ruler ttimeoutlen=20\n")
        for blank_lines in range(1, 4):
            label = f"折り返した本文の次に空行が{blank_lines}行"
            body = b"abcdefghi" + b"\n" * (blank_lines + 1) + b"next\nlast\n"
            differences = mode_differences(
                8, label, b"", b"\x0c", [b":", b"\x1b", b"\x0c"], b"",
                saved=body, startup_config=config, cwd=root, body=body, source_path=source,
                startup_ready=lambda frame: "~" in frame["rows"],
            )
            yield 8, label, differences


def number_gutter_redraw_cases(golden):
    lines = [f"row-{line:02}\n".encode() for line in range(1, 37)]
    body = b"".join(lines)
    short_body = b"".join(lines[:3])
    with tempfile.TemporaryDirectory(prefix="rv-narrow-number-redraw-") as directory:
        root = Path(directory)
        config = root / "settings.vim"
        config.write_text("set shortmess+=F ttimeoutlen=20\n")
        for width in (8, 9, 10, 11, 12):
            for label, command, following in (
                ("行番号設定とEnterを分けて送信", b":", [b"set number", b"\r"]),
                ("行番号設定の続きをEnterと送信", b":", [b"set number\r"]),
                ("行番号設定とEnterを一括送信", b":set number\r", []),
            ):
                yield width, label, mode_differences(
                    width, label, b"", command, following + [b"\x0c"], b"",
                    saved=body, startup_config=config, cwd=root, body=body,
                    golden_frames=golden.pop((width, label)),
                )
        for width in (8, 10, 12):
            for label, command, content in (
                ("短い本文に行番号を付ける", b"set number", short_body),
                ("短縮名で行番号を切り替える", b"set nu!", body),
            ):
                yield width, label, mode_differences(
                    width, label, b"", b":", [command, b"\r", b"\x0c"], b"",
                    saved=content, startup_config=config, cwd=root, body=content,
                    golden_frames=golden.pop((width, label)),
                )


def wrapped_option_redraw_cases(golden):
    body = b"".join(f"row-{line:02}\n".encode() for line in range(1, 37))
    with tempfile.TemporaryDirectory(prefix="rv-wrapped-option-") as directory:
        root = Path(directory)
        config = root / "settings.vim"
        config.write_text("set shortmess+=F ttimeoutlen=20 number\n")
        for width in (8, 9, 10, 11, 12):
            for label, command, response in (
                ("行番号欄を広げる", b"set numberwidth=6", b"\r"),
                ("行番号欄の幅を維持", b"set numberwidth=4", b"\r"),
                ("本文を変えない設定", b"set shiftwidth=6", b"\r"),
                ("折り返す設定入力を取り消す", b"set numberwidth=6", b"\x1b"),
            ):
                yield width, label, mode_differences(
                    width, label, b"\x0c", b":", [command, response, b"\x0c"], b"",
                    saved=body, startup_config=config, cwd=root, body=body,
                    golden_frames=golden.pop((width, label)),
                )


def short_number_width_cases(golden):
    body = b"".join(f"row-{line:02}\n".encode() for line in range(1, 37))
    with tempfile.TemporaryDirectory(prefix="rv-short-number-width-") as directory:
        root = Path(directory)
        config = root / "settings.vim"
        for width in (8, 9, 10, 11, 12):
            for old_width, new_width in ((4, 6), (6, 4)):
                config.write_text(
                    f"set shortmess+=F ttimeoutlen=20 number numberwidth={old_width}\n"
                )
                command = f"se nuw={new_width}".encode()
                for entered, following, input_label in (
                    (b":", [command, b"\r"], "Enterのみ"),
                    (b":", [command + b"\r"], "文字とEnter"),
                    (b":" + command + b"\r", [], "一括入力"),
                ):
                    label = f"行番号欄を{old_width}列から{new_width}列に変更 {input_label}"
                    yield width, label, mode_differences(
                        width, label, b"\x0c", entered, following + [b"\x0c"], b"",
                        saved=body, startup_config=config, cwd=root, body=body,
                        golden_frames=golden.pop((width, label)),
                    )


def number_gutter_golden_cases():
    # 固定参照 Vim 8.2.3995 の24行PTYで採取した画面。
    fixture = Path(__file__).with_name("narrow-number-gutter-native.json")
    records = json.loads(fixture.read_text(encoding="utf-8"))
    golden = {(record["geometry"][1], record["label"]): record["phases"] for record in records}
    assert len(golden) == len(records), "行番号欄の固定画面に重複したケースがあります"
    yield from chain(
        number_gutter_redraw_cases(golden),
        wrapped_option_redraw_cases(golden),
        short_number_width_cases(golden),
    )
    assert not golden, ("未使用の行番号欄の固定画面", list(golden))


def narrow_completion_list_cases():
    with tempfile.TemporaryDirectory(prefix="rv-narrow-list-") as directory:
        root = Path(directory)
        config = root / "settings.vim"
        config.write_text("set wildmenu ttimeoutlen=20\n")
        body = b"alpha\nnext\nlast\n"
        for suffix in ("one", "two", "three"):
            (root / ("prefix-long-" + suffix)).write_bytes(body)
        for width in (7, 8, 10, 11, 12, 80):
            for label, command in (("コマンド候補の一覧", b":se"),
                                   ("ファイル名候補の一覧", b":edit pre")):
                differences = mode_differences(
                    width, label, b"", command, [b"\x04", b"\x04", b"\x1b", b"\x0c"],
                    b"", saved=body, startup_config=config, cwd=root, body=body,
                )
                yield width, label, differences
                if width in (7, 8, 11):
                    batched = label + "とCtrl-Dを一括入力"
                    differences = mode_differences(
                        width, batched, b"", command + b"\x04", [b"\x1b", b"\x0c"],
                        b"", saved=body, startup_config=config, cwd=root, body=body,
                    )
                    yield width, batched, differences
                if width in (8, 12, 80):
                    interrupted = label + "をCtrl-Cで閉じる"
                    differences = mode_differences(
                        width, interrupted, b"", command, [b"\x04", b"\x03", b"j", b"\x0c"],
                        b"", saved=body, cwd=root, body=body, startup_config=config,
                    )
                    yield width, interrupted, differences


def completion_list_continuation_cases(label_start, settings, keys,
                                       commands=(b":se", b":edit pre")):
    with tempfile.TemporaryDirectory(prefix="rv-list-continuation-") as directory:
        root = Path(directory)
        config = root / "settings.vim"
        body = b"alpha\nnext\nlast\n"
        for suffix in ("one", "two", "three"):
            (root / ("prefix-long-" + suffix)).write_bytes(body)
        for option in ("wildmenu", "nowildmenu"):
            config.write_text(f"set {option}{settings} ttimeoutlen=20\n")
            for width in (8, 10, 11, 12):
                for command in commands:
                    label = f"{label_start} {option} {command.decode()}"
                    differences = mode_differences(
                        width, label, b"", command, keys,
                        b"", saved=body, cwd=root, body=body, startup_config=config,
                    )
                    yield width, label, differences


def tab_after_completion_list_cases():
    return completion_list_continuation_cases(
        "候補一覧からTab", "", [b"\x04", b"\t", b"\t", b"\x1b", b"\x0c"],
    )


def staged_completion_list_cases():
    return completion_list_continuation_cases(
        "wildmode=list,full", " wildmode=list,full", [b"\t", b"\t", b"\t", b"\x1b", b"\x0c"],
    )


def same_stage_completion_list_cases():
    return completion_list_continuation_cases(
        "wildmode=list:full", " wildmode=list:full", [b"\t", b"\t", b"\t", b"\x1b", b"\x0c"],
        commands=(b":se", b":edit pre", b":edit prefix-"),
    )


def longest_then_list_cases():
    return completion_list_continuation_cases(
        "wildmode=longest,list,full", " wildmode=longest,list,full",
        [b"\t", b"\t", b"\t", b"\x1b", b"\x0c"],
    )


def longest_then_select_from_list_cases():
    return completion_list_continuation_cases(
        "wildmode=longest,list:full", " wildmode=longest,list:full",
        [b"\t", b"\t", b"\t", b"\x1b", b"\x0c"],
        commands=(b":se", b":edit pre", b":edit prefix-"),
    )


def list_longest_cases():
    return completion_list_continuation_cases(
        "wildmode=list:longest", " wildmode=list:longest",
        [b"\t", b"\t", b"\t", b"\x1b", b"\x0c"],
        commands=(b":se", b":edit pre", b":edit prefix-"),
    )


def full_then_list_longest_cases():
    return completion_list_continuation_cases(
        "wildmode=full,list:longest", " wildmode=full,list:longest",
        [b"\t", b"\t", b"\t", b"\x1b", b"\x0c"],
        commands=(b":se", b":edit pre", b":edit prefix-"),
    )


def repeat_selected_completion_list_cases():
    return completion_list_continuation_cases(
        "候補選択後にCtrl-D", "", [b"\x04", b"\t", b"\x04", b"\t", b"\x1b", b"\x0c"],
    )


def narrow_completion_pager_cases():
    with tempfile.TemporaryDirectory(prefix="rv-narrow-pager-") as directory:
        root = Path(directory)
        config = root / "settings.vim"
        config.write_text("set more wildmenu ttimeoutlen=20\n")
        body = b"alpha\nnext\nlast\n"
        for index in range(22):
            (root / f"entry-long-{index:02}").write_bytes(body)
        for width in (8, 12):
            for height in (8, 12):
                for command in (b":edit ent", b":edit entry-"):
                    for keys in ([b"q"], [b"G"], [b"j", b" ", b"q"], [b"?", b"q"], [b"\x03"]):
                        label = f"候補一覧のページ送り {height} {command.decode()} {keys}"
                        differences = mode_differences(
                            width, label, b"", command, [b"\x04", *keys, b"\x1b", b"\x0c"],
                            b"", saved=body, cwd=root, body=body, startup_config=config,
                            height=height,
                        )
                        yield width, label, differences


def resize_narrow_completion_pager_cases():
    with tempfile.TemporaryDirectory(prefix="rv-narrow-pager-resize-") as directory:
        root = Path(directory)
        config = root / "settings.vim"
        config.write_text("set more wildmenu ttimeoutlen=20\n")
        body = b"alpha\nnext\nlast\n"
        for index in range(22):
            (root / f"entry-long-{index:02}").write_bytes(body)
        for command in (b":edit ent", b":edit entry-"):
            sequences = [
                [size, *keys]
                for size in ((12, 10), (12, 12), (12, 16), (14, 8), (8, 8))
                for keys in ([b"q"], [b"G"], [b"j", b"q"])
            ]
            sequences.extend((
                [(12, 8), b"q"],
                [(12, 10), (12, 8), b"G"],
                [(14, 10), (12, 8), b"j", b"q"],
            ))
            for width, scenarios in (
                (8, sequences),
                (12, [[(12, 8), b"q"], [(12, 10), (12, 8), b"G"],
                      [(14, 10), (12, 8), b"j", b"q"]]),
                (16, [[(12, 18), (12, 8), b"q"], [(12, 18), (12, 8), b"G"]]),
            ):
                for steps in scenarios:
                    label = f"候補一覧中のリサイズ {command.decode()} {steps}"
                    differences = mode_differences(
                        width, label, b"", command, [b"\x04", *steps, b"\x1b", b"\x0c"],
                        b"", saved=body, cwd=root, body=body, startup_config=config,
                        height=12,
                    )
                    yield width, label, differences


def backtrack_narrow_completion_pager_cases():
    with tempfile.TemporaryDirectory(prefix="rv-narrow-pager-back-") as directory:
        root = Path(directory)
        config = root / "settings.vim"
        config.write_text("set more wildmenu ttimeoutlen=20\n")
        body = b"alpha\nnext\nlast\n"
        for index in range(22):
            (root / f"entry-long-{index:02}").write_bytes(body)
        for width in (8, 10, 12):
            for command in (b":edit ent", b":edit entry-"):
                for steps in ([b"b", b"q"], [b"b", (12, 11), b"j", b"q"],
                              [b" ", b"b", b"j", b"q"], [b" ", b"k", b"q"],
                              [b" ", b" ", b"b", b"G"],
                              [b" ", b"b", (12, 11), b"j", b"q"]):
                    label = f"候補一覧のページ戻り {command.decode()} {steps}"
                    differences = mode_differences(
                        width, label, b"", command, [b"\x04", *steps, b"\x1b", b"\x0c"],
                        b"", saved=body, cwd=root, body=body, startup_config=config, height=12,
                    )
                    yield width, label, differences


def backtrack_after_edit_report_cases():
    with tempfile.TemporaryDirectory(prefix="rv-narrow-edit-report-") as directory:
        root = Path(directory)
        config = root / "settings.vim"
        config.write_text("set more wildmenu ttimeoutlen=20\n")
        body = b"alpha\nnext\nlast\n"
        (root / "buf-seed").write_bytes(body)
        for index in range(22):
            (root / f"entry-long-{index:02}").write_bytes(body)
        for width in (8, 10, 12):
            for steps in ([b"b", b"q"], [b"b", (12, 11), b"j", b"q"]):
                label = f":edit の読込報告に戻る {steps}"
                yield width, label, mode_differences(
                    width, label, b":e buf-seed\r", b":edit ent",
                    [b"\x04", *steps, b"\x1b", b"\x0c"], b"", saved=body, cwd=root,
                    body=body, startup_config=config, height=12,
                )
        loaded = b"bravo\nnew\nlast\n"
        (root / "buf-seed").write_bytes(loaded)
        for width in (8, 10, 12):
            for steps in ([b"b", b"q"], [b"b", (12, 11), b"j", b"q"]):
                label = f":edit で本文を差し替えた後の読込報告 {steps}"
                yield width, label, mode_differences(
                    width, label, b"", b":e buf-seed",
                    [b"\r", b":edit ent", b"\x04", *steps, b"\x1b", b"\x0c"], b"",
                    saved=loaded, cwd=root, body=body, startup_config=config, height=12,
                )
        for current in (body, loaded):
            (root / "buf-seed").write_bytes(current)
            for width in (8, 10, 12):
                for steps in ([b"b", b"q"], [b"b", (12, 11), b"j", b"q"]):
                    label = f":edit と次のコマンドを同時に入力 {current[:5]!r} {steps}"
                    yield width, label, mode_differences(
                        width, label, b"", b":e buf-seed\r:edit ent",
                        [b"\x04", *steps, b"\x1b", b"\x0c"], b"", saved=current, cwd=root,
                        body=body, startup_config=config, height=12,
                    )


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
    for width in (8, 10, 12, 13):
        for label, keys, following, inserted in MODE_CASES:
            differences = mode_differences(width, label, b"", keys, following, inserted)
            print(width, label, differences, flush=True)
            if differences:
                failures.append((width, label, differences))
    for width in (8, 12, 19, 20, 21):
        label = "paste付きInsert"
        differences = mode_differences(width, label, b":set paste\r", b"j",
                                       [b"iX", b"\x1b:", b"\x1b\x0c"], b"X")
        print(width, label, differences, flush=True)
        if differences:
            failures.append((width, label, differences))
    for width, mode in [(8, b"v"), (10, b"v"), (12, b"v"), (13, b"v"),
                        (12, b"V"), (17, b"V"), (18, b"V")]:
        label = f"Visual {mode.decode()}"
        differences = mode_differences(width, label, b"", b"j",
                                       [mode, b"l", b"\x1b", b":", b"\x1b\x0c"], b"")
        print(width, label, differences, flush=True)
        if differences:
            failures.append((width, label, differences))
    for width in (8, 12, 13):
        label = "Insert表示中のリサイズ"
        differences = mode_differences(width, label, b"", b"j",
                                       [b"iX", (24, 13), (24, 12), b"\x1b:", b"\x1b\x0c"], b"X")
        print(width, label, differences, flush=True)
        if differences:
            failures.append((width, label, differences))
    for width, label, differences in open_line_cases():
        print(width, label, differences, flush=True)
        if differences:
            failures.append((width, label, differences))
    with tempfile.TemporaryDirectory(prefix="rv-narrow-input-") as directory:
        config = Path(directory) / "settings.vim"
        config.write_text("set nowildmenu\n")
        value_completion = ("現在値補完", b":set wildmode=", [b"\t", b"\t", b"\x1b\x0c"])
        for width in (8, 10, 11):
            for label, keys, following in [*WRAPPED_INPUT, value_completion]:
                differences = mode_differences(
                    width, label, b"", keys, following, b"", saved=WRAPPED, startup_config=config,
                )
                print(width, label, differences, flush=True)
                if differences:
                    failures.append((width, label, differences))
    for width, label, differences in unique_wildmenu_value_cases():
        print(width, label, differences, flush=True)
        if differences:
            failures.append((width, label, differences))
    for width, label, differences in narrow_completion_cycle_cases():
        print(width, label, differences, flush=True)
        if differences:
            failures.append((width, label, differences))
    for width, label, differences in batched_completion_cases():
        print(width, label, differences, flush=True)
        if differences:
            failures.append((width, label, differences))
    for width, label, differences in narrow_wildmenu_cases():
        print(width, label, differences, flush=True)
        if differences:
            failures.append((width, label, differences))
    for width, label, differences in candidate_wrap_cases():
        print(width, label, differences, flush=True)
        if differences:
            failures.append((width, label, differences))
    for width, label, differences in long_wildmenu_cases():
        print(width, label, differences, flush=True)
        if differences:
            failures.append((width, label, differences))
    for width, label, differences in status_wildmenu_cases():
        print(width, label, differences, flush=True)
        if differences:
            failures.append((width, label, differences))
    for width, label, differences in existing_status_wildmenu_cases():
        print(width, label, differences, flush=True)
        if differences:
            failures.append((width, label, differences))
    for width, label, differences in body_redraw_cases():
        print(width, label, differences, flush=True)
        if differences:
            failures.append((width, label, differences))
    for width, label, differences in number_gutter_golden_cases():
        print(width, label, differences, flush=True)
        if differences:
            failures.append((width, label, differences))
    for width, label, differences in narrow_completion_list_cases():
        print(width, label, differences, flush=True)
        if differences:
            failures.append((width, label, differences))
    for width, label, differences in tab_after_completion_list_cases():
        print(width, label, differences, flush=True)
        if differences:
            failures.append((width, label, differences))
    for width, label, differences in staged_completion_list_cases():
        print(width, label, differences, flush=True)
        if differences:
            failures.append((width, label, differences))
    for width, label, differences in repeat_selected_completion_list_cases():
        print(width, label, differences, flush=True)
        if differences:
            failures.append((width, label, differences))
    for width, label, differences in narrow_completion_pager_cases():
        print(width, label, differences, flush=True)
        if differences:
            failures.append((width, label, differences))
    for width, label, differences in same_stage_completion_list_cases():
        print(width, label, differences, flush=True)
        if differences:
            failures.append((width, label, differences))
    for width, label, differences in longest_then_list_cases():
        print(width, label, differences, flush=True)
        if differences:
            failures.append((width, label, differences))
    for width, label, differences in longest_then_select_from_list_cases():
        print(width, label, differences, flush=True)
        if differences:
            failures.append((width, label, differences))
    for width, label, differences in list_longest_cases():
        print(width, label, differences, flush=True)
        if differences:
            failures.append((width, label, differences))
    for width, label, differences in full_then_list_longest_cases():
        print(width, label, differences, flush=True)
        if differences:
            failures.append((width, label, differences))
    for width, label, differences in resize_narrow_completion_pager_cases():
        print(width, label, differences, flush=True)
        if differences:
            failures.append((width, label, differences))
    for width, label, differences in backtrack_narrow_completion_pager_cases():
        print(width, label, differences, flush=True)
        if differences:
            failures.append((width, label, differences))
    for width, label, differences in backtrack_after_edit_report_cases():
        print(width, label, differences, flush=True)
        if differences:
            failures.append((width, label, differences))
    assert not failures, failures


if __name__ == "__main__":
    main()
