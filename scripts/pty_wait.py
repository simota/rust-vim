"""PTYの出力を受け取りながら子プロセスの終了を待つ。"""
import errno
import os
import select
import subprocess
import time


def wait_for_exit(process, master, output, timeout=5):
    deadline = time.monotonic() + timeout
    while process.poll() is None:
        remaining = deadline - time.monotonic()
        if remaining <= 0:
            raise subprocess.TimeoutExpired(process.args, timeout, output=bytes(output))
        if select.select([master], [], [], min(.05, remaining))[0]:
            try:
                output.extend(os.read(master, 65536))
            except OSError as error:
                if error.errno != errno.EIO:
                    raise
    return process.wait()
