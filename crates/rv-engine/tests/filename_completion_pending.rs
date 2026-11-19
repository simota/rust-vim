use rv_core::{ByteText, IoError};
use rv_engine::{
    CommandLineCompletion, Editor, Effect, Event, ExHandler, Key, OptionValue, RequestId,
};
use std::rc::Rc;
struct Handler;
impl ExHandler for Handler {
    fn execute(&self, _: &mut Editor, _: &str) -> Result<Vec<Effect>, String> {
        Ok(Vec::new())
    }
    fn complete_command_line_text(&self, _: &Editor, command: &ByteText) -> CommandLineCompletion {
        CommandLineCompletion::Files {
            start: 2,
            pattern: command.slice(2..command.len()),
        }
    }
}
fn editor() -> Editor {
    Editor::with_text("original\n".into()).with_ex_handler(Rc::new(Handler))
}
fn input(e: &mut Editor, text: &str) -> Vec<Effect> {
    text.chars()
        .flat_map(|c| e.handle(Event::Key(Key::Char(c))))
        .collect()
}
fn request(effects: Vec<Effect>, pattern: &[u8]) -> RequestId {
    let [
        Effect::CompleteFilename {
            request,
            pattern: actual,
            ..
        },
    ] = effects.as_slice()
    else {
        panic!("missing completion request: {effects:?}")
    };
    assert_eq!(actual.to_bytes(), pattern);
    *request
}
fn reply(e: &mut Editor, id: RequestId, names: &[&str]) -> Vec<Effect> {
    e.handle(Event::FilenameCompletionDone {
        request: id,
        result: Ok(names.iter().map(|s| (*s).into()).collect()),
    })
}
#[test]
fn pending_completion_keeps_typeahead_order_then_cycles_without_new_io() {
    let mut e = editor();
    let id = request(input(&mut e, ":e al\t\t"), b"al");
    assert_eq!(e.command_line(), Some("e al"));
    assert!(!e.input_buffer_needs_key());
    assert!(reply(&mut e, id, &["alpha", "alpine"]).is_empty());
    assert_eq!(e.command_line(), Some("e alpine"));
    assert!(input(&mut e, "\x10").is_empty());
    assert_eq!(e.command_line(), Some("e alpha"));
}
#[test]
fn control_l_uses_one_filename_request_and_keeps_the_first_candidates_case() {
    let mut e = editor();
    e.set_option("fileignorecase", OptionValue::Bool(true))
        .unwrap();
    let id = request(input(&mut e, ":e ca\x0c"), b"ca");
    assert_eq!(e.command_line(), Some("e ca"));
    assert!(reply(&mut e, id, &["CaseOne", "caseTwo"]).is_empty());
    assert_eq!(e.command_line(), Some("e Case"));
    assert!(input(&mut e, "\t\x0c\x10").is_empty());
    assert_eq!(e.command_line(), Some("e caseTwo"));
}

#[test]
fn control_a_joins_escaped_and_raw_candidates_before_replaying_typeahead() {
    let mut e = editor();
    let id = request(input(&mut e, ":e sp\x01X"), b"sp");
    assert_eq!(e.command_line(), Some("e sp"));
    e.handle(Event::FilenameCompletionDone {
        request: id,
        result: Ok(vec![
            ByteText::from_bytes(b"space\\ one"),
            ByteText::from_bytes(b"space\xff"),
        ]),
    });
    assert_eq!(
        e.command_line_text().unwrap().to_bytes(),
        b"e space\\ one space\xffX"
    );
}

