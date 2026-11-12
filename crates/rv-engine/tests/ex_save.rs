use std::cell::RefCell;
use std::rc::Rc;

use rv_core::{FileMeta, FileOptions, IoError, Loaded, RecoveryInfo, SavedMeta};
use rv_engine::{
    Editor, Effect, Event, ExHandler, FileCommand, Key, KeySource, QueuedKey, Register,
    RegisterKind, RegisterName, RequestId,
};

#[derive(Default)]
struct Handler {
    calls: RefCell<Vec<String>>,
}
impl ExHandler for Handler {
    fn execute(&self, editor: &mut Editor, command: &str) -> Result<Vec<Effect>, String> {
        self.calls.borrow_mut().push(command.into());
        match command {
            "recover_then_quit" => {
                let effects = editor.execute_file_command(FileCommand::Recover)?;
                let Effect::RecoverFile { request, .. } = &effects[0] else {
                    panic!()
                };
                editor.defer_ex_after_save(*request, "quit".into())?;
                Ok(effects)
            }
            "save" | "save_then_quit" | "save_twice" | "wq_then_fail" => {
                let effects = editor.execute_file_command(FileCommand::Write {
                    path: Some("file".into()),
                    force: false,
                    quit: command == "wq_then_fail",
                })?;
                let Effect::SaveFile { request, .. } = &effects[0] else {
                    panic!()
                };
                let next = match command {
                    "save_then_quit" => "quit",
                    "save_twice" => "save_then_quit",
                    "wq_then_fail" => "fail",
                    _ => "",
                };
                editor.defer_ex_after_save(*request, next.into())?;
                Ok(effects)
            }
            "quit" => editor.execute_file_command(FileCommand::Quit { force: false }),
            "fail" => Err("失敗".into()),
            "probe" => Ok(Vec::new()),
            _ => panic!("unexpected command {command}"),
        }
    }
}
fn keys(editor: &mut Editor, input: &str) -> Vec<Effect> {
    let mut effects = Vec::new();
    for c in input.chars() {
        effects.extend(editor.handle(Event::Key(match c {
            '\r' => Key::Enter,
            '\x1b' => Key::Escape,
            c => Key::Char(c),
        })));
    }
    effects
}
fn editor() -> (Editor, Rc<Handler>) {
    let handler = Rc::new(Handler::default());
    let mut editor = Editor::with_text("abc".into()).with_ex_handler(handler.clone());
    keys(&mut editor, "iX\x1b");
    (editor, handler)
}
fn request(effects: Vec<Effect>) -> (RequestId, u64) {
    assert_eq!(
        effects.len(),
        1,
        "no input continuation should spin during a save"
    );
    let Effect::SaveFile {
        request, snapshot, ..
    } = &effects[0]
    else {
        panic!()
    };
    assert_eq!(snapshot.text(), "Xabc");
    (*request, snapshot.version())
}
fn saved(request: RequestId, version: u64) -> Event {
    Event::FileSaved {
        request,
        result: Ok(SavedMeta {
            report: None,
            new_file: false,
            version,
            meta: FileMeta {
                modified: None,
                len: 5,
            },
        }),
    }
}
fn macro_keys(editor: &mut Editor, body: &str) -> Vec<Effect> {
    editor.set_register(
        RegisterName::new('a').unwrap(),
        Register {
            text: body.into(),
            kind: RegisterKind::Charwise,
        },
    );
    keys(editor, "@a")
}

#[test]
fn a_later_quit_waits_for_successful_save_completion() {
    let (mut editor, handler) = editor();
    let (id, version) = request(keys(&mut editor, ":save_then_quit\r"));
    assert_eq!(*handler.calls.borrow(), ["save_then_quit"]);
    assert_eq!(editor.handle(saved(id, version)), vec![Effect::Quit]);
    assert_eq!(*handler.calls.borrow(), ["save_then_quit", "quit"]);
}

#[test]
fn failure_or_wrong_version_never_runs_the_pending_ex_command() {
    for wrong_version in [false, true] {
        let (mut editor, handler) = editor();
        let (id, version) = request(keys(&mut editor, ":save_then_quit\r"));
        let event = if wrong_version {
            saved(id, version + 1)
        } else {
            Event::FileSaved {
                request: id,
                result: Err(IoError("disk full".into())),
            }
        };
        assert!(editor.handle(event).is_empty());
        assert_eq!(*handler.calls.borrow(), ["save_then_quit"]);
        assert!(editor.is_modified());
        assert!(editor.message().is_some());
    }
}

#[test]
fn typed_and_macro_keys_wait_and_resume_in_order_with_distinct_undo_groups() {
    let (mut editor, _) = editor();
    let (id, version) = request(macro_keys(&mut editor, ":save\riM\x1b"));
    assert!(keys(&mut editor, "iT\x1b").is_empty());
    assert_eq!(editor.buffer().text(), "Xabc");
    assert!(editor.handle(Event::ContinueInput).is_empty());
    assert!(editor.handle(saved(id, version)).is_empty());
    assert_eq!(editor.buffer().text(), "TMXabc");
    keys(&mut editor, "u");
    assert_eq!(editor.buffer().text(), "MXabc");
    keys(&mut editor, "u");
    assert_eq!(editor.buffer().text(), "Xabc");
    assert!(!editor.is_modified());
}

