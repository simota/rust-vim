use rv_engine::{Editor, Event, Key, RegisterName};
use std::rc::Rc;
fn editor(text: &str) -> Editor {
    Editor::with_text(text.into()).with_ex_handler(Rc::new(rv_ex::Executor))
}

#[test]
fn substitution_accepts_a_command_after_a_literal_newline() {
    let mut e = editor("a b\nnext");
    e.execute_ex("s/a/X/\ns/b/Y/");
    assert_eq!(e.buffer().text(), "X Y\nnext");
    assert_eq!(e.message(), None);
}

#[test]
fn literal_newline_at_the_start_of_a_substitute_argument_is_a_delimiter() {
    let mut e = editor("a b\nnext");
    e.execute_ex("s\na\nX\n | set number");
    assert_eq!(e.buffer().text(), "X b\nnext");
    assert_eq!(
        e.option("number"),
        Some(&rv_engine::OptionValue::Bool(true))
    );
}

#[test]
fn a_literal_newline_inside_a_replacement_inserts_a_nul_in_the_line() {
    for replacement in ["X\nY", "X\\\nY"] {
        let mut e = editor("a b\nnext");
        e.execute_ex(&format!("s/a/{replacement}/ | set number"));
        assert_eq!(e.buffer().text(), "X\0Y b\nnext");
        assert_eq!(e.cursor(), (0, 0));
        assert_eq!(
            e.previous_substitute_replacement().unwrap().as_str(),
            replacement
        );
    }
}

#[test]
fn substitute_treats_a_literal_control_v_before_a_delimiter_as_data() {
    let mut e = editor("a a\na a");
    e.execute_ex("s/a/X\u{16}/g | set nu");
    assert_eq!(e.buffer().text(), "X\u{16} X\u{16}\na a");
    assert_eq!(
        e.option("number"),
        Some(&rv_engine::OptionValue::Bool(true))
    );

    e.execute_ex("s/a\u{16}/X/ | set nonu");
    assert_eq!(
        e.message_bytes(),
        Some(&b"E486: Pattern not found: a\x16"[..])
    );
    assert_eq!(
        e.option("number"),
        Some(&rv_engine::OptionValue::Bool(true))
    );
}

#[test]
fn case_folded_substitution_checks_the_capture_before_editing() {
    for (body, pattern) in [("k", "K"), ("s", "ſ"), ("kKX", "K")] {
        for replacement in ["&", r"\0"] {
            let mut e = editor(body);
            e.execute_ex(&format!("s/{pattern}/{replacement}/gi | set number"));
            assert_eq!(e.message(), Some("E43: Damaged match string"));
            assert_eq!(e.buffer().text(), body);
            assert!(!e.is_modified());
            assert_eq!(
                e.option("number"),
                Some(&rv_engine::OptionValue::Bool(false))
            );
        }
    }
}

#[test]
fn case_folded_literal_replacement_stays_inside_the_matched_line() {
    for (body, pattern) in [("k\nnext", "K"), ("s\nnext", "ſ")] {
        for flags in ["i", "ic"] {
            let mut e = editor(body);
            e.execute_ex(&format!("1s/{pattern}/X/{flags}"));
            if flags == "ic" {
                assert!(e.substitution_is_waiting());
                e.handle(Event::Key(Key::Char('y')));
            }
            assert_eq!(e.buffer().text(), "X\nnext");
            assert!(e.is_modified());
            e.execute_ex("undo");
            assert_eq!(e.buffer().text(), body);
        }
    }
}

#[test]
fn case_folded_substitute_confirmation_checks_only_accepted_captures() {
    for body in ["k\nnext", "kKX\nnext"] {
        for (key, expected) in [('y', Some("E43: Damaged match string")), ('n', None)] {
            let mut e = editor(body);
            e.execute_ex("1s/K/&/ic | set number");
            assert!(e.substitution_is_waiting());
            e.handle(Event::Key(Key::Char(key)));
            assert_eq!(e.message(), expected);
            assert_eq!(e.buffer().text(), body);
            assert!(!e.substitution_is_waiting());
            assert_eq!(
                e.option("number"),
                Some(&rv_engine::OptionValue::Bool(key == 'n'))
            );
        }
    }
}

#[test]
fn damaged_capture_preserves_the_replacements_already_accepted() {
    let mut e = editor("K k\nnext");
    e.execute_ex("1s/K/Z&/gic | set number");
    for _ in 0..2 {
        assert!(e.substitution_is_waiting());
        e.handle(Event::Key(Key::Char('y')));
    }
    assert_eq!(e.message(), Some("E43: Damaged match string"));
    assert_eq!(e.buffer().text(), "ZK k\nnext");
    assert_eq!(
        e.option("number"),
        Some(&rv_engine::OptionValue::Bool(false))
    );
    e.execute_ex("undo");
    assert_eq!(e.buffer().text(), "K k\nnext");
}

#[test]
fn silent_substitution_hides_printing_without_saving_silence_in_the_flags() {
    let mut e = editor("a a\na a");
    e.execute_ex("silent 1s/a/X/p");
    assert_eq!(e.buffer().text(), "X a\na a");
    assert_eq!(e.message(), None);
    e.execute_ex("2&&");
    assert_eq!(e.buffer().text(), "X a\nX a");
    assert_eq!(e.message(), Some("X a"));
}

#[test]
fn silent_bang_substitution_distinguishes_runtime_errors_from_invalid_arguments() {
    for (command, report) in [
        ("silent! %s/nope/X/ | set report?", Some("  report=2")),
        ("silent! s/a/X/ 0 | set report?", None),
        ("silent! 99s/a/X/ | set report?", None),
    ] {
        let mut e = editor("a a\na a");
        e.execute_ex(command);
        assert_eq!(e.buffer().text(), "a a\na a", "{command}");
        assert_eq!(e.message(), report, "{command}");
    }
}

#[test]
fn silent_substitute_confirmation_waits_for_an_answer_and_restores_ex_output() {
    let mut e = editor("a a\na a");
    e.execute_ex("silent %s/a/X/gcp | set report?");
    assert!(e.substitution_is_waiting());
    assert_eq!(e.buffer().text(), "a a\na a");
    assert_eq!(e.message(), None);
    e.handle(Event::Key(Key::Char('a')));
    assert!(!e.substitution_is_waiting());
    assert_eq!(e.buffer().text(), "X X\nX X");
    assert_eq!(e.message(), Some("  report=2"));
}
#[test]
fn normal_ampersand_repeats_the_substitution_on_the_counted_lines() {
    let mut e = editor("a a b\na a b\na a b\na a b");
    for key in ":1s/a/X/g\rj2&".chars() {
        e.handle(Event::Key(Key::Char(key)));
    }
    assert_eq!(e.buffer().text(), "X X b\nX a b\nX a b\na a b");
    assert_eq!(e.cursor(), (2, 0));
    assert_eq!(
        e.register(RegisterName::new(':').unwrap())
            .unwrap()
            .text
            .as_str(),
        ".,.+1s"
    );
}

