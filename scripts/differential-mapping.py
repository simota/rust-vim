#!/usr/bin/env python3
"""モード別マッピングをNativeの本文・cursor・43register・71mark・元file bytesへ照合する。"""
import json,tempfile,subprocess,os
from pathlib import Path
from mapping_reference import native_state
import shutil
version = subprocess.check_output([shutil.which('vim'), '--version'], text=True)
assert version.startswith('VIM - Vi IMproved 8.2 ')
original_cases = [
 ('nmap aa 2x','aa'),
 ('nmap a b | nmap b x','a'),
 ('nnoremap a b | nmap b x','a'),
 ('nmap x x','x'),
 ('nmap a ax','a'),
 ('nmap aa aax','aa'),
 ('nmap a x','ma'),
 ('nmap a x','ra'),
 ('nmap a x','qaq'),
 ('omap w e','dw'),
 ('omap w x','diw'),
 ('nnoremap a g | nmap g x','ag'),
 ('imap k x','ik'),
 ('nmap a x | imap a Z','ia'),
 ('map! a Z','ia'),
 ('nmap y n',':s/o/Z/gc\ryq'),
 ('nmap a x | nunmap a','aQ'),
 ('nmap a x | nmapclear','aQ'),
 ('nmap aa x | nunmap x','aa'),
 ('nmap a xx | nunmap xx','aQ'),
 ('nmap a x | nmap ab 2x','aa'),
 ('nmap a x | nmap ab 2x','ab'),
 ('nnoremap a 2x | nmap 2 j','a'),
 ('nmap a <Nop>','a'),
 ('nmap a iZ<Esc>','a'),
 ('map a x | nmap a l','va'),
 ('nmap a x | vmap a y','va'),
 ('map a x | unmap! a','a'),
]
cases=[{'setup':s,'keys':k,'initial':'one two\nthree','expected_exit':1 if i==19 else 0} for i,(s,k) in enumerate(original_cases)]
for prefix,seq,rhs in [('', 'l','x'),('n','l','x'),('v','vl\x1b','d'),('x','vl\x1b','d'),('o','dl','w'),('i','il\x1b','X'),('c',':s/l/Z/\r','x')]:
 for verb in ['map','noremap','unmap','mapclear']:
  name=prefix+verb
  for variant in range(5):
   setup=prefix+'map l '+rhs
   if verb in ['map','noremap']:setup=name+' l '+rhs
   else:setup+='|'+name+(' l' if verb=='unmap' else '')
   tail=['','u','u\x12','',''][variant]
   keys=('j0' if variant==4 else '')+seq+'\x1b'+tail
   initial='lone x two\nthree' if variant!=3 else '日本 l x\nかな'
   cases.append({'setup':setup,'keys':keys,'initial':initial,'expected_exit':0,'command':name})
for verb in ['map','noremap','unmap','mapclear']:
 for variant in range(5):
  name=verb+'!';setup='map! l X'
  if verb in ['map','noremap']:setup=name+' l X'
  else:setup+='|'+name+(' l' if verb=='unmap' else '')
  cases.append({'setup':setup,'keys':'il\x1b'+['','u','u\x12','l','j'][variant],'initial':'lone x two\nthree','expected_exit':0,'command':name})
for setup,keys in [('nmap l x','qallq'),('nmap Q q','qaxQ'),('nmap QQ q','qaxQQ'),('nmap Q xq','qaxQ'),('nmap Q qa','Qxq'),('nmap Q xx','qaQqu@a'),('nmap Q 2x','qaQqu@a'),('imap l X','qail\x1bqu@a')]:
 cases.append({'setup':setup,'keys':keys,'initial':'lone x two\nthree','expected_exit':0,'command':'macro boundary'})
# 原196入力の後ろへ、記録停止・再帰上限・エラー・特殊キー境界を追加する。
for setup, keys in [('nmap Q <Nop>','qaQq'),('nmap Q <Nop>|nmap S q','qaxQS'),('nmap Q W|nmap Wx q','qaxQx'),('set mmd=1|nmap l x','l'),('set mmd=2|nmap l x','l'),('set mmd=2|nmap l Q|nmap Q x','l')]:
 cases.append({'setup':setup, 'keys':keys, 'initial':'lone x two\nthree', 'expected_exit':0, 'command':'boundary'})
for setup, keys in [('set mmd=5|vmap Q W|vmap W Q','vllQd'),('set mmd=5|nmap Q W|nmap W Q','Qx'),('set mmd=5|omap Q W|omap W Q','dQx'),('xmap Q i<Esc>|nmap l x','vQl'),('set mmd=5|nmap Q W|nmap W Q','vll:normal Q\rd'),('set mmd=5|nmap Q W|nmap W Q','gg:g/./normal Q\rx')]:
 cases.append({'setup':setup, 'keys':keys, 'initial':'lone x two\nthree', 'expected_exit':0, 'command':'boundary'})
