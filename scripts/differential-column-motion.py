#!/usr/bin/env python3
"""Normalの|移動・希望桁・operatorとrepeatをVim 8.2と比較する。"""
from differential import compare


cases = [
    ("abcdef\nxy\n123456789", keys)
    for keys in ["$|", "4|", "99|", "4|jj", "99|jj", "4|jkj"]
] + [
    ("\ta日b\n123456789abcdef", keys)
    for keys in ["2|", "8|", "9|", "10|", "11|", "11|j", "11|jk"]
] + [
    ("abcdef\nabcdef", keys)
    for keys in ["$d|", "$3d|", "$3d|j$.", "$3d|u", "$3d|u\x12", "$y|p", "$c|X\x1b", "v3|d"]
] + [
    ("e\u0301日z\n123456789", keys)
    for keys in ["1|", "2|", "3|", "4|", "3|j", "3|jk"]
]
for initial, keys in cases:
    compare(initial, "gg0" + keys)
print(f"Column motion: {len(cases)} complete states matched Vim 8.2")
