use rv_engine::{Editor, Event, Key, KeySource, QueuedKey};
fn keys(editor: &mut Editor, text: &str) {
    for c in text.chars() {
        editor.handle(Event::Key(match c {
            '\x1b' => Key::Escape,
            '\r' => Key::Enter,
            c => Key::Char(c),
        }));
    }
}
#[test]
fn typed_deletes_are_distinct_undo_groups_and_redo_restores_them() {
    let mut editor = Editor::with_text("abcdef".into());
    keys(&mut editor, "xxu");
    assert_eq!(editor.buffer().text(), "bcdef");
    keys(&mut editor, "\x12");
    assert_eq!(editor.buffer().text(), "cdef");
    keys(&mut editor, "2u");
    assert_eq!(editor.buffer().text(), "abcdef");
    assert!(!editor.is_modified());
}
#[test]
fn insert_is_one_group_and_redo_uses_the_start_of_the_change() {
    let mut editor = Editor::with_text("abc".into());
    keys(&mut editor, "iXY\x1bu");
    assert_eq!(editor.buffer().text(), "abc");
    assert_eq!(editor.cursor(), (0, 0));
    assert!(!editor.is_modified());
    keys(&mut editor, "\x12");
    assert_eq!(editor.buffer().text(), "XYabc");
    assert_eq!(editor.cursor(), (0, 0));
    assert!(editor.is_modified());
}
#[test]
fn replayed_keys_share_a_group_and_typed_keys_close_it_at_consumption() {
    for source in [KeySource::Mapped, KeySource::Macro, KeySource::Script] {
        let mut editor = Editor::with_text("abcdef".into());
        keys(&mut editor, "x0");
        editor.handle(Event::Input(
            "xx".chars()
                .map(|c| QueuedKey {
                    key: Key::Char(c),
                    source,
                    remap: false,
                })
                .collect(),
        ));
        keys(&mut editor, "u");
        assert_eq!(editor.buffer().text(), "bcdef");
        keys(&mut editor, "u");
        assert_eq!(editor.buffer().text(), "abcdef");
    }
}
#[test]
fn a_typed_batch_has_the_same_boundaries_as_separate_events() {
    let mut editor = Editor::with_text("abcdef".into());
    editor.handle(Event::Input(
        "xxu"
            .chars()
            .map(|c| QueuedKey::typed(Key::Char(c)))
            .collect(),
    ));
    assert_eq!(editor.buffer().text(), "bcdef");
}
#[test]
fn chronological_commands_revisit_both_branches() {
    let mut editor = Editor::with_text("abcdef".into());
    keys(&mut editor, "xxuxg-");
    assert_eq!(editor.buffer().text(), "cdef");
    keys(&mut editor, "g+");
    assert_eq!(editor.buffer().text(), "cdef");
    assert_eq!(editor.buffer().undo_sequence(), 3);
}
#[test]
fn open_line_undo_and_redo_return_to_the_original_column() {
    for entry in ['o', 'O'] {
        let mut editor = Editor::with_text("abcdef".into());
        keys(&mut editor, &format!("l{entry}XY\x1bu"));
        assert_eq!(editor.buffer().text(), "abcdef");
        assert_eq!(editor.cursor(), (0, 1));
        keys(&mut editor, "\x12");
        assert_eq!(editor.cursor(), (0, 1));
    }
}

#[test]
fn operator_undo_starts_at_the_motion_or_object_start() {
    for operation in ["dd", "dG", "ccX\x1b", "dh", "diw"] {
        let mut editor = Editor::with_text("abcdef".into());
        keys(&mut editor, &format!("l{operation}u"));
        assert_eq!(editor.buffer().text(), "abcdef");
        assert_eq!(editor.cursor(), (0, 0), "{operation}");
    }
}

