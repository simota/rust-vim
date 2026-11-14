#!/usr/bin/env python3
"""任意codec保存と設計上の表現不可拒否・保存先保護を固定Vimへ比較する。"""
import collections, hashlib, itertools, json, shutil, subprocess, tempfile
from pathlib import Path

vim = Path(shutil.which('vim'))
driver = str(Path('target/debug/examples/ex-driver').resolve())
assert subprocess.check_output([str(vim), '--version'], text=True).splitlines()[1] == 'Included patches: 1-3995'
old_names = ['utf8','UTF8','utf_8','UTF_8','latin1','latin-1','iso-8859-1','iso8859-1','ansi','8bit-latin1','cp932','932','cp-932','ms932','windows-31j','sjis','shift_jis','euc-jp','euc_jp','eucjp','ujis','unix-jis','bogus-codec','utf--8']
old_data = [b'A\x80B\n', b'\xef\xbb\xbfA\n', '日本\n'.encode(), b'A\nB', b'']
new_names = ['utf-16','utf-16le','ucs-2','ucs-2le','ucs-4','ucs-4le','utf-7','iso-2022-jp','koi8-r','latin1','not-a-codec']
new_data = [b'',b'A\n','日本'.encode(),'日本\n'.encode(),'😀\n'.encode(),b'\0A','Ñ'.encode(),b'\xed\xa0\x80',b'\x80',b'A\xc0',b'A\xf0\x80\x80',b'\xef\xbb\xbfA\n']
cases = []
for force, name, data, binary in itertools.product([False,True],old_names,old_data,[False,True]):
    cases.append({'origin':'original480','name':name,'data':list(data),'binary':binary,'force':force,'before':None})
for name, data, binary, force in itertools.product(new_names,new_data,[False,True],[False,True]):
    cases.append({'origin':'named528','name':name,'data':list(data),'binary':binary,'force':force,'before':list(b'sentinel') if force else None})
assert len(cases) == 1008
latin1_names = {'latin1','latin-1','iso-8859-1','iso8859-1','ansi','8bit-latin1'}
raw_native = {b'A\xc0':b'\xc0\xc0', b'A\xf0\x80\x80':b'\xf0\x80\x80\0'}

def points(lines):
    result=[]
    for at,line in enumerate(lines):
        if at: result.append(10)
        result.extend(line)
    return result

def expected_save(ref):
    case=ref['input'];name=case['name'];values=points(ref['text'])
    serialized=values + ([10] if ref['eol'] else [])
    if name in latin1_names and any(value>255 for value in values):
        assert not ref['error']
        assert ref['saved'] == [value if value<=255 else 191 for value in serialized]
        return case['before'], True, 'strict Latin1 protection'
    if name in ['ucs-2','ucs-2le'] and any(value>65535 for value in values):
        assert not ref['error']
        endian='little' if name.endswith('le') else 'big'
        expected=b''.join((value & 65535).to_bytes(2,endian) for value in serialized)
        assert ref['saved']==list(expected)
        return case['before'], True, 'strict UCS2 protection'
    if name in latin1_names and bytes(case['data']) in raw_native:
        assert not ref['error'] and not ref['eol']
        assert ref['saved']==list(raw_native[bytes(case['data'])])
        assert values==case['data']
        return list(bytes(values)), False, 'literal standalone byte mapping'
    if name in ['utf-7','iso-2022-jp','koi8-r'] and bytes(case['data'])==b'A\xf0\x80\x80':
        assert 'E513:' in ref['error'] and ref['saved']==[]
        return case['before'], True, 'atomic conversion failure protection'
    return ref['saved'], bool(ref['error']), 'exact Native parity'

