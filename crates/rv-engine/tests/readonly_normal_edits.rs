use rv_engine::{Editor, Effect, Event, Key, OptionValue};

fn keys(editor: &mut Editor, keys: &str) -> Vec<Effect> {
    let mut effects = Vec::new();
    for key in keys.chars() {
        effects.extend(editor.handle(Event::Key(match key {
            '\x1b' => Key::Escape,
            key => Key::Char(key),
        })));
    }
    effects
}
fn warning(effects: Vec<Effect>) -> rv_engine::RequestId {
    effects
        .into_iter()
        .find_map(|effect| match effect {
            Effect::WarnReadonly { request } => Some(request),
            _ => None,
        })
        .expect("edit must pause before changing text")
}
fn editor() -> Editor {
    let mut editor = Editor::with_text("abcdef\nnext\nlast".into());
    editor.set_option("ro", OptionValue::Bool(true)).unwrap();
    editor
}
#[test]
fn operators_record_the_register_before_waiting_and_do_not_record_it_twice() {
    for command in ["dd", "dw", "cc", "cw"] {
        let mut editor = editor();
        let request = warning(keys(&mut editor, command));
        assert_eq!(editor.buffer().text(), "abcdef\nnext\nlast");
        assert_eq!(editor.buffer().undo_sequence(), 0);
        let registers = editor.registers();
        assert!(registers["\""][0].starts_with("abcdef"));
        editor.handle(Event::ReadonlyWarningDone {
            request,
            interrupted: false,
        });
        assert_eq!(editor.registers(), registers);
        assert_ne!(editor.buffer().text(), "abcdef\nnext\nlast");
    }
}
#[test]
fn interrupted_operators_reserve_an_empty_header_and_keep_staged_registers() {
    for command in ["dd", "dw", "cc", "cw"] {
        let mut editor = editor();
        let request = warning(keys(&mut editor, command));
        let registers = editor.registers();
        editor.handle(Event::ReadonlyWarningDone {
            request,
            interrupted: true,
        });
        assert_eq!(editor.buffer().text(), "abcdef\nnext\nlast");
        assert_eq!(editor.registers(), registers);
        assert_eq!(editor.buffer().undo_sequence(), 1);
        assert!(!editor.is_modified());
        assert_eq!(editor.mode(), rv_engine::Mode::Normal);
    }
}
#[test]
fn replacement_validates_the_count_before_requesting_the_warning() {
    let mut editor = editor();
    assert!(
        !keys(&mut editor, "9rX")
            .iter()
            .any(|effect| matches!(effect, Effect::WarnReadonly { .. }))
    );
    let request = warning(keys(&mut editor, "rX"));
    assert_eq!(editor.buffer().text(), "abcdef\nnext\nlast");
    editor.handle(Event::ReadonlyWarningDone {
        request,
        interrupted: true,
    });
    assert_eq!(editor.buffer().text(), "abcdef\nnext\nlast");
    assert_eq!(editor.buffer().undo_sequence(), 1);
    assert!(!editor.is_modified());
}
#[test]
fn put_completes_even_when_the_warning_is_interrupted() {
    let mut editor = editor();
    keys(&mut editor, "yy");
    let request = warning(keys(&mut editor, "p"));
    assert_eq!(editor.buffer().text(), "abcdef\nnext\nlast");
    editor.handle(Event::ReadonlyWarningDone {
        request,
        interrupted: true,
    });
    assert_eq!(editor.buffer().text(), "abcdef\nabcdef\nnext\nlast");
    assert_eq!(editor.cursor(), (1, 0));
    assert!(editor.is_modified());
    assert!(editor.message().is_none());
}

#[test]
fn uppercase_change_aliases_use_the_same_operator_and_insert_history() {
    for (alias, expanded) in [("C", "c$"), ("S", "cc")] {
        let mut actual = Editor::with_text("abcdef\nnext".into());
        let mut expected = Editor::with_text("abcdef\nnext".into());
        keys(&mut actual, &format!("{alias}Z\x1b"));
        keys(&mut expected, &format!("{expanded}Z\x1b"));
        assert_eq!(actual.buffer().text(), expected.buffer().text(), "{alias}");
        assert_eq!(actual.cursor(), expected.cursor(), "{alias}");
        assert_eq!(actual.registers(), expected.registers(), "{alias}");
        keys(&mut actual, "j.");
        keys(&mut expected, "j.");
        assert_eq!(
            actual.buffer().text(),
            expected.buffer().text(),
            "{alias} repeat"
        );
    }
}

