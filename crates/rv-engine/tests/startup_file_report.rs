use rv_core::{FileFormat, FileMeta, FileOptions, Loaded};
use rv_engine::{Editor, Effect, Event};

fn loaded(text: &str, bytes: u64) -> Loaded {
    Loaded {
        text: text.into(),
        readonly: false,
        options: FileOptions::default(),
        recovery: None,
        roundtrip_warning: false,
        meta: Some(FileMeta {
            len: bytes,
            modified: None,
        }),
    }
}
fn startup(input: Loaded) -> Editor {
    let mut editor = Editor::default();
    editor.handle(Event::Resize { cols: 80, rows: 24 });
    let Effect::LoadFile { request, .. } = editor.open_startup_file("source".into(), None)[0]
    else {
        panic!("load")
    };
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(input),
    });
    editor
}
#[test]
fn startup_reports_source_counts_without_requesting_an_acknowledgement() {
    let editor = startup(loaded("  abc\nlast", 11));
    assert_eq!(editor.message(), Some("\"source\" 2L, 11B"));
    assert!(editor.message_keeps_text_cursor());
    assert!(!editor.command_needs_response());
    assert_eq!(editor.cursor(), (0, 2));
}
#[test]
fn startup_uses_encoded_bytes_and_incomplete_dos_flags() {
    let mut input = loaded("abc\nlast", 9);
    input.options.format = FileFormat::Dos;
    input.options.endofline = false;
    assert_eq!(
        startup(input).message(),
        Some("\"source\" [noeol][dos] 2L, 9B")
    );
}
#[test]
fn startup_counts_empty_and_bom_only_files_as_zero_lines() {
    for bytes in [0, 3] {
        let mut input = loaded("", bytes);
        input.options.bom = bytes == 3;
        assert_eq!(
            startup(input).message(),
            Some(format!("\"source\" 0L, {bytes}B").as_str())
        );
    }
}
#[test]
fn startup_missing_file_uses_the_short_new_label() {
    let mut input = loaded("", 0);
    input.meta = None;
    assert_eq!(startup(input).message(), Some("\"source\" [New]"));
}
#[test]
fn startup_reports_readonly_access() {
    let mut input = loaded("abc", 4);
    input.readonly = true;
    let editor = startup(input);
    assert!(editor.readonly());
    assert_eq!(editor.message(), Some("\"source\" [readonly] 1L, 4B"));
}
#[test]
fn startup_file_info_is_unkept_across_a_same_size_redraw() {
    let mut editor = startup(loaded("abc", 4));
    assert!(editor.message().is_some());
    editor.handle(Event::Resize { cols: 80, rows: 24 });
    assert!(editor.message().is_none());
    assert_eq!(editor.buffer().text(), "abc");
}
#[test]
fn low_level_open_remains_quiet() {
    let mut editor = Editor::default();
    let Effect::LoadFile { request, .. } = editor.open_file("source".into())[0] else {
        panic!("load")
    };
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(loaded("abc", 4)),
    });
    assert!(editor.message().is_none());
}
#[test]
fn startup_preserves_the_roundtrip_diagnostic_instead_of_success_info() {
    let mut input = loaded("abc", 4);
    input.roundtrip_warning = true;
    let editor = startup(input);
    assert!(editor.message().unwrap().contains("往復変換"));
}

#[test]
fn file_reports_shorten_only_a_complete_home_directory_prefix() {
    for (path, expected) in [
        ("/users/me/source", "~/source"),
        ("/users/me-too/source", "/users/me-too/source"),
    ] {
        let mut editor = Editor::default();
        editor.set_home_directory(Some("/users/me".into()));
        let Effect::LoadFile { request, .. } = editor.open_startup_file(path.into(), None)[0]
        else {
            panic!("load")
        };
        editor.handle(Event::FileLoaded {
            request,
            result: Ok(loaded("abc", 4)),
        });
        assert_eq!(
            editor.message(),
            Some(format!("\"{expected}\" 1L, 4B").as_str())
        );
        assert_eq!(editor.file_state().unwrap().path.to_str(), Some(path));
    }
}
#[test]
fn home_shortening_precedes_width_truncation_and_also_applies_to_edit() {
    let mut editor = Editor::default();
    editor.set_home_directory(Some("/a/very/long/home/directory".into()));
    editor.handle(Event::Resize { cols: 20, rows: 24 });
    let effects = editor
        .execute_file_command(rv_engine::FileCommand::Edit {
            path: Some("/a/very/long/home/directory/abc".into()),
            force: true,
        })
        .unwrap();
    let Effect::LoadFile { request, .. } = effects[0] else {
        panic!("load")
    };
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(loaded("abc", 4)),
    });
    assert_eq!(editor.message(), Some("\"~/abc\" 1L, 4B"));
}

#[test]
fn startup_reports_the_argument_spelling_but_keeps_the_short_buffer_name() {
    let mut editor = Editor::default();
    editor.set_home_directory(Some("/home/example".into()));
    editor.set_startup_file_report_name(Some("/home/example/source".into()));
    let Effect::LoadFile { request, .. } = editor.open_startup_file("source".into(), None)[0]
    else {
        panic!("load")
    };
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(loaded("abc", 4)),
    });
    assert_eq!(editor.message(), Some("\"~/source\" 1L, 4B"));
    assert_eq!(editor.file_state().unwrap().path.to_str(), Some("source"));
    let effects = editor
        .execute_file_command(rv_engine::FileCommand::Edit {
            path: Some("other".into()),
            force: true,
        })
        .unwrap();
    let Effect::LoadFile { request, .. } = effects[0] else {
        panic!("load")
    };
    editor.handle(Event::FileLoaded {
        request,
        result: Ok(loaded("xyz", 4)),
    });
    assert_eq!(editor.message(), Some("\"other\" 1L, 4B"));
}
