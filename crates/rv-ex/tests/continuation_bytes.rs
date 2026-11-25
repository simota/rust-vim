use rv_core::{ByteText, Loaded};
use rv_engine::{Editor, Effect, Event, Key, OptionValue};
use std::{os::unix::ffi::OsStrExt, rc::Rc};
fn editor() -> Editor {
    Editor::with_text("alpha\nnext\nlast".into()).with_ex_handler(Rc::new(rv_ex::Executor))
}
fn run(e: &mut Editor, bytes: &[u8]) -> Vec<Effect> {
    e.execute_ex_text(&ByteText::from_bytes(bytes))
}
fn value(e: &Editor) -> Vec<u8> {
    let OptionValue::Str(v) = e.option("srr").unwrap() else {
        panic!("string")
    };
    v.as_bytes().to_vec()
}
fn drain(e: &mut Editor, mut effects: Vec<Effect>) -> Vec<Effect> {
    let mut other = Vec::new();
    for _ in 0..100 {
        if effects.is_empty() {
            return other;
        }
        let mut next = Vec::new();
        for effect in effects {
            if effect == Effect::ContinueInput {
                next.extend(e.handle(Event::ContinueInput));
            } else {
                other.push(effect);
            }
        }
        effects = next;
    }
    panic!("continuation did not yield");
}
#[test]
fn an_unknown_ex_command_keeps_original_error_bytes() {
    for raw in [b"\xff".as_slice(), b"\xed\xa0\x80", b"\xf4\x90\x80\x80"] {
        let mut e = editor();
        let effects = run(&mut e, &[b"bogus", raw].concat());
        assert!(drain(&mut e, effects).is_empty());
        assert_eq!(
            e.message_bytes().unwrap(),
            [b"E492: Not an editor command: bogus", raw].concat()
        );
        assert_eq!(e.buffer().text(), "alpha\nnext\nlast");
    }
}

#[test]
fn a_native_normal_command_keeps_nested_ex_error_bytes() {
    for raw in [b"\xed\xa0\x80".as_slice(), b"\xf4\x90\x80\x80"] {
        let mut e = editor();
        let effects = run(&mut e, &[b"normal! :bogus", raw, b"\r"].concat());
        assert!(drain(&mut e, effects).is_empty());
        assert_eq!(
            e.message_bytes().unwrap(),
            [b"E492: Not an editor command: bogus", raw].concat()
        );
        assert_eq!(e.buffer().text(), "alpha\nnext\nlast");
    }
}

#[test]
fn raw_normal_input_decodes_native_characters_for_insert_and_replace() {
    for (input, expected) in [
        (b"\xff".as_slice(), b"\xc3\xbf".as_slice()),
        (b"\xc3\xbf".as_slice(), b"\xc3\xbf".as_slice()),
        (b"\xc0\xaf".as_slice(), b"/".as_slice()),
        (b"\xed\xa0\x80".as_slice(), b"\xed\xa0\x80".as_slice()),
        (
            b"\xf4\x90\x80\x80".as_slice(),
            b"\xf4\x90\x80\x80".as_slice(),
        ),
        (
            b"\xf8\x88\x80\x80\x80".as_slice(),
            b"\xf8\x88\x80\x80\x80".as_slice(),
        ),
        (
            b"\xfd\xbf\xbf\xbf\xbf\xbf".as_slice(),
            b"\xfd\xbf\xbf\xbf\xbf\xbf".as_slice(),
        ),
    ] {
        for (prefix, suffix) in [
            (b"normal! i".as_slice(), b"alpha\nnext\nlast".as_slice()),
            (b"normal! r".as_slice(), b"lpha\nnext\nlast".as_slice()),
        ] {
            let mut e = editor();
            let effects = run(&mut e, &[prefix, input].concat());
            assert!(drain(&mut e, effects).is_empty());
            assert_eq!(
                e.buffer().snapshot().byte_text().to_bytes(),
                [expected, suffix].concat(),
                "{prefix:?} {input:?}"
            );
            assert!(e.message().is_none(), "{:?}", e.message());
        }
    }
}

#[test]
fn normal_decodes_encoded_special_keys_in_the_body() {
    for (command, first_line) in [
        (b"normal! A1\x80kl2".as_slice(), "alpha21"),
        (b"normal! i1\x80kr2".as_slice(), "1a2lpha"),
        (b"normal! A1\x80kb2".as_slice(), "alpha2"),
        (b"normal! $\x80klx".as_slice(), "alpa"),
        (b"normal! A\x80\xfeX".as_slice(), "alpha\u{80}"),
        (b"normal! A\xc4\x80".as_slice(), "alphaĀ"),
    ] {
        let mut e = editor();
        let effects = run(&mut e, command);
        assert!(drain(&mut e, effects).is_empty());
        assert_eq!(
            e.buffer().text().split('\n').next(),
            Some(first_line),
            "{command:?}"
        );
    }
}

#[test]
fn normal_applies_mappings_to_encoded_keys_unless_forced() {
    let mut e = editor();
    let effects = run(&mut e, b"nnoremap <Left> x");
    assert!(drain(&mut e, effects).is_empty());
    let effects = run(&mut e, b"normal! $\x80kl");
    assert!(drain(&mut e, effects).is_empty());
    assert_eq!(e.cursor(), (0, 3));
    let effects = run(&mut e, b"normal \x80kl");
    assert!(drain(&mut e, effects).is_empty());
    assert_eq!(e.buffer().text(), "alpa\nnext\nlast");
}

