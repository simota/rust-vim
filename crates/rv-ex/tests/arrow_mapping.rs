use rv_engine::{Editor, Event, Key};
use std::rc::Rc;
#[test]
fn arrow_names_round_trip_in_mapping_definitions_and_execute_as_special_keys() {
    let mut e = Editor::with_text("abcdef".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    for c in ":nnoremap Q iX<Right>Y<Esc>\nQ".chars() {
        e.handle(Event::Key(if c == '\n' {
            Key::Enter
        } else {
            Key::Char(c)
        }));
    }
    assert_eq!(e.buffer().text(), "XaYbcdef");
    for c in ":nmap Q\n".chars() {
        e.handle(Event::Key(if c == '\n' {
            Key::Enter
        } else {
            Key::Char(c)
        }));
    }
    assert!(e.message().unwrap().contains("iX<Right>Y<Esc>"));
}

#[test]
fn modified_special_key_names_reach_mapping_dispatch_in_both_directions() {
    for name in ["F1", "F37", "S-Home", "C-Left", "M-Up", "S-F1", "xHome"] {
        let mut e = Editor::with_text("abc".into()).with_ex_handler(Rc::new(rv_ex::Executor));
        e.execute_ex(&format!("nnoremap <{name}> iX<Esc>"));
        assert_eq!(e.message(), None, "{name}");
        e.execute_ex(&format!("nmap Q <{name}>"));
        assert_eq!(e.message(), None, "{name}");
        e.handle(Event::Key(Key::Char('Q')));
        assert_eq!(e.buffer().text(), "Xabc", "{name}");
    }
}

#[test]
fn special_names_are_canonical_in_mapping_reports_and_raw_codes_load_conditionally() {
    let mut e = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    e.execute_ex("nmap <xHome> x");
    e.execute_ex("nmap <Home>");
    assert!(e.message().unwrap().contains("<Home>"));
    e.execute_ex("nmap <S-Home> x");
    e.execute_ex("nmap <S-Home>");
    assert!(e.message().unwrap().contains("<S-Home>"));
    e.execute_ex("set t_zz=CODE");
    e.execute_ex("nnoremap <M-t_zz> iZ<Esc>");
    e.handle(Event::Key(Key::from_terminal_code(*b"zz", 8)));
    assert_eq!(e.buffer().text(), "Z");
}

#[test]
fn raw_termcode_brackets_are_part_of_the_mapping_name() {
    for name in [">;", ";>", ">>"] {
        for prefix in ["", "M-", "C-S-"] {
            let mut e = Editor::with_text("abc".into()).with_ex_handler(Rc::new(rv_ex::Executor));
            e.execute_ex(&format!("set t_{name}=CODE"));
            e.execute_ex(&format!("nnoremap <{prefix}t_{name}> iX<Esc>"));
            let mask = match prefix {
                "M-" => 8,
                "C-S-" => 6,
                _ => 0,
            };
            e.handle(Event::Key(Key::from_terminal_code(
                [name.as_bytes()[0], name.as_bytes()[1]],
                mask,
            )));
            assert_eq!(e.buffer().text(), "Xabc", "{prefix}t_{name}");
            e.execute_ex(&format!("nunmap <{prefix}t_{name}>"));
            assert_eq!(e.message(), None, "unmap {prefix}t_{name}");
            e.execute_ex(&format!("nmap Q <{prefix}t_{name}>"));
            e.execute_ex(&format!("nnoremap <{prefix}t_{name}> x"));
            e.handle(Event::Key(Key::Char('Q')));
            assert_eq!(e.buffer().text(), "abc", "rhs {prefix}t_{name}");
        }
    }
}

#[test]
fn meta_mapping_uses_the_native_recorded_modifier_byte() {
    let mut e = Editor::with_text("abc".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    e.execute_ex("nnoremap <T-F1> x");
    for key in [
        Key::Char('q'),
        Key::Char('a'),
        Key::from_terminal_code(*b"k1", 16),
        Key::Char('q'),
    ] {
        e.handle(Event::Key(key));
    }
    assert_eq!(e.buffer().text(), "bc");
    assert_eq!(
        e.register(rv_engine::RegisterName::new('a').unwrap())
            .unwrap()
            .text
            .to_bytes(),
        &[128, 252, 16, 128, 107, 49]
    );
}

#[test]
fn shifted_letters_and_numeric_char_names_resolve_in_mappings() {
    for name in ["S-a", "S-A", "S-Char-97", "Char-65"] {
        let mut e = Editor::with_text("abc".into()).with_ex_handler(Rc::new(rv_ex::Executor));
        e.execute_ex(&format!("nnoremap <{name}> x"));
        e.handle(Event::Key(Key::Char('A')));
        assert_eq!(e.buffer().text(), "bc", "{name}");
    }
}

#[test]
fn modified_characters_preserve_mapping_reports_and_literal_del_identity() {
    for name in ["S-Space", "S-λ", "T-a", "C-S-λ", "M-S-λ"] {
        let mut e = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
        e.execute_ex(&format!("nmap <{name}> x"));
        e.execute_ex(&format!("nmap <{name}>"));
        assert!(
            e.message().unwrap().contains(&format!("<{name}>")),
            "{name}: {:?}",
            e.message()
        );
    }
    for (key, expected) in [
        (Key::Backspace, "bcdef"),
        (Key::from_character('?', 4, true), "cdef"),
    ] {
        let mut e = Editor::with_text("abcdef".into()).with_ex_handler(Rc::new(rv_ex::Executor));
        e.execute_ex("nnoremap <BS> x");
        e.execute_ex("nnoremap <C-?> 2x");
        e.handle(Event::Key(key));
        assert_eq!(e.buffer().text(), expected);
    }
}

#[test]
fn raw_terminal_strings_in_mapping_definitions_share_the_named_key() {
    let mut e = Editor::with_text("abcdef".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    e.execute_ex("set t_kl=al");
    e.execute_ex("nnoremap al x");
    e.execute_ex("nnoremap <Left> 2x");
    e.handle(Event::TerminalInput {
        raw: vec![Key::Char('a'), Key::Char('l')],
        key: Key::Left,
    });
    assert_eq!(e.buffer().text(), "cdef");
}

#[test]
fn raw_termcodes_replace_only_the_unquoted_remaining_suffix_on_both_sides() {
    let cases = [
        ("al", vec![Key::Left]),
        ("alx", vec![Key::Char('a'), Key::Char('l'), Key::Char('x')]),
        ("xal", vec![Key::Char('x'), Key::Left]),
        ("alal", vec![Key::Char('a'), Key::Char('l'), Key::Left]),
        ("\x16al", vec![Key::Char('a'), Key::Char('l')]),
        ("a\x16l", vec![Key::Char('a'), Key::Char('l')]),
        ("<lt>al", vec![Key::Char('<'), Key::Left]),
        ("<Left>al", vec![Key::Left, Key::Left]),
        ("\x7f", vec![Key::Backspace]),
        ("x\x7f", vec![Key::Char('x'), Key::Backspace]),
    ];
    for (text, expected) in cases {
        for lhs in [true, false] {
            let mut e = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
            e.execute_ex("set t_kl=al t_kb=\x7f");
            e.execute_ex(&if lhs {
                format!("nnoremap {text} x")
            } else {
                format!("nnoremap Q {text}")
            });
            let definitions = e.mapping_definitions(rv_engine::MappingMode::Normal);
            assert_eq!(definitions.len(), 1, "{text:?}/{lhs}");
            assert_eq!(
                if lhs {
                    &definitions[0].0
                } else {
                    &definitions[0].1
                },
                &expected,
                "{text:?}/{lhs}"
            );
        }
    }
}

#[test]
fn received_shift_control_a_uses_the_native_command_line_fallback_name() {
    let mut e = Editor::with_text("abc def\nnext".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    e.execute_ex("cnoremap <C-S-a> x");
    for c in ":s/a/".chars() {
        e.handle(Event::Key(Key::Char(c)));
    }
    e.handle(Event::TerminalInput {
        raw: vec![Key::Escape, Key::Char('X')],
        key: Key::received_character('a', 6),
    });
    e.handle(Event::Key(Key::Char('/')));
    e.handle(Event::Key(Key::Enter));
    assert_eq!(e.buffer().text(), "<C-S-A>bc def\nnext");
}

#[test]
fn starred_character_rhs_is_simplified_even_without_remapping() {
    for name in ["C-h", "*C-h"] {
        let mut e = Editor::with_text("abc".into()).with_ex_handler(Rc::new(rv_ex::Executor));
        e.execute_ex(&format!("inoremap Q <{name}>"));
        let definitions = e.mapping_definitions(rv_engine::MappingMode::Insert);
        assert_eq!(definitions[0].1, vec![Key::Char('\x08')], "{name}");
        for key in [Key::Char('i'), Key::Char('X'), Key::Char('Q'), Key::Escape] {
            e.handle(Event::Key(key));
        }
        assert_eq!(e.buffer().text(), "abc", "{name}");
    }
}

#[test]
fn nonremapped_shift_space_uses_the_native_word_motion() {
    for name in ["S-Space", "*S-Space", "C-S-Space", "*C-S-Space"] {
        let mut e = Editor::with_text("abc def".into()).with_ex_handler(Rc::new(rv_ex::Executor));
        e.execute_ex(&format!("nnoremap Q <{name}>"));
        e.handle(Event::Key(Key::Char('Q')));
        assert_eq!(e.cursor(), (0, 4), "{name}");
    }
}

#[test]
fn insert_form_feed_rhs_is_inserted_and_recorded() {
    let mut e = Editor::with_text("abc".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    e.execute_ex("inoremap Q <C-l>");
    for key in [Key::Char('i'), Key::Char('X'), Key::Char('Q'), Key::Escape] {
        e.handle(Event::Key(key));
    }
    assert_eq!(e.buffer().text(), "X\x0cabc");
    assert_eq!(
        e.register(rv_engine::RegisterName::new('.').unwrap())
            .unwrap()
            .text,
        "X\x0c".into()
    );
}
