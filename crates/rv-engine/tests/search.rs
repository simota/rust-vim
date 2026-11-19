use rv_engine::{Editor, Event, Key, Mode, RegisterName};
fn keys(e: &mut Editor, input: &str) {
    for c in input.chars() {
        e.handle(Event::Key(match c {
            '\r' | '\n' => Key::Enter,
            '\x1b' => Key::Escape,
            c => Key::Char(c),
        }));
    }
}
fn register(e: &Editor, name: char) -> String {
    e.register(RegisterName::new(name).unwrap())
        .unwrap()
        .text
        .as_str()
        .into()
}
#[test]
fn forward_and_reverse_repeats_preserve_the_original_search_direction() {
    let mut e = Editor::with_text("foo xx foo\nfoo".into());
    keys(&mut e, "/foo\r");
    assert_eq!(e.cursor(), (0, 7));
    keys(&mut e, "n");
    assert_eq!(e.cursor(), (1, 0));
    keys(&mut e, "N");
    assert_eq!(e.cursor(), (0, 7));
    assert!(e.search_forward());
    assert_eq!(register(&e, '/'), "foo");
    assert_eq!(e.mark('\''), Some(rv_core::Pos { line: 1, byte: 0 }));
}
#[test]
fn backward_input_and_counts_use_the_same_pattern() {
    let mut e = Editor::with_text("foo xx foo\nfoo".into());
    keys(&mut e, "?foo\r");
    assert_eq!(e.cursor(), (1, 0));
    keys(&mut e, "n");
    assert_eq!(e.cursor(), (0, 7));
    keys(&mut e, "2N");
    assert_eq!(e.cursor(), (0, 0));
    assert!(!e.search_forward());
}
#[test]
fn search_prompt_cancel_and_empty_pattern_do_not_become_ex_commands() {
    let mut e = Editor::with_text("foo xx foo".into());
    keys(&mut e, ":w\r/foo");
    assert_eq!(e.command_line(), Some("foo"));
    assert_eq!(e.command_line_prompt(), "/");
    keys(&mut e, "\x1b");
    assert_eq!(e.command_line(), None);
    assert!(e.register(RegisterName::new('/').unwrap()).is_none());
    keys(&mut e, "/foo\r/\r");
    assert_eq!(e.cursor(), (0, 0));
    assert_eq!(register(&e, ':'), "w");
}
#[test]
fn failed_counted_search_keeps_cursor_and_updates_pattern() {
    let mut e = Editor::with_text("abc xx abc".into());
    e.set_option("ws", rv_engine::OptionValue::Bool(false))
        .unwrap();
    keys(&mut e, "2/abc\r");
    assert_eq!(e.cursor(), (0, 0));
    assert_eq!(register(&e, '/'), "abc");
    assert!(e.message().is_some());
    keys(&mut e, "/\\(\r");
    assert_eq!(e.cursor(), (0, 0));
    assert_eq!(register(&e, '/'), r"\(");
}
#[test]
fn search_input_supports_backspace_and_unicode_byte_positions() {
    let mut e = Editor::with_text("日本 xx 日本\n終".into());
    keys(&mut e, "/日X");
    e.handle(Event::Key(Key::Backspace));
    keys(&mut e, "本\r");
    assert_eq!(e.cursor(), (0, 10));
    assert_eq!(register(&e, '/'), "日本");
}
#[test]
fn searching_in_visual_mode_extends_the_selection() {
    let mut e = Editor::with_text("one foo".into());
    keys(&mut e, "v/foo\rd");
    assert_eq!(e.buffer().text(), "oo");
    assert_eq!(e.mode(), Mode::Normal);
}
#[test]
fn operator_search_uses_numbered_registers_and_is_one_undo_change() {
    let mut e = Editor::with_text("one foo two foo".into());
    keys(&mut e, "d/foo\r");
    assert_eq!(e.buffer().text(), "foo two foo");
    assert_eq!(register(&e, '1'), "one ");
    keys(&mut e, "u");
    assert_eq!(e.buffer().text(), "one foo two foo");
}
#[test]
fn dot_replays_the_original_search_input_and_change_insert_text() {
    let mut e = Editor::with_text("a foo b foo c foo".into());
    keys(&mut e, "c/foo\rX\x1b.");
    assert_eq!(e.buffer().text(), "Xfoo b foo c foo");
}

#[test]
fn default_search_skips_overlapping_matches_like_native_cpoptions() {
    let mut e = Editor::with_text("aaa".into());
    keys(&mut e, "/aa\rn");
    assert_eq!(e.cursor(), (0, 0));
    assert_eq!(e.mark('\''), Some(rv_core::Pos::default()));
}

