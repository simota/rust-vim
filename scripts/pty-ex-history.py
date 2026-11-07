#!/usr/bin/env python3
"""数字指定のEx履歴移動を実端末の保存byteと端末属性で比較する。"""
import importlib.util,json,os,shutil,subprocess
from pathlib import Path
spec=importlib.util.spec_from_file_location('mapping_pty',Path(__file__).with_name('pty-mapping.py'));helper=importlib.util.module_from_spec(spec);spec.loader.exec_module(helper)
fixtures=[
 ([(b'xx:earlier\r',0)],b'bcdef\n'),
 ([(b'xxx:earlier 2\r',0)],b'bcdef\n'),
 ([(b'xxx:earlier 0\r',0)],b'def\n'),
 ([(b'xxx:earlier 20\r',0)],b'abcdef\n'),
 ([(b'xxuu:later\r',0)],b'bcdef\n'),
 ([(b'xxuu:later 2\r',0)],b'cdef\n'),
 ([(b'xxuu:later 20\r',0)],b'cdef\n'),
 ([(b'xxuiZ',0),(b'\x1b',.16),(b':earlier 1\r',0)],b'cdef\n'),
 ([(b'xxuiZ',0),(b'\x1b',.16),(b':earlier 2\r',0)],b'bcdef\n'),
 ([(b'xxuiZ',0),(b'\x1b',.16),(b':earlier 1\r:later 1\r',0)],b'Zbcdef\n'),
 ([(b'xx:earlier 1\r:later 0\r',0)],b'bcdef\n'),
 ([(b'xx:earlier 01\r',0)],b'bcdef\n'),
 ([(b'xx:earlier -1\r',0)],b'cdef\n'),
 ([(b'xx:earlier 1|d\r',0)],b''),
 ([(b'xx:earlier 1x|d\r',0)],b'cdef\n'),
]
assert len(fixtures)==15
fixtures.extend(([(keys,0)],expected) for keys,expected in [
 (b'x:w\rx:earlier 1f\r',b'bcdef\n'),
 (b'x:w\rx:w\r:earlier 1f\r',b'bcdef\n'),
 (b'x:w\rx:w\r:earlier 2f\r',b'abcdef\n'),
 (b'xx:earlier 1f\r',b'abcdef\n'),
 (b'x:w\rxx:earlier 1f\r:later 1f\r',b'def\n'),
 (b'x:w\rx:w\rxx:earlier 2f\r',b'bcdef\n'),
 (b'xx:earlier 0f\r',b'abcdef\n'),
 (b'x:w\rx:earlier 0f\r',b'bcdef\n'),
 (b'x:w\rx:later 0f\r',b'bcdef\n'),
 (b'x:w\r:w\rx:earlier 1f\r',b'bcdef\n'),
 (b'x:w\r:w\rx:earlier 2f\r',b'abcdef\n'),
 (b'x:w\r:w\rx:earlier 1f\r:later 1f\r',b'cdef\n'),
])
assert len(fixtures)==27
fixtures.extend(([(keys,0)],expected) for keys,expected in [
 (b'xxxx:earlier 3\r:later 9223372036854775807\r',b'cdef\n'),
 (b':w\rxxuu:later 9223372036854775807f\r',b'abcdef\n'),
 (b'x:w\rx:w\rxx:earlier 2f\r:later 9223372036854775807f\r',b'cdef\n'),
 (b'xxxx:earlier 3\r:later 999999999999999999999999999999\r',b'cdef\n'),
])
assert len(fixtures)==31
fixtures.extend([
 ([(b'xxx:earlier 1m\r',0)],b'abcdef\n'),
 ([(b'xxx:earlier 1h\r',0)],b'abcdef\n'),
 ([(b'xxx:earlier 1d\r',0)],b'abcdef\n'),
 ([(b'xxx:later 1d\r',0)],b'def\n'),
 ([(b'xxx:earlier 1d\r:later 1d\r',0)],b'def\n'),
 ([(b'xxx:earlier 0s\r',0)],b'def\n'),
 ([(b'x',2.1),(b'x',2.1),(b'x:earlier 1s\r',0)],b'cdef\n'),
 ([(b'x',2.1),(b'x',2.1),(b'x:earlier 3s\r',0)],b'bcdef\n'),
 ([(b'x',2.1),(b'x',2.1),(b'x:earlier 1s\r:later 1s\r',0)],b'def\n'),
 ([(b'xxx:earlier 9223372036854775807m\r',0)],b'def\n'),
 ([(b'xxx:later 9223372036854775807m\r',0)],b'abcdef\n'),
 ([(b':nmap Q iA<Esc>:w<CR>iB<Esc>\rQ:earlier 1m\r',0)],b'abcdef\n'),
 ([(b'xxx:earlier 1m|d\r',0)],b''),
])
assert len(fixtures)==44
branches=[step for _ in range(30) for step in [(b'iA',0),(b'\x1b',.16),(b'u',0)]]
fixtures.extend([
 ([(b':undolist\r\rx',0)],b'bcdef\n'),
 ([(b'x:undolist\r\rx',0)],b'cdef\n'),
 (branches+[(b':undolist\r \rx',0)],b'bcdef\n'),
 (branches+[(b':undolist\rqx',0)],b'bcdef\n'),
 ([(b':nmap <silent> Q :undolist<CR>\rxQ\rx',0)],b'cdef\n'),
])
assert len(fixtures)==49
fixtures.append(([(b':nmap <CR> x\rx:undolist|normal! x\r\rx',0)],b'def\n'))
assert len(fixtures)==50
fixtures.extend([
 (branches+[(b':undolist|d\r ',0)],b''),
 (branches+[(b':undolist|d\rq',0)],b'abcdef\n'),
 (branches+[(b':undolist|normal! x\r ',0)],b'bcdef\n'),
 (branches+[(b':nmap Q :undolist<CR>x\rQ ',0)],b'bcdef\n'),
])
if __name__=='__main__':
 assert subprocess.check_output([shutil.which('vim'),'--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
 out=[];failures=[];path=Path(os.environ.get('RV_HISTORY_PTY_OBSERVATIONS','/tmp/rust-vim-ex-history-pty.json'))
 for index,(steps,expected) in enumerate(fixtures):
  native=helper.run(index,'',steps,True);rust=helper.run(index,'',steps,False)
  item={'case':index,'steps':[(list(keys),delay) for keys,delay in steps],'expected':list(expected),'native':native,'rust':rust,'terminal_restoration':True};out.append(item)
  if native!=rust or native!=list(expected):failures.append(item)
  path.write_text(json.dumps({'observations':out,'failures':failures},ensure_ascii=False))
  print('history pty',index,len(fixtures),'failures',len(failures),flush=True)
 assert len(out)==54 and not failures,failures
 print('Ex numeric/file/time/undolist history pty:',len(out),'saves and terminal restoration matched')
