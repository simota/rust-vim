use rv_engine::{Editor, Event, Key};

#[test]
fn control_d_reaches_the_end_of_a_short_buffer_without_changing_text() {
    let mut editor = Editor::with_text("abcdef\nnext\nlast\nend".into());
    editor.handle(Event::Key(Key::Char('\x04')));
    // Fixed Native's Normal Ctrl-D on the same four-line file lands on line 4.
    assert_eq!(editor.cursor(), (3, 0));
    assert_eq!(editor.buffer().text(), "abcdef\nnext\nlast\nend");
}

#[test]
fn control_d_at_eof_stops_the_remaining_macro() {
    use rv_engine::{QueuedKey, Register, RegisterKind, RegisterName};
    let mut editor = Editor::with_text("abcdef".into());
    editor.set_register(
        RegisterName::new('a').unwrap(),
        Register {
            text: "\x04x".into(),
            kind: RegisterKind::Charwise,
        },
    );
    editor.handle(Event::Input(
        "@a".chars()
            .map(|c| QueuedKey::typed(Key::Char(c)))
            .collect(),
    ));
    assert_eq!(editor.buffer().text(), "abcdef");
}
