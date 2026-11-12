use rv_core::{FileMeta, FileOptions, Loaded, SavedMeta};
use rv_engine::{Editor, Effect, Event, Key, OptionValue, RequestId};
use std::rc::Rc;

fn editor() -> Editor {
    Editor::with_text("alpha\n beta\nlast".into()).with_ex_handler(Rc::new(rv_ex::Executor))
}
fn command(editor: &mut Editor, text: &str) {
    for ch in format!(":{text}").chars() {
        editor.handle(Event::Key(Key::Char(ch)));
    }
    editor.handle(Event::Key(Key::Enter));
}
fn answer(editor: &mut Editor, text: &str) -> Vec<Effect> {
    let mut effects = Vec::new();
    for ch in text.chars() {
        effects = editor.handle(Event::Key(Key::Char(ch)));
    }
    effects
}
fn saved(request: RequestId, version: u64) -> Event {
    Event::FileSaved {
        request,
        result: Ok(SavedMeta {
            report: None,
            new_file: true,
            meta: FileMeta {
                modified: None,
                len: 17,
            },
            version,
        }),
    }
}
fn loaded(request: RequestId) -> Event {
    Event::FileLoaded {
        request,
        result: Ok(Loaded {
            text: "added".into(),
            readonly: false,
            options: FileOptions::default(),
            meta: Some(FileMeta {
                modified: None,
                len: 6,
            }),
            recovery: None,
            roundtrip_warning: false,
        }),
    }
}
#[test]
fn interrupting_a_range_save_detaches_its_question_but_keeps_the_save() {
    for name in ["write", "wq"] {
        for response in ["y", "Yy"] {
            for signal in [false, true] {
                let mut e = editor();
                command(&mut e, &format!("3,1{name} other | set nu"));
                let effects = answer(&mut e, response);
                let (request, version) = effects
                    .iter()
                    .find_map(|effect| match effect {
                        Effect::SaveFile {
                            request, snapshot, ..
                        } => Some((*request, snapshot.version())),
                        _ => None,
                    })
                    .expect("save");
                e.handle(if signal {
                    Event::Interrupt
                } else {
                    Event::Key(Key::Char('\x03'))
                });
                let transcript = e.range_confirmation_bytes().map(<[u8]>::to_vec);
                assert!(e.handle(saved(request, version)).is_empty());
                assert_eq!(e.range_confirmation_bytes(), transcript.as_deref());
                assert!(e.history_output().is_none());
                assert!(!e.command_needs_response());
                assert_eq!(e.buffer().text(), "alpha\n beta\nlast");
                assert!(!e.is_modified());
                assert_eq!(e.option("number"), Some(&OptionValue::Bool(false)));
                assert!(e.handle(saved(request, version)).is_empty());
            }
        }
    }
}
#[test]
fn a_cancelled_range_read_cannot_answer_a_new_question() {
    let mut e = editor();
    command(&mut e, "3,1read other | set nu");
    let effects = answer(&mut e, "Yy");
    let request = effects
        .iter()
        .find_map(|effect| match effect {
            Effect::LoadFile { request, .. } => Some(*request),
            _ => None,
        })
        .expect("read");
    e.handle(Event::Interrupt);
    command(&mut e, "3,1delete");
    let transcript = e.range_confirmation_bytes().map(<[u8]>::to_vec);
    assert!(e.handle(loaded(request)).is_empty());
    assert!(e.range_confirmation_is_pending());
    assert_eq!(e.range_confirmation_bytes(), transcript.as_deref());
    assert_eq!(e.buffer().text(), "alpha\n beta\nlast");
    answer(&mut e, "n");
    assert_eq!(e.option("number"), Some(&OptionValue::Bool(false)));
}
#[test]
fn a_duplicate_save_does_not_release_a_new_range_read_or_its_typed_queue() {
    let mut e = editor();
    command(&mut e, "3,1write other | set nu");
    let effects = answer(&mut e, "y");
    let (save, version) = effects
        .iter()
        .find_map(|effect| match effect {
            Effect::SaveFile {
                request, snapshot, ..
            } => Some((*request, snapshot.version())),
            _ => None,
        })
        .expect("save");
    e.handle(Event::Interrupt);
    assert!(e.handle(saved(save, version)).is_empty());
    command(&mut e, "3,1read payload | set nu");
    let effects = answer(&mut e, "y");
    let read = effects
        .iter()
        .find_map(|effect| match effect {
            Effect::LoadFile { request, .. } => Some(*request),
            _ => None,
        })
        .expect("read");
    let transcript = e.range_confirmation_bytes().map(<[u8]>::to_vec);
    for key in [Key::Char('i'), Key::Char('X'), Key::Escape] {
        e.handle(Event::Key(key));
    }
    assert!(e.handle(saved(save, version)).is_empty());
    assert_eq!(e.range_confirmation_bytes(), transcript.as_deref());
    assert_eq!(e.buffer().text(), "alpha\n beta\nlast");
    assert_eq!(e.option("number"), Some(&OptionValue::Bool(false)));
    e.handle(loaded(read));
    assert_eq!(e.option("number"), Some(&OptionValue::Bool(true)));
    assert_eq!(e.buffer().text(), "alpha\n beta\nlast\nXadded");
}
