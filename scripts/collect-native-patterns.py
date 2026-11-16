#!/usr/bin/env python3
"""原byte patternのNative字句規則を採取し、Rust用fixtureの内容を再検証する。"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

parser = argparse.ArgumentParser()
parser.add_argument('--record', action='store_true')
arguments = parser.parse_args()
reference = Path(os.environ.get('RV_COMPLETION_VIM') or shutil.which('vim')).resolve()
version = subprocess.check_output([str(reference), '--version'], text=True)
assert version.startswith('VIM - Vi IMproved 8.2 ') and 'Big version without GUI' in version
reference_sha = hashlib.sha256(reference.read_bytes()).hexdigest()
fixture = Path('crates/rv-regex/tests/fixtures/native_pattern_lexing.rs')
output = Path(os.environ.get('RV_NATIVE_PATTERN_OBSERVATIONS', 'target/native-pattern-lexing.json'))
output.parent.mkdir(parents=True, exist_ok=True)
domains = [('raw-ff', b'\xff', b'\xc3\xbf'),
           ('overlong-star', b'\xc0\xaa', b'*'),
           ('surrogate', b'\xed\xa0\x80', b'\xed\xa0\x80'),
           ('above-unicode', b'\xf4\x90\x80\x80', b'\xf4\x90\x80\x80'),
           ('five-byte', b'\xf8\x88\x80\x80\x80', b'\xf8\x88\x80\x80\x80'),
           ('six-byte', b'\xfd\xbf\xbf\xbf\xbf\xbf', b'\xfd\xbf\xbf\xbf\xbf\xbf')]
cases = []
for name, raw, unit in domains:
    for form, pattern in [('literal', raw), ('quoted', b'\\' + raw), ('class', b'[' + raw + b']')]:
        cases.append((name + '-' + form, pattern, unit * 2))
for name, first, middle, last, outside in [
    ('surrogate', b'\xed\xa0\x80', b'\xed\xa0\x81', b'\xed\xa0\x82', b'\xed\xa0\x83'),
    ('above-unicode', b'\xf4\x90\x80\x80', b'\xf4\x90\x80\x81',
     b'\xf4\x90\x80\x82', b'\xf4\x90\x80\x83'),
]:
    cases += [(name + '-exact-miss', first, middle),
              (name + '-range-hit', b'[' + first + b'-' + last + b']', middle),
              (name + '-range-miss', b'[' + first + b'-' + last + b']', outside),
              (name + '-negated-miss', b'[^' + first + b']', first),
              (name + '-negated-hit', b'[^' + first + b']', middle)]
cases += [('raw-ff-combining', b'\xff', b'\xc3\xbf\xcc\x81'),
          ('unicode-ff-combining', b'\xc3\xbf', b'\xc3\xbf\xcc\x81'),
          ('surrogate-combining-miss', b'\xed\xa0\x80', b'\xed\xa0\x80\xcc\x81'),
          ('surrogate-combining-hit', b'\xed\xa0\x80\xcc\x81', b'\xed\xa0\x80\xcc\x81')]
assert len(cases) == 32
rows = []
for name, pattern, text in cases:
    with tempfile.TemporaryDirectory(prefix='rust-vim-native-pattern-') as temporary:
        root = Path(temporary)
        script = (b"set encoding=utf-8\nlet text='" + text + b"'\nlet pattern='" + pattern
                  + b"'\ntry\nlet m=matchstrpos(text,pattern)\n"
                  b"let result={'start':m[1],'end':m[2],'bytes':map(range(strlen(m[0])),"
                  b"'char2nr(strpart(m[0],v:val,1))')}\ncatch\n"
                  b"let result={'error':v:exception}\nendtry\n"
                  b"call writefile([json_encode(result)],'state')\nqa!\n")
        (root / 'probe').write_bytes(script)
        result = subprocess.run([str(reference), '-Nu', 'NONE', '-N', '-n', '-i', 'NONE',
                                 '-es', '-S', 'probe'], cwd=root, capture_output=True, timeout=10)
        assert result.returncode == 0, (name, result.stderr)
        native = json.loads((root / 'state').read_text())
        assert 'error' not in native, (name, native)
        assert (native['start'], native['end']) == (-1, -1) or (
            0 <= native['start'] <= native['end'] <= len(text))
        assert bytes(native['bytes']) == (b'' if native['start'] < 0 else text[native['start']:native['end']])
        rows.append({'name': name, 'pattern': list(pattern), 'text': list(text), 'native': native,
                     'script': list(script)})
        output.write_text(json.dumps({'reference_sha': reference_sha, 'version': version, 'rows': rows}))
        print(name, native['start'], native['end'], flush=True)
rendered = '&[\n'
for row in rows:
    native = row['native']
    found = 'None' if native['start'] < 0 else 'Some((' + str(native['start']) + ', ' + str(native['end']) + '))'
    rendered += '(' + json.dumps(row['name']) + ', &' + str(row['pattern']) + ', &' + str(row['text']) + ', ' + found + '),\n'
rendered += ']\n'
if arguments.record:
    assert not fixture.exists(), 'refuse to overwrite an existing corpus'
    fixture.write_text(rendered)
else:
    assert fixture.read_text() == rendered, 'Native corpus changed'
assert hashlib.sha256(reference.read_bytes()).hexdigest() == reference_sha
