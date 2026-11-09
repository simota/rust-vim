use rv_core::{FileMeta, FileOptions, Loaded};
use rv_engine::{Editor, Effect, Event, Key};
use std::rc::Rc;
fn editor() -> Editor {
    let mut e = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    let Effect::LoadFile { request, .. } = e.open_file("source".into())[0] else {
        panic!("load")
    };
    e.handle(Event::FileLoaded {
        request,
        result: Ok(Loaded {
            readonly: false,
            text: "abc\nnext".into(),
            options: FileOptions::default(),
            meta: Some(FileMeta {
                modified: None,
                len: 9,
            }),
            recovery: None,
            roundtrip_warning: false,
        }),
    });
    e
}
#[test]
fn empty_file_owns_a_new_unnamed_buffer_and_retains_the_alternate() {
    let mut e = editor();
    let old = e.active_window_id();
    e.execute_ex("enew");
    assert_eq!(e.active_window_id(), old);
    assert_eq!(e.buffer().text(), "");
    assert!(e.buffer().is_empty_buffer());
    assert_eq!(e.special_registers()["%"][0], "");
    assert_eq!(e.special_registers()["#"][0], "source");
    assert_eq!(e.buffer().undo_sequence(), 0);
    assert!(!e.is_modified());
}
#[test]
fn empty_file_rejects_unsaved_changes() {
    let mut e = editor();
    e.handle(Event::Key(Key::Char('x')));
    e.execute_ex("enew");
    assert_eq!(e.buffer().text(), "bc\nnext");
    assert!(e.is_modified());
    assert!(e.message().is_some());
}
#[test]
fn forced_empty_file_discards_the_active_text() {
    let mut e = editor();
    e.handle(Event::Key(Key::Char('x')));
    e.execute_ex("enew!");
    assert_eq!(e.buffer().text(), "");
    assert!(!e.is_modified());
}
#[test]
fn empty_file_uses_global_buffer_defaults() {
    for command in ["setlocal ro", "set ro"] {
        let mut e = editor();
        e.execute_ex(command);
        e.execute_ex("enew");
        assert!(!e.readonly());
    }
}

#[test]
fn empty_file_rejects_a_filename_and_address() {
    for command in ["enew other", "1enew"] {
        let mut e = editor();
        e.execute_ex(command);
        assert_eq!(e.buffer().text(), "abc\nnext");
        assert!(e.message().is_some());
    }
}

#[test]
fn repeated_empty_file_retains_its_named_alternate() {
    let mut e = editor();
    e.execute_ex("enew|enew");
    assert_eq!(e.special_registers()["#"][0], "source");
}