#[test]
fn undo_inside_a_replay_closes_the_open_change_and_limits_its_count_to_one() {
    for source in [KeySource::Mapped, KeySource::Macro, KeySource::Script] {
        let mut editor = Editor::with_text("abcdef".into());
        keys(&mut editor, "x0");
        editor.handle(Event::Input(
            "xx2u"
                .chars()
                .map(|c| QueuedKey {
                    key: Key::Char(c),
                    source,
                    remap: false,
                })
                .collect(),
        ));
        assert_eq!(editor.buffer().text(), "bcdef");
    }
}

#[test]
fn asynchronous_save_tracks_content_identity_across_undo_and_redo() {
    use rv_core::{FileMeta, SavedMeta};
    use rv_engine::Effect;
    let mut editor = Editor::with_text("abc".into());
    keys(&mut editor, "iX\x1b:w target");
    let effects = editor.handle(Event::Key(Key::Enter));
    let [
        Effect::SaveFile {
            request, snapshot, ..
        },
    ] = effects.as_slice()
    else {
        panic!()
    };
    keys(&mut editor, "u");
    assert_eq!(editor.buffer().text(), "abc");
    editor.handle(Event::FileSaved {
        request: *request,
        result: Ok(SavedMeta {
            report: None,
            new_file: false,
            version: snapshot.version(),
            meta: FileMeta {
                modified: None,
                len: 5,
            },
        }),
    });
    assert!(editor.is_modified());
    keys(&mut editor, "\x12");
    assert_eq!(editor.buffer().text(), "Xabc");
    assert!(!editor.is_modified());
}

#[test]
fn multiline_change_saves_the_cursor_before_deleting_its_following_lines() {
    let mut editor = Editor::with_text("one two\n short\nxyz".into());
    keys(&mut editor, "j2ccXY\x1bu");
    assert_eq!(editor.buffer().text(), "one two\n short\nxyz");
    assert_eq!(editor.cursor(), (2, 0));
}
#[test]
fn history_cursor_beyond_the_last_line_moves_to_its_start() {
    let mut editor = Editor::with_text("one two\n short\nxyz".into());
    keys(&mut editor, "G$dku\x12");
    assert_eq!(editor.buffer().text(), "one two");
    assert_eq!(editor.cursor(), (0, 0));
}
#[test]
fn linewise_operator_history_uses_the_inherited_end_column() {
    let mut editor = Editor::with_text("one two\n short\nxyz".into());
    keys(&mut editor, "j$dku");
    assert_eq!(editor.cursor(), (0, 6));
}
#[test]
fn uppercase_y_yanks_lines_without_moving_the_cursor() {
    let mut editor = Editor::with_text("abcdef\nsecond".into());
    keys(&mut editor, "lY");
    assert_eq!(editor.cursor(), (0, 1));
    assert_eq!(
        editor
            .register(rv_engine::RegisterName::new('0').unwrap())
            .unwrap()
            .text
            .as_str(),
        "abcdef\n"
    );
}

#[test]
fn chronological_earlier_may_finish_by_redoing_an_older_branch() {
    let mut editor = Editor::with_text("abcdef".into());
    keys(&mut editor, "x$iXY\x1bu0xg-");
    assert_eq!(editor.buffer().text(), "bcdeXYf");
    assert_eq!(editor.cursor(), (0, 4));
}

#[test]
fn a_replay_that_changes_an_earlier_line_restores_the_first_changed_line() {
    for suffix in ["u", "u\u{12}", "u\u{12}u"] {
        let mut editor = Editor::with_text("one\ntwo\nthree".into());
        editor.handle(Event::Input(
            format!("Gxxggxx{suffix}")
                .chars()
                .map(|c| QueuedKey {
                    key: Key::Char(c),
                    source: KeySource::Script,
                    remap: false,
                })
                .collect(),
        ));
        let expected = if suffix.ends_with('\u{12}') {
            "e\ntwo\nree"
        } else {
            "one\ntwo\nthree"
        };
        assert_eq!(editor.buffer().text(), expected);
        assert_eq!(editor.cursor(), (0, 0));
    }
}

