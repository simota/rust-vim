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

#[test]
fn modified_special_key_names_reach_mapping_dispatch_in_both_directions() {
    for name in ["F1", "F37", "S-Home", "C-Left", "M-Up", "S-F1", "xHome"] {
        let mut e = Editor::with_text("abc".into()).with_ex_handler(Rc::new(rv_ex::Executor));
        e.execute_ex(&format!("nnoremap <{name}> iX<Esc>"));
        assert_eq!(e.message(), None, "{name}");
        e.execute_ex(&format!("nmap Q <{name}>"));
        assert_eq!(e.message(), None, "{name}");
        e.handle(Event::Key(Key::Char('Q')));
        assert_eq!(e.buffer().text(), "Xabc", "{name}");
    }
}

#[test]
fn special_names_are_canonical_in_mapping_reports_and_raw_codes_load_conditionally() {
    let mut e = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    e.execute_ex("nmap <xHome> x");
    e.execute_ex("nmap <Home>");
    assert!(e.message().unwrap().contains("<Home>"));
    e.execute_ex("nmap <S-Home> x");
    e.execute_ex("nmap <S-Home>");
    assert!(e.message().unwrap().contains("<S-Home>"));
    e.execute_ex("set t_zz=CODE");
    e.execute_ex("nnoremap <M-t_zz> iZ<Esc>");
    e.handle(Event::Key(Key::from_terminal_code(*b"zz", 8)));
    assert_eq!(e.buffer().text(), "Z");
}
