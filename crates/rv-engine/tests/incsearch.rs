use rv_core::Pos;
use rv_engine::{Editor, Effect, Event, Key, OptionValue, RegisterName};

fn deliver(editor: &mut Editor, effects: Vec<Effect>) {
    for effect in effects {
        if let Effect::SearchHighlights(request) = effect
            && let Some(result) = request.run(|| false).transpose()
        {
            let next = editor.handle(Event::SearchHighlighted {
                request: request.id,
                result,
            });
            deliver(editor, next);
        }
    }
}
fn keys(editor: &mut Editor, keys: &str) {
    for c in keys.chars() {
        let effects = editor.handle(Event::Key(match c {
            '\x1b' => Key::Escape,
            '\r' => Key::Enter,
            '\x7f' => Key::Backspace,
            c => Key::Char(c),
        }));
        deliver(editor, effects);
    }
}
fn editor(hlsearch: bool) -> Editor {
    let mut editor = Editor::with_text("foo xx foo\nlast old".into());
    editor.set_search_pattern("old".into());
    editor.set_option("is", OptionValue::Bool(true)).unwrap();
    editor
        .set_option("hls", OptionValue::Bool(hlsearch))
        .unwrap();
    editor
}

#[test]
fn control_l_takes_the_next_search_character_and_quotes_it() {
    for (search, body, settings, expected) in [
        ("/alp", "front\nalp/next", "", "alp\\/"),
        ("?alp", "front\nalp?next", "", "alp\\?"),
        ("/alp", "front\nalp[next", "", "alp\\["),
        ("/alp", "front\nalp[next", "nomagic", "alp["),
        ("/alp", "front\nalpE\u{301}nd", "ic scs", "alpe\u{301}"),
        ("/alp", "front\nalp\nlast", "", "alp"),
        ("/y", "front\nalp", "", "yf"),
        ("/alp", "front\nalph", "nois", "alp\x0c"),
    ] {
        let mut editor = Editor::with_text(body.into());
        editor.set_option("is", OptionValue::Bool(true)).unwrap();
        for setting in settings.split_whitespace() {
            let (name, enabled) = setting
                .strip_prefix("no")
                .map_or((setting, true), |s| (s, false));
            editor.set_option(name, OptionValue::Bool(enabled)).unwrap();
        }
        keys(&mut editor, search);
        keys(&mut editor, "\x0c");
        assert_eq!(editor.command_line(), Some(expected), "{body:?} {search}");
    }
}

#[test]
fn control_l_uses_the_last_displayed_preview_during_typeahead() {
    let mut editor = Editor::with_text("front\nalphabet\nlast".into());
    editor.set_option("is", OptionValue::Bool(true)).unwrap();
    keys(&mut editor, "/al");
    let preview = editor.handle(Event::Key(Key::Char('p')));
    editor.handle(Event::Key(Key::Char('\x0c')));
    editor.handle(Event::Key(Key::Char('a')));
    assert_eq!(editor.command_line(), Some("alppa"));
    deliver(&mut editor, preview);
    assert_eq!(editor.command_line(), Some("alppa"));
}

#[test]
fn preview_moves_to_match_end_and_preserves_search_register_and_marks() {
    let mut editor = editor(true);
    let mark = editor.mark('\'');
    keys(&mut editor, "/foo");
    assert_eq!(editor.cursor(), (0, 10));
    assert_eq!(editor.search_preview().unwrap().range, 7..10);
    assert!(editor.search_highlights().unwrap().contains(0));
    assert_eq!(
        editor
            .register(RegisterName::new('/').unwrap())
            .unwrap()
            .text
            .as_str(),
        "old"
    );
    assert_eq!(editor.mark('\''), mark);
    keys(&mut editor, "\r");
    assert_eq!(editor.cursor(), (0, 7));
    assert!(editor.search_preview().is_none());
}

