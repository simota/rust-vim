use rv_engine::{CommandLineCompletion, Editor, Effect, Event, ExHandler, Key};
use rv_view::{Frame, Renderer};
use std::rc::Rc;
struct Handler;
impl ExHandler for Handler {
    fn execute(&self, _: &mut Editor, _: &str) -> Result<Vec<Effect>, String> {
        Ok(Vec::new())
    }
    fn complete_command_line(&self, _: &Editor, _: &str) -> CommandLineCompletion {
        CommandLineCompletion::LiteralWithDiagnostic(
            "E944: Reverse range in character class".into(),
        )
    }
}
fn row(frame: &Frame, y: u16) -> String {
    (0..80)
        .map(|x| frame.cell(x, y).unwrap().text.as_str())
        .collect::<String>()
        .trim_end()
        .to_owned()
}
#[test]
fn completion_diagnostic_scrolls_and_survives_escape_redraw_without_an_acknowledgement() {
    let mut editor =
        Editor::with_text("alpha\nnext\nlast\n".into()).with_ex_handler(Rc::new(Handler));
    let mut renderer = Renderer::default();
    let mut frame = Frame::new(80, 24);
    renderer.prepare_interactive(&mut editor);
    renderer.render(&editor, &mut frame);
    for c in ":nmap [z-a]\t".chars() {
        editor.handle(Event::Key(Key::Char(c)));
    }
    renderer.prepare_interactive(&mut editor);
    renderer.render(&editor, &mut frame);
    assert_eq!(row(&frame, 0), "last");
    assert_eq!(row(&frame, 21), ":nmap [z-a]...");
    assert_eq!(row(&frame, 22), "E944: Reverse range in character class");
    assert_eq!(row(&frame, 23), ":nmap [z-a]^I");
    assert_eq!(frame.cursor(), Some((13, 23)));
    editor.handle(Event::Key(Key::Escape));
    editor.handle(Event::Key(Key::Char('\x0c')));
    renderer.prepare_interactive(&mut editor);
    renderer.render(&editor, &mut frame);
    assert_eq!(row(&frame, 0), "last");
    assert_eq!(row(&frame, 21), ":nmap [z-a]...");
    assert_eq!(row(&frame, 22), "E944: Reverse range in character class");
    assert_eq!(row(&frame, 23), "");
    assert_eq!(frame.cursor(), Some((0, 23)));
    assert!(editor.history_output().is_none());
}

struct FileHandler;
impl ExHandler for FileHandler {
    fn execute(&self, _: &mut Editor, _: &str) -> Result<Vec<Effect>, String> {
        Ok(Vec::new())
    }
    fn complete_command_line(&self, _: &Editor, command: &str) -> CommandLineCompletion {
        CommandLineCompletion::Files {
            start: 2,
            pattern: command[2..].into(),
        }
    }
}
#[test]
fn filename_diagnostics_scroll_once_and_keep_the_candidate_and_escape_redraw() {
    let mut editor =
        Editor::with_text("alpha\nnext\nlast\n".into()).with_ex_handler(Rc::new(FileHandler));
    let mut renderer = Renderer::default();
    let mut frame = Frame::new(80, 24);
    renderer.prepare_interactive(&mut editor);
    renderer.render(&editor, &mut frame);
    for c in ":e al".chars() {
        editor.handle(Event::Key(Key::Char(c)));
    }
    let effects = editor.handle(Event::Key(Key::Char('\t')));
    let [Effect::CompleteFilename { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    let request = *request;
    editor.handle(Event::FilenameCompletionWarned {
        request,
        candidates: vec!["al-dir/".into(), "alpha".into()],
        diagnostics: vec!["E220: Missing }.".to_owned(); 5],
    });
    renderer.prepare_interactive(&mut editor);
    renderer.render(&editor, &mut frame);
    assert_eq!(row(&frame, 0), "~");
    assert_eq!(row(&frame, 17), ":e al...");
    for y in 18..23 {
        assert_eq!(row(&frame, y), "E220: Missing }.");
    }
    assert_eq!(row(&frame, 23), ":e al-dir/");
    assert_eq!(frame.cursor(), Some((10, 23)));
    editor.handle(Event::Key(Key::Escape));
    editor.handle(Event::Key(Key::Char('\x0c')));
    renderer.prepare_interactive(&mut editor);
    renderer.render(&editor, &mut frame);
    assert_eq!(row(&frame, 17), ":e al...");
    for y in 18..23 {
        assert_eq!(row(&frame, y), "E220: Missing }.");
    }
    assert_eq!(row(&frame, 23), "");
    assert_eq!(frame.cursor(), Some((0, 23)));
    assert!(editor.history_output().is_none());
}
