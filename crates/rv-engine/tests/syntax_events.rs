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
    let Effect::ParseSyntax(initial) = editor.request_syntax(id, first.clone()).unwrap() else {
        panic!("syntax request");
    };
    assert!(editor.request_syntax(id, first).is_none());

    let Effect::ParseSyntax(scrolled) = editor.request_syntax(id, vec![14..27, 28..29]).unwrap()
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
    let Effect::ParseSyntax(edited) = editor.request_syntax(id, vec![0..11, 13..24]).unwrap()
    else {
        panic!("syntax request after editing");
    };
    assert_ne!(edited.snapshot.version(), scrolled.snapshot.version());
    send(&mut editor, edited.id);
    assert!(editor.syntax_highlights(id, editor.buffer()).is_some());
}
