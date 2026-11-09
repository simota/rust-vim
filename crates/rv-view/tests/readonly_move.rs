use rv_engine::{Editor, Effect, Event, Key, LineTransfer, OptionValue};
use rv_view::{Frame, Renderer};
fn editor() -> Editor {
    let mut e = Editor::with_text("abcdef\nnext\nlast".into());
    e.set_option("ro", OptionValue::Bool(true)).unwrap();
    e.transfer_lines(LineTransfer::Move, 0..1, 3).unwrap();
    let Effect::WarnReadonly { request } = e.take_readonly_warning_effect("").unwrap() else {
        panic!("warning")
    };
    e.handle(Event::ReadonlyWarningDone {
        request,
        interrupted: true,
    });
    e
}
fn frame(e: &mut Editor) -> Frame {
    let mut r = Renderer::default();
    r.prepare(e);
    let mut f = Frame::new(80, 24);
    r.render(e, &mut f);
    f
}
fn row(f: &Frame, line: u16) -> String {
    (0..80)
        .map(|col| f.cell(col, line).unwrap().text.as_str())
        .collect::<String>()
        .trim_end()
        .into()
}
#[test]
fn an_unreported_move_keeps_the_old_rows_while_the_cursor_moves_over_them() {
    let mut e = editor();
    assert_eq!(e.buffer().text(), "abcdef\nnext\nlast\nabcdef");
    assert_eq!(row(&frame(&mut e), 3), "~");
    e.handle(Event::Key(Key::Char('l')));
    let f = frame(&mut e);
    assert_eq!(row(&f, 3), "~");
    assert_eq!(f.cursor(), Some((1, 0)));
    e.handle(Event::Key(Key::Char('G')));
    let f = frame(&mut e);
    assert_eq!(row(&f, 3), "~");
    assert_eq!(f.cursor(), Some((0, 3)));
    e.handle(Event::Key(Key::Char('\x0c')));
    let f = frame(&mut e);
    assert_eq!(row(&f, 3), "abcdef");
    assert_eq!(row(&f, 23), "");
}
#[test]
fn editing_after_an_unreported_move_redraws_the_copied_line() {
    let mut e = editor();
    e.handle(Event::Key(Key::Char('x')));
    let f = frame(&mut e);
    assert_eq!(row(&f, 0), "bcdef");
    assert_eq!(row(&f, 3), "abcdef");
}

#[test]
fn printed_copy_after_a_readonly_warning_keeps_the_background_until_acknowledgement() {
    for interrupted in [false, true] {
        let mut e = Editor::with_text("abcdef\nnext\nlast".into());
        e.set_option("ro", OptionValue::Bool(true)).unwrap();
        e.transfer_lines(LineTransfer::Copy, 0..1, 3).unwrap();
        assert!(e.defer_readonly_line_print(true, false));
        let Effect::WarnReadonly { request } = e.take_readonly_warning_effect("").unwrap() else {
            panic!("warning")
        };
        e.handle(Event::ReadonlyWarningDone {
            request,
            interrupted,
        });
        let f = frame(&mut e);
        assert_eq!(row(&f, 0), "last");
        assert_eq!(row(&f, 21), rv_engine::READONLY_WARNING);
        assert_eq!(row(&f, 22), if interrupted { "  4" } else { "  4 abcdef" });
        assert_eq!(
            row(&f, 23),
            if interrupted {
                "Interrupt: Press ENTER or type command to continue"
            } else {
                "Press ENTER or type command to continue"
            }
        );
        e.handle(Event::Key(Key::Enter));
        let f = frame(&mut e);
        assert_eq!(row(&f, 3), "abcdef");
        assert_eq!(row(&f, 23), "");
    }
}
