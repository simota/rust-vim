use rv_engine::{Editor, Event, Key, MappingMode, RegisterName};
fn input(e: &mut Editor, text: &str) {
    for c in text.chars() {
        e.handle(Event::Key(match c {
            '\r' => Key::Enter,
            '\x1b' => Key::Escape,
            c => Key::Char(c),
        }));
    }
}
fn mapping(e: &mut Editor, mode: MappingMode, lhs: &str, rhs: &str) {
    e.set_mapping(
        &[mode],
        lhs.chars().map(Key::Char).collect(),
        rhs.chars().map(Key::Char).collect(),
        true,
    )
    .unwrap();
}
#[test]
fn a_generated_insert_prefix_records_escape_then_ctrl_c_on_os_interrupt() {
    let mut e = Editor::with_text("abcdef\nnext".into());
    mapping(&mut e, MappingMode::Insert, "Q", "Z");
    mapping(&mut e, MappingMode::Insert, "ZX", "M");
    input(&mut e, "qa3iAQ");
    assert_eq!(e.buffer().text(), "Aabcdef\nnext");
    assert!(e.input_buffer_needs_key());
    assert!(e.queued_keys().next().is_some());
    e.handle(Event::Interrupt);
    input(&mut e, "q");
    assert_eq!(e.buffer().text(), "Aabcdef\nnext");
    assert_eq!(
        e.register(RegisterName::new('a').unwrap())
            .unwrap()
            .text
            .as_str(),
        "3iAQ\x1b\x03"
    );
}
#[test]
fn os_interrupt_does_not_add_a_generated_ex_draft_to_typed_history() {
    let mut e = Editor::default();
    input(&mut e, ":seed\r");
    mapping(&mut e, MappingMode::Command, "Q", "Z");
    mapping(&mut e, MappingMode::Command, "ZX", "M");
    mapping(&mut e, MappingMode::Normal, "W", ":set reQ");
    input(&mut e, "W");
    assert_eq!(e.command_line(), Some("set re"));
    assert!(e.input_buffer_needs_key());
    e.handle(Event::Interrupt);
    input(&mut e, ":\x10");
    assert_eq!(e.command_line(), Some("seed"));
}

#[test]
fn a_generated_command_prefix_records_escape_then_the_normal_flush_interrupt() {
    let mut e = Editor::with_text("abc".into());
    mapping(&mut e, MappingMode::Command, "Q", "Z");
    mapping(&mut e, MappingMode::Command, "ZX", "M");
    input(&mut e, "qa:set reQ");
    e.handle(Event::Interrupt);
    input(&mut e, "q");
    assert_eq!(
        e.register(RegisterName::new('a').unwrap())
            .unwrap()
            .text
            .as_str(),
        ":set reQ\x1b\x03"
    );
}
