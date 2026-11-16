use rv_core::{ByteText, Pos};
use rv_engine::{Editor, RegisterName};
use std::rc::Rc;
struct Case {
    name: &'static str,
    command: &'static [u8],
    expected: &'static [u8],
    register: &'static [u8],
    cursor: (usize, usize),
}
include!("fixtures/native_replacements.rs");
#[test]
fn ex_preserves_native_replacement_bytes_history_cursor_and_search_register() {
    assert_eq!(CASES.len(), 252);
    for case in CASES {
        let mut editor = Editor::with_text("x y".into()).with_ex_handler(Rc::new(rv_ex::Executor));
        editor.execute_ex_text(&ByteText::from_bytes(case.command));
        assert_eq!(
            editor.buffer().snapshot().byte_text().to_bytes(),
            case.expected,
            "{} buffer: {:?}",
            case.name,
            editor.message()
        );
        let (line, byte) = editor.cursor();
        let column = editor
            .buffer()
            .native_byte_column(Pos { line, byte })
            .unwrap();
        assert_eq!((line + 1, column + 1), case.cursor, "{} cursor", case.name);
        assert_eq!(
            editor
                .register(RegisterName::new('/').unwrap())
                .unwrap()
                .text
                .to_bytes(),
            case.register,
            "{} register",
            case.name
        );
    }
}
