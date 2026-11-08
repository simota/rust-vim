use rv_core::Pos;
use rv_engine::{Editor, Event, Key, Register, RegisterKind, RegisterName};

fn keys(editor: &mut Editor, text: &str) {
    for c in text.chars() {
        editor.handle(Event::Key(match c {
            '\x1b' => Key::Escape,
            '\r' | '\n' => Key::Enter,
            '\x7f' => Key::Backspace,
            c => Key::Char(c),
        }));
    }
}

#[test]
fn a_character_put_records_its_first_inserted_byte_as_the_change_position() {
    let mut e = Editor::with_text("abc".into());
    e.set_register(
        RegisterName::new('a').unwrap(),
        Register {
            text: "XYZ".into(),
            kind: RegisterKind::Charwise,
        },
    );
    keys(&mut e, "\"ap");
    assert_eq!(e.buffer().text(), "aXYZbc");
    assert_eq!(e.mark('.'), Some(Pos { line: 0, byte: 1 }));
    assert_eq!(e.mark(']'), Some(Pos { line: 0, byte: 3 }));
}

#[test]
fn vertical_motion_from_a_tab_uses_the_last_cell_occupied_by_the_tab() {
    let mut e = Editor::with_text("\t\nabcdefghi".into());
    keys(&mut e, "j");
    assert_eq!(e.cursor(), (1, 7));
}

#[test]
fn generated_insert_runs_record_their_start_while_typed_characters_record_each_edit() {
    for (input, expected) in [
        ("iabc\x1b", Pos { line: 0, byte: 2 }),
        ("2iabc\x1b", Pos { line: 0, byte: 3 }),
        ("3iabc\x1b", Pos { line: 0, byte: 6 }),
        ("2o\"xy\"\x1b", Pos { line: 2, byte: 0 }),
        ("iabc\x1b.", Pos { line: 0, byte: 2 }),
        ("qaiabc\x1bq@a", Pos { line: 0, byte: 2 }),
    ] {
        let mut e = Editor::with_text("xxx".into());
        keys(&mut e, input);
        assert_eq!(e.mark('.'), Some(expected), "{input:?}");
    }
}

#[test]
fn a_counted_visual_dollar_at_the_last_line_keeps_its_failed_motion_position() {
    for (input, expected) in [("vG3$y", "abc\nd"), ("v3$y", "abc\ndef")] {
        let mut e = Editor::with_text("abc\ndef".into());
        keys(&mut e, input);
        assert_eq!(
            e.register(RegisterName::new('"').unwrap())
                .unwrap()
                .text
                .as_str(),
            expected
        );
    }
}

#[test]
fn blackhole_yanks_preserve_the_previous_operator_marks() {
    for input in ["\"_yl", "\"_yy", "vl\"_y", "V\"_y", "$2\"_y "] {
        let mut e = Editor::with_text("abc\nnext".into());
        keys(&mut e, input);
        assert_eq!(e.buffer().text(), "abc\nnext");
        assert_eq!(e.mark('['), Some(Pos::default()), "{input:?}");
        assert_eq!(e.mark(']'), Some(Pos { line: 1, byte: 0 }), "{input:?}");
    }
}

#[test]
fn counts_before_and_after_a_register_multiply_with_the_motion_count() {
    let text = "one two three four five six seven eight nine ten eleven twelve thirteen fourteen";
    for (input, expected) in [
        ("2\"a3yw", "one two three four five six "),
        (
            "2\"a3d2w",
            "one two three four five six seven eight nine ten eleven twelve ",
        ),
    ] {
        let mut e = Editor::with_text(text.into());
        keys(&mut e, input);
        assert_eq!(
            e.register(RegisterName::new('a').unwrap())
                .unwrap()
                .text
                .as_str(),
            expected
        );
    }
}

#[test]
fn deleting_the_tail_keeps_the_change_mark_at_the_original_deleted_line() {
    for input in ["Gdd", "GVd", "Gdd`."] {
        let mut e = Editor::with_text("abc\nsecond\nlast".into());
        keys(&mut e, input);
        assert_eq!(e.mark('.'), Some(Pos { line: 2, byte: 0 }));
        assert_eq!(e.cursor(), (1, 0));
    }
}

