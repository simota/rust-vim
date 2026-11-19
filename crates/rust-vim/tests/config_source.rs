use rust_vim::config::{ConfigEntry, parse_config, read_config};

fn commands(entries: &[ConfigEntry]) -> Vec<(usize, &str)> {
    entries
        .iter()
        .filter_map(|entry| match entry {
            ConfigEntry::Command { line, text } => Some((*line, text.as_str())),
            ConfigEntry::Diagnostic { .. } => None,
        })
        .collect()
}
fn diagnostics(entries: &[ConfigEntry]) -> Vec<(usize, &str)> {
    entries
        .iter()
        .filter_map(|entry| match entry {
            ConfigEntry::Diagnostic { line, message } => Some((*line, message.as_str())),
            ConfigEntry::Command { .. } => None,
        })
        .collect()
}
#[test]
fn source_lines_keep_numbers_crlf_and_literal_mapping_whitespace() {
    let entries = parse_config(b"\xef\xbb\xbf\" comment\r\n\r\n  set ic\r\n  nmap Q x  \r\n");
    assert_eq!(commands(&entries), [(3, "  set ic"), (4, "  nmap Q x  ")]);
    assert!(diagnostics(&entries).is_empty());
}
#[test]
fn conditional_blocks_skip_nested_functions_and_conditions_without_running_their_bodies() {
    let entries = parse_config(b"set ic\nif 0\nset noic\nif 1\nset hls\nendif\nfunction F()\nendif\nendfunction\nendif\nset nohlsearch\n");
    assert_eq!(commands(&entries), [(1, "set ic"), (11, "set nohlsearch")]);
    let errors = diagnostics(&entries);
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].0, 2);
    assert!(errors[0].1.contains("if"));
}
#[test]
fn function_bodies_are_opaque_except_for_nested_function_definitions() {
    let entries = parse_config(b"function! Outer()\nif 0\nnmap Q x\nfunction Inner()\nset ic\nendfunction\nendfunction\nset hls\n");
    assert_eq!(commands(&entries), [(8, "set hls")]);
    assert_eq!(diagnostics(&entries).len(), 1);
    assert_eq!(diagnostics(&entries)[0].0, 1);
    assert!(diagnostics(&entries)[0].1.contains("function"));
}
#[test]
fn native_function_and_endif_abbreviations_still_skip_whole_blocks() {
    let entries = parse_config(b":fu! F()\nset ic\n:endf\n:if 0\nset hls\n:en\nset noic\n");
    assert_eq!(commands(&entries), [(7, "set noic")]);
    assert_eq!(
        diagnostics(&entries)
            .iter()
            .map(|entry| entry.0)
            .collect::<Vec<_>>(),
        [1, 4]
    );
}
#[test]
fn an_unterminated_block_reports_its_start_and_never_exposes_its_body_as_commands() {
    let entries = parse_config(b"set ic\nfunction F()\nset hls\n");
    assert_eq!(commands(&entries), [(1, "set ic")]);
    let errors = diagnostics(&entries);
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].0, 2);
    assert!(errors[0].1.contains("endfunction"));
}
#[test]
fn invalid_utf8_is_a_line_error_and_does_not_replace_bytes_or_stop_later_lines() {
    let entries = parse_config(b"set ic\nset \xff\nset hls\n");
    assert_eq!(commands(&entries), [(1, "set ic"), (3, "set hls")]);
    assert_eq!(diagnostics(&entries).len(), 1);
    assert_eq!(diagnostics(&entries)[0].0, 2);
    assert!(diagnostics(&entries)[0].1.contains("UTF-8"));
    let skipped = parse_config(b"function F()\n\xff\nendfunction\nset ic\n");
    assert_eq!(commands(&skipped), [(4, "set ic")]);
    assert_eq!(diagnostics(&skipped).len(), 1);
}
#[test]
fn config_file_absence_is_optional_but_other_read_errors_are_reported() {
    let dir = tempfile::tempdir().unwrap();
    assert!(read_config(&dir.path().join("missing")).unwrap().is_none());
    assert!(read_config(dir.path()).is_err());
    let file = dir.path().join("init.vim");
    std::fs::write(&file, b"set ic\r\n").unwrap();
    let entries = read_config(&file).unwrap().unwrap();
    assert_eq!(commands(&entries), [(1, "set ic")]);
}
#[test]
fn function_queries_do_not_begin_a_definition_block_or_swallow_later_settings() {
    let entries=parse_config(b"function\nset ic\nfunction /F(.*)/\nset hls\nfunction Foo\nset scs\nfunction! Real()\nset noic\nendfunction\nset nohlsearch\n");
    assert_eq!(
        commands(&entries),
        [
            (1, "function"),
            (2, "set ic"),
            (3, "function /F(.*)/"),
            (4, "set hls"),
            (5, "function Foo"),
            (6, "set scs"),
            (10, "set nohlsearch")
        ]
    );
    assert_eq!(diagnostics(&entries).len(), 1);
    assert_eq!(diagnostics(&entries)[0].0, 7);
}
#[test]
fn a_block_after_an_ex_prefix_skips_its_body_and_resumes_after_the_terminator() {
    let entries = parse_config(b"set ic|if 0\nset noic\nendif | set hls\nnmap Q x|if 0\n");
    assert_eq!(
        commands(&entries),
        [(1, "set ic|"), (3, " set hls"), (4, "nmap Q x|")]
    );
    assert_eq!(diagnostics(&entries).len(), 2);
    assert_eq!(
        diagnostics(&entries)
            .iter()
            .map(|entry| entry.0)
            .collect::<Vec<_>>(),
        [1, 4]
    );
    assert!(diagnostics(&entries)[1].1.contains("endif"));
    for rhs in ["x\\|if 0", "x<Bar>if 0"] {
        let source = format!("set ic|if 0\nset noic\nendif | set hls\nnmap Q {rhs}\n");
        let escaped = parse_config(source.as_bytes());
        assert_eq!(
            commands(&escaped),
            [
                (1, "set ic|"),
                (3, " set hls"),
                (4, format!("nmap Q {rhs}").as_str())
            ]
        );
        assert_eq!(diagnostics(&escaped).len(), 1);
    }
}
#[test]
fn inline_conditions_ignore_quoted_bars_and_boolean_or_but_keep_mapping_rhs_literal() {
    let entries=parse_config(b"if 0 | set noic | endif | set ic\nif 'a|b' == 'x' || 1 | nmap Q endif|if 0\nendif\nset hls\n");
    assert_eq!(commands(&entries), [(1, " set ic")]);
    assert_eq!(
        diagnostics(&entries)
            .iter()
            .map(|entry| entry.0)
            .collect::<Vec<_>>(),
        [1, 2]
    );
    assert!(diagnostics(&entries)[1].1.contains("末尾"));
    let escaped = parse_config(b"if 0 | set noic | endif | set ic\nif 'a|b' == 'x' || 1 | nmap Q endif\\|if 0\nendif\nset hls\n");
    assert_eq!(commands(&escaped), [(1, " set ic"), (4, "set hls")]);
    assert_eq!(
        diagnostics(&escaped)
            .iter()
            .map(|entry| entry.0)
            .collect::<Vec<_>>(),
        [1, 2]
    );
    assert!(!diagnostics(&escaped)[1].1.contains("末尾"));
}
#[test]
fn bars_in_function_query_patterns_do_not_start_false_conditional_blocks() {
    let entries = parse_config(
        b"function /Foo|if 0/\nset ic\nfunction /Foo|if 0/ | if 0\nset noic\nendif\nset hls\n",
    );
    assert_eq!(
        commands(&entries),
        [
            (1, "function /Foo|if 0/"),
            (2, "set ic"),
            (3, "function /Foo|if 0/ |"),
            (6, "set hls")
        ]
    );
    assert_eq!(diagnostics(&entries).len(), 1);
    assert_eq!(diagnostics(&entries)[0].0, 3);
}

#[test]
fn continuation_uses_the_first_physical_line_and_preserves_argument_bytes() {
    let entries = parse_config(
        b"\" initial\r\n  nmap Q a\r\n  \"\\ continuation comment\r\n  \\b  \r\nset ic\r\n",
    );
    assert_eq!(commands(&entries), [(2, "  nmap Q ab  "), (5, "set ic")]);
    assert!(diagnostics(&entries).is_empty());
}

#[test]
fn continuation_preserves_the_source_location_of_a_parse_error_and_skipped_block() {
    let entries =
        parse_config(b"set\r\n \\ \xff\r\nif\r\n \\ 0\r\nset noic\r\nendif\r\nset ic\r\n");
    assert_eq!(commands(&entries), [(7, "set ic")]);
    let errors = diagnostics(&entries);
    assert_eq!(errors.len(), 2);
    assert_eq!(errors[0].0, 1);
    assert_eq!(errors[1].0, 3);
    assert!(errors[1].1.contains("3〜6"));
}
