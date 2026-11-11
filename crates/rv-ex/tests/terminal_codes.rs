use rv_engine::{Editor, OptionValue};
fn editor() -> Editor {
    Editor::default().with_ex_handler(std::rc::Rc::new(rv_ex::Executor))
}
#[test]
fn set_meta_code_retains_the_actual_escape_bytes_without_editing_text() {
    let mut e = editor();
    assert!(e.execute_ex("set <M-x>=\x1bx").is_empty());
    assert_eq!(e.message(), None);
    assert_eq!(e.terminal_code([242, 248]), Some(b"\x1bx".as_slice()));
    assert_eq!(e.buffer().undo_sequence(), 0);
}
#[test]
fn termcode_operators_replace_and_backslashes_are_not_option_escapes() {
    for op in ["=", ":", "+=", "^=", "-="] {
        let mut e = editor();
        e.execute_ex("set <M-x>=OLD");
        e.execute_ex(&format!("set <M-x>{op}\\ex"));
        assert_eq!(e.message(), None);
        assert_eq!(
            e.terminal_code([242, 248]),
            Some(b"\\ex".as_slice()),
            "{op}"
        );
    }
}
#[test]
fn terminal_names_are_parsed_before_punctuation_and_keep_escaped_whitespace() {
    let mut e = editor();
    e.execute_ex(r"set number t_?-=a\ b <t_>;>=ABC shiftwidth=3");
    assert_eq!(e.message(), None);
    assert_eq!(e.terminal_code(*b"?-"), Some(b"a\\ b".as_slice()));
    assert_eq!(e.terminal_code(*b">;"), Some(b"ABC".as_slice()));
    assert_eq!(e.option("number"), Some(&OptionValue::Bool(true)));
    assert_eq!(e.option("shiftwidth"), Some(&OptionValue::Int(3)));
}
#[test]
fn empty_code_and_failed_later_option_keep_prior_assignments() {
    let mut e = editor();
    e.execute_ex("set <M-x>=OK bogus=3 <M-y>=FAIL");
    assert!(e.message().is_some());
    assert_eq!(e.terminal_code([242, 248]), Some(b"OK".as_slice()));
    assert_eq!(e.terminal_code([242, 249]), None);
    e.execute_ex("set <M-x>=");
    assert_eq!(e.message(), None);
    assert_eq!(e.terminal_code([242, 248]), Some([].as_slice()));
}
#[test]
fn control_and_named_special_keys_use_the_native_two_byte_ids() {
    for (name, id) in [
        ("<Up>", *b"ku"),
        ("<S-Tab>", *b"kB"),
        ("<F12>", *b"F2"),
        ("<M-Tab>", [242, 137]),
        ("<M-CR>", [242, 141]),
        ("<M-Char-127>", [242, 255]),
        ("<C-X>", [242, 24]),
        ("<Char-65>", [242, 65]),
    ] {
        let mut e = editor();
        e.execute_ex(&format!("set {name}=ABC"));
        assert_eq!(e.message(), None, "{name}");
        assert_eq!(e.terminal_code(id), Some(b"ABC".as_slice()), "{name}");
    }
    let mut e = editor();
    e.execute_ex("set <M-BS>=ABC");
    assert!(e.message().is_some());
}

#[test]
fn a_backslash_quoted_tab_reaches_the_termcode_value_from_typed_input() {
    use rv_engine::{Event, Key};
    let mut e = editor();
    for c in ":set <M-x>=\\".chars() {
        e.handle(Event::Key(Key::Char(c)));
    }
    e.handle(Event::Key(Key::Char('\t')));
    e.handle(Event::Key(Key::Enter));
    assert_eq!(e.message(), None);
    assert_eq!(e.terminal_code([242, 248]), Some(b"\\\t".as_slice()));
}

#[test]
fn terminal_output_capabilities_are_not_registered_as_input_keys() {
    let mut e = editor();
    e.execute_ex("set t_ce=ABC");
    assert_eq!(e.terminal_code(*b"ce"), None);
    assert_eq!(e.terminal_codes().count(), 0);
}

