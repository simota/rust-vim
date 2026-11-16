use rv_engine::{Editor, Event, Key, MappingMode, RegisterName};

fn input(editor: &mut Editor, text: &str) {
    for c in text.chars() {
        editor.handle(Event::Key(match c {
            '\r' => Key::Enter,
            '\x1b' => Key::Escape,
            c => Key::Char(c),
        }));
    }
}

#[test]
fn quoted_tab_survives_command_history_and_the_colon_register() {
    let mut editor = Editor::default();
    input(&mut editor, ":set\x16\tnu");
    assert_eq!(editor.command_line(), Some("set\tnu"));
    input(&mut editor, "\r:");
    assert_eq!(
        editor
            .register(RegisterName::new(':').unwrap())
            .unwrap()
            .text
            .as_str(),
        "set\tnu"
    );
    editor.handle(Event::Key(Key::Up));
    assert_eq!(editor.command_line(), Some("set\tnu"));
}

#[test]
fn quoting_bypasses_a_command_mapping_for_exactly_one_key() {
    let mut editor = Editor::default();
    editor
        .set_mapping(
            &[MappingMode::Command],
            vec![Key::Char('\t')],
            vec![Key::Char('X')],
            true,
        )
        .unwrap();
    input(&mut editor, ":a\x16\t\t");
    assert_eq!(editor.command_line(), Some("a\tX"));
}

#[test]
fn quoted_tab_inserts_at_the_cursor_and_interrupt_clears_the_quote() {
    let mut editor = Editor::default();
    input(&mut editor, ":ab");
    editor.handle(Event::Key(Key::Left));
    input(&mut editor, "\x16\t");
    assert_eq!(editor.command_line(), Some("a\tb"));
    assert_eq!(editor.command_line_cursor_column(), 4);
    input(&mut editor, "\x16");
    editor.handle(Event::Interrupt);
    input(&mut editor, ":x");
    input(&mut editor, "\r");
    assert!(editor.command_line().is_none());
}

#[test]
fn the_quote_marker_inserts_before_the_suffix_and_reserves_the_full_row() {
    let mut editor = Editor::default();
    input(&mut editor, ":ab");
    editor.handle(Event::Key(Key::Left));
    input(&mut editor, "\x16");
    let echo = editor.command_line_echo().unwrap();
    assert!(echo.cells.iter().any(|c| c.column == 2 && c.text == "^"));
    assert!(echo.cells.iter().any(|c| c.column == 3 && c.text == "b"));
    editor.handle(Event::Interrupt);
    editor.handle(Event::Resize { cols: 80, rows: 24 });
    input(&mut editor, &format!(":{}\x16", "x".repeat(78)));
    assert_eq!(editor.command_line_display_rows(), 2);
    assert_eq!(editor.command_line_echo().unwrap().cursor, Some(79));
}

#[test]
fn quoted_ctrl_c_is_a_character_while_an_interrupt_event_cancels_the_command() {
    let mut editor = Editor::default();
    input(&mut editor, ":a\x16");
    assert!(!editor.physical_ctrl_c_interrupts());
    input(&mut editor, "\x03");
    assert_eq!(editor.command_line(), Some("a\x03"));
    assert!(editor.physical_ctrl_c_interrupts());
    input(&mut editor, "\x16");
    editor.handle(Event::Interrupt);
    assert!(editor.command_line().is_none());
    assert!(editor.physical_ctrl_c_interrupts());
}

#[test]
fn legacy_numeric_characters_keep_the_quote_cell_when_the_terminal_ignores_them() {
    for (literal, bytes, expected) in [
        ("U00110000", b"\xf4\x90\x80\x80".as_slice(), "�"),
        ("U00200000", b"\xf8\x88\x80\x80\x80".as_slice(), "^"),
        ("U7fffffff", b"\xfd\xbf\xbf\xbf\xbf\xbf".as_slice(), "^"),
    ] {
        let mut editor = Editor::default();
        input(&mut editor, &format!("/\x16{literal}"));
        assert_eq!(editor.command_line_text().unwrap().to_bytes(), bytes);
        let echo = editor.command_line_echo().unwrap();
        assert_eq!(
            echo.cursor,
            Some(if literal == "U00110000" { 2 } else { 1 })
        );
        assert!(
            echo.cells
                .iter()
                .any(|cell| cell.column == 1 && cell.text == expected),
            "{literal}"
        );
        input(&mut editor, "X");
        let echo = editor.command_line_echo().unwrap();
        let column = if literal == "U00110000" { 2 } else { 1 };
        assert!(
            echo.cells
                .iter()
                .any(|cell| cell.column == column && cell.text == "X")
        );
        assert_eq!(
            echo.cursor,
            Some(column + 1),
            "{literal} {:?}",
            echo.cells
                .iter()
                .map(|cell| (cell.column, &cell.text, cell.native_codepoint))
                .collect::<Vec<_>>()
        );
        if column == 1 {
            assert!(!echo.cells.iter().any(|cell| cell.text == "^"));
        }
        assert_eq!(
            editor.command_line_text().unwrap().to_bytes(),
            [bytes, b"X"].concat()
        );
    }
}
