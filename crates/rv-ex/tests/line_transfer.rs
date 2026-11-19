use rv_engine::{Editor, Event, Key, RegisterName};
use std::rc::Rc;
fn editor() -> Editor {
    Editor::with_text("A\n  B\nC\n  D\nE".into()).with_ex_handler(Rc::new(rv_ex::Executor))
}

#[test]
fn silent_ex_line_operations_edit_readonly_without_reporting_or_waiting() {
    for (command, expected, cursor) in [
        ("silent 2,4delete", "A\nE", (1, 0)),
        ("silent 2,3copy $p", "A\n  B\nC\n  D\nE\n  B\nC", (6, 0)),
        ("silent! 2,3move 0#", "  B\nC\nA\n  D\nE", (1, 0)),
        ("silent %delete", "", (0, 0)),
    ] {
        let mut e = editor();
        e.execute_ex("set readonly");
        assert!(e.execute_ex(command).is_empty(), "{command}");
        assert_eq!(e.buffer().text(), expected, "{command}");
        assert_eq!(e.cursor(), cursor, "{command}");
        assert_eq!(e.message(), None, "{command}");
    }
}

#[test]
fn silent_ex_line_yank_retains_register_and_allows_visible_following_print() {
    let mut e = editor();
    e.execute_ex("silent 2,4yank a | 5print");
    assert_eq!(
        e.register(RegisterName::new('a').unwrap())
            .unwrap()
            .text
            .as_str(),
        "  B\nC\n  D\n"
    );
    assert_eq!(e.cursor(), (4, 0));
    assert_eq!(e.message(), Some("E"));
}

#[test]
fn silent_bang_distinguishes_line_operation_errors_from_preflight_rejection() {
    for command in ["silent! 2,3move 2", "silent! 1,3delete A B"] {
        let mut e = editor();
        e.execute_ex(&format!("{command} | set report?"));
        assert_eq!(e.buffer().text(), "A\n  B\nC\n  D\nE");
        assert_eq!(e.message(), Some("  report=2"));
    }
    for (settings, command) in [("nomodifiable", "2,4delete"), ("modifiable", "99delete")] {
        let mut e = editor();
        e.execute_ex(&format!("set {settings}"));
        e.execute_ex(&format!("silent! {command} | set report?"));
        assert_eq!(e.buffer().text(), "A\n  B\nC\n  D\nE");
        assert_eq!(e.message(), None);
    }
}

#[test]
fn delete_count_report_precedes_following_print_and_respects_silence() {
    for (command, expected) in [
        ("2,4delete | 2print", "3 fewer lines\nE"),
        ("silent 2,4delete | 2print", "E"),
        ("set report=3 | 2,4delete | 2print", "E"),
    ] {
        let mut e = editor();
        e.execute_ex(command);
        assert_eq!(e.buffer().text(), "A\nE", "{command}");
        if let Some(output) = e.history_output() {
            assert_eq!(output.raw_lines().join("\n"), expected, "{command}");
        } else {
            assert_eq!(e.message(), Some(expected), "{command}");
        }
    }
}

