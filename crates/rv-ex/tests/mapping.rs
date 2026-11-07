use rv_engine::{Editor, Effect, Event, Key, QueuedKey};
use std::rc::Rc;
fn editor(text: &str) -> Editor {
    Editor::with_text(text.into()).with_ex_handler(Rc::new(rv_ex::Executor))
}
fn input(e: &mut Editor, keys: &str) {
    let keys = keys
        .chars()
        .map(|c| {
            QueuedKey::typed(match c {
                '\r' => Key::Enter,
                '\x1b' => Key::Escape,
                _ => Key::Char(c),
            })
        })
        .collect();
    let mut effects = e.handle(Event::Input(keys));
    while effects.contains(&Effect::ContinueInput) {
        effects = e.handle(Event::ContinueInput);
    }
}
#[test]
fn normal_multikey_mapping_expands_before_the_command_parser() {
    let mut e = editor("abcdef");
    input(&mut e, ":nmap Qq 2x\rQq");
    assert_eq!(e.buffer().text(), "cdef");
}
#[test]
fn recursive_and_nonrecursive_definitions_choose_whether_to_remap_rhs() {
    for (command, expected) in [("nmap", "bcdef"), ("nnoremap", "abcdef")] {
        let mut e = editor("abcdef");
        input(&mut e, &format!(":nmap l x\r:{command} Q l\rQ"));
        assert_eq!(e.buffer().text(), expected, "{command}");
    }
}
#[test]
fn insert_operator_and_command_mappings_use_separate_tries() {
    let mut e = editor("one two");
    input(&mut e, ":nmap Q x\r:imap Q Z\riQ\x1b");
    assert_eq!(e.buffer().text(), "Zone two");
    let mut e = editor("one two");
    input(&mut e, ":omap w e\rdw");
    assert_eq!(e.buffer().text(), " two");
    let mut e = editor("x y");
    input(&mut e, ":cmap Q x\r:s/Q/Z/\r");
    assert_eq!(e.buffer().text(), "Z y");
}
#[test]
fn mapped_rhs_shares_undo_and_macro_records_original_lhs() {
    let mut e = editor("abcdef");
    input(&mut e, ":nmap Q xx\rqaQq");
    assert_eq!(e.buffer().text(), "cdef");
    assert_eq!(
        e.register(rv_engine::RegisterName::new('a').unwrap())
            .unwrap()
            .text
            .as_str(),
        "Q"
    );
    input(&mut e, "u");
    assert_eq!(e.buffer().text(), "abcdef");
    input(&mut e, "@a");
    assert_eq!(e.buffer().text(), "cdef");
}
#[test]
fn remap_attributes_and_confirmation_bypass_are_preserved() {
    let mut e = editor("abcdef");
    input(&mut e, ":nmap Q x\r:normal! Q\r");
    assert_eq!(e.buffer().text(), "abcdef");
    input(&mut e, ":normal Q\r");
    assert_eq!(e.buffer().text(), "bcdef");
    let mut e = editor("xx");
    input(&mut e, ":nmap y n\r:s/x/Z/gc\ryq");
    assert_eq!(e.buffer().text(), "Zx");
}

#[test]
fn generic_visual_mapping_can_use_the_native_x_delete_alias() {
    let mut e = editor("one two\nthree");
    input(&mut e, ":map a x | nmap a l\rva");
    assert_eq!(e.buffer().text(), "ne two\nthree");
    assert_eq!(e.cursor(), (0, 1));
}

#[test]
fn mapped_record_stop_excludes_the_triggering_lhs_only_for_the_first_rhs_key() {
    for (lhs, rhs, typed, recorded) in [
        ("Q", "q", "qaxQ", "x"),
        ("QQ", "q", "qaxQQ", "x"),
        ("Q", "xq", "qaxQ", "xQ"),
        ("λ", "q", "qaxλ", "x"),
    ] {
        let mut e = editor("lone x two\nthree");
        input(&mut e, &format!(":nmap {lhs} {rhs}\r{typed}"));
        assert_eq!(
            e.register(rv_engine::RegisterName::new('a').unwrap())
                .unwrap()
                .text
                .as_str(),
            recorded,
            "{lhs} -> {rhs}"
        );
    }
}

#[test]
fn record_stop_removes_all_lhs_input_consumed_before_the_first_returned_key() {
    for (setup, typed, recorded) in [
        ("nmap Q <Nop>", "qaQq", ""),
        ("nmap Q <Nop>|nmap S q", "qaxQS", "x"),
        ("nmap Q W|nmap Wx q", "qaxQx", "x"),
    ] {
        let mut e = editor("lone x two\nthree");
        input(&mut e, &format!(":{setup}\r{typed}"));
        assert_eq!(
            e.register(rv_engine::RegisterName::new('a').unwrap())
                .unwrap()
                .text
                .as_str(),
            recorded,
            "{setup}"
        );
    }
}
#[test]
fn maxmapdepth_rejects_a_chain_when_it_reaches_the_configured_limit() {
    for (maximum, chain, expected) in [
        (1, "nmap l x", "lone x two"),
        (2, "nmap l x", "one x two"),
        (2, "nmap l Q|nmap Q x", "lone x two"),
    ] {
        let mut e = editor("lone x two");
        input(&mut e, &format!(":set mmd={maximum}\r:{chain}\rl"));
        assert_eq!(e.buffer().text(), expected, "{maximum}: {chain}");
    }
}

#[test]
fn recursive_mapping_failure_keeps_the_pending_operator_for_the_next_key() {
    let mut e = editor("lone x two\nthree");
    input(&mut e, ":set mmd=5|omap Q W|omap W Q\rdQx");
    assert_eq!(e.buffer().text(), "lone x two\nthree");
}

