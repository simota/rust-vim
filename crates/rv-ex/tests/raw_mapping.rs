use rv_core::ByteText;
use rv_engine::{Editor, Event, Key};
use std::rc::Rc;

fn map(editor: &mut Editor, prefix: &[u8], value: &[u8], suffix: &[u8]) {
    editor.execute_ex_text(&ByteText::from_bytes(&[prefix, value, suffix].concat()));
}

#[test]
fn raw_mapping_rhs_can_match_a_raw_lhs_before_character_decoding() {
    for (raw, decoded) in [
        (&b"\xff"[..], &b"\xc3\xbf"[..]),
        (b"\xc0\xaf", b"/"),
        (b"\xed\xa0\x80", b"\xed\xa0\x80"),
        (b"\xf4\x90\x80\x80", b"\xf4\x90\x80\x80"),
    ] {
        let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
        map(&mut editor, b"imap Q ", raw, b"");
        map(&mut editor, b"inoremap ", raw, b" Z");
        map(&mut editor, b"inoremap W ", raw, b"");

        for key in [Key::Char('i'), Key::Char('Q'), Key::Char('W'), Key::Escape] {
            editor.handle(Event::Key(key));
        }
        assert_eq!(
            editor.buffer().snapshot().byte_text().to_bytes(),
            [&b"Z"[..], decoded].concat()
        );

        map(&mut editor, b"iunmap ", raw, b"");
        for key in [Key::Char('A'), Key::Char('Q'), Key::Escape] {
            editor.handle(Event::Key(key));
        }
        assert_eq!(
            editor.buffer().snapshot().byte_text().to_bytes(),
            [&b"Z"[..], decoded, decoded].concat()
        );
    }
}

#[test]
fn mapping_key_names_use_the_two_original_termcode_bytes() {
    for name in [[0xff, b'a'], [b'a', 0xff], [0xc3, 0xbf], [0xff, 0x80]] {
        let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
        map(&mut editor, b"set t_", &name, b"=CODE");
        map(&mut editor, b"inoremap <t_", &name, b"> Z");
        let key = Key::from_terminal_code(name, 0);
        for c in ['q', 'a'] {
            editor.handle(Event::Key(Key::Char(c)));
        }
        editor.handle(Event::Key(Key::Char('i')));
        editor.handle(Event::TerminalInput {
            raw: "CODE".chars().map(Key::Char).collect(),
            key,
        });
        editor.handle(Event::Key(Key::Escape));
        for c in ['q', '@', 'a'] {
            editor.handle(Event::Key(Key::Char(c)));
        }
        assert_eq!(editor.buffer().text(), "ZZ", "{name:02x?}");
    }
}
