#!/usr/bin/env python3
"""固定Vimの単純な大小文字変換表を置換実行用に生成する。"""
import argparse
import hashlib
from pathlib import Path
import re

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('source', type=Path, help='Vim 8.2.3995のsrcディレクトリ')
parser.add_argument('--check', action='store_true')
args = parser.parse_args()
path = args.source / 'mbyte.c'
source = path.read_text()
lines = ['// Generated from fixed Vim 8.2.3995 by scripts/generate-substitute-case.py.',
         '// mbyte.c SHA256: ' + hashlib.sha256(path.read_bytes()).hexdigest(), '']
counts = {}
for native, name in [('toUpper', 'UPPER'), ('toLower', 'LOWER')]:
    body = re.search(r'static convertStruct ' + native + r'\[\]\s*=\s*\{(.*?)\};', source, re.S).group(1)
    lines.append('pub(super) const ' + name + ': &[(u32, u32, u32, i32)] = &[')
    previous = -1
    count = 0
    for row in re.findall(r'\{([^{}]+)\}', body):
        first, last, step, offset = [int(n.strip(), 0) for n in row.split(',')]
        assert previous < first <= last and (step > 0 or first == last and step == -1)
        for code in range(first, last + 1, abs(step)):
            target = code + offset
            assert 0 <= target <= 0x10ffff and not 0xd800 <= target <= 0xdfff
            count += 1
        previous = last
        lines.append(f'    (0x{first:x}, 0x{last:x}, {abs(step)}, {offset}),')
    lines.extend(['];', ''])
    counts[name] = count
output = Path(__file__).resolve().parent.parent / 'crates/rv-engine/src/substitute/case_data.rs'
text = '\n'.join(lines)
if args.check:
    assert output.read_text() == text, '生成済み変換表が固定ソースと異なります'
else:
    output.write_text(text)
print(counts)
