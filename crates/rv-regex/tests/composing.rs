use rv_core::Buffer;
use rv_regex::{CompileOptions, EngineKind, Regex};

fn find(pattern: &str, text: &str) -> Option<rv_regex::Match> {
    let regex = Regex::compile(pattern, CompileOptions::default()).unwrap();
    regex
        .find(&Buffer::new(text.into()).snapshot(), 0, None)
        .unwrap()
}

#[test]
fn dot_and_classes_consume_the_whole_composing_sequence() {
    for pattern in [".", "[a]", r"\a", r"\(.\)"] {
        assert_eq!(
            find(pattern, "a\u{301}\u{323}").unwrap().range,
            0..5,
            "{pattern}"
        );
    }
    assert!(find("..", "a\u{301}").is_none());
    assert_eq!(
        find(r"\(.\)\1", "a\u{301}a\u{301}").unwrap().groups[1],
        Some(0..3)
    );
}

#[test]
fn ordinary_literals_cannot_finish_inside_a_cluster_and_alternatives_can_retry() {
    assert!(find("a", "a\u{301}").is_none());
    assert_eq!(find(r"a\|a.", "a\u{301}").unwrap().range, 0..3);
    let matched = find(r"\(a\).", "a\u{301}\u{323}").unwrap();
    assert_eq!(matched.range, 0..5);
    assert_eq!(matched.groups[1], Some(0..1));
}

#[test]
fn composing_atoms_ignore_mark_order_allow_extra_marks_and_repeat_as_one_atom() {
    assert_eq!(
        find("a\u{301}\u{323}", "a\u{323}\u{301}").unwrap().range,
        0..5
    );
    assert_eq!(find("a\u{301}", "a\u{323}\u{301}").unwrap().range, 0..5);
    assert_eq!(find("\u{301}", "a\u{301}").unwrap().range, 0..3);
    assert_eq!(find(".\u{301}", "a\u{301}").unwrap().range, 0..3);
    assert_eq!(find("a\u{301}*", "a\u{301}a\u{301}").unwrap().range, 0..6);
}

#[test]
fn composition_matching_stays_linear_on_rope_chunks() {
    let snapshot =
        Buffer::new(format!("{}a{}b", "x".repeat(4000), "\u{301}".repeat(2000))).snapshot();
    let regex = Regex::compile("[a]", CompileOptions::default()).unwrap();
    assert_eq!(regex.engine_kind(), EngineKind::Linear);
    assert_eq!(
        regex.find(&snapshot, 4000, None).unwrap().unwrap().range,
        4000..8001
    );
}

#[test]
fn fixed_nfa_shares_the_scalar_step_between_competing_states() {
    for pattern in [r"a\|.", r".\|a"] {
        assert_eq!(find(pattern, "a\u{301}").unwrap().range, 1..3, "{pattern}");
    }
    assert!(find(r"a\|[a]", "a\u{301}").is_none());
    assert_eq!(find(r"x\|.", "a\u{301}").unwrap().range, 0..3);
}