#[test]
fn visual_vertical_motion_can_keep_a_selected_eol_and_a_failed_right_keeps_dollar() {
    for (text, input, expected) in [
        ("abc\nx\nlast", "v2ljy", "abc\nx\n"),
        ("abc\n\nlast", "j$2vky", "\n\n"),
        ("abc\nx\nlast", "G$vhky", "\nlast"),
    ] {
        let mut e = Editor::with_text(text.into());
        keys(&mut e, input);
        assert_eq!(
            e.register(RegisterName::new('"').unwrap())
                .unwrap()
                .text
                .as_str(),
            expected,
            "{input}"
        );
    }
}

#[test]
fn an_empty_operator_saves_an_undo_entry_without_removing_the_previous_edit() {
    for input in ["qaiX\x1bq@a0dhg-", "qaiX\x1bq@a0d3hu"] {
        let mut e = Editor::with_text("abc".into());
        keys(&mut e, input);
        assert_eq!(e.buffer().text(), "XXabc", "{input:?}");
    }
}

#[test]
fn a_backward_visual_line_yank_retains_the_active_column() {
    for (input, expected) in [("jllVby", (0, 4)), ("j$Vky", (0, 6)), ("jllVbdu", (0, 4))] {
        let mut e = Editor::with_text("abc def\n  second\nlast".into());
        keys(&mut e, input);
        assert_eq!(e.cursor(), expected, "{input:?}");
    }
}

#[test]
fn line_yanks_and_leaving_visual_recompute_the_desired_column() {
    let mut e = Editor::with_text("one two.three\n\n four five\nend".into());
    keys(&mut e, "wm1j`.\"1yk");
    assert_eq!(e.cursor(), (0, 0));
    let mut e = Editor::with_text("\t abc\n\nlong last".into());
    keys(&mut e, "k2V\x1bj");
    assert_eq!(e.cursor(), (2, 0));
}

#[test]
fn an_edited_empty_line_can_be_deleted_into_a_line_register() {
    for input in ["xV\"bc\x1b", "x\"bdd"] {
        let mut e = Editor::with_text("X".into());
        keys(&mut e, input);
        let register = e.register(RegisterName::new('b').unwrap()).unwrap();
        assert_eq!(register.text.as_str(), "\n", "{input:?}");
        assert_eq!(register.kind, RegisterKind::Linewise);
    }
}

#[test]
fn each_history_step_records_its_context_and_an_unavailable_step_preserves_it() {
    for (initial, input, expected) in [
        (
            "(\n  a\n  )\n\"hello\" world",
            "\x1b2d$\x1b\x1bg+\x1b\x1b\x1b",
            None,
        ),
        (
            "(\n  a\n  )\n\"hello\" world",
            "\x1bi日\x1b\x1b\x1bqcddq@c\x1b\x1bqaddq@a\x1b\x1b2vw3haw\"bd\x1b\x1b3g-\x1b\x1b\x1b",
            Some(Pos { line: 1, byte: 2 }),
        ),
        (
            "pre \"one two\" tail\nx (a(b)c) y\nend",
            "\x1b3o\tY\x1b\x1b\x1b\"b2x\x1b\x1b3u\x1b\x1b\x1b",
            None,
        ),
        (
            "ab cd ef\ngh ij kl\nmn op qr\nlast",
            "\x1bqaddq3@a\x1b\x1b\"bX\x1b\x1b2u\x1b\x1b\x1b",
            Some(Pos { line: 1, byte: 0 }),
        ),
    ] {
        let mut e = Editor::with_text(initial.into());
        keys(&mut e, input);
        assert_eq!(e.mark('\''), expected, "{input:?}");
    }
}

#[test]
fn parenthesis_objects_record_context_only_when_the_visual_selection_is_empty() {
    for (input, byte) in [
        ("wya(", 0),
        ("wyi(", 2),
        ("wva(y", 2),
        ("wvl a(y", 0),
        ("wva(d", 2),
    ] {
        let mut e = Editor::with_text("x (ab cd) end".into());
        keys(&mut e, input);
        assert_eq!(e.mark('\''), Some(Pos { line: 0, byte }), "{input:?}");
    }
}

