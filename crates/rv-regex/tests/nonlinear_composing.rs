use rv_core::Buffer;
use rv_regex::{CompileOptions, Regex};

#[test]
fn backreferences_use_the_capture_from_the_shared_input_step() {
    let snapshot = Buffer::new("a\u{301}a\u{301}".into()).snapshot();
    for pattern in [r"\(a\|.\)\1", r"\(.\|a\)\1"] {
        assert!(
            Regex::compile(pattern, CompileOptions::default())
                .unwrap()
                .find(&snapshot, 0, None)
                .unwrap()
                .is_none(),
            "{pattern}"
        );
    }
}

#[test]
fn a_lookahead_does_not_isolate_the_competing_outer_scalar_state() {
    let snapshot = Buffer::new("a\u{301}b".into()).snapshot();
    let found = Regex::compile(r"a\|.\@=.", CompileOptions::default())
        .unwrap()
        .find(&snapshot, 0, None)
        .unwrap()
        .unwrap();
    assert_eq!(found.range, 1..3);
}

#[test]
fn a_short_backreference_consumes_the_shared_cluster_step() {
    let snapshot = Buffer::new("a\u{301}".into()).snapshot();
    let found = Regex::compile(r"\(a\|.\)\@=\1", CompileOptions::default())
        .unwrap()
        .find(&snapshot, 0, None)
        .unwrap()
        .unwrap();
    assert_eq!(found.range, 0..3);
    assert_eq!(found.groups[1], Some(0..1));
}

#[test]
fn an_unset_capture_backreference_matches_empty() {
    let snapshot = Buffer::new("a\u{301}".into()).snapshot();
    let found = Regex::compile(r"\(b\)\?\1.", CompileOptions::default())
        .unwrap()
        .find(&snapshot, 0, None)
        .unwrap()
        .unwrap();
    assert_eq!(found.range, 0..3);
    assert_eq!(found.groups[1], None);
}

#[test]
fn backreferences_follow_the_effective_case_setting() {
    let snapshot = Buffer::new("A\u{301}a\u{301}".into()).snapshot();
    let found = Regex::compile(r"\(.\)\1\c", CompileOptions::default())
        .unwrap()
        .find(&snapshot, 0, None)
        .unwrap()
        .unwrap();
    assert_eq!(found.range, 0..6);
    assert_eq!(found.groups[1], Some(0..3));
}

#[test]
fn postponed_lookahead_keeps_native_capture_copy_order() {
    let snapshot = Buffer::new("a\u{301}a\u{301}".into()).snapshot();
    let found = Regex::compile(r"\(\(.\)\@=.\)\1", CompileOptions::default())
        .unwrap()
        .find(&snapshot, 0, None)
        .unwrap()
        .unwrap();
    assert_eq!(found.range, 0..3);
    assert_eq!(found.groups[1], None);
    assert_eq!(found.groups[2], Some(0..3));
}

#[test]
fn lookahead_does_not_copy_its_reported_start() {
    let snapshot = Buffer::new("a\u{301}".into()).snapshot();
    let found = Regex::compile(r"\(.\zs\)\@=.", CompileOptions::default())
        .unwrap()
        .find(&snapshot, 0, None)
        .unwrap()
        .unwrap();
    assert_eq!(found.range, 0..3);
    assert_eq!(found.groups[1], Some(0..3));
}

#[test]
fn delayed_lookahead_is_checked_after_an_empty_reference() {
    let snapshot = Buffer::new("a\u{301}a\u{301}".into()).snapshot();
    let found = Regex::compile(r"\(.\)\@=\1\zs.", CompileOptions::default())
        .unwrap()
        .find(&snapshot, 0, None)
        .unwrap()
        .unwrap();
    assert_eq!(found.range, 0..3);
    assert_eq!(found.groups[1], Some(0..3));
}

#[test]
fn behind_assertion_keeps_the_earliest_successful_capture() {
    let snapshot = Buffer::new("a\u{301}aaaab".into()).snapshot();
    let found = Regex::compile(r"\(a\|aa\)\@<=b", CompileOptions::default())
        .unwrap()
        .find(&snapshot, 0, None)
        .unwrap()
        .unwrap();
    assert_eq!(found.range, 7..8);
    assert_eq!(found.groups[1], Some(5..7));
}

