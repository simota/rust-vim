use rv_core::{ByteText, FileOptions, Loaded, Pos};
use rv_engine::{Editor, Effect, Event, RegisterName};
use std::rc::Rc;
const SOURCE: &[u8] = b"start\n\xc3\xbf\n\xc3\xbf\xcc\x81\n\xed\xa0\x80\n\xf4\x90\x80\x80\n\xf8\x88\x80\x80\x80\n\xfd\xbf\xbf\xbf\xbf\xbf\nlast";
const CASES: &[(&[u8], &[usize], &str)] = &[
    (b"\xff", &[1, 2], "<ff>"),
    (b"\xc3\xbf", &[1], "ÿ"),
    (b"\xed\xa0\x80", &[3], "<d800>"),
    (b"\xf4\x90\x80\x80", &[4], "�"),
    (b"\xf8\x88\x80\x80\x80", &[5], ""),
    (b"\xfd\xbf\xbf\xbf\xbf\xbf", &[6], ""),
];
fn editor() -> Editor {
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    let effects = editor.open_file("input".into());
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    editor.handle(Event::FileLoaded {
        request: *request,
        result: Ok(Loaded {
            text: ByteText::from_bytes(SOURCE),
            options: FileOptions::default(),
            meta: None,
            readonly: false,
            recovery: None,
            roundtrip_warning: false,
        }),
    });
    editor.set_cursor(Pos::default());
    editor
}
fn search(editor: &Editor) -> Vec<u8> {
    editor
        .register(RegisterName::new('/').unwrap())
        .map_or_else(Vec::new, |register| register.text.to_bytes())
}
fn run(editor: &mut Editor, bytes: &[u8]) {
    let mut effects = editor.execute_ex_text(&ByteText::from_bytes(bytes));
    for _ in 0..1000 {
        if !effects.contains(&Effect::ContinueInput) {
            return;
        }
        effects = editor.handle(Event::ContinueInput);
    }
    panic!("global did not finish");
}
fn expected(selected: &[usize], keep: bool) -> Vec<u8> {
    SOURCE
        .split(|b| *b == b'\n')
        .enumerate()
        .filter_map(|(i, row)| (selected.contains(&i) == keep).then_some(row))
        .collect::<Vec<_>>()
        .join(&b'\n')
}
#[test]
fn global_and_vglobal_preserve_native_patterns_and_select_the_native_lines() {
    for &(pattern, selected, _) in CASES {
        for (name, keep) in [(b"g".as_slice(), false), (b"v".as_slice(), true)] {
            let mut e = editor();
            run(&mut e, &[name, b"/", pattern, b"/delete"].concat());
            assert_eq!(
                e.buffer().snapshot().byte_text().to_bytes(),
                expected(selected, keep),
                "{pattern:?} {name:?}"
            );
            assert_eq!(search(&e), pattern);
        }
    }
}
#[test]
fn empty_global_and_substitute_patterns_reuse_the_original_search_bytes() {
    for &(pattern, selected, _) in CASES {
        let mut e = editor();
        e.set_search_pattern_text(ByteText::from_bytes(pattern));
        run(&mut e, b"g//delete");
        assert_eq!(
            e.buffer().snapshot().byte_text().to_bytes(),
            expected(selected, false)
        );
        assert_eq!(search(&e), pattern);
        let mut e = editor();
        e.set_search_pattern_text(ByteText::from_bytes(pattern));
        run(&mut e, b"%s//X/g");
        let lines = SOURCE
            .split(|b| *b == b'\n')
            .enumerate()
            .map(|(i, row)| {
                if selected.contains(&i) {
                    b"X".as_slice()
                } else {
                    row
                }
            })
            .collect::<Vec<_>>();
        assert_eq!(
            e.buffer().snapshot().byte_text().to_bytes(),
            lines.join(&b'\n')
        );
        assert_eq!(search(&e), pattern);
    }
}
#[test]
fn an_explicit_native_substitute_pattern_is_shared_with_global() {
    for &(pattern, selected, _) in CASES {
        let mut e = editor();
        run(&mut e, &[b"%s/", pattern, b"/X/n"].concat());
        assert_eq!(e.buffer().snapshot().byte_text().to_bytes(), SOURCE);
        assert_eq!(search(&e), pattern);
        run(&mut e, b"g\\&delete");
        assert_eq!(
            e.buffer().snapshot().byte_text().to_bytes(),
            expected(selected, false)
        );
        assert_eq!(search(&e), pattern);
    }
}
#[test]
fn native_pattern_diagnostics_keep_native_bytes_and_native_display() {
    for &(pattern, _, display) in CASES {
        let missing = [pattern, b"missing"].concat();
        let mut e = editor();
        run(&mut e, &[b"g/".as_slice(), &missing, b"/delete"].concat());
        assert_eq!(
            e.presentation_message(),
            Some(format!("Pattern not found: {display}missing").as_str())
        );
        assert_eq!(search(&e), missing);
        assert!(e.message_keeps_text_cursor());
        let mut e = editor();
        run(&mut e, &[b"%s/".as_slice(), &missing, b"/X/g"].concat());
        assert_eq!(
            e.message_bytes().unwrap(),
            [b"E486: Pattern not found: ".as_slice(), &missing].concat()
        );
        assert_eq!(
            e.presentation_message(),
            Some(format!("E486: Pattern not found: {display}missing").as_str())
        );
        assert_eq!(search(&e), missing);
        assert_eq!(e.buffer().snapshot().byte_text().to_bytes(), SOURCE);
    }
}
#[test]
fn explicit_native_patterns_replace_the_native_lines() {
    for &(pattern, selected, _) in CASES {
        let mut e = editor();
        run(&mut e, &[b"%s/", pattern, b"/X/g"].concat());
        let expected = SOURCE
            .split(|b| *b == b'\n')
            .enumerate()
            .map(|(i, row)| {
                if selected.contains(&i) {
                    b"X".as_slice()
                } else {
                    row
                }
            })
            .collect::<Vec<_>>()
            .join(&b'\n');
        assert_eq!(e.buffer().snapshot().byte_text().to_bytes(), expected);
        assert_eq!(search(&e), pattern);
    }
}
#[test]
fn native_substitute_errors_keep_bytes_after_an_option_report_and_stop_the_bar() {
    for &(pattern, _, display) in CASES {
        let mut e = editor();
        run(
            &mut e,
            &[b"set report? | %s/", pattern, b"missing/X/g | delete"].concat(),
        );
        assert_eq!(
            e.message_bytes().unwrap(),
            [
                b"  report=2\nE486: Pattern not found: ".as_slice(),
                pattern,
                b"missing"
            ]
            .concat()
        );
        assert_eq!(
            e.presentation_message(),
            Some(format!("  report=2\nE486: Pattern not found: {display}missing").as_str())
        );
        assert_eq!(e.buffer().snapshot().byte_text().to_bytes(), SOURCE);
    }
}
#[test]
fn native_patterns_do_not_enable_raw_flags() {
    for &(pattern, _, _) in CASES
        .iter()
        .filter(|(pattern, _, _)| !pattern.is_ascii() && *pattern != b"\xc3\xbf")
    {
        for prefix in [b"%s/start/X/".as_slice(), b"& ", b"~ "] {
            for initialized in [false, true] {
                let mut e = editor();
                if initialized {
                    run(&mut e, b"s/start/start/");
                }
                let previous_search = search(&e);
                run(&mut e, &[prefix, pattern].concat());
                let diagnostic = if initialized || prefix.starts_with(b"%s") {
                    [b"E488: Trailing characters: ".as_slice(), pattern].concat()
                } else {
                    b"E33: No previous substitute regular expression".to_vec()
                };
                assert_eq!(e.message_bytes(), Some(diagnostic.as_slice()));
                assert_eq!(e.buffer().snapshot().byte_text().to_bytes(), SOURCE);
                assert_eq!(search(&e), previous_search);
            }
        }
    }
}
#[test]
fn a_completed_ex_delete_clears_the_command_echo() {
    for (command, keeps_echo) in [
        ("2delete", false),
        ("g/start/delete", false),
        ("g/start/set nonu", true),
        ("g/start/copy$", true),
        ("g/start/yank", true),
    ] {
        let mut e = editor();
        for c in format!(":{command}").chars() {
            e.handle(Event::Key(rv_engine::Key::Char(c)));
        }
        let mut effects = e.handle(Event::Key(rv_engine::Key::Enter));
        for _ in 0..1000 {
            if !effects.contains(&Effect::ContinueInput) {
                break;
            }
            effects = e.handle(Event::ContinueInput);
        }
        assert_eq!(
            e.completed_command_line_echo().is_some(),
            keeps_echo,
            "{command}"
        );
    }
}

struct ReplacementPositive {
    name: &'static str,
    command: &'static [u8],
    expected: &'static [u8],
    register: &'static [u8],
    cursor: (usize, usize),
}
include!("fixtures/native_replacement_guard_positives.rs");
#[test]
fn native_patterns_and_replacements_use_the_original_source_slices() {
    assert_eq!(REPLACEMENT_POSITIVES.len(), 10);
    for case in REPLACEMENT_POSITIVES {
        let mut e = editor();
        run(&mut e, case.command);
        assert_eq!(
            e.buffer().snapshot().byte_text().to_bytes(),
            case.expected,
            "{} buffer",
            case.name
        );
        let (line, byte) = e.cursor();
        let column = e.buffer().native_byte_column(Pos { line, byte }).unwrap();
        assert_eq!((line + 1, column + 1), case.cursor, "{} cursor", case.name);
        assert_eq!(search(&e), case.register, "{} register", case.name);
    }
}