for setup, keys in [('nmap <M-a> x','á'),('imap Q <M-a>','iQ'),('nmap <M-a> x|nmap á l','á'),('nmap <M-a> x|nunmap á','á'),('nmap <M-a> x|nunmap <M-a>','á'),('nmap <C-H> x','\x08'),('nmap <C-8> x','\x18')]:
 cases.append({'setup':setup, 'keys':keys, 'initial':'lone x two\nthree', 'expected_exit':0, 'command':'boundary'})
for setup, keys in [('nmap <C-8> x','\x18'),('nmap <C-2> x','\0'),('nmap <C-Space> x','\0'),('nmap <C-4> x','\x1c'),('nmap <C-6> x','\x1e'),('nmap <C-?> x','\x7f'),('nmap <M-a> x','á'),('nmap <C-@> x','\0')]:
 cases.append({'setup':setup, 'keys':keys, 'initial':'lone x two\nthree', 'expected_exit':0, 'command':'boundary'})
# 複数byteの左辺と、簡約aliasだけが残る長さ境界も保持する。
for setup, keys in [('imap Q <C-8>', 'iQ'), ('imap Q <C-Space>', 'iQ'), ('imap Q <C-2>', 'iQ'), ('imap Q <M-a>', 'iQ'), ('imap Q <M-λ>', 'iQ'), ('nmap λλλλλλλλλλλλλλλλλλλλλλλλλ x', 'λλλλλλλλλλλλλλλλλλλλλλλλλ'), ('nmap λλλλλλλλλλλλλλλλλλλλλλλλλλ x', 'λλλλλλλλλλλλλλλλλλλλλλλλλλ'), ('nmap 日日日日日日日日日日日日日日日日 x', '日日日日日日日日日日日日日日日日'), ('nmap 日日日日日日日日日日日日日日日日日 x', '日日日日日日日日日日日日日日日日日'), ('nmap 😀😀😀😀😀😀😀😀 x', '😀😀😀😀😀😀😀😀'), ('nmap 😀😀😀😀😀😀😀😀😀 x', '😀😀😀😀😀😀😀😀😀'), ('nmap \x80\x80\x80\x80\x80\x80\x80\x80\x80\x80\x80\x80 x', '\x80\x80\x80\x80\x80\x80\x80\x80\x80\x80\x80\x80'), ('nmap \x80\x80\x80\x80\x80\x80\x80\x80\x80\x80\x80\x80\x80 x', '\x80\x80\x80\x80\x80\x80\x80\x80\x80\x80\x80\x80\x80'), ('nmap <C-H><C-H><C-H><C-H><C-H><C-H><C-H><C-H><C-H><C-H><C-H><C-H> x', '\x08\x08\x08\x08\x08\x08\x08\x08\x08\x08\x08\x08'), ('nmap <M-a><M-a><M-a><M-a><M-a><M-a><M-a><M-a><M-a><M-a><M-a><M-a> x', 'áááááááááááá'), ('nmap <C-H><C-H><C-H><C-H><C-H><C-H><C-H><C-H><C-H><C-H><C-H><C-H><C-H> x', '\x08\x08\x08\x08\x08\x08\x08\x08\x08\x08\x08\x08\x08'), ('nmap <M-a><M-a><M-a><M-a><M-a><M-a><M-a><M-a><M-a><M-a><M-a><M-a><M-a> x', 'ááááááááááááá'), ('nmap <C-H><C-H><C-H><C-H><C-H><C-H><C-H><C-H><C-H><C-H><C-H><C-H><C-H><C-H><C-H><C-H><C-H><C-H><C-H><C-H><C-H><C-H><C-H><C-H><C-H> x', '\x08\x08\x08\x08\x08\x08\x08\x08\x08\x08\x08\x08\x08\x08\x08\x08\x08\x08\x08\x08\x08\x08\x08\x08\x08'), ('nmap <M-a><M-a><M-a><M-a><M-a><M-a><M-a><M-a><M-a><M-a><M-a><M-a><M-a><M-a><M-a><M-a><M-a><M-a><M-a><M-a><M-a><M-a><M-a><M-a><M-a> x', 'ááááááááááááááááááááááááá'), ('nmap <C-H><C-H><C-H><C-H><C-H><C-H><C-H><C-H><C-H><C-H><C-H><C-H><C-H><C-H><C-H><C-H><C-H><C-H><C-H><C-H><C-H><C-H><C-H><C-H><C-H><C-H> x', '\x08\x08\x08\x08\x08\x08\x08\x08\x08\x08\x08\x08\x08\x08\x08\x08\x08\x08\x08\x08\x08\x08\x08\x08\x08\x08'), ('nmap <M-a><M-a><M-a><M-a><M-a><M-a><M-a><M-a><M-a><M-a><M-a><M-a><M-a><M-a><M-a><M-a><M-a><M-a><M-a><M-a><M-a><M-a><M-a><M-a><M-a><M-a> x', 'áááááááááááááááááááááááááá')]:
 cases.append({'setup':setup, 'keys':keys, 'initial':'lone x two\nthree', 'expected_exit':0, 'command':'encoded width'})
