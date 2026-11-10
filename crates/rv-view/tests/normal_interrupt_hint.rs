use rv_engine::{Editor, Event, Key};
use rv_view::{Frame, Renderer};
const CLEAN: &str = "Type  :qa  and press <Enter> to exit Vim";
const DIRTY: &str = "Type  :qa!  and press <Enter> to abandon all changes and exit Vim";
fn draw(renderer: &mut Renderer, editor: &mut Editor) -> Frame {
    renderer.prepare_interactive(editor);
    renderer.prepare_interactive(editor);
    let mut frame = Frame::new(80, 24);
    renderer.render(editor, &mut frame);
    frame
}
fn keys(renderer: &mut Renderer, editor: &mut Editor, text: &str) -> Frame {
    for ch in text.chars() {
        editor.handle(Event::Key(if ch == '\x1b' {
            Key::Escape
        } else {
            Key::Char(ch)
        }));
    }
    draw(renderer, editor)
}
fn footer(frame: &Frame) -> String {
    (0..80)
        .map(|x| frame.cell(x, 23).unwrap().text.as_str())
        .collect::<String>()
        .trim_end()
        .into()
}
#[test]
fn displayed_ctrl_c_hint_survives_local_changes_until_native_cmdline_redraw() {
    for count in [3, 30] {
        for modified in [false, true] {
            let mut editor = Editor::with_text(
                (0..count)
                    .map(|i| format!("L{i:02} abcdef"))
                    .collect::<Vec<_>>()
                    .join("\n"),
            );
            editor.handle(Event::Resize { cols: 80, rows: 24 });
            let mut renderer = Renderer::default();
            draw(&mut renderer, &mut editor);
            if modified {
                keys(&mut renderer, &mut editor, "x");
            }
            let hint = if modified { DIRTY } else { CLEAN };
            let first = keys(&mut renderer, &mut editor, "\x03");
            assert_eq!(footer(&first), hint);
            assert_eq!(first.cursor(), Some((0, 0)));
            for (input, expected) in [
                ("j", hint),
                ("k", hint),
                ("G", if count == 30 { "" } else { hint }),
                ("\x03", hint),
                ("gg", if count == 30 { "" } else { hint }),
                ("\x03", hint),
                ("x", hint),
                ("\x03", DIRTY),
                ("rX", DIRTY),
                ("\x03", DIRTY),
                ("J", ""),
                ("\x03", DIRTY),
                ("dd", ""),
                ("\x03", DIRTY),
                ("i", "-- INSERT --"),
                ("\x1b", ""),
                ("\x0c", ""),
            ] {
                let frame = keys(&mut renderer, &mut editor, input);
                assert_eq!(footer(&frame), expected, "{count}/{modified}/{input:?}");
            }
            assert_eq!(
                editor.buffer().text(),
                (2..count)
                    .map(|i| format!("L{i:02} abcdef"))
                    .collect::<Vec<_>>()
                    .join("\n")
            );
        }
    }
}

#[test]
fn pending_insert_escape_changes_only_the_display_and_recovers_for_a_later_key() {
    for (text, enter, before, preview) in [
        ("abc".to_owned(), "i", (0, 0), (0, 0)),
        ("abc".to_owned(), "A", (3, 0), (2, 0)),
        ("\tX".to_owned(), "li", (8, 0), (7, 0)),
        ("界X".to_owned(), "li", (2, 0), (0, 0)),
        (format!("{}X", "a".repeat(80)), "$i", (0, 1), (79, 0)),
    ] {
        let mut editor = Editor::with_text(text.clone());
        editor.handle(Event::Resize { cols: 80, rows: 24 });
        let mut renderer = Renderer::default();
        let initial = keys(&mut renderer, &mut editor, enter);
        assert_eq!(initial.cursor(), Some(before), "{enter}/{text:?}");
        let logical = editor.cursor();
        let version = editor.buffer().version();
        editor.set_insert_escape_preview(true);
        let pending = draw(&mut renderer, &mut editor);
        assert_eq!(pending.cursor(), Some(preview));
        assert_eq!(footer(&pending), "");
        assert_eq!(editor.mode(), rv_engine::Mode::Insert);
        assert_eq!(editor.cursor(), logical);
        assert_eq!(editor.buffer().text(), text);
        assert_eq!(editor.buffer().version(), version);
        editor.handle(Event::Key(Key::Char('z')));
        assert!(!editor.insert_escape_preview());
        assert_eq!(footer(&draw(&mut renderer, &mut editor)), "-- INSERT --");
    }
    let mut editor = Editor::with_text("abc".into());
    let mut renderer = Renderer::default();
    let recording = keys(&mut renderer, &mut editor, "qaA");
    assert_eq!(footer(&recording), "-- INSERT --recording @a");
    editor.set_insert_escape_preview(true);
    assert_eq!(footer(&draw(&mut renderer, &mut editor)), "recording @a");
}