#[test]
fn normal_g_ampersand_uses_the_last_search_and_preserves_the_flags() {
    let mut e = editor("a a b b\na a b b\na a b b\nlast");
    for key in ":1s/a/X/g\r/b\rg&".chars() {
        e.handle(Event::Key(Key::Char(key)));
    }
    assert_eq!(e.buffer().text(), "X X X X\na a X X\na a X X\nlast");
    assert_eq!(e.cursor(), (2, 0));
    assert_eq!(
        e.register(RegisterName::new(':').unwrap())
            .unwrap()
            .text
            .as_str(),
        "1s/a/X/g"
    );
}

#[test]
fn operator_pending_g_ampersand_uses_the_previous_motion_kind() {
    for (keys, expected) in [
        ("jdg&", "X X b"),
        ("jldg&", "X X b\nX\nlXst"),
        ("j$dg&", "X X b\nX X Xst"),
        ("jldVg&", "X X b"),
    ] {
        let mut e = editor("a a b\na a b\na a b\na a b\nlast");
        for key in ":1s/a/X/g\r".chars().chain(keys.chars()) {
            e.handle(Event::Key(Key::Char(key)));
        }
        assert_eq!(e.buffer().text(), expected, "{keys}");
    }
}

#[test]
fn operator_pending_g_ampersand_finishes_after_confirmation_or_error() {
    for (keys, expected) in [
        (":1s/a/X/gc\rajyg&yq", "X a b\n"),
        (":1s/a/X/gc\rajyg&q", "a a b\n"),
        (":1s/a/X/gc\rajyg&\x03", "a a b\n"),
        ("jyg&", "a a b\n"),
    ] {
        let mut e = editor("a a b\na a b\na a b\na a b\nlast");
        for key in keys.chars() {
            e.handle(Event::Key(Key::Char(key)));
        }
        assert_eq!(
            e.register(RegisterName::new('"').unwrap())
                .as_ref()
                .map(|register| register.text.as_str()),
            Some(expected),
            "{keys:?}"
        );
    }
}

#[test]
fn operator_pending_g_ampersand_remembers_the_visual_operator_motion() {
    let mut e = editor("a a b\na a b\na a b\na a b\nlast");
    for key in ":1s/a/X/g\rjvlyyg&".chars() {
        e.handle(Event::Key(Key::Char(key)));
    }
    let yank = e.register(RegisterName::new('"').unwrap()).unwrap();
    assert_eq!(yank.kind, rv_engine::RegisterKind::Charwise);
    assert_eq!(yank.text.as_str(), "X X b\nX X b\nX X b\nl");
}

#[test]
fn repeated_substitution_keeps_the_line_end_preference() {
    for command in ["s", "&", "&&", "~"] {
        let mut e = editor("a first\n  a second\n  a third");
        e.execute_ex("s/a/Ω/");
        e.handle(Event::Key(Key::Char('j')));
        e.handle(Event::Key(Key::Char('$')));
        e.execute_ex(command);
        assert_eq!(
            e.buffer().text(),
            "Ω first\n  Ω second\n  a third",
            "{command}"
        );
        assert_eq!(e.cursor(), (1, 10), "{command}");
        e.handle(Event::Key(Key::Char('j')));
        assert_eq!(e.cursor(), (2, 8), "{command}");
    }
}

#[test]
fn compact_confirmation_only_returns_to_line_end_after_answer_all() {
    for (answer, column) in [('y', 0), ('a', 10)] {
        let mut e = editor("a first\n  a second");
        e.execute_ex("s/a/Ω/");
        e.handle(Event::Key(Key::Char('j')));
        e.handle(Event::Key(Key::Char('$')));
        e.execute_ex("sc");
        assert!(e.substitution_is_waiting());
        e.handle(Event::Key(Key::Char(answer)));
        assert_eq!(e.buffer().text(), "Ω first\n  Ω second");
        assert_eq!(e.cursor(), (1, column), "{answer}");
    }
}

