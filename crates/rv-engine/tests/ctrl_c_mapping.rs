use rv_engine::{Editor, Event, Key, MappingMode};
fn keys(editor: &mut Editor, text: &str) {
    for ch in text.chars() {
        editor.handle(Event::Key(if ch == '\r' {
            Key::Enter
        } else if ch == '\x1b' {
            Key::Escape
        } else {
            Key::Char(ch)
        }));
    }
}
#[test]
fn ctrl_c_mapping_is_applied_in_each_editing_mode() {
    for (mode, enter, rhs, expected) in [
        (MappingMode::Normal, "l", "x", "acdef\nnext"),
        (MappingMode::Insert, "iZ", "Q", "ZQabcdef\nnext"),
        (MappingMode::Visual, "vl", "d", "cdef\nnext"),
        (MappingMode::Operator, "d", "$", "\nnext"),
    ] {
        let mut editor = Editor::with_text("abcdef\nnext".into());
        editor
            .set_mapping(
                &[mode],
                vec![Key::Char('\x03')],
                rhs.chars().map(Key::Char).collect(),
                true,
            )
            .unwrap();
        keys(&mut editor, enter);
        keys(&mut editor, "\x03");
        assert_eq!(editor.buffer().text(), expected, "{mode:?}");
        assert!(!editor.normal_interrupt_hint_visible());
    }
}
#[test]
fn ctrl_c_can_begin_a_mapping_and_wait_across_a_continue_event() {
    let mut editor = Editor::with_text("abcdef\nnext".into());
    editor
        .set_mapping(
            &[MappingMode::Normal],
            vec![Key::Char('\x03'), Key::Char('x')],
            vec![Key::Char('d'), Key::Char('d')],
            true,
        )
        .unwrap();
    assert!(!editor.handle(Event::Key(Key::Char('\x03'))).is_empty());
    editor.handle(Event::ContinueInput);
    assert_eq!(editor.buffer().text(), "abcdef\nnext");
    keys(&mut editor, "x");
    assert_eq!(editor.buffer().text(), "next");
}
#[test]
fn mapped_ctrl_c_in_command_input_is_text_instead_of_a_cancellation() {
    let mut editor = Editor::default();
    editor
        .set_mapping(
            &[MappingMode::Command],
            vec![Key::Char('\x03')],
            vec![Key::Char('x')],
            true,
        )
        .unwrap();
    keys(&mut editor, ":foo\x03");
    assert_eq!(editor.command_line(), Some("foox"));
}

#[test]
fn physical_interrupt_policy_tracks_mode_local_unmap_and_pending_io() {
    use rv_engine::{MappingOptions, MappingScope};
    let mut editor = Editor::with_text("abc".into());
    editor
        .set_mapping(
            &[MappingMode::Insert],
            vec![Key::Char('\x03')],
            vec![Key::Char('Q')],
            true,
        )
        .unwrap();
    assert!(editor.physical_ctrl_c_interrupts());
    keys(&mut editor, "i");
    assert!(!editor.physical_ctrl_c_interrupts());
    keys(&mut editor, "\x1b");
    assert!(editor.physical_ctrl_c_interrupts());
    editor
        .set_mapping_with_options(
            &[MappingMode::Normal],
            vec![Key::Char('\x03')],
            vec![Key::Char('x')],
            MappingOptions {
                scope: MappingScope::Buffer,
                ..Default::default()
            },
        )
        .unwrap();
    assert!(!editor.physical_ctrl_c_interrupts());
    editor
        .remove_mapping_in_scope(
            MappingScope::Buffer,
            &[MappingMode::Normal],
            &[Key::Char('\x03')],
        )
        .unwrap();
    assert!(editor.physical_ctrl_c_interrupts());
    editor
        .set_mapping(
            &[MappingMode::Normal],
            vec![Key::Char('\x03')],
            vec![Key::Char('x')],
            true,
        )
        .unwrap();
    assert!(!editor.physical_ctrl_c_interrupts());
    assert!(!editor.open_file("pending".into()).is_empty());
    assert!(editor.physical_ctrl_c_interrupts());
    keys(&mut editor, "\x03");
    assert_eq!(editor.buffer().text(), "abc");
    assert!(!editor.normal_interrupt_hint_visible());
}

#[test]
fn a_failed_ctrl_c_mapping_prefix_keeps_the_following_typed_input() {
    use rv_engine::QueuedKey;
    let mut editor = Editor::with_text("abcdef\nnext".into());
    editor
        .set_mapping(
            &[MappingMode::Normal],
            vec![Key::Char('\x03'), Key::Char('x')],
            vec![Key::Char('d'), Key::Char('d')],
            true,
        )
        .unwrap();
    let effects = editor.handle(Event::Input(vec![
        QueuedKey::typed(Key::Char('\x03')),
        QueuedKey::typed(Key::Char('j')),
    ]));
    assert!(editor.normal_interrupt_hint_visible());
    assert!(effects.contains(&rv_engine::Effect::ContinueInput));
    editor.handle(Event::ContinueInput);
    assert_eq!(editor.cursor(), (1, 0));
    assert_eq!(editor.buffer().text(), "abcdef\nnext");
}

#[test]
fn a_mapped_line_deletion_clears_the_completed_ex_echo() {
    struct Noop;
    impl rv_engine::ExHandler for Noop {
        fn execute(&self, _: &mut Editor, command: &str) -> Result<Vec<rv_engine::Effect>, String> {
            assert_eq!(command, "noop");
            Ok(Vec::new())
        }
    }
    let mut editor =
        Editor::with_text("abcdef\nnext".into()).with_ex_handler(std::rc::Rc::new(Noop));
    editor
        .set_mapping(
            &[MappingMode::Normal],
            vec![Key::Char('\x03'), Key::Char('x')],
            vec![Key::Char('d'), Key::Char('d')],
            true,
        )
        .unwrap();
    keys(&mut editor, ":noop\r");
    assert!(editor.completed_command_line_echo().is_some());
    keys(&mut editor, "l\x03x");
    assert_eq!(editor.buffer().text(), "next");
    assert!(editor.completed_command_line_echo().is_none());
}
