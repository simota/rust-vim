use rv_engine::{Editor, Event, Key, OptionValue};
use std::rc::Rc;
fn editor(text: &str) -> Editor {
    Editor::with_text(text.into()).with_ex_handler(Rc::new(rv_ex::Executor))
}
#[test]
fn ambiwidth_accepts_only_single_or_double_and_preserves_the_previous_value_on_error() {
    let mut e = editor("");
    assert_eq!(e.option("ambw"), Some(&OptionValue::Str("single".into())));
    for value in ["double", "single"] {
        e.execute_ex(&format!("set ambw={value}"));
        assert_eq!(e.message(), None);
        assert_eq!(e.option("ambiwidth"), Some(&OptionValue::Str(value.into())));
    }
    for value in ["", "DOUBLE", "other", "single,double"] {
        e.execute_ex(&format!("set ambw={value}"));
        assert!(e.message().is_some());
        assert_eq!(e.option("ambw"), Some(&OptionValue::Str("single".into())));
    }
    e.execute_ex("set ambw=double ambw?");
    assert_eq!(e.message(), Some("  ambiwidth=double"));
    e.execute_ex("set ambw&");
    assert_eq!(e.option("ambw"), Some(&OptionValue::Str("single".into())));
}
#[test]
fn vertical_motion_uses_the_display_width_of_ambiguous_characters() {
    for (value, column) in [("single", 1), ("double", 2)] {
        let mut e = editor("·x\nabcdef");
        e.execute_ex(&format!("set ambw={value}"));
        e.handle(Event::Key(Key::Char('l')));
        e.handle(Event::Key(Key::Char('j')));
        assert_eq!(e.cursor(), (1, column), "{value}");
    }
}
#[test]
fn report_line_expands_tabs_after_ambiguous_characters_at_the_selected_width() {
    let mut e = editor("·····\tX");
    e.execute_ex("set ambw=double");
    e.report_current_line(false, false);
    assert_eq!(e.message(), Some("·····      X"));
}
#[test]
fn native_ambiguous_width_repertoire_includes_greek_and_accented_letters() {
    for glyph in ["·", "Ω", "α", "─", "é", "¡", "®", "±", "∞", "§", "Ⅷ", "№"] {
        assert_eq!(rv_engine::Ambiwidth::Single.width(glyph), 1, "{glyph}");
        assert_eq!(rv_engine::Ambiwidth::Double.width(glyph), 2, "{glyph}");
    }
}
#[test]
fn confirmation_scroll_effect_carries_the_selected_ambiguous_width() {
    let mut e = editor("·x\n·x");
    e.execute_ex("set ambw=double");
    e.execute_ex("%s/x/Z/gc");
    let effects = e.handle(Event::Key(Key::Char('\x05')));
    assert!(effects.iter().any(|effect| matches!(
        effect,
        rv_engine::Effect::ScrollSubstituteConfirmation {
            metrics: rv_engine::TextMetrics {
                ambiwidth: rv_engine::Ambiwidth::Double,
                ..
            },
            ..
        }
    )));
}
