use rv_core::Buffer;
use rv_regex::{CompileOptions, EngineKind, Regex, parse};
fn matched(pattern: &str, text: &str) -> std::ops::Range<usize> {
    Regex::compile(pattern, CompileOptions::default())
        .unwrap()
        .find(&Buffer::new(text.into()).snapshot(), 0, None)
        .unwrap()
        .unwrap()
        .range
}
#[test]
fn magic_modes_normalize_to_the_same_ast() {
    for pattern in [r"a.b", r"\Ma\.b", r"\va.b", r"\Va\.b"] {
        assert_eq!(parse(pattern).unwrap(), parse("a.b").unwrap());
    }
    for pattern in [r"a\.b", r"\Ma.b", r"\va\.b", r"\Va.b"] {
        assert_eq!(parse(pattern).unwrap(), parse(r"a\.b").unwrap());
    }
}
#[test]
fn linear_search_crosses_rope_chunks_and_retains_global_byte_positions() {
    let text = format!("{}日本xyz", "a".repeat(4000));
    let re = Regex::compile("日本x", CompileOptions::default()).unwrap();
    assert_eq!(re.engine_kind(), EngineKind::Linear);
    assert_eq!(
        re.find(&Buffer::new(text).snapshot(), 3999, None)
            .unwrap()
            .unwrap()
            .range,
        4000..4007
    );
    assert_eq!(matched("^b$", "a\nb\nc"), 2..3);
}
#[test]
fn captures_and_backreferences_use_vim_group_numbers() {
    let re = Regex::compile(r"\(ab\)\1", CompileOptions::default()).unwrap();
    assert_eq!(re.engine_kind(), EngineKind::Backtracking);
    let m = re
        .find(&Buffer::new("xabab".into()).snapshot(), 0, None)
        .unwrap()
        .unwrap();
    assert_eq!(m.range, 1..5);
    assert_eq!(m.groups[1], Some(1..3));
}
#[test]
fn postfix_lookaround_uses_the_previous_atom() {
    assert_eq!(matched(r"foo\(bar\)\@=", "foobar"), 0..3);
    assert_eq!(matched(r"\(a\+\)\@<=b", "aaab"), 3..4);
    assert_eq!(matched(r"foo\(bar\)\@!", "foox"), 0..3);
}
#[test]
fn shortest_repeats_and_reported_boundaries_are_distinct_from_consumption() {
    assert_eq!(matched(r"a.\{-}b", "a12b34b"), 0..4);
    assert_eq!(matched(r"ab\zscd\zeef", "abcdef"), 2..4);
}
#[test]
fn case_overrides_take_priority_over_smartcase() {
    let options = CompileOptions {
        ignore_case: true,
        smart_case: true,
        ..CompileOptions::default()
    };
    let snapshot = Buffer::new("foo FOO".into()).snapshot();
    assert_eq!(
        Regex::compile("FOO", options.clone())
            .unwrap()
            .find(&snapshot, 0, None)
            .unwrap()
            .unwrap()
            .range,
        4..7
    );
    assert_eq!(
        Regex::compile(r"FOO\c", options)
            .unwrap()
            .find(&snapshot, 0, None)
            .unwrap()
            .unwrap()
            .range,
        0..3
    );
    assert_eq!(matched(r"foo\C", "FOO foo"), 4..7);
}
#[test]
fn malformed_or_unsupported_constructs_are_explicit_errors() {
    for pattern in [r"\(", r"\)", r"a\{x}", r"a\%Vb", r"\%u1234", r"\(\1\)"] {
        assert!(
            Regex::compile(pattern, CompileOptions::default()).is_err(),
            "{pattern}"
        );
    }
}

#[test]
fn builtin_and_posix_classes_keep_their_case_rules_under_ignorecase() {
    let snapshot = Buffer::new("ABCabc".into()).snapshot();
    for pattern in [r"\l", r"[[:lower:]]", r"[[:lower:]x]"] {
        let re = Regex::compile(
            pattern,
            CompileOptions {
                ignore_case: true,
                ..CompileOptions::default()
            },
        )
        .unwrap();
        assert_eq!(
            re.find(&snapshot, 0, None).unwrap().unwrap().range,
            3..4,
            "{pattern}"
        );
    }
    assert_eq!(
        Regex::compile(
            "[a-z]",
            CompileOptions {
                ignore_case: true,
                ..CompileOptions::default()
            }
        )
        .unwrap()
        .find(&snapshot, 0, None)
        .unwrap()
        .unwrap()
        .range,
        0..1
    );
}

#[test]
fn reversed_repeat_limits_are_normalized_and_ignorecase_flag_wins() {
    assert_eq!(matched(r"a\{4,2}", "baaaac"), 1..5);
    assert_eq!(matched(r"a\{-4,2}", "baaaac"), 1..3);
    assert_eq!(matched(r"a\{2\}", "baaaac"), 1..3);
    assert_eq!(matched(r"\cFoo\C", "FOO Foo"), 0..3);
}
#[test]
fn parser_error_offsets_are_source_byte_positions() {
    let pattern = r"日本\(";
    let error = parse(pattern).unwrap_err();
    assert!(
        matches!(error,rv_regex::Error::Parse {offset,..} if offset==pattern.len()),
        "{error:?}"
    );
}

