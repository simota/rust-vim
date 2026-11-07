use rv_engine::{Editor, Event, Key, RegisterName};
use std::rc::Rc;
fn editor(text: &str) -> Editor {
    Editor::with_text(text.into()).with_ex_handler(Rc::new(rv_ex::Executor))
}
#[test]
fn substitute_uses_whole_match_captures_and_literal_quotes() {
    let mut e = editor("ab ab\nab");
    e.execute_ex(r"%s/\(a\)\(b\)/[&]\2\1\&/g");
    assert_eq!(e.buffer().text(), "[ab]ba& [ab]ba&\n[ab]ba&");
    assert_eq!(e.cursor(), (1, 0));
    assert_eq!(
        e.register(RegisterName::new('/').unwrap())
            .unwrap()
            .text
            .as_str(),
        r"\(a\)\(b\)"
    );
    e.handle(Event::Key(Key::Char('u')));
    assert_eq!(e.buffer().text(), "ab ab\nab");
}
#[test]
fn substitute_distinguishes_line_break_nul_and_literal_backslash() {
    let mut e = editor("abc");
    e.execute_ex(r"s/b/\r\n\\\t/");
    assert_eq!(e.buffer().text(), "a\n\0\\\tc");
}
#[test]
fn previous_replacement_is_reinterpreted_using_the_current_captures() {
    let mut e = editor("a b");
    e.execute_ex(r"s/\(a\)/[\1]/ | s/\(b\)/~!/");
    assert_eq!(e.buffer().text(), "[a] [b]!");
}
#[test]
fn empty_pattern_reuses_search_and_bare_substitute_repeats_previous() {
    let mut e = editor("a a\na");
    e.execute_ex("s/a/X/ | s");
    assert_eq!(e.buffer().text(), "X X\na");
    e.execute_ex("2s//Y/");
    assert_eq!(e.buffer().text(), "X X\nY");
}
#[test]
fn global_empty_matches_progress_without_matching_the_inserted_text() {
    let mut e = editor("ab");
    e.execute_ex(r"s/\zs/X/g");
    assert_eq!(e.buffer().text(), "XaXb");
}
#[test]
fn expression_replacement_is_rejected_without_evaluating_or_editing() {
    let mut e = editor("abc");
    e.execute_ex(r"s/b/\=system('touch forbidden')/");
    assert_eq!(e.buffer().text(), "abc");
    assert!(e.message().unwrap().contains("式置換"));
}
#[test]
fn count_starts_at_the_last_address_and_case_flags_override_options() {
    let mut e = editor("a\nA\na\na");
    e.execute_ex("1,2s/a/X/i 2");
    assert_eq!(e.buffer().text(), "a\nX\nX\na");
}
#[test]
fn absent_capture_expands_to_empty_and_quoted_tilde_stays_literal() {
    let mut e = editor("ab");
    e.execute_ex(r"s/a/\9\~\q/");
    assert_eq!(e.buffer().text(), "~qb");
}
#[test]
fn substitution_records_first_change_and_count_only_operation_range() {
    let mut e = editor("ab\n  ab\nend");
    e.execute_ex("%s/ab/X/");
    assert_eq!(e.mark('.'), Some(rv_core::Pos { line: 0, byte: 0 }));
    e.execute_ex("s/X/Y/n");
    assert_eq!(e.mark(']'), Some(rv_core::Pos { line: 1, byte: 0 }));
    assert_eq!(e.buffer().text(), "X\n  X\nend");
}
#[test]
fn undo_uses_first_changed_line_even_when_the_original_cursor_is_elsewhere() {
    let mut e = editor("ab\n  ab\nend");
    e.set_cursor(rv_core::Pos { line: 2, byte: 2 });
    e.execute_ex("2s/ab/X/");
    e.handle(Event::Key(Key::Char('u')));
    assert_eq!(e.cursor(), (1, 0));
}
#[test]
fn hash_delimiter_and_quoted_slash_are_kept_in_the_search_history() {
    let mut e = editor("a/b");
    e.execute_ex(r"s/a\/b/X/");
    assert_eq!(
        e.register(RegisterName::new('/').unwrap())
            .unwrap()
            .text
            .as_str(),
        r"a\/b"
    );
    e.execute_ex("s#X#Y#");
    assert_eq!(e.buffer().text(), "Y");
}
#[test]
fn unterminated_replacement_preserves_trailing_spaces() {
    let mut e = editor("a");
    e.execute_ex("s/a/  ");
    assert_eq!(e.buffer().text(), "  ");
}
#[test]
fn all_nine_capture_numbers_use_current_match_bytes() {
    let mut e = editor("abcdefghi");
    e.execute_ex(r"s/\(a\)\(b\)\(c\)\(d\)\(e\)\(f\)\(g\)\(h\)\(i\)/\9\8\7\6\5\4\3\2\1/");
    assert_eq!(e.buffer().text(), "ihgfedcba");
}
#[test]
fn redo_of_split_lines_restores_the_whole_change_range_and_context_mark() {
    let mut e = editor("a a\n  a\nend");
    e.set_cursor(rv_core::Pos { line: 2, byte: 2 });
    e.execute_ex(r"%s/a/\r/g");
    e.handle(Event::Key(Key::Char('u')));
    e.handle(Event::Key(Key::Char('\u{12}')));
    assert_eq!(e.mark('['), Some(rv_core::Pos { line: 0, byte: 0 }));
    assert_eq!(e.mark('\''), Some(rv_core::Pos { line: 2, byte: 0 }));
}
