use rv_core::Pos;
use rv_engine::{Editor, Event, Key};
use rv_view::{Frame, Renderer, ensure_cursor_visible, render};

fn key(editor: &mut Editor, c: char) {
    editor.handle(Event::Key(match c {
        '\u{1b}' => Key::Escape,
        '\n' => Key::Enter,
        '\u{7f}' => Key::Backspace,
        c => Key::Char(c),
    }));
}
fn compare(renderer: &mut Renderer, cached: &mut Editor, reference: &mut Editor) {
    renderer.prepare(cached);
    ensure_cursor_visible(reference);
    let mut actual = Frame::new(0, 0);
    let mut expected = Frame::new(0, 0);
    renderer.render(cached, &mut actual);
    render(reference, &mut expected);
    assert_eq!(actual, expected);
    assert_eq!(
        cached.window(cached.active_window_id()).unwrap().topline(),
        reference
            .window(reference.active_window_id())
            .unwrap()
            .topline()
    );
    assert_eq!(
        cached
            .window(cached.active_window_id())
            .unwrap()
            .top_screen_row(),
        reference
            .window(reference.active_window_id())
            .unwrap()
            .top_screen_row()
    );
}

#[test]
fn indexed_renderer_matches_the_scanning_renderer_after_edits_and_resizes() {
    for text in [
        "abcdef\t日本e\u{301}🇯🇵".repeat(150),
        "\t\u{7f}\u{1}か\u{3099}".repeat(170),
        "a".repeat(6000),
    ] {
        let mut cached = Editor::with_text(format!("{text}\nsecond\n終"));
        let mut reference = Editor::with_text(format!("{text}\nsecond\n終"));
        let mut renderer = Renderer::default();
        for cols in [1, 2, 7, 17, 80] {
            for editor in [&mut cached, &mut reference] {
                editor.handle(Event::Resize { cols, rows: 8 });
            }
            for c in "$iX\u{7f}\u{1b}hhl0i\u{301}Z\u{1b}$a日\nQ\u{1b}GggoX\u{1b}jO\t\u{1b}x".chars()
            {
                key(&mut cached, c);
                key(&mut reference, c);
                compare(&mut renderer, &mut cached, &mut reference);
            }
        }
    }
}

#[test]
fn a_renderer_can_switch_documents_and_recover_from_batched_edits() {
    let mut renderer = Renderer::default();
    for text in ["a".repeat(5000), "日\t".repeat(2000), "x\n終".into()] {
        let mut cached = Editor::with_text(text.clone());
        let mut reference = Editor::with_text(text);
        for editor in [&mut cached, &mut reference] {
            editor.set_cursor(Pos {
                line: 0,
                byte: usize::MAX,
            });
        }
        compare(&mut renderer, &mut cached, &mut reference);
        for c in "iAB日\u{7f}\nC\u{1b}".chars() {
            key(&mut cached, c);
            key(&mut reference, c);
        }
        compare(&mut renderer, &mut cached, &mut reference);
    }
}
