use rust_vim::config::{ConfigEntry, Startup};
use rv_core::{FileMeta, FileOptions, Loaded, SavedMeta};
use rv_engine::{Editor, Effect, Event};
use std::{path::PathBuf, rc::Rc};

#[test]
fn scripted_save_is_reported_once_at_startup_and_kept_after_acknowledgement() {
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    editor.set_home_directory(Some(PathBuf::from("/home/fixture")));
    let effects = editor.open_file("/home/fixture/src".into());
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}");
    };
    assert!(
        editor
            .handle(Event::FileLoaded {
                request: *request,
                result: Ok(Loaded {
                    readonly: false,
                    text: "one".into(),
                    options: FileOptions::default(),
                    recovery: None,
                    roundtrip_warning: false,
                    meta: Some(FileMeta {
                        modified: None,
                        len: 4,
                    }),
                }),
            })
            .is_empty()
    );
    let mut startup = Startup::new(
        "/home/fixture/init.vim".into(),
        vec![ConfigEntry::Command {
            line: 1,
            text: "write".into(),
        }],
        None,
    );
    let effects = startup.poll(&mut editor);
    let [
        Effect::SaveFile {
            request, snapshot, ..
        },
    ] = effects.as_slice()
    else {
        panic!("{effects:?}");
    };
    let effects = startup.handle(
        &mut editor,
        Event::FileSaved {
            request: *request,
            result: Ok(SavedMeta {
                report: None,
                new_file: false,
                meta: FileMeta {
                    modified: None,
                    len: 4,
                },
                version: snapshot.version(),
            }),
        },
    );
    assert!(effects.is_empty(), "{effects:?}");
    assert!(startup.is_complete());
    let output = editor.history_output().expect("startup write report");
    assert!(output.starts_on_blank_screen());
    assert_eq!(output.raw_lines(), ["\"~/src\" \"~/src\" 1L, 4B written"]);
    assert!(editor.handle(Event::Key(rv_engine::Key::Enter)).is_empty());
    assert_eq!(editor.message(), Some("\"~/src\" 1L, 4B written"));
}

#[test]
fn a_sourced_write_cannot_create_a_file_from_the_unread_startup_buffer() {
    for (command, diagnostic) in [
        ("write!", "E749: empty buffer"),
        ("write! other", "E749: empty buffer"),
        ("wq!", "E749: empty buffer"),
        (
            "set readonly | write",
            "E45: 'readonly' option is set (add ! to override)",
        ),
    ] {
        let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
        editor.set_home_directory(Some("/home/fixture".into()));
        let mut startup = Startup::new(
            "/home/fixture/init.vim".into(),
            vec![ConfigEntry::Command {
                line: 1,
                text: command.to_owned(),
            }],
            Some("/home/fixture/src".into()),
        );
        let effects = startup.poll(&mut editor);
        let [Effect::LoadFile { request, path }] = effects.as_slice() else {
            panic!("{command}: {effects:?}");
        };
        assert_eq!(path, &PathBuf::from("/home/fixture/src"));
        let effects = startup.handle(
            &mut editor,
            Event::FileLoaded {
                request: *request,
                result: Ok(Loaded {
                    readonly: false,
                    text: "one".into(),
                    options: FileOptions::default(),
                    recovery: None,
                    roundtrip_warning: false,
                    meta: Some(FileMeta {
                        modified: None,
                        len: 4,
                    }),
                }),
            },
        );
        assert!(effects.is_empty(), "{effects:?}");
        let output = editor.history_output().expect("startup write diagnostic");
        assert!(output.starts_on_blank_screen());
        assert_eq!(
            output.raw_lines(),
            [
                "Error detected while processing /home/fixture/init.vim:",
                "line    1:",
                diagnostic,
            ],
            "{command}"
        );
        assert!(editor.handle(Event::Key(rv_engine::Key::Enter)).is_empty());
        assert_eq!(editor.buffer().text(), "one");
        assert!(editor.message().unwrap().contains("1L, 4B"));
    }
}
