use rv_core::{FileOptions, Loaded};
use rv_engine::{Editor, Effect, Event, FileCommand, OptionScope, OptionValue, option_definition};
use std::rc::Rc;

fn editor() -> Editor {
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    let Effect::LoadFile { request, .. } = editor.open_file("current".into())[0] else {
        panic!("load request")
    };
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(Loaded {
            readonly: false,
            recovery: None,
            text: "abc".into(),
            options: FileOptions::default(),
            roundtrip_warning: false,
            meta: None,
        }),
    });
    editor
}

#[test]
fn readonly_is_a_buffer_option_with_native_local_and_global_assignment() {
    assert_eq!(option_definition("ro").unwrap().scope, OptionScope::Buffer);
    let mut editor = editor();
    for (command, local, global) in [
        ("setlocal ro", true, false),
        ("setglobal ro", true, true),
        ("setlocal noro", false, true),
        ("set ro!", true, true),
        ("set noro", false, false),
    ] {
        editor.execute_ex(command);
        assert_eq!(editor.message(), None, "{command}");
        assert_eq!(editor.option("readonly"), Some(&OptionValue::Bool(local)));
        assert_eq!(editor.global_option("ro"), Some(&OptionValue::Bool(global)));
    }
}

#[test]
fn logical_readonly_blocks_current_file_before_io_but_allows_a_copy() {
    let mut editor = editor();
    editor.set_option("ro", OptionValue::Bool(true)).unwrap();
    let error = editor
        .execute_file_command(FileCommand::Write {
            path: None,
            force: false,
            quit: false,
        })
        .unwrap_err();
    assert!(error.contains("E45"), "{error}");
    let effects = editor
        .execute_file_command(FileCommand::Write {
            path: Some("copy".into()),
            force: false,
            quit: false,
        })
        .unwrap();
    assert!(matches!(effects.as_slice(), [Effect::SaveFile { .. }]));
    assert_eq!(editor.option("ro"), Some(&OptionValue::Bool(true)));
}
