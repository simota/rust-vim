use rv_core::{HighlightKind, HighlightSpan, Highlights};
use rv_engine::{Editor, Effect, Event, Key};

#[test]
fn syntax_responses_require_the_last_requested_viewport_and_current_document() {
    let mut editor = Editor::with_text("fn first() {}\nfn second() {}".into());
    let id = editor
        .window(editor.active_window_id())
        .unwrap()
        .buffer_id();

    let first = vec![0..13, 14..16];
    let Effect::ParseSyntax(initial) = editor.request_syntax(id, "rust", first.clone()).unwrap()
    else {
        panic!("syntax request");
    };
    assert!(editor.request_syntax(id, "rust", first).is_none());

    let Effect::ParseSyntax(scrolled) = editor
        .request_syntax(id, "rust", vec![14..27, 28..29])
        .unwrap()
    else {
        panic!("syntax request after scrolling");
    };
    let send = |editor: &mut Editor, request| {
        editor.handle(Event::SyntaxReady {
            buffer: id,
            request,
            highlights: Highlights::new(vec![HighlightSpan {
                range: 14..16,
                kind: HighlightKind::Keyword,
            }])
            .unwrap(),
        });
    };
    send(&mut editor, initial.id);
    assert!(editor.syntax_highlights(id, editor.buffer()).is_none());
    send(&mut editor, scrolled.id);
    assert!(editor.syntax_highlights(id, editor.buffer()).is_some());

    editor.handle(Event::Key(Key::Char('x')));
    send(&mut editor, scrolled.id);
    assert!(editor.syntax_highlights(id, editor.buffer()).is_none());
    let Effect::ParseSyntax(edited) = editor
        .request_syntax(id, "rust", vec![0..11, 13..24])
        .unwrap()
    else {
        panic!("syntax request after editing");
    };
    assert_ne!(edited.snapshot.version(), scrolled.snapshot.version());
    send(&mut editor, edited.id);
    assert!(editor.syntax_highlights(id, editor.buffer()).is_some());
}

#[test]
fn a_new_grammar_requests_the_same_viewport_again() {
    let mut editor = Editor::with_text("x = 1\n".into());
    let id = editor
        .window(editor.active_window_id())
        .unwrap()
        .buffer_id();
    assert!(editor.request_syntax(id, "python", vec![0..5]).is_some());
    assert!(editor.request_syntax(id, "python", vec![0..5]).is_none());
    let Effect::ParseSyntax(request) = editor.request_syntax(id, "toml", vec![0..5]).unwrap()
    else {
        panic!("syntax request for the new grammar");
    };
    assert_eq!(request.grammar, "toml");
}

#[test]
fn filetype_is_a_buffer_option_naming_the_grammar() {
    let mut editor = Editor::with_text("text".into());
    let id = editor
        .window(editor.active_window_id())
        .unwrap()
        .buffer_id();
    assert_eq!(editor.syntax_filetype(id), None);
    editor
        .set_option("filetype", rv_engine::OptionValue::Str("rust".into()))
        .unwrap();
    assert_eq!(editor.syntax_filetype(id), Some("rust"));
    assert_eq!(
        editor.set_option("ft", rv_engine::OptionValue::Str("bad name".into())),
        Err("E474: Invalid argument".into())
    );
    assert_eq!(editor.syntax_filetype(id), Some("rust"));
    editor
        .set_option("ft", rv_engine::OptionValue::Str("".into()))
        .unwrap();
    assert_eq!(editor.syntax_filetype(id), None);
}

#[test]
fn the_first_line_is_read_up_to_its_end_or_a_limit() {
    let first_line = |text: String| {
        let editor = Editor::with_text(text);
        let id = editor
            .window(editor.active_window_id())
            .unwrap()
            .buffer_id();
        editor.syntax_first_line(id)
    };
    assert_eq!(first_line("#!/bin/sh\necho\n".into()), b"#!/bin/sh");
    assert_eq!(first_line("#!/bin/sh".into()), b"#!/bin/sh");
    assert_eq!(first_line(String::new()), b"");
    assert_eq!(first_line("x".repeat(100_000)).len(), 256);
}

#[test]
fn only_current_nonempty_highlights_count_as_shown() {
    let mut editor = Editor::with_text("fn f() {}".into());
    let id = editor
        .window(editor.active_window_id())
        .unwrap()
        .buffer_id();
    let reply = |editor: &mut Editor, spans| {
        let Effect::ParseSyntax(request) = editor.request_syntax(id, "rust", vec![0..9]).unwrap()
        else {
            panic!("syntax request");
        };
        editor.handle(Event::SyntaxReady {
            buffer: id,
            request: request.id,
            highlights: Highlights::new(spans).unwrap(),
        });
    };
    assert!(!editor.shows_syntax_highlights(id));
    reply(
        &mut editor,
        vec![HighlightSpan {
            range: 0..2,
            kind: HighlightKind::Keyword,
        }],
    );
    assert!(editor.shows_syntax_highlights(id));
    editor.handle(Event::Key(Key::Char('x')));
    assert!(!editor.shows_syntax_highlights(id));
    reply(&mut editor, Vec::new());
    assert!(!editor.shows_syntax_highlights(id));
}