#[test]
fn incsearch_without_hlsearch_highlights_only_the_selected_match() {
    let mut editor = editor(false);
    keys(&mut editor, "?foo");
    assert_eq!(editor.cursor(), (0, 10));
    assert!(editor.search_highlights().is_none());
    assert_eq!(editor.search_preview().unwrap().range, 7..10);
    keys(&mut editor, "\x1b");
    assert_eq!(editor.cursor(), (0, 0));
    assert!(editor.search_preview().is_none());
}

#[test]
fn deleting_the_pattern_and_failed_previews_restore_origin_without_messages() {
    let mut editor = editor(true);
    keys(&mut editor, "/foo\x7f\x7f\x7f");
    assert_eq!(editor.cursor(), (0, 0));
    assert!(editor.search_highlights().is_none());
    assert!(editor.search_preview().is_none());
    keys(&mut editor, "missing");
    assert_eq!(editor.cursor(), (0, 0));
    assert!(editor.message().is_none());
    keys(&mut editor, "\x1b");
    assert!(editor.search_highlights().unwrap().contains(16));
}

#[test]
fn offsets_and_counts_select_a_match_but_apply_the_final_offset_on_enter() {
    let mut editor = editor(true);
    keys(&mut editor, "/foo/e");
    assert_eq!(editor.cursor(), (0, 3));
    assert_eq!(editor.search_preview().unwrap().range, 0..3);
    keys(&mut editor, "\r");
    assert_eq!(editor.cursor(), (0, 2));
    let mut counted = self::editor(true);
    keys(&mut counted, "2/foo");
    assert_eq!(counted.cursor(), (0, 3));
    keys(&mut counted, "\r");
    assert_eq!(counted.cursor(), (0, 0));
}

#[test]
fn operators_commit_from_the_saved_origin_and_cancel_restores_viewport() {
    let mut editor = editor(true);
    keys(&mut editor, "d/foo");
    assert_eq!(editor.buffer().text(), "foo xx foo\nlast old");
    keys(&mut editor, "\r");
    assert_eq!(editor.buffer().text(), "foo\nlast old");
    let mut view = Editor::with_text((0..20).map(|line| format!("line {line}\n")).collect());
    view.set_option("is", OptionValue::Bool(true)).unwrap();
    view.set_cursor(Pos { line: 3, byte: 2 });
    view.set_viewport(2, 1);
    keys(&mut view, "/line 18");
    view.set_viewport(17, 0);
    keys(&mut view, "\x1b");
    assert_eq!(view.cursor(), (3, 2));
    let window = view.window(view.active_window_id()).unwrap();
    assert_eq!((window.topline(), window.top_screen_row()), (2, 1));
}

#[test]
fn empty_prompt_preserves_old_highlights_and_an_unsatisfied_count_keeps_new_ones() {
    let mut editor = editor(true);
    let effects = editor.handle(Event::Resize { cols: 80, rows: 24 });
    deliver(&mut editor, effects);
    keys(&mut editor, "/");
    assert!(editor.search_highlights().unwrap().contains(16));
    keys(&mut editor, "\x1b");
    editor.set_option("ws", OptionValue::Bool(false)).unwrap();
    keys(&mut editor, "2/foo");
    assert_eq!(editor.cursor(), (0, 0));
    assert!(editor.search_preview().is_none());
    assert!(editor.search_highlights().unwrap().contains(0));
}

#[test]
fn empty_alternatives_suppress_full_highlights_but_keep_the_selected_character() {
    for pattern in [
        r"foo\|", r"\vfoo|", r"foo\|\c", r"\m", r"\c", r"\Mfoo\|", r"foo\|\M",
    ] {
        let mut editor = editor(true);
        keys(&mut editor, &format!("/{pattern}"));
        assert!(editor.search_highlights().is_none(), "{pattern}");
        assert!(editor.search_preview().is_some());
    }
}

