#!/usr/bin/env python3
"""set照会の行表示と同一コマンド/bar後続を全画面・保存まで比較する。"""
import importlib.util,json,os,sys
from pathlib import Path
sys.dont_write_bytecode=True
os.environ.pop('NO_COLOR', None)
spec=importlib.util.spec_from_file_location('report',Path('scripts/pty-global-read-report.py').resolve());report=importlib.util.module_from_spec(spec);spec.loader.exec_module(report);report.OTHER=b'unused\n'
original=b'abcdef\nnext\nlast\n'
cases=[('single',[],'set sw?'),('two',[],'set sw? nu?'),('many',[],'set '+'sw? '*30),('many-cancel',[],'set '+'sw? '*30+'nu'),('many-finish',[],'set '+'sw? '*30+'nu')]
cases += [('many-bar-cancel',[],'set '+'sw? '*30+' | set nu'),('many-bar-finish',[],'set '+'sw? '*30+' | set nu')]
cases += [(f'width-{15+size}',['set shcf='+('x'*size)],'set shcf?') for size in [64,65,66]]
cases += [('nomore',['set nomore'],'set '+'sw? '*30),('c1',['set <Char-128>=CUSTOM <Char-159>=CUSTOM'],'set <Char-128>? <Char-159>?')]
cases += [(f'wide-{size}',['set shcf='+('界'*size)],'set shcf?') for size in [32,33]]
cases += [('two-mutate',[],'set sw? nu? nu'),('two-bar-mutate',[],'set sw? nu? | set nu')]
cases += [('bar-two',[],'set sw? | set nu?'),('bar-three',[],'set sw? | set nu? | set ic?'),('two-then-one',[],'set sw? nu? | set ic?'),('one-then-two',[],'set sw? | set nu? ic?'),('bar-update',[],'set sw? | set nu | set sw?'),('bar-many',[],' | '.join(['set sw?']*30))]
cases += [('bar-many-finish',[],' | '.join(['set sw?']*30)),('bar-many-tail-cancel',[],' | '.join(['set sw?']*30)+' | set nu'),('bar-many-tail-finish',[],' | '.join(['set sw?']*30)+' | set nu')]
cases += [('value-c1',['set shcf=a\u0080b'],'set shcf?'),('value-leading-composing',['set shcf=\u0301x'],'set shcf?'),('value-unprintable',['set shcf=a\u200bb'],'set shcf?')]
cases += [(f'value-c1-width-{15+size+4}',['set shcf='+('a'*size)+'\u0080'],'set shcf?') for size in [60,61,62]]
cases += [('value-leading-unprintable-composing',['set shcf=\u180bx'],'set shcf?')]
cases += [('home-tilde',[],'set sh=~/tool sh?'),('home-bar',[],'set sh=~/tool | set sh?'),('home-leading',[],r'set sh=\ ~/tool sh?'),('home-list',[],r'set sh=~/a,\ ~/b sh?'),('home-plain-option',['set shcf=~/tool'],'set shcf?')]
cases += [('error-same',[],'set sw? badoption=x'),('error-bar',[],'set sw? | set badoption=x'),('error-number',[],'set sw? sw=abc'),('error-async',[],'set shcf? sh=~/tool badoption=x'),('error-key',[],'set sw? t_zz?')]
cases += [('restore-number',['setglobal nu','setlocal nonu'],'setlocal nu< | set nu?'),('restore-global-number',['setglobal nu','setlocal nonu'],'setglobal nu< | set nu?'),('restore-width',['setglobal sw=3','setlocal sw=7'],'setlocal sw< | set sw?'),('restore-prefix',['setglobal nu','setlocal nonu'],'setlocal invnu< | set nu?'),('restore-diagnostic',['setglobal sw=3','setlocal sw=7'],'set sw? | setlocal sw<bad | set nu'),('restore-scoped-queries',['setglobal sw=3','setlocal sw=7'],'setlocal sw< | setlocal sw? | setglobal sw?')]
cases += [('bang-line',[],'delete!'),('bang-range',[],'99delete!'),('bang-lookup',[],'/missing/delete!'),('bang-bar',[],'set sw? | delete! | set nu')]
cases += [('bang-forward-wrap',[],'/abcdef/delete!'),('bang-backward-wrap',[],'?next?delete!')]
cases += [('range-set',[],'1set nu'),('range-edit-options',[],'99edit ++ff=bad missing'),('file-range-options',[],'99read ++ff=bad missing'),('file-lookup-options',[],'/missing/read ++ff=bad missing'),('file-query-options',[],'set sw? | read ++ff=bad missing | set nu'),('file-wrap-options',[],'/abcdef/read ++ff=bad missing')]
cases += [('file-compound-lookup',[],'99;/missing/read ++ff=bad missing'),('file-compound-mark',[],"99,'aread ++ff=bad missing")]
cases += [
    ('set-bang-query', ['set! sw=6'], 'set! sw? nu?'),
    ('changed-global-columns', ['setglobal nu sw=6 tw=20'], 'setglobal'),
    ('changed-global-single-column', ['setglobal nu sw=6 tw=20'], 'setglobal!'),
]

