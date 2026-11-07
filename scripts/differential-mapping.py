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
# nowaitの定義順・共有mode再利用とunique/specialの原Native契約を末尾へ追加する。
for setup, keys in [('nmap <nowait> a x|nmap ab 2x', 'ab'), ('nmap ab 2x|nmap <nowait> a x', 'ab'), ('nmap a x|nmap ab 2x', 'ab'), ('nmap <unique> a x', 'a'), ('nmap <special> a x', 'a'), ('nmap a x|nmap ab 2x|nmap <nowait> a x', 'ab'), ('map a x|nmap ab 2x|nmap <nowait> a x', 'ab'), ('nmap a x|nmap ab 2x|map <nowait> a x', 'ab'), ('nmap a x|vmap a y|nmap ab 2x|map <nowait> a x', 'ab'), ('nmap <nowait> a x|nmap abc 3x|nmap ab 2x', 'abc'), ('nmap abc 3x|nmap <nowait> a x|nmap ab 2x', 'abc'), ('nmap Q x|nunmap <nowait> Q', 'Q'), ('nmap Q x|nunmap <unique> Q', 'Q'), ('nmap Q x|nunmap <special> Q', 'Q'), ('nmap a x|nmap <unique> a l', 'a'), ('nmap a x|map <unique> a l', 'a'), ('nmap a x|map <unique> a l', 'va')]:
 cases.append({'setup':setup, 'keys':keys, 'initial':'lone x two\nthree', 'expected_exit':0, 'command':'global mapping attributes'})
# buffer-localの優先順とscope別clear/unmap/uniqueの独立Native契約。
for setup, keys in [('nmap ab 2x|nmap <buffer> a x', 'ab'), ('nmap <buffer> a x|nmap ab 2x', 'ab'), ('nmap a x|nmap <buffer> ab 2x', 'ab'), ('nmap <buffer> a x|nmap a l', 'a'), ('nmap a x|nmap <buffer> a l|nunmap <buffer> a', 'a'), ('nmap a x|nmap <buffer> a l|nmapclear', 'a'), ('nmap a x|nmap <buffer> a l|nmapclear <buffer>', 'a'), ('nmap a x|nmap <buffer> <unique> a l', 'a'), ('nmap <buffer> a x|nmap <unique> a l', 'a'), ('nmap <buffer> <nowait> a x|nmap ab 2x', 'ab')]:
 cases.append({'setup':setup, 'keys':keys, 'initial':'lone x two\nthree', 'expected_exit':0, 'command':'buffer mapping attributes'})
for prefix, seq, rhs, global_rhs in [('n','Q','x','l'),('x','vQ\x1b','d','y'),('o','dQ','e','w'),('i','iQ\x1b','Z','Y'),('c',':s/Q/Z/\r','x','l')]:
 for verb in ['map','noremap','unmap','mapclear']:
  name = prefix+verb
  for tail in ['', 'u', 'u\x12']:
   setup = prefix+'map Q '+global_rhs+'|'+prefix+'map <buffer> Q '+rhs
   if verb in ['map','noremap']:setup = prefix+'map Q '+global_rhs+'|'+name+' <buffer> Q '+rhs
   else:setup += '|'+name+' <buffer>'+(' Q' if verb=='unmap' else '')
   cases.append({'setup':setup, 'keys':seq+'\x1b'+tail, 'initial':'lone x two\nthree', 'expected_exit':0, 'command':'local '+name})
for setup, keys in [
 ('nmap Q l|nmap <buffer> Q x|e {other}','Q:e #\rQ'),
 ('nmap Q l|e {other}|nmap <buffer> Q x',':e #\rQ'),
 ('nmap <buffer> Q x|e!','Q'),
 ('nmap Q l|nmap <buffer> Q x|e {other}','Q'),
 ('nmap Q l|nmap <buffer> Q x|e {other}|nmap <buffer> Q 2x','Q'),
]:
 cases.append({'setup':setup, 'keys':keys, 'initial':'lone x two\nthree', 'expected_exit':0, 'command':'local buffer lifetime', 'files':{'other':'other two\nnext\n'}})
