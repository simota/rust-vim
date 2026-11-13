#!/usr/bin/env python3
"""固定Vim 8.2.3995の文字幅とcursor失効の区間表を生成する。"""
import argparse,hashlib,re
from pathlib import Path
parser=argparse.ArgumentParser(description=__doc__)
parser.add_argument('source',type=Path)
parser.add_argument('--check',action='store_true')
args=parser.parse_args();path=args.source/'mbyte.c';source=path.read_text()
lines=['// Generated from fixed Vim 8.2.3995 by scripts/generate-ambiguous-width.py.', '// mbyte.c SHA256: '+hashlib.sha256(path.read_bytes()).hexdigest(), '']
counts={}
for original,name in [('ambiguous','AMBIGUOUS'),('emoji_all','EMOJI')]:
 body=re.search(r'static struct interval '+original+r'\[\]\s*=\s*\{(.*?)\};',source,re.S).group(1)
 ranges=[tuple(int(value,0) for value in row.split(',')) for row in re.findall(r'\{([^{}]+)\}',body)]
 assert ranges and all(a<=b for a,b in ranges) and all(b<c for (_,b),(c,_) in zip(ranges,ranges[1:]))
 lines += ['pub(super) const '+name+': &[(u32, u32)] = &[']
 lines += [f'    (0x{a:x}, 0x{b:x}),' for a,b in ranges]
 lines += ['];',''];counts[name]=len(ranges)
generated='\n'.join(lines);target=Path('crates/rv-engine/src/cells/ambiguous.rs')
if args.check:assert target.read_text()==generated,'ambiguous width table differs'
else:target.parent.mkdir(parents=True,exist_ok=True);target.write_text(generated)
print('native width/cursor intervals:',counts)
