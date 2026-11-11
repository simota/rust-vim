use rv_engine::{Editor, Event, Key};
fn input(e: &mut Editor, text: &str) {
    for c in text.chars() {
        e.handle(Event::Key(match c {
            '\x1b' => Key::Escape,
            '\r' => Key::Enter,
            c => Key::Char(c),
        }));
    }
}
#[test]
fn normal_home_and_end_keep_counts_and_control_jump_destinations() {
    let mut e = Editor::with_text("  abc\n  def ghi\n  tail".into());
    input(&mut e, "jll");
    e.handle(Event::Key(Key::from_terminal_code(*b"kh", 0)));
    assert_eq!(e.cursor(), (1, 0));
    input(&mut e, "2");
    e.handle(Event::Key(Key::from_terminal_code(*b"@7", 0)));
    assert_eq!(e.cursor(), (2, 5));
    e.handle(Event::Key(Key::from_terminal_code(*b"kh", 4)));
    assert_eq!(e.cursor(), (0, 2));
}
#[test]
fn insert_end_even_without_moving_separates_undo_segments() {
    let mut e = Editor::with_text("abc".into());
    input(&mut e, "AX");
    e.handle(Event::Key(Key::from_terminal_code(*b"@7", 0)));
    input(&mut e, "Y\x1bu");
    assert_eq!(e.buffer().text(), "abcX");
}
#[test]
fn command_line_home_and_end_share_control_b_and_e_cursor_behavior() {
    let mut e = Editor::default();
    input(&mut e, ":abc");
    e.handle(Event::Key(Key::from_terminal_code(*b"kh", 0)));
    input(&mut e, "X");
    assert_eq!(e.command_line(), Some("Xabc"));
    input(&mut e, "\x05Y");
    assert_eq!(e.command_line(), Some("XabcY"));
    input(&mut e, "\x02Z");
    assert_eq!(e.command_line(), Some("ZXabcY"));
}

#[test]
fn dot_drops_residual_control_on_shift_home_instead_of_repeating_a_file_jump() {
    let mut e = Editor::with_text("  alpha beta\n\tgamma delta\n  omega tail".into());
    input(&mut e, "jlld");
    e.handle(Event::Key(Key::from_terminal_code(*b"kh", 6)));
    input(&mut e, ".");
    assert_eq!(e.buffer().text(), "omega tail");
}
