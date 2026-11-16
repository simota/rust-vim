use rv_core::{ByteText, FileOptions, Loaded, Pos};
use rv_engine::{Editor, Effect, Event, ExHandler, RegisterName};
use std::rc::Rc;

const SOURCE: &[u8] = b"start\n\xc3\xbf\n\xed\xa0\x80\n\xf4\x90\x80\x80\n\xf8\x88\x80\x80\x80\n\xfd\xbf\xbf\xbf\xbf\xbf";
const CASES: &[(&[u8], usize)] = &[
    (b"\xff", 1),
    (b"\xc3\xbf", 1),
    (b"\xed\xa0\x80", 2),
    (b"\xf4\x90\x80\x80", 3),
    (b"\xf8\x88\x80\x80\x80", 4),
    (b"\xfd\xbf\xbf\xbf\xbf\xbf", 5),
];
fn editor() -> Editor {
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    let effects = editor.open_file("input".into());
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    editor.handle(Event::FileLoaded {
        request: *request,
        result: Ok(Loaded {
            text: ByteText::from_bytes(SOURCE),
            options: FileOptions::default(),
            meta: None,
            readonly: false,
            recovery: None,
            roundtrip_warning: false,
        }),
    });
    editor.set_cursor(Pos::default());
    editor
}
fn search(editor: &Editor) -> Vec<u8> {
    editor
        .register(RegisterName::new('/').unwrap())
        .map_or_else(Vec::new, |register| register.text.to_bytes())
}
fn run(editor: &mut Editor, command: &[u8]) -> Result<Vec<Effect>, String> {
    rv_ex::Executor.execute_text(editor, &ByteText::from_bytes(command))
}
#[test]
fn native_search_addresses_move_in_both_directions_and_keep_pattern_bytes() {
    for &(pattern, line) in CASES {
        for delimiter in [b"/".as_slice(), b"?"] {
            let mut editor = editor();
            assert!(
                run(&mut editor, &[delimiter, pattern, delimiter].concat())
                    .unwrap()
                    .is_empty()
            );
            assert_eq!(editor.cursor(), (line, 0), "{pattern:?} {delimiter:?}");
            assert_eq!(search(&editor), pattern);
        }
    }
}
#[test]
fn native_range_before_delete_keeps_the_other_lines_and_original_search() {
    for &(pattern, line) in CASES {
        let mut editor = editor();
        assert!(
            run(&mut editor, &[b"/", pattern, b"/delete"].concat())
                .unwrap()
                .is_empty()
        );
        let mut lines: Vec<_> = SOURCE.split(|b| *b == b'\n').collect();
        lines.remove(line);
        assert_eq!(
            editor.buffer().snapshot().byte_text().to_bytes(),
            lines.join(&b'\n')
        );
        assert_eq!(search(&editor), pattern);
    }
}
#[test]
fn missing_native_address_reports_normalized_original_bytes_and_does_not_run_the_tail() {
    for (delimiter, input, normalized) in [
        (
            b"/".as_slice(),
            b"\xffmissing".as_slice(),
            b"\xffmissing".as_slice(),
        ),
        (b"/", b"\xed\xa0\x81\\?missing", b"\xed\xa0\x81\\?missing"),
        (b"?", b"\xed\xa0\x81\\?missing", b"\xed\xa0\x81?missing"),
    ] {
        for suffix in [b"".as_slice(), b"print", b"print | delete"] {
            let mut editor = editor();
            let error =
                run(&mut editor, &[delimiter, input, delimiter, suffix].concat()).unwrap_err();
            let expected = [b"E486: Pattern not found: ".as_slice(), normalized].concat();
            assert!(editor.message_bytes().unwrap().ends_with(&expected));
            assert_eq!(editor.message(), Some(error.as_str()));
            assert_eq!(search(&editor), normalized);
            assert_eq!(editor.buffer().snapshot().byte_text().to_bytes(), SOURCE);
            assert_eq!(editor.cursor(), (0, 0));
        }
    }
}
#[test]
fn empty_address_failure_uses_the_saved_raw_pattern_in_the_diagnostic() {
    let mut editor = editor();
    editor.set_search_pattern_text(ByteText::from_bytes(b"\xed\xa0\x81"));
    run(&mut editor, b"//print").unwrap_err();
    assert!(
        editor
            .message_bytes()
            .unwrap()
            .ends_with(b"E486: Pattern not found: \xed\xa0\x81")
    );
    assert_eq!(search(&editor), b"\xed\xa0\x81");
}
#[test]
fn inherited_negative_context_keeps_raw_search_failure_diagnostics() {
    let mut editor = editor();
    editor.set_ex_current_line(-1);
    let error = run(&mut editor, b"/\xed\xa0\x81/print").unwrap_err();
    assert_eq!(editor.message(), Some(error.as_str()));
    assert!(
        editor
            .message_bytes()
            .unwrap()
            .ends_with(b"E486: Pattern not found: \xed\xa0\x81")
    );
}
#[test]
fn native_address_is_resolved_before_filename_expansion_and_reused_on_resume() {
    let mut editor = editor();
    let effects = editor.execute_ex_text(&ByteText::from_bytes(b"/\xed\xa0\x80/write $NATIVE_OUT"));
    let [Effect::ExpandFilename { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    let request = *request;
    assert_eq!(search(&editor), b"\xed\xa0\x80");
    editor.set_search_pattern_text("start".into());
    let effects = editor.handle(Event::FilenameResolved {
        request,
        result: Ok("out".into()),
    });
    let [Effect::SaveFile { snapshot, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    assert_eq!(snapshot.byte_text().to_bytes(), b"\xed\xa0\x80");
    assert_eq!(search(&editor), b"start");
}

#[test]
fn native_search_errors_precede_unknown_commands_and_bang_but_not_range_rejection() {
    for suffix in [b"bogus".as_slice(), b"delete!"] {
        let mut editor = editor();
        let error = run(&mut editor, &[b"/\xed\xa0\x81/", suffix].concat()).unwrap_err();
        assert_eq!(editor.message(), Some(error.as_str()));
        assert!(
            editor
                .message_bytes()
                .unwrap()
                .ends_with(b"E486: Pattern not found: \xed\xa0\x81")
        );
        assert_eq!(search(&editor), b"\xed\xa0\x81");
    }
    let mut rejected = editor();
    let error = run(&mut rejected, b"/\xed\xa0\x81/set all").unwrap_err();
    assert_eq!(error, "E481: No range allowed");
    assert!(search(&rejected).is_empty());
    let mut editor = editor();
    let error = run(&mut editor, b"/\xed\xa0\x80/bogus").unwrap_err();
    assert_eq!(editor.message(), Some(error.as_str()));
    assert_eq!(
        editor.message_bytes().unwrap(),
        b"E492: Not an editor command: /\xed\xa0\x80/bogus"
    );
    assert_eq!(search(&editor), b"\xed\xa0\x80");
}

#[test]
fn native_copy_and_move_destinations_keep_the_pattern_and_original_line_bytes() {
    for &(pattern, line) in CASES {
        for name in [b"copy".as_slice(), b"move"] {
            let mut editor = editor();
            run(&mut editor, &[b"1", name, b"/", pattern, b"/"].concat()).unwrap();
            let mut lines: Vec<_> = SOURCE.split(|b| *b == b'\n').collect();
            let destination = if name == b"move" {
                lines.remove(0);
                line
            } else {
                line + 1
            };
            lines.insert(destination, b"start");
            assert_eq!(
                editor.buffer().snapshot().byte_text().to_bytes(),
                lines.join(&b'\n')
            );
            assert_eq!(editor.cursor(), (destination, 0));
            assert_eq!(search(&editor), pattern);
        }
    }
}

#[test]
fn a_missing_legacy_character_keeps_wrap_cells_and_original_diagnostic_bytes() {
    for (delimiter, tail) in [(b"/".as_slice(), "u"), (b"?".as_slice(), "g")] {
        let mut editor = editor();
        run(
            &mut editor,
            &[delimiter, b"\xfd\xbf\xbf\xbf\xbf\xbe", delimiter].concat(),
        )
        .unwrap_err();
        assert_eq!(
            editor.presentation_message(),
            Some(format!("E486: Pattern not found: {tail}").as_str())
        );
        assert!(
            editor
                .message_bytes()
                .unwrap()
                .ends_with(b"E486: Pattern not found: \xfd\xbf\xbf\xbf\xbf\xbe")
        );
        assert_eq!(search(&editor), b"\xfd\xbf\xbf\xbf\xbf\xbe");
    }
}