def advance(screen):
    return b' ' if '-- More --' in screen['rows'][-1] else b''

terminal_cases = [
    ('termcap', [], 'set termcap', [advance] * 4),
    ('termcap-bang', [], 'set! termcap', [advance] * 7),
    ('termcap-local', [], 'setlocal termcap', [advance] * 2),
    ('termcap-global-bang', [], 'setglobal! termcap', [advance] * 4),
    ('termcap-overrides', ['set t_ZR=changed t_k1=new t_k2= t_ZZ=unique t_zz=abcdefghijklmnopqrst'],
     'set termcap', [advance] * 4),
    ('termcap-reset', ['set t_ZR=changed t_k1=new', 'set t_ZR& t_k1&'], 'set termcap', [advance] * 4),
    ('termcap-bar-finish', [], 'set termcap | set nu', [b'G']),
    ('termcap-bar-cancel', [], 'set termcap | set nu', []),
    ('termcap-suffix-error', [], 'setlocal termcapX', [advance] * 2),
    ('termcap-suffix-option', [], 'setlocal termcapnu', [advance] * 2),
    ('termcap-medium', ['set t_ZR=abcdefghijklmnop t_ZA=123456789 t_ZB=123456789012345678901 '
                        't_ZC=1234567890123456789012'], 'set termcap', [advance] * 4),
    ('termcap-unicode', ['set t_ZR=界\u0080 t_ZA=界界界界界 t_ZB=\u200b'], 'set termcap', [advance] * 4),
    ('termcap-nomore', ['set nomore'], 'set termcap', []),
    ('termcap-backward', [], 'set! termcap', [b' ', b'k', b'j', b' ', b'G']),
]
terminal_cases += [(f'termcap-colors-{colors}', [f'set t_Co={colors}'], 'set! termcap', [])
                   for colors in [0, 2, 8, 16]]
