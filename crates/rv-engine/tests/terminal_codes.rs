use rv_engine::Editor;
#[test]
fn terminal_code_overrides_are_owned_global_bytes_in_native_name_order() {
    let mut editor = Editor::default();
    let version = editor.buffer().version();
    editor.set_terminal_code([242, 249], vec![27, b'y']);
    editor.set_terminal_code(*b"ku", vec![27, b'[', b'A']);
    editor.set_terminal_code([242, 248], vec![27, b'x']);
    assert_eq!(
        editor
            .terminal_codes()
            .map(|(name, value)| (name, value.to_vec()))
            .collect::<Vec<_>>(),
        vec![
            (*b"ku", vec![27, b'[', b'A']),
            ([242, 248], vec![27, b'x']),
            ([242, 249], vec![27, b'y'])
        ]
    );
    assert_eq!(editor.buffer().version(), version);
    assert_eq!(editor.buffer().undo_sequence(), 0);
}
#[test]
fn empty_override_removes_a_code_and_nul_terminates_the_native_string() {
    let mut editor = Editor::default();
    editor.set_terminal_code(*b"zz", vec![0xff, 0, b'X']);
    assert_eq!(editor.terminal_code(*b"zz"), Some([0xff].as_slice()));
    editor.set_terminal_code(*b"zz", vec![]);
    assert_eq!(editor.terminal_code(*b"zz"), Some([].as_slice()));
    assert_eq!(editor.terminal_codes().count(), 1);
}