rows=[];failures=[]
with tempfile.TemporaryDirectory(prefix='rv-named-write-') as directory:
    root=Path(directory);(root/'inputs').mkdir();(root/'base').write_bytes(b'base\n');(root/'cases').write_text(json.dumps(cases))
    for n,case in enumerate(cases):
        folder=root/'inputs'/str(n);folder.mkdir();(folder/'source').write_bytes(bytes(case['data']))
        if case['before'] is not None:(folder/'saved').write_bytes(bytes(case['before']))
    (root/'probe').write_text(r'''set enc=utf-8 fencs=utf-8,cp932,euc-jp,latin1 ffs=unix,dos nofixeol nofsync nobackup nowritebackup
let cases=json_decode(join(readfile('cases'),"\n"))
let rows=[]
for n in range(len(cases))
 let c=cases[n]
 %bwipeout!
 set nobinary
 silent! execute 'edit! ++enc=utf-8 ++bad=keep inputs/'.n.'/source'
 setlocal fenc=utf-8 ff=unix
 execute 'setlocal '.(c.binary ? 'bin' : 'nobin')
 let v:errmsg=''
 redir => output
 silent! execute 'unsilent write'.(c.force ? '!' : '').' ++enc='.c.name.' inputs/'.n.'/saved'
 redir END
 call add(rows,{'input':c,'output':output,'error':v:errmsg,'text':map(getline(1,'$'),'map(str2list(v:val,1),"v:val==10 ? 0 : v:val")'),'fenc':&fenc,'ff':&ff,'bom':&bomb,'eol':&eol,'binary':&bin,'readonly':&ro})
endfor
call writefile([json_encode(rows)],'result')
qa!
''')
    proc=subprocess.run([str(vim),'-Nu','NONE','-N','-n','-i','NONE','-es','-S','probe'],cwd=root,capture_output=True,timeout=180)
    refs=json.loads((root/'result').read_text());assert len(refs)==1008
    for n,ref in enumerate(refs):
        saved=root/'inputs'/str(n)/'saved';ref['saved']=list(saved.read_bytes()) if saved.exists() else None
        assert (saved.parent/'source').read_bytes()==bytes(ref['input']['data'])
    program=root/'program'
    for n,ref in enumerate(refs):
        case=ref['input'];folder=root/'inputs'/str(n);source=folder/'source';saved=folder/'saved';saved.unlink(missing_ok=True)
        if case['before'] is not None:saved.write_bytes(bytes(case['before']))
        expected, error, policy=expected_save(ref)
        commands=['edit! ++enc=utf-8 ++bad=keep '+str(source.relative_to(root)),'setlocal '+('bin' if case['binary'] else 'nobin'),('write!' if case['force'] else 'write')+' ++enc='+case['name']+' '+str(saved.relative_to(root))]
        program.write_text(json.dumps({'commands':commands,'observe_native_codepoints':True,'observe_file_options':True,'observe_message':True,'observe_roundtrip_warning':True,'observed_options':['bin']}))
        proc=subprocess.run([driver,str(root/'base'),str(program),'--commands'],cwd=root,capture_output=True,text=True,timeout=10);assert proc.returncode==0,proc.stderr
        actual=json.loads(proc.stdout.splitlines()[-1]);got=list(saved.read_bytes()) if saved.exists() else None
        expected_report=ref['output'].splitlines()[-1] if not ref['error'] else None
        has_error=actual['message'] not in [None,expected_report]
        metadata={'fenc':ref['fenc'],'ff':ref['ff'],'bomb':ref['bom'],'eol':ref['eol']}
        matched=(actual['text']==points(ref['text']) and actual['file_options']==metadata and actual['options']['bin']['local']==ref['binary'] and actual['roundtrip_warning']==bool(ref['readonly']) and has_error==error and (error or actual['message']==expected_report) and got==expected and source.read_bytes()==bytes(case['data']))
        if 'E213:' in ref['error']:matched=matched and 'E213:' in (actual['message'] or '')
        row={'native':ref,'rust':actual,'saved':got,'expected_saved':expected,'policy':policy,'matched':matched};rows.append(row)
        if not matched:failures.append(row)
result={'reference':str(vim.resolve()),'sha256':hashlib.sha256(vim.read_bytes()).hexdigest(),'observed':len(rows),'policies':dict(collections.Counter(row['policy'] for row in rows)),'observations':rows,'failures':failures}
Path('/tmp/rust-vim-named-codec-write.json').write_text(json.dumps(result,ensure_ascii=False))
print('Named codec writes',len(rows),'policies',result['policies'],'failures',len(failures),flush=True)
assert len(rows)==1008 and not failures
