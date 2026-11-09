use rv_engine::{Editor, Effect, Event, Key, OptionValue, SearchHighlightRequest};

fn refresh(editor: &mut Editor) -> Vec<Effect> {
    editor.handle(Event::Resize { cols: 80, rows: 24 })
}
fn request(effects: Vec<Effect>) -> SearchHighlightRequest {
    let mut scans = effects.into_iter().filter_map(|effect| match effect {
        Effect::SearchHighlights(request) => Some(request),
        _ => None,
    });
    let result = scans.next().expect("検索要求");
    assert!(scans.next().is_none());
    result
}
fn enabled(text: &str, pattern: &str) -> Editor {
    let mut editor = Editor::with_text(text.into());
    editor.set_option("hls", OptionValue::Bool(true)).unwrap();
    editor.set_search_pattern(pattern.into());
    editor
}
fn complete(editor: &mut Editor, request: &SearchHighlightRequest) -> Vec<Effect> {
    editor.handle(Event::SearchHighlighted {
        request: request.id,
        result: request.run(|| false).map(|map| map.unwrap()),
    })
}

#[test]
fn disabled_search_does_no_work_and_cursor_movement_reuses_completed_highlights() {
    let mut editor = Editor::with_text("foo foo".into());
    editor.set_search_pattern("foo".into());
    assert!(refresh(&mut editor).is_empty());
    editor.set_option("hls", OptionValue::Bool(true)).unwrap();
    let scan = request(refresh(&mut editor));
    assert!(refresh(&mut editor).is_empty());
    assert!(complete(&mut editor, &scan).is_empty());
    assert!(editor.search_highlights().unwrap().contains(4));
    assert!(editor.handle(Event::Key(Key::Char('l'))).is_empty());
    assert!(editor.search_highlights().unwrap().contains(4));
}

#[test]
fn replacement_ignores_old_and_duplicate_replies() {
    let mut editor = enabled("foo bar", "foo");
    let old = request(refresh(&mut editor));
    editor.set_search_pattern("bar".into());
    let new = request(refresh(&mut editor));
    assert_ne!(old.id, new.id);
    assert!(complete(&mut editor, &old).is_empty());
    assert!(editor.search_highlights().is_none());
    assert!(complete(&mut editor, &new).is_empty());
    assert!(!editor.search_highlights().unwrap().contains(0));
    assert!(editor.search_highlights().unwrap().contains(4));
    complete(&mut editor, &old);
    assert!(!editor.search_highlights().unwrap().contains(0));
}

#[test]
fn editing_invalidates_the_map_and_a_reply_for_the_old_snapshot() {
    let mut editor = enabled("foo bar", "foo");
    let old = request(refresh(&mut editor));
    complete(&mut editor, &old);
    editor.handle(Event::Key(Key::Char('i')));
    let new = request(editor.handle(Event::Key(Key::Char('x'))));
    assert!(editor.search_highlights().is_none());
    complete(&mut editor, &old);
    assert!(editor.search_highlights().is_none());
    complete(&mut editor, &new);
    assert!(!editor.search_highlights().unwrap().contains(0));
    assert!(editor.search_highlights().unwrap().contains(1));
    assert_eq!(old.snapshot.text(), "foo bar");
}

#[test]
fn disabling_cancels_work_and_errors_do_not_change_command_messages() {
    let mut editor = enabled("foo", "foo");
    let old = request(refresh(&mut editor));
    editor
        .set_option("nohls", OptionValue::Bool(false))
        .unwrap_err();
    editor.set_option("hls", OptionValue::Bool(false)).unwrap();
    assert_eq!(refresh(&mut editor), vec![Effect::CancelSearchHighlights]);
    complete(&mut editor, &old);
    assert!(editor.search_highlights().is_none());
    editor.set_option("hls", OptionValue::Bool(true)).unwrap();
    editor.set_search_pattern(r"\(".into());
    let invalid = request(refresh(&mut editor));
    assert!(invalid.run(|| false).is_err());
    editor.report_message("保持するメッセージ".into());
    editor.handle(Event::SearchHighlighted {
        request: invalid.id,
        result: Err("検索のエラー".into()),
    });
    assert_eq!(editor.message(), Some("保持するメッセージ"));
    assert!(refresh(&mut editor).is_empty());
}

#[test]
fn case_options_and_visual_marks_are_part_of_the_request_identity() {
    let mut editor = enabled("FOO foo", "foo");
    let old = request(refresh(&mut editor));
    editor.set_option("ic", OptionValue::Bool(true)).unwrap();
    let new = request(refresh(&mut editor));
    complete(&mut editor, &new);
    assert!(editor.search_highlights().unwrap().contains(0));
    complete(&mut editor, &old);
    assert!(editor.search_highlights().unwrap().contains(0));
    editor.set_search_pattern(r"\%V.".into());
    let first = request(refresh(&mut editor));
    editor.set_mark('<', rv_core::Pos { line: 0, byte: 4 });
    editor.set_mark('>', rv_core::Pos { line: 0, byte: 6 });
    let second = request(refresh(&mut editor));
    assert_ne!(first.id, second.id);
    complete(&mut editor, &second);
    assert!(!editor.search_highlights().unwrap().contains(0));
    assert!(editor.search_highlights().unwrap().contains(4));
}

#[test]
fn reloading_different_text_at_the_same_version_invalidates_the_request() {
    let mut editor = enabled("foo", "foo");
    let old = request(refresh(&mut editor));
    let Effect::LoadFile { request: load, .. } = editor.open_file("new.txt".into())[0] else {
        panic!("load effect")
    };
    let effects = editor.handle(Event::FileLoaded {
        request: load,
        result: Ok(rv_core::Loaded {
            readonly: false,
            text: "bar".into(),
            options: rv_core::FileOptions::default(),
            recovery: None,
            roundtrip_warning: false,
            meta: None,
        }),
    });
    let new = request(effects);
    assert_eq!(old.snapshot.version(), new.snapshot.version());
    assert!(!old.snapshot.shares_text(&new.snapshot));
    complete(&mut editor, &old);
    assert!(editor.search_highlights().is_none());
    complete(&mut editor, &new);
    assert!(!editor.search_highlights().unwrap().contains(0));
}

#[test]
fn direct_changes_hide_the_old_map_before_the_next_event() {
    let mut editor = enabled("FOO foo", "foo");
    let first = request(refresh(&mut editor));
    complete(&mut editor, &first);
    editor.set_search_pattern("FOO".into());
    assert!(editor.search_highlights().is_none());
    let second = request(refresh(&mut editor));
    // 未更新の状態へ来た応答も適用しない。
    editor.set_option("ic", OptionValue::Bool(true)).unwrap();
    let third = request(complete(&mut editor, &second));
    assert!(editor.search_highlights().is_none());
    complete(&mut editor, &third);
    assert!(editor.search_highlights().unwrap().contains(0));
    assert!(editor.search_highlights().unwrap().contains(4));
    editor.set_search_pattern(String::new());
    assert!(editor.search_highlights().is_none());
    assert_eq!(refresh(&mut editor), vec![Effect::CancelSearchHighlights]);
}
