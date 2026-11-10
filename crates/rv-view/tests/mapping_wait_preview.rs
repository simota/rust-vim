use rv_engine::{Editor, Event, Key, MappingMode};
use rv_view::{Frame, Renderer};
fn input(e: &mut Editor, text: &str) {
    for c in text.chars() {
        e.handle(Event::Key(Key::Char(c)));
    }
}
fn waiting(mode: MappingMode, prefix: &str, pending: &str) -> Editor {
    let mut e = Editor::with_text("abc".into());
    e.set_mapping(
        &[mode],
        vec![Key::Char('Q')],
        pending.chars().map(Key::Char).collect(),
        true,
    )
    .unwrap();
    e.set_mapping(
        &[mode],
        format!("{pending}X").chars().map(Key::Char).collect(),
        vec![Key::Char('M')],
        true,
    )
    .unwrap();
    input(&mut e, prefix);
    assert!(e.input_buffer_needs_key());
    e
}
#[test]
fn insert_signal_preview_overwrites_one_cell_without_changing_text_or_cursor() {
    let mut e = waiting(MappingMode::Insert, "iAQ", "Z");
    let mut r = Renderer::default();
    let mut f = Frame::new(80, 24);
    r.prepare_interactive(&mut e);
    r.render(&e, &mut f);
    let cursor = f.cursor();
    let version = e.buffer().version();
    assert_eq!(f.cell(1, 0).unwrap().text, "a");
    assert!(e.set_mapping_wait_preview(true));
    r.render(&e, &mut f);
    assert_eq!(f.cell(1, 0).unwrap().text, "Z");
    assert_eq!(f.cursor(), cursor);
    assert_eq!(e.buffer().text(), "Aabc");
    assert_eq!(e.buffer().version(), version);
    assert!(!e.set_mapping_wait_preview(true));
    e.handle(Event::Interrupt);
    r.render(&e, &mut f);
    assert_eq!(f.cell(1, 0).unwrap().text, "a");
    assert_eq!(e.buffer().text(), "Aabc");
}
#[test]
fn command_preview_occupies_the_cursor_cell_until_the_read_is_interrupted() {
    let mut e = waiting(MappingMode::Command, ":set reQ", "Z");
    let mut r = Renderer::default();
    let mut f = Frame::new(80, 24);
    r.render(&e, &mut f);
    let cursor = f.cursor().unwrap();
    assert_eq!(cursor, (7, 23));
    e.set_mapping_wait_preview(true);
    r.render(&e, &mut f);
    assert_eq!(f.cell(7, 23).unwrap().text, "Z");
    assert_eq!(f.cursor(), Some(cursor));
    assert_eq!(e.command_line(), Some("set re"));
    e.handle(Event::Interrupt);
    r.render(&e, &mut f);
    assert_eq!(f.cell(7, 23).unwrap().text, " ");
    assert!(e.command_line().is_none());
}
#[test]
fn a_non_ascii_mapping_tail_does_not_preview_an_incomplete_utf8_byte() {
    let mut e = waiting(MappingMode::Insert, "iAQ", "é");
    e.set_mapping_wait_preview(true);
    assert_eq!(e.mapping_wait_preview(), None);
}
