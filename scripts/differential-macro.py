#!/usr/bin/env python3
"""マクロの原打鍵記録・再生・停止をVimの全状態と照合する。"""
import subprocess
import sys
sys.dont_write_bytecode = True
from differential import compare


def cases():
    result = []
    for initial in ['', 'abcdef one two', 'abc\n  second\nlast', '日本語\nひらがな']:
        for name in ['a', '0', '"']:
            for body in ['x', '2x', 'llx', 'wdiw', 'ciwXY\x1b', '3iXY\x1b.',
                         'oX\x1b', 'O\x1b', 'iX\rY\x7fZ\x1b', 'yy', 'i\x1b']:
                for suffix in ['', '@' + name, '2@' + name, '@' + name + '@@']:
                    result.append((initial, 'q' + name + body + 'q' + suffix + '\x1b', None))
    result += [(initial, prefix + '@a', [['a', motion + 'iQ\x1b', 'v']])
               for initial in ['abc', 'abc def', 'abc\nx']
               for prefix, motion in [('', key) for key in ['h', 'l', '9l', 'k', '9j', '$', '2$',
                     '0', '^', 'gg', 'G', 'w', '9w', 'b', 'e', '9e', '\x1b']]
                   + [('$', key) for key in ['l', 'w', 'e', 'b', '9b']]]
    result += [(initial, prefix + '3@aiT\x1b', [['a', body, kind]])
               for initial in ['', 'abcdef', 'abc\n  second\nlast', '日本語\nひらがな']
               for prefix in ['', '$']
               for body in ['xx', 'iQ\x1b', 'lix\x1b', '0x\n', 'qaiQ\x1b', 'ix\u0080kbY\rZ\x1b']
               for kind in ['v', 'V', '\x162']]
    result += [(initial, prefix + '@aiT\x1b', [['a', motion + '@a', 'v']])
               for initial in ['', 'abcdef', 'abc\n  second\nlast', '日本語\nひらがな']
               for prefix in ['', 'G$']
               for motion in ['h', 'l', 'j', 'k', 'w', 'b', 'e']]
    result += [('abcdef', 'qA' + body + 'q@a\x1b', [['a', text, kind]])
               for text, kind in [('hl', 'v'), ('j\nl\n', 'V'), ('j\nl', '\x162')]
               for body in ['x', '', 'iQ\x1b']]
    result += [('abcdef', keys, None) for keys in ['qaxq@a@@', 'qaxqql@aq', 'qaxq@aqb@aq',
               'qaq@a', 'q9xq@9', 'qaxqqbiq\x1bq@b', 'qaxqqb@aq@b', 'qaxq2@au',
               'qaxq@a.u', 'q"xq@"\x1b', 'qa2xq@A', 'qaix\x7fY\rZ\x1bq@a',
               'iix\x1b@.\x1b', ':foo\r@:', '@%', '@#', '@@', 'qa\x1bq@a']]
    result += [('abcdef', keys, [['a', 'x', 'v'], ['0', 'x', 'v'], ['/', 'll', 'v']])
               for keys in ['@a@%@@', '@a@#@@', '@/@@', '@_@@', '@a@z@@',
                            '@a"ap', 'qAxq@A@@', 'q"xq@0']]
    result += [('abc\n  def', 'qa' + body + 'q@a\x1b', None)
               for body in ['ix\x7fY\x1b', 'ix\x08Y\x1b', 'i\u0080kb\x1b',
                            'i\u0800\u2000\U00010000\x1b', 'i\u009b\x1b']]
    result += [('abc\ndef', keys, None) for keys in ['q1ix\x7fY\x1bqdd@2',
               'qaix\x7fY\x1bqqAix\x7fZ\x1bq@a', 'qaix\x7fY\x1bq"Ayy@a\x1b',
               'qa2q@a', 'q+xiT\x1b', 'qaiX\x1bdqq', 'qaiX\x1bq"ap']]
    result += [(initial, '@a', [['a', body, 'v']])
               for initial in ['', 'abc']
               for body in ['piQ\x1b', '".piQ\x1b', '"_piQ\x1b', 'xiQ\x1b']]
    result += [('abc', '@a', [['a', body, kind]])
               for body in [':foo\n', ':foo\r', ':fooQ\n:bar\r', ':\nix\x1b', ':foo\nix\x1b']
               for kind in ['v', 'V', '\x162']]
    result += [('abc', prefix + '@a' + tail, [['a', body, 'v']])
               for prefix in ['', ':previous\r']
               for body, tail in [(':foo\n', ''), (':foo', '\r'), (':fooQ\n', ''), (':\n', 'iQ\x1b')]]
    result += [(initial, keys, None)
               for initial in ['', 'abc', '日本語\n次行']
               for keys in ['3iXY\x03.', '3oX\x03', 'qaiXY\x03q@a',
                            'qa\x03q@a', 'qa:foo\x03q@a']]
    result += [(initial, '@a\x03', [['a', '@a', 'v']])
               for initial in ['', 'abc', '日本語\n次行']]
    result += [('abc', keys, [['a', body, 'v']])
               for keys, body in [('1000@a', 'iQ\x1b'),
                                  ('1000000000@a\x03', 'x'),
                                  ('@a', '3iXY\x03iQ\x1b')]]
    result += [('abc', keys, None) for keys in ['qaix\x7fY\x1bq"ap', 'qaix\x7fY\x1bq"apyy@0\x1b']]
    # Insertやカウント待ちで終わる合法マクロも、状態採取前の打鍵で閉じる。
    return [(initial, keys + "\x1b", registers) for initial, keys, registers in result]


if __name__ == '__main__':
    version = subprocess.check_output(['vim', '--version'], text=True).splitlines()[0]
    assert version.startswith('VIM - Vi IMproved 8.2 '), version
    fixtures = cases()
    for initial, keys, registers in fixtures:
        marks = [['a', 0, 0], ['b', len(initial.split('\n')) - 1, 0]]
        compare(initial, keys, initial_registers=registers, initial_marks=marks, observed_registers='.:/')
    print(f'macro differential: {len(fixtures)} complete editor states matched Vim 8.2 (raw recording, replay, counts, append, recursive failure and typed tails)')
