use rv_engine::{Editor, Event, Key, OptionValue};
use rv_ex::Executor;
use std::rc::Rc;

fn editor() -> Editor {
    Editor::with_text("abc\n日本語".into()).with_ex_handler(Rc::new(Executor))
}

#[test]
fn forced_ex_redraw_and_ctrl_l_invalidate_the_screen_without_editing_the_buffer() {
    let mut editor = editor();
    editor.handle(Event::Key(Key::Char('j')));
    let before = editor.cursor();
    let generation = editor.screen_redraw_generation();
    editor.execute_ex("redr! | set number");
    assert_eq!(editor.option("number"), Some(&OptionValue::Bool(true)));
    assert_eq!(
        editor.screen_redraw_generation(),
        generation.wrapping_add(1)
    );
    editor.handle(Event::Key(Key::Char('\x0c')));
    assert_eq!(
        editor.screen_redraw_generation(),
        generation.wrapping_add(2)
    );
    assert_eq!(editor.cursor(), before);
    assert_eq!(editor.buffer().version(), 0);
}

#[test]
fn ordinary_redraw_and_invalid_arguments_preserve_the_screen_generation() {
    let mut editor = editor();
    let generation = editor.screen_redraw_generation();
    editor.execute_ex("redraw");
    assert!(editor.presentation_message().is_none());
    editor.execute_ex("2redraw!");
    assert!(editor.presentation_message().unwrap().starts_with("E481:"));
    editor.execute_ex("redraw x");
    assert!(
        editor
            .presentation_message()
            .unwrap()
            .starts_with("E488: Trailing characters: x")
    );
    editor.execute_ex("silent! redraw wrong | set number");
    assert_eq!(editor.option("number"), Some(&OptionValue::Bool(true)));
    assert_eq!(editor.screen_redraw_generation(), generation);
}
