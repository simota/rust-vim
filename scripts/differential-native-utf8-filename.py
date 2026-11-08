#!/usr/bin/env python3
"""Native UTF8のfilename文字列置換を固定Vimのsubstitute()へbyte単位で比較する。"""
import json,os,shutil,subprocess,sys,tempfile
from pathlib import Path
vim=shutil.which('vim');assert subprocess.check_output([vim,'--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
assert not sys.argv[1:], sys.argv
byte_survey=sys.argv[1:]==['--bytes']
output=Path(os.environ.get('RV_FILENAME_SUBSTITUTION_OBSERVATIONS','/tmp/rust-vim-filename-substitution-bytes.json' if byte_survey else 'target/native-utf8-filename-differential.json'))
cases=[]
def add(data,pattern,replacement,global_=False,ignore_case=False):cases.append({'bytes':list(data),'pattern':pattern,'replacement':replacement,'global':global_,'ignore_case':ignore_case})
def native_utf8(value, width):
    continuation=[]
    rest=value
    for _ in range(width-1):
        continuation.append(0x80 | (rest & 63)); rest >>= 6
    return bytes([(0xff << (8-width)) & 255 | rest, *reversed(continuation)])
values=[0,1,9,10,13,32,65,127,128,255,0x301,0x3b1,0x65e5,0xd800,0xffff,0x10000,0x10ffff,0x110000,0x200000,0x4000000,0x7fffffff]
units=[native_utf8(v,w) for w in range(2,7) for v in values if v < (1 << (5*w+1))]
assert len(units)==85
for pair in units:
 for data in [pair,b'A'+pair+b'B',b'A'+pair+'\u0301B'.encode()]:
  for pattern,replacement in [('.',r'\u&'),('', 'X'),('a*','X'),('^','X'),('$','X'),(r'\(.*\)',r'\U&'),(r'\(.*\)',r'\L&'),(r'\(.\)',r'\1'),(r'[^\n]','X'),(r'[\n]','X'),(r'\n','X'),('.*$','X')]:
   for global_ in [False,True]:add(data,pattern,replacement,global_)
with tempfile.TemporaryDirectory(prefix='rust-vim-filename-substitution-') as directory:
 root=Path(directory);commands=['let rows=[]']
 quote=lambda text:"'"+text.replace("'","''")+"'"
 for c in cases:
  value='"'+''.join('\\x%02x'%byte for byte in c['bytes'])+'"'
  commands += ['set '+('' if c['ignore_case'] else 'no')+'ignorecase',"let v:errmsg=''",'let text=substitute('+value+','+quote(c['pattern'])+','+quote(c['replacement'])+','+quote('g' if c['global'] else '')+')','call add(rows,{"bytes":map(range(strlen(text)),"char2nr(strpart(text,v:val,1),1)"),"error":v:errmsg})']
 commands+=['call writefile([json_encode(rows)],"'+str(root/'result.json')+'")','qa!']
 (root/'commands.vim').write_text('\n'.join(commands)+'\n')
 proc=subprocess.run([vim,'-Nu','NONE','-N','-n','-i','NONE','-es','-S',str(root/'commands.vim')],capture_output=True,timeout=30)
 native=json.loads((root/'result.json').read_text())
 rust=json.loads(subprocess.check_output(['target/debug/examples/filename-substitution-driver'],input=json.dumps(cases).encode(),timeout=30))
 failures=[];rows=[]
 for index,(case,a,b) in enumerate(zip(cases,native,rust)):
  rows.append({'case':case,'native':a,'rust':b})
  if a['bytes']!=b['bytes'] or bool(a['error'])!=bool(b['error']):failures.append(index)
 output.write_text(json.dumps({'native_exit':proc.returncode,'observations':rows,'failures':failures},ensure_ascii=False,indent=2))
 assert len(native)==len(rust)==len(cases) and proc.returncode==0 and not failures,[(i,rows[i]) for i in failures[:3]]
assert len(cases) == 6120
print('Native UTF8 filename string substitution: Native/Root complete bytes and errors matched',len(cases))