#[test]
fn failed_save_discards_macro_tail_but_keeps_queued_typed_input() {
    let (mut editor, handler) = editor();
    let (id, _) = request(macro_keys(&mut editor, ":save_then_quit\riM\x1b"));
    keys(&mut editor, "iT\x1b");
    assert!(
        editor
            .handle(Event::FileSaved {
                request: id,
                result: Err(IoError("disk full".into()))
            })
            .is_empty()
    );
    assert_eq!(editor.buffer().text(), "TXabc");
    assert_eq!(*handler.calls.borrow(), ["save_then_quit"]);
}

#[test]
fn stale_and_duplicate_completions_cannot_resume_or_release_queued_input() {
    let (mut editor, handler) = editor();
    let (id, version) = request(keys(&mut editor, ":save_then_quit\r"));
    keys(&mut editor, "iT\x1b");
    assert!(
        editor
            .handle(saved(RequestId(id.0 + 1), version))
            .is_empty()
    );
    assert_eq!(editor.buffer().text(), "Xabc");
    assert_eq!(editor.handle(saved(id, version)), vec![Effect::Quit]);
    assert!(editor.queued_keys().next().is_none());
    assert!(editor.handle(saved(id, version)).is_empty());
    assert_eq!(*handler.calls.borrow(), ["save_then_quit", "quit"]);
}

#[test]
fn successive_saves_bind_each_continuation_to_its_own_request() {
    let (mut editor, handler) = editor();
    let (first, version) = request(keys(&mut editor, ":save_twice\r"));
    let (second, second_version) = request(editor.handle(saved(first, version)));
    assert_ne!(first, second);
    assert!(editor.handle(saved(first, version)).is_empty());
    assert_eq!(
        editor.handle(saved(second, second_version)),
        vec![Effect::Quit]
    );
    assert_eq!(
        *handler.calls.borrow(),
        ["save_twice", "save_then_quit", "quit"]
    );
}

#[test]
fn write_quit_stops_the_pending_ex_tail_and_input_queue() {
    let (mut editor, handler) = editor();
    let (id, version) = request(keys(&mut editor, ":wq_then_fail\r"));
    keys(&mut editor, "iT\x1b");
    assert_eq!(editor.handle(saved(id, version)), vec![Effect::Quit]);
    assert_eq!(*handler.calls.borrow(), ["wq_then_fail"]);
    assert_eq!(editor.buffer().text(), "Xabc");
    assert!(editor.queued_keys().next().is_none());
}

#[test]
fn typed_interrupt_cancels_ex_and_write_quit_but_keeps_the_save_in_flight() {
    let (mut editor, handler) = editor();
    let (id, version) = request(macro_keys(&mut editor, ":wq_then_fail\riM\x1b"));
    editor.handle(Event::Input(vec![QueuedKey {
        key: Key::Char('\x03'),
        source: KeySource::Typed,
        remap: true,
    }]));
    keys(&mut editor, "iT\x1b");
    assert_eq!(editor.buffer().text(), "TXabc");
    assert!(editor.handle(saved(id, version)).is_empty());
    assert_eq!(*handler.calls.borrow(), ["wq_then_fail"]);
    assert!(editor.is_modified());
}

#[test]
fn invalid_or_duplicate_deferral_cannot_replace_the_original_continuation() {
    let (mut editor, handler) = editor();
    assert!(
        editor
            .defer_ex_after_save(RequestId(99), "fail".into())
            .is_err()
    );
    let effects = editor
        .execute_file_command(FileCommand::Write {
            path: Some("file".into()),
            force: false,
            quit: false,
        })
        .unwrap();
    let (id, version) = request(effects);
    editor.defer_ex_after_save(id, "probe".into()).unwrap();
    assert!(editor.defer_ex_after_save(id, "fail".into()).is_err());
    assert!(editor.handle(saved(id, version)).is_empty());
    assert_eq!(*handler.calls.borrow(), ["probe"]);
}

#[test]
fn direct_ex_entry_while_waiting_does_not_run_or_replace_the_waiting_command() {
    let (mut editor, handler) = editor();
    let (id, version) = request(keys(&mut editor, ":save_then_quit\r"));
    assert!(editor.execute_ex("quit").is_empty());
    assert_eq!(*handler.calls.borrow(), ["save_then_quit"]);
    assert_eq!(editor.handle(saved(id, version)), vec![Effect::Quit]);
}

#[test]
fn recovery_completion_can_resume_the_command_after_the_recovery_flag_is_cleared() {
    let handler = Rc::new(Handler::default());
    let mut editor = Editor::default().with_ex_handler(handler.clone());
    let Effect::LoadFile { request, .. } = editor.open_file("file".into()).remove(0) else {
        panic!()
    };
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(Loaded {
            readonly: false,
            text: "abc".into(),
            options: FileOptions::default(),
            roundtrip_warning: false,
            meta: None,
            recovery: Some(RecoveryInfo {
                backup: "backup".into(),
                expected: FileMeta {
                    modified: None,
                    len: 3,
                },
            }),
        }),
    });
    assert!(editor.is_modified());
    let effects = keys(&mut editor, ":recover_then_quit\r");
    let [
        Effect::RecoverFile {
            request, version, ..
        },
    ] = effects.as_slice()
    else {
        panic!()
    };
    assert_eq!(*handler.calls.borrow(), ["recover_then_quit"]);
    assert_eq!(editor.handle(saved(*request, *version)), vec![Effect::Quit]);
    assert!(editor.file_state().unwrap().recovery.is_none());
    assert_eq!(*handler.calls.borrow(), ["recover_then_quit", "quit"]);
}