#[test]
fn replacement_case_controls_keep_one_character_and_persistent_modes_separate() {
    for (text, command, expected) in [
        ("ab", r"s/\(a\)\(b\)/\u\1\U\2\e&/", "ABab"),
        ("x", r"s/x/\u\LaB/", "Ab"),
        ("x", r"s/x/\l\UAb/", "aB"),
        ("x", r"s/x/\u\9ab/", "Ab"),
        ("x", r"s/x/\UßıſΐﬃİK𐐨\E/", "ßISΐﬃİK𐐀"),
        ("x", r"s/x/\LİKΣẞ\e/", "ikσß"),
        ("x", "s/x/\\Uα\u{345}/", "Α\u{345}"),
        ("α\u{345}", r"s/.*/\U&/", "ΑΙ"),
        ("a\nb", r"%s/\(a\nb\)/\u&/", "A\nb"),
        ("x", r"s/x/\U\é/", "Ã"),
        ("x", r"s/x/\L\α/", "î"),
        ("x", r"s/x/\é/", "Ã"),
    ] {
        let mut e = editor(text);
        e.execute_ex(command);
        assert_eq!(e.buffer().text(), expected, "{command}: {:?}", e.message());
    }
}
#[test]
fn empty_newline_substitution_uses_join_columns_and_preserves_saved_flags() {
    let mut e = editor("a\nb\nc");
    e.execute_ex(r"%s/\n//g");
    assert_eq!(e.buffer().text(), "abc");
    assert_eq!(e.cursor(), (0, 2));
    assert_eq!(e.mark('['), Some(rv_core::Pos { line: 0, byte: 1 }));
    assert_eq!(e.mark(']'), Some(rv_core::Pos { line: 0, byte: 3 }));
    assert_eq!(e.mark('.'), Some(rv_core::Pos { line: 1, byte: 0 }));
    let mut history = editor("a a\nb");
    history.execute_ex(r"s/a/X/g | %s/\n//");
    assert!(history.previous_substitute_options().global);
    history.execute_ex(r"s/b/~/");
    assert_eq!(history.buffer().text(), "X XX");
}
#[test]
fn whitespace_after_empty_newline_substitution_selects_the_general_path() {
    let mut e = editor("a\nb\nc");
    e.execute_ex("%s/\\n//g ");
    assert_eq!(e.buffer().text(), "abc");
    assert_eq!(e.cursor(), (0, 0));
    assert_eq!(
        rv_ex::parse_next("s/\\n//g ").unwrap().unwrap().0.arguments,
        "/\\n//g "
    );
}
#[test]
fn a_bar_or_comment_after_join_flags_selects_the_general_substitution_path() {
    for command in [
        "%s/\\n//g|set ic",
        "%s/\\n//g\"comment",
        "%s/\\n//\"comment",
    ] {
        let mut e = editor("a\nb\nc");
        e.execute_ex(command);
        assert_eq!(e.buffer().text(), "abc");
        assert_eq!(e.cursor(), (0, 0), "{command}");
    }
}
#[test]
fn a_join_with_no_following_line_clamps_the_old_cursor_column() {
    for text in ["longword\nb", "longword\n日"] {
        let mut e = editor(text);
        e.set_cursor(rv_core::Pos { line: 0, byte: 7 });
        e.execute_ex(r"$s/\n//g");
        assert_eq!(e.cursor(), (1, 0));
        assert_eq!(e.buffer().text(), text);
    }
}
#[test]
fn multiline_substitution_revisits_the_joined_suffix_and_virtual_final_newline() {
    for (text, command, expected) in [
        ("a\nb\nc", r"%s/\n/X/", "aXbXcX"),
        ("a\nb\nc", r"1s/\n/X/g", "aXb\nc"),
        ("a\nb\nb", r"%s/a\nb\|b/X/", "X\nX"),
        ("a\nb\nc", r"1s/a\n\zsb/X/g", "a\nX\nc"),
        ("a\nb\nc", r"%s/a\ze\nb/X/g", "X\nb\nc"),
        ("a\nb\nc", r"%s/\_[ab]\+/X/", "XcX"),
        ("a\nb\nc", r"1s/\_.*/X/g", "X"),
        ("a\nb", r"%s/\n/\r/g", "a\nb\n"),
        ("a", r"%s/\n/&/g", "a\n"),
        ("", r"%s/\n/,/g", ","),
        ("日\n本\na b\nc", r"%s/\n\zs/X/g", "日\nX本\nXa b\nXc"),
        ("日\n本\na b\nc", r"%s/\_s*/X/g", "X日X本XaXbXcX"),
        ("日\n本\na b\nc", r"%s/\_.*\zs/X/g", "日\n本\na b\nc"),
    ] {
        let mut e = editor(text);
        e.execute_ex(command);
        assert_eq!(e.buffer().text(), expected, "{command}: {:?}", e.message());
        assert!(e.message().is_none(), "{command}: {:?}", e.message());
        e.handle(Event::Key(Key::Char('u')));
        assert_eq!(e.buffer().text(), text, "undo {command}");
        e.handle(Event::Key(Key::Char('\u{12}')));
        assert_eq!(e.buffer().text(), expected, "redo {command}");
    }
}
#[test]
fn multiline_count_leaves_original_rows_available_without_creating_undo() {
    let mut e = editor("a a\na a");
    e.execute_ex(r"%s/a\|\n/X/gn");
    assert_eq!(e.buffer().text(), "a a\na a");
    assert_eq!(e.message(), Some("6 matches on 2 lines"));
    e.handle(Event::Key(Key::Char('u')));
    assert_eq!(e.buffer().text(), "a a\na a");
}

#[test]
fn count_only_accepts_native_matches_reported_past_the_line_end() {
    for (text, pattern, report) in [
        ("k", "K", "1 match on 1 line"),
        ("s", "ſ", "1 match on 1 line"),
        ("k\nx\nk", "K", "2 matches on 2 lines"),
        ("kKX", "K", "1 match on 1 line"),
    ] {
        for replacement in ["X", "&", r"\0"] {
            let mut e = editor(text);
            e.execute_ex("set nomodifiable");
            e.execute_ex(&format!("%s/{pattern}/{replacement}/gin"));
            assert_eq!(e.message(), Some(report), "{pattern} {replacement}");
            assert_eq!(e.buffer().text(), text);
            assert!(!e.is_modified());
            assert_eq!(e.buffer().undo_sequence(), 0);
        }
    }
}

#[test]
fn count_only_print_follows_the_count_and_uses_the_original_cursor_row() {
    for (command, report) in [
        ("%s/K/&/ginp", "1 match on 1 line\n  last"),
        ("%s/K/&/gin#", "1 match on 1 line\n  4   last"),
        ("%s/K/&/ginl", "1 match on 1 line\n  last$"),
        (r"%s/\(k\)/&/gnp", "2 matches on 1 line\n  last"),
        (r"%s/\n/\r/gnp", "4 matches on 4 lines\n  last"),
    ] {
        let text = "head\n  k k\nmiddle\n  last";
        let mut e = editor(text);
        e.handle(Event::Key(Key::Char('G')));
        e.handle(Event::Key(Key::Char('$')));
        for key in format!(":{command}").chars() {
            e.handle(Event::Key(Key::Char(key)));
        }
        e.handle(Event::Key(Key::Enter));
        let output = e.history_output().expect("count and printed line");
        assert_eq!(output.raw_lines().join("\n"), report, "{command}");
        assert_eq!(e.cursor(), (3, 2), "{command}");
        assert_eq!(e.buffer().text(), text);
        assert!(!e.is_modified());
    }
}