#[test]
fn nested_non_linear_execution_shares_the_limit() {
    let snapshot = Buffer::new("a\u{301}a\u{301}".into()).snapshot();
    let regex = Regex::compile(
        r"\(.\@=.\)\@=.",
        CompileOptions {
            backtrack_limit: 5,
            ..CompileOptions::default()
        },
    )
    .unwrap();
    assert!(matches!(
        regex.find(&snapshot, 0, None),
        Err(rv_regex::Error::Search(_))
    ));
}

#[test]
fn a_later_scalar_can_shorten_the_step_after_a_successful_reference() {
    let snapshot = Buffer::new("a\u{301}a\u{301}".into()).snapshot();
    assert!(
        Regex::compile(r"\(a.\|.\)\1", CompileOptions::default())
            .unwrap()
            .find(&snapshot, 0, None)
            .unwrap()
            .is_none()
    );
}

#[test]
fn a_following_composed_atom_keeps_the_lookahead_immediate() {
    let snapshot = Buffer::new("a\u{301}a\u{301}".into()).snapshot();
    let found = Regex::compile("\\(\\(.\\)\\@=a\u{301}\\)\\1", CompileOptions::default())
        .unwrap()
        .find(&snapshot, 0, None)
        .unwrap()
        .unwrap();
    assert_eq!(found.range, 0..6);
    assert_eq!(found.groups[1], Some(0..3));
    assert_eq!(found.groups[2], Some(0..3));
}

#[test]
fn coordinated_visual_matches_translate_line_offsets_and_capture_ranges() {
    let snapshot = Buffer::new("prefix\na\u{301}a\u{301}".into()).snapshot();
    let regex = Regex::compile(r"\%V\(.\)\1", CompileOptions::default()).unwrap();
    let found = regex.find(&snapshot, 0, Some(7..=7)).unwrap().unwrap();
    assert_eq!(found.range, 7..13);
    assert_eq!(found.groups[1], Some(7..10));
    assert!(regex.find(&snapshot, 8, Some(7..=7)).unwrap().is_none());
    assert!(regex.find(&snapshot, 0, None).unwrap().is_none());
}

#[test]
fn postponed_capture_copy_order_also_applies_to_ascii_lines() {
    let snapshot = Buffer::new("aa".into()).snapshot();
    let found = Regex::compile(r"\(\(.\)\@=.\)\1", CompileOptions::default())
        .unwrap()
        .find(&snapshot, 0, None)
        .unwrap()
        .unwrap();
    assert_eq!(found.range, 0..1);
    assert_eq!(found.groups[1], None);
    assert_eq!(found.groups[2], Some(0..1));
}

#[test]
fn an_ascii_behind_assertion_keeps_the_earliest_successful_capture() {
    let snapshot = Buffer::new("aaaab".into()).snapshot();
    let found = Regex::compile(r"\(a\|aa\)\@<=b", CompileOptions::default())
        .unwrap()
        .find(&snapshot, 0, None)
        .unwrap()
        .unwrap();
    assert_eq!(found.range, 4..5);
    assert_eq!(found.groups[1], Some(2..4));
}

#[test]
fn ascii_lookahead_reporting_positions_follow_the_evaluation_order() {
    let snapshot = Buffer::new("abab".into()).snapshot();
    for (pattern, range) in [
        (r"\%(..\zs\)\@=.", 0..1),
        (r"\%(..\ze\)\@=.", 0..1),
        (r"\%(ab\ze\)\@=.", 0..2),
    ] {
        let found = Regex::compile(pattern, CompileOptions::default())
            .unwrap()
            .find(&snapshot, 0, None)
            .unwrap()
            .unwrap();
        assert_eq!(found.range, range, "{pattern}");
        assert_eq!(found.consumed, 0..1, "{pattern}");
    }
}

#[test]
fn an_unmatched_lookahead_capture_does_not_clear_earlier_outer_captures() {
    for (text, end) in [("aa", 1), ("a\u{301}a\u{301}", 3)] {
        let snapshot = Buffer::new(text.into()).snapshot();
        let found = Regex::compile(r"\(\%(\(b\)\|.\)\@=.\)\1", CompileOptions::default())
            .unwrap()
            .find(&snapshot, 0, None)
            .unwrap()
            .unwrap();
        assert_eq!(found.range, 0..text.len());
        assert_eq!(found.groups[1], Some(0..end));
        assert_eq!(found.groups[2], None);
    }
}

