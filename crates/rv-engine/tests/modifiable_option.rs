use rv_engine::{
    Editor, Effect, Event, FileCommand, Key, LineTransfer, Mode, Operator, OptionTarget,
    OptionValue,
};
use std::ffi::OsStr;

const E21: &str = "E21: Cannot make changes, 'modifiable' is off";

#[test]
fn reading_into_an_empty_buffer_keeps_the_address_in_operation_marks() {
    for after in [0, 1] {
        let mut e = Editor::default();
        e.set_option("ma", OptionValue::Bool(false)).unwrap();
        assert_eq!(
            e.execute_file_command(FileCommand::Read {
                path: Some("other".into()),
                after,
            }),
            Err(E21.into())
        );
        e.set_option("ma", OptionValue::Bool(true)).unwrap();
        let effects = e
            .execute_file_command(FileCommand::Read {
                path: Some("other".into()),
                after,
            })
            .unwrap();
        let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        e.handle(Event::FileLoaded {
            request: *request,
            result: Ok(rv_core::Loaded {
                text: "XYZ".into(),
                readonly: false,
                options: Default::default(),
                recovery: None,
                roundtrip_warning: false,
                meta: Some(rv_core::FileMeta {
                    len: 4,
                    modified: None,
                }),
            }),
        });
        assert_eq!(
            e.buffer().text(),
            if after == 0 { "XYZ\n" } else { "\nXYZ" }
        );
        assert_eq!(e.cursor(), (after, 0));
        for mark in ['[', ']'] {
            assert_eq!(
                e.buffer().mark(mark),
                Some(rv_core::Pos {
                    line: after,
                    byte: 0
                })
            );
        }
        assert_eq!(
            e.buffer().mark('.'),
            Some(rv_core::Pos {
                line: after,
                byte: 0
            })
        );
    }
}

fn keys(e: &mut Editor, input: &str) {
    for c in input.chars() {
        let mut effects = e.handle(Event::Key(if c == '\x1b' {
            Key::Escape
        } else {
            Key::Char(c)
        }));
        while !effects.is_empty() {
            let mut next = Vec::new();
            for effect in effects {
                match effect {
                    Effect::ContinueInput => next.extend(e.handle(Event::ContinueInput)),
                    other => panic!("unexpected effect for {input:?}: {other:?}"),
                }
            }
            effects = next;
        }
    }
}
fn readonly_editor() -> Editor {
    let mut e = Editor::with_text("AB\nnext".into());
    e.set_option("ma", OptionValue::Bool(false)).unwrap();
    e
}

#[test]
fn modifiable_scopes_inherit_without_changing_text_history_or_modified() {
    let mut e = Editor::with_text("AB".into());
    assert_eq!(e.option("ma"), Some(&OptionValue::Bool(true)));
    assert_eq!(
        e.global_option("modifiable"),
        Some(&OptionValue::Bool(true))
    );
    let snapshot = e.buffer().snapshot();
    let version = e.buffer().version();
    let sequence = e.buffer().undo_sequence();
    e.set_option_with_target("ma", OptionValue::Bool(false), OptionTarget::Local)
        .unwrap();
    assert_eq!(e.option("modifiable"), Some(&OptionValue::Bool(false)));
    assert_eq!(e.global_option("ma"), Some(&OptionValue::Bool(true)));
    assert!(!e.is_modified());
    assert_eq!(e.buffer().version(), version);
    assert_eq!(e.buffer().undo_sequence(), sequence);
    assert_eq!(e.buffer().latest_undo_save_number(), 0);
    assert!(snapshot.shares_text(&e.buffer().snapshot()));
    e.set_option_with_target("ma", OptionValue::Bool(false), OptionTarget::Global)
        .unwrap();
    e.set_option_with_target("ma", OptionValue::Bool(true), OptionTarget::Local)
        .unwrap();
    assert_eq!(e.option("ma"), Some(&OptionValue::Bool(true)));
    e.execute_empty_file(true).unwrap();
    assert_eq!(e.option("ma"), Some(&OptionValue::Bool(false)));
    assert!(!e.is_modified());
}