#[test]
fn line_yank_end_columns_are_native_maxcol_even_with_raw_macro_bytes() {
    let mut e = Editor::with_text("abc".into());
    keys(&mut e, "qaiX\x7fY\x1bq\"apyy");
    let end = e.mark(']').unwrap();
    assert_eq!(
        e.buffer().native_byte_column(end),
        Some(i32::MAX as usize - 1)
    );
}

#[test]
fn insert_undo_marks_cover_the_saved_lines_instead_of_each_typed_character() {
    for (input, line) in [
        ("iA\rB\x1bu", 0),
        ("2iA\rB\x1bu", 0),
        ("oXY\x1bu", 1),
        ("OXY\x1bu", 0),
        ("qaiA\rB\x1bq@au", 1),
        ("qaoXY\x1bq3@au", 2),
        ("3oQ\rZ\x1bu", 1),
    ] {
        let mut e = Editor::with_text("abc\nnext".into());
        keys(&mut e, input);
        assert_eq!(e.mark('['), Some(Pos { line, byte: 0 }), "{input:?}");
        assert_eq!(e.mark(']'), Some(Pos { line, byte: 0 }), "{input:?}");
    }
}

#[test]
fn block_put_records_first_column_last_inserted_byte_and_changed_line() {
    for (initial, text, input, start, end, changed) in [
        (
            "abc\nnext",
            "日x\nq",
            "\"bP",
            Pos { line: 0, byte: 0 },
            Pos { line: 1, byte: 2 },
            Pos { line: 0, byte: 0 },
        ),
        (
            "\tabc\nx",
            "Q\nZ",
            "\"bp",
            Pos { line: 0, byte: 1 },
            Pos { line: 1, byte: 8 },
            Pos { line: 0, byte: 0 },
        ),
        (
            "",
            "日x\nq",
            "\"b3P",
            Pos { line: 0, byte: 0 },
            Pos { line: 1, byte: 6 },
            Pos { line: 0, byte: 0 },
        ),
        (
            "abc\nnext",
            "\n",
            "\"bp",
            Pos { line: 0, byte: 1 },
            Pos { line: 1, byte: 3 },
            Pos { line: 0, byte: 0 },
        ),
        (
            "abc\nnext",
            "",
            "\"bp",
            Pos { line: 0, byte: 1 },
            Pos { line: 0, byte: 3 },
            Pos { line: 0, byte: 0 },
        ),
        (
            "abc\nnext",
            "Q\n",
            "\"bP",
            Pos { line: 0, byte: 0 },
            Pos { line: 1, byte: 2 },
            Pos { line: 0, byte: 0 },
        ),
        (
            "abc\nnext",
            "\nQ",
            "\"bP",
            Pos { line: 0, byte: 0 },
            Pos { line: 1, byte: 2 },
            Pos { line: 0, byte: 0 },
        ),
    ] {
        let mut e = Editor::with_text(initial.into());
        e.set_register(
            RegisterName::new('b').unwrap(),
            Register {
                text: text.into(),
                kind: RegisterKind::Blockwise { width: 3 },
            },
        );
        keys(&mut e, input);
        assert_eq!(e.mark('['), Some(start), "{input}");
        // Native stores the planned column; jumping aligns to the existing text.
        let native_end = match initial {
            "\tabc\nx" => Pos { line: 1, byte: 10 },
            "" => Pos { line: 1, byte: 8 },
            _ => end,
        };
        assert_eq!(e.mark(']'), Some(native_end), "{input}");
        assert_eq!(e.mark('.'), Some(changed), "{input}");
        keys(&mut e, "`]");
        assert_eq!(e.cursor(), (end.line, end.byte), "{input}");
        assert_eq!(e.mark(']'), Some(native_end), "{input}");
    }
}

