#!/usr/bin/env python3
"""空の shell によるフィルターの診断とバッファ状態を照合する。"""
import itertools
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

vim = shutil.which('vim')
assert subprocess.check_output([vim, '--version'], text=True).startswith('VIM - Vi IMproved 8.2 ')
driver = Path(os.environ.get('RV_EX_DRIVER', 'target/debug/examples/ex-driver')).resolve()
output = Path(os.environ.get('RV_EMPTY_SHELL_FILTER_OBSERVATIONS', 'target/empty-shell-filter.json'))
body = b'  first\n    second\n  third\nfourth\n'
commands = {
    'read': '2r !printf ran > attempted',
    'write': '2w !cat > attempted',
    'replace': '2!cat > attempted',
    'replace-all': '%!cat > attempted',
}
setup = r'set sh= shcf=/bin/sh\ -c'
prepare = 'normal! gg03lma'
marks = ['[', ']', '.', 'a']
native_script = r"""
execute readfile('setup')[0]
normal! gg03lma
execute join(readfile('command', 'b'), "\n")
let keys = readfile('keys', 'b')[0]
if !empty(keys)
  execute 'silent normal! ' . keys
endif
let tree = undotree()
call writefile([json_encode({'text': join(getline(1, '$'), "\n"), 'modified': &modified != 0,
      \ 'number': &number, 'cursor': getpos('.')[1:2],
      \ 'marks': map(["'[", "']", "'.", "'a"], {_, key -> getpos(key)[1:2]}),
      \ 'history': [tree.seq_cur, tree.seq_last]})], 'state')
qa!
"""


def diagnostics(data):
    messages = re.findall(r"E(?:91|485): [^\r\n]+", data.decode(errors='replace'))
    return [re.sub(r"(?<=E485: Can't read file )/tmp/(?:v\w{6}/\d+|rust-vim-filter-\w{6}/output)$",
                   "<filter output>", m)
            for m in messages]


output.parent.mkdir(parents=True, exist_ok=True)
results = []
with tempfile.TemporaryDirectory(prefix='rv-empty-filter-') as directory:
    root = Path(directory)
    (root / 'source').write_bytes(body)
    (root / 'observe.vim').write_text(native_script)
    for mode, tempfile_option, prefix, tail, keys in itertools.product(
            commands, ('shelltemp', 'noshelltemp'), ('', 'silent ', 'silent! '), ('', '\nset nu'),
            ('', 'u', 'u\x12')):
        options = f'{setup} {tempfile_option}'
        command = (prefix + commands[mode] + tail).encode()
        (root / 'setup').write_text(options + '\n')
        (root / 'command').write_bytes(command)
        (root / 'keys').write_bytes(keys.encode())
        reference = subprocess.run([vim, '-Nu', 'NONE', '-N', '-i', 'NONE', '-n', '-es', '-V1',
                                    'source', '-S', 'observe.vim'],
                                   cwd=root, capture_output=True, timeout=10)
        native = json.loads((root / 'state').read_text())
        native.update(diagnostics=diagnostics(reference.stderr), side_effect=(root / 'attempted').exists())
        assert reference.returncode == (0 if prefix == 'silent! ' else 1), reference.stderr
        assert not native['side_effect']
        (root / 'program').write_text(json.dumps({
            'commands': [options, prepare], 'byte_commands': [list(command)], 'keys': keys,
            'observe_modified': True, 'time_steps': {}, 'observed_options': ['number'],
        }))
        state = json.loads(subprocess.check_output(
            [str(driver), 'source', 'program', '--commands'], cwd=root, timeout=10))
        rust = {key: state[key] for key in ('text', 'modified', 'cursor')}
        rust.update(number=state['options']['number']['local'], marks=[state['marks'][mark] for mark in marks],
                    history=[state['history'][key] for key in ('seq_cur', 'seq_last')],
                    diagnostics=diagnostics(bytes(state['byte_command_output'][0])),
                    side_effect=(root / 'attempted').exists())
        (root / 'attempted').unlink(missing_ok=True)
        assert (root / 'source').read_bytes() == body
        differences = [name for name in native if native[name] != rust[name]]
        case = [mode, tempfile_option, prefix.strip(), bool(tail), keys]
        results.append({'case': case, 'native': native, 'rust': rust, 'differences': differences})
        output.write_text(json.dumps(results, ensure_ascii=False))
        print(case, differences, flush=True)

assert len(results) == 144 and not any(record['differences'] for record in results)
