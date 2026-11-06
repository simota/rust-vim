use rv_engine::{Editor, Event, Key, Mode, RegisterName};
fn keys(editor: &mut Editor, text: &str) {
    for c in text.chars() {
        editor.handle(Event::Key(if c == '\x1b' {
            Key::Escape
        } else {
            Key::Char(c)
        }));
    }
}
#[test]
fn a_character_selection_is_inclusive_and_escape_keeps_the_cursor() {
    let mut e = Editor::with_text("abc def".into());
    keys(&mut e, "vl");
    assert!(matches!(e.mode(), Mode::Visual { .. }));
    keys(&mut e, "\x1b");
    assert_eq!(e.mode(), Mode::Normal);
    assert_eq!(e.cursor(), (0, 1));
    keys(&mut e, "0vld");
    assert_eq!(e.buffer().text(), "c def");
}
#[test]
fn a_visual_dollar_includes_the_newline() {
    let mut e = Editor::with_text("abc def\n  second\nlast".into());
    keys(&mut e, "v$d");
    assert_eq!(e.buffer().text(), "  second\nlast");
    assert_eq!(
        e.register(RegisterName::new('1').unwrap())
            .unwrap()
            .text
            .as_str(),
        "abc def\n"
    );
}
#[test]
fn line_selection_yank_change_and_repeat_keep_their_geometry() {
    let mut e = Editor::with_text("abc def\n  second\nlast\nend".into());
    keys(&mut e, "Vjy");
    assert_eq!(e.buffer().text(), "abc def\n  second\nlast\nend");
    assert_eq!(
        e.register(RegisterName::new('0').unwrap())
            .unwrap()
            .text
            .as_str(),
        "abc def\n  second\n"
    );
    keys(&mut e, "VjcQ\x1b.");
    assert_eq!(e.buffer().text(), "Q\nend");
}
#[test]
fn dot_repeats_a_visual_width_from_the_new_cursor() {
    let mut e = Editor::with_text("abcdefghi".into());
    keys(&mut e, "vld.");
    assert_eq!(e.buffer().text(), "efghi");
    keys(&mut e, "u");
    assert_eq!(e.buffer().text(), "cdefghi");
}

#[test]
fn a_visual_repeat_clipped_at_eol_includes_the_newline() {
    let mut e = Editor::with_text("abc def\n  second\nlast".into());
    keys(&mut e, "vwd.");
    assert_eq!(e.buffer().text(), "  second\nlast");
    assert_eq!(
        e.register(RegisterName::new('1').unwrap())
            .unwrap()
            .text
            .as_str(),
        "ef\n"
    );
}
#[test]
fn a_repeated_line_delete_keeps_the_original_cursor_column_in_operation_marks() {
    let mut e = Editor::with_text("abc def\n  second\nlast".into());
    keys(&mut e, "Vd.");
    assert_eq!(
        e.buffer().mark('['),
        Some(rv_core::Pos { line: 0, byte: 2 })
    );
    assert_eq!(
        e.buffer().mark(']'),
        Some(rv_core::Pos { line: 0, byte: 2 })
    );
}

#[test]
fn the_final_visual_newline_is_observable_but_is_not_yanked_as_text() {
    for op in ['y', 'd'] {
        let mut e = Editor::with_text("abc".into());
        keys(&mut e, &format!("v${op}"));
        assert_eq!(
            e.register(RegisterName::new('"').unwrap())
                .unwrap()
                .text
                .as_str(),
            "abc"
        );
    }
}

#[test]
fn counts_on_dot_do_not_multiply_a_visual_repeat() {
    let mut e = Editor::with_text("abcdefghi".into());
    keys(&mut e, "vld3..");
    assert_eq!(e.buffer().text(), "ghi");
}
#[test]
fn a_multiline_visual_repeat_uses_the_display_column_of_a_wide_character() {
    let mut e = Editor::with_text("日本語\n  カタカナ\nlast".into());
    keys(&mut e, "lvjcX\x1b.");
    assert_eq!(e.buffer().text(), "日X");
    assert_eq!(
        e.register(RegisterName::new('1').unwrap())
            .unwrap()
            .text
            .as_str(),
        "Xタカナ\nlast"
    );
}
#[test]
fn interrupt_leaves_visual_and_cancels_the_remaining_generated_input() {
    let mut e = Editor::with_text("abcdef".into());
    keys(&mut e, "vl\x03");
    assert_eq!(e.mode(), Mode::Normal);
    assert_eq!(e.cursor(), (0, 1));
    assert_eq!(e.buffer().text(), "abcdef");
}

#[test]
fn unicode_yank_end_marks_point_at_the_last_utf8_byte() {
    let mut e = Editor::with_text("日本語".into());
    keys(&mut e, "vy");
    assert_eq!(
        e.buffer().mark(']'),
        Some(rv_core::Pos { line: 0, byte: 2 })
    );
}
#[test]
fn an_empty_visual_delete_preserves_the_unset_end_mark() {
    let mut e = Editor::with_text("".into());
    keys(&mut e, "vd");
    assert_eq!(e.buffer().mark('['), Some(rv_core::Pos::default()));
    assert_eq!(e.buffer().mark(']'), None);
}

#[test]
fn visual_dollar_repeats_preserve_vims_end_column_and_signed_overflow() {
    for (initial, input, expected) in [
        ("abc def\n  second\nlast", "v$d.", "last"),
        ("日本語\n  カタカナ\nlast", "lv$d.", " カタカナ\nlast"),
        ("\t ab\n\nlast", "lv$cX\x1b.", "X\nlast"),
    ] {
        let mut e = Editor::with_text(initial.into());
        keys(&mut e, input);
        assert_eq!(e.buffer().text(), expected, "{input:?}");
    }
}

#[test]
fn visual_word_forward_can_select_the_eof_position() {
    let mut e = Editor::with_text("abc".into());
    keys(&mut e, "vwy");
    assert_eq!(
        e.buffer().mark('>'),
        Some(rv_core::Pos { line: 0, byte: 3 })
    );
    assert_eq!(
        e.buffer().mark(']'),
        Some(rv_core::Pos { line: 0, byte: 3 })
    );
}

#[test]
fn undo_marks_cover_the_lines_restored_by_the_undo_entry() {
    let mut e = Editor::with_text("ab cd\nef gh\nij kl\nlast".into());
    keys(&mut e, "vjdu");
    assert_eq!(e.buffer().mark('['), Some(rv_core::Pos::default()));
    assert_eq!(
        e.buffer().mark(']'),
        Some(rv_core::Pos { line: 1, byte: 0 })
    );
}
#[test]
fn a_linewise_visual_end_is_derived_after_edits_and_history_replay() {
    let mut e = Editor::with_text("ab cd\nef gh\nij kl\nlast".into());
    keys(&mut e, "Vjjyljd3wu\x12");
    let end = e.buffer().mark('>').unwrap();
    assert_eq!(end.line, 1);
    assert_eq!(
        e.buffer().native_byte_column(end),
        Some(i32::MAX as usize - 1)
    );
}

#[test]
fn dollar_repeat_from_a_tab_uses_the_tab_cursor_cell() {
    let mut e = Editor::with_text("\t ab\n\nlast".into());
    keys(&mut e, "lv$d.");
    assert_eq!(e.buffer().text(), "\nlast");
    assert_eq!(
        e.register(RegisterName::new('-').unwrap())
            .unwrap()
            .text
            .as_str(),
        "\t"
    );
    assert_eq!(
        e.register(RegisterName::new('1').unwrap())
            .unwrap()
            .text
            .as_str(),
        " ab\n"
    );
}
