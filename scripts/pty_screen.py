"""PTYテストの初期行を、端末出力の分割方法に依存せず待つ。"""
import json
import os
from pathlib import Path
import select
import subprocess
import time


def wait_for_initial_line(master, data, process, expected):
    decoder = Path(__file__).resolve().parents[1] / 'target/debug/examples/command-screen'
    deadline = time.monotonic() + 10
    while True:
        if data:
            screen = json.loads(subprocess.check_output([str(decoder), '--full'], input=bytes(data), timeout=5))
            if ''.join(screen['grid'][0]).startswith(expected):
                return
        assert process.poll() is None and time.monotonic() < deadline, data[-1000:]
        if select.select([master], [], [], .02)[0]:
            data.extend(os.read(master, 65536))
