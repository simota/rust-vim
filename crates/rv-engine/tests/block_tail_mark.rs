use rv_core::Pos;
use rv_engine::{Editor, Event, Key, Register, RegisterKind, RegisterName};
#[test]
fn repeated_block_keeps_the_planned_end_mark_when_last_padding_is_not_written() {
    let mut e = Editor::with_text("end".into());
    e.set_register(
        RegisterName::new('b').unwrap(),
        Register {
            text: "日x\nq".into(),
            kind: RegisterKind::Blockwise { width: 3 },
        },
    );
    for c in "\"b2p".chars() {
        e.handle(Event::Key(Key::Char(c)));
    }
    assert_eq!(e.buffer().text(), "e日x日xnd\n q  q");
    assert_eq!(e.mark('['), Some(Pos { line: 0, byte: 1 }));
    assert_eq!(e.mark(']'), Some(Pos { line: 1, byte: 6 }));
    assert_eq!(e.cursor(), (0, 1));
}