#[test]
fn transfer_count_and_print_flag_precede_the_following_print() {
    for (command, expected) in [
        ("1,3copy $ | $print", &["3 more lines", "C"][..]),
        ("1,3move $ | $print", &["3 lines moved", "C"][..]),
        ("1copy $p | 1print", &["A", "A"][..]),
    ] {
        let mut e = editor();
        e.execute_ex(command);
        let output = e.history_output().expect("combined transfer output");
        assert_eq!(output.raw_lines(), expected, "{command}");
    }
}
#[test]
fn move_preserves_registers_and_moves_named_marks_with_the_text() {
    let mut e = editor();
    e.handle(Event::Key(Key::Char('j')));
    e.handle(Event::Key(Key::Char('m')));
    e.handle(Event::Key(Key::Char('a')));
    e.execute_ex("2,3m5");
    assert_eq!(e.buffer().text(), "A\n  D\nE\n  B\nC");
    assert_eq!(e.mark('a'), Some(rv_core::Pos { line: 3, byte: 0 }));
    assert_eq!(e.cursor(), (4, 0));
    assert!(e.register(RegisterName::new('1').unwrap()).is_none());
    e.handle(Event::Key(Key::Char('u')));
    assert_eq!(e.buffer().text(), "A\n  B\nC\n  D\nE");
}
#[test]
fn copy_into_the_source_uses_the_original_lines_once() {
    let mut e = editor();
    e.execute_ex("2,3copy2");
    assert_eq!(e.buffer().text(), "A\n  B\n  B\nC\nC\n  D\nE");
    assert_eq!(e.cursor(), (3, 0));
    assert_eq!(e.mark('['), Some(rv_core::Pos { line: 2, byte: 0 }));
    assert_eq!(e.mark(']'), Some(rv_core::Pos { line: 3, byte: 0 }));
}
#[test]
fn adjacent_move_changes_only_cursor_and_creates_no_undo_change() {
    let mut e = editor();
    e.execute_ex("2,3m1");
    assert_eq!(e.cursor(), (2, 0));
    assert!(!e.is_modified());
    assert_eq!(e.buffer().undo_sequence(), 0);
    assert_eq!(e.buffer().text(), "A\n  B\nC\n  D\nE");
}
#[test]
fn move_into_itself_and_invalid_destinations_are_rejected() {
    for command in ["2,3m2", "2t9", "m", "t!0"] {
        let mut e = editor();
        e.execute_ex(command);
        assert_eq!(e.buffer().text(), "A\n  B\nC\n  D\nE", "{command}");
        assert!(e.message().is_some(), "{command}");
    }
}
#[test]
fn copy_at_zero_and_move_accept_destination_offsets() {
    let mut e = editor();
    e.execute_ex("2t0 | 3m$-1");
    assert_eq!(e.buffer().text(), "  B\nA\nC\n  D\n  B\nE");
}

#[test]
fn trailing_text_after_destination_is_ignored_like_native() {
    let mut e = editor();
    e.execute_ex("1t2 extra");
    assert_eq!(e.buffer().text(), "A\n  B\nA\nC\n  D\nE");
    assert_eq!(e.message(), None);
}
#[test]
fn transfer_print_flags_use_numbering_and_list_format() {
    for (suffix, expected) in [
        ("p", "        A"),
        ("l", "^IA$"),
        ("#", "  3         A"),
        ("lp#", "  3 ^IA$"),
    ] {
        let mut e = Editor::with_text("\tA\nB\nC".into()).with_ex_handler(Rc::new(rv_ex::Executor));
        e.execute_ex(&format!("1t2{suffix}"));
        assert_eq!(e.buffer().text(), "\tA\nB\n\tA\nC");
        assert_eq!(e.message(), Some(expected), "{suffix}");
    }
}

#[test]
fn copy_and_move_preserve_raw_bytes_through_undo() {
    use rv_core::ByteText;
    let mut e = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    assert!(e.set_register(
        RegisterName::new('a').unwrap(),
        rv_engine::Register {
            text: ByteText::from_bytes(b"A\nraw-\xff\nC"),
            kind: rv_engine::RegisterKind::Charwise
        }
    ));
    for key in [Key::Char('"'), Key::Char('a'), Key::Char('p'), Key::Escape] {
        e.handle(Event::Key(key));
    }
    assert_eq!(
        e.buffer().byte_text(0..e.buffer().len_bytes()).to_bytes(),
        b"A\nraw-\xff\nC"
    );
    e.execute_ex("2t0 | 3m$");
    assert_eq!(
        e.buffer().byte_text(0..e.buffer().len_bytes()).to_bytes(),
        b"raw-\xff\nA\nC\nraw-\xff"
    );
    e.handle(Event::Key(Key::Char('u')));
    assert_eq!(
        e.buffer().byte_text(0..e.buffer().len_bytes()).to_bytes(),
        b"A\nraw-\xff\nC"
    );
}