#[test]
fn a_known_empty_character_put_records_its_change_but_an_unset_register_does_not() {
    for (input, prepared, changed) in [
        ("\"aP", true, true),
        ("y0P", false, true),
        ("\"aP", false, false),
        ("\"_P", false, true),
    ] {
        let mut e = Editor::with_text("abc".into());
        if prepared {
            e.set_register(
                RegisterName::new('a').unwrap(),
                Register {
                    text: "".into(),
                    kind: RegisterKind::Charwise,
                },
            );
        }
        keys(&mut e, input);
        assert_eq!(e.buffer().text(), "abc");
        assert_eq!(e.cursor(), (0, 0));
        assert_eq!(e.mark('.'), changed.then_some(Pos::default()), "{input}");
    }
}

#[test]
fn a_normal_yank_stopping_at_eol_marks_the_last_byte_instead_of_the_nul() {
    for (initial, input, byte) in [
        ("abc", "3yl", 2),
        ("abc", "3ye", 2),
        ("abc", "3yw", 2),
        ("日", "3yl", 2),
        ("日", "3yw", 2),
        ("", "3yl", 0),
        ("abc def", "yw", 4),
    ] {
        let mut e = Editor::with_text(initial.into());
        keys(&mut e, input);
        assert_eq!(
            e.mark(']'),
            Some(Pos { line: 0, byte }),
            "{initial:?} {input}"
        );
    }
}

#[test]
fn deleting_lines_retains_the_original_native_column_after_raw_bytes_disappear() {
    for input in ["qaiX\x7fY\x1bq\"apdG", "qaiX\x7fY\x1bq\"ap\"b3dj"] {
        let mut e = Editor::with_text("abc def\nsecond\nlast".into());
        keys(&mut e, input);
        assert_eq!(e.mark('['), Some(Pos { line: 0, byte: 7 }), "{input:?}");
        assert_eq!(e.mark(']'), Some(Pos { line: 0, byte: 7 }), "{input:?}");
    }
}

#[test]
fn a_backward_visual_line_delete_keeps_the_active_column_in_its_operation_marks() {
    let mut e = Editor::with_text("".into());
    keys(&mut e, "qaoQ\x1bq@aVk$d");
    assert_eq!(e.buffer().text(), "");
    assert_eq!(e.mark('['), Some(Pos { line: 1, byte: 1 }));
    assert_eq!(e.mark(']'), Some(Pos { line: 1, byte: 1 }));
}

#[test]
fn appending_at_eof_does_not_shift_marks_left_beyond_eof_by_a_deletion() {
    let mut e = Editor::with_text("abc\nlast".into());
    keys(&mut e, "GmAddoX\x1b");
    assert_eq!(e.mark('A'), Some(Pos { line: 1, byte: 0 }));
    for input in ["GVdoX\x1b", "GVdAX\rY\x1b", "GVc\x1biX\rY\x1b"] {
        let mut e = Editor::with_text("abc\nlast".into());
        keys(&mut e, input);
        assert_eq!(e.mark('<'), Some(Pos { line: 1, byte: 0 }), "{input:?}");
        assert_eq!(
            e.mark('>'),
            Some(Pos {
                line: 1,
                byte: i32::MAX as usize - 1
            }),
            "{input:?}"
        );
    }
}

#[test]
fn an_empty_character_put_after_the_cursor_changes_at_the_next_boundary() {
    let mut e = Editor::with_text("日abc".into());
    e.set_register(
        RegisterName::new('a').unwrap(),
        Register {
            text: "".into(),
            kind: RegisterKind::Charwise,
        },
    );
    keys(&mut e, "\"ap");
    assert_eq!(e.cursor(), (0, 0));
    assert_eq!(e.mark('.'), Some(Pos { line: 0, byte: 3 }));
    assert_eq!(e.mark('['), Some(Pos::default()));
}

#[test]
fn block_put_undo_saves_the_following_line_as_well_as_the_block_rows() {
    let mut e = Editor::with_text("abc def\n  second\nlast".into());
    e.set_register(
        RegisterName::new('b').unwrap(),
        Register {
            text: "日x\nq".into(),
            kind: RegisterKind::Blockwise { width: 3 },
        },
    );
    keys(&mut e, "\"b3Pu");
    assert_eq!(e.buffer().text(), "abc def\n  second\nlast");
    assert_eq!(e.mark(']'), Some(Pos { line: 2, byte: 0 }));
}

