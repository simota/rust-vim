#!/usr/bin/env python3
"""Select所属のEx更新とVisual/global/localの保持をmapargへ比較する。"""
import itertools,json,os,subprocess,tempfile
from pathlib import Path
cases=[]
for scope in ['', '<buffer> ']:
    for verb in ['smap','snoremap','sunmap','smapclear']:
        for variant in range(3):
            commands=['vmap '+scope+'Q l','smap '+scope+'R h']
            commands.append(verb+' '+scope+('Q h' if verb in ['smap','snoremap'] else 'Q' if verb=='sunmap' else ''))
            if variant==1: commands.append('xmap '+scope+'Q d')
            if variant==2: commands.append('vmap '+scope+'<unique> Q x')
            cases.append({'commands':commands,'lhs':['Q','R']})
for command in ['smap Q h','snor Q h','sunm Q','smapc']:
    cases.append({'commands':['vmap Q l',command],'lhs':['Q','R']})
for commands in [
    ['smap Q h','smap <buffer> Q l'],
    ['smap Q h','smap <buffer> Q l','sunmap <buffer> Q'],
    ['smap <buffer> Q l','smap Q h','smapclear'],
    ['smap Q h','smap <buffer> <unique> Q l'],
    ['smap <buffer> Q l','smap <unique> Q h'],
    ['smap Q h','smap! Q l'],
    ['smap <buffer> Q l','smapclear <buffer>'],
    ['smap <script> Q h'],
]: cases.append({'commands':commands,'lhs':['Q','R']})
assert len(cases)==36
for flags, (verb, prefix), quote, separator in itertools.product(
    ('B', 'bB', '', 'b'),
    (('nmap', ''), ('nnoremap', '<buffer> '), ('cmap', '')),
    ('', '\\', '\\\\', '\x16', '\x16\\'),
    ('|', '\n', '"'),
):
    target = 'nmap R h' if separator != '"' else 'tail'
    cases.append({'commands': ['set cpo='+flags, f'{verb} {prefix}Q x{quote}{separator}{target}'],
                  'lhs': ['Q', 'R'], 'observe_compiled_rhs': True})
for flags, prefix, suffix in itertools.product(('B', 'bB', '', 'b'), ('', '<buffer> '), ('" comment | nmap R h', '\nnmap R h')):
    cases.append({'commands': ['set cpo='+flags, 'nmap '+prefix+'Q x', 'nmapclear '+prefix+suffix],
                  'lhs': ['Q', 'R'], 'observe_compiled_rhs': True})
for flags, quote in itertools.product(('B', 'bB', '', 'b'), ('\\', '\x16')):
    cases.append({'commands': ['set cpo='+flags, 'nmap Q<Bar> x', 'nunmap Q'+quote+'||nmap R h'],
                  'lhs': ['Q|', 'R'], 'observe_compiled_rhs': True})
    cases.append({'commands': ['set cpo='+flags, 'nmap Q x'+quote],
                  'lhs': ['Q', 'R'], 'observe_compiled_rhs': True})
assert len(cases)==248
output=Path(os.environ.get('RV_SELECT_MAPPING_OBSERVATIONS','target/select-mapping-states.json'))
driver=os.environ.get('RV_MAPPING_STATE_DRIVER','target/debug/examples/mapping-state-driver')
rows=[]
for index,case in enumerate(cases):
    with tempfile.TemporaryDirectory(prefix='rv-select-mapping-') as directory:
        root=Path(directory)
        commands=json.dumps(case['commands'],ensure_ascii=False)
        script="let v:errmsg=''\nfor command in "+commands+"\n silent! execute command\nendfor\nlet mappings={}\nfor mode in ['n','x','s','o','i','c']\n let mappings[mode]={}\n for lhs in ['Q','R']\n  let entry=maparg(lhs,mode,0,1)\n  let mappings[mode][lhs]=empty(entry) ? v:null : {'rhs':entry.rhs,'remap':entry.noremap == 0 ? v:true : v:false,'script':entry.script != 0 ? v:true : v:false,'buffer':entry.buffer != 0 ? v:true : v:false}\n endfor\nendfor\ncall writefile([json_encode({'failed':v:errmsg != '' ? v:true : v:false, 'mappings':mappings})],'state')\nqa!\n"
        if case.get('observe_compiled_rhs'):
            commands = commands.replace(r'\u0016',r'\x16')
            script = script.replace(json.dumps(case['commands'],ensure_ascii=False), commands)
            script = script.replace("['Q','R']", json.dumps(case['lhs']))
            script = script.replace("'rhs':entry.rhs", "'rhs':substitute(maparg(lhs,mode), '<NL>', nr2char(10), 'g')")
            script = script.replace("let v:errmsg=''", 'let failed=v:false')
            script = script.replace(' silent! execute command', ' try\n  execute command\n catch\n  let failed=v:true\n endtry')
            script = script.replace("v:errmsg != '' ? v:true : v:false", 'failed')
        (root/'probe.vim').write_text(script)
        native_run=subprocess.run(['vim','-Nu','NONE','-N','-n','-i','NONE','-es','-S','probe.vim'],cwd=root,capture_output=True,timeout=10)
        assert native_run.returncode==0,(index,native_run.stderr)
        native=json.loads((root/'state').read_text())
        run=subprocess.run([driver],input=json.dumps(case),text=True,capture_output=True,timeout=10)
        assert run.returncode==0,(index,run.stderr)
        rust=json.loads(run.stdout)
        rows.append({'case':index,'input':case,'native':native,'rust':rust,'native_exit':native_run.returncode,'rust_exit':run.returncode,'differences':[] if native==rust else ['state']})
        output.parent.mkdir(parents=True,exist_ok=True);output.write_text(json.dumps(rows))
        print(index,rows[-1]['differences'],flush=True)
assert len(rows)==len(cases)==248 and not any(row['differences'] for row in rows)
