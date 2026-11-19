use rv_engine::{Editor, Effect, Event, RegisterName};
use std::rc::Rc;

fn command(editor: &mut Editor, command: &str) {
    let mut effects = editor.execute_ex(command);
    while effects == [Effect::ContinueInput] {
        effects = editor.handle(Event::ContinueInput);
    }
    assert!(effects.is_empty(), "{effects:?}");
}

#[test]
fn mapping_quotes_a_named_key_as_literal_notation_and_records_it_for_repeat() {
    for name in ["<Up>", "<F2>", "<BS>", "<C-BS>", "<C-Left>", "<S-Tab>"] {
        let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
        command(&mut editor, &format!("inoremap Q <C-V>{name}X<Esc>"));
        command(&mut editor, "normal iQ");
        assert_eq!(editor.buffer().text(), format!("{name}X"));
        assert_eq!(
            editor
                .register(RegisterName::new('.').unwrap())
                .unwrap()
                .text
                .to_bytes(),
            format!("\x16{name}X").as_bytes()
        );
        command(&mut editor, "normal .");
        assert_eq!(editor.buffer().text(), format!("{name}{name}XX"));
        command(&mut editor, "normal! u");
        assert_eq!(editor.buffer().text(), format!("{name}X"));
    }
}
