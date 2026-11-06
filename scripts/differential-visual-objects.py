#!/usr/bin/env python3
"""Visualの単語・引用符・括弧の選択拡張を全状態比較する。"""
import sys
sys.dont_write_bytecode=True
from differential import compare

def cases():
    groups=[
        (['one two three','one\n\n two','日本語 カタカナ',''],['iw','aw','iwiw','iwaw','2iw','2aw']),
        (['pre "a\\\"b" post','"one" xx "two"','pre "" tail','"日本語" end'],['i"','a"','i"i"','i"a"','a"i"','2i"']),
        (['x (a(b)c) y','(\n  a\n  )','()','x (a) (b)'],['i(','a(','i(i(','a(i(','i(a(','2i(']),
    ]
    result=[]
    for initials,objects in groups:
        for initial in initials:
            for prefix in ['', '$']:
                for mode,motions in [('v',['','l','h']),('V',[''])]:
                    for motion in motions:
                        for obj in objects:
                            for op in ['d','c','y']:
                                keys=prefix+mode+motion+obj+op+('X\x1b' if op=='c' else '')+'\x1b'
                                result.append((initial,keys))
    return result

def additional_cases():
    result=[]
    for prefix in ['', '3l']:
        for mode in ['v','V']:
            for obj in ['i(i(','a(a(','a(i(','i(a(']:
                for op in ['d','c','y']:
                    result.append(('x (a(b)c) y',prefix+mode+obj+op+('X\x1b' if op=='c' else '')+'\x1b'))
    unicode_cases=[]
    for initial in ['"\u0301a" z','"a\u0301" z','"\u0080x" z']:
        for obj in ['i"','a"','i"i"','2i"']:
            for op in ['d','c','y']:
                unicode_cases.append((initial,'v'+obj+op+('X\x1b' if op=='c' else '')+'\x1b'))
    result.extend(unicode_cases)
    for op in ['d','c','y']:
        keys='qai"x\x7fY"\x1bq"ap05lvi"'+op+('X\x1b' if op=='c' else '')+'\x1b'
        result.append(('abc',keys))
    result.extend((initial,keys+'.\x1b') for initial,keys in unicode_cases)
    return result

if __name__=='__main__':
    fixtures=cases()+additional_cases()
    for index,(initial,keys) in enumerate(fixtures):
        compare(initial,keys,observed_registers='.:/',observed_marks='<>[]')
        if (index+1)%200==0:
            print(f'visual objects: {index+1}/{len(fixtures)} complete states matched',flush=True)
    print(f'visual objects: {len(fixtures)} complete states matched Vim 8.2')
