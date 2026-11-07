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
if __name__=='__main__':
 assert subprocess.check_output([shutil.which('vim'),'--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
 out=[];failures=[];path=Path(os.environ.get('RV_HISTORY_PTY_OBSERVATIONS','/tmp/rust-vim-ex-history-pty.json'))
 for index,(steps,expected) in enumerate(fixtures):
  native=helper.run(index,'',steps,True);rust=helper.run(index,'',steps,False)
  item={'case':index,'steps':[(list(keys),delay) for keys,delay in steps],'expected':list(expected),'native':native,'rust':rust,'terminal_restoration':True};out.append(item)
  if native!=rust or native!=list(expected):failures.append(item)
  path.write_text(json.dumps({'observations':out,'failures':failures},ensure_ascii=False))
  print('history pty',index,len(fixtures),'failures',len(failures),flush=True)
 assert len(out)==15 and not failures,failures
 print('Ex numeric history pty:',len(out),'saves and terminal restoration matched')
