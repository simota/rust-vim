use rv_engine::{Editor, ExHandler};

#[test]
fn native_mapping_keys_keep_completion_bytes_and_native_listing_translation() {
    use rv_engine::{ByteText, CommandLineCompletion, Key, MappingMode};
    for (value, label, padding) in [
        (0xd800, b"\xed\xa0\x80".as_slice(), 6),
        (0x110000, b"\xf4\x90\x80\x80".as_slice(), 11),
        (0x200000, b"<f8><\xc2\x88>XXX".as_slice(), 1),
        (0x7fffffff, b"\xff".as_slice(), 8),
    ] {
        let mut editor = Editor::default();
        let code = rv_core::NativeCodepoint::new(value).unwrap();
        editor
            .set_mapping(
                &[MappingMode::Normal],
                vec![Key::from_native(code)],
                vec![Key::Char('X')],
                false,
            )
            .unwrap();
        let CommandLineCompletion::Matches { matches, .. } =
            rv_ex::Executor.complete_command_line(&editor, "nmap ")
        else {
            panic!("missing native candidate {value:x}")
        };
        assert_eq!(
            matches.last().unwrap().to_bytes(),
            ByteText::from(code).to_bytes()
        );
        rv_ex::Executor.execute(&mut editor, "nmap").unwrap();
        assert_eq!(
            editor.message_bytes().unwrap(),
            [b"n  ", label, " ".repeat(padding).as_bytes(), b"* X"].concat(),
            "{value:x}"
        );
    }
}
fn listing(commands: &[&str], query: &str) -> String {
    let mut editor = Editor::default();
    for command in commands.iter().copied().chain([query]) {
        assert!(
            rv_ex::Executor
                .execute(&mut editor, command)
                .unwrap()
                .is_empty()
        );
    }
    editor
        .history_output()
        .map(|output| output.raw_lines().join("\n"))
        .unwrap_or_else(|| editor.message().unwrap().to_string())
}
#[test]
fn mapping_columns_align_mode_lhs_and_flags() {
    assert_eq!(listing(&["nnoremap Q xy"], "nmap"), "n  Q           * xy");
    assert_eq!(
        listing(&["nmap <buffer> Q xy"], "nmap"),
        "n  Q            @xy"
    );
    assert_eq!(
        listing(&["nmap <script> Q xy"], "nmap"),
        "n  Q           & xy"
    );
    assert_eq!(listing(&[], "nmap"), "No mapping found");
}
#[test]
fn a_short_mapping_row_preserves_cells_to_the_right_of_its_output() {
    let mut editor = rv_engine::Editor::with_text("first\nsecond".into())
        .with_ex_handler(std::rc::Rc::new(rv_ex::Executor));
    editor.execute_ex("nnoremap Q 0x");
    for key in ":nmap <special><unique> Q".chars() {
        editor.handle(rv_engine::Event::Key(rv_engine::Key::Char(key)));
    }
    editor.handle(rv_engine::Event::Key(rv_engine::Key::Enter));
    assert_eq!(editor.message(), Some("n  Q           * 0x"));
    assert_eq!(
        editor.presentation_message(),
        Some("n  Q           * 0xque> Q")
    );
}

#[test]
fn mapping_listing_uses_bucket_and_definition_order_across_modes() {
    assert_eq!(
        listing(&["nmap Q x", "nmap A y"], "nmap"),
        "n  A             y\nn  Q             x"
    );
    assert_eq!(
        listing(&["nmap Qa x", "nmap Qb y"], "nmap"),
        "n  Qb            y\nn  Qa            x"
    );
    assert_eq!(
        listing(&["nmap Q x", "xmap Q y", "smap Q z"], "map"),
        "s  Q             z\nx  Q             y\nn  Q             x"
    );
}
#[test]
fn mapping_listing_distinguishes_rhs_spaces_and_native_key_names() {
    assert_eq!(
        listing(&["nnoremap a<Space>b x y"], "nmap"),
        "n  a<Space>b   * x y"
    );
    assert_eq!(
        listing(&["nnoremap <Nul> <C-J>"], "nmap"),
        "n  <Nul>       * <NL>"
    );
    assert_eq!(
        listing(&["nnoremap <C-Space> <Nop>"], "nmap"),
        "n  <C-Space>   * <Nop>"
    );
}

#[test]
fn mapping_output_keeps_the_text_cursor_and_defers_bar_commands_at_more() {
    use rv_engine::{Event, Key};
    use std::rc::Rc;
    for response in [Key::Char('q'), Key::Char('G')] {
        let mut editor = Editor::with_text("abcdef\nnext\nlast".into())
            .with_ex_handler(Rc::new(rv_ex::Executor));
        editor.execute_ex("nmap Q x");
        editor.execute_ex("nmap Q");
        assert!(editor.text_cursor_message_visible());
        for i in 0..30 {
            editor.execute_ex(&format!("nmap Q{i:02} x"));
        }
        editor.execute_ex("nmap | d");
        assert!(editor.history_output().unwrap().more());
        assert_eq!(editor.buffer().text(), "abcdef\nnext\nlast");
        editor.handle(Event::Key(response));
        assert_eq!(
            editor.buffer().text(),
            if response == Key::Char('q') {
                "abcdef\nnext\nlast"
            } else {
                "next\nlast"
            }
        );
    }
}

#[test]
fn a_full_width_mapping_line_keeps_the_wrapped_blank_row() {
    let mut editor = Editor::default();
    rv_ex::Executor
        .execute(&mut editor, &format!("nnoremap Q {}", "x".repeat(63)))
        .unwrap();
    rv_ex::Executor.execute(&mut editor, "nmap Q").unwrap();
    let output = editor.history_output().unwrap();
    assert_eq!(output.lines().len(), 2);
    assert_eq!(output.lines()[0].len(), 80);
    assert_eq!(output.lines()[1], "");
}

#[test]
fn c1_output_keeps_raw_text_and_advances_without_a_unicode_escape() {
    let mut editor = Editor::default();
    for command in ["nmap <Char-128> x", "nmap Q y", "nmap"] {
        rv_ex::Executor.execute(&mut editor, command).unwrap();
    }
    let output = editor.history_output().unwrap();
    assert!(output.raw_lines()[1].contains('\u{80}'));
    assert_eq!(output.lines()[1], "n              x");
}
