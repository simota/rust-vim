"""マッピングで観測用入力が変わらないようtimer callbackでNativeの状態を採取する。"""
import fcntl,json,os,pty,select,struct,subprocess,time,termios,shutil,tempfile
from pathlib import Path

def quote(value):return "'"+str(value).replace("'","''")+"'"
def native_state(initial,setup,keys,directory,expected_exit=0,time_steps=None,observed_options=None,filter_barriers=None,native_codepoints=False,register_bytes=False,finish_normal_observation=False,key_steps=None,terminal_commands=None,capture_messages=False,observe_after_filter=False,isolated_home=False):
    if observe_after_filter and (not filter_barriers or (time_steps is not None and set(time_steps) != {0})):
        raise ValueError('filter observation needs a completion barrier and supports only an initial clock step')
    root=Path(directory);root.mkdir(parents=True,exist_ok=True)
    source=root/'vim-input';source.write_text(initial+('\n' if initial else ''))
    ready,output,request,script=[root/name for name in ['timer-ready','timer-state','timer-request','observer.vim']]
    for p in [ready,output,request]:
        if p.exists():p.unlink()
    clock_request,clock_ack=root/'clock-request',root/'clock-ack'
    if time_steps is not None:
        for p in [clock_request,clock_ack]:
            if p.exists():p.unlink()
    registers='"0123456789-abcdefghijklmnopqrstuvwxyz.:/%#'
    marks='abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789[]^.\'`"<>'
    body=["function! Observe(timer)",f"if !filereadable({quote(request)}) | return | endif", "let result={'raw_lines':getline(1,'$'),'cursor':getpos('.')[1:2],'registers':{},'marks':{}}"]
    if native_codepoints:
        body[2]=body[2].replace("getline(1,'$')", "map(getline(1,'$'),'str2list(v:val,1)')")
    if finish_normal_observation:
        body.insert(2,"if mode(1) !=# 'n' || getchar(1) != 0 | return | endif")
    if time_steps is not None and not observe_after_filter:
        body.insert(1,f"if filereadable({quote(clock_request)}) | call test_settime(str2nr(readfile({quote(clock_request)})[0])) | call delete({quote(clock_request)}) | call writefile(['ok'],{quote(clock_ack)}) | endif")
    for name in registers:body.append(f'let result.registers[{quote(name)}]=[getreg({quote(name)}),getregtype({quote(name)}),getreg({quote(name)},1,1)]')
    if register_bytes:
        body.append('let result.register_bytes={}')
        for name in registers:body.append(f'let result.register_bytes[{quote(name)}]=[ObserverBytes(getreg({quote(name)})),getregtype({quote(name)})]')
    for name in marks:body.append(f'let result.marks[{quote(name)}]=getpos({quote(chr(39)+name)})[1:2]')
    if observed_options is not None:
        body.append('let result.options={}')
        for name in observed_options:
            assert name.isalpha() and name.isascii()
            body.append('let result.options['+quote(name)+']={"local":&l:'+name+',"global":&g:'+name+'}')
    if time_steps is not None:body.append("let result.history=undotree()")
    start_observer = 'call timer_start(20,function("Observe"),{"repeat":-1})'
    body.extend([f'call writefile([json_encode({{"mode":mode(1),"error":v:errmsg}})],{quote(root / "timer-meta")})',f'call writefile([json_encode(result)],{quote(output)})','call timer_stop(a:timer)','qa!','endfunction'])
    if not observe_after_filter:
        body.append(start_observer)
    if capture_messages:
        result_at=next(index for index,line in enumerate(body) if line.startswith('let result='))
        body.insert(result_at, 'redir END')
        body.insert(result_at+2, "let captured=trim(g:observer_captured, \"\\n\")")
        body.insert(result_at+3, "let result.output=map(range(strlen(captured)), 'char2nr(strpart(captured,v:val,1))')")
        body=[line.replace('"error":v:errmsg}', '"error":v:errmsg,"captured":g:observer_captured}') for line in body]
    filter_count=root/'filter-count'
    if filter_barriers is not None:
        if filter_count.exists():filter_count.unlink()
        body=[line.replace('"error":v:errmsg}', '"error":v:errmsg,"filter_count":g:observer_filter_count}') for line in body]
        on_filter = 'autocmd ShellFilterPost * let g:observer_filter_count+=1 | call writefile([string(g:observer_filter_count)],'+quote(filter_count)+')'
        if observe_after_filter:
            # A timer callback during the shell wait can change Vim's line-zero cursor.
            on_filter += f' | if g:observer_filter_count == {max(filter_barriers.values())} | {start_observer} | endif'
        body.extend(['let g:observer_filter_count=0', 'augroup RustVimFilterObserver', 'autocmd!', on_filter, 'augroup END'])
    if register_bytes:
        body=['function! ObserverBytes(text)','let output=[]','if !empty(a:text)','for at in range(strlen(a:text))','call add(output,char2nr(strpart(a:text,at,1),1))','endfor','endif','return output','endfunction']+body
    if terminal_commands:
        body=['execute '+quote(command) for command in terminal_commands]+body
    script.write_text('\n'.join(body)+'\n')
    expression=' . '.join('nr2char('+str(ord(c))+')' if ord(c)<32 else quote(c) for c in 'normal! :'+setup+'\r')
    master,slave=pty.openpty();fcntl.ioctl(slave,termios.TIOCSWINSZ,struct.pack('HHHH',24,80,0,0))
    initial_clock = ['-c', f'call test_settime({time_steps[0]})'] if observe_after_filter and time_steps is not None else []
    args=[shutil.which('vim'),'-Nu','NONE','-N','-n','-i','NONE','--cmd','set backspace=indent,eol,start','-c','set encoding=utf-8','-S',str(script),'-c','execute '+expression,*initial_clock,*(['-c','redir => g:observer_captured'] if capture_messages else []),'-c',f'call writefile(["ready"],{quote(ready)})',str(source)]
    original_termios = termios.tcgetattr(slave)
    env = {**os.environ, 'TERM': 'xterm-256color'}
    if isolated_home:
        env['HOME'] = str(root)
    process=subprocess.Popen(args,stdin=slave,stdout=slave,stderr=slave,env=env)
    artifact_root=os.environ.get('RV_MAPPING_FAILURE_ARTIFACTS')
    raw=bytearray() if artifact_root else None
    def pump():
        if select.select([master],[],[],.01)[0]:
            chunk=os.read(master,65536)
            if raw is not None:raw.extend(chunk)
    def wait(path):
        deadline=time.monotonic()+10
        while not path.exists() or not path.read_bytes().endswith(b'\n'):
            assert process.poll() is None and time.monotonic()<deadline,(setup,keys,path)
            pump()
    try:
        wait(ready)
        for index,key in enumerate(keys+'\x1b'):
            if filter_barriers is not None and index in filter_barriers:
                deadline=time.monotonic()+10
                while True:
                    try:
                        if int(filter_count.read_text())>=filter_barriers[index]:break
                    except (FileNotFoundError,ValueError):pass
                    assert process.poll() is None and time.monotonic()<deadline,('filter completion',setup,keys,index)
                    pump()

            if not observe_after_filter and time_steps is not None and index in time_steps:
                if clock_ack.exists():clock_ack.unlink()
                clock_pending=clock_request.with_suffix('.pending')
                clock_pending.write_text(str(time_steps[index])+'\n');clock_pending.replace(clock_request);wait(clock_ack)
            data=key_steps[index] if key_steps is not None and index in key_steps else b'\x1b\x1b[0;0R' if key=='\x1b' else key.encode()
            os.write(master,data);time.sleep(.01)
        request.write_text('observe\n');wait(output)
        state=json.loads(output.read_text())
        lines=state.pop('raw_lines')
        if native_codepoints:
            state['text']=[]
            for index,line in enumerate(lines):
                if index:state['text'].append(10)
                state['text'].extend(0 if value==10 else value for value in line)
        else:
            state['text']='\n'.join(line.replace('\n','\0') for line in lines)
        for name,(text,kind,rows) in state['registers'].items():
            if name not in '.:/%#':
                text='\n'.join(row.replace('\n','\0') for row in rows)
                if kind=='V':text+='\n'
            state['registers'][name]=[text,kind]
        deadline=time.monotonic()+5
        while process.poll() is None:
            assert time.monotonic()<deadline,('exit',setup,keys)
            pump()
        code=process.wait()
        metadata=json.loads((root/'timer-meta').read_text())
        (root/'observer-exit.json').write_text(json.dumps({'setup':setup,'keys':keys,'exit':code,'expected_exit':expected_exit,**metadata,'state':state},ensure_ascii=False,indent=2))
        assert termios.tcgetattr(slave) == original_termios, 'Nativeの端末属性が復元されていない'
        assert code==expected_exit, (code,expected_exit,metadata)
        if raw is not None:(root/'observer.raw').write_bytes(raw)
        return state
    except BaseException as error:
        if artifact_root:
            Path(artifact_root).mkdir(parents=True,exist_ok=True)
            (root/'observer.raw').write_bytes(raw)
            (root/'observer-failure.json').write_text(json.dumps({'error_type':type(error).__name__,'error':str(error),'process_exit':process.poll(),'termios_restored':termios.tcgetattr(slave)==original_termios,'setup':setup,'keys':keys},ensure_ascii=False,indent=2))
            shutil.copytree(root,Path(tempfile.mkdtemp(prefix='native-failure-',dir=artifact_root)),dirs_exist_ok=True)
        raise
    finally:
        if process.poll() is None:process.kill();process.wait()
        os.close(master);os.close(slave)
