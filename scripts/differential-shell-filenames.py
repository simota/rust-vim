#!/usr/bin/env python3
"""外部:!の名前展開と修飾子をNative argvへ比較する。"""
import json,os,subprocess,tempfile
from pathlib import Path
import shutil
vim=shutil.which('vim')
assert subprocess.check_output([vim,'--version'],text=True).startswith('VIM - Vi IMproved 8.2 ')
driver=str(Path('target/debug/examples/ex-driver').resolve())
output=Path(os.environ.get('RV_SHELL_FILENAME_OBSERVATIONS','/tmp/rust-vim-shell-filename-argv.json'))
observations=[]
cases=['printf %','printf "%"','printf %:p','printf %:h','printf %:t','printf %:r','printf %:e','printf %:S','printf %:p:S',r'printf \%',r'printf \\%',r'printf \\\%','printf #','printf #0','printf #1','printf #2','printf % #','printf <cfile>','printf <cword>','printf <afile>',r'printf \<cfile>','printf %:notamod']
cases.extend('printf ' + expression for expression in [
    '#4294967296:t', '#4294967297:t', '#4294967298:t',
    '#9223372036854775808:t', '#-1:t', '#-0:t', '#-:t',
    '#-4294967295:t', '#-9223372036854775809:t', '#+1:t', '# 1:t',
])
with tempfile.TemporaryDirectory(prefix='rust-vim-shell-filename-native-') as directory:
 root=Path(directory);wrapper=root/'capture-sh'
 # Loading an unresolved ~user may call the shell for globbing during setup.
 # Capture the :! command separately from those calls.
 wrapper.write_text("""#!/bin/sh
case "$2" in
    'printf '*) printf '%s\\0' "$@" > argv ;;
    *) printf '%s\\0' "$@" > setup-argv ;;
esac
""")
 wrapper.chmod(0o755)
 def quote(value):return "'"+value.replace("'","''")+"'"
 for name in ['plain.txt','two words.txt','bang!name.txt','符号#%.tar.gz',
              '~__rust_vim_nonexistent_login_for_filename_modifier_test__.txt']:
  (root/name).write_text('foo/path.txt word\n');(root/'alternate.txt').write_text('alternate\n')
  for command in cases:
   (root/'argv').unlink(missing_ok=True)
   script=("set shell="+str(wrapper)+"\nedit alternate.txt\nexecute 'edit ' . fnameescape("+quote(name)+")\nlet v:errmsg=''\nsilent! !"+command+"\ncall writefile([json_encode(v:errmsg)],'error.json')\nqa!\n")
   (root/'commands.vim').write_text(script)
   p=subprocess.run([vim,'-Nu','NONE','-N','-n','-i','NONE','-es','-S','commands.vim'],cwd=root,stdin=subprocess.DEVNULL,capture_output=True,timeout=10)
   item={'name':name,'command':command,'argv':[list(value) for value in (root/'argv').read_bytes().split(b'\0')[:-1]] if (root/'argv').exists() else None,'error':json.loads((root/'error.json').read_text()),'exit':p.returncode}
   if (root/'argv').exists():(root/'argv').unlink()
   def escape(value):return ''.join('\\'+c if c.isspace() or c in "\\|\"'%#*?[$`{!<" else c for c in value)
   program={'commands':['set shell='+str(wrapper),'edit '+escape(name),'!'+command],'setup_as_keys':True,'observe_message':True}
   (root/'program.json').write_text(json.dumps(program))
   result=json.loads(subprocess.check_output([driver,str(root/'alternate.txt'),str(root/'program.json'),'--commands'],cwd=root,text=True,timeout=10))
   item['rust_argv']=[list(value) for value in (root/'argv').read_bytes().split(b'\0')[:-1]] if (root/'argv').exists() else None
   item['rust_message']=result['message'];item['rust_state']=result;observations.append(item);output.write_text(json.dumps(observations,ensure_ascii=False,indent=2))
   assert item['argv']==item['rust_argv'] and bool(item['error'])==bool(item['rust_message']),item
   assert result['text']=='foo/path.txt word',item

print('Shell filenames: complete Native/Root argv and error presence matched',len(observations))

# Use capture programs named like different shells to compare argv without
# depending on those interpreters being installed on the CI host.
quote_output = Path(os.environ.get('RV_SHELL_FILENAME_QUOTE_OBSERVATIONS',
                                   '/tmp/rust-vim-shell-filename-quote-argv.json'))
names = [b'plain.txt', b"a 'b'!.txt", b'left\\right.txt', b'a\nb!.txt',
         b"r\xffa\\'!%#.txt", '日本 語'.encode(), b'a"\tb#%.txt']
profiles = ['capture-sh', 'capture-fish', 'capture-tcsh', 'capture-pwsh', 'fish/capture-sh',
            'capture-fish-pwsh', 'capture-powershell']
observations = []
with tempfile.TemporaryDirectory(prefix='rv-filename-shellquote-') as directory:
    root = Path(directory)
    (root / 'fish').mkdir()
    capture = root / 'argv'
    program = root / 'program.json'
    command = '!capture %:t:S'
    environment = {**os.environ, 'SHELL': '/bin/sh', 'LC_ALL': 'C.UTF-8'}
    for profile in profiles:
        shell = root / profile
        shell.write_text('#!/bin/sh\nprintf \'%s\\0\' "$@" > argv\n')
        shell.chmod(0o700)
        config = 'set shell=' + str(shell)
        program.write_text(json.dumps({'commands': [config, command], 'observe_message': True}))
        for name in names:
            path = root / os.fsdecode(name)
            path.write_bytes(b'alpha\n')
            subprocess.run([vim, '-Nu', 'NONE', '-N', '-n', '-i', 'NONE', '-es', str(path),
                            '-c', config, '-c', 'silent ' + command, '-c', 'qa!'],
                           cwd=root, env=environment, capture_output=True, check=True, timeout=10)
            expected = capture.read_bytes()
            capture.unlink()
            actual = json.loads(subprocess.check_output([driver, str(path), str(program), '--commands'],
                                                        cwd=root, env=environment, text=True, timeout=10))
            result = capture.read_bytes()
            capture.unlink()
            assert actual['text'] == 'alpha' and path.read_bytes() == b'alpha\n'
            row = {'shell': profile, 'name': list(name), 'native': list(expected), 'rust': list(result)}
            observations.append(row)
            quote_output.write_text(json.dumps(observations))
            assert result == expected, row
print(f'Shell filename quote: {len(observations)} Native/Root argv matched')