#[test]
fn reversed_range_confirmation_keeps_the_original_raw_tail() {
    let mut e = editor();
    e.handle(Event::Key(Key::Char('j')));
    assert!(e.ex_range_confirmation_is_interactive());
    run(&mut e, b"3,1print | set srr=\xff");
    assert!(e.range_confirmation_is_pending());
    e.handle(Event::Key(Key::Char('y')));
    assert_eq!(value(&e), b"\xff");
}
#[test]
fn readonly_warning_resumes_the_raw_tail_only_after_acceptance() {
    for interrupted in [false, true] {
        let mut e = editor();
        e.set_option("ro", OptionValue::Bool(true)).unwrap();
        let effects = run(&mut e, b"1delete | set srr=\xff");
        let request = effects
            .iter()
            .find_map(|effect| match effect {
                Effect::WarnReadonly { request } => Some(*request),
                _ => None,
            })
            .expect("warning");
        e.handle(Event::ReadonlyWarningDone {
            request,
            interrupted,
        });
        if interrupted {
            assert_eq!(e.buffer().text(), "alpha\nnext\nlast");
            assert_ne!(value(&e), b"\xff");
        } else {
            assert_eq!(e.buffer().text(), "next\nlast");
            assert_eq!(value(&e), b"\xff");
        }
    }
}
#[test]
fn substitute_confirmation_preserves_the_tail_for_accept_and_decline() {
    for answer in ['a', 'n'] {
        let mut e = editor();
        run(&mut e, b"s/alpha/ALPHA/c | set srr=\xff");
        assert!(e.substitution_is_waiting());
        let effects = e.handle(Event::Key(Key::Char(answer)));
        drain(&mut e, effects);
        assert_eq!(value(&e), b"\xff");
        assert_eq!(
            e.buffer().text(),
            if answer == 'a' {
                "ALPHA\nnext\nlast"
            } else {
                "alpha\nnext\nlast"
            }
        );
    }
}
#[test]
fn interrupted_substitution_does_not_execute_its_raw_tail() {
    let mut e = editor();
    run(&mut e, b"s/alpha/ALPHA/c | set srr=\xff");
    e.handle(Event::Interrupt);
    assert_ne!(value(&e), b"\xff");
    assert_eq!(e.buffer().text(), "alpha\nnext\nlast");
}
#[test]
fn dated_history_report_resumes_the_raw_tail_after_formatting() {
    let mut e = editor();
    e.set_time(1000);
    e.handle(Event::Key(Key::Char('x')));
    e.set_time(2000);
    let effects = run(&mut e, b"undo | set srr=\xff");
    let request = effects
        .iter()
        .find_map(|effect| match effect {
            Effect::FormatHistoryTimes { request, .. } => Some(*request),
            _ => None,
        })
        .expect("history date");
    e.handle(Event::HistoryTimesFormatted {
        request,
        result: Ok(vec!["00:16:40".into()]),
    });
    assert_eq!(value(&e), b"\xff");
}
#[test]
fn startup_substitution_load_resumes_its_original_raw_tail() {
    let mut e = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    e.arm_startup_argument("argument".into());
    let effects = run(&mut e, b"s/^/X/ | set srr=\xff");
    let request = effects
        .iter()
        .find_map(|effect| match effect {
            Effect::LoadFile { request, .. } => Some(*request),
            _ => None,
        })
        .expect("startup load");
    e.handle(Event::FileLoaded {
        request,
        result: Ok(Loaded {
            text: "alpha\nnext\nlast".into(),
            options: Default::default(),
            readonly: false,
            recovery: None,
            roundtrip_warning: false,
            meta: None,
        }),
    });
    assert_eq!(value(&e), b"\xff");
    assert_eq!(e.buffer().text(), "X\nnext\nlast");
}
#[test]
fn global_keeps_raw_nested_command_bytes_through_its_input_quantum() {
    let mut e = editor();
    let effects = run(&mut e, b"global/a/set srr=\xff");
    drain(&mut e, effects);
    assert_eq!(value(&e), b"\xff");
    assert!(!e.global_is_active());
}
#[test]
fn normal_frame_retains_its_explicit_raw_after_command() {
    let mut e = editor();
    let effects = e
        .execute_normal_text("j", None, false, &ByteText::from_bytes(b"set srr=\xff"))
        .unwrap();
    drain(&mut e, effects);
    assert_eq!(value(&e), b"\xff");
}
#[test]
fn confirmed_startup_load_keeps_the_raw_tail_after_the_accepted_edit() {
    let mut e = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    e.arm_startup_argument("argument".into());
    run(&mut e, b"s/^/Z/c | set srr=\xff");
    assert!(e.substitution_is_waiting());
    let effects = e.handle(Event::Key(Key::Char('a')));
    let effects = drain(&mut e, effects);
    let request = effects
        .iter()
        .find_map(|effect| match effect {
            Effect::LoadFile { request, .. } => Some(*request),
            _ => None,
        })
        .expect("startup load");
    let effects = e.handle(Event::FileLoaded {
        request,
        result: Ok(Loaded {
            text: "alpha\nnext\nlast".into(),
            options: Default::default(),
            readonly: false,
            recovery: None,
            roundtrip_warning: false,
            meta: None,
        }),
    });
    drain(&mut e, effects);
    assert_eq!(value(&e), b"\xff");
}
#[test]
fn global_without_selected_lines_reports_the_pattern_and_skips_raw_body() {
    let mut e = editor();
    run(&mut e, b"global/absent/set srr=\xff");
    assert_eq!(e.message(), Some("Pattern not found: absent"));
    assert_ne!(value(&e), b"\xff");
    run(&mut e, b"vglobal/./set srr=\xff");
    assert_eq!(e.message(), Some("Pattern found in every line: ."));
    assert_ne!(value(&e), b"\xff");
}
