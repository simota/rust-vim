use rv_engine::{Editor, Effect, Event, Key, OptionValue, RequestId};
use std::rc::Rc;
fn editor() -> Editor {
    let mut e = Editor::with_text("aba\nba".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    e.set_option("ro", OptionValue::Bool(true)).unwrap();
    e
}
fn warning(effects: Vec<Effect>) -> RequestId {
    effects
        .into_iter()
        .find_map(|effect| match effect {
            Effect::WarnReadonly { request } => Some(request),
            _ => None,
        })
        .expect("readonly substitution must stop before editing")
}
fn done(e: &mut Editor, request: RequestId, interrupted: bool) -> Vec<Effect> {
    e.handle(Event::ReadonlyWarningDone {
        request,
        interrupted,
    })
}
#[test]
fn all_nonconfirm_substitution_paths_wait_before_the_first_edit() {
    for (command, expected) in [
        ("%s/a/A/g", "AbA\nbA"),
        ("%s/a/a/g", "aba\nba"),
        (r"%s/a\nb/Z/g", "abZa"),
        (r"%s/\n//", "ababa"),
        (r"%s/\n//g", "ababa"),
        (r"%s/\n//p", "ababa"),
        (r"%s/a/\r/g", "\nb\n\nb\n"),
        (r"%s/\(a\)/[\1]/g", "[a]b[a]\nb[a]"),
    ] {
        let mut e = editor();
        let registers = e.registers();
        let request = warning(e.execute_ex(command));
        assert_eq!(e.buffer().text(), "aba\nba", "{command}");
        assert_eq!(e.buffer().undo_sequence(), 0);
        assert_eq!(e.registers(), registers);
        assert!(e.command_is_pending());
        done(&mut e, request, false);
        assert_eq!(e.buffer().text(), expected, "{command}");
        let report = matches!(
            command,
            "%s/a/A/g" | "%s/a/a/g" | r"%s/a/\r/g" | r"%s/\(a\)/[\1]/g"
        );
        assert_eq!(
            e.message_acknowledgement(),
            report.then_some(rv_engine::MessageAcknowledgement::ReadonlySubstitute),
            "{command}"
        );
        if report {
            e.handle(Event::Key(Key::Enter));
        }
        assert!(!e.command_is_pending());
    }
}
#[test]
fn interruption_cancels_prepared_substitution_and_the_bar_tail() {
    for command in [
        "%s/a/A/g|normal! xxx",
        r"%s/a\nb/Z/g|normal! xxx",
        r"%s/\n//|normal! xxx",
    ] {
        let mut e = editor();
        let request = warning(e.execute_ex(command));
        done(&mut e, request, true);
        assert_eq!(e.buffer().text(), "aba\nba", "{command}");
        assert_eq!(e.buffer().undo_sequence(), 1);
        assert_eq!(
            e.message_acknowledgement(),
            Some(rv_engine::MessageAcknowledgement::ReadonlyInterrupt)
        );
        e.handle(Event::Key(Key::Enter));
        assert!(!e.command_is_pending());
        done(&mut e, request, false);
        assert_eq!(e.buffer().text(), "aba\nba");
    }
}
#[test]
fn no_match_and_count_only_do_not_consume_the_warning() {
    for command in ["%s/z/A/g", "%s/z/A/ge", "%s/a/A/gn", r"%s/a\nb/Z/gn"] {
        let mut e = editor();
        assert!(
            !e.execute_ex(command)
                .iter()
                .any(|e| matches!(e, Effect::WarnReadonly { .. }))
        );
        assert_eq!(e.buffer().text(), "aba\nba");
        assert!(!e.is_modified());
        warning(e.handle(Event::Key(Key::Char('x'))));
    }
}
#[test]
fn prepared_replacement_does_not_expand_the_previous_replacement_twice() {
    let mut e = editor();
    e.set_option("ro", OptionValue::Bool(false)).unwrap();
    e.execute_ex("s/b/Q/");
    e.handle(Event::Key(Key::Char('u')));
    e.set_option("ro", OptionValue::Bool(true)).unwrap();
    let request = warning(e.execute_ex("s/a/~X/"));
    done(&mut e, request, false);
    assert_eq!(e.buffer().text(), "QXba\nba");
}
#[test]
fn trailing_ex_commands_wait_and_resume_once() {
    let mut e = editor();
    let request = warning(e.execute_ex("%s/a/A/g|%s/b/B/g"));
    assert_eq!(e.buffer().text(), "aba\nba");
    done(&mut e, request, false);
    assert_eq!(e.buffer().text(), "ABA\nBA");
    assert_eq!(e.message(), Some("3 substitutions on 2 lines"));
    assert_eq!(
        e.message_acknowledgement(),
        Some(rv_engine::MessageAcknowledgement::ReadonlySubstitute)
    );
    e.handle(Event::Key(Key::Enter));
    assert!(!e.command_is_pending());
}
#[test]
fn confirmation_warns_after_acceptance_and_can_cancel_without_an_edit() {
    for (command, answers) in [("%s/a/Z/gc", "yq"), (r"%s/a\nb/Z/gc", "y")] {
        let mut e = editor();
        assert!(
            !e.execute_ex(command)
                .iter()
                .any(|e| matches!(e, Effect::WarnReadonly { .. }))
        );
        assert!(e.substitution_is_waiting());
        let mut effects = Vec::new();
        for answer in answers.chars() {
            effects = e.handle(Event::Key(Key::Char(answer)));
        }
        let request = warning(effects);
        assert_eq!(e.buffer().text(), "aba\nba");
        done(&mut e, request, true);
        assert_eq!(e.buffer().text(), "aba\nba");
        assert_eq!(e.buffer().undo_sequence(), 1);
        assert_eq!(
            e.message_acknowledgement(),
            Some(rv_engine::MessageAcknowledgement::ReadonlyInterrupt)
        );
        e.handle(Event::Key(Key::Enter));
        assert!(!e.command_is_pending());
    }
}
#[test]
fn confirmation_resumes_the_accepted_answer_and_remaining_questions() {
    let mut e = editor();
    e.execute_ex("%s/a/Z/gc|%s/b/B/g");
    assert!(
        !e.handle(Event::Key(Key::Char('y')))
            .iter()
            .any(|effect| matches!(effect, Effect::WarnReadonly { .. }))
    );
    let request = warning(e.handle(Event::Key(Key::Char('y'))));
    done(&mut e, request, false);
    assert!(e.substitution_is_waiting());
    e.handle(Event::Key(Key::Char('a')));
    assert_eq!(e.buffer().text(), "ZBZ\nBZ");
    assert!(!e.command_is_pending());
}
#[test]
fn declined_confirmations_leave_the_warning_available() {
    let mut e = editor();
    e.execute_ex("%s/a/Z/gc");
    e.handle(Event::Key(Key::Char('n')));
    e.handle(Event::Key(Key::Char('q')));
    assert_eq!(e.buffer().text(), "aba\nba");
    warning(e.handle(Event::Key(Key::Char('x'))));
}

#[test]
fn first_accepted_confirmation_can_be_all_last_or_after_a_decline() {
    for (before, answer, after, expected) in [
        (None, 'a', None, "ZbZ\nbZ"),
        (None, 'l', None, "Zba\nba"),
        (Some('n'), 'y', Some('q'), "abZ\nba"),
    ] {
        let mut e = editor();
        e.execute_ex("%s/a/Z/gc");
        if let Some(key) = before {
            e.handle(Event::Key(Key::Char(key)));
        }
        let request = warning(e.handle(Event::Key(Key::Char(answer))));
        assert_eq!(e.buffer().text(), "aba\nba");
        done(&mut e, request, false);
        if let Some(key) = after {
            e.handle(Event::Key(Key::Char(key)));
        }
        assert_eq!(e.buffer().text(), expected);
        assert_eq!(
            e.message_acknowledgement(),
            (answer != 'y').then_some(rv_engine::MessageAcknowledgement::ReadonlySubstitute)
        );
        if answer != 'y' {
            e.handle(Event::Key(Key::Enter));
        }
        assert!(!e.command_is_pending());
    }
}
#[test]
fn global_continuation_is_held_and_cancelled_with_the_prepared_edit() {
    for interrupted in [false, true] {
        let mut e = editor();
        let mut effects = e.execute_ex("g/a/s/a/Z/g");
        for _ in 0..100 {
            if effects
                .iter()
                .any(|e| matches!(e, Effect::WarnReadonly { .. }))
            {
                break;
            }
            assert!(effects.contains(&Effect::ContinueInput));
            effects = e.handle(Event::ContinueInput);
        }
        let request = warning(effects);
        assert!(e.global_is_active());
        assert_eq!(e.buffer().text(), "aba\nba");
        done(&mut e, request, interrupted);
        assert_eq!(
            e.buffer().text(),
            if interrupted { "aba\nba" } else { "ZbZ\nbZ" }
        );
        assert_eq!(
            e.message_acknowledgement(),
            Some(if interrupted {
                rv_engine::MessageAcknowledgement::ReadonlyInterrupt
            } else {
                rv_engine::MessageAcknowledgement::ReadonlySubstitute
            })
        );
        if !interrupted {
            assert_eq!(e.message(), Some("3 substitutions on 2 lines"));
        }
        e.handle(Event::Key(Key::Enter));
        assert!(!e.command_is_pending());
        assert!(!e.global_is_active());
    }
}
#[test]
fn mapped_tail_waits_for_the_prepared_substitution() {
    for interrupted in [false, true] {
        let mut e = editor();
        e.execute_ex("nnoremap Q :%s/a/A/g<CR>x");
        let request = warning(e.handle(Event::Key(Key::Char('Q'))));
        assert_eq!(e.buffer().text(), "aba\nba");
        done(&mut e, request, interrupted);
        assert_eq!(
            e.buffer().text(),
            if interrupted { "aba\nba" } else { "AbA\nA" }
        );
        if interrupted {
            e.handle(Event::Key(Key::Enter));
        }
        assert!(!e.command_is_pending());
    }
}
#[test]
fn silent_mapping_waits_for_one_warning_without_a_later_duplicate() {
    let mut e = editor();
    e.execute_ex("nnoremap <silent> Q :%s/a/A/g<CR>");
    let request = warning(e.handle(Event::Key(Key::Char('Q'))));
    assert_eq!(e.buffer().text(), "aba\nba");
    let effects = e.handle(Event::ReadonlyWarningDone {
        request,
        interrupted: false,
    });
    assert!(
        !effects
            .iter()
            .any(|e| matches!(e, Effect::WarnReadonly { .. }))
    );
    assert_eq!(e.buffer().text(), "AbA\nbA");
    assert_eq!(
        e.message_acknowledgement(),
        Some(rv_engine::MessageAcknowledgement::ReadonlySubstitute)
    );
    assert!(e.handle(Event::Key(Key::Enter)).is_empty());
    assert!(!e.command_is_pending());
}

#[test]
fn accepted_preview_does_not_warn_until_the_row_is_committed() {
    let mut e = editor();
    e.execute_ex("%s/a/Z/gc");
    let effects = e.handle(Event::Key(Key::Char('y')));
    assert!(
        !effects
            .iter()
            .any(|e| matches!(e, Effect::WarnReadonly { .. }))
    );
    assert_eq!(e.buffer().text(), "aba\nba");
    assert_eq!(e.presentation_buffer().text(), "Zba\nba");
    warning(e.handle(Event::Key(Key::Char('q'))));
    assert_eq!(e.buffer().text(), "aba\nba");
}

#[test]
fn interrupted_newline_save_keeps_the_inserted_native_prefix() {
    for (command, answers, expected) in [
        (r"%s/a/\r/g", "", "\naba\nba"),
        (r"%s/a/A\rB/gc", "y", "A\naba\nba"),
        (r"%s/a/A\rB\rC/g", "", "A\nB\naba\nba"),
        (r"%s/a/A\rB\rC/gc", "y", "A\nB\naba\nba"),
    ] {
        let mut e = editor();
        let effects = e.execute_ex(command);
        let request = if answers.is_empty() {
            warning(effects)
        } else {
            warning(e.handle(Event::Key(Key::Char('y'))))
        };
        assert_eq!(e.buffer().text(), "aba\nba");
        done(&mut e, request, true);
        assert_eq!(e.buffer().text(), expected, "{command}");
        assert_eq!(
            e.mark('.'),
            Some(rv_core::Pos {
                line: usize::from(command.ends_with("gc") && command.contains("B\\rC")),
                byte: 0,
            }),
            "{command}"
        );
        assert_eq!(e.buffer().undo_sequence(), 1);
        assert!(e.is_modified());
        assert_eq!(
            e.message_acknowledgement(),
            Some(rv_engine::MessageAcknowledgement::ReadonlyInterrupt)
        );
        e.handle(Event::Key(Key::Enter));
        e.handle(Event::Key(Key::Char('u')));
        assert_eq!(e.buffer().text(), "aba\nba");
    }
}

#[test]
fn typed_global_keeps_the_visible_outer_command_with_its_warning() {
    let mut e = editor();
    let command = ":g/a/s/a/A/g\r";
    let request = warning(
        e.handle(Event::Input(
            command
                .chars()
                .map(|c| {
                    rv_engine::QueuedKey::typed(if c == '\r' { Key::Enter } else { Key::Char(c) })
                })
                .collect(),
        )),
    );
    assert_eq!(e.readonly_warning_command(), Some(":g/a/s/a/A/g"));
    done(&mut e, request, false);
    assert!(!e.global_is_active());
    assert_eq!(e.message(), Some("3 substitutions on 2 lines"));
    assert_eq!(e.readonly_warning_command(), Some(":g/a/s/a/A/g"));
    e.handle(Event::Key(Key::Enter));
    assert_eq!(e.readonly_warning_command(), None);
    assert_eq!(e.buffer().text(), "AbA\nbA");
    assert!(!e.command_is_pending());
}