#[test]
fn count_only_inside_global_uses_the_global_report_threshold() {
    for (text, command, cursor, report) in [
        ("a\nk\nk", r"g/k/s/K/\0/gin", (2, 0), None),
        (
            "a\nk\nk\nk",
            r"g/k/s/k/\0/gn",
            (3, 0),
            Some("3 substitutions on 3 lines"),
        ),
    ] {
        let mut e = editor(text);
        let mut effects = e.execute_ex(command);
        while !effects.is_empty() {
            assert_eq!(effects, [rv_engine::Effect::ContinueInput]);
            effects = e.handle(Event::ContinueInput);
        }
        assert_eq!(e.message(), report);
        assert_eq!(e.cursor(), cursor);
        assert_eq!(e.buffer().text(), text);
        assert!(!e.is_modified());
    }
}
#[test]
fn substitute_uses_whole_match_captures_and_literal_quotes() {
    let mut e = editor("ab ab\nab");
    e.execute_ex(r"%s/\(a\)\(b\)/[&]\2\1\&/g");
    assert_eq!(e.buffer().text(), "[ab]ba& [ab]ba&\n[ab]ba&");
    assert_eq!(e.cursor(), (1, 0));
    assert_eq!(
        e.register(RegisterName::new('/').unwrap())
            .unwrap()
            .text
            .as_str(),
        r"\(a\)\(b\)"
    );
    e.handle(Event::Key(Key::Char('u')));
    assert_eq!(e.buffer().text(), "ab ab\nab");
}
#[test]
fn substitute_distinguishes_line_break_nul_and_literal_backslash() {
    let mut e = editor("abc");
    e.execute_ex(r"s/b/\r\n\\\t/");
    assert_eq!(e.buffer().text(), "a\n\0\\\tc");
}
#[test]
fn question_delimiter_unquotes_only_the_pattern_outside_classes() {
    for (text, command, expected, saved_pattern) in [
        ("a? a", r"s?a\??[&]?", "[a?] a", "a?"),
        ("a a?", r"s?\va\??[&]?", "[a] a?", r"\va?"),
        ("a? a", r"s?\Va\??[&]?", "[a?] a", r"\Va?"),
        ("? a", r"s?[a\?]?\?&?", "?? a", r"[a\?]"),
        ("a a?", r"s/a\?/[&]/", "[a] a?", r"a\?"),
    ] {
        let mut e = editor(text);
        e.execute_ex(command);
        assert_eq!(e.buffer().text(), expected, "{command}");
        assert_eq!(
            e.register(RegisterName::new('/').unwrap())
                .unwrap()
                .text
                .as_str(),
            saved_pattern,
            "{command}"
        );
        assert!(e.message().is_none(), "{command}: {:?}", e.message());
    }
}

#[test]
fn repeated_substitute_reuses_the_unquoted_question_pattern() {
    let mut e = editor("a? a\na a?");
    e.execute_ex(r"1s?a\??[&]? | 2s");
    assert_eq!(e.buffer().text(), "[a?] a\na [a?]");
    e.handle(Event::Key(Key::Char('u')));
    assert_eq!(e.buffer().text(), "a? a\na a?");
    e.handle(Event::Key(Key::Char('\u{12}')));
    assert_eq!(e.buffer().text(), "[a?] a\na [a?]");
}

#[test]
fn missing_substitute_history_uses_the_selected_patterns_diagnostic() {
    for (setup, command, code) in [
        ("", "s//Y/", "E35"),
        ("", "s//Y/e", "E35"),
        ("", r"s\/Y/", "E35"),
        ("", r"s\?Y?", "E35"),
        ("", r"s\&Y&e", "E33"),
        ("/b", "s", "E33"),
        ("/b", r"s\&Y&", "E33"),
        ("s/a/X/", r"s\/Y/", "E35"),
        ("s/a/X/", r"s\?Y?", "E35"),
        ("s/a/X/x", "~", "E35"),
        ("s/a/X/x", "s r", "E35"),
    ] {
        let mut e = editor("a b a b");
        if !setup.is_empty() {
            e.execute_ex(setup);
        }
        let previous = e.buffer().text();
        e.execute_ex(command);
        let expected = if code == "E33" {
            "E33: No previous substitute regular expression"
        } else {
            "E35: No previous regular expression"
        };
        assert_eq!(e.message(), Some(expected), "{setup:?}, {command}");
        assert_eq!(e.buffer().text(), previous, "{command}");
    }
}

#[test]
fn typed_substitute_pattern_failures_show_both_diagnostics_until_enter() {
    for (command, primary, preceding) in [
        (
            "s//Y/ | s/a/Z/",
            "E35: No previous regular expression",
            None,
        ),
        (
            r"s\&Y&",
            "E33: No previous substitute regular expression",
            None,
        ),
        (r"s/\(/Y/", r"E54: Unmatched \(", None),
        (
            r"s/a/X/n | s\/Y/",
            "E35: No previous regular expression",
            Some("1 match on 1 line"),
        ),
    ] {
        let mut e = editor("a b");
        for c in format!(":{command}").chars() {
            e.handle(Event::Key(Key::Char(c)));
        }
        e.handle(Event::Key(Key::Enter));
        let output = e.history_output().expect(command);
        let mut expected = preceding.into_iter().collect::<Vec<_>>();
        expected.extend([primary, "E476: Invalid command"]);
        assert_eq!(output.raw_lines(), expected, "{command}");
        assert!(e.command_needs_response(), "{command}");
        assert_eq!(e.buffer().text(), "a b", "{command}");
        e.handle(Event::Key(Key::Enter));
        assert!(!e.command_needs_response(), "{command}");
        e.execute_ex("s/a/Y/");
        assert_eq!(e.buffer().text(), "Y b", "{command}");
    }
}

#[test]
fn typed_substitute_errors_without_a_secondary_diagnostic_do_not_wait() {
    for (command, message) in [
        ("s//Y/e", "E35: No previous regular expression"),
        (r"s\&Y&e", "E33: No previous substitute regular expression"),
        (r"s/\(/Y/e", r"E54: Unmatched \("),
        ("s", "E33: No previous substitute regular expression"),
        ("s/Z/Y/", "E486: Pattern not found: Z"),
    ] {
        let mut e = editor("a b");
        for c in format!(":{command}").chars() {
            e.handle(Event::Key(Key::Char(c)));
        }
        e.handle(Event::Key(Key::Enter));
        assert_eq!(e.message(), Some(message), "{command}");
        assert!(!e.command_needs_response(), "{command}");
        assert_eq!(e.buffer().text(), "a b", "{command}");
    }
}

#[test]
fn invalid_backslash_delimiters_preserve_the_previous_substitution() {
    for command in ["s\\", r"s\xYx", r"s\xYx | s/b/Z/"] {
        let mut e = editor("a b a b");
        e.execute_ex("s/a/X/");
        e.execute_ex(command);
        assert_eq!(
            e.message_bytes(),
            Some(br"E10: \ should be followed by /, ? or &".as_slice()),
            "{command}"
        );
        assert_eq!(e.buffer().text(), "X b a b");
        e.execute_ex("s");
        assert_eq!(e.buffer().text(), "X b X b");
    }
}

