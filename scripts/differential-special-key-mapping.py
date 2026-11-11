#!/usr/bin/env python3
"""名前付き特殊キーを7経路でNativeの全状態・register bytesへ比較する。"""
import json,os,re,subprocess,tempfile,sys
sys.dont_write_bytecode=True
from pathlib import Path
from mapping_reference import quote
assert subprocess.check_output(['vim','--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
output=Path(os.environ.get('RV_SPECIAL_MAPPING_OBSERVATIONS','target/special-key-mapping.jsonl'))
lookup={name:int(value) for name,value in re.findall(r'"([^"]+)" => (-?\d+),',Path('crates/rv-ex/src/options/terminal_codes/lookup.rs').read_text())}
names=['Up','Down','Left','Right','Home','End','PageUp','PageDown','Insert','Del','BS','Help','Undo','kHome','kEnd','kPageUp','kPageDown','kPlus','kMinus','kDivide','kMultiply','kEnter','kPoint']+['k'+str(n) for n in range(10)]+['xUp','xDown','xLeft','xRight','xHome','zHome','xEnd','zEnd']+['xF'+str(n) for n in range(1,5)]+['F'+str(n) for n in range(1,38)]
assert len(names)==82
cases=[]
for name in names:
 code=-lookup[name.lower()];pair=[code&255,(code>>8)&255]
 for prefix,mask in [('',0),('S-',2),('C-',4),('M-',8)]:
  key=prefix+name
  for mode,rhs,typed in [('n','x','~'),('i','Z','i~\x1b'),('o','e','d~'),('x','d','v~'),('c','x',':s/a/~/\r'),('macro','x','qa~q@a'),('rhs','x','Q')]:
   commands=[('n' if mode in ['macro','rhs'] else mode)+'noremap <'+key+'> '+rhs]
   if mode=='rhs':commands.append('nmap Q <'+key+'>')
   cases.append({'name':key,'mode':mode,'commands':commands,'keys':typed+'\x1b','pair':pair,'mask':mask})
assert len(cases)==2296
for case in cases.copy():
 if case['mode']=='macro':cases.append(dict(case,mode='macro put',keys=case['keys'][:-1]+'"ap\x1b'))
for prefix,mask in [('M-S-',10),('M-C-S-',14)]:
 for put in [False,True]:
  cases.append({'name':prefix+'BS','mode':'combined macro put' if put else 'combined macro','commands':['nnoremap <'+prefix+'BS> x'],'keys':'qa~q@a'+('"ap' if put else '')+'\x1b','pair':[107,98],'mask':mask})
assert len(cases)==2628
registers='"0123456789-abcdefghijklmnopqrstuvwxyz.:/%#'
marks='abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789[]^.\'`"<>'
with output.open('w') as log:
 for index,case in enumerate(cases):
  with tempfile.TemporaryDirectory(prefix='rv-special-map-') as directory:
   root=Path(directory);file=root/'body';file.write_text('abc def\nnext\n')
   text=case['keys'];native_keys=' . '.join(('"\\<'+case['name']+'>"') if c=='~' else 'nr2char('+str(ord(c))+')' for c in text)
   body=['set encoding=utf-8','call cursor(1,1)',"call setpos(\"''\",[0,1,1,0])"]+case['commands']+['call feedkeys('+native_keys+',"xt")',"let result={'raw_lines':getline(1,'$'),'text':join(getline(1,'$'),\"\\n\"),'cursor':getpos('.')[1:2],'registers':{},'marks':{},'register_bytes':{}}"]
   for name in registers:
    key=quote(name)
    body+=['let value=getreg('+key+')','let bytes=[]',"for at in range(strlen(value)) | call add(bytes,char2nr(strpart(value,at,1),1)) | endfor",'let result.registers['+key+']=[value,getregtype('+key+'),getreg('+key+',1,1)]','let result.register_bytes['+key+']=[bytes,getregtype('+key+')]']
   for name in marks:body+=['let result.marks['+quote(name)+']=getpos('+quote("'"+name)+')[1:2]']
   body+=['call writefile([json_encode(result)],'+quote(root/'state')+')','qa!'];(root/'source').write_text('\n'.join(body)+'\n')
   native_process=subprocess.run(['vim','-Nu','NONE','-N','-n','-i','NONE','-es','-S',str(root/'source'),str(file)],capture_output=True,timeout=10)
   assert native_process.returncode==0,(index,case,native_process.stderr)
   native_file=list(file.read_bytes());assert bytes(native_file)==b'abc def\nnext\n'
   native=json.loads((root/'state').read_text());native['text']='\n'.join(line.replace('\n','\0') for line in native.pop('raw_lines'))
   for name,(value,kind,rows) in native['registers'].items():
    if name not in '.:/%#':
     value='\n'.join(row.replace('\n','\0') for row in rows)
     if kind=='V':value+='\n'
    native['registers'][name]=[value,kind]
   positions={str(at):[case['pair'],case['mask']] for at,c in enumerate(text) if c=='~'}
   program={'commands':case['commands'],'keys':text,'terminal_keys':positions,'observe_register_bytes':True,'physical_keys':True}
   (root/'program').write_text(json.dumps(program));file.write_text('abc def\nnext\n')
   rust_process=subprocess.run(['target/debug/examples/ex-driver',str(file),str(root/'program'),'--commands'],capture_output=True,text=True,timeout=10)
   assert rust_process.returncode==0,(index,case,rust_process.stderr)
   rust=json.loads(rust_process.stdout);item={'case':index,'input':case,'native':native,'rust':rust,'file_bytes':list(file.read_bytes()),'native_file_bytes':native_file,'native_exit':native_process.returncode,'rust_exit':rust_process.returncode};log.write(json.dumps(item,ensure_ascii=False)+'\n');log.flush()
   assert native==rust,item
   assert file.read_bytes()==b'abc def\nnext\n'
   if index%100==0:print('special key mapping',index,len(cases),'matched',flush=True)
print('Special key mappings:',len(cases),'states/register bytes matched')
