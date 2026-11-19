use rv_engine::{Editor, Event, Key, OptionValue};
use std::os::unix::ffi::OsStrExt;
use std::rc::Rc;

#[test]
fn pastetoggle_stores_and_edits_the_encoded_sequence() {
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    editor.execute_ex("setlocal pt=<F2><C-F>Ā<M-Left>");
    let Some(OptionValue::Str(keys)) = editor.global_option("pastetoggle") else {
        panic!("pastetoggle is a global string option");
    };
    assert_eq!(
        keys.as_bytes(),
        &[
            128, b'k', b'2', 6, 196, 128, 254, b'X', 128, 252, 8, 128, b'k', b'l'
        ],
    );
    editor.execute_ex("set pt=<F2><C-F> pt-=<F2> pt^=<S-Tab>");
    editor.execute_ex("set pt?");
    assert_eq!(editor.message(), Some("  pastetoggle=<S-Tab>X<fe>Xk2<C-F>"),);
}

#[test]
fn paste_toggle_waits_for_a_sequence_and_resumes_literal_input_after_timeout() {
    let mut editor = Editor::with_text("tail".into()).with_ex_handler(Rc::new(rv_ex::Executor));
    editor.execute_ex("set pt=jk");
    editor.handle(Event::Key(Key::Char('i')));
    let effects = editor.handle(Event::Key(Key::Char('j')));
    let timer = effects
        .iter()
        .find_map(|effect| {
            if let rv_engine::Effect::SetTimer { id, .. } = effect {
                Some(*id)
            } else {
                None
            }
        })
        .expect("partial pastetoggle timer");
    assert!(!editor.paste_enabled());
    editor.handle(Event::Timer(timer));
    assert_eq!(editor.buffer().snapshot().text(), "jtail");

    for key in ['j', 'k'] {
        editor.handle(Event::Key(Key::Char(key)));
    }
    assert!(editor.paste_enabled());
    assert_eq!(editor.buffer().snapshot().text(), "jtail");
}

#[test]
fn legacy_keys_match_fixed_vim_encoding_and_query() {
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    let cases: &[(&str, &[u8], &str)] = &[
        ("", &[], "  pastetoggle="),
        ("a", &[97], "  pastetoggle=a"),
        ("<F2>", &[128, 107, 50], "  pastetoggle=<F2>"),
        ("<C-F>", &[6], "  pastetoggle=<C-F>"),
        ("<Space>", &[32], "  pastetoggle= "),
        ("<Esc>", &[27], "  pastetoggle=<Esc>"),
        ("<CR>", &[13], "  pastetoggle=<CR>"),
        ("<Tab>", &[9], "  pastetoggle=<Tab>"),
        ("<Up>", &[128, 107, 117], "  pastetoggle=<Up>"),
        ("ab", &[97, 98], "  pastetoggle=ab"),
        ("<lt>F2>", &[60, 70, 50, 62], "  pastetoggle=<F2>"),
        (
            "<F2><F3>",
            &[128, 107, 50, 128, 107, 51],
            "  pastetoggle=<F2><F3>",
        ),
        ("<Bad>", &[60, 66, 97, 100, 62], "  pastetoggle=<Bad>"),
        ("<Nul>", &[128, 255, 88], "  pastetoggle=<Nul>"),
        ("<C-Space>", &[128, 252, 4, 32], "  pastetoggle=<C-Space>"),
        ("<M-a>", &[195, 161], "  pastetoggle=á"),
        (
            "<M-Left>",
            &[128, 252, 8, 128, 107, 108],
            "  pastetoggle=<M-Left>",
        ),
        ("<C-Left>", &[128, 253, 85], "  pastetoggle=<C-Left>"),
        ("<S-Tab>", &[128, 107, 66], "  pastetoggle=<S-Tab>"),
        ("<C-@>", &[128, 255, 88], "  pastetoggle=<Nul>"),
        ("<S-a>", &[65], "  pastetoggle=A"),
        ("<S-F2>", &[128, 253, 7], "  pastetoggle=<S-F2>"),
        ("<C-Char-0x40>", &[128, 255, 88], "  pastetoggle=<Nul>"),
        ("あ", &[227, 129, 130], "  pastetoggle=あ"),
        ("€", &[226, 130, 172], "  pastetoggle=€"),
        ("Ā", &[196, 128, 254, 88], "  pastetoggle=Ā"),
        ("abc", &[97, 98, 99], "  pastetoggle=abc"),
        ("<F2", &[60, 70, 50], "  pastetoggle=<F2"),
        (
            "<t_k2>",
            &[60, 116, 95, 107, 50, 62],
            "  pastetoggle=<t_k2>",
        ),
        ("<Char-0x80>", &[194, 128, 254, 88], "  pastetoggle=<80>"),
        ("<BS>", &[128, 107, 98], "  pastetoggle=<BS>"),
        ("<Del>", &[128, 107, 68], "  pastetoggle=<Del>"),
        ("<C-/>", &[128, 252, 4, 47], "  pastetoggle=<C-/>"),
        ("<Leader>", &[92], "  pastetoggle=\\"),
    ];
    for (source, bytes, query) in cases {
        editor.execute_ex(&format!("set pt={source}"));
        let Some(OptionValue::Str(keys)) = editor.option("pt") else {
            panic!("pastetoggle is a string");
        };
        assert_eq!(keys.as_bytes(), *bytes, "{source}");
        editor.execute_ex("set pt?");
        assert_eq!(editor.message(), Some(*query), "{source}");
    }
}

#[test]
fn sid_uses_the_startup_script_and_remains_literal_after_startup() {
    let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
    editor.execute_script_ex("set pt=<SID>jk");
    assert_eq!(
        editor.option("pt"),
        Some(&OptionValue::Str(
            std::os::unix::ffi::OsStringExt::from_vec(vec![128, 253, b'R', b'1', b'_', b'j', b'k'],)
        )),
    );
    editor.execute_ex("set pt=<SID>xx tw=9 | set wm=7");
    assert_eq!(
        editor.option("pt"),
        Some(&OptionValue::Str("<SID>xx".into()))
    );
    assert_eq!(editor.option("tw"), Some(&OptionValue::Int(9)));
    assert_eq!(editor.option("wm"), Some(&OptionValue::Int(0)));
    assert_eq!(
        editor.message(),
        Some("E81: Using <SID> not in a script context")
    );
}
