use rv_engine::{Editor, Effect, Event, Key};

fn keys(editor: &mut Editor, input: &str) {
    for character in input.chars() {
        let key = match character {
            '\x1b' => Key::Escape,
            '\r' => Key::Enter,
            '\x7f' => Key::Backspace,
            c => Key::Char(c),
        };
        let mut effects = editor.handle(Event::Key(key));
        while !effects.is_empty() {
            effects = effects
                .into_iter()
                .flat_map(|effect| match effect {
                    Effect::ContinueInput => editor.handle(Event::ContinueInput),
                    _ => Vec::new(),
                })
                .collect();
        }
    }
}

/// Backspace after typing `typed` at the end of `initial` with `settings`.
fn backspace(initial: &str, settings: &str, typed: &str, presses: usize) -> (String, usize) {
    let mut editor = Editor::with_text(initial.into());
    keys(&mut editor, settings);
    keys(&mut editor, &format!("A{typed}"));
    keys(&mut editor, &"\x7f".repeat(presses));
    let cursor = editor.cursor().1;
    keys(&mut editor, "\x1b");
    (editor.buffer().text(), cursor)
}

#[test]
fn backspace_deletes_one_character_without_softtabstop_or_smarttab() {
    assert_eq!(backspace("ab", "", "        ", 1), ("ab       ".into(), 9));
    assert_eq!(backspace("ab", "", "\t", 1), ("ab".into(), 2));
    assert_eq!(backspace("日", "", "x", 1), ("日".into(), 3));
}

/// Current results with 'softtabstop' or 'smarttab' set; this path copies
/// the line, so these pin it against changes to the option checks.
#[test]
fn softtabstop_and_smarttab_results_are_unchanged() {
    let sts = ":set sts=4\r";
    let smarttab = ":set sta sw=2\r";
    for (initial, settings, typed, presses, expected) in [
        ("ab", sts, "      ", 1, ("ab     ", 7)),
        ("ab", sts, "      ", 2, ("ab    ", 6)),
        ("abc", sts, "  ", 1, ("abc ", 4)),
        ("abcde", sts, "x", 1, ("abcde", 5)),
        ("", sts, "\t", 1, ("", 0)),
        ("", sts, "\t", 2, ("", 0)),
        ("a", sts, " \t", 1, ("a ", 2)),
        ("", ":set sts=-1 sw=3\r", "      ", 1, ("     ", 5)),
        ("ab   ", sts, "", 1, ("ab  ", 4)),
        ("ab      ", sts, "", 1, ("ab     ", 7)),
        ("\t\t", sts, "", 1, ("\t", 1)),
        ("a\t", sts, "", 1, ("a", 1)),
        ("", smarttab, "     ", 1, ("    ", 4)),
        ("", smarttab, "    ", 2, ("  ", 2)),
        ("ab", smarttab, "   ", 1, ("ab  ", 4)),
        ("      ", smarttab, "", 1, ("     ", 5)),
    ] {
        assert_eq!(
            backspace(initial, settings, typed, presses),
            (expected.0.to_owned(), expected.1),
            "{initial:?} {settings:?} {typed:?} x{presses}"
        );
    }
}

#[test]
fn backspace_at_the_line_start_is_unchanged_by_the_options() {
    for settings in ["", ":set sts=4\r", ":set sta sw=2\r"] {
        let mut editor = Editor::with_text("x\n    y".into());
        keys(&mut editor, settings);
        keys(&mut editor, "ji\x7f\x1b");
        assert_eq!(editor.buffer().text(), "x    y", "{settings:?}");
    }
}