#[test]
fn empty_line_end_preview_stays_at_eol_and_line_start_has_no_area() {
    let mut editor = Editor::with_text("a\nb\nc".into());
    editor.set_option("is", OptionValue::Bool(true)).unwrap();
    keys(&mut editor, "/$");
    assert_eq!(editor.search_preview().unwrap().range, 3..4);
    keys(&mut editor, "\x1b/^");
    assert_eq!(editor.search_preview().unwrap().range, 2..2);
}

#[test]
fn delayed_preview_replies_cannot_overwrite_new_input_or_a_cancelled_prompt() {
    let mut editor = editor(true);
    let mut pending = Vec::new();
    for c in "/fo".chars() {
        for effect in editor.handle(Event::Key(Key::Char(c))) {
            if let Effect::SearchHighlights(request) = effect {
                pending.push(request);
            }
        }
    }
    let first = &pending[pending.len() - 2];
    let last = &pending[pending.len() - 1];
    editor.handle(Event::SearchHighlighted {
        request: first.id,
        result: first.run(|| false).map(|result| result.unwrap()),
    });
    assert!(editor.search_preview().is_none());
    editor.handle(Event::SearchHighlighted {
        request: last.id,
        result: last.run(|| false).map(|result| result.unwrap()),
    });
    assert_eq!(editor.search_preview().unwrap().range, 7..9);
    keys(&mut editor, "\x1b");
    editor.handle(Event::SearchHighlighted {
        request: last.id,
        result: last.run(|| false).map(|result| result.unwrap()),
    });
    assert_eq!(editor.cursor(), (0, 0));
    assert!(editor.search_preview().is_none());
    assert!(editor.search_highlights().unwrap().contains(16));
}

#[test]
fn unicode_preview_keeps_the_eol_until_commit_or_cancel() {
    let mut editor = Editor::with_text("日本 x 日本\nlast".into());
    editor.set_option("is", OptionValue::Bool(true)).unwrap();
    keys(&mut editor, "/日本");
    assert_eq!(editor.cursor(), (0, 15));
    assert_eq!(editor.search_preview().unwrap().range, 9..15);
    keys(&mut editor, "\x1b");
    assert_eq!(editor.cursor(), (0, 0));
    keys(&mut editor, "/日本\r");
    assert_eq!(editor.cursor(), (0, 9));
}

#[test]
fn byte_width_literal_previews_preserve_captures_and_restore_the_edit_cursor() {
    for (text, query, cursor, range) in [
        ("ẞ ẞ", r"/ß\c", (0, 6), 4..6),
        ("S\nS", r"/ſ\c", (1, 1), 2..3),
        ("k\nk", r"/K\c", (1, 1), 2..3),
        ("ẞ́ ẞ́", r"/ß\c", (0, 8), 6..8),
    ] {
        let mut editor = Editor::with_text(text.into());
        editor.set_option("is", OptionValue::Bool(true)).unwrap();
        keys(&mut editor, query);
        assert_eq!(editor.cursor(), cursor, "{text} {query}");
        assert_eq!(editor.search_preview().unwrap().range, range);
        assert_eq!(editor.buffer().text(), text);
        keys(&mut editor, "\x1b");
        assert_eq!(editor.cursor(), (0, 0));
        keys(&mut editor, &format!("{query}\r"));
        assert!(
            editor
                .buffer()
                .pos_to_byte(Pos {
                    line: editor.cursor().0,
                    byte: editor.cursor().1
                })
                .is_some()
        );
    }
}

#[test]
fn end_offsets_compare_against_the_whole_start_character() {
    for (text, query, range, target) in [
        ("ẞ ẞ", r"/ß\c/e", 4..6, (0, 4)),
        ("ẞ́ ẞ́", r"/ß\c/e", 6..8, (0, 6)),
        ("日日", r"/日/e", 3..6, (0, 3)),
    ] {
        let mut editor = Editor::with_text(text.into());
        editor.set_option("is", OptionValue::Bool(true)).unwrap();
        keys(&mut editor, query);
        assert_eq!(
            editor.search_preview().unwrap().range,
            range,
            "{text} {query}"
        );
        keys(&mut editor, "\r");
        assert_eq!(editor.cursor(), target, "{text} {query}");
    }
}