#[test]
fn multibyte_substitute_delimiters_consume_the_first_byte() {
    let mut e = editor("a a");
    e.execute_ex("s/a/X/ | s§a©Y\u{82} | set nu");
    assert_eq!(e.buffer().text(), "X a");
    assert_eq!(
        e.previous_substitute_replacement().unwrap().to_bytes(),
        b"\xa9Y"
    );
    assert_eq!(
        e.message_bytes(),
        Some(b"E488: Trailing characters: \x82 | set nu".as_slice())
    );
    assert_eq!(
        e.register(RegisterName::new('/').unwrap())
            .unwrap()
            .text
            .to_bytes(),
        b"a"
    );
}

#[test]
fn raw_substitute_delimiters_allow_a_following_ex_command() {
    let mut e = editor("a a");
    e.execute_ex_text(&rv_engine::ByteText::from_bytes(
        b"s\xffa\xffX\xff | s/a/Y/",
    ));
    assert_eq!(e.buffer().text(), "X Y");
}

#[test]
fn previous_replacement_is_reinterpreted_using_the_current_captures() {
    let mut e = editor("a b");
    e.execute_ex(r"s/\(a\)/[\1]/ | s/\(b\)/~!/");
    assert_eq!(e.buffer().text(), "[a] [b]!");
}
#[test]
fn empty_pattern_reuses_search_and_bare_substitute_repeats_previous() {
    let mut e = editor("a a\na");
    e.execute_ex("s/a/X/ | s");
    assert_eq!(e.buffer().text(), "X X\na");
    e.execute_ex("2s//Y/");
    assert_eq!(e.buffer().text(), "X X\nY");
}
#[test]
fn global_empty_matches_progress_without_matching_the_inserted_text() {
    let mut e = editor("ab");
    e.execute_ex(r"s/\zs/X/g");
    assert_eq!(e.buffer().text(), "XaXb");
}
#[test]
fn expression_replacement_is_rejected_without_evaluating_or_editing() {
    let mut e = editor("abc");
    e.execute_ex(r"s/b/\=system('touch forbidden')/");
    assert_eq!(e.buffer().text(), "abc");
    assert!(e.message().unwrap().contains("式置換"));
}
#[test]
fn count_starts_at_the_last_address_and_case_flags_override_options() {
    let mut e = editor("a\nA\na\na");
    e.execute_ex("1,2s/a/X/i 2");
    assert_eq!(e.buffer().text(), "a\nX\nX\na");
}
#[test]
fn absent_capture_expands_to_empty_and_quoted_tilde_stays_literal() {
    let mut e = editor("ab");
    e.execute_ex(r"s/a/\9\~\q/");
    assert_eq!(e.buffer().text(), "~qb");
}
#[test]
fn substitution_records_first_change_and_count_only_operation_range() {
    let mut e = editor("ab\n  ab\nend");
    e.execute_ex("%s/ab/X/");
    assert_eq!(e.mark('.'), Some(rv_core::Pos { line: 0, byte: 0 }));
    e.execute_ex("s/X/Y/n");
    assert_eq!(e.mark(']'), Some(rv_core::Pos { line: 1, byte: 0 }));
    assert_eq!(e.buffer().text(), "X\n  X\nend");
}
#[test]
fn undo_uses_first_changed_line_even_when_the_original_cursor_is_elsewhere() {
    let mut e = editor("ab\n  ab\nend");
    e.set_cursor(rv_core::Pos { line: 2, byte: 2 });
    e.execute_ex("2s/ab/X/");
    e.handle(Event::Key(Key::Char('u')));
    assert_eq!(e.cursor(), (1, 0));
}
#[test]
fn hash_delimiter_and_quoted_slash_are_kept_in_the_search_history() {
    let mut e = editor("a/b");
    e.execute_ex(r"s/a\/b/X/");
    assert_eq!(
        e.register(RegisterName::new('/').unwrap())
            .unwrap()
            .text
            .as_str(),
        r"a\/b"
    );
    e.execute_ex("s#X#Y#");
    assert_eq!(e.buffer().text(), "Y");
}
#[test]
fn unterminated_replacement_preserves_trailing_spaces() {
    let mut e = editor("a");
    e.execute_ex("s/a/  ");
    assert_eq!(e.buffer().text(), "  ");
}
#[test]
fn all_nine_capture_numbers_use_current_match_bytes() {
    let mut e = editor("abcdefghi");
    e.execute_ex(r"s/\(a\)\(b\)\(c\)\(d\)\(e\)\(f\)\(g\)\(h\)\(i\)/\9\8\7\6\5\4\3\2\1/");
    assert_eq!(e.buffer().text(), "ihgfedcba");
}
#[test]
fn redo_of_split_lines_restores_the_whole_change_range_and_context_mark() {
    let mut e = editor("a a\n  a\nend");
    e.set_cursor(rv_core::Pos { line: 2, byte: 2 });
    e.execute_ex(r"%s/a/\r/g");
    e.handle(Event::Key(Key::Char('u')));
    e.handle(Event::Key(Key::Char('\u{12}')));
    assert_eq!(e.mark('['), Some(rv_core::Pos { line: 0, byte: 0 }));
    assert_eq!(e.mark('\''), Some(rv_core::Pos { line: 2, byte: 0 }));
}
#[test]
fn ampersand_flags_reuse_and_toggle_the_previous_substitute_flags() {
    let mut e = editor("a a\na a");
    e.execute_ex("%s/a/X/g | %s/X/Y/& | %s/Y/Z/&g");
    assert_eq!(e.buffer().text(), "Z Y\nZ Y");
}
#[test]
fn repeat_r_uses_the_last_used_pattern_instead_of_the_previous_substitute() {
    let mut e = editor("a b a b");
    e.execute_ex("s/a/X/");
    e.search_address("b", true, 0).unwrap();
    e.execute_ex("s r");
    assert_eq!(e.buffer().text(), "X X a b");
    e.search_address("a", true, 0).unwrap();
    e.execute_ex("s");
    assert_eq!(e.buffer().text(), "X X a X");
}
#[test]
fn invalid_tail_retains_replacement_and_flags_without_changing_pattern() {
    let mut e = editor("a a a b b");
    e.execute_ex("s/a/X/");
    e.execute_ex("s/b/Y/g BAD");
    assert!(e.message().is_some());
    e.execute_ex("s");
    assert_eq!(e.buffer().text(), "X Y a b b");
    e.execute_ex("s/b/Q/g 0");
    assert!(e.message().is_some());
    e.execute_ex("s//Z/&");
    assert_eq!(e.buffer().text(), "X Y Z b b");
}

