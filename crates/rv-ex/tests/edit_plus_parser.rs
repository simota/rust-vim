#[test]
fn edit_plus_word_owns_its_bars_and_quotes_before_outer_command_splitting() {
    for word in [
        r"+set\ nu|set\ sw=3",
        r"+normal!\ x|x",
        r#"+"comment"#,
        "+日本|next",
        r"+normal!\ i日本\ word|word",
        "+set\u{a0}nu|set",
    ] {
        for prefix in ["edit ", "e! ++bin ", "edit ++ff=unix ++enc=utf-8 "] {
            let line = format!("{prefix}{word} new | set report=9");
            let commands = rv_ex::parse_line(&line).unwrap();
            assert_eq!(commands.len(), 2, "{line}: {commands:?}");
            assert!(
                commands[0].arguments.ends_with(&format!("{word} new")),
                "{line}: {commands:?}"
            );
            assert_eq!(commands[1].command.name, "set");
            assert_eq!(commands[1].arguments, "report=9");
        }
    }
}

#[test]
fn edit_plus_word_ends_only_at_unescaped_ascii_whitespace() {
    for whitespace in [' ', '\t', '\n', '\u{b}', '\u{c}', '\r'] {
        let line = format!("edit +set\\ nu|set{whitespace}new | set report=9");
        let commands = rv_ex::parse_line(&line).unwrap();
        assert_eq!(commands.len(), 2, "{line}: {commands:?}");
        assert_eq!(commands[1].arguments, "report=9");
    }
    let commands = rv_ex::parse_line(r"edit +normal!\ x|x").unwrap();
    assert_eq!(commands.len(), 1);
    assert_eq!(commands[0].arguments, r"+normal!\ x|x");
}

#[test]
fn whitespace_after_a_bare_plus_still_exposes_the_outer_bar() {
    let commands = rv_ex::parse_line("edit + | set nu").unwrap();
    assert_eq!(commands.len(), 2);
    assert_eq!(commands[0].arguments, "+");
    assert_eq!(commands[1].arguments, "nu");
}

#[test]
fn plus_filenames_on_other_file_commands_keep_ordinary_bar_and_comment_rules() {
    for name in ["write", "read", "wq"] {
        let line = format!("{name} +file|set nu");
        let commands = rv_ex::parse_line(&line).unwrap();
        assert_eq!(commands.len(), 2, "{line}");
        assert_eq!(commands[0].arguments, "+file");
    }
}
