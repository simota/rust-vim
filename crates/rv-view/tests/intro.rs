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
    let title = screen
        .iter()
        .find(|line| line.contains("rust-vim  "))
        .unwrap();
    let title_column = title.find("rust-vim").unwrap();
    assert!((80 - title.len()).abs_diff(title_column) <= 1);
    assert!(screen.iter().any(|line| line.ends_with("rust-vim --guide")));
    assert!(screen.iter().any(|line| line.contains("Vim-compatible")));
}

#[test]
fn compact_intro_keeps_actions_aligned_and_editor_edges_clear_on_resize() {
    let mut editor = startup_editor();
    let mut renderer = Renderer::default();
    for (cols, height) in [(80, 24), (32, 10), (30, 8), (46, 14)] {
        editor.handle(Event::Resize { cols, rows: height });
        let screen = rows(&mut renderer, &mut editor);
        let keys = [
            ":e file<Enter>",
            "i",
            "<Esc>",
            "/text<Enter>",
            ":w file<Enter>",
            ":q<Enter>",
        ];
        let first = screen
            .iter()
            .position(|line| line.ends_with(keys[0]))
            .unwrap();
        let column = screen[first].find(keys[0]).unwrap();
        for (offset, key) in keys.iter().enumerate() {
            let line = &screen[first + offset];
            assert!(line.starts_with('~'));
            assert_eq!(&line[column..], *key);
        }
        assert!(screen[0].is_empty());
        assert!(screen.last().unwrap().is_empty());
    }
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

#[test]
fn guided_status_follows_real_edits_escape_preview_and_undo() {
    let mut editor = startup_editor();
    editor.enable_guide();
    let mut renderer = Renderer::default();
    let mut status = |editor: &mut Editor| rows(&mut renderer, editor)[22].clone();
    assert!(status(&mut editor).contains("i insert"));
    editor.handle(Event::Key(Key::Char('i')));
    editor.handle(Event::Key(Key::Char('界')));
    let line = status(&mut editor);
    assert!(line.contains("INSERT") && line.contains("Unsaved"));
    editor.set_insert_escape_preview(true);
    assert!(status(&mut editor).contains(":w file save"));
    editor.set_insert_escape_preview(false);
    assert!(status(&mut editor).contains("INSERT"));
    editor.handle(Event::Key(Key::Escape));
    assert!(status(&mut editor).contains("Unsaved"));
    editor.handle(Event::Key(Key::Char('u')));
    assert!(!status(&mut editor).contains("Unsaved"));
    editor.handle(Event::Key(Key::Char('/')));
    assert!(status(&mut editor).contains("Esc cancel"));
    editor.handle(Event::Key(Key::Escape));
    assert!(status(&mut editor).contains("NORMAL"));
}

#[test]
fn guided_status_keeps_both_flags_on_resize_and_leaves_the_command_row_free() {
    let mut editor = startup_editor();
    editor.enable_guide();
    for key in [Key::Char('i'), Key::Char('x'), Key::Escape] {
        editor.handle(Event::Key(key));
    }
    editor
        .set_option("readonly", OptionValue::Bool(true))
        .unwrap();
    let mut renderer = Renderer::default();
    for cols in 12..=85 {
        editor.handle(Event::Resize { cols, rows: 10 });
        let screen = rows(&mut renderer, &mut editor);
        let status = &screen[8];
        assert!(
            status.contains("[RO]") && (status.contains("[+]") || status.contains("Unsaved")),
            "{cols}: {status}"
        );
        assert!(screen[9].is_empty());
    }
}

#[test]
fn guided_completion_marks_the_selected_word_and_restores_the_prefix() {
    let mut editor = Editor::with_text("alpha alps\n".into());
    editor.enable_guide();
    editor.handle(Event::Resize { cols: 80, rows: 12 });
    let mut renderer = Renderer::default();
    for c in "oal\x0e".chars() {
        editor.handle(Event::Key(Key::Char(c)));
    }
    let screen = rows(&mut renderer, &mut editor);
    assert!(screen.iter().any(|line| line.starts_with(">alpha")));
    assert!(screen[10].contains("Ctrl-E cancel"));
    editor.handle(Event::Key(Key::Char('\x0e')));
    assert!(
        rows(&mut renderer, &mut editor)
            .iter()
            .any(|line| line.starts_with(">alps"))
    );
    editor.handle(Event::Key(Key::Char('\x05')));
    let screen = rows(&mut renderer, &mut editor);
    assert_eq!(screen[1], "al");
    assert!(screen[10].contains("INSERT"));
}
