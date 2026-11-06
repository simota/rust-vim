use rv_core::{Buffer, KeywordSet};
use rv_regex::{CompileOptions, EngineKind, Regex};
fn find(pattern: &str, text: &str, keyword: &str) -> Option<rv_regex::Match> {
    Regex::compile(
        pattern,
        CompileOptions {
            keyword: KeywordSet::parse(keyword).unwrap(),
            ..Default::default()
        },
    )
    .unwrap()
    .find(&Buffer::new(text.into()).snapshot(), 0, None)
    .unwrap()
}
#[test]
fn default_boundaries_distinguish_scripts_emoji_and_latin1_punctuation() {
    for (text, pattern, range) in [
        ("漢かな", r"\<かな", 3..9),
        ("かな漢", r"かな\>", 0..6),
        ("漢カタカナ", r"\<カタカナ", 3..15),
        ("a😀b", r"\<😀\>", 1..5),
        ("fooªbar", r"\<bar", 5..8),
        ("fooºbar", r"foo\>", 0..3),
    ] {
        assert_eq!(
            find(pattern, text, KeywordSet::VIM_DEFAULT).unwrap().range,
            range
        );
    }
}
#[test]
fn custom_keyword_assertions_follow_membership_and_are_case_sensitive() {
    assert!(find(r"\<bar", "foo-bar", "@,45").is_none());
    assert_eq!(find(r"\<bar", "foo-bar", "@").unwrap().range, 4..7);
    assert_eq!(find(r"\<#\>", "a#b", "35").unwrap().range, 1..2);
    let regex = Regex::compile(
        r"\<a",
        CompileOptions {
            keyword: KeywordSet::parse("a").unwrap(),
            ignore_case: true,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(regex.engine_kind(), EngineKind::Backtracking);
    assert!(
        regex
            .find(&Buffer::new("A".into()).snapshot(), 0, None)
            .unwrap()
            .is_none()
    );
}
#[test]
fn multiline_boundaries_keep_rope_matching_with_default_and_changed_tables() {
    for keyword in [KeywordSet::VIM_DEFAULT, "@,45"] {
        let regex = Regex::compile(
            r"\<漢\nかな\>",
            CompileOptions {
                keyword: KeywordSet::parse(keyword).unwrap(),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(regex.engine_kind(), EngineKind::Linear);
        assert_eq!(
            regex
                .find(&Buffer::new("x漢\nかな!".into()).snapshot(), 0, None)
                .unwrap()
                .unwrap()
                .range,
            1..11
        );
    }
}
#[test]
fn priorities_captures_greediness_and_reported_ranges_survive_boundary_checks() {
    let keyword = KeywordSet::VIM_DEFAULT;
    let matched = find(r"\(foo\>\|foo-bar\)\zs!", "foo-bar!", "@,45").unwrap();
    assert_eq!(matched.range, 7..8);
    assert_eq!(matched.groups[1], Some(0..7));
    assert_eq!(find(r"\<a.*b\>", "ab ab", keyword).unwrap().range, 0..5);
    assert_eq!(find(r"\<a.\{-}b\>", "ab ab", keyword).unwrap().range, 0..2);
    assert_eq!(
        find(r"\(\<a\)\+", "a a", keyword).unwrap().groups[1],
        Some(0..1)
    );
}
#[test]
fn a_search_beginning_inside_a_later_chunk_keeps_the_previous_character_class() {
    let text = format!("{}漢かな", "x".repeat(4000));
    let snapshot = Buffer::new(text).snapshot();
    let regex = Regex::compile(r"\<かな", Default::default()).unwrap();
    assert_eq!(
        regex.find(&snapshot, 4000, None).unwrap().unwrap().range,
        4003..4009
    );
}

#[test]
fn composing_characters_use_the_base_class_in_both_matching_engines() {
    for pattern in [r"\<", r"\>", r"\<.\+\>", r"\<.\+\>\nb"] {
        assert!(find(pattern, "a\u{301} b\nb", "35").is_none(), "{pattern}");
    }
    assert_eq!(
        find(r"\<.\+\>", "a\u{301}", KeywordSet::VIM_DEFAULT)
            .unwrap()
            .range,
        0..3
    );
}

#[test]
fn starting_after_a_cluster_reads_its_base_across_rope_chunks() {
    let text = format!("a{}b", "\u{301}".repeat(2000));
    let snapshot = Buffer::new(text).snapshot();
    let regex = Regex::compile(r"\<b", Default::default()).unwrap();
    assert!(regex.find(&snapshot, 4001, None).unwrap().is_none());
    assert!(regex.find(&snapshot, 2001, None).unwrap().is_none());
}

#[test]
fn empty_repeat_finishes_its_last_capture_before_exiting_the_cycle() {
    for pattern in [r"\<\(a*\)*b\>", r"\<\(a*\|b\)*\>"] {
        let matched = find(pattern, "aab ab b", KeywordSet::VIM_DEFAULT).unwrap();
        assert_eq!(matched.range, 0..3);
        assert_eq!(
            matched.groups[1],
            Some(if pattern.contains("|b") { 3..3 } else { 2..2 })
        );
    }
}

#[test]
fn custom_keyword_repeated_captures_include_the_final_empty_iteration() {
    let matched = find(r"\<\(a*\)*a\>", "aa", "@,45").unwrap();
    assert_eq!(matched.range, 0..2);
    assert_eq!(matched.groups[1], Some(1..1));
}