#[test]
fn bounded_lookbehind_keeps_outer_captures_when_it_is_evaluated_first() {
    let snapshot = Buffer::new("aaa".into()).snapshot();
    let found = Regex::compile(r"\(\(a\)\@<=.\)\1", CompileOptions::default())
        .unwrap()
        .find(&snapshot, 0, None)
        .unwrap()
        .unwrap();
    assert_eq!(found.range, 1..3);
    assert_eq!(found.groups[1], Some(1..2));
    assert_eq!(found.groups[2], Some(0..1));
}

#[test]
fn bounded_lookbehind_copies_its_reported_end_when_it_is_evaluated_first() {
    let snapshot = Buffer::new("aaa".into()).snapshot();
    let found = Regex::compile(r"\(a\ze\)\@<=.", CompileOptions::default())
        .unwrap()
        .find(&snapshot, 0, None)
        .unwrap()
        .unwrap();
    assert_eq!(found.range, 1..1);
    assert_eq!(found.consumed, 1..2);
    assert_eq!(found.groups[1], Some(0..1));
}

#[test]
fn lookbehind_scheduling_uses_invisible_end_and_adjacent_split_probabilities() {
    let snapshot = Buffer::new("aaaaaaaa".into()).snapshot();
    for (pattern, range, outer) in [
        (r"\(\(a\?\)\@<=.\)\1", 0..2, Some(0..1)),
        (r"\(\(\%(a\|a\|a\|a\|a\)\)\@<=.\)\1", 1..2, None),
    ] {
        let found = Regex::compile(pattern, CompileOptions::default())
            .unwrap()
            .find(&snapshot, 0, None)
            .unwrap()
            .unwrap();
        assert_eq!(found.range, range, "{pattern}");
        assert_eq!(found.groups[1], outer, "{pattern}");
    }
}

#[test]
fn lookbehind_scheduling_preserves_report_markers_and_sequential_optionals() {
    let snapshot = Buffer::new("aaaaaaaa".into()).snapshot();
    for (pattern, range) in [
        (r"\(a\?\ze\)\@<=.", 0..0),
        (r"\(\(a\{0,4}\)\@<=.\)\1", 0..1),
    ] {
        let found = Regex::compile(pattern, CompileOptions::default())
            .unwrap()
            .find(&snapshot, 0, None)
            .unwrap()
            .unwrap();
        assert_eq!(found.range, range, "{pattern}");
    }
}

#[test]
fn lookbehind_limits_its_scan_before_rewinding_to_a_composing_base() {
    let text = format!("a{}b{}c", "\u{301}".repeat(40), "\u{301}".repeat(40));
    let snapshot = Buffer::new(text).snapshot();
    assert!(
        Regex::compile(r"\(.\{2}\)\@<=c", CompileOptions::default())
            .unwrap()
            .find(&snapshot, 0, None)
            .unwrap()
            .is_none()
    );
}

#[test]
fn lookbehind_width_keeps_duplicate_marks_from_the_pattern_source() {
    let prefix = format!("a{}b{}", "\u{301}".repeat(40), "\u{301}".repeat(40));
    let snapshot = Buffer::new(format!("{prefix}c")).snapshot();
    let found = Regex::compile(&format!(r"\({prefix}\)\@<=c"), CompileOptions::default())
        .unwrap()
        .find(&snapshot, 0, None)
        .unwrap()
        .unwrap();
    assert_eq!(found.range, 162..163);
    assert_eq!(found.groups[1], Some(0..162));
}

#[test]
fn lookbehind_width_distinguishes_recognized_ranges_from_raw_collections() {
    let snapshot =
        Buffer::new(format!("a{}b{}c", "\u{301}".repeat(5), "\u{301}".repeat(5))).snapshot();
    for (body, matches) in [
        (r"[a-b]\{2}", true),
        (r"[[:alpha:]]\{2}", true),
        ("[a-ź]\\{2}", true),
        (r"[a-z]\{2}", false),
        (r"\a\{2}", false),
    ] {
        let found = Regex::compile(&format!(r"\({body}\)\@<=c"), CompileOptions::default())
            .unwrap()
            .find(&snapshot, 0, None)
            .unwrap();
        assert_eq!(found.is_some(), matches, "{body}");
    }
}