#[test]
fn interrupted_inclusive_operator_keeps_the_last_utf8_byte_in_the_end_mark() {
    let mut editor = Editor::with_text("日本語\nnext".into());
    editor.set_option("ro", OptionValue::Bool(true)).unwrap();
    let request = warning(keys(&mut editor, "c$"));
    editor.handle(Event::ReadonlyWarningDone {
        request,
        interrupted: true,
    });
    assert_eq!(editor.buffer().text(), "日本語\nnext");
    assert_eq!(
        editor.buffer().mark(']').unwrap(),
        rv_core::Pos { line: 0, byte: 8 }
    );
}

#[test]
fn changing_after_a_warning_keeps_the_operator_for_dot_repeat() {
    let mut editor = editor();
    let request = warning(keys(&mut editor, "cwZ\x1b"));
    assert_eq!(editor.buffer().text(), "abcdef\nnext\nlast");
    editor.handle(Event::ReadonlyWarningDone {
        request,
        interrupted: false,
    });
    assert_eq!(editor.buffer().text(), "Z\nnext\nlast");
    keys(&mut editor, "j.");
    assert_eq!(editor.buffer().text(), "Z\nZ\nlast");
}

#[test]
fn inclusive_delete_on_an_empty_line_does_not_save_or_warn() {
    let mut editor = Editor::with_text("\nnext".into());
    editor.set_option("ro", OptionValue::Bool(true)).unwrap();
    let effects = keys(&mut editor, "d$");
    assert!(
        !effects
            .iter()
            .any(|effect| matches!(effect, Effect::WarnReadonly { .. }))
    );
    assert_eq!(editor.buffer().undo_sequence(), 0);
}

#[test]
fn interrupted_linewise_put_into_an_empty_line_stops_at_the_second_save() {
    let mut editor = Editor::with_text("".into());
    editor.set_option("ro", OptionValue::Bool(true)).unwrap();
    keys(&mut editor, "yy");
    let request = warning(keys(&mut editor, "p"));
    editor.handle(Event::ReadonlyWarningDone {
        request,
        interrupted: true,
    });
    assert_eq!(editor.buffer().text(), "");
    assert_eq!(editor.cursor(), (0, 0));
    assert!(!editor.is_modified());
    assert_eq!(editor.buffer().undo_sequence(), 1);
}

#[test]
fn change_in_a_new_empty_buffer_warns_and_reserves_an_undo_header() {
    for command in ["cc\x1b", "cw\x1b", "c$\x1b", "ciw\x1b"] {
        for interrupted in [false, true] {
            let mut editor = Editor::default();
            editor.set_option("ro", OptionValue::Bool(true)).unwrap();
            let request = warning(keys(&mut editor, command));
            editor.handle(Event::ReadonlyWarningDone {
                request,
                interrupted,
            });
            assert_eq!(editor.buffer().text(), "");
            assert_eq!(
                editor.buffer().undo_sequence(),
                1,
                "{command:?} {interrupted}"
            );
            assert!(!editor.is_modified());
            assert_eq!(editor.mode(), rv_engine::Mode::Normal);
        }
    }
}

#[test]
fn search_operator_delivers_the_warning_from_its_enter_event() {
    let mut editor = editor();
    keys(&mut editor, "d/next");
    let request = warning(editor.handle(Event::Key(Key::Enter)));
    assert_eq!(editor.buffer().text(), "abcdef\nnext\nlast");
    editor.handle(Event::ReadonlyWarningDone {
        request,
        interrupted: false,
    });
    assert_eq!(editor.buffer().text(), "next\nlast");
}
#[test]
fn interrupted_black_hole_x_does_not_record_the_yank_operation_marks() {
    let mut editor = editor();
    let before = (editor.buffer().mark('['), editor.buffer().mark(']'));
    let request = warning(keys(&mut editor, "\"_x"));
    editor.handle(Event::ReadonlyWarningDone {
        request,
        interrupted: true,
    });
    assert_eq!(
        (editor.buffer().mark('['), editor.buffer().mark(']')),
        before
    );
}