#[test]
fn response_replaces_only_the_original_cursor_prefix_and_keeps_raw_bytes() {
    let mut e = editor();
    input(&mut e, ":e alXYZ");
    for _ in 0..3 {
        e.handle(Event::Key(Key::Left));
    }
    let id = request(input(&mut e, "\t"), b"al");
    e.handle(Event::FilenameCompletionDone {
        request: id,
        result: Ok(vec![ByteText::from_bytes(b"bad\xff")]),
    });
    assert_eq!(e.command_line_text().unwrap().to_bytes(), b"e bad\xffXYZ");
}
#[test]
fn wrong_request_id_cannot_release_the_current_wait_or_consume_typeahead() {
    let mut e = editor();
    let id = request(input(&mut e, ":e al\tX"), b"al");
    assert!(reply(&mut e, RequestId(id.0 + 99), &["wrong"]).is_empty());
    assert_eq!(e.command_line(), Some("e al"));
    assert!(!e.input_buffer_needs_key());
    reply(&mut e, id, &["alpha"]);
    assert_eq!(e.command_line(), Some("e alphaX"));
}
#[test]
fn interrupt_cancels_and_old_response_does_not_replace_a_new_command() {
    for interrupt in [Event::Key(Key::Char('\x03')), Event::Interrupt] {
        let mut e = editor();
        let old = request(input(&mut e, ":e al\t"), b"al");
        let effects = e.handle(interrupt);
        assert!(
            effects
                .iter()
                .any(|v| matches!(v,Effect::CancelFilename {request} if *request==old))
        );
        assert!(e.command_line().is_none());
        let new = request(input(&mut e, ":e be\t"), b"be");
        assert_ne!(new, old);
        assert!(reply(&mut e, old, &["wrong"]).is_empty());
        assert!(!e.input_buffer_needs_key());
        reply(&mut e, new, &["beta"]);
        assert_eq!(e.command_line(), Some("e beta"));
    }
}
#[test]
fn empty_result_consumes_the_trigger_and_releases_the_following_input() {
    let mut e = editor();
    let id = request(input(&mut e, ":e missing\tX"), b"missing");
    reply(&mut e, id, &[]);
    assert_eq!(e.command_line(), Some("e missingX"));
    assert!(e.input_buffer_needs_key());
}
#[test]
fn errors_are_reported_without_losing_the_command_or_leaving_a_wait() {
    let mut e = editor();
    let id = request(input(&mut e, ":e al\t"), b"al");
    e.handle(Event::FilenameCompletionDone {
        request: id,
        result: Err(IoError("completion failed".into())),
    });
    assert_eq!(e.command_line(), Some("e al"));
    assert_eq!(e.message(), Some("completion failed"));
    assert!(e.input_buffer_needs_key());
    assert!(input(&mut e, "X").is_empty());
    assert_eq!(e.command_line(), Some("e alX"));
}
#[test]
fn a_unique_directory_is_expanded_again_on_the_next_trigger() {
    let mut e = editor();
    let id = request(input(&mut e, ":e ad\t"), b"ad");
    reply(&mut e, id, &["adir/"]);
    let next = request(input(&mut e, "\t"), b"adir/");
    assert_ne!(id, next);
}
#[test]
fn a_directly_quoted_wildchar_is_literal_without_a_filename_request() {
    let mut e = editor();
    e.set_option("wildchar", OptionValue::Int(-31096)).unwrap();
    input(&mut e, ":e al\x16");
    assert!(
        e.handle(Event::Key(Key::Special {
            name: *b"xy",
            modifiers: 0
        }))
        .is_empty()
    );
    assert!(e.input_buffer_needs_key());
}

#[test]
fn a_numeric_quote_protocol_terminator_returns_the_filename_request_effect() {
    let mut e = editor();
    e.set_option("wildchar", OptionValue::Int(-31096)).unwrap();
    input(&mut e, ":e al\x16");
    let keys = "6\x1b[4294936200;1u"
        .chars()
        .map(|c| rv_engine::QueuedKey::typed(Key::Char(c)))
        .collect();
    request(e.handle(Event::Input(keys)), b"al\x06");
}

