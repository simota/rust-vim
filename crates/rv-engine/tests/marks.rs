use rv_core::Pos;
use rv_engine::{Editor, Event, Key};

#[test]
fn open_line_distinguishes_before_and_after_an_empty_line() {
    for (entry, expected_line) in [('o', 0), ('O', 1)] {
        let mut editor = Editor::with_text(String::new());
        editor.set_mark('a', Pos::default());
        editor.handle(Event::Key(Key::Char(entry)));
        assert_eq!(
            editor.buffer().mark('a'),
            Some(Pos {
                line: expected_line,
                byte: 0
            })
        );
    }
}
