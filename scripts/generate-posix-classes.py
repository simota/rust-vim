#!/usr/bin/env python3
"""固定VimソースからPOSIX lower/upper/printの所属を生成する。"""
import argparse
import hashlib
from pathlib import Path
import re

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('source', type=Path, help='Vim 8.2.3995のsrcディレクトリ')
parser.add_argument('--check', action='store_true')
args = parser.parse_args()
source = (args.source / 'mbyte.c').read_text()
charset = (args.source / 'charset.c').read_text()
assert '// UTF-8: bytes 0xa0 - 0xff are printable (latin1)' in charset
assert 'return (utf_toupper(a) != a) || a == 0xdf;' in source
assert 'return (utf_tolower(a) != a);' in source

def conversions(name):
    body = re.search(r'static convertStruct ' + name + r'\[\]\s*=\s*\{(.*?)\};', source, re.S).group(1)
    result = set()
    for row in re.findall(r'\{([^{}]+)\}', body):
        first, last, step, offset = [int(n.strip(), 0) for n in row.split(',')]
        assert first <= last and (step > 0 or first == last and step == -1)
        assert offset != 0
        result.update(range(first, last + 1, abs(step)))
    assert result
    return result

lower = (conversions('toUpper') | {0xdf}) - {170, 186}
upper = conversions('toLower')
body = re.search(r'static struct interval nonprint\[\]\s*=\s*\{(.*?)\};', source, re.S).group(1)
nonprint = [(int(a, 0), int(b, 0)) for a, b in re.findall(r'\{\s*(0x[0-9a-f]+)\s*,\s*(0x[0-9a-f]+)\s*\}', body)]
assert len(nonprint) == 9
printable = set(range(0x20, 0x7f)) | set(range(0xa0, 0x110000))
for first, last in nonprint:
    printable.difference_update(range(first, last + 1))

def ranges(values):
    merged = []
    for value in sorted(values):
        assert 0 <= value <= 0x10ffff and not 0xd800 <= value <= 0xdfff
        if merged and value == merged[-1][1] + 1:
            merged[-1] = (merged[-1][0], value)
        else:
            merged.append((value, value))
    return merged

lines = ['// Generated from fixed Vim 8.2.3995 by scripts/generate-posix-classes.py.',
         '// mbyte.c SHA256: ' + hashlib.sha256((args.source / 'mbyte.c').read_bytes()).hexdigest(),
         '// charset.c SHA256: ' + hashlib.sha256((args.source / 'charset.c').read_bytes()).hexdigest(),
         '// Keep Native simple case conversion and default UTF-8 printability.', '']
for name, values in [('LOWER', lower), ('UPPER', upper), ('PRINT', printable)]:
    lines.append('const ' + name + ': &str = concat!(')
    chunk = ''
    for first, last in ranges(values):
        atom = r'\x{' + format(first, 'x') + '}'
        if last != first:
            atom += r'-\x{' + format(last, 'x') + '}'
        if len(chunk) + len(atom) > 82:
            lines.append('    r"' + chunk + '",')
            chunk = ''
        chunk += atom
    if chunk:
        lines.append('    r"' + chunk + '",')
    lines.extend([');', ''])
lines.append('const UPPER_RANGES: &[(u32, u32)] = &[')
for first, last in ranges(upper):
    lines.append(f'    (0x{first:x}, 0x{last:x}),')
lines.extend(['];', '', 'pub(super) fn is_upper(character: char) -> bool {',
              '    let code = character as u32;',
              '    let index = UPPER_RANGES.partition_point(|&(_, end)| end < code);',
              '    UPPER_RANGES', '        .get(index)', '        .is_some_and(|&(start, _)| start <= code)', '}', ''])
lines.extend(['pub(super) fn class(name: &str) -> Option<&\'static str> {', '    match name {',
              '        "lower" => Some(LOWER),', '        "upper" => Some(UPPER),',
              '        "print" => Some(PRINT),', '        _ => None,', '    }', '}', ''])
output = Path(__file__).resolve().parent.parent / 'crates/rv-regex/src/posix.rs'
generated = '\n'.join(lines)
if args.check:
    assert output.read_text() == generated, '生成済みPOSIXクラスが固定ソースと異なります'
else:
    output.write_text(generated)
print({name: {'members': len(values), 'ranges': len(ranges(values))} for name, values in [('lower', lower), ('upper', upper), ('print', printable)]})
