use rv_engine::{Editor, OptionValue};
fn editor() -> Editor {
    Editor::default().with_ex_handler(std::rc::Rc::new(rv_ex::Executor))
}
#[test]
fn spaced_termcode_operators_preserve_quoted_input_code_bytes() {
    let mut e = editor();
    e.execute_ex("set t_zz \t=a\\ b <Up> :\x1bOA t_so =standout t_so +=!");
    assert_eq!(e.message(), None);
    assert_eq!(e.terminal_code(*b"zz"), Some(b"a\\ b".as_slice()));
    assert_eq!(e.terminal_code(*b"ku"), Some(b"\x1bOA".as_slice()));
    assert_eq!(
        e.output_terminal_code(*b"so"),
        Some(b"standout!".as_slice())
    );

    e.execute_ex("set t_zz !");
    assert_eq!(e.message(), Some("t_zz             a\\ b"));
}

#[test]
fn input_termcode_names_consume_two_native_bytes() {
    let cases: [([u8; 2], &[u8]); 8] = [
        ([0xff, b'x'], b""),
        ([b'x', 0xff], b"t_x\xff"),
        ([0x80, 0xfe], b""),
        ([0xc3, 0xa9], b""),
        ([0xe7, 0x95], b""),
        ([0xff, b'>'], b""),
        ([b'=', 0xff], b"t_=\xff"),
        ([0xc0, 0x80], b""),
    ];
    for (id, label) in cases {
        for bracketed in [false, true] {
            let mut e = editor();
            let name = if bracketed {
                [b"<t_", id.as_slice(), b">"].concat()
            } else {
                [b"t_", id.as_slice()].concat()
            };
            let command = |prefix: &[u8], suffix: &[u8]| {
                rv_engine::ByteText::from_bytes(&[prefix, &name, suffix].concat())
            };
            e.execute_ex_text(&command(b"set ", b"=ABC"));
            assert_eq!(e.message(), None, "{id:?}, {bracketed}");
            assert_eq!(e.terminal_code(id), Some(b"ABC".as_slice()));
            e.execute_ex_text(&command(b"setlocal ", b" =GHI|set ic"));
            assert_eq!(e.message(), None, "{id:?}, {bracketed}");
            assert_eq!(e.option("ignorecase"), Some(&OptionValue::Bool(true)));
            assert_eq!(e.terminal_code(id), Some(b"GHI".as_slice()));
            e.execute_ex_text(&command(b"setglobal ", b"?"));
            let mut report = label.to_vec();
            report.resize(17, b' ');
            report.extend(b"GHI");
            assert_eq!(e.message_bytes(), Some(report.as_slice()));
            e.execute_ex_text(&command(b"set ", b"&"));
            assert!(
                e.message()
                    .is_some_and(|message| message.starts_with("E522:"))
            );
            assert_eq!(e.terminal_code(id), Some(b"GHI".as_slice()));
        }
    }
}

#[test]
fn a_three_byte_character_cannot_form_one_input_termcode_name() {
    for (name, error) in [("t_界", "E846:"), ("<t_界>", "E474:")] {
        let mut e = editor();
        e.execute_ex(&format!("set {name}=X|set ic"));
        assert!(
            e.message()
                .is_some_and(|message| message.starts_with(error)),
            "{name}: {:?}",
            e.message()
        );
        assert_eq!(e.terminal_codes().count(), 0);
        assert_eq!(e.option("ignorecase"), Some(&OptionValue::Bool(false)));
    }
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
        assert_eq!(e.message(), Some("E846: Key code not set: t_zz?"));
    }
}

#[test]
fn unknown_termcap_reset_reports_e522_and_preserves_the_override() {
    let mut e = editor();
    e.execute_ex("set <M-x>=ABC");
    e.execute_ex("set <M-x>&");
    assert_eq!(e.message(), Some("E522: Not found in termcap: <M-x>&"));
    assert_eq!(e.terminal_code([242, 248]), Some(b"ABC".as_slice()));
    e.execute_ex("set <M-x>&bad");
    assert_eq!(e.message(), Some("E488: Trailing characters: <M-x>&bad"));
    assert_eq!(e.terminal_code([242, 248]), Some(b"ABC".as_slice()));
}

#[test]
fn interactive_termcap_reset_reports_lookup_failure_then_the_set_error() {
    use rv_engine::{Event, Key};

    let mut e = editor();
    e.execute_ex("set t_zz=OLD");
    for c in ":set <t_zz>&|set nu".chars() {
        e.handle(Event::Key(Key::Char(c)));
    }
    e.handle(Event::Key(Key::Enter));
    let output = e
        .history_output()
        .expect("both diagnostics require acknowledgement");
    assert_eq!(
        output.raw_lines(),
        [
            "E436: No \"zz\" entry in termcap",
            "E522: Not found in termcap: <t_zz>&"
        ]
    );
    e.handle(Event::Key(Key::Enter));
    assert!(e.history_output().is_none());
    assert_eq!(e.terminal_code(*b"zz"), Some(b"OLD".as_slice()));
    assert_eq!(e.option("number"), Some(&OptionValue::Bool(false)));
}

