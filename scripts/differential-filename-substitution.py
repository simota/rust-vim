#!/usr/bin/env python3
"""filename文字列置換を固定Nativeのsubstitute()へbyte単位で比較する。"""
import json,os,shutil,subprocess,sys,tempfile
from pathlib import Path
vim=shutil.which('vim');assert subprocess.check_output([vim,'--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
assert sys.argv[1:] in [[],['--bytes']],sys.argv
byte_survey=sys.argv[1:]==['--bytes']
output=Path(os.environ.get('RV_FILENAME_SUBSTITUTION_OBSERVATIONS','/tmp/rust-vim-filename-substitution-bytes.json' if byte_survey else '/tmp/rust-vim-filename-substitution.json'))
cases=[]
def add(data,pattern,replacement,global_=False,ignore_case=False):cases.append({'bytes':list(data),'pattern':pattern,'replacement':replacement,'global':global_,'ignore_case':ignore_case})
for data in [b'',b'foo.foo.tar.gz','日本語.foo'.encode(),b'a\nb',b'\xff.foo',b'\xc0\x8a.foo']:
 for pattern,replacement in [('foo','X'),('.',r'\u&'),('', 'X'),('a*','X'),('^','X'),('$','X'),(r'\(.\)',r'\1'),(r'[^\n]','X'),(r'[\n]','X'),(r'\n','X'),(r'\(a\n\)\@<=b','X'),(r'\(a\n\)\@!a','X')]:
  for global_ in [False,True]:add(data,pattern,replacement,global_)
for replacement in ['~&',r'\r\n',r'\t\b',r'\U&\E',r'\u&',r'\l&',r'\&',r'\\',r'\日']:
 for data in [b'abc',b'\na',b'\xffa']:
  add(data,r'\(.*\)',replacement)
for pattern in ['foo','FOO',r'\cFOO',r'\Cfoo']:
 for ignore in [False,True]:add(b'foo.FOO',pattern,'X',True,ignore)
if byte_survey:
 for data in [b'A'+bytes([v])+b'B' for v in range(1,256)]+[b'A'+bytes([0xc0+(v>>6),0x80+(v&63)])+b'B' for v in range(128)]:
  for pattern,replacement in [('foo','X'),('.',r'\u&'),('', 'X'),('a*','X'),('^','X'),('$','X'),(r'\(.\)',r'\1'),(r'[^\n]','X'),(r'[\n]','X'),(r'\n','X'),(r'\(a\n\)\@<=b','X'),(r'\(a\n\)\@!a','X')]:
   for global_ in [False,True]:add(data,pattern,replacement,global_)
 for data in [b'A\xc0\x80B',b'A\xc0\x80\nB',b'A\nB',b'ABC',b'',b'\xc0\x80']:
  for pattern in [r'\($\)\@=',r'\($\)\@!',r'\($\)',r'\(.\)\1\?$',r'\($\)\@<=',r'.*$']:
   for global_ in [False,True]:add(data,pattern,'X',global_)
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
 assert len(native)==len(rust)==len(cases) and proc.returncode==0 and not failures,[(i,rows[i]) for i in failures]
print('Filename string substitution: Native/Root complete bytes and errors matched',len(cases))
