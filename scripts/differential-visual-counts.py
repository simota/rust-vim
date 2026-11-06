#!/usr/bin/env python3
"""カウント付きVisual再選択の全状態比較。"""
import sys
sys.dont_write_bytecode=True
from differential import compare
INITIAL='abc def\n  ghij klm\nlast end\nfour five\nsix seven\neight'
def cases():
    result=[]
    for prior in ['', 'vly', 'vl\x1b', 'Vjy', 'Vj\x1b', 'vjy', 'v$y']:
        for entry in ['2v','3v','2V','3V']:
            for op in ['d','c','y']:
                result.append((INITIAL,prior+'0'+entry+op+('X\x1b' if op=='c' else '')+'\x1b'))
    for prior in ['vly','v2ly','Vjy','vjy','v$y']:
        for anchor in ['0','l','$','G0']:
            for entry in ['1v','999999999v','2V']:
                for op in ['d','c','y']:
                    result.append((INITIAL,prior+anchor+entry+op+('X\x1b' if op=='c' else '')+'\x1b'))
    for prior in ['vlyv3l\x1b','Vjyvl\x1b']:
        for anchor in ['0','$']:
            for entry in ['2v','2V']:
                for op in ['d','c','y']:
                    result.append((INITIAL,prior+anchor+entry+op+('X\x1b' if op=='c' else '')+'\x1b'))
    for prefix in ['l','j$','G0','G$']:
        for selection in ['Vd','Vjd','vld','v$d']:
            for suffix in ['u','u\x12']:
                result.append((INITIAL,prefix+selection+suffix+'\x1b'))
    return result
if __name__=='__main__':
    fixtures=cases()
    for index,(initial,keys) in enumerate(fixtures):
        compare(initial,keys,observed_registers='.:/',observed_marks='<>[]')
        if (index+1)%100==0:
            print(f'visual counts: {index+1}/{len(fixtures)} complete states matched',flush=True)
    print(f'visual counts: {len(fixtures)} complete states matched Vim 8.2')
