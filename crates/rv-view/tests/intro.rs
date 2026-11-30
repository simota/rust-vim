use rv_engine::{Editor, Event, Key, OptionValue};
use rv_view::{Frame, Renderer};

fn startup_editor() -> Editor {
    let mut editor = Editor::with_text(String::new());
    editor.handle(Event::Resize { cols: 80, rows: 24 });
    editor.show_intro();
    editor
}

fn rows(renderer: &mut Renderer, editor: &mut Editor) -> Vec<String> {
    renderer.prepare(editor);
    let mut frame = Frame::new(0, 0);
    renderer.render(editor, &mut frame);
    let (cols, rows) = frame.dimensions();
    (0..rows)
        .map(|row| {
            (0..cols)
                .map(|col| frame.cell(col, row).unwrap().text.clone())
                .collect::<String>()
                .trim_end()
                .to_owned()
        })
        .collect()
}

#[test]
fn intro_is_centered_in_the_startup_body() {
    let mut editor = startup_editor();
    let screen = rows(&mut Renderer::default(), &mut editor);
    assert_eq!(screen[8], format!("~{}rust-vim", " ".repeat(35)));
    assert!(screen[13].ends_with("type  :q<Enter>  to exit"));
    assert_eq!(screen[7], "~");
}

#[test]
fn intro_stays_dismissed_after_the_first_edit_is_undone() {
    let mut editor = startup_editor();
    let mut renderer = Renderer::default();
    for key in [Key::Char('i'), Key::Char('x'), Key::Escape, Key::Char('u')] {
        editor.handle(Event::Key(key));
        rows(&mut renderer, &mut editor);
    }
    assert!(
        rows(&mut renderer, &mut editor)
            .iter()
            .all(|row| !row.contains("rust-vim"))
    );
}

#[test]
fn intro_flag_in_shortmess_suppresses_the_intro() {
    let mut editor = startup_editor();
    editor
        .set_option("shortmess", OptionValue::Str("filnxtToOSI".into()))
        .unwrap();
    assert!(!editor.intro_visible());
}

#[test]
fn editors_without_startup_intro_render_no_banner() {
    let mut editor = Editor::with_text(String::new());
    editor.handle(Event::Resize { cols: 80, rows: 24 });
    assert!(
        rows(&mut Renderer::default(), &mut editor)
            .iter()
            .all(|row| !row.contains("rust-vim"))
    );
}