#[test]
fn undo_to_the_initial_empty_state_writes_zero_bytes() {
    let mut editor = Editor::default();
    keys(&mut editor, "iX\x1bu:w target");
    let effects = editor.handle(Event::Key(Key::Enter));
    let [
        rv_engine::Effect::SaveFile {
            snapshot, options, ..
        },
    ] = effects.as_slice()
    else {
        panic!()
    };
    assert_eq!(snapshot.len_bytes(), 0);
    assert!(!options.format.endofline);
}

#[test]
fn undo_to_the_initial_empty_state_allows_reusing_the_unnamed_buffer() {
    let mut editor = Editor::default();
    let original = editor
        .window(editor.active_window_id())
        .unwrap()
        .buffer_id();
    keys(&mut editor, "iX\x1bu");
    let effects = editor.open_file("target".into());
    let [rv_engine::Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!()
    };
    editor.handle(Event::FileLoaded {
        request: *request,
        result: Ok(rv_core::Loaded {
            readonly: false,
            text: "a".into(),
            options: rv_core::FileOptions::default(),
            meta: None,
            recovery: None,
            roundtrip_warning: false,
        }),
    });
    assert_eq!(
        editor
            .window(editor.active_window_id())
            .unwrap()
            .buffer_id(),
        original
    );
    assert_eq!(editor.buffer_number(original), Some(1));
}

#[test]
fn a_typed_undo_waiting_for_clipboard_data_closes_the_completed_put_group() {
    use rv_engine::{Clipboard, Effect, Register, RegisterKind, RegisterName};
    let mut editor = Editor::with_text("abc".into());
    keys(&mut editor, "\"+");
    let effects = editor.handle(Event::Key(Key::Char('p')));
    let [
        Effect::ReadClipboard {
            request,
            clipboard: Clipboard::Clipboard,
        },
    ] = effects.as_slice()
    else {
        panic!()
    };
    keys(&mut editor, "u");
    assert_eq!(editor.buffer().text(), "abc");
    let effects = editor.handle(Event::ClipboardRead {
        request: *request,
        result: Ok(Register {
            text: "X\n".into(),
            kind: RegisterKind::Linewise,
        }),
    });
    assert!(effects.is_empty());
    assert_eq!(editor.buffer().text(), "abc");
    assert_eq!(editor.buffer().undo_sequence(), 0);
    assert!(!editor.is_modified());
    assert_eq!(
        editor
            .register(RegisterName::new('+').unwrap())
            .unwrap()
            .text
            .as_str(),
        "X\n"
    );
}

#[test]
fn repeated_empty_saves_and_undo_of_a_saved_insert_keep_zero_byte_contents() {
    use rv_core::{FileMeta, SavedMeta};
    use rv_engine::Effect;
    for inserted in [false, true] {
        let mut editor = Editor::default();
        if inserted {
            keys(&mut editor, "iX\x1b");
        }
        keys(&mut editor, ":w target");
        let effects = editor.handle(Event::Key(Key::Enter));
        let [
            Effect::SaveFile {
                request, snapshot, ..
            },
        ] = effects.as_slice()
        else {
            panic!()
        };
        editor.handle(Event::FileSaved {
            request: *request,
            result: Ok(SavedMeta {
                report: None,
                new_file: false,
                version: snapshot.version(),
                meta: FileMeta {
                    modified: None,
                    len: if inserted { 2 } else { 0 },
                },
            }),
        });
        if inserted {
            keys(&mut editor, "u");
        }
        keys(&mut editor, ":w");
        let effects = editor.handle(Event::Key(Key::Enter));
        let [
            Effect::SaveFile {
                snapshot, options, ..
            },
        ] = effects.as_slice()
        else {
            panic!()
        };
        assert_eq!(snapshot.len_bytes(), 0);
        assert!(!options.format.endofline, "inserted={inserted}");
    }
}
