use rv_engine::{Editor, Effect, Event, Key, QueuedKey};
use std::rc::Rc;
fn editor(text: &str) -> Editor {
    Editor::with_text(text.into()).with_ex_handler(Rc::new(rv_ex::Executor))
}
fn input(e: &mut Editor, keys: &str) {
    let queued = keys
        .chars()
        .map(|c| {
            QueuedKey::typed(match c {
                '\r' => Key::Enter,
                '\x1b' => Key::Escape,
                _ => Key::Char(c),
            })
        })
        .collect();
    let mut effects = e.handle(Event::Input(queued));
    while effects.contains(&Effect::ContinueInput) {
        effects = e.handle(Event::ContinueInput);
    }
}

#[test]
fn interactive_confirmation_uses_the_native_prompt_for_each_match() {
    let mut e = editor("ab\nc");
    input(&mut e, ":%s/$/-/gc\r");
    let prompt = "replace with - (y/n/a/q/l/^E/^Y)?";
    assert_eq!(e.message(), Some(prompt));
    assert_eq!(e.startup_substitution_prompt().as_deref(), Some(prompt));
    input(&mut e, "y");
    assert_eq!(e.message(), Some(prompt));
    assert_eq!(e.buffer().text(), "ab-\nc");
}

#[test]
fn a_wrapped_substitution_command_waits_only_for_the_confirmation_answer() {
    let mut e = editor("alpha\nold\nold\nold\nold");
    let replacement = "x".repeat(48);
    e.handle(Event::Resize { cols: 40, rows: 24 });
    input(&mut e, &format!(":%s/old/{replacement}/gc\r"));

    assert!(e.substitution_is_waiting());
    assert!(e.history_output().is_none());
    assert_eq!(
        e.presentation_message(),
        Some("replace with xxxxx...(y/n/a/q/l/^E/^Y)?")
    );
    input(&mut e, "nyq");
    assert!(!e.substitution_is_waiting());
    assert_eq!(
        e.buffer().text(),
        format!("alpha\nold\n{replacement}\nold\nold")
    );
}

#[test]
fn confirm_handles_yes_no_all_quit_and_last_and_native_cursor() {
    for (answers, text, cursor) in [
        ("yyyy", "ZZZZ\nZZZZ", (1, 0)),
        ("nnnn", "xx\nxx", (1, 1)),
        ("a", "ZZZZ\nZZZZ", (1, 0)),
        ("q", "xx\nxx", (0, 0)),
        ("l", "ZZx\nxx", (0, 0)),
        ("nq", "xx\nxx", (0, 1)),
        ("ynq", "ZZx\nxx", (1, 0)),
        ("ynl", "ZZx\nZZx", (1, 0)),
    ] {
        let mut e = editor("xx\nxx");
        input(&mut e, &format!(":%s/x/ZZ/gc\r{answers}"));
        assert_eq!(e.buffer().text(), text, "{answers}: {:?}", e.message());
        assert_eq!(e.cursor(), cursor, "{answers}");
        assert!(!e.substitution_is_waiting());
    }
}

#[test]
fn confirmation_keeps_the_substitution_count_through_the_ex_tail() {
    let mut e = editor("alpha\nold\nold\nold\nold");
    input(&mut e, ":%s/old/new/gc | set nu\ra");
    assert_eq!(e.presentation_message(), Some("4 substitutions on 4 lines"));
    assert_eq!(
        e.option("number"),
        Some(&rv_engine::OptionValue::Bool(true))
    );
    assert_eq!(e.cursor(), (4, 0));
}

#[test]
fn confirmation_prints_the_count_and_numbered_line_before_acknowledgement() {
    let mut e = editor("alpha\nold\nold\nold\nold");
    input(&mut e, ":%s/old/new/gc#\ra");
    let output = e.history_output().expect("confirmation output");
    assert_eq!(
        output.raw_lines(),
        ["4 substitutions on 4 lines", "  5 new"]
    );
    assert_eq!(output.prompt(), "Press ENTER or type command to continue");
    input(&mut e, "\r");
    assert!(e.history_output().is_none());
    assert_eq!(e.buffer().text(), "alpha\nnew\nnew\nnew\nnew");
    assert_eq!(e.cursor(), (4, 0));
}

#[test]
fn true_interrupt_reports_committed_substitutions_without_running_the_ex_tail() {
    let mut e = editor("alpha\nold\nold\nold\nold");
    input(&mut e, ":%s/old/new/gc | set nu\ryyy\x03");
    assert_eq!(
        e.presentation_message(),
        Some("(Interrupted) 3 substitutions on 3 lines")
    );
    assert_eq!(
        e.option("number"),
        Some(&rv_engine::OptionValue::Bool(false))
    );
    assert_eq!(e.buffer().text(), "alpha\nnew\nnew\nnew\nold");
}

