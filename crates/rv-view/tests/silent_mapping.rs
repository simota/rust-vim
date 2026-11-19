use rv_engine::{Editor, Effect, Event, Key, MappingMode, MappingOptions};
use rv_view::{Frame, Renderer};

fn input(editor: &mut Editor, key: Key) {
    let mut effects = editor.handle(Event::Key(key));
    while effects.contains(&Effect::ContinueInput) {
        effects = editor.handle(Event::ContinueInput);
    }
}
fn screen(editor: &mut Editor) -> Frame {
    let mut frame = Frame::new(80, 24);
    let mut renderer = Renderer::default();
    renderer.prepare(editor);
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
#[test]
fn silent_command_echo_preserves_native_partial_writes_and_cursor_positions() {
    let mut editor = Editor::with_text("abcdef".into());
    let silent = MappingOptions {
        silent: true,
        ..MappingOptions::default()
    };
    editor
        .set_mapping_with_options(
            &[MappingMode::Normal],
            vec![Key::Char('Q')],
            ":SILENT".chars().map(Key::Char).collect(),
            silent,
        )
        .unwrap();
    editor
        .set_mapping_with_options(
            &[MappingMode::Command],
            vec![Key::Char('R')],
            vec![Key::Backspace; 2],
            silent,
        )
        .unwrap();
    input(&mut editor, Key::Char('Q'));
    let frame = screen(&mut editor);
    assert_eq!(footer(&frame), "");
    assert_eq!(frame.cursor(), Some((0, 0)));
    input(&mut editor, Key::Char('X'));
    let frame = screen(&mut editor);
    assert_eq!(editor.command_line(), Some("SILENTX"));
    assert_eq!(footer(&frame), "      X");
    assert_eq!(frame.cursor(), Some((7, 23)));
    input(&mut editor, Key::Backspace);
    let frame = screen(&mut editor);
    assert_eq!(footer(&frame), ":SILENT");
    assert_eq!(frame.cursor(), Some((7, 23)));
    input(&mut editor, Key::Char('Y'));
    input(&mut editor, Key::Char('R'));
    let frame = screen(&mut editor);
    assert_eq!(editor.command_line(), Some("SILEN"));
    assert_eq!(footer(&frame), ":SILENTY");
    assert_eq!(frame.cursor(), Some((8, 23)));
    input(&mut editor, Key::Char('Z'));
    let frame = screen(&mut editor);
    assert_eq!(editor.command_line(), Some("SILENZ"));
    assert_eq!(footer(&frame), ":SILENTYZ");
    assert_eq!(frame.cursor(), Some((9, 23)));
}

#[test]
fn silent_macro_expansion_inherits_a_silent_tail_but_not_an_empty_tail() {
    for tail in [false, true] {
        let mut editor = Editor::with_text("abcdef".into());
        editor.set_register(
            rv_engine::RegisterName::new('a').unwrap(),
            rv_engine::Register {
                text: ":SILENT".into(),
                kind: rv_engine::RegisterKind::Charwise,
            },
        );
        let rhs = if tail { "@aX" } else { "@a" };
        editor
            .set_mapping_with_options(
                &[MappingMode::Normal],
                vec![Key::Char('Q')],
                rhs.chars().map(Key::Char).collect(),
                MappingOptions {
                    silent: true,
                    ..MappingOptions::default()
                },
            )
            .unwrap();
        input(&mut editor, Key::Char('Q'));
        let frame = screen(&mut editor);
        assert_eq!(
            footer(&frame),
            if tail { "" } else { ":SILENT" },
            "tail={tail}"
        );
    }
}

#[test]
fn silent_c1_prefix_uses_native_translated_cells_and_preserves_the_logical_char() {
    let mut editor = Editor::with_text("abcdef".into());
    editor
        .set_mapping_with_options(
            &[MappingMode::Normal],
            vec![Key::Char('Q')],
            vec![Key::Char(':'), Key::Char('\u{80}')],
            MappingOptions {
                silent: true,
                ..MappingOptions::default()
            },
        )
        .unwrap();
    input(&mut editor, Key::Char('Q'));
    input(&mut editor, Key::Char('X'));
    let frame = screen(&mut editor);
    assert_eq!(editor.command_line(), Some("\u{80}X"));
    assert_eq!(footer(&frame), "    X");
    assert_eq!(frame.cursor(), Some((5, 23)));
    input(&mut editor, Key::Backspace);
    let frame = screen(&mut editor);
    assert_eq!(footer(&frame), ":<80>");
    assert_eq!(frame.cursor(), Some((5, 23)));
}

#[test]
fn resize_clears_silent_echo_cells_but_keeps_the_saved_append_position() {
    let mut editor = Editor::with_text("abcdef".into());
    editor
        .set_mapping_with_options(
            &[MappingMode::Command],
            vec![Key::Char('R')],
            vec![Key::Backspace; 2],
            MappingOptions {
                silent: true,
                ..MappingOptions::default()
            },
        )
        .unwrap();
    for c in ":SILENTYR".chars() {
        input(&mut editor, Key::Char(c));
    }
    assert_eq!(footer(&screen(&mut editor)), ":SILENTY");
    assert_eq!(editor.command_line(), Some("SILEN"));
    editor.handle(Event::Resize { cols: 80, rows: 24 });
    let frame = screen(&mut editor);
    assert_eq!(footer(&frame), "");
    assert_eq!(frame.cursor(), Some((79, 22)));
    assert!(frame.cursor_pending_wrap());
    input(&mut editor, Key::Char('Z'));
    let frame = screen(&mut editor);
    assert_eq!(footer(&frame), "        Z");
    assert_eq!(frame.cursor(), Some((9, 23)));
    assert!(!frame.cursor_pending_wrap());
    assert_eq!(editor.command_line(), Some("SILENZ"));
}