#[test]
fn sourced_termcap_reset_reports_only_the_set_error() {
    let mut e = editor();
    e.execute_ex("set t_zz=OLD");
    e.execute_script_ex_from("set t_zz&", std::path::Path::new("init.vim"), 1);
    assert!(e.history_output().is_none());
    assert_eq!(e.message(), Some("E522: Not found in termcap: t_zz&"));
    assert_eq!(e.terminal_code(*b"zz"), Some(b"OLD".as_slice()));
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
        assert_eq!(e.message(), Some("E846: Key code not set: <Up>?"));
        e.execute_ex(&format!("set <Up>{suffix} | set <Up>?"));
        assert_eq!(e.message(), Some("t_ku <Up>        ^[O*A"));
        assert_eq!(e.terminal_code(*b"ku"), Some(b"\x1bO*A".as_slice()));
        e.execute_ex("set t_F3?");
        assert_eq!(e.message(), Some("E846: Key code not set: t_F3?"));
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

#[test]
fn modified_special_names_and_character_modifiers_resolve_without_editing_text() {
    let mut e = editor();
    for (name, code) in [
        ("S-Home", [35, 50]),
        ("C-Left", [253, 85]),
        ("S-F1", [253, 6]),
        ("SC-a", [242, 1]),
        ("M-C-a", [242, 129]),
        ("Help", [37, 49]),
        ("CSI", [242, 155]),
    ] {
        e.execute_ex(&format!("set <{name}>=ABC"));
        assert_eq!(e.message(), None, "{name}");
        assert_eq!(e.terminal_code(code), Some(b"ABC".as_slice()), "{name}");
    }
    assert_eq!(e.buffer().undo_sequence(), 0);
}

#[test]
fn unconsumed_modifiers_reject_without_mutating_text_or_codes() {
    let mut e = editor();
    for name in [
        "C-S-Home", "S-C-Home", "M-Up", "S-1", "C-Space", "C-2", "C-6", "C--", "S-Space", "T-a",
    ] {
        e.execute_ex(&format!("set <{name}>=ABC"));
        assert!(e.message().unwrap().starts_with("E518:"), "{name}");
    }
    assert_eq!(e.terminal_codes().count(), 0);
    assert_eq!(e.buffer().undo_sequence(), 0);
}

#[test]
fn raw_modified_name_loads_the_base_even_when_a_modifier_is_rejected() {
    let mut e = editor();
    e.set_terminal_code_profile([], [(*b"kh", b"HOME".as_slice())]);
    e.execute_ex("set <C-S-t_kh>=ABC");
    assert!(e.message().unwrap().starts_with("E518:"));
    assert_eq!(e.terminal_code(*b"kh"), Some(b"HOME".as_slice()));
    assert_eq!(e.terminal_code(*b"#2"), None);
    e.execute_ex("set <S-t_kh>=ABC");
    assert_eq!(e.message(), None);
    assert_eq!(e.terminal_code(*b"#2"), Some(b"ABC".as_slice()));
}

#[test]
fn control_question_mark_and_numeric_char_syntax_keep_native_ids() {
    let mut e = editor();
    for (name, code) in [
        ("C-?", [242, 127]),
        ("C-a", [242, 1]),
        ("Char-0o101", [242, 65]),
        ("Char-4294967295", [1, 0]),
        ("*S-Home", [35, 50]),
        ("M-Char-62", [242, 190]),
    ] {
        e.execute_ex(&format!("set <{name}>=ABC"));
        assert_eq!(e.message(), None, "{name}");
        assert_eq!(e.terminal_code(code), Some(b"ABC".as_slice()), "{name}");
    }
}

#[test]
fn set_uses_the_first_closing_bracket_even_when_key_resolution_skips_it() {
    let mut e = editor();
    e.execute_ex("set <M->>=ABC");
    assert_eq!(e.message(), Some("E846: Key code not set: <M->>=ABC"));
    assert_eq!(e.terminal_code([242, 190]), None);
    e.execute_ex("set <M-Char-62>=KEEP");
    e.execute_ex("set <M->>=ABC");
    assert_eq!(e.message(), Some("E488: Trailing characters: <M->>=ABC"));
    assert_eq!(e.terminal_code([242, 190]), Some(b"KEEP".as_slice()));
}

#[test]
fn numeric_special_id_with_nul_keeps_the_native_query_label() {
    let mut e = editor();
    e.execute_ex("set <Char-2147483648>=ABC");
    assert_eq!(e.terminal_code([0, 0]), Some(b"ABC".as_slice()));
    e.execute_ex("set <Char-2147483648>?");
    assert_eq!(e.message(), Some("t_               ABC"));
}
