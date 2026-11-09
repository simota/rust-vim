use rv_engine::{Editor, Event, Key};

fn input(editor: &mut Editor, keys: &str) {
    for key in keys.chars() {
        editor.handle(Event::Key(match key {
            '\r' => Key::Enter,
            '\x1b' => Key::Escape,
            key => Key::Char(key),
        }));
    }
}

#[test]
fn normal_history_reports_entry_counts_and_header_direction() {
    for (keys, expected) in [
        ("xxxu", "1 change; before #3  0 seconds ago"),
        ("xxx9u", "3 changes; before #1  0 seconds ago"),
        ("xxx3u9\x12", "3 changes; after #3  0 seconds ago"),
        ("ddu", "1 more line; before #1  0 seconds ago"),
        ("2ddu", "2 more lines; before #1  0 seconds ago"),
        ("2ddo\x1bu", "2 fewer lines; before #2  0 seconds ago"),
        ("2ddiA\x1bu", "1 line less; before #2  0 seconds ago"),
    ] {
        let mut editor = Editor::with_text("abcdef\nnext".into());
        editor.set_time(1000);
        input(&mut editor, keys);
        assert_eq!(editor.message(), Some(expected), "{keys:?}");
        assert!(editor.message_keeps_text_cursor());
    }
}

#[test]
fn history_boundaries_and_empty_timeline_have_native_messages() {
    for (keys, expected) in [
        ("u", "Already at oldest change"),
        ("\x12", "Already at newest change"),
        ("g-", "0 changes; before #0  "),
        ("xxxg+", "Already at newest change"),
    ] {
        let mut editor = Editor::with_text("abcdef\nnext".into());
        editor.set_time(1000);
        input(&mut editor, keys);
        assert_eq!(editor.message(), Some(expected), "{keys:?}");
        assert!(editor.message_keeps_text_cursor());
    }
}

#[test]
fn old_header_time_is_formatted_by_root_with_a_request_token() {
    let mut editor = Editor::with_text("abcdef".into());
    editor.set_time(1000);
    input(&mut editor, "x");
    editor.set_time(2000);
    let effects = editor.handle(Event::Key(Key::Char('u')));
    let rv_engine::Effect::FormatHistoryTimes {
        request,
        now,
        timestamps,
    } = effects[0].clone()
    else {
        panic!("format")
    };
    assert_eq!(now, 2000);
    assert_eq!(timestamps, [1000]);
    assert_eq!(editor.buffer().text(), "abcdef");
    editor.handle(Event::HistoryTimesFormatted {
        request,
        result: Ok(vec!["00:16:40".into()]),
    });
    assert_eq!(editor.message(), Some("1 change; before #1  00:16:40"));
    assert!(editor.message_keeps_text_cursor());
    assert!(!editor.command_is_pending());
    editor.handle(Event::HistoryTimesFormatted {
        request,
        result: Ok(vec!["duplicate".into()]),
    });
    assert_eq!(editor.message(), Some("1 change; before #1  00:16:40"));
}
#[test]
fn a_new_typed_key_discards_an_old_date_response() {
    let mut editor = Editor::with_text("abcdef".into());
    editor.set_time(1000);
    input(&mut editor, "x");
    editor.set_time(2000);
    let effects = editor.handle(Event::Key(Key::Char('u')));
    let rv_engine::Effect::FormatHistoryTimes { request, .. } = effects[0] else {
        panic!("format")
    };
    input(&mut editor, "l");
    let cursor = editor.cursor();
    editor.handle(Event::HistoryTimesFormatted {
        request,
        result: Ok(vec!["00:16:40".into()]),
    });
    assert!(editor.message().is_none());
    assert_eq!(editor.cursor(), cursor);
    assert!(!editor.command_is_pending());
}
#[test]
fn invalid_date_reply_reports_an_error_and_drops_the_request() {
    let mut editor = Editor::with_text("abcdef".into());
    editor.set_time(1000);
    input(&mut editor, "x");
    editor.set_time(2000);
    let effects = editor.handle(Event::Key(Key::Char('u')));
    let rv_engine::Effect::FormatHistoryTimes { request, .. } = effects[0] else {
        panic!("format")
    };
    editor.handle(Event::HistoryTimesFormatted {
        request,
        result: Ok(vec!["bad\ntime".into()]),
    });
    assert_eq!(editor.message(), Some("履歴時刻の整形結果が不正です"));
    assert!(!editor.message_keeps_text_cursor());
    assert!(!editor.command_is_pending());
}
