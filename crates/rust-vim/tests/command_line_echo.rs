use rv_engine::{Editor, Effect, Event, Key};
use rv_view::{Frame, Renderer};
use std::rc::Rc;

fn input(editor: &mut Editor, text: &str) {
    for c in text.chars() {
        let mut effects = editor.handle(Event::Key(match c {
            '\r' => Key::Enter,
            '\x1b' => Key::Escape,
            '\x7f' => Key::Backspace,
            c => Key::Char(c),
        }));
        while effects.contains(&Effect::ContinueInput) {
            effects = editor.handle(Event::ContinueInput);
        }
        assert!(
            !effects
                .iter()
                .any(|effect| matches!(effect, Effect::LoadFile { .. } | Effect::SaveFile { .. }))
        );
    }
}
fn frame(editor: &mut Editor) -> Frame {
    let mut renderer = Renderer::default();
    renderer.prepare(editor);
    let mut frame = Frame::new(80, 24);
    renderer.render(editor, &mut frame);
    frame
}
fn footer(frame: &Frame) -> String {
    (0..80)
        .map(|col| frame.cell(col, 23).unwrap().text.as_str())
        .collect::<String>()
        .trim_end()
        .to_owned()
}
fn editor() -> Editor {
    Editor::with_text("abcdef".into()).with_ex_handler(Rc::new(rv_ex::Executor))
}
#[test]
fn completed_ex_echo_survives_normal_escape_motion_and_edit_until_redraw() {
    let mut editor = editor();
    input(&mut editor, ":set tm=80\r");
    assert_eq!(editor.command_line(), None);
    for (keys, cursor) in [("", (0, 0)), ("\x1b", (0, 0)), ("l", (1, 0)), ("x", (1, 0))] {
        input(&mut editor, keys);
        let frame = frame(&mut editor);
        assert_eq!(footer(&frame), ":set tm=80", "{keys:?}");
        assert_eq!(frame.cursor(), Some(cursor), "{keys:?}");
    }
    input(&mut editor, "\x0c");
    assert_eq!(footer(&frame(&mut editor)), "");
}
#[test]
fn a_silent_prompt_overwrites_only_typed_cells_of_the_completed_ex_echo() {
    let mut editor = editor();
    input(&mut editor, ":nmap <silent> Q :SILENT\r");
    assert_eq!(footer(&frame(&mut editor)), ":nmap <silent> Q :SILENT");
    input(&mut editor, "lQ");
    let current = frame(&mut editor);
    assert_eq!(editor.command_line(), Some("SILENT"));
    assert_eq!(footer(&current), ":nmap <silent> Q :SILENT");
    assert_eq!(current.cursor(), Some((1, 0)));
    input(&mut editor, "X");
    let current = frame(&mut editor);
    assert_eq!(footer(&current), ":nmap Xsilent> Q :SILENT");
    assert_eq!(current.cursor(), Some((7, 23)));
    input(&mut editor, "\x1b");
    assert_eq!(editor.command_line(), None);
    assert_eq!(footer(&frame(&mut editor)), "");
}
#[test]
fn an_empty_ex_line_is_displayed_after_enter_but_a_cancelled_line_is_cleared() {
    let mut editor = editor();
    input(&mut editor, ":\r");
    assert_eq!(footer(&frame(&mut editor)), ":");
    input(&mut editor, ":set tm=8\x1b");
    assert_eq!(footer(&frame(&mut editor)), "");
    assert_eq!(editor.command_line(), None);
}

#[test]
fn recording_stop_clears_the_prior_completed_ex_echo() {
    let mut editor = editor();
    input(&mut editor, ":set tm=80\rqa");
    assert_eq!(footer(&frame(&mut editor)), "recording @a");
    input(&mut editor, "q");
    let current = frame(&mut editor);
    assert_eq!(footer(&current), "");
    assert_eq!(current.cursor(), Some((0, 0)));
    input(&mut editor, "l");
    let current = frame(&mut editor);
    assert_eq!(footer(&current), "");
    assert_eq!(current.cursor(), Some((1, 0)));
}
