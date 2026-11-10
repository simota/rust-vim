use rust_vim::config::Startup;
use rv_engine::{Editor, Event, OptionValue};
use std::rc::Rc;
#[test]
fn os_interrupt_cancels_remaining_configuration_lines() {
    let mut editor = Editor::with_text("abcdef".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    let mut startup = Startup::new(
        "init.vim".into(),
        rust_vim::config::parse_config(b"normal! x\nset ic\n"),
        None,
    );
    startup.poll(&mut editor);
    startup.handle(&mut editor, Event::Interrupt);
    assert_eq!(editor.option("ic"), Some(&OptionValue::Bool(false)));
    assert!(startup.is_complete());
}
