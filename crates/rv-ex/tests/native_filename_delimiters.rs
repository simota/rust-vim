use rv_engine::{ByteText, Editor, Effect, Event, ExHandler};
use std::{os::unix::ffi::OsStrExt, rc::Rc};

fn named_editor() -> Editor {
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    let effects = editor.open_file("foo".into());
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}");
    };
    editor.handle(Event::FileLoaded {
        request: *request,
        result: Ok(rv_core::Loaded {
            readonly: false,
            text: "old".into(),
            options: Default::default(),
            meta: None,
            recovery: None,
            roundtrip_warning: false,
        }),
    });
    editor
}

#[test]
fn unnamed_buffers_expand_through_absolute_parent_before_appending_a_file() {
    use std::path::Path;
    for marker in ["%", "#1"] {
        let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
        let effects = editor.execute_ex(&format!("write {marker}:p:h/out"));
        let [Effect::ResolveFilename { request, path }] = effects.as_slice() else {
            panic!("{marker}: {effects:?} {:?}", editor.message());
        };
        assert!(path.as_os_str().is_empty());
        assert!(editor.ex_filename('%').is_none());
        let effects = editor.handle(Event::FilenameResolved {
            request: *request,
            result: Ok(rv_engine::ResolvedFilename {
                value: "/work/".into(),
                absolute: "/work/".into(),
            }),
        });
        let [Effect::SaveFile { request, path, .. }] = effects.as_slice() else {
            panic!("{effects:?}");
        };
        assert_eq!(path, Path::new("/work/out"));
        assert!(editor.ex_filename('%').is_none());
        editor.handle(Event::FileWriteInitialized { request: *request });
        assert_eq!(editor.ex_filename('%'), Some(Path::new("/work/out")));
    }
}

#[test]
fn existing_unnamed_buffers_and_missing_alternates_have_distinct_errors() {
    for (command, expected) in [
        (
            "write %:p/out",
            "E499: Empty file name for '%' or '#', only works with \":p:h\"",
        ),
        (
            "write #1",
            "E499: Empty file name for '%' or '#', only works with \":p:h\"",
        ),
        (
            "write #",
            "E194: No alternate file name to substitute for '#'",
        ),
        (
            "write #0",
            "E194: No alternate file name to substitute for '#'",
        ),
        (
            "write #99",
            "E194: No alternate file name to substitute for '#'",
        ),
    ] {
        let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
        assert!(editor.execute_ex(command).is_empty(), "{command}");
        assert_eq!(editor.message(), Some(expected), "{command}");
        assert!(editor.message_keeps_text_cursor(), "{command}");
    }
}

fn cases() -> Vec<(Vec<u8>, Vec<u8>)> {
    fn hex(text: &str) -> Vec<u8> {
        assert_eq!(text.len() % 2, 0);
        text.as_bytes()
            .chunks_exact(2)
            .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
            .collect()
    }
    include_str!("fixtures/native_filename_delimiters.tsv")
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| {
            let (input, output) = line.split_once('\t').unwrap();
            (hex(input), hex(output))
        })
        .collect()
}

#[test]
fn filename_delimiters_preserve_native_bytes_and_partial_unicode_suffixes() {
    let cases = cases();
    assert_eq!(cases.len(), 264);
    for (modifier, expected) in &cases {
        let mut editor = named_editor();
        let mut command = b"write! %".to_vec();
        command.extend_from_slice(modifier);
        let effects = editor.execute_ex_text(&ByteText::from_bytes(&command));
        let [Effect::SaveFile { path, .. }] = effects.as_slice() else {
            panic!("{modifier:?}: {effects:?} {:?}", editor.message());
        };
        assert_eq!(
            path.as_os_str().as_bytes(),
            expected.as_slice(),
            "{modifier:?}"
        );
        assert_eq!(editor.buffer().text(), "old");
    }
}

#[test]
fn completion_and_shell_share_native_delimiter_consumption() {
    let cases = cases();
    for (modifier, expected) in &cases {
        let mut editor = named_editor();
        let mut bytes = b"%".to_vec();
        bytes.extend_from_slice(modifier);
        let pattern = ByteText::from_bytes(&bytes);
        let expression = rv_ex::Executor
            .completion_filename_expression(&editor, &pattern)
            .unwrap();
        let value = rv_ex::expand_completion_filename_pattern(
            &pattern,
            Some(&expression),
            false,
            |_, _| panic!("unexpected IO: {modifier:?}"),
        );
        assert_eq!(
            value.as_slice(),
            expected.as_slice(),
            "completion {modifier:?}"
        );
        let mut command = b"!printf ".to_vec();
        command.extend_from_slice(&bytes);
        let effects = editor.execute_ex_text(&ByteText::from_bytes(&command));
        let [Effect::RunShell { command, .. }] = effects.as_slice() else {
            panic!("shell {modifier:?}: {effects:?} {:?}", editor.message());
        };
        let mut expected_command = b"printf ".to_vec();
        expected_command.extend_from_slice(expected);
        assert_eq!(
            command.as_os_str().as_bytes(),
            expected_command,
            "shell {modifier:?}"
        );
    }
}