#[test]
fn raw_trailing_characters_report_original_bytes_and_keep_replacement_history() {
    let mut e = editor("a a a b b");
    e.execute_ex("s/a/X/");
    e.execute_ex_text(&rv_core::ByteText::from_bytes(b"s/b/Y/g \xff"));
    assert_eq!(e.buffer().text(), "X a a b b");
    assert_eq!(
        e.message_bytes(),
        Some(b"E488: Trailing characters: \xff".as_slice())
    );
    assert_eq!(
        e.presentation_message(),
        Some("E488: Trailing characters: <ff>")
    );
    e.execute_ex("s");
    assert_eq!(e.buffer().text(), "X Y a b b");
}
#[test]
fn count_and_confirmation_flags_are_inherited_without_asking_for_count_only() {
    let mut e = editor("a a");
    e.execute_ex("s/a/X/gnc | s/a/Y/&");
    assert_eq!(e.buffer().text(), "a a");
    assert!(e.message().unwrap().contains("matches"));
    e.execute_ex("s/a/Z/cc");
    assert_eq!(e.buffer().text(), "Z a");
}
#[test]
fn zero_count_with_e_updates_history_without_visiting_any_line() {
    let mut e = editor("a a a b b");
    e.execute_ex("s/a/X/");
    e.execute_ex("s/b/Y/e 0");
    assert!(e.message().is_none());
    assert_eq!(e.buffer().text(), "X a a b b");
    e.execute_ex("s");
    assert_eq!(e.buffer().text(), "X a a Y b");
}
#[test]
fn same_position_substitution_retains_the_previous_context_mark() {
    let mut e = editor("A a a\n  a A\nend");
    e.execute_ex("%s/a/X/g");
    e.execute_ex("%s/[aX]/Y/&");
    assert_eq!(e.mark('\''), Some(rv_core::Pos { line: 0, byte: 0 }));
}
#[test]
fn repeating_substitute_does_not_replace_a_newer_search_register() {
    let mut e = editor("a b a b");
    e.execute_ex("s/a/X/");
    e.search_address("b", true, 0).unwrap();
    e.execute_ex("s r");
    e.search_address("a", true, 0).unwrap();
    e.execute_ex("s");
    assert_eq!(e.buffer().text(), "X X a X");
    assert_eq!(
        e.register(RegisterName::new('/').unwrap())
            .unwrap()
            .text
            .as_str(),
        "a"
    );
}
#[test]
fn bare_repeat_followed_by_a_bar_executes_its_tail() {
    let mut e = editor("a a");
    e.execute_ex("s/a/X/e 0 | s | s | set nu");
    assert_eq!(e.buffer().text(), "X X");
    // Preserve the original nu-tail input while checking an implemented option.
    let mut supported = editor("a a");
    supported.execute_ex("s/a/X/e 0 | s | s | set ic");
    assert_eq!(supported.buffer().text(), "X X");
    assert_eq!(
        supported.option("ic"),
        Some(&rv_engine::OptionValue::Bool(true))
    );
}

#[test]
fn literal_carriage_return_splits_lines_but_quoted_carriage_return_stays_in_the_line() {
    for (replacement, expected) in [("\r", "a\nc"), ("\\\r", "a\rc"), ("\\r", "a\nc")] {
        let mut e = editor("abc");
        e.execute_ex(&format!("s/b/{replacement}/"));
        assert_eq!(e.buffer().text(), expected, "{replacement:?}");
        e.handle(Event::Key(Key::Char('u')));
        assert_eq!(e.buffer().text(), "abc");
        e.handle(Event::Key(Key::Char('\x12')));
        assert_eq!(e.buffer().text(), expected);
    }
}

#[test]
fn backslashed_substitute_delimiters_select_the_search_or_substitute_slot() {
    for (command, expected, pattern) in [
        (r"s\/Y/", "X Y a b", "b"),
        (r"s\?Y?", "X Y a b", "b"),
        (r"s\&Y&", "X b Y b", "a"),
        (r"s\/Y/r", "X b Y b", "a"),
    ] {
        let mut e = editor("a b a b");
        e.set_search_pattern("b".into());
        e.execute_ex("s/a/X/");
        e.execute_ex(command);
        assert_eq!(e.buffer().text(), expected, "{command}: {:?}", e.message());
        assert_eq!(
            e.register(RegisterName::new('/').unwrap()).unwrap().text,
            pattern.into()
        );
    }
}

#[test]
fn reused_pattern_replacements_keep_literal_bars_and_the_following_command() {
    let line = r"s\/[|]/g | set nu";
    let commands = rv_ex::parse_line(line).unwrap();
    assert_eq!(commands.len(), 2);
    assert_eq!(commands[0].arguments, r"\/[|]/g ");
    assert_eq!(commands[1].command.name, "set");
    let mut e = editor("a a");
    e.set_search_pattern("a".into());
    e.execute_ex(line);
    assert_eq!(e.buffer().text(), "[|] [|]");
    assert_eq!(
        e.option("number"),
        Some(&rv_engine::OptionValue::Bool(true))
    );
}

#[test]
fn global_print_positions_the_cursor_before_the_next_substitution_saves_context() {
    let mut e = editor("a b a b\n a b a b\nend");
    e.set_search_pattern("b".into());
    e.execute_ex("s/a/X/g");
    e.execute_ex("g/b/p");
    for _ in 0..8 {
        e.handle(Event::ContinueInput);
    }
    assert!(!e.global_is_active());
    assert_eq!(e.cursor(), (1, 1));
    e.handle(Event::Key(Key::Escape));
    e.execute_ex("%s/b/Y/");
    assert_eq!(e.mark('\''), Some(rv_core::Pos { line: 0, byte: 0 }));
}

#[test]
fn ending_confirmation_preserves_the_virtual_match_cursor_after_the_answer() {
    for answer in [Key::Char('q'), Key::Escape, Key::Char('\x03')] {
        let mut e = editor("ab\nc");
        e.execute_ex("%s/$/-/gc");
        assert_eq!(e.cursor(), (0, 2));
        e.handle(Event::Key(answer));
        assert_eq!(e.cursor(), (0, 2), "{answer:?}");
        assert_eq!(e.buffer().text(), "ab\nc");
    }
    let mut e = editor("ab\nc");
    e.execute_ex("%s/$/-/gc");
    e.handle(Event::Key(Key::Char('y')));
    assert_eq!(e.cursor(), (1, 1));
    e.handle(Event::Key(Key::Char('q')));
    assert_eq!(e.cursor(), (1, 1));
    assert_eq!(e.buffer().text(), "ab-\nc");
}