#[test]
fn interrupted_print_waits_even_below_the_report_threshold() {
    let mut e = editor("alpha\nold\nold");
    input(&mut e, ":%s/old/new/gcp\ry\x03");
    let output = e.history_output().expect("interrupted confirmation output");
    assert_eq!(output.raw_lines(), ["Interrupted", ""]);
    assert_eq!(
        output.prompt(),
        "Interrupt: Press ENTER or type command to continue"
    );
    input(&mut e, "\r");
    assert!(e.history_output().is_none());
    assert_eq!(e.buffer().text(), "alpha\nnew\nold");
}

#[test]
fn mapped_confirmation_uses_the_answer_source_for_a_single_line_count() {
    let mut typed = editor("old old old old");
    input(&mut typed, ":nnoremap Q :s/old/new/gc<CR>\rQa");
    assert_eq!(
        typed.presentation_message(),
        Some("4 substitutions on 1 line")
    );

    let mut generated = editor("old old old old");
    input(&mut generated, ":nnoremap Q :s/old/new/gc<CR>a\rQ");
    assert_eq!(generated.buffer().text(), "new new new new");
    assert_eq!(generated.presentation_message(), None);
}
#[test]
fn typed_confirmations_split_undo_at_committed_rows_but_all_keeps_one_group() {
    for (answers, after_undo) in [("yyyy", "ZZZZ\nxx"), ("a", "xx\nxx"), ("ynl", "ZZx\nxx")] {
        let mut e = editor("xx\nxx");
        input(&mut e, &format!(":%s/x/ZZ/gc\r{answers}u"));
        assert_eq!(e.buffer().text(), after_undo, "{answers}");
    }
}
#[test]
fn confirm_preview_keeps_original_matching_text_and_defers_following_ex() {
    let mut e = editor("xx");
    input(&mut e, ":s/x/ZZ/gc | normal! A!\r");
    assert!(e.substitution_is_waiting());
    assert_eq!(e.buffer().text(), "xx");
    input(&mut e, "y");
    assert!(e.substitution_is_waiting());
    assert_eq!(e.buffer().text(), "xx");
    assert_eq!(e.presentation_buffer().text(), "ZZx");
    input(&mut e, "q");
    assert_eq!(e.buffer().text(), "ZZx!");
}
#[test]
fn confirm_covers_multiline_matches_insertions_and_empty_matches() {
    for (text, command, expected) in [
        ("x\ny\nx\ny", r"%s/x\ny/Z/gc", "Z\nZ"),
        ("x x\nx", r"%s/x/A\rB/gc", "A\nB A\nB\nA\nB"),
        ("ab\nc", r"%s/\zs/-/gc", "-a-b\n-c"),
    ] {
        let mut e = editor(text);
        input(&mut e, &format!(":{command}\ra"));
        assert_eq!(e.buffer().text(), expected, "{command}");
    }
}
#[test]
fn confirm_inside_global_waits_across_its_completion_barrier() {
    let mut e = editor("xx\ny\nxx");
    input(&mut e, ":g/x/s/x/Z/gc\r");
    assert!(e.substitution_is_waiting());
    input(&mut e, "aa");
    assert_eq!(e.buffer().text(), "ZZ\ny\nZZ");
    assert!(!e.global_is_active());
    input(&mut e, "u");
    assert_eq!(e.buffer().text(), "ZZ\ny\nxx");
}

#[test]
fn last_limits_operation_marks_and_confirmed_rows_update_change_mark() {
    let mut e = editor("xx\nxx");
    input(&mut e, ":%s/x/ZZ/gc\rl");
    assert_eq!(e.mark(']').unwrap().line, 0);
    let mut e = editor("xx\nxx");
    input(&mut e, ":%s/x/ZZ/gc\ryyyy");
    assert_eq!(e.mark('.').unwrap().line, 1);
}

#[test]
fn quitting_at_a_line_end_preserves_the_confirmation_column() {
    let mut e = editor("ab\nc");
    input(&mut e, ":%s/$/-/gc\rq");
    assert_eq!(e.cursor(), (0, 2));
}
#[test]
fn inserted_prefix_lines_keep_context_marks_on_the_first_part() {
    let mut e = editor("x x\nx");
    input(&mut e, ":%s/x/A\\rB/gc\ra");
    assert_eq!(e.mark('\'').unwrap(), rv_core::Pos { line: 0, byte: 0 });
}

