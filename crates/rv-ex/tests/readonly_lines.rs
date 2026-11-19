use rv_engine::{Editor, Effect, Event, Key, OptionValue, RegisterName, RequestId};
use std::rc::Rc;
fn editor() -> Editor {
    let mut e =
        Editor::with_text("abcdef\nnext\nlast".into()).with_ex_handler(Rc::new(rv_ex::Executor));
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
        .expect("line edit must wait before undo save")
}

#[test]
fn readonly_line_edit_tail_keeps_the_warning_and_preceding_output() {
    let mut e = editor();
    for key in ":1p | 1copy $ | 1,2p".chars() {
        assert!(e.handle(Event::Key(Key::Char(key))).is_empty());
    }
    let request = warning(e.handle(Event::Key(Key::Enter)));
    assert_eq!(e.buffer().text(), "abcdef\nnext\nlast");
    assert_eq!(e.readonly_line_messages()[0].text(), "abcdef");
    assert!(
        e.handle(Event::ReadonlyWarningDone {
            request,
            interrupted: false,
        })
        .is_empty()
    );
    assert_eq!(e.buffer().text(), "abcdef\nnext\nlast\nabcdef");
    let output = e.history_output().expect("combined readonly output");
    assert_eq!(
        output.raw_lines(),
        ["abcdef", rv_engine::READONLY_WARNING, "abcdef", "next"]
    );
    assert!(output.restores_edited_body());
}
#[test]
fn delete_records_registers_before_warning_and_cancels_the_bar_tail() {
    for interrupted in [false, true] {
        let mut e = editor();
        let request = warning(e.execute_ex("delete|normal! x"));
        assert_eq!(e.buffer().text(), "abcdef\nnext\nlast");
        assert_eq!(e.buffer().undo_sequence(), 0);
        assert_eq!(
            e.register(RegisterName::new('1').unwrap()).unwrap().text,
            "abcdef\n".into()
        );
        e.handle(Event::ReadonlyWarningDone {
            request,
            interrupted,
        });
        assert_eq!(
            e.buffer().text(),
            if interrupted {
                "abcdef\nnext\nlast"
            } else {
                "ext\nlast"
            }
        );
        assert_eq!(e.is_modified(), !interrupted);
        if interrupted {
            assert_eq!(e.buffer().undo_sequence(), 1);
            assert_eq!(e.message(), Some(rv_engine::READONLY_WARNING));
            assert!(e.message_acknowledgement().is_none());
        }
        assert!(!e.command_is_pending());
        let text = e.buffer().text();
        e.handle(Event::ReadonlyWarningDone {
            request,
            interrupted: false,
        });
        assert_eq!(e.buffer().text(), text);
    }
}
#[test]
fn copy_finishes_on_interrupt_but_drops_the_bar_tail() {
    let mut e = editor();
    let request = warning(e.execute_ex("1copy$|normal! x"));
    assert_eq!(e.buffer().text(), "abcdef\nnext\nlast");
    assert_eq!(
        e.buffer().mark('['),
        Some(rv_core::Pos { line: 3, byte: 0 })
    );
    e.handle(Event::ReadonlyWarningDone {
        request,
        interrupted: true,
    });
    assert_eq!(e.buffer().text(), "abcdef\nnext\nlast\nabcdef");
    assert_eq!(e.cursor(), (3, 0));
    assert!(e.is_modified());
    assert_eq!(e.buffer().undo_sequence(), 1);
}
#[test]
fn interrupted_move_leaves_only_its_copy_and_preserves_the_modified_state_through_redo() {
    for (command, expected) in [
        ("1move$", "abcdef\nnext\nlast\nabcdef"),
        ("3move0", "last\nabcdef\nnext\nlast"),
    ] {
        let mut e = editor();
        let request = warning(e.execute_ex(command));
        assert_eq!(e.buffer().text(), "abcdef\nnext\nlast");
        e.handle(Event::ReadonlyWarningDone {
            request,
            interrupted: true,
        });
        assert_eq!(e.buffer().text(), expected);
        assert!(!e.is_modified());
        assert_eq!(e.buffer().undo_sequence(), 1);
        assert!(e.message_acknowledgement().is_none());
        e.handle(Event::Key(Key::Char('u')));
        assert_eq!(e.buffer().text(), "abcdef\nnext\nlast");
        assert!(!e.is_modified());
        e.handle(Event::Key(Key::Char('\x12')));
        assert_eq!(e.buffer().text(), expected);
        assert!(!e.is_modified());
    }
}
#[test]
fn yank_and_adjacent_move_do_not_consume_the_warning() {
    let mut e = editor();
    assert!(
        !e.execute_ex("yank|1move1")
            .iter()
            .any(|effect| matches!(effect, Effect::WarnReadonly { .. }))
    );
    warning(e.execute_ex("delete"));
}

#[test]
fn saving_an_unreported_move_separates_the_saved_body_from_its_undo_parent() {
    use rv_core::{FileMeta, SavedMeta};
    use rv_engine::FileCommand;
    for (command, expected) in [
        ("1move$", "abcdef\nnext\nlast\nabcdef"),
        ("2delete", "abcdef\nnext\nlast"),
    ] {
        let mut e = editor();
        let request = warning(e.execute_ex(command));
        e.handle(Event::ReadonlyWarningDone {
            request,
            interrupted: true,
        });
        let effects = e
            .execute_file_command(FileCommand::Write {
                path: Some("saved".into()),
                force: true,
                quit: false,
            })
            .unwrap();
        let (request, version, len) = effects
            .into_iter()
            .find_map(|effect| match effect {
                Effect::SaveFile {
                    request, snapshot, ..
                } => Some((request, snapshot.version(), snapshot.len_bytes() as u64 + 1)),
                _ => None,
            })
            .expect("save");
        e.handle(Event::FileSaved {
            request,
            result: Ok(SavedMeta {
                report: None,
                new_file: false,
                version,
                meta: FileMeta {
                    modified: None,
                    len,
                },
            }),
        });
        assert!(!e.is_modified());
        e.handle(Event::Key(Key::Char('u')));
        assert_eq!(e.buffer().text(), "abcdef\nnext\nlast");
        assert!(e.is_modified());
        e.handle(Event::Key(Key::Char('\x12')));
        assert_eq!(e.buffer().text(), expected);
        assert!(!e.is_modified());
    }
}