#[test]
fn counts_crossing_the_signed_int_boundary_clip_at_eof() {
    for (prefix, expected) in [
        ("s/a/X/", "X a\nX a\nX a\nend"),
        ("2s/a/X/", "a a\nX a\nX a\nend"),
        ("1,2s/a/X/", "a a\nX a\nX a\nend"),
    ] {
        for flags in ["", "e"] {
            for count in [2147483646_u64, 2147483647, 2147483648] {
                let mut e = editor("a a\na a\na a\nend");
                e.execute_ex(&format!("{prefix}{flags} {count}"));
                assert_eq!(e.buffer().text(), expected, "{prefix}{flags} {count}");
                e.handle(Event::Key(Key::Char('u')));
                assert_eq!(e.buffer().text(), "a a\na a\na a\nend");
            }
        }
    }
}

#[test]
fn substitute_counts_match_native_long_conversion_and_range_results() {
    let cases = include!("fixtures/substitute_counts_native.rs");
    assert_eq!(cases.len(), 112);
    let mut differences = Vec::new();
    for &(index, keys, text, cursor, search, last_command) in cases {
        let mut e = editor("a a\na a\na a\nend");
        for c in keys.chars() {
            e.handle(Event::Key(if c == '\r' {
                Key::Enter
            } else {
                Key::Char(c)
            }));
        }
        let actual_search = e.special_registers()["/"][0].clone();
        let actual_command = e.special_registers()[":"][0].clone();
        if e.buffer().text() != text
            || e.cursor() != cursor
            || actual_search.as_str() != search
            || actual_command.as_str() != last_command
        {
            differences.push(format!(
                "{index} {keys:?}: text={:?}, cursor={:?}, search={actual_search:?}, command={actual_command:?}; expected text={text:?}, cursor={cursor:?}, search={search:?}, command={last_command:?}",
                e.buffer().text(), e.cursor()
            ));
        }
    }
    assert!(
        differences.is_empty(),
        "{} cases differ:\n{}",
        differences.len(),
        differences.join("\n")
    );
}

#[test]
fn direct_substitution_keeps_empty_range_validation_before_search_history() {
    let mut e = editor("a a\na a\na a\nend");
    let result = e.substitute(0..0, Some("a"), Some("X"), Default::default());
    assert_eq!(result, Err("行番号が範囲外です".into()));
    assert_eq!(e.special_registers()["/"][0], "");
    assert_eq!(e.buffer().text(), "a a\na a\na a\nend");
}

#[test]
fn overflowing_count_without_visited_lines_preserves_flags_and_undo() {
    for readonly in [false, true] {
        for flags in ["", "e", "g", "n", "c"] {
            let initial = "a a\na a\na a\nend";
            let mut e = editor(initial);
            e.set_option("ro", rv_engine::OptionValue::Bool(readonly))
                .unwrap();
            let effects = e.execute_ex(&format!("2s/a/X/{flags} 18446744073709551615"));
            assert!(
                !effects
                    .iter()
                    .any(|effect| matches!(effect, rv_engine::Effect::WarnReadonly { .. })),
                "{readonly} {flags}: {effects:?}"
            );
            assert!(!e.command_needs_response(), "{readonly} {flags}");
            assert_eq!(e.buffer().text(), initial, "{readonly} {flags}");
            assert_eq!(e.cursor(), (0, 0));
            assert_eq!(e.special_registers()["/"][0], "a");
            assert_eq!(
                e.message_keeps_text_cursor(),
                flags != "e",
                "{readonly} {flags}"
            );
            let options = e.previous_substitute_options();
            assert_eq!(options.suppress_error, flags == "e");
            assert_eq!(options.global, flags == "g");
            assert_eq!(options.count_only, flags == "n");
            assert_eq!(options.confirm, flags == "c");
            assert_eq!(
                e.message().is_none(),
                flags == "e",
                "{readonly} {flags}: {:?}",
                e.message()
            );
            let undo_effects = e.handle(Event::Key(Key::Char('u')));
            if let [rv_engine::Effect::WarnReadonly { request }] = undo_effects.as_slice() {
                e.handle(Event::ReadonlyWarningDone {
                    request: *request,
                    interrupted: false,
                });
            } else {
                assert!(
                    undo_effects.is_empty(),
                    "{readonly} {flags}: {undo_effects:?}"
                );
            }
            assert_eq!(e.buffer().text(), initial);
            e.set_option("ro", rv_engine::OptionValue::Bool(false))
                .unwrap();
            e.execute_ex("s/a/~/");
            assert_eq!(e.buffer().text(), "X a\na a\na a\nend");
            e.handle(Event::Key(Key::Char('u')));
            assert_eq!(e.buffer().text(), initial);
        }
    }
}

#[test]
fn ordinary_typed_substitution_retains_its_native_count_report_at_the_text_cursor() {
    let mut e = editor("a a\na a\na a\nend");
    for c in ":s/a/X/ 9999999999999999999999999".chars() {
        e.handle(Event::Key(Key::Char(c)));
    }
    e.handle(Event::Key(Key::Enter));
    assert_eq!(e.buffer().text(), "X a\nX a\nX a\nend");
    assert_eq!(e.cursor(), (2, 0));
    assert_eq!(e.message(), Some("3 substitutions on 3 lines"));
    assert!(e.message_keeps_text_cursor());
}

#[test]
fn substitute_count_diagnostics_and_single_reports_match_native_text_cursor() {
    let cases = include!("fixtures/substitute_count_messages_native.rs");
    assert_eq!(cases.len(), 51);
    let mut differences = Vec::new();
    for &(index, keys, message) in cases {
        let mut e = editor("a a\na a\na a\nend");
        for c in keys.chars() {
            e.handle(Event::Key(if c == '\r' {
                Key::Enter
            } else {
                Key::Char(c)
            }));
        }
        if e.message() != Some(message) || !e.message_keeps_text_cursor() {
            differences.push(format!(
                "{index} {keys:?}: {:?}, text_cursor={}; expected {message:?}",
                e.message(),
                e.message_keeps_text_cursor()
            ));
        }
    }
    assert!(
        differences.is_empty(),
        "{} differences:\n{}",
        differences.len(),
        differences.join("\n")
    );
}