scrollback_cases = [
    ('termcap-top-g', 'set termcap', b'g'),
    ('termcap-top-b', 'set! termcap', b'b'),
    ('termcap-top-space', 'set! termcap ', b'g'),
    ('termcap-top-left', 'set! termcap\x1b[D', b'g'),
    ('termcap-top-delete', 'set! termcapx\x08', b'g'),
    ('termcap-top-insert', 'set! termap\x1b[D\x1b[Dc', b'g'),
    ('termcap-top-complete', 'set! termca\t', b'g'),
    ('termcap-top-wide', 'set! termcap t_zz=界', b'g'),
    ('termcap-top-tab', 'set! termcap \x16\t', b'g'),
    ('termcap-top-combining', 'set! termcap t_zz=a\u0301', b'g'),
    ('termcap-top-register', 'set! termcap t_zz=\x12"', b'g'),
    ('termcap-top-literal-register', 'set! termcap t_zz=\x12\x12"', b'g'),
]
terminal_cases += [(name, [], command, [b' ', back]) for name, command, back in scrollback_cases]
wrapped_cases = [
    ('termcap-wrap-before-edge', 34, 'set! termcap t_zz=' + 'x' * 14),
    ('termcap-wrap-exact-edge', 34, 'set! termcap t_zz=' + 'x' * 15),
    ('termcap-wrap-one-past-edge', 34, 'set! termcap t_zz=' + 'x' * 16),
    ('termcap-wrap-title-exact', 34, 'set! termcap t_zz=' + 'x' * 37),
    ('termcap-wrap-title-tail', 34, 'set! termcap t_zz=' + 'x' * 38),
    ('termcap-wrap-two-full', 34, 'set! termcap t_zz=' + 'x' * 49),
    ('termcap-wrap-two-past', 34, 'set! termcap t_zz=' + 'x' * 50),
    ('termcap-wrap-four-rows', 34, 'set! termcap t_zz=' + 'x' * 50 + 'y' * 34 + 'z' * 12),
    ('termcap-wrap-four-redraw', 34, 'set! termcap t_zz=' + 'x' * 50 + 'y' * 34 + 'z' * 12 + 'x\x08'),
    ('termcap-wrap-wide-edge', 34, 'set! termcap t_zz=' + 'x' * 14 + '界'),
    ('termcap-wrap-blank-rows', 14, 'set! termcap ' + ' ' * 77),
    ('termcap-wrap-narrow-step-back', 14, 'set! termcap ' + ' ' * 77),
    ('termcap-wrap-quoted-tab', 34, 'set! termcap t_zz=' + 'x' * 49 + '\x16\t'),
    ('termcap-wrap-narrow-title', 14, 'set! termcap t_zz=' + 'x' * 9 + 'y' * 14 + 'z' * 16),
    ('termcap-wrap-color-tail', 80, 'set! termcap t_zz=' + 'x' * 88),
    ('termcap-wrap-title-width-edge', 22, 'set! termcap t_zz=' + 'x' * 36),
    ('termcap-wrap-fill-screen', 14, 'set! termcap ' + ' ' * 308),
    ('termcap-wrap-screen-edge', 14, 'set! termcap t_zz=' + 'w' * 316 + 'Z'),
    ('termcap-wrap-scroll-screen', 14, 'set! termcap t_zz=' + 'x' * 100 + 'y' * 120 + 'z' * 120),
]
terminal_cases += [(name, [], command, [b' ', b'g']) for name, _, command in wrapped_cases]
wrapped_widths = {name: width for name, width, _ in wrapped_cases}
resized_cases = [
    ('termcap-resize-narrow', [], 'set! termcap', [b' ', (24, 34), b'g']),
    ('termcap-resize-narrow-wrapped', [], 'set! termcap t_zz=' + 'x' * 88, [b' ', (24, 34), b'g']),
    ('termcap-resize-widen', [], 'set! termcap', [b' ', (24, 100), b'g']),
    ('termcap-resize-widen-wrapped', [], 'set! termcap t_zz=' + 'x' * 88, [b' ', (24, 100), b'g']),
    ('termcap-resize-width-12', [], 'set! termcap', [b' ', (24, 12), b'g']),
    ('termcap-resize-width-20', [], 'set! termcap', [b' ', (24, 20), b'g']),
    ('termcap-resize-height', [], 'set! termcap', [b' ', (16, 34), b'g']),
    ('termcap-resize-back-one', [], 'set! termcap', [b'j', (24, 34), b'k']),
    ('termcap-resize-back-half-page', [], 'set! termcap', [b' ', (24, 34), b'u']),
    ('termcap-resize-forward-again', [], 'set! termcap', [b' ', (24, 34), b'g', b' ', b'g']),
]
terminal_cases += resized_cases
resized_names = {name for name, _, _, _ in resized_cases}
terminal_navigation = {name: keys for name, _, _, keys in terminal_cases}
terminal_navigation['termcap-wrap-narrow-step-back'] = [b'j', b'k', b' ', b'g']
cases += [(name, commands, query) for name, commands, query, _ in terminal_cases]
os.environ['RV_SILENT_SHELL'] = '/bin/sh'
silent_cases = [
    ('silent-option-query', [], 'silent set sw? nu?'),
    ('silent-option-changes', [], 'silent set nu sw=3 | set sw? nu?'),
    ('silent-option-listing', [], 'silent set! all'),
    ('silent-option-local', ['setglobal sw=3'], 'silent setlocal sw=7 sw? | setlocal sw?'),
    ('silent-option-global', ['setlocal sw=7'], 'sil setglobal sw=3 sw? | setglobal sw?'),
    ('silent-option-error', [], 'silent set sw? sw=abc | set nu'),
    ('silent-option-bang-error', [], 'silent! set sw=3 badoption=x nu | set sw? nu?'),
    ('silent-option-bang-range', [], 'silent! 1set nu | set nu?'),
    ('silent-option-range-before-modifier', [], '1silent! set nu | set nu?'),
    ('silent-option-terminal-listing', [], 'silent set termcap'),
    ('silent-option-terminal-query', [], 'silent set t_cl? t_k1?'),
    ('silent-option-terminal-error', [], 'silent! set t_zz? | set sw?'),
    ('silent-option-expansion', [], 'silent set sh? sh=$RV_SILENT_SHELL sh? shcf=-ec | set shcf?'),
    ('silent-option-expansion-error', [], 'silent! set sh=$RV_SILENT_SHELL badoption=x | set sh?'),
]
cases += silent_cases

