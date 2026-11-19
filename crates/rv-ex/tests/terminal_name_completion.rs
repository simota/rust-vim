use rv_engine::{CommandLineCompletion, Editor, ExHandler};

fn names(editor: &Editor, command: &str) -> Vec<String> {
    let CommandLineCompletion::Matches { matches, .. } =
        rv_ex::Executor.complete_command_line(editor, command)
    else {
        panic!("expected name candidates for {command:?}");
    };
    matches
        .into_iter()
        .map(|name| name.as_str().to_owned())
        .collect()
}

#[test]
fn terminal_names_follow_output_catalog_then_sorted_effective_input_codes() {
    let mut editor = Editor::default();
    editor.set_terminal_code_profile([(*b"xz", b"profile".as_slice())], []);
    editor.set_terminal_code(*b"xy", b"custom".to_vec());
    assert_eq!(names(&editor, "set t_x"), ["t_xn", "t_xs", "t_xy", "t_xz"]);
    editor.set_terminal_code(*b"xz", Vec::new());
    assert_eq!(names(&editor, "setlocal t_x"), ["t_xn", "t_xs", "t_xy"]);
    editor.set_terminal_code(*b"xy", Vec::new());
    assert_eq!(names(&editor, "setglobal t_x"), ["t_xn", "t_xs"]);
}

#[test]
fn bracket_names_include_known_keys_and_current_custom_codes() {
    let mut editor = Editor::default();
    editor.set_terminal_code(*b"zz", b"custom".to_vec());
    assert_eq!(names(&editor, "set <t_z"), ["<t_zz>"]);
    assert_eq!(names(&editor, "set <U"), ["<Up>", "<Undo>", "<UrxvtMouse>"]);
    assert_eq!(names(&editor, "set t_A"), ["t_AB", "t_AF", "t_AU", "t_AL"]);
}

#[test]
fn internal_terminal_codes_only_complete_by_symbolic_key_name() {
    let mut editor = Editor::default();
    editor.set_terminal_code_profile([([251, b'X'], b"\x1b[M".as_slice())], []);
    editor.set_terminal_code([b'z', 127], b"custom".to_vec());
    for command in ["set t_", "set <t_"] {
        assert!(names(&editor, command).iter().all(|name| {
            name.bytes()
                .all(|byte| byte.is_ascii_graphic() || byte == b' ')
        }));
    }
    assert!(names(&editor, "set <Mou").contains(&"<Mouse>".to_owned()));
}

#[test]
fn terminal_name_case_and_boolean_prefixes_follow_option_completion_rules() {
    let mut editor = Editor::default();
    editor.set_terminal_code(*b"zz", b"custom".to_vec());
    editor
        .set_option("ignorecase", rv_engine::OptionValue::Bool(true))
        .unwrap();
    assert_eq!(names(&editor, "set t_z"), ["t_ZH", "t_ZR", "t_zz"]);
    editor
        .set_option("smartcase", rv_engine::OptionValue::Bool(true))
        .unwrap();
    assert_eq!(names(&editor, "set t_Z"), ["t_ZH", "t_ZR"]);
    assert!(names(&editor, "set not_z").is_empty());
    assert!(names(&editor, "set invt_z").is_empty());
}

#[test]
fn key_names_ignore_case_without_folding_termcap_names() {
    let mut editor = Editor::default();
    editor
        .set_option("smartcase", rv_engine::OptionValue::Bool(true))
        .unwrap();
    assert_eq!(names(&editor, "set <up"), ["<Up>"]);
    assert_eq!(names(&editor, "set <UP"), ["<Up>"]);
    assert_eq!(names(&editor, "set <t_a"), ["<t_al>"]);
    assert_eq!(
        names(&editor, "set <t")
            .iter()
            .filter(|name| name.as_str() == "<Tab>")
            .count(),
        2
    );
}
