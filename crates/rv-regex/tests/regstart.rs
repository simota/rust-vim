use rv_core::Buffer;
use rv_regex::{CompileOptions, Regex};

fn find(pattern: &str, text: &str) -> Option<std::ops::Range<usize>> {
    Regex::compile(pattern, CompileOptions::default())
        .unwrap()
        .find(&Buffer::new(text.into()).snapshot(), 0, None)
        .unwrap()
        .map(|found| found.range)
}

#[test]
fn required_ascii_starts_use_native_byte_lookup_when_no_states_are_active() {
    for (base, folded) in [('k', "K"), ('s', "ſ")] {
        for pattern in [
            format!(r"\({base}\)\c"),
            format!(r"{base}.\c"),
            format!(r"{base}\+\c"),
            format!(r"\({base}\|{base}x\)\c"),
        ] {
            assert_eq!(find(&pattern, folded), None, "{pattern} {folded}");
        }
        assert_eq!(
            find(&format!(r"\({base}\)\c"), &format!("{folded}{base}")),
            Some(folded.len()..folded.len() + 1)
        );
    }
}

#[test]
fn live_states_still_allow_unicode_starts_and_keep_their_original_prefix() {
    assert_eq!(find(r"k\+\c", "kK"), Some(0..4));
    assert_eq!(find(r"\(kX\|kY\)\c", "kKY"), Some(1..5));
    assert_eq!(find(r"k\?x\c", "Kx"), Some(0..4));
    assert_eq!(find(r"[k]\c", "K"), Some(0..3));
}

#[test]
fn starts_on_a_new_line_do_not_inherit_live_states_from_an_earlier_line() {
    let pattern = r"\%(k\_.*Z\|kX\)\c";
    assert_eq!(find(pattern, "k!\nKX"), None);
    assert_eq!(find(pattern, "k!\nkX"), Some(3..5));
}

#[test]
fn common_starts_follow_splits_but_stop_at_group_closures() {
    assert_eq!(find(r"k*k\c", "K"), None);
    assert_eq!(find(r"^\{2}k\c", "K"), None);
    assert_eq!(find(r"\%(^\)k\c", "K"), Some(0..3));
}

#[test]
fn pending_native_references_and_assertions_keep_the_next_start_alive() {
    for (pattern, text, range) in [
        (r"\(k\)\1\c", "kKK", 1..7),
        (r"kX\@=\c", "kKX", 1..4),
        (r"\(s\)\1\c", "sſſ", 1..5),
        (r"sX\@=\c", "sſX", 1..3),
    ] {
        assert_eq!(find(pattern, text), Some(range), "{pattern} {text}");
    }
}

#[test]
fn pending_native_boundaries_and_visual_checks_keep_the_next_start_alive() {
    assert_eq!(find(r"k$\c", "kK"), Some(1..4));
    assert_eq!(find(r"s\>\c", "sſ "), Some(1..3));
    let snapshot = Buffer::new("kK".into()).snapshot();
    let found = Regex::compile(r"k\%V\c", CompileOptions::default())
        .unwrap()
        .find(&snapshot, 0, Some(4..=4))
        .unwrap()
        .unwrap();
    assert_eq!(found.range, 1..4);
}