def output_screen(screen, cells):
    sample = [
        cell for (row, _), cell in zip(cells, screen.get('cells', []))
        if screen['rows'][row].startswith(('--- Terminal ', '  t_', 't_', '     <'))
    ]
    return screen['rows'], screen['cursor'], sample

output=Path(os.environ.get('RV_OPTION_OUTPUT_OBSERVATIONS','target/option-output-pty.json'));rows=[]
register_cases = {'termcap-top-register', 'termcap-top-literal-register'}
for name,commands,query in cases:
    prelude=b''.join((':'+command+'\r').encode() for command in commands)
    if name in register_cases:
        prelude += b'0y3l'
    case=(name,original,prelude,(':'+query+'\r').encode(),False)
    def ready(screen):return any('shiftwidth=' in row or 'number' in row or 'noignorecase' in row or 'E20:' in row or 'E481:' in row or 'E16:' in row or 'E474:' in row or 'E477:' in row or 'E486:' in row or 'E518:' in row or 'E521:' in row or 'E846:' in row or 'shell=' in row or 'shellcmdflag=' in row or ('CUSTOM' in row and '   ' in row) or '-- More --' in row or '--- Terminal ' in row or 't_k1 <F1>' in row for row in screen['rows'])
    def finish(screen):return b'q' if '-- More --' in screen['rows'][-1] else (b'\r' if 'Press ENTER' in screen['rows'][-1] else b'')
    navigate = terminal_navigation.get(name, [b'G'] if name in ['many-finish','many-bar-finish','bar-many-finish','bar-many-tail-finish'] else [])
    following=navigate+[finish,b'\x0c']
    width = wrapped_widths.get(name, 80)
    cells = ((1, 0), (2, 7), (2, 8), (2, 9), (4, 17), (5, 22), (6, 0), (10, 0), (18, 17)) if name in terminal_navigation and width == 80 and name not in resized_names else ()
    if name == 'termcap-wrap-color-tail':
        cells += ((1, 21), (1, 22), (1, 26))
    options = dict(following=following, ready=None if name.startswith('silent-option-') else ready, attribute_cells=cells,
                   initial_size=(24, width),
                   settle_command_escape=not name.startswith(('termcap-top-', 'termcap-wrap-', 'termcap-resize-')))
    native=report.observe(case,b'',True,**options)
    rust=report.observe(case,b'',False,**options)
    def comparable(value, key):
        if key in ('post', 'acknowledged'):
            return output_screen(value[key], cells)
        if key == 'following':
            return [(step.get('keys'), step.get('resize'), output_screen(step['screen'], cells)) for step in value[key]]
        return value[key]
    differences=[key for key in ['post','acknowledged','following','source','saved','exit','restored']
                 if comparable(native, key)!=comparable(rust, key)]
    rows.append({'name':name,'commands':commands,'query':query,'native':native,'rust':rust,'differences':differences});output.parent.mkdir(parents=True,exist_ok=True);output.write_text(json.dumps(rows))
    expected=original
    for value in [native,rust]:assert bytes(value['source'])==original and bytes(value['saved'])==expected and value['exit']==0 and value['restored']
    print(name,differences,flush=True)
assert len(rows)==124+len(silent_cases) and not any(row['differences'] for row in rows)