#[test]
fn normal_mutations_are_rejected_before_text_or_undo_changes() {
    // Fixed Native2/3/4: changing case is rejected even when text is identical.
    for input in [
        "i", "a", "I", "A", "o", "O", "x", "dd", "p", "rZ", "gUU", "guu", "J",
    ] {
        let mut e = readonly_editor();
        let sequence = e.buffer().undo_sequence();
        keys(&mut e, input);
        assert_eq!(e.message(), Some(E21), "{input}");
        assert_eq!(e.mode(), Mode::Normal, "{input}");
        assert_eq!(e.buffer().text(), "AB\nnext", "{input}");
        assert_eq!(e.buffer().undo_sequence(), sequence, "{input}");
        assert_eq!(e.buffer().version(), 0, "{input}");
        assert!(!e.is_modified(), "{input}");
    }
}

#[test]
fn motions_and_yanks_remain_available() {
    let mut e = readonly_editor();
    keys(&mut e, "jyy");
    assert_eq!(e.buffer().text(), "AB\nnext");
    assert_eq!(e.cursor().0, 1);
    assert!(!e.is_modified());
    assert!(!e.message().unwrap_or("").starts_with("E21:"));
    assert_eq!(e.buffer().undo_sequence(), 0);
}

#[test]
fn ordinary_undo_is_rejected_but_branch_and_absolute_history_moves_are_allowed() {
    let mut e = Editor::with_text("AB".into());
    keys(&mut e, "A1\x1b");
    e.set_option("ma", OptionValue::Bool(false)).unwrap();
    keys(&mut e, "u");
    assert_eq!(e.message(), Some(E21));
    assert_eq!(e.buffer().text(), "AB1");
    keys(&mut e, "g-");
    assert_eq!(e.buffer().text(), "AB");
    keys(&mut e, "g+");
    assert_eq!(e.buffer().text(), "AB1");
    e.execute_ex_absolute_undo(0).unwrap();
    assert_eq!(e.buffer().text(), "AB");
    keys(&mut e, "\x12");
    assert_eq!(e.message(), Some(E21));
    assert_eq!(e.buffer().text(), "AB");
}

#[test]
fn switching_modifiable_off_during_insert_rejects_a_key_and_keeps_insert_mode() {
    // Native PTY4 observes mode=i after X without an Esc in the input.
    let mut e = Editor::with_text("AB".into());
    keys(&mut e, "i");
    assert_eq!(e.mode(), Mode::Insert);
    e.set_option("ma", OptionValue::Bool(false)).unwrap();
    keys(&mut e, "X");
    assert_eq!(e.message(), Some(E21));
    assert_eq!(e.mode(), Mode::Insert);
    assert_eq!(e.buffer().text(), "AB");
    assert_eq!(e.buffer().version(), 0);
    assert_eq!(e.buffer().undo_sequence(), 0);
    keys(&mut e, "\x1b");
    assert_eq!(e.mode(), Mode::Normal);
    assert!(!e.is_modified());
}

#[test]
fn local_encoding_and_format_changes_are_rejected_but_other_flags_and_globals_work() {
    let mut e = readonly_editor();
    for (name, value) in [("ff", "unix"), ("ff", "invalid"), ("fenc", "utf-8")] {
        assert_eq!(
            e.set_option_with_target(name, OptionValue::Str(value.into()), OptionTarget::Local),
            Err(E21.into()),
            "{name}={value}"
        );
    }
    e.set_option_with_target("ff", OptionValue::Str("dos".into()), OptionTarget::Global)
        .unwrap();
    assert_eq!(e.option("ff"), Some(&OptionValue::Str("unix".into())));
    assert_eq!(e.global_option("ff"), Some(&OptionValue::Str("dos".into())));
    e.set_option("eol", OptionValue::Bool(false)).unwrap();
    e.set_option("bin", OptionValue::Bool(true)).unwrap();
    e.set_option("mod", OptionValue::Bool(false)).unwrap();
    assert!(!e.is_modified());
    assert_eq!(e.buffer().text(), "AB\nnext");
    assert_eq!(e.buffer().version(), 0);
}

