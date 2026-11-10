use rv_engine::{Editor, Event, Key};
use std::rc::Rc;
#[test]
fn arrow_names_round_trip_in_mapping_definitions_and_execute_as_special_keys() {
    let mut e = Editor::with_text("abcdef".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    for c in ":nnoremap Q iX<Right>Y<Esc>\nQ".chars() {
        e.handle(Event::Key(if c == '\n' {
            Key::Enter
        } else {
            Key::Char(c)
        }));
    }
    assert_eq!(e.buffer().text(), "XaYbcdef");
    for c in ":nmap Q\n".chars() {
        e.handle(Event::Key(if c == '\n' {
            Key::Enter
        } else {
            Key::Char(c)
        }));
    }
    assert!(e.message().unwrap().contains("iX<Right>Y<Esc>"));
}
