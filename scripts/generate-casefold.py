#!/usr/bin/env python3
"""固定VimのfoldCaseからcasefoldと同値類を生成する。"""
import argparse
from collections import defaultdict
import hashlib
from pathlib import Path
import re

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('source', type=Path, help='Vim 8.2.3995のsrcディレクトリ')
parser.add_argument('--check', action='store_true')
args = parser.parse_args()
path = args.source / 'mbyte.c'
source = path.read_text()
body = re.search(r'static convertStruct foldCase\[\]\s*=\s*\{(.*?)\};', source, re.S).group(1)
folds = {}
for row in re.findall(r'\{([^{}]+)\}', body):
    first, last, step, offset = [int(n.strip(), 0) for n in row.split(',')]
    assert first <= last and (step > 0 or first == last and step == -1)
    for code in range(first, last + 1, abs(step)):
        assert code not in folds and offset != 0
        folds[code] = code + offset
assert all(folds.get(value, value) == value for value in folds.values())
classes = defaultdict(set)
for code, canonical in folds.items():
    classes[canonical].update([code, canonical])
lines = ['// Generated from fixed Vim 8.2.3995 by scripts/generate-casefold.py.',
         '// mbyte.c SHA256: ' + hashlib.sha256(path.read_bytes()).hexdigest(), '',
         'pub(super) const FOLDS: &[(u32, u32)] = &[']
for code, canonical in sorted(folds.items()):
    lines.append(f'    (0x{code:x}, 0x{canonical:x}),')
lines.extend(['];', '', 'pub(super) const CLASSES: &[(u32, &str)] = &['])
for canonical, members in sorted(classes.items()):
    encoded = ''.join(r'\u{' + format(code, 'x') + '}' for code in sorted(members))
    lines.append(f'    (0x{canonical:x}, "{encoded}"),')
lines.extend(['];', ''])
output = Path(__file__).resolve().parent.parent / 'crates/rv-regex/src/casefold_data.rs'
text = '\n'.join(lines)
if args.check:
    assert output.read_text() == text, '生成済みcasefoldが固定ソースと異なります'
else:
    output.write_text(text)
print({'folds': len(folds), 'classes': len(classes)})
