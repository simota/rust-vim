use rv_engine::{ByteText, Editor, Effect, Event};
use std::rc::Rc;

fn open(bytes: &[u8]) -> Editor {
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    let effects = editor.execute_ex("edit ++bin body");
    let [Effect::LoadFileConfigured { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}");
    };
    let effects = editor.handle(Event::FileLoaded {
        request: *request,
        result: Ok(rv_core::Loaded {
            readonly: false,
            text: ByteText::from_bytes(bytes),
            options: rv_core::FileOptions {
                encoding: rv_core::Encoding::Internal,
                ..Default::default()
            },
            recovery: None,
            roundtrip_warning: false,
            meta: Some(rv_core::FileMeta {
                modified: None,
                len: bytes.len() as u64,
            }),
        }),
    });
    assert!(effects.is_empty(), "{effects:?}");
    editor
}

#[test]
fn print_keeps_logical_message_bytes_for_raw_high_bytes_and_overlong_ascii() {
    for (source, expected) in [
        (b"A\xffB" as &[u8], b"A\xc3\xbfB" as &[u8]),
        (b"A\xc0\xaaB", b"A\xc0\xaaB"),
        (b"ab\xc2\x85cd", b"ab\xc2\x85cd"),
        (b"\t\xc3\xbf\xff\tX", b"        \xc3\xbf\xc3\xbf      X"),
    ] {
        let mut editor = open(source);
        assert!(editor.execute_ex("p").is_empty());
        assert_eq!(editor.message_bytes(), Some(expected), "{source:?}");
        assert_eq!(editor.buffer().snapshot().byte_text().to_bytes(), source);
        assert_eq!(editor.buffer().undo_sequence(), 0);
    }
}

#[test]
fn range_and_global_print_keep_message_bytes_and_screen_projection() {
    let source = b"A\xc0\xaaB\n\x80end\nlast";
    for command in ["%p", "g/^/p"] {
        let mut editor = open(source);
        let mut effects = editor.execute_ex(command);
        while effects == [Effect::ContinueInput] {
            effects = editor.handle(Event::ContinueInput);
        }
        assert!(effects.is_empty(), "{effects:?}");
        let output = editor.history_output().expect("print output");
        let lines = output.message_lines().expect("logical print lines");
        assert_eq!(
            lines.iter().map(|line| line.bytes()).collect::<Vec<_>>(),
            [b"A\xc0\xaaB" as &[u8], b"\xc2\x80end", b"last"]
        );
        assert_eq!(
            lines.iter().map(|line| line.display()).collect::<Vec<_>>(),
            ["A*B", "  end", "last"]
        );
        assert_eq!(editor.buffer().snapshot().byte_text().to_bytes(), source);
    }
}

#[test]
fn current_line_print_preserves_the_message_cursor_and_its_bytes() {
    let mut editor = open(b"A\xc0\xaaB");
    editor.report_current_line(false, false);
    assert!(!editor.message_keeps_text_cursor());
    assert_eq!(editor.presentation_message(), Some("A*B"));
    assert_eq!(editor.message_bytes(), Some(b"A\xc0\xaaB".as_slice()));
}

#[test]
fn substitution_print_retains_the_original_multibyte_spelling() {
    let mut editor = open(b"A\xc0\xaaB");
    assert!(editor.execute_ex("s/A/X/p").is_empty());
    assert_eq!(editor.presentation_message(), Some("X*B"));
    assert_eq!(editor.message_bytes(), Some(b"X\xc0\xaaB".as_slice()));
}

#[test]
fn print_chain_keeps_logical_bytes_in_command_order() {
    let source = b"A\xc0\xaaB\nlast";
    let mut editor = open(source);
    assert!(editor.execute_ex("set report? | 1p | 2p").is_empty());
    let output = editor.history_output().expect("combined print output");
    let lines = output.message_lines().expect("logical print lines");
    assert_eq!(
        lines.iter().map(|line| line.bytes()).collect::<Vec<_>>(),
        [b"  report=2" as &[u8], b"A\xc0\xaaB", b"last"]
    );
    assert_eq!(output.lines(), ["  report=2", "A*B", "last"]);
    assert_eq!(editor.buffer().snapshot().byte_text().to_bytes(), source);
    assert_eq!(editor.buffer().undo_sequence(), 0);
}

#[test]
fn print_c1_at_the_right_margin_preserves_native_rows_and_confirmation() {
    for (prefix, expected_rows) in [
        (75, vec![format!("{}    B", "x".repeat(75)), String::new()]),
        (76, vec!["B".into()]),
        (77, vec!["B".into()]),
        (78, vec![format!("{}>", "x".repeat(78)), "B".into()]),
        (79, vec![format!("{}>", "x".repeat(79)), "  B".into()]),
    ] {
        let mut source = vec![b'x'; prefix];
        source.extend_from_slice(b"\x80B\nlast");
        let mut editor = open(&source);
        assert!(editor.execute_ex("1p").is_empty());
        if expected_rows.len() == 1 {
            assert!(editor.history_output().is_none(), "column {prefix}");
            assert_eq!(editor.presentation_message(), Some("B"), "column {prefix}");
        } else {
            let output = editor.history_output().expect("confirmation output");
            let lines = output
                .lines()
                .iter()
                .map(|line| line.trim_end())
                .collect::<Vec<_>>();
            assert_eq!(lines, expected_rows, "column {prefix}");
        }
        assert_eq!(editor.buffer().snapshot().byte_text().to_bytes(), source);
    }
}

#[test]
fn print_uses_number_and_the_buffer_line_count_for_its_prefix() {
    for (count, prefix) in [(3, "  "), (1000, "   ")] {
        let mut source = b"A\tB\n".to_vec();
        source.extend(b"Z\n".repeat(count - 1));
        for (number, command, expected) in [
            (false, "1p", "A       B".to_owned()),
            (true, "1p", format!("{prefix}1 A       B")),
            (true, "1g/^/", format!("{prefix}1 A       B")),
            (true, "1s/A/X/p", format!("{prefix}1 X       B")),
            (false, "1s/A/X/#", format!("{prefix}1 X       B")),
        ] {
            let mut editor = open(&source);
            if number {
                assert!(editor.execute_ex("set number").is_empty());
            }
            let mut effects = editor.execute_ex(command);
            while effects == [Effect::ContinueInput] {
                effects = editor.handle(Event::ContinueInput);
            }
            assert!(effects.is_empty(), "{effects:?}");
            assert_eq!(
                editor.message_bytes(),
                Some(expected.as_bytes()),
                "{count} {command}"
            );
        }
        let mut editor = open(&source);
        assert!(editor.execute_ex("set number | 1,2p").is_empty());
        let output = editor.history_output().expect("numbered print output");
        assert_eq!(
            output.lines(),
            [format!("{prefix}1 A       B"), format!("{prefix}2 Z")]
        );
    }
}