#[test]
fn visual_assertions_check_positions_at_the_pattern_edges() {
    let snapshot = Buffer::new("abcde".into()).snapshot();
    for (pattern, expected) in [
        (r"\%Vbcd", Some(1..4)),
        (r"bcd\%V", None),
        (r"bc\%V", Some(1..3)),
        (r"\%Vbc\%V", Some(1..3)),
    ] {
        let re = Regex::compile(pattern, CompileOptions::default()).unwrap();
        assert_eq!(
            re.find(&snapshot, 0, Some(1..=3)).unwrap().map(|m| m.range),
            expected,
            "{pattern}"
        );
        assert!(re.find(&snapshot, 0, None).unwrap().is_none());
    }
}
#[test]
fn backtracking_is_bounded_and_does_not_cross_lines() {
    let re = Regex::compile(
        r"\(a\+\)\+\1$",
        CompileOptions {
            backtrack_limit: 5,
            ..CompileOptions::default()
        },
    )
    .unwrap();
    assert!(matches!(
        re.find(
            &Buffer::new(format!("{}!", "a".repeat(40))).snapshot(),
            0,
            None
        ),
        Err(rv_regex::Error::Search(_))
    ));
    assert!(
        Regex::compile(r"\(a\)\1", CompileOptions::default())
            .unwrap()
            .find(&Buffer::new("a\na".into()).snapshot(), 0, None)
            .unwrap()
            .is_none()
    );
    assert!(Regex::compile(r"\(a\n\)\1", CompileOptions::default()).is_err());
}
#[test]
fn deeply_nested_patterns_fail_without_overflowing_the_stack() {
    assert!(parse(&format!("{}a{}", r"\(".repeat(200), r"\)".repeat(200))).is_err());
    assert!(parse(&format!("a{}", r"\@=".repeat(200))).is_err());
}
#[test]
fn search_and_visual_positions_must_be_character_boundaries() {
    let snapshot = Buffer::new("日本".into()).snapshot();
    assert!(
        Regex::compile("", CompileOptions::default())
            .unwrap()
            .find(&snapshot, 1, None)
            .is_err()
    );
    assert_eq!(
        Regex::compile("$", CompileOptions::default())
            .unwrap()
            .find(&snapshot, 6, None)
            .unwrap()
            .unwrap()
            .range,
        6..6
    );
    assert!(
        Regex::compile(r"\%V日", CompileOptions::default())
            .unwrap()
            .find(&snapshot, 0, Some(1..=3))
            .is_err()
    );
}

#[test]
fn anchors_recognize_newline_and_initial_star_contexts() {
    assert_eq!(matched(r"^*a", "*a"), 0..2);
    assert_eq!(matched(r"a\n^b$", "a\nb"), 0..3);
    assert_eq!(matched(r"a$\nb", "a\nb"), 0..3);
}

#[test]
fn postfix_assertions_cannot_directly_repeat_a_quantifier() {
    assert!(Regex::compile(r"a\+\@=a", CompileOptions::default()).is_err());
    assert_eq!(matched(r"\(a\+\)\@=a", "aab"), 0..1);
}

#[test]
fn captures_span_an_observed_rope_chunk_boundary() {
    let snapshot = Buffer::new("a".repeat(6000)).snapshot();
    let boundary = snapshot.chunk_at_byte(0).unwrap().0.len();
    assert!(boundary > 20 && boundary + 20 < snapshot.len_bytes());
    let regex = Regex::compile(
        &format!(r"\({}\)", "a".repeat(40)),
        CompileOptions::default(),
    )
    .unwrap();
    let found = regex.find(&snapshot, boundary - 20, None).unwrap().unwrap();
    assert_eq!(found.range, boundary - 20..boundary + 20);
    assert_eq!(found.groups[1], Some(found.range));
    assert_eq!(matched("^$", ""), 0..0);
}

#[test]
fn quoted_class_hyphens_do_not_create_a_range() {
    assert_eq!(matched(r"[a\-z]", "-"), 0..1);
    assert!(
        Regex::compile(r"[a\-z]", CompileOptions::default())
            .unwrap()
            .find(&Buffer::new("b".into()).snapshot(), 0, None)
            .unwrap()
            .is_none()
    );
}

#[test]
fn a_search_starting_in_a_later_chunk_keeps_earlier_anchor_context() {
    let snapshot = Buffer::new("a".repeat(100_000)).snapshot();
    let start = snapshot.chunk_at_byte(0).unwrap().0.len();
    for pattern in ["^a", r"\<a"] {
        assert!(
            Regex::compile(pattern, CompileOptions::default())
                .unwrap()
                .find(&snapshot, start, None)
                .unwrap()
                .is_none(),
            "{pattern}"
        );
    }
    assert_eq!(
        Regex::compile("$", CompileOptions::default())
            .unwrap()
            .find(&snapshot, snapshot.len_bytes(), None)
            .unwrap()
            .unwrap()
            .range,
        100_000..100_000
    );
}

#[test]
fn initial_nomagic_applies_before_an_inline_override() {
    let options = CompileOptions {
        magic: false,
        ..CompileOptions::default()
    };
    let text = Buffer::new("a1b\na.b".into()).snapshot();
    for (pattern, expected) in [
        ("a.b", 4..7),
        (r"a\.b", 0..3),
        (r"\ma.b", 0..3),
        (r"\va.b", 0..3),
        (r"\Ma.b", 4..7),
        (r"\Va.b", 4..7),
    ] {
        let got = Regex::compile(pattern, options.clone())
            .unwrap()
            .find(&text, 0, None)
            .unwrap()
            .unwrap();
        assert_eq!(got.range, expected, "{pattern}");
    }
}
