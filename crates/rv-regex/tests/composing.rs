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

#[test]
fn leading_literal_stars_attach_their_composing_marks() {
    for pattern in [
        "*\u{301}",
        "^*\u{301}",
        "\\(*\u{301}\\)",
        "a\\|*\u{301}",
        "\\v(*\u{301})",
        "\\M*\u{301}",
        "\\V*\u{301}",
    ] {
        assert_eq!(find(pattern, "*\u{301}").unwrap().range, 0..3, "{pattern}");
    }
    assert_eq!(find("*\u{301}*", "*\u{301}*\u{301}").unwrap().range, 0..6);
}

#[test]
fn a_quoted_active_star_repeats_an_anchor_and_requires_an_operand() {
    for pattern in [r"\M\*", r"\V\*"] {
        assert!(
            Regex::compile(pattern, CompileOptions::default()).is_err(),
            "{pattern}"
        );
    }
    assert_eq!(find("\\M^\\*\u{301}", "a\u{301}").unwrap().range, 0..3);
    assert!(find("^*\u{301}", "a\u{301}").is_none());
}

#[test]
fn capture_offsets_use_the_length_seen_before_later_scalar_states() {
    for pattern in [r"\(.\|a\)..", r"\([a]\|a\)..", r"\(.\|a\).\@=.."] {
        let found = find(pattern, "a\u{301}bc").unwrap();
        assert_eq!(found.range, 0..4, "{pattern}");
        assert_eq!(found.groups[1], Some(0..3), "{pattern}");
    }
}

#[test]
fn bounded_atoms_resume_at_their_own_compiled_continuations() {
    for pattern in [r".\{2}", r"[a-c]\{2}"] {
        assert_eq!(
            find(pattern, "a\u{301}bc").unwrap().range,
            0..4,
            "{pattern}"
        );
    }
    assert_eq!(find(r".\{2,3}", "a\u{301}bc").unwrap().range, 0..5);
}

#[test]
fn literal_reinterpretation_only_attaches_marks_present_in_the_source() {
    assert_eq!(find("*.\u{301}", "*a\u{301}").unwrap().range, 0..4);
    assert_eq!(find("*\\\u{301}\\|.", "*\u{301}").unwrap().range, 1..3);
    assert_eq!(find("a^.\u{301}", "a^b\u{301}").unwrap().range, 0..5);
}

#[test]
fn composing_membership_uses_the_length_at_its_own_state() {
    for (pattern, group) in [("\\(a\u{301}\\|a\\).", 0..3), ("\\(a\\|a\u{301}\\).", 0..1)] {
        let found = find(pattern, "a\u{301}bc").unwrap();
        assert_eq!(found.range, 0..3, "{pattern}");
        assert_eq!(found.groups[1], Some(group), "{pattern}");
    }
}

#[test]
fn atoms_keep_physical_newline_captures_separate_from_composing_tails() {
    for pattern in [r"\(a\n.\)", r"\(a[\n].\)", r"\(\_.\{3}\)"] {
        let found = find(pattern, "a\nb").unwrap();
        assert_eq!(found.range, 0..3, "{pattern}");
        assert_eq!(found.groups[1], Some(0..3), "{pattern}");
    }
}

#[test]
fn eliminated_zero_repeat_atoms_do_not_require_guard_slots() {
    for pattern in [r".\{0}", r"a\{0}", "a\u{301}\\{0}"] {
        assert_eq!(find(pattern, "a\u{301}").unwrap().range, 0..0, "{pattern}");
    }
    let found = find(r"\(.\)\{0}", "a\u{301}").unwrap();
    assert_eq!(found.range, 0..0);
    assert_eq!(found.groups[1], None);
}

#[test]
fn bounded_atoms_keep_their_continuations_in_assertion_programs() {
    let found = find(r"\(.\{2}\)\@=\1", "a\u{301}bc").unwrap();
    assert_eq!(found.range, 0..4);
    assert_eq!(found.groups[1], Some(0..4));
    let found = find(r"\(.\{2}\)\@<=c", "a\u{301}bc").unwrap();
    assert_eq!(found.range, 4..5);
    assert_eq!(found.groups[1], Some(0..4));
    let found = find(r"\(a\)\{0}\1", "a\u{301}bc").unwrap();
    assert_eq!(found.range, 0..0);
    assert_eq!(found.groups[1], None);
}
