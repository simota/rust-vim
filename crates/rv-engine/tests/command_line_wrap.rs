use rv_engine::CommandLineEcho;
#[test]
fn echo_keeps_cells_after_the_first_terminal_row() {
    let echo = CommandLineEcho::snapshot(":", &"x".repeat(85), 80);
    assert_eq!(echo.cursor, Some(86));
    assert_eq!(echo.cells.last().unwrap().column, 85);
}
#[test]
fn echo_counts_the_placeholder_before_a_wide_glyph_at_the_edge() {
    let echo = CommandLineEcho::snapshot(":", &"界".repeat(41), 80);
    assert_eq!(echo.cursor, Some(84));
    assert!(echo.cells.iter().any(|c| c.column == 79 && c.text == ">"));
}
#[test]
fn translated_control_characters_can_cross_the_row_boundary_without_a_wide_marker() {
    let echo = CommandLineEcho::snapshot(":", &format!("{}\x01", "x".repeat(78)), 80);
    assert!(echo.cells.iter().any(|c| c.column == 79 && c.text == "^"));
    assert!(echo.cells.iter().any(|c| c.column == 80 && c.text == "A"));
    assert_eq!(echo.cursor, Some(81));
}

#[test]
fn a_message_after_a_wrapped_command_uses_hit_enter() {
    struct Fail;
    impl rv_engine::ExHandler for Fail {
        fn execute(
            &self,
            _: &mut rv_engine::Editor,
            _: &str,
        ) -> Result<Vec<rv_engine::Effect>, String> {
            Err("E518: Unknown option: zzz".into())
        }
    }
    let mut e = rv_engine::Editor::default().with_ex_handler(std::rc::Rc::new(Fail));
    for c in format!(":set {}zzz", " ".repeat(80)).chars() {
        e.handle(rv_engine::Event::Key(rv_engine::Key::Char(c)));
    }
    e.handle(rv_engine::Event::Key(rv_engine::Key::Enter));
    assert_eq!(
        e.history_output()
            .expect("wrapped command message")
            .prompt(),
        "Press ENTER or type command to continue"
    );
}

#[test]
fn a_leading_combining_character_has_its_native_space_cell() {
    let echo = CommandLineEcho::snapshot(":", &format!("\u{301}{}", "x".repeat(80)), 80);
    assert_eq!(echo.cursor, Some(82));
    assert!(
        echo.cells
            .iter()
            .any(|c| c.column == 1 && c.text == " \u{301}")
    );
}
#[test]
fn backspace_removes_the_last_command_grapheme_across_a_wrap() {
    let mut e = rv_engine::Editor::default();
    for c in format!(":{}", "e\u{301}".repeat(81)).chars() {
        e.handle(rv_engine::Event::Key(rv_engine::Key::Char(c)));
    }
    e.handle(rv_engine::Event::Key(rv_engine::Key::Backspace));
    assert_eq!(e.command_line(), Some("e\u{301}".repeat(80).as_str()));
}

#[test]
fn resizing_recomputes_the_command_origin_instead_of_retaining_the_old_peak() {
    use rv_engine::{Editor, Event, Key};
    let mut e = Editor::default();
    for c in format!(":{}", "x".repeat(85)).chars() {
        e.handle(Event::Key(Key::Char(c)));
    }
    assert_eq!(e.command_line_display_rows(), 2);
    for _ in 0..20 {
        e.handle(Event::Key(Key::Backspace));
    }
    assert_eq!(e.command_line_display_rows(), 2);
    e.handle(Event::Resize {
        cols: 120,
        rows: 24,
    });
    assert_eq!(e.command_line_display_rows(), 1);
    e.handle(Event::Resize { cols: 40, rows: 12 });
    assert_eq!(e.command_line_display_rows(), 2);
    assert_eq!(e.command_line(), Some("x".repeat(65).as_str()));
}

#[test]
fn a_wrapped_file_load_does_not_turn_the_pending_io_status_into_hit_enter() {
    use rv_engine::{Editor, Event, Key};
    struct Load;
    impl rv_engine::ExHandler for Load {
        fn execute(&self, e: &mut Editor, _: &str) -> Result<Vec<rv_engine::Effect>, String> {
            Ok(e.open_file("other".into()))
        }
    }
    let mut e =
        Editor::with_text("abcdef\nnext\nlast".into()).with_ex_handler(std::rc::Rc::new(Load));
    for c in format!(":edit {}other", " ".repeat(170)).chars() {
        e.handle(Event::Key(Key::Char(c)));
    }
    let effects = e.handle(Event::Key(Key::Enter));
    assert!(!effects.is_empty());
    assert!(e.command_is_pending());
    assert_eq!(e.message(), Some("読み込み中"));
    assert!(e.history_output().is_none());
}

#[test]
fn soft_hyphen_has_native_width_in_a_command_with_raw_bytes() {
    use rv_engine::{Ambiwidth, ByteText};
    for (ambiwidth, width) in [(Ambiwidth::Single, 1), (Ambiwidth::Double, 2)] {
        assert_eq!(ambiwidth.width("\u{ad}"), width);
        let echo = CommandLineEcho::snapshot_text_with_ambiwidth(
            ":",
            &ByteText::from_bytes(b"\xff\xc2\xad"),
            80,
            ambiwidth,
        );
        assert_eq!(echo.cursor, Some(5 + width));
        assert_eq!(echo.physical_text(), ":<ff>\u{ad}");
    }
}