#[test]
fn end_offsets_repeat_with_the_match_end_and_make_operators_inclusive() {
    let mut e = Editor::with_text("foo xx foo\n  foo\nend".into());
    keys(&mut e, "/foo/e\r");
    assert_eq!(e.cursor(), (0, 2));
    keys(&mut e, "n");
    assert_eq!(e.cursor(), (0, 9));
    keys(&mut e, "N");
    assert_eq!(e.cursor(), (0, 2));
    keys(&mut e, "0d/foo/e\r");
    assert_eq!(e.buffer().text(), " xx foo\n  foo\nend");
}
#[test]
fn character_and_line_offsets_are_remembered_by_repeats() {
    let mut e = Editor::with_text("foo xx foo\n  foo\nend".into());
    keys(&mut e, "/foo/s+1\r");
    assert_eq!(e.cursor(), (0, 1));
    keys(&mut e, "n");
    assert_eq!(e.cursor(), (0, 8));
    keys(&mut e, "n");
    assert_eq!(e.cursor(), (1, 3));
    keys(&mut e, "N");
    assert_eq!(e.cursor(), (0, 8));
    keys(&mut e, "gg0/foo/+1\r");
    assert_eq!(e.cursor(), (1, 0));
    keys(&mut e, "n");
    assert_eq!(e.cursor(), (2, 0));
}
#[test]
fn chained_searches_commit_cursor_once_and_keep_the_first_direction() {
    let mut e = Editor::with_text("foo xx foo\n  foo\nlast foo".into());
    keys(&mut e, "/foo/;/last\r");
    assert_eq!(e.cursor(), (2, 0));
    assert_eq!(register(&e, '/'), "last");
    assert!(e.search_forward());
    keys(&mut e, "gg0/foo/;/missing\r");
    assert_eq!(e.cursor(), (0, 0));
    assert_eq!(register(&e, '/'), "missing");
}

#[test]
fn character_offsets_cross_nonempty_line_terminators_in_one_step() {
    let mut e = Editor::with_text("foo xx foo\n  foo\nlast foo".into());
    keys(&mut e, "/foo/e+1\r");
    assert_eq!(e.cursor(), (0, 3));
    keys(&mut e, "n");
    assert_eq!(e.cursor(), (1, 0));
    keys(&mut e, "N");
    assert_eq!(e.cursor(), (0, 3));
}

#[test]
fn visual_assertions_use_the_live_selection_and_saved_linewise_area() {
    let mut e = Editor::with_text("abcdef\nsecond".into());
    keys(&mut e, r"vll/\%Vb");
    keys(&mut e, "\r\x1b");
    assert_eq!(e.cursor(), (0, 1));
    let mut e = Editor::with_text("abcdef\nsecond".into());
    keys(&mut e, "V\x1b");
    keys(&mut e, r"/\%Vd");
    keys(&mut e, "\r");
    assert_eq!(e.cursor(), (0, 3));
}

#[test]
fn search_skips_reported_positions_inside_the_current_grapheme() {
    let mut editor = Editor::with_text("a\u{301}b a\u{301}".into());
    keys(&mut editor, "/a\\|.\r");
    assert_eq!(editor.cursor(), (0, 3));
    keys(&mut editor, "n");
    assert_eq!(editor.cursor(), (0, 4));
}

#[test]
fn repeated_offset_searches_keep_context_from_each_native_search_attempt() {
    let mut editor = Editor::with_text("日日".into());
    keys(&mut editor, "/日/e+1\r");
    assert_eq!(editor.cursor(), (0, 3));
    assert_eq!(editor.mark('\''), Some(rv_core::Pos { line: 0, byte: 0 }));
    keys(&mut editor, "n");
    assert_eq!(editor.cursor(), (0, 3));
    assert_eq!(editor.mark('\''), Some(rv_core::Pos { line: 0, byte: 3 }));
    keys(&mut editor, "N");
    assert_eq!(editor.cursor(), (0, 3));
    assert_eq!(editor.mark('\''), Some(rv_core::Pos { line: 0, byte: 3 }));
}

#[test]
fn character_offsets_cross_the_whole_composing_sequence() {
    let mut editor = Editor::with_text("ẞ́ ẞ́".into());
    keys(&mut editor, r"/ß\c/e+1");
    keys(&mut editor, "\rnN");
    assert_eq!(editor.cursor(), (0, 5));
    assert_eq!(editor.mark('\''), Some(rv_core::Pos { line: 0, byte: 6 }));
}

#[test]
fn repeats_and_empty_queries_keep_the_magic_of_the_saved_pattern() {
    let initial = "origin\na1b\na2b\na.b\na3b\na.b\nend";
    for (initial_magic, repeat, first, second) in [
        (true, "n", 1, 2),
        (false, "n", 3, 5),
        (true, "/\r", 1, 2),
        (false, "/\r", 3, 5),
    ] {
        let mut editor = Editor::with_text(initial.into());
        editor
            .set_option("magic", rv_engine::OptionValue::Bool(initial_magic))
            .unwrap();
        keys(&mut editor, "/a.b\r");
        assert_eq!(editor.cursor(), (first, 0));
        editor
            .set_option("magic", rv_engine::OptionValue::Bool(!initial_magic))
            .unwrap();
        keys(&mut editor, repeat);
        assert_eq!(editor.cursor(), (second, 0));
        assert_eq!(register(&editor, '/'), "a.b");
    }
}

#[test]
fn cpoptions_c_controls_forward_and_backward_overlap() {
    for (cpo, keys_before, expected) in [
        ("aABceFs", "/aa\r", [2, 0]),
        ("aABeFs", "/aa\r", [1, 2]),
        ("aABceFs", "G$?aa\r", [2, 0]),
        ("aABeFs", "G$?aa\r", [3, 2]),
    ] {
        let mut editor = Editor::with_text("aaaaa\naaaaa".into());
        editor
            .set_option("cpo", rv_engine::OptionValue::Str(cpo.into()))
            .unwrap();
        keys(&mut editor, keys_before);
        assert_eq!(editor.cursor().1, expected[0], "{cpo} {keys_before:?}");
        keys(&mut editor, "n");
        assert_eq!(editor.cursor().1, expected[1], "{cpo} {keys_before:?}");
    }
}
