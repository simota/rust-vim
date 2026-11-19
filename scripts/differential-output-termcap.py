#!/usr/bin/env python3
"""XTerm出力機能の初期値と設定操作を、固定Vimの実端末と比較する。"""
import errno, fcntl, json, os, pty, re, select, shutil, struct, subprocess, tempfile, termios, time
from pathlib import Path

output = Path(os.environ.get('RV_OUTPUT_TERMCAP_STATES', 'target/output-termcap-states.json'))
root = Path.cwd()
reference = shutil.which('vim')
assert subprocess.check_output([reference, '--version'], text=True).startswith('VIM - Vi IMproved 8.2 ')
table = (root / 'crates/rv-ex/src/options/terminal_codes.rs').read_text().split('const OUTPUT_CODES:')[1].split('];')[0]
names = ['t_'+name for name in re.findall(r'\*b"([a-zA-Z0-9]{2})"', table)]
assert len(names) == len(set(names))
commands = [
    'set t_Co?', 'setlocal t_Co=16', 'setglobal t_Co?', 'set t_Co+=2', 'set t_Co?',
    'set t_Co-=2', 'set t_Co?', 'set t_Co^=x', 'set t_Co?', 'set t_Co<',
    'set t_Co=0', 'set t_Co?', 'set t_Co=foo', 'set t_Co?', 'set t_Co&vi', 'set t_Co?',
    'set t_cl?', 'set <t_cl>?', 'set local t_cl', 'set t_cl=LEAF', 'setglobal t_cl?',
    'setlocal t_cl+=X', 'set t_cl?', 'set t_cl-=EA', 'set t_cl?', 'set t_cl&vim',
    'set t_cl?', 'set t_be?', 'set t_AB?', 'set t_8f?', 'set t_XX?',
    'set t_cm?', 'set t_cm=', 'set t_cm?', 'set t_cm&', 'set t_cm?',
]
defs = json.dumps(names)
cmds = json.dumps(commands)
with tempfile.TemporaryDirectory(prefix='rv-output-termcap-') as directory:
    base = Path(directory)
    path = base / 'native.vim'
    path.write_text(f"""
    function! Value(name)
        let val = getbufvar(bufnr('%'), '&' .. a:name)
        return map(range(strlen(val)), {{_, i -> char2nr(strpart(val, i, 1))}})
    endfunction
    let g:initial = map({defs}, {{_, name -> [name, Value(name)]}})
    let g:rows = []
    for cmd in {cmds}
        let v:errmsg = ''
        let report = execute('silent! ' .. cmd)
        call add(g:rows, [cmd, v:errmsg, report, Value('t_Co'), Value('t_cl'), Value('t_cm')])
    endfor
    call writefile([json_encode([g:initial, g:rows])], $RV_OUTPUT_TERM)
    qa!
    """)
    master, slave = pty.openpty()
    fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
    before = termios.tcgetattr(slave)
    out = base / 'native.json'
    proc = subprocess.Popen([reference, '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-T', 'xterm-256color',
                             '-S', str(path)], stdin=slave, stdout=slave, stderr=slave,
                            env={**os.environ, 'TERM':'xterm-256color','RV_OUTPUT_TERM':str(out)})
    raw = bytearray()
    try:
        deadline = time.monotonic()+15
        while proc.poll() is None:
            assert time.monotonic()<deadline
            if select.select([master], [], [], .02)[0]:
                try:
                    raw.extend(os.read(master, 65536))
                except OSError as e:
                    if e.errno != errno.EIO:
                        raise
        assert proc.wait() == 0 and termios.tcgetattr(slave) == before
    finally:
        if proc.poll() is None:
            proc.kill()
            proc.wait()
        os.close(master)
        os.close(slave)
    defaults, records = json.loads(out.read_bytes())

assert len(defaults) == len(names) == 84 and len(records) == len(commands) == 36
driver = Path(os.environ.get('RV_OUTPUT_TERMCAP_DRIVER',
                            'target/debug/examples/terminal-settings-driver'))

def query(commands, names):
    request = {
        'commands': commands,
        'names': [list(name[2:].encode()) for name in names],
        'reports': True,
        'terminal_profile': True,
        'output_terminal_codes': True,
    }
    return json.loads(subprocess.check_output([driver], input=json.dumps(request), text=True,
                                              timeout=10))

initial = query([], names)
assert initial['values'] == [value for _, value in defaults] and initial['reports'] == []
observations = []
for i, (cmd, error, report, colors, clear, cursor_address) in enumerate(records):
    expected = {'failed': bool(error), 'message': None if error else (report.strip('\n') or None)}
    result = query(commands[:i + 1], ['t_Co', 't_cl', 't_cm'])
    observations.append({'command': cmd, 'native': expected, 'rust': result['reports'][-1],
                         'native_values': [colors, clear, cursor_address], 'rust_values': result['values']})
    assert result['reports'][-1] == expected and result['values'] == [colors, clear, cursor_address], observations[-1]
    assert result['text'] == 'abc' and result['cursor'] == [1, 1]
output.parent.mkdir(parents=True, exist_ok=True)
output.write_text(json.dumps({'initial': defaults, 'observations': observations, 'native_raw': list(raw)}))
print(f'Output termcap: {len(defaults)} defaults and {len(records)} operations matched', flush=True)
