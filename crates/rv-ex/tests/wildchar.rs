use rv_engine::{CommandLineCompletion, Editor, Event, ExHandler, Key, OptionValue};
use std::rc::Rc;
type ValueCase<'a> = (&'a str, i64, &'a [u8], &'a [u8], &'a str);
fn editor() -> Editor {
    Editor::with_text("alpha\nnext\nlast".into()).with_ex_handler(Rc::new(rv_ex::Executor))
}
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
fn wildchar_values_errors_queries_and_current_candidates_match_native_bytes() {
    let cases: &[ValueCase<'_>] = include!("fixtures/wildchar_values.rs");
    assert_eq!(cases.len(), 94);
    verify_values(cases);
}
#[test]
fn extended_wildchar_values_keep_key_ids_and_numeric_widths() {
    let cases: &[ValueCase<'_>] = include!("fixtures/wildchar_extended_values.rs");
    assert_eq!(cases.len(), 681);
    verify_values(cases);
}

#[test]
fn wildchar_termcap_aliases_follow_native_lookup_and_modifier_rules() {
    let cases = [
        ("wc", "<t_ku>", *b"ku", -30059, None, false),
        (
            "wc",
            "<*t_ku>",
            *b"ku",
            -30059,
            Some(b"UP".as_slice()),
            false,
        ),
        (
            "wc",
            "<S-t_ku>",
            *b"ku",
            -1277,
            Some(b"UP".as_slice()),
            false,
        ),
        ("wc", "<C-t_ku>", *b"ku", 9, Some(b"UP".as_slice()), true),
        (
            "wc",
            "<*t_kuextra>",
            *b"ku",
            -30059,
            Some(b"UP".as_slice()),
            false,
        ),
        (
            "wcm",
            "<*t_ku_extra>",
            *b"ku",
            -30059,
            Some(b"UP".as_slice()),
            false,
        ),
        ("wcm", "<*t_ku-extra>", *b"ku", 0, None, false),
        ("wc", "<t_zz>", *b"zz", -31354, None, false),
        ("wc", "<*t_zz>", *b"zz", 9, None, true),
        ("wcm", "<*t_zz>", *b"zz", 0, None, false),
        (
            "wc",
            "<*t_ce>",
            *b"ce",
            -25955,
            Some(b"CLEAR".as_slice()),
            false,
        ),
        ("wc", "<*t_Co>", *b"Co", 9, None, true),
    ];
    for (option, input, code, value, registered, error) in cases {
        let mut editor = editor();
        editor.set_terminal_code_profile([], [(*b"ku", b"UP".as_slice())]);
        editor.set_terminal_output_profile([(*b"ce", b"CLEAR".as_slice()), (*b"Co", b"256")]);
        editor.execute_ex("set wcm=19");
        let command = format!("set {option}={input}");
        editor.execute_script_ex_from(&command, std::path::Path::new("init.vim"), 1);
        assert_eq!(
            editor.option(option),
            Some(&OptionValue::Int(value)),
            "{command}"
        );
        assert_eq!(editor.terminal_code(code), registered, "{command}");
        let diagnostic = format!("E474: Invalid argument: {option}={input}");
        assert_eq!(
            editor.message(),
            error.then_some(diagnostic.as_str()),
            "{command}"
        );
    }
}

#[test]
fn wildchar_missing_termcap_entries_report_before_the_option_error() {
    let mut editor = editor();
    input(&mut editor, ":set wc=<*t_zz>|set nu\r");
    assert_eq!(
        editor
            .history_output()
            .expect("two diagnostics")
            .raw_lines(),
        [
            "E436: No \"zz\" entry in termcap",
            "E474: Invalid argument: wc=<*t_zz>",
        ]
    );
    assert_eq!(editor.option("wc"), Some(&OptionValue::Int(9)));
    assert_eq!(editor.option("nu"), Some(&OptionValue::Bool(false)));
}

#[test]
fn wildcharm_lookup_error_survives_option_expansion_and_stops_the_ex_tail() {
    let mut editor = editor();
    input(&mut editor, ":set wcm=<*t_zz> shell=$SHELL nu | set sw=7");
    let effects = editor.handle(Event::Key(Key::Enter));
    let [rv_engine::Effect::ExpandOption { request, .. }] = effects.as_slice() else {
        panic!("expected shell option expansion: {effects:?}");
    };
    editor.handle(Event::OptionExpanded {
        request: *request,
        result: Ok("/bin/sh".into()),
    });
    assert_eq!(editor.message(), Some("E436: No \"zz\" entry in termcap"));
    assert_eq!(editor.option("wcm"), Some(&OptionValue::Int(0)));
    assert_eq!(
        editor.option("shell"),
        Some(&OptionValue::Str("/bin/sh".into()))
    );
    assert_eq!(editor.option("nu"), Some(&OptionValue::Bool(true)));
    assert_eq!(editor.option("sw"), Some(&OptionValue::Int(8)));
}
fn verify_values(cases: &[ValueCase<'_>]) {
    for &(command, value, query, candidate, error) in cases {
        let mut editor = editor();
        editor.execute_ex(command);
        let name = if command.starts_with("set wcm") {
            "wcm"
        } else {
            "wc"
        };
        assert_eq!(
            editor.option(name),
            Some(&OptionValue::Int(value)),
            "{command}"
        );
        assert_eq!(
            editor.message(),
            error.strip_prefix("Vim(set):"),
            "{command}"
        );
        editor.execute_ex(&format!("set {name}?"));
        assert_eq!(editor.message_bytes(), Some(query), "{command}");
        let prefix = format!("set {name}=");
        let CommandLineCompletion::Matches { start, matches } =
            rv_ex::Executor.complete_command_line(&editor, &prefix)
        else {
            panic!("missing current value: {command}")
        };
        assert_eq!(start, prefix.len());
        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0].to_bytes(), candidate, "{command}");
    }
}
#[test]
fn configured_wildchar_replaces_tab_as_the_typed_completion_trigger() {
    let mut editor = editor();
    editor.execute_ex("set wc=90");
    input(&mut editor, ":wrZ");
    assert_eq!(editor.command_line(), Some("write"));
    input(&mut editor, "\x1b:wr\t");
    assert_eq!(editor.command_line(), Some("wr\t"));
}
#[test]
fn wildchar_and_wildcharm_distinguish_generated_mapping_keys() {
    for (command, expected) in [("set wc=90", "wrZ"), ("set wcm=90", "write")] {
        let mut editor = editor();
        editor.execute_ex(command);
        editor.execute_ex("cnoremap x Z");
        input(&mut editor, ":wrx");
        assert_eq!(editor.command_line(), Some(expected), "{command}");
    }
}
#[test]
fn special_wildchar_keys_and_escape_pair_follow_native_command_paths() {
    for (setting, key, prefix, expected) in [
        ("<F1>", Key::from_terminal_code(*b"k1", 0), "wr", "write"),
        ("<S-Tab>", Key::from_terminal_code(*b"kB", 0), "se", "set"),
        ("<Esc>", Key::Escape, "wr", "write"),
    ] {
        let mut editor = editor();
        editor.execute_ex(&format!("set wc={setting}"));
        input(&mut editor, &format!(":{prefix}"));
        editor.handle(Event::Key(key));
        assert_eq!(editor.command_line(), Some(expected), "{setting}");
        if key == Key::Escape {
            editor.handle(Event::Key(Key::Escape));
            assert_eq!(editor.command_line(), None);
        }
    }
}
#[test]
fn generated_wildchar_ends_a_cycle_while_wildcharm_keeps_cycling() {
    for (setting, expected) in [("wc", "setZ"), ("wcm", "setfiletype")] {
        let mut editor = editor();
        editor.execute_ex(&format!("set {setting}=90"));
        editor.execute_ex("cnoremap x Z");
        input(&mut editor, ":seZx");
        assert_eq!(editor.command_line(), Some(expected), "{setting}");
    }
}

#[test]
fn command_finish_keys_take_precedence_over_completion() {
    for (setting, key) in [("wc=13", '\r'), ("wcm=13", '\r'), ("wc=10", '\n')] {
        let mut editor = editor();
        editor.execute_ex(&format!("set {setting}"));
        input(&mut editor, &format!(":wr{key}"));
        assert_eq!(editor.command_line(), None, "{setting}");
        assert_eq!(
            editor
                .register(rv_engine::RegisterName::new(':').unwrap())
                .unwrap()
                .text
                .to_bytes(),
            b"wr"
        );
    }
    let mut editor = editor();
    editor.execute_ex("set wcm=27 | cnoremap x <Esc>");
    input(&mut editor, ":wrx");
    assert_eq!(editor.command_line(), None);
    assert_eq!(
        editor
            .register(rv_engine::RegisterName::new(':').unwrap())
            .unwrap()
            .text
            .to_bytes(),
        b"wr"
    );
}

#[test]
fn modified_tab_normalizes_to_the_same_completion_key_as_terminal_backtab() {
    let backtab = Key::Modified {
        character: '\t',
        modifiers: 2,
    };
    let mut editor = editor();
    input(&mut editor, ":se\t\t");
    assert_eq!(editor.command_line(), Some("setfiletype"));
    editor.handle(Event::Key(backtab));
    assert_eq!(editor.command_line(), Some("set"));
    editor.handle(Event::Interrupt);
    editor.execute_ex("set wc=<S-Tab>");
    input(&mut editor, ":set report=2");
    editor.handle(Event::Key(backtab));
    assert_eq!(editor.command_line(), Some("set report=2<S-Tab>"));
}

#[test]
fn executing_current_candidates_preserves_native_byte_parsing_and_errors() {
    type CandidateCase<'a> = (&'a str, &'a [u8], i64, &'a [u8], &'a [u8]);
    let cases: &[CandidateCase<'_>] = include!("fixtures/wildchar_candidate_execution.rs");
    assert_eq!(cases.len(), 775);
    for &(setup, command, value, error, query) in cases {
        let mut editor = editor();
        editor.execute_ex(setup);
        editor.execute_ex_text(&rv_engine::ByteText::from_bytes(command));
        let name = if setup.starts_with("set wcm") {
            "wcm"
        } else {
            "wc"
        };
        assert_eq!(
            editor.option(name),
            Some(&OptionValue::Int(value)),
            "{setup}"
        );
        assert_eq!(
            editor.message_bytes(),
            if error.is_empty() { None } else { Some(error) },
            "{setup}"
        );
        editor.execute_ex(&format!("set {name}?"));
        assert_eq!(editor.message_bytes(), Some(query), "{setup}");
    }
}