#[test]
fn filename_request_owns_completion_settings_at_trigger_time() {
    let mut e = editor();
    assert_eq!(
        e.option("su"),
        Some(&OptionValue::Str(".bak,~,.o,.h,.info,.swp,.obj".into()))
    );
    e.set_option("su", OptionValue::Str(",~".into())).unwrap();
    e.set_option("wig", OptionValue::Str("*.o".into())).unwrap();
    e.set_option("wic", OptionValue::Bool(true)).unwrap();
    let effects = input(&mut e, ":e al\t");
    let [Effect::CompleteFilename { context, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    e.set_option("suffixes", OptionValue::Str(".bak".into()))
        .unwrap();
    e.set_option("wildignore", OptionValue::Str("*".into()))
        .unwrap();
    e.set_option("wildignorecase", OptionValue::Bool(false))
        .unwrap();
    assert_eq!(context.wildignore, "*.o");
    assert!(context.wildignorecase);
    assert_eq!(context.suffixes, ",~");
    assert_eq!(e.option("suffixes"), Some(&OptionValue::Str(".bak".into())));
}

#[test]
fn soft_filename_diagnostics_keep_candidates_cycle_typeahead_and_ignore_stale_responses() {
    let mut e = editor();
    let id = request(input(&mut e, ":e al\t\t"), b"al");
    e.handle(Event::FilenameCompletionWarned {
        request: RequestId(id.0 + 99),
        candidates: vec!["wrong".into()],
        diagnostics: vec!["wrong".into()],
    });
    assert_eq!(e.command_line(), Some("e al"));
    assert!(e.command_completion_output().is_none());
    let diagnostics = vec!["E220: Missing }.".to_owned(); 5];
    let expected = std::iter::once(":e al...".to_owned())
        .chain(diagnostics.clone())
        .collect::<Vec<_>>();
    let effects = e.handle(Event::FilenameCompletionWarned {
        request: id,
        candidates: vec![
            "al-dir/".into(),
            "alpha".into(),
            "alpine".into(),
            "alpha.bak".into(),
            "alpha.o".into(),
        ],
        diagnostics: diagnostics.clone(),
    });
    assert!(effects.is_empty());
    assert_eq!(e.command_line(), Some("e alpha"));
    assert_eq!(e.command_completion_output().unwrap().raw_lines(), expected);
    e.handle(Event::Key(Key::Escape));
    assert_eq!(e.command_line(), None);
    assert_eq!(e.command_completion_output().unwrap().raw_lines(), expected);
    e.handle(Event::FilenameCompletionWarned {
        request: id,
        candidates: vec!["stale".into()],
        diagnostics: vec!["stale".into()],
    });
    assert_eq!(e.command_completion_output().unwrap().raw_lines(), expected);
}

struct RawShellHandler;
impl ExHandler for RawShellHandler {
    fn execute(&self, _: &mut Editor, _: &str) -> Result<Vec<Effect>, String> {
        Ok(Vec::new())
    }
    fn complete_command_line_text(&self, _: &Editor, command: &ByteText) -> CommandLineCompletion {
        CommandLineCompletion::Files {
            start: 7,
            pattern: command.slice(7..command.len()),
        }
    }
}
#[test]
fn empty_filename_result_reprints_raw_completion_cells_without_changing_bytes() {
    // Fixed Native raw-ui56 cases 6 and five-byte, second Tab with no path matches.
    for (payload, expected) in [
        (b"\xff\xcc\x81".as_slice(), ":set sh=/tmp/rv-raw-shell/<ff>́́"),
        (
            b"\xf8\x88\x80\x80\x80".as_slice(),
            ":set sh=/tmp/rv-raw-shell/.",
        ),
    ] {
        let mut e = Editor::default().with_ex_handler(Rc::new(RawShellHandler));
        let id = request(input(&mut e, ":set sh=\t"), b"");
        let mut candidate = b"/tmp/rv-raw-shell/".to_vec();
        candidate.extend(payload);
        e.handle(Event::FilenameCompletionDone {
            request: id,
            result: Ok(vec![ByteText::from_bytes(&candidate)]),
        });
        let id = request(input(&mut e, "\t"), &candidate);
        reply(&mut e, id, &[]);
        let mut cells = String::new();
        let mut column = 0;
        for cell in &e.command_line_echo().unwrap().cells {
            cells.push_str(&" ".repeat(cell.column.saturating_sub(column)));
            cells.push_str(&cell.text);
            column = cell.column + cell.width;
        }
        assert_eq!(cells, expected);
        let mut command = b"set sh=".to_vec();
        command.extend(candidate);
        assert_eq!(e.command_line_text().unwrap().to_bytes(), command);
        assert!(e.input_buffer_needs_key());
    }
}
