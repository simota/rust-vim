use rv_engine::{Editor, Event, Key, OptionValue};
fn input(e: &mut Editor, s: &str) {
    for c in s.chars() {
        e.handle(Event::Key(match c {
            '\r' => Key::Enter,
            '\x1b' => Key::Escape,
            c => Key::Char(c),
        }));
    }
}
fn press(e: &mut Editor, key: Key) {
    e.handle(Event::Key(key));
}
fn seed(e: &mut Editor) {
    input(
        e,
        ":set noro\r:set report=1\r:set report=2\r:set report=1\r",
    );
}
#[test]
fn duplicate_commands_move_to_the_newest_entry_and_prefix_navigation_has_bounds() {
    let mut e = Editor::default();
    seed(&mut e);
    input(&mut e, ":set re");
    for (key, want) in [
        (Key::Up, "set report=1"),
        (Key::Up, "set report=2"),
        (Key::Up, "set report=2"),
        (Key::Down, "set report=1"),
        (Key::Down, "set re"),
    ] {
        press(&mut e, key);
        assert_eq!(e.command_line(), Some(want));
    }
}
#[test]
fn navigating_back_to_the_draft_restores_only_the_prefix_before_the_cursor() {
    let mut e = Editor::default();
    seed(&mut e);
    input(&mut e, ":set reXYZ");
    for _ in 0..3 {
        press(&mut e, Key::Left);
    }
    press(&mut e, Key::Up);
    assert_eq!(e.command_line(), Some("set report=1"));
    press(&mut e, Key::Down);
    assert_eq!(e.command_line(), Some("set re"));
    assert_eq!(e.command_line_cursor_column(), 7);
}
#[test]
fn cancelled_command_lines_are_available_in_history() {
    for cancel in [Key::Escape, Key::Char('\x03')] {
        let mut e = Editor::default();
        input(&mut e, ":discarded");
        press(&mut e, cancel);
        input(&mut e, ":");
        press(&mut e, Key::Up);
        assert_eq!(e.command_line(), Some("discarded"), "{cancel:?}");
    }
}
#[test]
fn history_capacity_resizes_lazily_at_the_next_command_line_and_zero_discards_entries() {
    let mut e = Editor::default();
    assert_eq!(e.option("hi"), Some(&OptionValue::Int(50)));
    seed(&mut e);
    e.set_option("hi", OptionValue::Int(2)).unwrap();
    input(&mut e, ":");
    for _ in 0..3 {
        press(&mut e, Key::Up);
    }
    assert_eq!(e.command_line(), Some("set report=2"));
    input(&mut e, "\x1b");
    e.set_option("history", OptionValue::Int(0)).unwrap();
    input(&mut e, ":");
    press(&mut e, Key::Up);
    assert_eq!(e.command_line(), Some(""));
    input(&mut e, "\x1b");
    e.set_option("history", OptionValue::Int(50)).unwrap();
    input(&mut e, ":");
    press(&mut e, Key::Up);
    assert_eq!(e.command_line(), Some(""));
}
#[test]
fn history_capacity_clamps_invalid_values_without_accepting_them() {
    let mut e = Editor::default();
    assert!(e.set_option("hi", OptionValue::Int(-1)).is_err());
    assert_eq!(e.option("history"), Some(&OptionValue::Int(0)));
    assert!(e.set_option("hi", OptionValue::Int(10001)).is_err());
    assert_eq!(e.option("history"), Some(&OptionValue::Int(10000)));
}
#[test]
fn recalled_searches_convert_delimiters_and_keep_escaped_characters() {
    for (old, want) in [
        ("foo/bar", "foo?bar"),
        ("foo?bar", "foo\\?bar"),
        ("foo\\/bar", "foo\\/bar"),
        ("foo\\?bar", "foo\\?bar"),
    ] {
        let mut e = Editor::default();
        input(&mut e, &format!("/{old}\x1b?"));
        press(&mut e, Key::Up);
        assert_eq!(e.command_line(), Some(want));
        press(&mut e, Key::Down);
        assert_eq!(e.command_line(), Some(""));
    }
}

fn mapping(e: &mut Editor, rhs: &str) {
    e.set_mapping(
        &[rv_engine::MappingMode::Normal],
        vec![Key::Char('Q')],
        rhs.chars()
            .map(|c| if c == '\r' { Key::Enter } else { Key::Char(c) })
            .collect(),
        false,
    )
    .unwrap();
}
#[test]
fn generated_ex_commands_do_not_enter_the_typed_command_history() {
    let mut e = Editor::default();
    input(&mut e, ":prior\r");
    mapping(&mut e, ":generated\r");
    input(&mut e, "Q:");
    press(&mut e, Key::Up);
    assert_eq!(e.command_line(), Some("prior"));
}
#[test]
fn only_the_last_new_search_in_one_mapping_is_kept() {
    let mut e = Editor::with_text("abc next prior".into());
    input(&mut e, "/prior\x1b");
    mapping(&mut e, "/abc\r/next\r");
    input(&mut e, "Q/");
    press(&mut e, Key::Up);
    assert_eq!(e.command_line(), Some("next"));
    press(&mut e, Key::Up);
    assert_eq!(e.command_line(), Some("prior"));
}
#[test]
fn moving_an_existing_search_in_a_mapping_does_not_make_it_an_overwritable_new_entry() {
    let mut e = Editor::with_text("abc next last".into());
    input(&mut e, "/abc\x1b/next\x1b");
    mapping(&mut e, "/abc\r/last\r");
    input(&mut e, "Q/");
    for want in ["last", "abc", "next"] {
        press(&mut e, Key::Up);
        assert_eq!(e.command_line(), Some(want));
    }
}

#[test]
fn completed_wrapped_searches_report_the_direction_on_the_text_cursor() {
    for (query, message) in [
        ("/abc\r", "search hit BOTTOM, continuing at TOP"),
        ("?next\r", "search hit TOP, continuing at BOTTOM"),
    ] {
        let mut e = Editor::with_text("abc\nnext".into());
        input(&mut e, query);
        assert_eq!(e.message(), Some(message));
        assert!(e.message_keeps_text_cursor());
    }
}

#[test]
fn history_boundaries_flush_generated_tail_but_retain_typed_tail_and_disabled_history() {
    for (capacity, seed, want) in [(50, true, "entry!"), (50, false, "!"), (0, false, "Z!")] {
        let mut e = Editor::default();
        e.set_option("history", OptionValue::Int(capacity)).unwrap();
        if seed {
            input(&mut e, ":entry\r");
        }
        e.set_mapping(
            &[rv_engine::MappingMode::Command],
            vec![Key::Char('Q')],
            vec![Key::Up, Key::Up, Key::Char('Z')],
            false,
        )
        .unwrap();
        e.handle(Event::Input(
            ":Q!"
                .chars()
                .map(|c| rv_engine::QueuedKey::typed(Key::Char(c)))
                .collect(),
        ));
        assert_eq!(e.command_line(), Some(want), "{capacity}/{seed}");
    }
}
