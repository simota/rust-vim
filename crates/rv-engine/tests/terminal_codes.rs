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

#[test]
fn terminal_profile_owns_initial_and_reset_data_separately_from_overrides() {
    let mut editor = Editor::with_text("abc".into());
    let mut initial = b"INITIAL\0ignored".to_vec();
    let mut reset = b"RESET".to_vec();
    let mut extra = b"EXTRA".to_vec();
    editor.set_terminal_code_profile(
        [(*b"ku", initial.as_slice())],
        [(*b"ku", reset.as_slice()), (*b"F3", extra.as_slice())],
    );
    initial.fill(b'X');
    reset.fill(b'X');
    extra.fill(b'X');
    assert_eq!(editor.terminal_code(*b"ku"), Some(b"INITIAL".as_slice()));
    assert_eq!(editor.terminal_code(*b"F3"), None);
    assert_eq!(editor.terminal_codes().count(), 0);
    editor.set_terminal_code(*b"ku", vec![]);
    assert_eq!(editor.terminal_code(*b"ku"), Some([].as_slice()));
    editor.reset_terminal_code(*b"ku").unwrap();
    editor.reset_terminal_code(*b"F3").unwrap();
    assert_eq!(editor.terminal_code(*b"ku"), Some(b"RESET".as_slice()));
    assert_eq!(editor.terminal_code(*b"F3"), Some(b"EXTRA".as_slice()));
    assert_eq!(editor.terminal_codes().count(), 2);
    assert_eq!(editor.buffer().text(), "abc");
    assert_eq!(editor.buffer().undo_sequence(), 0);
}

#[test]
fn failed_reset_and_profile_installation_preserve_explicit_settings() {
    let mut editor = Editor::default();
    editor.set_terminal_code(*b"zz", b"CUSTOM".to_vec());
    editor.set_terminal_code_profile([(*b"zz", b"DEFAULT".as_slice())], []);
    assert_eq!(editor.terminal_code(*b"zz"), Some(b"CUSTOM".as_slice()));
    assert_eq!(
        editor.reset_terminal_code(*b"zz"),
        Err("E522: Not found in termcap".into())
    );
    assert_eq!(editor.terminal_code(*b"zz"), Some(b"CUSTOM".as_slice()));
    assert_eq!(editor.terminal_codes().count(), 1);
}
