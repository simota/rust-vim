#!/usr/bin/env python3
"""連続global readの上書き、正味件数、一度のACKとundoを比較する。"""
import importlib.util
import json
from pathlib import Path
import re

SPEC = importlib.util.spec_from_file_location(
    'read_report', Path(__file__).with_name('pty-global-read-report.py'))
REPORT = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(REPORT)
REPORT.OTHER = b'added\n'
observations = []
for readonly in [False, True]:
    for count in [1, 2, 30]:
        original_lines = [f'{"a" if row < count else "L"}{row:02}\n'.encode()
                          for row in range(max(3, count))]
        original = b''.join(original_lines)
        expected = b''.join(line + (REPORT.OTHER if row < count else b'')
                            for row, line in enumerate(original_lines))
        for report in [0, 2, 100]:
            acknowledgement = readonly or count > report
            case = (f'global-repeated-read-{readonly}-{count}-{report}', original,
                    b':set ' + (b'ro' if readonly else b'noro') + f' report={report}\r'.encode(),
                    b':g/^a/read <other>\r', readonly)

            def ready(screen):
                if 'Press ENTER' in screen['rows'][-1] or '-- More --' in screen['rows'][-1]:
                    return True
                if count == 30:
                    return screen['rows'][-3:-1] == ['a29', 'added']
                return screen['cursor'] == [0, 2 * count - 1] and screen['rows'][2 * count - 1] == 'added'

            keys = [b'\x0c', b'u', b'\x0c']
            native = REPORT.observe(case, b'', True, following=keys, ready=ready)
            actual = REPORT.observe(case, b'', False, following=keys, ready=ready)
            for result in [native, actual]:
                assert '-- More --' not in result['post']['rows'][-1]
                assert ('Press ENTER' in result['post']['rows'][-1]) == acknowledgement
                assert bytes(result['saved']) == original
                assert bytes(result['source']) == original
                assert len(result['following']) == len(keys)
                # undo前の画面本文は独立した挿入結果と照合する。
                visible = expected.decode().splitlines()
                visible = visible[-23:] if count == 30 else visible
                assert result['following'][0]['screen']['rows'][:len(visible)] == visible
            differences = [key for key in ['saved', 'source', 'exit', 'restored'] if native[key] != actual[key]]
            phases = [(key, native[key], actual[key]) for key in ['during', 'post', 'acknowledged']]
            phases += [(f'following.{index}', n['screen'], a['screen'])
                       for index, (n, a) in enumerate(zip(native['following'], actual['following']))]
            for phase, n, a in phases:
                if n is None or a is None:
                    assert n is a
                    continue
                if n['cursor'] != a['cursor']:
                    differences.append(phase + '.cursor')
                if [re.sub(r'-?\d+ seconds? ago', '<age> ago', row) for row in n['rows']] != [
                        re.sub(r'-?\d+ seconds? ago', '<age> ago', row) for row in a['rows']]:
                    differences.append(phase + '.rows')
            observations.append({'readonly': readonly, 'count': count, 'report': report,
                                 'native': native, 'rust': actual, 'differences': differences})
            (REPORT.ROOT / 'target/global-repeated-read-pty.json').write_text(json.dumps({
                'vim_version': REPORT.VERSION, 'observations': observations}))
            print(readonly, count, report, differences, flush=True)
assert len(observations) == 18
assert not any(row['differences'] for row in observations), [
    (row['readonly'], row['count'], row['report'], row['differences'])
    for row in observations if row['differences']]
print('Global repeated read: 18 Main/Native PTY pairs matched', flush=True)