# 未簡約modifierのNormal/Operator/Command/記録registerとWORD境界。
for setup, keys in [('nmap Q <C-8>x', 'Q'), ('nmap Q <C-Space>', 'Q'), ('nmap Q <C-2>x', 'Q'), ('nmap Q <M-λ>', 'Q'), ('imap Q <C-8>x', 'iQ'), ('imap Q <C-Space>', 'iQ'), ('imap Q <C-2>x', 'iQ'), ('imap Q <M-λ>', 'iQ'), ('cmap Q <C-8>x', ':s/a/Q/\r'), ('cmap Q <C-Space>', ':s/a/Q/\r'), ('cmap Q <C-2>x', ':s/a/Q/\r'), ('cmap Q <M-λ>', ':s/a/Q/\r'), ('omap Q <C-8>x', 'dQ'), ('omap Q <C-Space>', 'dQ'), ('omap Q <C-2>x', 'dQ'), ('omap Q <M-λ>', 'dQ')]:
 cases.append({'setup':setup, 'keys':keys, 'initial':'lone x two\nthree', 'expected_exit':0, 'command':'modifier mode'})
for setup, keys in [('nmap Q q<C-8>xq', 'Q'), ('nmap Q q<C-8>xq', 'Q@8')]:
 cases.append({'setup':setup, 'keys':keys, 'initial':'lone x two\nthree', 'expected_exit':0, 'command':'modifier mode'})
for initial in ['a-b c.d\nz!', '日本、語 x。z\n終', ' \tfoo...bar baz\n\nlast', 'abc\n\ndef']:
 for keys in ['Q','2Q','vQd','dQ','cQZ\x1b','dQu.','dQu\x12','dQ.u','W','2W','dW','cWZ\x1b','vWd','dW.u']:
  cases.append({'setup':'nmap Q <C-Space>|omap Q <C-Space>|xmap Q <C-Space>', 'keys':keys, 'initial':initial, 'expected_exit':0, 'command':'WORD boundary'})
# UTF8のC1文字はASCII制御キーではなく、Ex引数でもそのまま保持する。
for value in range(0x80, 0xa0):
 c = chr(value)
 cases.append({'setup':'nmap '+c+' x', 'keys':c, 'initial':'lone x two\nthree', 'expected_exit':0, 'command':'C1 literal'})
out=[];failures=[];pathout=Path(os.environ.get('RV_MAPPING_OBSERVATIONS', '/tmp/rust-vim-mapping-differential.json'))
for index,case in enumerate(cases):
 with tempfile.TemporaryDirectory(prefix='rust-vim-mapping-expanded-') as directory:
  root=Path(directory);native=native_state(case['initial'],case['setup'],case['keys'],root,expected_exit=case['expected_exit'])
  path=root/'vim-input';native_file=list(path.read_bytes());path.write_text(case['initial']+'\n')
  program={'commands':[case['setup']],'keys':case['keys']+'\x1b','key_delay_ms':10,'physical_keys':True,'setup_as_keys':True};(root/'program.json').write_text(json.dumps(program))
  result=subprocess.run(['target/debug/examples/ex-driver',str(path),str(root/'program.json'),'--commands'],capture_output=True,text=True,timeout=10)
  assert result.returncode==0,(index,result.stderr)
  rust=json.loads(result.stdout);item={'case':index,'input':case,'native':native,'rust':rust,'native_file':native_file,'rust_file':list(path.read_bytes()),'observer_exit':json.loads((root/'observer-exit.json').read_text())};out.append(item)
  if native!=rust or item['native_file']!=item['rust_file']:failures.append(item)
  pathout.write_text(json.dumps({'observed':len(out),'observations':out,'failures':failures},ensure_ascii=False))
  if index%20==0:print(index,len(cases),len(failures),flush=True)
assert len(out)==len(cases)==350
assert not failures,[x['case'] for x in failures]
print('mapping states matched',len(out))
