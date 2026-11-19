use rv_engine::{CommandLineCompletion, Editor, Event, ExHandler, Key};
use std::rc::Rc;
fn editor() -> Editor {
    let mut e = Editor::with_text("alpha\n".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    for command in [
        "nmap zNormal noop",
        "imap zInsert noop",
        "nmap <buffer> zBuffer noop",
    ] {
        e.execute_ex(command);
    }
    e
}
fn input(e: &mut Editor, text: &str) {
    for c in text.chars() {
        e.handle(Event::Key(Key::Char(c)));
    }
}
#[test]
fn mapping_completion_uses_all_modes_and_separates_buffer_scope() {
    let e = editor();
    for (prefix, start, wanted) in [
        ("nmap z", 5, vec!["zInsert", "zNormal"]),
        ("nunmap z", 7, vec!["zNormal"]),
        ("nmap <buffer> z", 14, vec!["zBuffer"]),
        ("nmap <silent><buffer>z", 21, vec!["zBuffer"]),
    ] {
        let CommandLineCompletion::Matches {
            start: actual,
            matches,
        } = rv_ex::Executor.complete_command_line(&e, prefix)
        else {
            panic!("missing candidates: {prefix}")
        };
        assert_eq!(actual, start, "{prefix}");
        assert_eq!(
            matches.iter().map(|s| s.as_str()).collect::<Vec<_>>(),
            wanted,
            "{prefix}"
        );
    }
}
#[test]
fn missing_mapping_candidates_and_invalid_forced_modes_accept_literal_trigger() {
    for prefix in ["nmap missing", "nmap! z", "noremap! z", "nmap zNormal rhs"] {
        let mut e = editor();
        input(&mut e, &format!(":{prefix}\t"));
        assert_eq!(
            e.command_line(),
            Some(format!("{prefix}\t").as_str()),
            "{prefix}"
        );
    }
}
#[test]
fn mapping_candidates_cycle_and_preserve_suffix() {
    let mut e = editor();
    input(&mut e, ":nmap z");
    for wanted in ["nmap zInsert", "nmap zNormal", "nmap z", "nmap zInsert"] {
        input(&mut e, "\t");
        assert_eq!(e.command_line(), Some(wanted));
    }
    e.handle(Event::Key(Key::Escape));
    input(&mut e, ":nmap zXYZ");
    for _ in 0..3 {
        e.handle(Event::Key(Key::Left));
    }
    input(&mut e, "\t");
    assert_eq!(e.command_line(), Some("nmap zInsertXYZ"));
}
#[test]
fn mapping_completion_keeps_hidden_aliases_and_quoted_whitespace() {
    let mut e = editor();
    e.execute_ex("nmap <C-A> noop");
    e.execute_ex("nmap a<Space>b noop");
    for (prefix, wanted) in [
        ("nmap <C-", "<C-A>"),
        ("nmap \x01", "\x01"),
        ("nmap a", "a\x16 b"),
    ] {
        let CommandLineCompletion::Matches { matches, .. } =
            rv_ex::Executor.complete_command_line(&e, prefix)
        else {
            panic!("missing candidates: {prefix}")
        };
        assert_eq!(matches.len(), 1, "{prefix}");
        assert_eq!(matches[0].as_str(), wanted, "{prefix}");
    }
}

#[test]
fn invalid_mapping_regex_reports_the_native_error_and_keeps_the_literal_trigger() {
    let mut e = editor();
    input(&mut e, ":nmap [z-a]\t");
    assert_eq!(e.command_line(), Some("nmap [z-a]\t"));
    assert_eq!(e.message(), Some("E944: Reverse range in character class"));
}

#[test]
fn mapping_lhs_completion_uses_the_magic_option() {
    let mut e = editor();
    e.execute_ex("nmap a.b noop | nmap a1b noop");
    for (option, expected) in [("magic", vec!["a.b", "a1b"]), ("nomagic", vec!["a.b"])] {
        e.execute_ex(&format!("set {option}"));
        let CommandLineCompletion::Matches { matches, .. } =
            rv_ex::Executor.complete_command_line(&e, "nmap a.b")
        else {
            panic!("missing candidates for {option}");
        };
        assert_eq!(
            matches
                .iter()
                .map(|candidate| candidate.as_str())
                .collect::<Vec<_>>(),
            expected
        );
    }
}

#[test]
fn cpoptions_controls_mapping_candidate_quoting() {
    let mut e = editor();
    for command in [
        "nmap a<Space>b noop",
        "nmap a<Bslash>b noop",
        "nmap a<lt>b noop",
        "nmap <Up> noop",
    ] {
        e.execute_ex(command);
    }
    for (flags, expected) in [
        ("aABceFs", ["a\x16 b", "a\x16<b", "a\\b"]),
        ("aAceFs", ["a\\ b", "a\\<b", "a\\\\b"]),
        ("aABceFs<", ["a\x16 b", "a<b", "a\\b"]),
        ("aAceFs<", ["a<b", "a\\ b", "a\\\\b"]),
    ] {
        e.execute_ex(&format!("set cpo={flags}"));
        let CommandLineCompletion::Matches { matches, .. } =
            rv_ex::Executor.complete_command_line(&e, "nmap a")
        else {
            panic!("missing candidates for {flags}");
        };
        assert_eq!(
            matches.iter().map(|m| m.as_str()).collect::<Vec<_>>(),
            expected
        );
    }
    for input in ["nmap <U", "nmap <special><U"] {
        assert!(matches!(
            rv_ex::Executor.complete_command_line(&e, input),
            CommandLineCompletion::Literal
        ));
    }
}
