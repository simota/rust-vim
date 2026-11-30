use rv_engine::{Editor, Event, Key, MappingMode, Mode, RegisterName};
fn keys(editor: &mut Editor, text: &str) {
    for c in text.chars() {
        editor.handle(Event::Key(match c {
            '\x1b' => Key::Escape,
            c => Key::Char(c),
        }));
    }
}
#[test]
fn arrows_are_mapping_keys_distinct_from_motion_letters() {
    let mut e = Editor::with_text("abcdef".into());
    e.set_mapping(
        &[MappingMode::Normal],
        vec![Key::Char('h')],
        vec![Key::Char('x')],
        true,
    )
    .unwrap();
    keys(&mut e, "ll");
    e.handle(Event::Key(Key::Left));
    assert_eq!(e.cursor(), (0, 1));
    assert_eq!(e.buffer().text(), "abcdef");
    e.set_mapping(
        &[MappingMode::Normal],
        vec![Key::Left],
        vec![Key::Char('x')],
        false,
    )
    .unwrap();
    e.handle(Event::Key(Key::Left));
    assert_eq!(e.buffer().text(), "acdef");
}
#[test]
fn arrows_support_counts_operators_and_visual_selection() {
    let mut e = Editor::with_text("abcdef\nnext\nlast\n".into());
    keys(&mut e, "2");
    e.handle(Event::Key(Key::Right));
    assert_eq!(e.cursor(), (0, 2));
    keys(&mut e, "d");
    e.handle(Event::Key(Key::Left));
    assert_eq!(e.buffer().text(), "acdef\nnext\nlast\n");
    keys(&mut e, "v");
    e.handle(Event::Key(Key::Down));
    keys(&mut e, "d");
    assert_eq!(e.buffer().text(), "axt\nlast\n");
}
#[test]
fn insert_arrows_move_to_end_columns_and_preserve_the_desired_vertical_column() {
    let mut e = Editor::with_text("abcdef\nx\nlast\n".into());
    keys(&mut e, "A");
    for key in [Key::Down, Key::Down, Key::Up, Key::Up] {
        e.handle(Event::Key(key));
    }
    assert_eq!(e.cursor(), (0, 6));
    assert_eq!(e.mode(), Mode::Insert);
    e.handle(Event::Key(Key::Left));
    keys(&mut e, "Z\x1b");
    assert_eq!(e.buffer().text(), "abcdeZf\nx\nlast\n");
}
#[test]
fn insert_motion_breaks_undo_and_dot_only_when_it_moves() {
    for (tail, expected) in [("u", "Xabcdef"), ("uu", "abcdef"), (".", "XaYYbcdef")] {
        let mut e = Editor::with_text("abcdef".into());
        keys(&mut e, "iX");
        e.handle(Event::Key(Key::Right));
        keys(&mut e, "Y\x1b");
        keys(&mut e, tail);
        assert_eq!(e.buffer().text(), expected, "{tail}");
    }
    let mut e = Editor::with_text("abcdef".into());
    keys(&mut e, "3i");
    e.handle(Event::Key(Key::Left));
    keys(&mut e, "X\x1b");
    assert_eq!(e.buffer().text(), "XXXabcdef");
}
#[test]
fn macro_registers_keep_the_native_arrow_encoding_and_replay_it() {
    let mut e = Editor::with_text("abcdef".into());
    keys(&mut e, "qaiX");
    e.handle(Event::Key(Key::Right));
    keys(&mut e, "Y\x1bq");
    let a = e.register(RegisterName::new('a').unwrap()).unwrap();
    assert_eq!(a.text.to_bytes(), b"iX\x80krY\x1b");
    keys(&mut e, "@a");
    assert_eq!(e.buffer().text(), "XaXYYbcdef");
}
#[test]
fn command_line_arrows_edit_at_grapheme_boundaries() {
    let mut e = Editor::default();
    keys(&mut e, ":echo 'ac'");
    for _ in 0..2 {
        e.handle(Event::Key(Key::Left));
    }
    keys(&mut e, "b");
    assert_eq!(e.command_line(), Some("echo 'abc'"));
    assert_eq!(e.command_line_cursor_column(), 9);
    e.handle(Event::Key(Key::Right));
    assert_eq!(e.command_line_cursor_column(), 10);
    keys(&mut e, "\x1b:界e\u{301}X");
    e.handle(Event::Key(Key::Left));
    e.handle(Event::Key(Key::Backspace));
    assert_eq!(e.command_line(), Some("界X"));
    assert_eq!(e.command_line_cursor_column(), 3);
}

#[test]
fn insert_operation_end_stays_at_the_edit_but_last_insert_follows_the_moved_cursor() {
    let mut e = Editor::with_text("abcdef".into());
    keys(&mut e, "iX");
    e.handle(Event::Key(Key::Right));
    keys(&mut e, "\x1b");
    assert_eq!(e.buffer().mark(']').unwrap().byte, 1);
    assert_eq!(e.buffer().mark('^').unwrap().byte, 2);
    keys(&mut e, "`]x");
    assert_eq!(e.buffer().text(), "Xbcdef");
}

#[test]
fn a_meta_character_after_an_arrow_starts_a_new_undo_and_redo_segment() {
    let mut e = Editor::with_text("abcdef".into());
    keys(&mut e, "iX");
    e.handle(Event::Key(Key::Right));
    e.handle(Event::Key(Key::Alt('a')));
    keys(&mut e, "\x1bu");
    assert_eq!(e.buffer().text(), "Xabcdef");
    keys(&mut e, ".");
    assert_eq!(e.buffer().text(), "Xaábcdef");
    assert_eq!(e.message(), None);
}

#[test]
fn backspace_after_an_arrow_starts_a_new_insert_by_default() {
    for key in [Key::Char('\x08'), Key::Backspace] {
        let mut e = Editor::with_text("abcdef".into());
        keys(&mut e, "iX");
        e.handle(Event::Key(Key::Right));
        e.handle(Event::Key(key));
        keys(&mut e, "\x1b");
        assert_eq!(e.buffer().text(), "Xbcdef", "{key:?}");
        keys(&mut e, ".");
        assert_eq!(e.buffer().text(), "Xbcdef", "{key:?}");
    }
}

#[test]
fn rejected_backspace_after_an_arrow_keeps_the_previous_insert_for_dot() {
    for key in [Key::Char('\x08'), Key::Backspace] {
        let mut e = Editor::with_text("abcdef".into());
        e.set_option("backspace", rv_engine::OptionValue::Str("".into()))
            .unwrap();
        keys(&mut e, "iX");
        e.handle(Event::Key(Key::Right));
        e.handle(Event::Key(key));
        keys(&mut e, "\x1b");
        assert_eq!(e.buffer().text(), "Xabcdef", "{key:?}");
        keys(&mut e, ".");
        assert_eq!(e.buffer().text(), "XXabcdef", "{key:?}");
    }
}
