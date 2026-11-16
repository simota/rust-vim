#!/usr/bin/env python3
"""Nativeのencoding名とprefixを元751+ucs-bom6表記で照合する。"""
import hashlib,json,shutil,subprocess,tempfile
from pathlib import Path
vim=Path(shutil.which('vim'));assert subprocess.check_output([str(vim),'--version'],text=True).splitlines()[1]=='Included patches: 1-3995'
names=['latin1', 'iso-8859-2', 'iso-8859-3', 'iso-8859-4', 'iso-8859-5', 'iso-8859-6', 'iso-8859-7', 'iso-8859-8', 'iso-8859-9', 'iso-8859-10', 'iso-8859-11', 'iso-8859-13', 'iso-8859-14', 'iso-8859-15', 'koi8-r', 'koi8-u', 'utf-8', 'ucs-2', 'ucs-2le', 'utf-16', 'utf-16le', 'ucs-4', 'ucs-4le', 'debug', 'euc-jp', 'sjis', 'euc-kr', 'euc-cn', 'euc-tw', 'big5', 'cp437', 'cp737', 'cp775', 'cp850', 'cp852', 'cp855', 'cp857', 'cp860', 'cp861', 'cp862', 'cp863', 'cp865', 'cp866', 'cp869', 'cp874', 'cp932', 'cp936', 'cp949', 'cp950', 'cp1250', 'cp1251', 'cp1253', 'cp1254', 'cp1255', 'cp1256', 'cp1257', 'cp1258', 'macroman', 'dec-mcs', 'hp-roman8', 'ansi', 'iso-8859-1', 'latin2', 'latin3', 'latin4', 'cyrillic', 'arabic', 'greek', 'hebrew', 'latin5', 'turkish', 'latin6', 'nordic', 'thai', 'latin7', 'latin8', 'latin9', 'utf8', 'unicode', 'ucs2', 'ucs2be', 'ucs-2be', 'ucs2le', 'utf16', 'utf16be', 'utf-16be', 'utf16le', 'ucs4', 'ucs4be', 'ucs-4be', 'ucs4le', 'utf32', 'utf-32', 'utf32be', 'utf-32be', 'utf32le', 'utf-32le', '932', '949', '936', 'gbk', '950', 'eucjp', 'unix-jis', 'ujis', 'shift-jis', 'pck', 'euckr', '5601', 'euccn', 'gb2312', 'euctw', 'japan', 'korea', 'prc', 'chinese', 'taiwan', 'mac', 'mac-roman', 'ms932', 'windows-31j', 'default', 'not-a-codec', 'cp-932', 'utf--8', '8bit-2byte-ms932']
cases=list(dict.fromkeys(case for name in names for prefix in ['', '8bit-', '2byte-'] for case in [prefix+name,(prefix+name).upper().replace('-','_')]))
assert len(cases)==751
cases += [prefix+name for prefix in ['', '8bit-', '2byte-'] for name in ['ucs-bom','UCS_BOM']]
assert len(cases)==757
rows=[];failures=[]

def native_reports(root, cases, vim):
    import fcntl, os, pty, select, struct, termios, time
    absent = str(root / 'absent').replace("'", "''")
    (root / 'report-probe').write_text(r'''set enc=utf-8 nomore nofixeol nofsync nobackup nowritebackup ffs=unix,dos
let cases=json_decode(join(readfile('cases'),"\n"))
let rows=[]
for name in cases
 %bwipeout!
 set nobin
 let v:errmsg=''
 redir => captured
 execute 'edit! ++enc='.name.' ''' + absent + r''''
 redir END
 call add(rows,{'input':name,'fenc':&fenc,'error':v:errmsg,'text':getline(1,'$'),'report':trim(captured,"\r\n")})
endfor
call writefile([json_encode(rows)],'report-result')
qa!
''')
    master, slave = pty.openpty()
    fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH',24,80,0,0))
    before = termios.tcgetattr(slave)
    proc = subprocess.Popen([str(vim),'-Nu','NONE','-N','-n','-i','NONE','-S','report-probe'],cwd=root,stdin=slave,stdout=slave,stderr=slave)
    end = time.monotonic() + 120
    try:
        while proc.poll() is None:
            if time.monotonic() > end:
                raise TimeoutError(proc.pid)
            if select.select([master],[],[],.02)[0]:
                os.read(master,65536)
        assert proc.returncode == 0, proc.returncode
        assert termios.tcgetattr(slave) == before
        rows = json.loads((root / 'report-result').read_text())
        assert len(rows) == len(cases) == 757
        return rows
    finally:
        if proc.poll() is None:
            proc.kill()
            proc.wait()
        os.close(master)
        os.close(slave)

with tempfile.TemporaryDirectory(prefix='rv-canonical-native-') as directory:
 root=Path(directory);(root/'cases').write_text(json.dumps(cases));(root/'probe').write_text(r'''set enc=utf-8 nofixeol nofsync nobackup nowritebackup ffs=unix,dos
let cases=json_decode(join(readfile('cases'),"\n"))
let rows=[]
for name in cases
 %bwipeout!
 set nobin
 let v:errmsg=''
 silent! execute 'edit! ++enc='.name.' absent'
 call add(rows,{'input':name,'fenc':&fenc,'error':v:errmsg,'text':getline(1,'$')})
endfor
call writefile([json_encode(rows)],'result')
qa!
''');proc=subprocess.run([str(vim),'-Nu','NONE','-N','-n','-i','NONE','-es','-S','probe'],cwd=root,capture_output=True,timeout=120);refs=json.loads((root/'result').read_text());assert len(refs)==757
 reports=native_reports(root,cases,vim)
 for ref, report in zip(refs,reports):
  assert all(ref[key]==report[key] for key in ['input','fenc','error','text']), (ref,report)
  ref['report']=report['report']
 (root/'base').write_bytes(b'base\n');program=root/'program';absent=root/'absent'
 for ref in refs:
  program.write_text(json.dumps({'commands':['edit! ++enc='+ref['input']+' '+str(absent)],'observe_native_codepoints':True,'observe_file_options':True,'observe_message':True}));proc=subprocess.run(['target/debug/examples/ex-driver',str(root/'base'),str(program),'--commands'],capture_output=True,text=True,timeout=10);assert proc.returncode==0,proc.stderr;actual=json.loads(proc.stdout.splitlines()[-1]);matched=actual['file_options']['fenc']==ref['fenc'] and not actual['text'] and actual['message']==ref['report'] and not ref['error'] and not absent.exists() and (root/'base').read_bytes()==b'base\n';row={'native':ref,'rust':actual,'matched':matched};rows.append(row)
  if not matched:failures.append(row)
Path('/tmp/rust-vim-encoding-names.json').write_text(json.dumps({'reference':str(vim.resolve()),'sha256':hashlib.sha256(vim.read_bytes()).hexdigest(),'observed':len(rows),'observations':rows,'failures':failures},ensure_ascii=False))
print('Canonical/unknown encoding names',len(rows),'failures',len(failures),flush=True)
assert len(rows)==757 and not failures
