//! Screen parts carry the role Vim highlights them with, so that errors,
//! prompts and window boundaries are told apart from text.
use rv_engine::{Editor, Event, FileCommand, Key, OptionValue, SplitDirection};
use rv_view::{Frame, Style, message_line_style};

fn row_text(frame: &Frame, row: u16) -> String {
    (0..frame.dimensions().0)
        .map(|col| frame.cell(col, row).unwrap().text.clone())
        .collect()
}

fn styles(frame: &Frame, row: u16, cols: std::ops::Range<u16>) -> Vec<Style> {
    cols.map(|col| frame.cell(col, row).unwrap().style)
        .collect()
}

#[test]
fn classifies_messages_by_their_vim_numbers() {
    assert_eq!(
        message_line_style("E492: Not an editor command: foo"),
        Style::ErrorMessage
    );
    assert_eq!(
        message_line_style("\"/nonexistdir/x\" E212: Can't open file for writing"),
        Style::ErrorMessage
    );
    assert_eq!(message_line_style("Interrupted"), Style::ErrorMessage);
    assert_eq!(
        message_line_style("W10: Warning: Changing a readonly file"),
        Style::WarningMessage
    );
    assert_eq!(
        message_line_style("search hit BOTTOM, continuing at TOP"),
        Style::WarningMessage
    );
    assert_eq!(
        message_line_style("Press ENTER or type command to continue"),
        Style::MessagePrompt
    );
    assert_eq!(message_line_style("-- More --"), Style::MessagePrompt);
    assert_eq!(
        message_line_style("replace with X (y/n/a/q/l/^E/^Y)?"),
        Style::MessagePrompt
    );
    // Ordinary reports and text that merely mentions a code stay plain.
    assert_eq!(
        message_line_style("\"ja.txt\" 3L, 220B written"),
        Style::Normal
    );
    assert_eq!(message_line_style("Error E492 in log"), Style::Normal);
    assert_eq!(message_line_style("E: no number"), Style::Normal);
    assert_eq!(message_line_style("\"E1:\" 1L, 3B"), Style::Normal);
}

#[test]
fn errors_on_the_message_line_use_error_style() {
    let mut editor = Editor::with_text("alpha\n".into());
    editor.handle(Event::Resize { cols: 40, rows: 5 });
    for c in "/nomatch\r".chars() {
        editor.handle(Event::Key(Key::Char(c)));
    }
    let mut frame = Frame::new(0, 0);
    rv_view::render(&editor, &mut frame);
    assert!(row_text(&frame, 4).starts_with("E486: Pattern not found"));
    assert_eq!(styles(&frame, 4, 0..4), vec![Style::ErrorMessage; 4]);
}

#[test]
fn inactive_windows_show_their_own_ruler_and_boundaries() {
    let mut editor = Editor::with_text("one\ntwo\nthree\n".into());
    editor.handle(Event::Resize { cols: 50, rows: 6 });
    editor.set_option("ruler", OptionValue::Bool(true)).unwrap();
    editor
        .execute_file_command(FileCommand::Split {
            direction: SplitDirection::Vertical,
            size: None,
            path: None,
        })
        .unwrap();
    for c in "jj".chars() {
        editor.handle(Event::Key(Key::Char(c)));
    }
    let mut frame = Frame::new(0, 0);
    rv_view::render(&editor, &mut frame);
    // Left window (active, 25 columns), separator, right window (24 columns).
    let status = row_text(&frame, 4);
    // Same text as Vim 9.1 for `:set ruler | vsplit` at 50 columns.
    assert_eq!(status, "[No Name]    3,1      All [No Name]   1,1      All");
    assert_eq!(frame.cell(0, 4).unwrap().style, Style::StatusLine);
    assert_eq!(frame.cell(30, 4).unwrap().style, Style::StatusLineNC);
    assert_eq!(frame.cell(25, 0).unwrap().text, "|");
    assert_eq!(frame.cell(25, 0).unwrap().style, Style::VertSplit);
}

#[test]
fn split_rulers_count_the_padding_of_a_wide_character_wrapped_at_the_pane_edge() {
    let mut editor = Editor::with_text(format!("{}界\n", "a".repeat(24)));
    editor.handle(Event::Resize { cols: 50, rows: 6 });
    editor.set_option("ruler", OptionValue::Bool(true)).unwrap();
    editor
        .execute_file_command(FileCommand::Split {
            direction: SplitDirection::Vertical,
            size: None,
            path: None,
        })
        .unwrap();
    editor.handle(Event::Key(Key::Char('$')));
    let mut frame = Frame::new(0, 0);
    rv_view::render(&editor, &mut frame);
    let status = row_text(&frame, 4);
    // In the 25-column window the wide character moves to the next row after a
    // one-column pad, so its screen column is 26; the current window's ruler
    // says so, as Vim's does.
    assert!(status[..25].contains("1,25-26"), "{status:?}");
}
