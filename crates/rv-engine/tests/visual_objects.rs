use rv_engine::{Editor, Event, Key, Mode, RegisterName};
fn keys(e: &mut Editor, text: &str) {
    for c in text.chars() {
        e.handle(Event::Key(if c == '\x1b' {
            Key::Escape
        } else {
            Key::Char(c)
        }));
    }
}
#[test]
fn visual_words_expand_the_existing_selection_by_subobjects() {
    for (input, expected) in [
        ("viwy", "abc"),
        ("vliwy", "abc"),
        ("vawiwy", "abc def"),
        ("viwiwy", "abc "),
        ("viw2awy", "abc def ghi"),
        ("v$iwy", "abc def ghi\n "),
    ] {
        let mut e =
            Editor::with_text("abc def ghi\n (one (two) three)\n\"hello world\" end".into());
        keys(&mut e, input);
        assert_eq!(e.mode(), Mode::Normal, "{input}");
        assert_eq!(
            e.register(RegisterName::new('0').unwrap())
                .unwrap()
                .text
                .as_str(),
            expected,
            "{input}"
        );
    }
}
#[test]
fn visual_parentheses_select_inner_or_around_without_entering_insert() {
    for (input, expected) in [("jvi(y", "one (two) three"), ("jva(y", "(one (two) three)")] {
        let mut e =
            Editor::with_text("abc def ghi\n (one (two) three)\n\"hello world\" end".into());
        keys(&mut e, input);
        assert_eq!(e.mode(), Mode::Normal);
        assert_eq!(
            e.register(RegisterName::new('0').unwrap())
                .unwrap()
                .text
                .as_str(),
            expected
        );
    }
}

#[test]
fn visual_quotes_expand_delimiters_and_existing_selections() {
    for (input, expected) in [
        ("vi\"y", "one two"),
        ("va\"y", "\"one two\" "),
        ("vi\"i\"y", "\"one two\""),
        ("va\"i\"y", "\"one two\" mid \"three"),
        ("vi\"a\"y", "\"one two\" "),
        ("vli\"y", "one two"),
        ("$vhi\"y", "three"),
    ] {
        let mut e = Editor::with_text("pre \"one two\" mid \"three\" tail".into());
        keys(&mut e, input);
        assert_eq!(e.mode(), Mode::Normal);
        assert_eq!(
            e.register(RegisterName::new('0').unwrap())
                .unwrap()
                .text
                .as_str(),
            expected,
            "{input}"
        );
    }
}

#[test]
fn unsupported_normal_commands_cannot_invalidate_a_visual_anchor() {
    let mut e = Editor::with_text("one".into());
    for c in "oA\x1bvuy\x1b".chars() {
        e.handle(Event::Key(if c == '\x1b' {
            Key::Escape
        } else {
            Key::Char(c)
        }));
        if let Some((anchor, cursor, _)) = e.visual_selection() {
            assert!(e.buffer().pos_to_byte(anchor).is_some(), "{c:?}");
            assert!(e.buffer().pos_to_byte(cursor).is_some(), "{c:?}");
        }
    }
}

#[test]
fn a_counted_word_object_keeps_the_first_expansion_when_the_next_one_fails() {
    for input in ["$v2iwy", "$v2awy"] {
        let mut e = Editor::with_text("one two three".into());
        keys(&mut e, input);
        assert_eq!(
            e.register(RegisterName::new('0').unwrap())
                .unwrap()
                .text
                .as_str(),
            "three"
        );
        assert_eq!(e.cursor(), (0, 8));
        assert_eq!(
            e.buffer().mark('<'),
            Some(rv_core::Pos { line: 0, byte: 8 })
        );
    }
}

#[test]
fn around_paren_reselection_searches_from_the_existing_opening_delimiter() {
    for input in ["va(a(y", "Va(a(y", "3lva(a(y"] {
        let mut e = Editor::with_text("x (a(b)c) y".into());
        keys(&mut e, input);
        assert_eq!(
            e.register(RegisterName::new('0').unwrap())
                .unwrap()
                .text
                .as_str(),
            "(b)",
            "{input}"
        );
    }
}

#[test]
fn an_inner_multiline_block_keeps_the_newline_before_closing_indent() {
    for (input, expected, register) in [
        ("vi(y", "(\n  a\n  )", '0'),
        ("vi(d", "(\n  )", '1'),
        ("vi(cX\x1b", "(\nX  )", '1'),
    ] {
        let mut e = Editor::with_text("(\n  a\n  )".into());
        keys(&mut e, input);
        assert_eq!(e.buffer().text(), expected, "{input}");
        assert_eq!(
            e.register(RegisterName::new(register).unwrap())
                .unwrap()
                .text
                .as_str(),
            "  a\n"
        );
    }
}

#[test]
fn repeated_quote_edits_measure_a_partial_grapheme_from_its_display_cell() {
    for (input, expected, deleted) in [("vi\"d.", "\"z", "\" "), ("vi\"cX\x1b.", "\"X z", "X\"")] {
        let mut e = Editor::with_text("\"\u{301}a\" z".into());
        keys(&mut e, input);
        assert_eq!(e.buffer().text(), expected, "{input}");
        assert_eq!(
            e.register(RegisterName::new('-').unwrap())
                .unwrap()
                .text
                .as_str(),
            deleted
        );
    }
}