#[test]
fn scrolling_waits_for_a_matching_reply_and_late_replies_after_interrupt_are_ignored() {
    let mut e = editor("x\nx");
    input(&mut e, ":%s/x/Z/gc\r");
    let effects = e.handle(Event::Key(Key::Char('\x05')));
    let [Effect::ScrollSubstituteConfirmation { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    let request = *request;
    assert!(e.handle(Event::Key(Key::Char('a'))).is_empty());
    assert_eq!(e.buffer().text(), "x\nx");
    e.handle(Event::SubstituteConfirmationScrolled {
        request: rv_engine::RequestId(request.0 + 100),
        topline: 1,
        top_screen_row: 0,
    });
    assert_eq!(e.buffer().text(), "x\nx");
    e.handle(Event::SubstituteConfirmationScrolled {
        request,
        topline: 0,
        top_screen_row: 0,
    });
    assert_eq!(e.buffer().text(), "Z\nZ");
    let mut e = editor("x");
    input(&mut e, ":s/x/Z/c\r");
    let effects = e.handle(Event::Key(Key::Char('\x19')));
    let [Effect::ScrollSubstituteConfirmation { request, .. }] = effects.as_slice() else {
        panic!()
    };
    let request = *request;
    e.handle(Event::Key(Key::Char('\x03')));
    e.handle(Event::SubstituteConfirmationScrolled {
        request,
        topline: 0,
        top_screen_row: 0,
    });
    assert!(!e.substitution_is_waiting());
    assert_eq!(e.buffer().text(), "x");
}

#[test]
fn physical_interrupt_discards_the_uncommitted_original_row_prefix() {
    let mut e = editor("xx\nxx");
    input(&mut e, ":%s/x/ZZ/gc\ry");
    assert_eq!(e.presentation_buffer().text(), "ZZx\nxx");
    e.handle(Event::Key(Key::Char('\x03')));
    assert_eq!(e.buffer().text(), "xx\nxx");
    assert!(!e.substitution_is_waiting());
}

#[test]
fn multiline_newline_match_keeps_the_unmodified_line_prefix() {
    let mut e = editor("x\nx");
    input(&mut e, ":%s/\\_./\\u&/gc\rnl");
    assert_eq!(e.buffer().text(), "x\nx");
}

#[test]
fn following_normal_shares_the_confirmed_row_undo_group() {
    let mut e = editor("xx\nxx");
    input(&mut e, ":s/x/Z/gc | normal! A!\ryqu");
    assert_eq!(e.buffer().text(), "xx\nxx");
}

#[test]
fn substitute_repeat_aliases_reuse_replacement_and_reset_confirmation() {
    let mut e = editor("xx\nxx");
    input(&mut e, ":s/x/Z/gc\rq:&\ra\x1b");
    assert_eq!(e.buffer().text(), "Zx\nxx");
    let mut e = editor("xx\nxx");
    input(&mut e, ":s/x/Z/gc\ryq:~\ra\x1b");
    assert_eq!(e.buffer().text(), "ZZ\nxx");
}

#[test]
fn macro_confirmation_restores_the_previous_context_when_it_ends_at_its_origin() {
    for answers in ["yq", "nnnn"] {
        let mut e = editor("xx\nxx");
        input(&mut e, &format!("qa:%s/x/Z/gc\r{answers}qu@a"));
        assert_eq!(
            e.mark('\''),
            Some(rv_core::Pos { line: 0, byte: 0 }),
            "{answers}"
        );
    }
}

#[test]
fn global_confirmation_checks_the_previous_context_once_after_all_rows() {
    let mut e = editor("xx\ny\nxx");
    input(&mut e, "Ggg:g/x/s/x/Z/gc\raa");
    assert_eq!(e.mark('\''), Some(rv_core::Pos { line: 0, byte: 0 }));
}

#[test]
fn repeat_aliases_reject_bang_without_changing_text_or_saved_flags() {
    for alias in ["&", "~"] {
        let mut e = editor("xx");
        input(&mut e, &format!(":s/x/Z/\r:{alias}!\r"));
        assert_eq!(e.buffer().text(), "Zx", "{alias}");
        assert!(e.message().is_some());
    }
}

#[test]
fn interrupting_a_confirmation_keeps_the_interrupted_diagnostic() {
    let mut e = editor("ab\nc");
    input(&mut e, ":%s/$/-/gc\r\x03");
    assert_eq!(e.buffer().text(), "ab\nc");
    assert_eq!(e.cursor(), (0, 2));
    assert!(!e.substitution_is_waiting());
    assert_eq!(e.message(), Some("Interrupted"));
    assert!(e.message_keeps_text_cursor());
}

#[test]
fn edcompatible_remembers_confirmation_until_explicitly_toggled_or_counted() {
    let mut e = editor("a a\na a\na a");
    input(&mut e, ":set edcompatible\r:1s/a/X/gc\ra");
    assert_eq!(e.buffer().text(), "X X\na a\na a");
    input(&mut e, ":2s/a/Y/\r");
    assert!(e.substitution_is_waiting());
    input(&mut e, "q:3s/a/Z/n\r");
    assert!(!e.substitution_is_waiting());
    input(&mut e, ":3s/a/Z/\r");
    assert!(!e.substitution_is_waiting());
    assert_eq!(e.buffer().text(), "X X\na a\nZ Z");
}