#[test]
fn silent_search_input_skips_preview_and_restores_an_existing_preview() {
    use rv_engine::{MappingMode, MappingOptions};
    let silent = MappingOptions {
        silent: true,
        ..MappingOptions::default()
    };
    let mut editor = editor(true);
    editor
        .set_mapping_with_options(
            &[MappingMode::Normal],
            vec![Key::Char('Q')],
            "/foo".chars().map(Key::Char).collect(),
            silent,
        )
        .unwrap();
    keys(&mut editor, "Q");
    assert_eq!(editor.command_line(), Some("foo"));
    assert_eq!(editor.cursor(), (0, 0));
    assert!(editor.search_preview().is_none());
    assert!(editor.search_highlights().unwrap().contains(16));
    keys(&mut editor, "\x1b/foo");
    assert_eq!(editor.cursor(), (0, 10));
    assert_eq!(editor.search_preview().unwrap().range, 7..10);
    editor
        .set_mapping_with_options(
            &[MappingMode::Command],
            vec![Key::Char('R')],
            vec![Key::Backspace; 2],
            silent,
        )
        .unwrap();
    keys(&mut editor, "R");
    assert_eq!(editor.command_line(), Some("f"));
    assert_eq!(editor.cursor(), (0, 0));
    assert!(editor.search_preview().is_none());
    assert!(editor.search_highlights().unwrap().contains(16));
    keys(&mut editor, "oo");
    assert_eq!(editor.command_line(), Some("foo"));
    assert_eq!(editor.cursor(), (0, 10));
    assert_eq!(editor.search_preview().unwrap().range, 7..10);
    keys(&mut editor, "\r");
    assert_eq!(editor.cursor(), (0, 7));
    assert!(editor.search_preview().is_none());
}

#[test]
fn preview_and_highlights_use_the_appropriate_magic_mode() {
    let mut editor = Editor::with_text("origin\na1b\na.b\na2b\na.b".into());
    for (option, value) in [("is", true), ("hls", true), ("magic", false)] {
        editor.set_option(option, OptionValue::Bool(value)).unwrap();
    }
    keys(&mut editor, "/a.b");
    let preview = editor.search_preview().expect("incremental match");
    assert_eq!(preview.range, 11..14);
    assert!(!editor.search_highlights().unwrap().contains(7));
    keys(&mut editor, "\r");
    assert_eq!(editor.cursor(), (2, 0));
    editor.set_option("magic", OptionValue::Bool(true)).unwrap();
    keys(&mut editor, "/");
    keys(&mut editor, "/");
    let preview = editor.search_preview().expect("empty incremental match");
    assert_eq!(preview.range, 19..22);
    assert!(!editor.search_highlights().unwrap().contains(15));
}

#[test]
fn cpoptions_c_changes_the_preview_and_all_highlighted_overlaps() {
    let mut e = Editor::with_text("aaaaa\naaaaa".into());
    for (option, value) in [
        ("is", OptionValue::Bool(true)),
        ("hls", OptionValue::Bool(true)),
        ("cpo", OptionValue::Str("aABeFs".into())),
    ] {
        e.set_option(option, value).unwrap();
    }
    keys(&mut e, "/aa");
    assert_eq!(e.search_preview().unwrap().range, 1..3);
    assert!(e.search_highlights().unwrap().contains(4));
    assert!(e.search_highlights().unwrap().contains(10));
    keys(&mut e, "\r");
    assert_eq!(e.cursor(), (0, 1));
    assert!(e.search_highlights().unwrap().contains(4));
    assert!(e.search_highlights().unwrap().contains(10));
}
