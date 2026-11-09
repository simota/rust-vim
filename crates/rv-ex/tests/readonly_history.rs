use rv_core::{FileMeta, SavedMeta};
use rv_engine::{Editor, Effect, Event, FileCommand, Key, OptionValue, RequestId};
use std::rc::Rc;
fn saved() -> Editor {
    let mut editor =
        Editor::with_text("abcdef\nnext".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    for key in "xxx".chars() {
        editor.handle(Event::Key(Key::Char(key)));
    }
    let effects = editor
        .execute_file_command(FileCommand::Write {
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
        result: Ok(SavedMeta {
            version: snapshot.version(),
            meta: FileMeta {
                modified: None,
                len: snapshot.len_bytes() as u64 + 1,
            },
        }),
    });
    editor.set_option("ro", OptionValue::Bool(true)).unwrap();
    assert!(!editor.is_modified());
    editor
}
fn warning(effects: Vec<Effect>) -> RequestId {
    effects
        .into_iter()
        .find_map(|e| match e {
            Effect::WarnReadonly { request } => Some(request),
            _ => None,
        })
        .expect("readonly warning")
}
#[test]
fn undo_warns_before_replaying_a_saved_change() {
    for interrupted in [false, true] {
        let mut e = saved();
        let request = warning(e.execute_ex("undo"));
        assert_eq!(e.buffer().text(), "def\nnext");
        assert_eq!(e.buffer().undo_sequence(), 3);
        e.handle(Event::ReadonlyWarningDone {
            request,
            interrupted,
        });
        assert_eq!(e.buffer().text(), "cdef\nnext");
        assert_eq!(e.buffer().undo_sequence(), 2);
        assert_eq!(e.buffer().latest_undo_sequence(), 3);
        assert!(e.is_modified());
    }
}
#[test]
fn numeric_history_keeps_the_bar_tail_behind_its_warning() {
    for (command, completed) in [
        ("earlier 9|normal! x", "bcdef\nnext"),
        ("undo|normal! x", "def\nnext"),
    ] {
        for interrupted in [false, true] {
            let mut e = saved();
            let request = warning(e.execute_ex(command));
            assert_eq!(e.buffer().text(), "def\nnext");
            e.handle(Event::ReadonlyWarningDone {
                request,
                interrupted,
            });
            assert_eq!(
                e.buffer().text(),
                if interrupted { "cdef\nnext" } else { completed }
            );
            assert_eq!(e.buffer().undo_sequence(), if interrupted { 2 } else { 4 });
            if interrupted {
                e.handle(Event::Key(Key::Enter));
            }
            assert!(!e.command_is_pending());
            e.handle(Event::ReadonlyWarningDone {
                request,
                interrupted: false,
            });
            assert_eq!(
                e.buffer().text(),
                if interrupted { "cdef\nnext" } else { completed }
            );
        }
    }
}

#[test]
fn interrupted_bar_history_preserves_the_previous_colon_register() {
    for base in ["undo", "earlier 9"] {
        for tail in ["", "|normal! x"] {
            for interrupted in [false, true] {
                let mut editor = saved();
                for c in ":set ro\r".chars() {
                    editor.handle(Event::Key(if c == '\r' {
                        Key::Enter
                    } else {
                        Key::Char(c)
                    }));
                }
                let command = format!("{base}{tail}");
                let mut effects = Vec::new();
                for c in format!(":{command}\r").chars() {
                    effects.extend(editor.handle(Event::Key(if c == '\r' {
                        Key::Enter
                    } else {
                        Key::Char(c)
                    })));
                }
                let request = warning(effects);
                editor.handle(Event::ReadonlyWarningDone {
                    request,
                    interrupted,
                });
                assert_eq!(
                    editor
                        .register(rv_engine::RegisterName::new(':').unwrap())
                        .unwrap()
                        .text
                        .as_str(),
                    if interrupted && !tail.is_empty() {
                        "set ro"
                    } else {
                        &command
                    },
                    "{command}: interrupted={interrupted}"
                );
            }
        }
    }
}
