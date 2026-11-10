use rv_core::{FileMeta, FileOptions, Loaded};
use rv_engine::{Editor, Effect, Event, ExHandler, FileCommand, Key};
use rv_view::{Frame, Renderer};
use std::rc::Rc;
struct Commands;
impl ExHandler for Commands {
    fn execute(&self, e: &mut Editor, command: &str) -> Result<Vec<Effect>, String> {
        match command {
            "g/^a/read" => e.execute_global(0..e.buffer().line_count(), "^a", false, false, "read"),
            "read" => e.execute_file_command(FileCommand::Read {
                path: Some("other".into()),
                after: 1,
            }),
            _ => panic!("{command}"),
        }
    }
}
fn loaded(text: &str) -> Loaded {
    Loaded {
        readonly: true,
        text: text.into(),
        options: FileOptions::default(),
        meta: Some(FileMeta {
            modified: None,
            len: text.len() as u64 + 1,
        }),
        recovery: None,
        roundtrip_warning: false,
    }
}
fn draw(r: &mut Renderer, e: &mut Editor) -> Frame {
    r.prepare_interactive(e);
    let mut f = Frame::new(80, 24);
    r.render(e, &mut f);
    f
}
fn rows(f: &Frame) -> Vec<String> {
    (0..5)
        .map(|r| {
            (0..80)
                .map(|c| f.cell(c, r).unwrap().text.as_str())
                .collect::<String>()
                .trim_end()
                .into()
        })
        .collect()
}
fn acknowledge_read(original: &str) -> (Editor, Renderer) {
    let mut e = Editor::default().with_ex_handler(Rc::new(Commands));
    e.handle(Event::Resize { cols: 80, rows: 24 });
    let effects = e.open_file("source".into());
    let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!("{effects:?}")
    };
    e.handle(Event::FileLoaded {
        request: *request,
        result: Ok(loaded(original)),
    });
    let mut r = Renderer::default();
    draw(&mut r, &mut e);
    for key in ":g/^a/read".chars() {
        e.handle(Event::Key(Key::Char(key)));
        draw(&mut r, &mut e);
    }
    let mut effects = e.handle(Event::Key(Key::Enter));
    let request = loop {
        if let Some(id) = effects.iter().find_map(|effect| {
            if let Effect::WarnReadonly { request } = effect {
                Some(*request)
            } else {
                None
            }
        }) {
            break id;
        }
        assert!(effects.contains(&Effect::ContinueInput));
        effects = e.handle(Event::ContinueInput);
    };
    draw(&mut r, &mut e);
    let effects = e.handle(Event::ReadonlyWarningDone {
        request,
        interrupted: false,
    });
    let request = effects
        .iter()
        .find_map(|effect| {
            if let Effect::LoadFile { request, .. } = effect {
                Some(*request)
            } else {
                None
            }
        })
        .unwrap();
    e.handle(Event::FileLoaded {
        request,
        result: Ok(loaded("added")),
    });
    draw(&mut r, &mut e);
    e.handle(Event::Key(Key::Enter));
    (e, r)
}

#[test]
fn acknowledged_read_preserves_unpainted_rows_until_their_invalidation() {
    let (mut e, mut r) = acknowledge_read("abcdef\nnext\nlast");
    let f = draw(&mut r, &mut e);
    assert_eq!(rows(&f), ["abcdef", "added", "last", "~", "~"]);
    assert_eq!(e.buffer().text(), "abcdef\nadded\nnext\nlast");
    for key in ['g', 'g', 'x', 'u'] {
        e.handle(Event::Key(Key::Char(key)));
        draw(&mut r, &mut e);
    }
    assert_eq!(
        rows(&draw(&mut r, &mut e)),
        ["abcdef", "added", "last", "~", "~"]
    );
    e.handle(Event::Key(Key::Char('\x0c')));
    assert_eq!(
        rows(&draw(&mut r, &mut e)),
        ["abcdef", "added", "next", "last", "~"]
    );
}

#[test]
fn approximate_bottom_preserves_viewport_and_allows_cursor_in_the_footer() {
    let original = std::iter::once("abcdef".to_owned())
        .chain((1..30).map(|i| format!("L{i:02}")))
        .collect::<Vec<_>>()
        .join("\n");
    let (mut e, mut r) = acknowledge_read(&original);
    let acknowledged = draw(&mut r, &mut e);
    assert_eq!(
        rows(&acknowledged),
        ["abcdef", "added", "L02", "L03", "L04"]
    );
    for key in "21j".chars() {
        e.handle(Event::Key(Key::Char(key)));
        draw(&mut r, &mut e);
    }
    assert_eq!(draw(&mut r, &mut e).cursor(), Some((0, 22)));
    e.handle(Event::Key(Key::Char('j')));
    let f = draw(&mut r, &mut e);
    assert_eq!(f.cursor(), Some((0, 23)));
    assert_eq!(e.presentation_viewport(), (0, 0));
    assert_eq!(rows(&f), rows(&acknowledged));
    e.handle(Event::Key(Key::Char('k')));
    assert_eq!(draw(&mut r, &mut e).cursor(), Some((0, 22)));
    e.handle(Event::Key(Key::Char('\x0c')));
    assert_eq!(
        rows(&draw(&mut r, &mut e)),
        ["abcdef", "added", "L01", "L02", "L03"]
    );
}

#[test]
fn resize_invalidates_reused_cells_even_when_dimensions_stay_the_same() {
    let (mut e, mut r) = acknowledge_read("abcdef\nnext\nlast");
    assert_eq!(
        rows(&draw(&mut r, &mut e)),
        ["abcdef", "added", "last", "~", "~"]
    );
    e.handle(Event::Resize { cols: 80, rows: 24 });
    assert_eq!(
        rows(&draw(&mut r, &mut e)),
        ["abcdef", "added", "next", "last", "~"]
    );
}

#[test]
fn zero_width_during_history_does_not_measure_lines() {
    let (mut e, mut r) = acknowledge_read("abcdef\nnext\nlast");
    draw(&mut r, &mut e);
    for key in ":g/^a/read".chars() {
        e.handle(Event::Key(Key::Char(key)));
    }
    let effects = e.handle(Event::Key(Key::Enter));
    let request = effects
        .iter()
        .find_map(|effect| match effect {
            Effect::LoadFile { request, .. } => Some(*request),
            _ => None,
        })
        .unwrap();
    e.handle(Event::FileLoaded {
        request,
        result: Ok(loaded("added")),
    });
    e.handle(Event::Resize { cols: 0, rows: 24 });
    r.prepare_interactive(&mut e);
    let mut f = Frame::new(0, 24);
    r.render(&e, &mut f);
    e.handle(Event::Key(Key::Enter));
    r.prepare_interactive(&mut e);
    r.render(&e, &mut f);
    assert_eq!(f.dimensions(), (0, 24));
}
