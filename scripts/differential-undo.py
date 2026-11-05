#!/usr/bin/env python3
"""undoのキー文法、分岐、TypedとScriptの粒度をVim 8.2へ照合する。"""
import subprocess
import sys
sys.dont_write_bytecode = True
from differential import compare


def cases():
    cases=[(initial,prefix+edit+suffix)
     for initial in ['', 'abcdef', 'one two\n short\nxyz', '日本語\nabc\nxyz']
     for prefix in ['', 'l', '$']
     for edit in ['x','2x','dd','2dd','dG','ccXY\x1b','iXY\x1b','aXY\x1b','IXY\x1b','AXY\x1b','oXY\x1b','OXY\x1b','dw','cwX\x1b','yyp']
     for suffix in ['u','u\x12','u\x12u']]
    cases=[(initial,keys,None) for initial,keys in cases]
    cases += [(initial,prefix+edit+suffix,None)
     for initial in ['one two\n short\nxyz','日本語\nabc\nxyz']
     for prefix in ['j','j$','G$']
     for edit in ['dk','dgg','db','d0','diw','2ccXY\x1b','cGXY\x1b','ciwXY\x1b']
     for suffix in ['u','u\x12','u\x12u']]
    cases += [(initial,keys,None)
     for initial in ['abcdef','one two\n short\nxyz']
     for keys in ['xxuxg-','xxuxg-g+','xxuxug-','xxuxug+',
                  'iA\x1biB\x1buiC\x1bg-g+', 'xiZ\x1buiQ\x1b2g-2g+',
                  'xxu2g+', 'xx2u2g+']]
    cases += [(initial,prefix+put+suffix,[['a',text,kind]])
     for initial in ['abcdef','one\ntwo']
     for prefix in ['', '$']
     for put in ['"ap','"a2P']
     for text,kind in [('X','v'),('X\nY\n','V'),('X\nY','\x162')]
     for suffix in ['u','u\x12','u\x12u']]
    cases.append(('abcdef', 'x$iXY\x1bu0xg-', None))
    result = [(*case, None) for case in cases]
    result += [(initial, keys, None, 'script')
               for initial in ['', 'abcdef', 'one\ntwo\nthree']
               for keys in ['xxu', 'xx2u', 'Gxxggxxu', 'Gxxggxxu\x12',
                            'Gxxggxxu\x12u', 'iXY\x1bxxu', 'iXY\x1bu\x12',
                            'oX\x1bggxu', 'GiX\x1bggiY\x1bu', 'G$xggxu',
                            'GddiX\x1bggxxu', 'iX\rY\x1bGxxggxxu']]
    return result


if __name__ == '__main__':
    version = subprocess.check_output(['vim', '--version'], text=True).splitlines()[0]
    assert version.startswith('VIM - Vi IMproved 8.2 '), version
    fixtures = cases()
    for initial, keys, registers, source in fixtures:
        marks = [['a', 0, 0], ['b', len(initial.split('\n')) - 1, 0]]
        compare(initial, keys, observed_registers='.:/', initial_marks=marks,
                initial_registers=registers, source=source)
    print(f'undo differential: {len(fixtures)} complete editor states matched Vim 8.2 (Typed/Script, counts, branches, marks and register kinds)')