#[test]
fn bare_letter_notation_is_rejected_while_explicit_char_notation_is_accepted() {
    let mut e = editor();
    for name in ["<a>", "<A>", "<f>", "<F>", "<C-Space>", "<Char-0>"] {
        e.execute_ex(&format!("set {name}=ABC"));
        assert!(e.message().is_some(), "{name}");
        assert_eq!(e.terminal_codes().count(), 0);
    }
    e.execute_ex("set <Char-97>=ABC");
    assert_eq!(e.message(), None);
    assert_eq!(e.terminal_code([242, 97]), Some(b"ABC".as_slice()));
}

#[test]
fn assigned_termcode_queries_share_the_option_message_order() {
    let mut e = editor();
    e.execute_ex("set t_zz=ABC <Up>=\x1bOA");
    e.execute_ex("set nu? t_zz? <Up>? sw?");
    assert_eq!(
        e.message(),
        Some("nonumber\nt_zz             ABC\nt_ku <Up>        ^[OA\n  shiftwidth=8")
    );
    assert_eq!(e.terminal_code(*b"zz"), Some(b"ABC".as_slice()));
    assert_eq!(e.buffer().undo_sequence(), 0);
    e.execute_ex("set <t_zz>");
    assert_eq!(e.message(), Some("t_zz             ABC"));
}

#[test]
fn empty_and_unset_termcode_queries_fail_without_changing_the_code() {
    for setup in ["set t_zz=", "set number"] {
        let mut e = editor();
        e.execute_ex(setup);
        e.execute_ex("set t_zz?");
        assert_eq!(e.message(), Some("E846: Key code not set"));
    }
}

#[test]
fn unknown_termcap_reset_reports_e522_and_preserves_the_override() {
    let mut e = editor();
    e.execute_ex("set <M-x>=ABC");
    e.execute_ex("set <M-x>&");
    assert_eq!(e.message(), Some("E522: Not found in termcap"));
    assert_eq!(e.terminal_code([242, 248]), Some(b"ABC".as_slice()));
    e.execute_ex("set <M-x>&bad");
    assert_eq!(e.message(), Some("E488: Trailing characters"));
    assert_eq!(e.terminal_code([242, 248]), Some(b"ABC".as_slice()));
}

#[test]
fn termcap_reset_uses_its_own_defaults_and_shares_query_continuations() {
    for suffix in ["&", "&vi", "&vim"] {
        let mut e = editor();
        e.set_terminal_code_profile(
            [(*b"ku", b"INITIAL".as_slice())],
            [
                (*b"ku", b"\x1bO*A".as_slice()),
                (*b"F3", b"EXTRA".as_slice()),
            ],
        );
        e.execute_ex("set t_ku?");
        assert_eq!(e.message(), Some("t_ku <Up>        INITIAL"));
        e.execute_ex("set <Up>=");
        e.execute_ex("set <Up>?");
        assert_eq!(e.message(), Some("E846: Key code not set"));
        e.execute_ex(&format!("set <Up>{suffix} | set <Up>?"));
        assert_eq!(e.message(), Some("t_ku <Up>        ^[O*A"));
        assert_eq!(e.terminal_code(*b"ku"), Some(b"\x1bO*A".as_slice()));
        e.execute_ex("set t_F3?");
        assert_eq!(e.message(), Some("E846: Key code not set"));
        e.execute_ex(&format!("set t_F3{suffix} | set t_F3?"));
        assert_eq!(e.message(), Some("t_F3 <F13>       EXTRA"));
        assert_eq!(e.buffer().undo_sequence(), 0);
    }
}

#[test]
fn modified_termcode_names_preserve_native_unknown_base_spelling() {
    let mut e = editor();
    for (name, expected) in [
        ("<t_#2>", "t_#2 <S-Home>    ABC"),
        ("<t_%c>", "t_%c <S-t_%5>    ABC"),
    ] {
        e.execute_ex(&format!("set {name}=ABC"));
        e.execute_ex(&format!("set {name}?"));
        assert_eq!(e.message(), Some(expected));
    }
}
