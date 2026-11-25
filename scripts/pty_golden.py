"""Compare PTY screens against observations recorded with the fixed Vim."""

import json


def load_frames(path):
    records = json.loads(path.read_text(encoding="utf-8"))
    frames = {(tuple(record["geometry"]), record["label"]): record["phases"]
              for record in records}
    assert len(frames) == len(records), ("duplicate fixed screen cases", path)
    return frames


def check_frames(case, expected, native, rust):
    for editor, actual in (("Vim", native), ("rust-vim", rust)):
        assert len(actual) == len(expected), (
            "fixed screen count", case, editor, len(expected), len(actual),
        )
        for phase, (fixed, frame) in enumerate(zip(expected, actual)):
            assert frame == fixed, ("fixed screen", case, editor, phase, fixed, frame)