#[test]
fn denial_precedes_readonly_warning_and_read_or_filter_requests() {
    let mut e = readonly_editor();
    e.set_option("ro", OptionValue::Bool(true)).unwrap();
    let effects = e.handle(Event::Key(Key::Char('x')));
    assert!(effects.is_empty(), "{effects:?}");
    assert_eq!(e.message(), Some(E21));
    assert_eq!(
        e.execute_file_command(FileCommand::Read {
            path: Some("other".into()),
            after: 0,
        }),
        Err(E21.into())
    );
    assert_eq!(
        e.execute_filter_os(OsStr::new("must-not-run"), 0..1),
        Err(E21.into())
    );
    assert_eq!(e.buffer().text(), "AB\nnext");
    assert_eq!(e.buffer().undo_sequence(), 0);
}

#[test]
fn logical_empty_delete_and_replace_noops_are_allowed_but_case_operators_are_not() {
    for input in ["x", "dd", "~", "rA", "J"] {
        let mut e = Editor::default();
        e.set_option("ma", OptionValue::Bool(false)).unwrap();
        keys(&mut e, input);
        assert!(!e.message().unwrap_or("").starts_with("E21:"), "{input}");
        assert_eq!(e.buffer().text(), "");
        assert_eq!(e.buffer().undo_sequence(), 0);
    }
    let mut e = Editor::default();
    e.set_option("ma", OptionValue::Bool(false)).unwrap();
    keys(&mut e, "gUU");
    assert_eq!(e.message(), Some(E21));
}

#[test]
fn visual_delete_change_and_lowercase_end_the_selection_without_editing() {
    for input in ["vld", "vlc", "vlu"] {
        let mut e = readonly_editor();
        keys(&mut e, input);
        assert_eq!(e.message(), Some(E21), "{input}");
        assert_eq!(e.mode(), Mode::Normal, "{input}");
        assert_eq!(e.cursor(), (0, 0), "{input}");
        assert_eq!(e.buffer().text(), "AB\nnext", "{input}");
        assert_eq!(e.buffer().undo_sequence(), 0, "{input}");
    }
}

#[test]
fn public_line_delete_returns_denial_while_yank_remains_available() {
    let mut e = readonly_editor();
    assert_eq!(
        e.execute_line_operator(Operator::Delete, 0..1, None),
        Err(E21.into())
    );
    e.execute_line_operator(Operator::Yank, 0..1, None).unwrap();
    assert_eq!(e.buffer().text(), "AB\nnext");
    assert_eq!(e.buffer().undo_sequence(), 0);
}

#[test]
fn public_line_transfer_returns_denial_without_partial_copy_or_move() {
    for operation in [LineTransfer::Copy, LineTransfer::Move] {
        let mut e = readonly_editor();
        assert_eq!(e.transfer_lines(operation, 0..1, 2), Err(E21.into()));
        assert_eq!(e.buffer().text(), "AB\nnext");
        assert_eq!(e.buffer().undo_sequence(), 0);
    }
}

#[test]
fn a_refused_put_sets_both_operation_marks_to_the_current_cursor() {
    let mut e = Editor::with_text("AB\nnext".into());
    keys(&mut e, "yyjyy");
    e.set_option("ma", OptionValue::Bool(false)).unwrap();
    keys(&mut e, "p");
    assert_eq!(e.message(), Some(E21));
    assert_eq!(
        e.buffer().mark('['),
        Some(rv_core::Pos { line: 1, byte: 0 })
    );
    assert_eq!(
        e.buffer().mark(']'),
        Some(rv_core::Pos { line: 1, byte: 0 })
    );
    assert_eq!(e.buffer().text(), "AB\nnext");
    assert_eq!(e.buffer().undo_sequence(), 0);
}