#[test]
fn substitute_count_success_before_error_retains_both_lines_until_enter() {
    let cases = include!("fixtures/substitute_counts_native.rs");
    for index in [26, 46, 66] {
        let keys = cases[index].1;
        let mut e = editor("a a\na a\na a\nend");
        for c in keys.chars() {
            e.handle(Event::Key(if c == '\r' {
                Key::Enter
            } else {
                Key::Char(c)
            }));
        }
        let output = e
            .history_output()
            .expect("Native waits for Enter after both reports");
        assert_eq!(
            output.raw_lines(),
            &["4 substitutions on 2 lines", "E486: Pattern not found: a"],
            "{index}"
        );
        assert!(output.retains_visible_body());
        assert!(e.command_needs_response());
        assert_eq!(e.buffer().text(), cases[index].2);
        e.handle(Event::Key(Key::Enter));
        assert!(!e.command_needs_response());
        assert!(e.message().is_none());
        e.handle(Event::Key(Key::Char('u')));
        assert_eq!(e.buffer().text(), "a a\na a\na a\nend");
    }
}

#[test]
fn nomagic_substitution_keeps_pattern_and_replacement_modes_separate() {
    let mut e = Editor::with_text("origin\na1b\na.b\na2b\na.b\nend".into())
        .with_ex_handler(Rc::new(rv_ex::Executor));
    e.execute_ex("set nomagic | 1s/a.b/Y/e | set magic | %&");
    assert_eq!(e.buffer().text(), "origin\na1b\nY\na2b\nY\nend");

    let mut e =
        Editor::with_text("a1b\na.b\na.b\na.b".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    e.execute_ex(r"set nomagic | 2s/a.b/\&X/ | 3s/a.b/~/ | 4s/a.b/\~/");
    assert_eq!(e.buffer().text(), "a1b\na.bX\n~\n~");
}

#[test]
fn gdefault_sets_the_initial_global_flag_and_preserves_explicitly_reused_flags() {
    for (commands, expected) in [
        ("set gd | 1s/a/X/", "X X X\na A a b b"),
        ("set gd | 1s/a/X/g", "X a a\na A a b b"),
        ("set gd | 1s/a/X/gg", "X X X\na A a b b"),
        ("set gd | 1s/a/X/g | 2s", "X a a\nX A X b b"),
        ("set gd | 1s/a/X/g | 2&&", "X a a\nX A a b b"),
        ("set gd | 1s/a/X/ | set nogd | 2&&", "X X X\nX A X b b"),
        ("1s/a/X/ | set gdefault | 2&&", "X a a\nX A a b b"),
    ] {
        let mut e = editor("a a a\na A a b b");
        e.execute_ex(commands);
        assert_eq!(e.buffer().text(), expected, "{commands}: {:?}", e.message());
    }
}

#[test]
fn edcompatible_remembers_only_global_and_confirmation_without_ampersand() {
    for (commands, expected) in [
        ("set ed | 1s/a/X/g | 2s", "X X X\nX A X b b"),
        ("set ed | 1s/a/X/g | 2s/a/Y/g", "X X X\nY A a b b"),
        ("set ed | 1s/a/X/g | 2s/b/Y/", "X X X\na A a Y Y"),
        ("set ed gd | 1s/a/X/", "X a a\na A a b b"),
        ("set gd | 1s/a/X/ | set ed nogd | 2s", "X X X\nX A X b b"),
        ("set ed | 1s/a/X/g | set noed | 2s", "X X X\nX A a b b"),
        ("set ed | 1s/a/X/gn | 2s/a/Y/", "a a a\nY A Y b b"),
        ("set ed | 1s/a/X/gi | 2s/a/Y/", "X X X\nY A Y b b"),
    ] {
        let mut e = editor("a a a\na A a b b");
        e.execute_ex(commands);
        assert_eq!(e.buffer().text(), expected, "{commands}: {:?}", e.message());
    }
}

#[test]
fn cpoptions_slash_reuses_the_previous_replacement_only_for_a_bare_percent() {
    for (commands, expected) in [
        ("1s/a/%/", "% a a\na A a b b"),
        ("1s/a/X/ | set cpo+=/ | 2s/a/%/", "X a a\nX A a b b"),
        (
            r"1s/\(a\)/[\1]/ | set cpo+=/ | 2s/\(b\)/%/g",
            "[a] a a\na A a [b] [b]",
        ),
        (
            "1s/a/<&>/ | set cpo+=/ | 2s/b/%/g",
            "<a> a a\na A a <b> <b>",
        ),
        ("1s/a/%/ | set cpo+=/ | 2s/a/%/g", "% a a\n% A % b b"),
        (r"1s/a/X/ | set cpo+=/ | 2s/a/\%/g", "X a a\n% A % b b"),
        ("1s/a/X/ | set cpo+=/ | 2s/a/%%/g", "X a a\n%% A %% b b"),
        ("1s/a// | set cpo+=/ | 2s/a/%/g", " a a\n A  b b"),
        ("1s/a/X/g | set cpo+=/ | 2s/b/%/&", "X X X\na A a X X"),
        ("1s/a/X/ | set cpo+=/ | 2s/a/%/ | 2s", "X a a\nX A X b b"),
        (
            "1s/a/X/ | set cpo+=/ | set cpo-=/ | 2s/a/%/",
            "X a a\n% A a b b",
        ),
        (
            "1s/a/X/ | 1s/a/~!/ | set cpo+=/ | 2s/a/%/",
            "X X! a\nX!! A a b b",
        ),
    ] {
        let mut e = editor("a a a\na A a b b");
        e.execute_ex(commands);
        assert_eq!(e.buffer().text(), expected, "{commands}: {:?}", e.message());
    }
}

#[test]
fn cpoptions_slash_requires_previous_replacement_even_with_count_or_suppress_flags() {
    for suffix in ["", "n", "e"] {
        let mut e = editor("a a");
        e.execute_ex(&format!("set cpo+=/ | s/a/%/{suffix}"));
        assert_eq!(
            e.message(),
            Some("E33: No previous substitute regular expression")
        );
        assert_eq!(e.buffer().text(), "a a");
        assert_eq!(e.register(RegisterName::new('/').unwrap()), None);
    }
}

#[test]
fn cpoptions_slash_can_select_the_empty_newline_join_path() {
    let mut e = editor("a a a\na A a b b");
    e.execute_ex("1s/a// | set cpo+=/");
    e.execute_ex(r"1s/\n/%/g");
    assert_eq!(e.buffer().text(), " a aa A a b b");
    assert_eq!(e.cursor(), (0, 4));
}