#[test]
fn successful_line_changes_replace_the_warning_footer() {
    for command in ["dd", "J"] {
        let mut editor = editor();
        let request = warning(keys(&mut editor, command));
        editor.handle(Event::ReadonlyWarningDone {
            request,
            interrupted: false,
        });
        assert!(editor.message().is_none(), "{command}");
    }
    let mut editor = editor();
    let request = warning(keys(&mut editor, "dG"));
    editor.handle(Event::ReadonlyWarningDone {
        request,
        interrupted: false,
    });
    assert_eq!(editor.message(), Some("--No lines in buffer--"));
    assert!(editor.message_keeps_text_cursor());
}
#[test]
fn inserted_text_clears_the_warning_before_escaping_to_normal_mode() {
    let mut editor = editor();
    let request = warning(keys(&mut editor, "cwZ\x1b"));
    editor.handle(Event::ReadonlyWarningDone {
        request,
        interrupted: false,
    });
    assert_eq!(editor.buffer().text(), "Z\nnext\nlast");
    assert!(editor.message().is_none());
}

#[test]
fn interrupted_insert_entry_clears_the_mode_and_warning_footer() {
    for command in ["i", "a", "o", "O"] {
        let mut editor = editor();
        let request = warning(keys(&mut editor, command));
        editor.handle(Event::ReadonlyWarningDone {
            request,
            interrupted: true,
        });
        assert_eq!(editor.mode(), rv_engine::Mode::Normal);
        assert!(editor.message().is_none(), "{command}");
        assert!(!editor.readonly_insert_warning_visible());
    }
}

fn saved_with_an_older_replace() -> Editor {
    let mut editor = Editor::with_text("abcdef\nnext\nlast".into());
    keys(&mut editor, "rA");
    let effects = editor
        .execute_file_command(rv_engine::FileCommand::Write {
            path: Some("saved".into()),
            force: false,
            quit: false,
        })
        .unwrap();
    let Effect::SaveFile {
        request, snapshot, ..
    } = &effects[0]
    else {
        panic!("save")
    };
    editor.handle(Event::FileSaved {
        request: *request,
        result: Ok(rv_core::SavedMeta {
            report: None,
            new_file: false,
            version: snapshot.version(),
            meta: rv_core::FileMeta {
                modified: None,
                len: snapshot.len_bytes() as u64 + 1,
            },
        }),
    });
    editor.set_option("ro", OptionValue::Bool(true)).unwrap();
    editor
}
#[test]
fn interrupted_operators_replace_the_older_dot_command() {
    for (command, expected, cursor) in [
        ("dd", "next\nlast", (0, 0)),
        ("dw", "\nnext\nlast", (0, 0)),
        ("J", "Abcdef next\nlast", (0, 6)),
        ("~", "abcdef\nnext\nlast", (0, 1)),
        ("guw", "abcdef\nnext\nlast", (0, 0)),
        ("gUw", "ABCDEF\nnext\nlast", (0, 0)),
    ] {
        let mut editor = saved_with_an_older_replace();
        let request = warning(keys(&mut editor, command));
        editor.handle(Event::ReadonlyWarningDone {
            request,
            interrupted: true,
        });
        assert_eq!(editor.buffer().text(), "Abcdef\nnext\nlast");
        keys(&mut editor, ".");
        assert_eq!(editor.buffer().text(), expected, "{command}");
        assert_eq!(editor.cursor(), cursor, "{command}");
        assert_eq!(editor.buffer().undo_sequence(), 3, "{command}");
    }
}

#[test]
fn interrupted_change_dot_waits_for_new_insert_input() {
    for (command, expected) in [
        ("cc", "Z\nnext\nlast"),
        ("cw", "Z\nnext\nlast"),
        ("s", "Zbcdef\nnext\nlast"),
    ] {
        let mut editor = saved_with_an_older_replace();
        let request = warning(keys(&mut editor, command));
        editor.handle(Event::ReadonlyWarningDone {
            request,
            interrupted: true,
        });
        keys(&mut editor, ".Z\x1b");
        assert_eq!(editor.buffer().text(), expected, "{command}");
        assert_eq!(editor.mode(), rv_engine::Mode::Normal);
    }
}
