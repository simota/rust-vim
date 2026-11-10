use rv_engine::{Editor, Event, Key, MappingMode, Mode};
fn input(e: &mut Editor, text: &str) {
    for c in text.chars() {
        e.handle(Event::Key(match c {
            '\x1b' => Key::Escape,
            c => Key::Char(c),
        }));
    }
}
#[test]
fn os_interrupt_bypasses_ctrl_c_mappings_and_preserves_applied_edits() {
    for (mode, prefix, replacement, expected) in [
        (MappingMode::Normal, "l", "x", "abcdef\nnext"),
        (MappingMode::Insert, "iZ", "Q", "Zabcdef\nnext"),
        (MappingMode::Command, ":discarded", "Q", "abcdef\nnext"),
        (MappingMode::Visual, "lv", "x", "abcdef\nnext"),
    ] {
        let mut e = Editor::with_text("abcdef\nnext".into());
        e.set_mapping(
            &[mode],
            vec![Key::Char('\x03')],
            replacement.chars().map(Key::Char).collect(),
            true,
        )
        .unwrap();
        input(&mut e, prefix);
        e.handle(Event::Interrupt);
        assert_eq!(e.mode(), Mode::Normal, "{mode:?}");
        assert!(e.command_line().is_none(), "{mode:?}");
        assert_eq!(e.buffer().text(), expected, "{mode:?}");
        assert_eq!(e.queued_keys().count(), 0);
        if mode == MappingMode::Command {
            input(&mut e, ":");
            e.handle(Event::Key(Key::Up));
            assert_eq!(e.command_line(), Some("discarded"));
        }
    }
}

#[test]
fn os_interrupt_cancels_a_running_counted_macro_without_the_idle_exit_hint() {
    let mut e = Editor::with_text("abcdef\nnext".into());
    e.set_register(
        rv_engine::RegisterName::new('a').unwrap(),
        rv_engine::Register {
            text: "l".into(),
            kind: rv_engine::RegisterKind::Charwise,
        },
    );
    input(&mut e, "2147483647@a");
    assert!(e.queued_keys().next().is_some());
    e.handle(Event::Interrupt);
    assert_eq!(e.mode(), Mode::Normal);
    assert_eq!(e.queued_keys().count(), 0);
    assert_eq!(e.buffer().text(), "abcdef\nnext");
    assert_eq!(e.message(), None);
    e.handle(Event::Key(Key::Char('\x03')));
    assert!(e.normal_interrupt_hint_visible());
}
