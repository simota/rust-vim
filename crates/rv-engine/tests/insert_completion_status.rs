//! The mode line's description of Insert completion (Vim's edit_submode).
use rv_engine::{Editor, Event, InsertCompletionState, Key};

fn keys(editor: &mut Editor, keys: &str) {
    for c in keys.chars() {
        editor.handle(Event::Key(Key::Char(c)));
    }
}

const TITLE: &str = "-- Keyword completion (^N^P)";

#[test]
fn reports_progress_wraparound_and_misses_until_the_next_key() {
    let mut editor = Editor::with_text("alpha alps\n".into());
    keys(&mut editor, "oal\x0e");
    assert_eq!(
        editor.insert_completion_status(),
        Some((TITLE, InsertCompletionState::Match(1, 2)))
    );
    keys(&mut editor, "\x0e");
    assert_eq!(
        editor.insert_completion_status(),
        Some((TITLE, InsertCompletionState::Match(2, 2)))
    );
    keys(&mut editor, "\x0e");
    assert_eq!(
        editor.insert_completion_status(),
        Some((TITLE, InsertCompletionState::BackAtOriginal))
    );
    keys(&mut editor, " zq\x0e");
    assert_eq!(
        editor.insert_completion_status(),
        Some((TITLE, InsertCompletionState::NotFound))
    );
    // The miss stays next to the mode instead of replacing it with E486.
    assert_eq!(editor.presentation_message(), None);
    keys(&mut editor, "x");
    assert_eq!(editor.insert_completion_status(), None);
    keys(&mut editor, "\x1b");
    assert_eq!(editor.insert_completion_status(), None);
}

#[test]
fn a_single_candidate_is_the_only_match() {
    let mut editor = Editor::with_text("unique\n".into());
    keys(&mut editor, "oun\x0e");
    assert_eq!(
        editor.insert_completion_status(),
        Some((TITLE, InsertCompletionState::OnlyMatch))
    );
}

#[test]
fn without_showmode_a_miss_is_still_reported_as_e486() {
    let mut editor = Editor::with_text("alpha\n".into());
    editor
        .set_option("showmode", rv_engine::OptionValue::Bool(false))
        .unwrap();
    keys(&mut editor, "ozq\x0e");
    assert_eq!(editor.insert_completion_status(), None);
    assert_eq!(
        editor.presentation_message(),
        Some("E486: Pattern not found")
    );
}