#[test]
fn line_change_undo_saves_the_truncated_first_line_and_the_deleted_following_lines() {
    for input in [
        "2V\"_c\x1bu",
        "2V\"_c\x1biX\x1b2g-",
        "2cc\x1bu",
        "2ccA\rB\x1bu",
    ] {
        let mut e = Editor::with_text("ab cd ef\ngh ij kl\nmn op qr\nlast".into());
        keys(&mut e, input);
        assert_eq!(e.mark('['), Some(Pos::default()), "{input:?}");
        assert_eq!(e.mark(']'), Some(Pos { line: 1, byte: 0 }), "{input:?}");
        assert_eq!(e.mark('.'), Some(Pos { line: 1, byte: 0 }), "{input:?}");
    }
}

#[test]
fn jumping_to_a_mark_inside_a_replaced_utf8_character_records_context_before_alignment() {
    let mut e = Editor::with_text("pre \"one two\" tail\nx (a(b)c) y\nend".into());
    keys(&mut e, "Oa\x7fb\x1br日m1gg");
    assert_eq!(e.mark('\''), Some(Pos { line: 1, byte: 0 }));
    keys(&mut e, "`^");
    assert_eq!(e.cursor(), (0, 0));
    assert_eq!(e.mark('\''), Some(Pos::default()));
}

#[test]
fn an_unset_mark_jump_recomputes_the_desired_column() {
    for input in ["j`Aj", "jd`Aj", "j'A2vj\x1b", "j`A2vj2gg\x1b"] {
        let mut e = Editor::with_text("\t abc\n\nlong last".into());
        keys(&mut e, input);
        if input.contains("gg") {
            assert_eq!(e.mark('\''), Some(Pos { line: 2, byte: 0 }));
        } else {
            assert_eq!(e.cursor(), (2, 0), "{input:?}");
        }
    }
}

#[test]
fn an_empty_visual_delete_preserves_the_previous_operator_marks() {
    let mut e = Editor::with_text("abc\n".into());
    keys(&mut e, "yyjvd");
    assert_eq!(e.mark('['), Some(Pos::default()));
    assert_eq!(
        e.mark(']'),
        Some(Pos {
            line: 0,
            byte: i32::MAX as usize - 1
        })
    );
}

#[test]
fn opening_lines_in_an_empty_buffer_does_not_save_the_original_empty_line() {
    for (input, line) in [("2o\tY\x1bu", 1), ("qcoQ\x1bq3@c2g-", 1)] {
        let mut e = Editor::with_text("".into());
        keys(&mut e, input);
        assert_eq!(e.mark('.'), Some(Pos { line, byte: 0 }), "{input:?}");
        assert_eq!(e.mark('['), Some(Pos { line, byte: 0 }), "{input:?}");
        assert_eq!(e.mark(']'), Some(Pos { line, byte: 0 }), "{input:?}");
    }
    let mut e = Editor::with_text("".into());
    keys(&mut e, "2O(p)\x1bu");
    assert_eq!(e.mark('\''), Some(Pos::default()));
}

#[test]
fn an_unavailable_later_history_step_still_splits_macro_undo_groups() {
    for program in ["iX\x1bg+iY\x1b", "iX\x1b999g+iY\x1b"] {
        let mut e = Editor::with_text("abc".into());
        e.set_register(
            RegisterName::new('a').unwrap(),
            Register {
                text: program.into(),
                kind: RegisterKind::Charwise,
            },
        );
        keys(&mut e, "@au");
        assert_eq!(e.buffer().text(), "Xabc", "{program:?}");
    }
}

#[test]
fn a_backward_line_yank_keeps_the_original_vertical_motion_column() {
    for (initial, input, byte) in [
        ("  日本\nx\nabcdef", "$jykk", 5),
        ("abcdef\nx\nabcdef", "4ljyk", 4),
    ] {
        let mut e = Editor::with_text(initial.into());
        keys(&mut e, input);
        assert_eq!(e.cursor(), (0, byte), "{input:?}");
    }
}