# silentの5モード・remap/noremap・scope・undo/redoを既存442入力の後ろへ追加する。
for prefix, seq, rhs in [('n','Q','x'),('x','vQ\x1b','d'),('o','dQ','e'),('i','iQ\x1b','Z'),('c',':s/Q/Z/\r','x')]:
 for verb in ['map','noremap']:
  for scope in ['', '<buffer> ']:
   for tail in ['', 'u', 'u\x12']:
    cases.append({'setup':prefix+verb+' '+scope+'<silent> Q '+rhs,'keys':seq+'\x1b'+tail,'initial':'lone x two\nthree','expected_exit':0,'command':'silent '+prefix+verb})
for setup, keys in [
 ('nmap <silent> Q :s/o/Z/<CR>', 'Q'),
 ('nmap W :s/o/Z/<CR>|nmap <silent> Q W', 'Q'),
 ('nmap <silent> Q :s/o/Z/<CR>', 'q aQq'.replace(' ','')),
 ('nmap <silent> Q :s/o/Z/<CR>', 'Q:u\r'),
 ('nmap <silent> Q /two', 'Q\r'),
 ('set is|nmap <silent> Q /two', 'Q\r'),
 ('set is|nmap Q /two|cmap <silent> R <BS><BS>', 'QRwo\r'),
 ('set is|nmap <silent> Q /two', 'Q\x1b'),
 ('nmap <silent> Q @a', '"ay$j0Q\x1b'),
 ('nmap <silent> Q @aX', '"ay$j0Q\x1b'),
]:
 cases.append({'setup':setup,'keys':keys,'initial':'lone x two\nthree','expected_exit':0,'command':'silent boundary'})
# scriptは通常キーの再マップを止める。VimL処理系やSIDの展開は対象に含めない。
for prefix, seq, rhs, other, other_rhs in [('n','Q','l','l','x'),('x','vQd','l','l','h'),('o','dQ','e','e','w'),('i','iQ\x1b','Z','Z','Y'),('c',':s/a/Q/\r','Z','Z','Y')]:
 for verb in ['map','noremap']:
  for scope in ['', '<buffer> ']:
   for tail in ['', 'u', 'u\x12']:
    cases.append({'setup':prefix+'map '+other+' '+other_rhs+'|'+prefix+verb+' '+scope+'<script> Q '+rhs,'keys':seq+'\x1b'+tail,'initial':'a-b c.d\nnext','expected_exit':0,'command':'script '+prefix+verb})
for name in ['u','un','und','undo']:
 cases.append({'setup':'','keys':'x:'+name+'\r','initial':'abcdef','expected_exit':0,'command':'undo abbreviation'})