#[test]
fn escape_cancels_a_visual_text_object_argument_and_keeps_the_selection() {
    let mut e = editor("lone x two\nthree");
    input(&mut e, ":xmap Q i<Esc>|nmap l x\rvQl");
    assert_eq!(e.buffer().text(), "lone x two\nthree");
    assert_eq!(e.cursor(), (0, 1));
    assert!(matches!(e.mode(), rv_engine::Mode::Visual { .. }));
}

#[test]
fn visual_ex_normal_uses_the_selection_range_before_resolving_mappings() {
    let mut e = editor("lone x two\nthree");
    input(&mut e, ":set mmd=5|nmap Q W|nmap W Q\rvll:normal Q\rd");
    assert_eq!(e.buffer().text(), "lone x two\nthree");
    assert_eq!(e.mode(), rv_engine::Mode::Normal);
}

#[test]
fn unsimplified_control_digits_do_not_alias_ascii_control_bytes() {
    let mut e = editor("lone x two\nthree");
    input(&mut e, ":nmap <C-8> x\r\x18");
    assert_eq!(e.buffer().text(), "lone x two\nthree");
    assert_eq!(
        e.mapping_definitions(rv_engine::MappingMode::Normal).len(),
        1
    );
}

#[test]
fn meta_mapping_has_separate_physical_and_simplified_aliases() {
    for key in [Key::Alt('a'), Key::Char('á')] {
        let mut e = editor("lone x two\nthree");
        input(&mut e, ":nmap <M-a> x\r");
        e.handle(Event::Key(key));
        assert_eq!(e.buffer().text(), "one x two\nthree", "{key:?}");
    }
    let mut e = editor("lone x two\nthree");
    input(&mut e, ":imap Q <M-a>\riQ\x1b");
    assert_eq!(e.buffer().text(), "álone x two\nthree");
}

#[test]
fn ex_timeout_options_control_mapping_and_terminal_timer_effects() {
    use std::time::Duration;
    let mut e = editor("abcdef");
    input(&mut e, ":set tm=80 ttm=20|nmap QQ x\r");
    let effects = e.handle(Event::Key(Key::Char('Q')));
    assert!(effects.iter().any(|effect| matches!(effect, Effect::SetTimer { after, .. } if *after == Duration::from_millis(80))), "{effects:?}");
    e.handle(Event::Key(Key::Char('\x03')));
    let effects = e.handle(Event::TerminalKey(Key::Escape));
    assert!(effects.iter().any(|effect| matches!(effect, Effect::SetTimer { after, .. } if *after == Duration::from_millis(20))), "{effects:?}");
}

#[test]
fn insert_uses_the_character_of_unsimplified_modifier_rhs_keys() {
    for (rhs, expected) in [
        ("<C-8>", "8"),
        ("<C-Space>", " "),
        ("<C-2>", "2"),
        ("<M-λ>", "λ"),
    ] {
        let mut e = editor("abc");
        input(&mut e, &format!(":imap Q {rhs}\riQ\x1b"));
        assert_eq!(e.buffer().text(), format!("{expected}abc"), "{rhs}");
        input(&mut e, "u.");
        assert_eq!(e.buffer().text(), format!("{expected}abc"), "repeat {rhs}");
    }
}

#[test]
fn unsimplified_modifier_keys_keep_their_normal_operator_and_command_meanings() {
    for (setup, keys, expected, cursor) in [
        ("nmap Q <C-8>x", "Q", "wo\nthree", (0, 0)),
        ("nmap Q <C-2>x", "Q", "ne x two\nthree", (0, 0)),
        ("nmap Q <C-Space>", "Q", "lone x two\nthree", (0, 5)),
        ("omap Q <C-Space>", "dQ", "x two\nthree", (0, 0)),
        ("cmap Q <C-8>x", ":s/l/Q/\r", "8xone x two\nthree", (0, 0)),
    ] {
        let mut e = editor("lone x two\nthree");
        input(&mut e, &format!(":{setup}\r{keys}"));
        assert_eq!(e.buffer().text(), expected, "{setup}");
        assert_eq!(e.cursor(), cursor, "{setup}");
    }
}

#[test]
fn mapping_query_lists_shorter_definitions_that_prefix_the_requested_keys() {
    let mut e = editor("abc");
    input(&mut e, ":nmap a x\r:nmap ab\r");
    assert!(e.message().unwrap().contains("n a"));
}

#[test]
fn recording_register_argument_uses_the_character_of_a_modifier_key() {
    let mut e = editor("lone x two\nthree");
    input(&mut e, ":nmap Q q<C-8>xq\rQ");
    assert_eq!(e.buffer().text(), "one x two\nthree");
    assert_eq!(
        e.register(rv_engine::RegisterName::new('8').unwrap())
            .unwrap()
            .text
            .as_str(),
        ""
    );
}

#[test]
fn dot_replays_control_space_as_space_but_preserves_a_literal_word_motion() {
    for (keys, expected) in [("dQu.", "-b c.d"), ("dWu.", "c.d")] {
        let mut e = editor("a-b c.d");
        input(&mut e, &format!(":omap Q <C-Space>\r{keys}"));
        assert_eq!(e.buffer().text(), expected, "{keys}");
    }
}

#[test]
fn unicode_c1_characters_are_literal_mapping_arguments_when_typed() {
    let mut e = editor("abc");
    let lhs = "\u{80}".repeat(12);
    input(&mut e, &format!(":nmap {lhs} x\r{lhs}"));
    assert_eq!(e.buffer().text(), "bc");
}