# vmapが持つSelect所属とxmap切分けの原Native15契約を追加する。
for case in [{'setup': 'vmap Q l|xmap QQ 3l|xmap <nowait> Q l', 'keys': 'vQQd', 'initial': 'abcdef\nnext', 'expected_exit': 0, 'command': 'Visual Select membership'}, {'setup': 'xmap Q l|xmap QQ 3l|xmap <nowait> Q l', 'keys': 'vQQd', 'initial': 'abcdef\nnext', 'expected_exit': 0, 'command': 'Visual Select membership'}, {'setup': 'vmap Q l|vmap QQ 3l|xmap <nowait> Q l', 'keys': 'vQQd', 'initial': 'abcdef\nnext', 'expected_exit': 0, 'command': 'Visual Select membership'}, {'setup': 'xmap Q l|vmap QQ 3l|vmap <nowait> Q l', 'keys': 'vQQd', 'initial': 'abcdef\nnext', 'expected_exit': 0, 'command': 'Visual Select membership'}, {'setup': 'map Q l|xmap QQ 3l|xmap <nowait> Q l', 'keys': 'vQQd', 'initial': 'abcdef\nnext', 'expected_exit': 0, 'command': 'Visual Select membership'}, {'setup': 'map Q l|xmap QQ 3l|vmap <nowait> Q l', 'keys': 'vQQd', 'initial': 'abcdef\nnext', 'expected_exit': 0, 'command': 'Visual Select membership'}, {'setup': 'vmap l x|xunmap l|vnoremap <unique> l 2l', 'keys': 'vld', 'initial': 'abcdef\nnext', 'expected_exit': 0, 'command': 'Visual Select membership'}, {'setup': 'vmap <buffer> l x|xunmap <buffer> l|vnoremap <buffer> <unique> l 2l', 'keys': 'vld', 'initial': 'abcdef\nnext', 'expected_exit': 0, 'command': 'Visual Select membership'}, {'setup': 'vmap l x|xmapclear|vnoremap <unique> l 2l', 'keys': 'vld', 'initial': 'abcdef\nnext', 'expected_exit': 0, 'command': 'Visual Select membership'}, {'setup': 'vmap l x|vmapclear|vnoremap <unique> l 2l', 'keys': 'vld', 'initial': 'abcdef\nnext', 'expected_exit': 0, 'command': 'Visual Select membership'}, {'setup': 'vmap l x|xunmap l|xnoremap <unique> l 2l', 'keys': 'vld', 'initial': 'abcdef\nnext', 'expected_exit': 0, 'command': 'Visual Select membership'}, {'setup': 'vmap l x|xunmap l|vnoremap <buffer> <unique> l 2l', 'keys': 'vld', 'initial': 'abcdef\nnext', 'expected_exit': 0, 'command': 'Visual Select membership'}, {'setup': 'vmap <buffer> l x|xunmap <buffer> l|vnoremap <unique> l 2l', 'keys': 'vld', 'initial': 'abcdef\nnext', 'expected_exit': 0, 'command': 'Visual Select membership'}, {'setup': 'vmap l x|xunmap l|xmap h l|unmap l', 'keys': 'vhd', 'initial': 'abcdef\nnext', 'expected_exit': 0, 'command': 'Visual Select membership'}, {'setup': 'vmap <buffer> l x|xunmap <buffer> l|xmap <buffer> h l|unmap <buffer> l', 'keys': 'vhd', 'initial': 'abcdef\nnext', 'expected_exit': 0, 'command': 'Visual Select membership'}]:
 cases.append(case)
out=[];failures=[];pathout=Path(os.environ.get('RV_MAPPING_OBSERVATIONS', '/tmp/rust-vim-mapping-differential.json'))
for index,case in enumerate(cases):
 with tempfile.TemporaryDirectory(prefix='rust-vim-mapping-expanded-') as directory:
  root=Path(directory);setup=case['setup']
  for name, text in case.get('files',{}).items():
   (root/name).write_text(text)
   setup=setup.replace('{'+name+'}',str(root/name))
  native=native_state(case['initial'],setup,case['keys'],root,expected_exit=case['expected_exit'])
  native_aux={name:list((root/name).read_bytes()) for name in case.get('files',{})}
  for name, text in case.get('files',{}).items():(root/name).write_text(text)
  path=root/'vim-input';native_file=list(path.read_bytes());path.write_text(case['initial']+'\n')
  program={'commands':[setup],'keys':case['keys']+'\x1b','key_delay_ms':10,'physical_keys':True,'setup_as_keys':True};(root/'program.json').write_text(json.dumps(program))
  result=subprocess.run(['target/debug/examples/ex-driver',str(path),str(root/'program.json'),'--commands'],capture_output=True,text=True,timeout=10)
  assert result.returncode==0,(index,result.stderr)
  rust=json.loads(result.stdout);item={'case':index,'input':case,'native':native,'rust':rust,'native_file':native_file,'rust_file':list(path.read_bytes()),'observer_exit':json.loads((root/'observer-exit.json').read_text()),'effective_setup':setup,'native_aux_files':native_aux,'rust_aux_files':{name:list((root/name).read_bytes()) for name in case.get('files',{})}};out.append(item)
  if native!=rust or item['native_file']!=item['rust_file'] or item['native_aux_files']!=item['rust_aux_files']:failures.append(item)
  pathout.write_text(json.dumps({'observed':len(out),'observations':out,'failures':failures},ensure_ascii=False))
  if index%20==0:print(index,len(cases),len(failures),flush=True)
assert len(out)==len(cases)==591
assert not failures,[x['case'] for x in failures]
print('mapping states matched',len(out))
