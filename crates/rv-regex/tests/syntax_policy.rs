use rv_core::Buffer;
use rv_regex::{CompileOptions, Regex};

#[test]
fn unimplemented_collection_atoms_are_rejected_instead_of_becoming_literals() {
    for class in [
        r"[\d65]",
        r"[\o101]",
        r"[\x41]",
        r"[\u0041]",
        r"[\U00000041]",
        "[[=a=]]",
        "[[.a.]]",
        "[x[=a=]y]",
        "[^[:ident:]]",
        "[[:keyword:]]",
    ] {
        for (mode, open) in [
            ("", ""),
            (r"\m", ""),
            (r"\M", "\\"),
            (r"\v", ""),
            (r"\V", "\\"),
        ] {
            let pattern = format!("{mode}{open}{class}");
            assert!(
                Regex::compile(&pattern, CompileOptions::default()).is_err(),
                "{pattern}"
            );
        }
    }
}

#[test]
fn unknown_collection_escapes_keep_the_literal_backslash() {
    for letter in ['q', 'w', 's', 'k', 'c', 'z', '日'] {
        let pattern = format!(r"[\{letter}]");
        let regex = Regex::compile(&pattern, CompileOptions::default()).unwrap();
        assert_eq!(
            regex
                .find(&Buffer::new(format!("\\{letter}")).snapshot(), 0, None)
                .unwrap()
                .unwrap()
                .range,
            0..1,
            "{pattern}"
        );
    }
}

#[test]
fn collection_newline_is_a_line_separator_and_negation_does_not_include_it() {
    let snapshot = Buffer::new("a\nb".into()).snapshot();
    for (pattern, expected) in [
        (r"[\n]", Some(1..2)),
        (r"[x\n]", Some(1..2)),
        (r"[^\n]", Some(0..1)),
        (r"a[^\n]b", None),
        (r"a[\n]b", Some(0..3)),
    ] {
        let regex = Regex::compile(pattern, CompileOptions::default()).unwrap();
        assert_eq!(
            regex.find(&snapshot, 0, None).unwrap().map(|m| m.range),
            expected,
            "{pattern}"
        );
    }
}

#[test]
fn newline_before_a_trailing_collection_hyphen_denotes_buffer_nul() {
    let regex = Regex::compile(r"[\n-]", CompileOptions::default()).unwrap();
    let snapshot = Buffer::new("a\n\0-".into()).snapshot();
    assert_eq!(regex.find(&snapshot, 0, None).unwrap().unwrap().range, 2..3);
}

#[test]
fn fixed_vim_reparses_a_quoted_multibyte_scalar_as_a_second_atom() {
    for c in ['é', '日', '😀'] {
        let regex = Regex::compile(&format!(r"\{c}"), CompileOptions::default()).unwrap();
        assert!(
            regex
                .find(&Buffer::new(c.to_string()).snapshot(), 0, None)
                .unwrap()
                .is_none()
        );
        assert_eq!(
            regex
                .find(&Buffer::new(c.to_string().repeat(2)).snapshot(), 0, None)
                .unwrap()
                .unwrap()
                .range,
            0..2 * c.len_utf8()
        );
    }
}

#[test]
fn forced_anchors_in_very_nomagic_mode_do_not_turn_into_literals() {
    for (pattern, text) in [(r"\Va\^b", "a^b"), (r"\Va\$b", "a$b")] {
        assert!(
            Regex::compile(pattern, CompileOptions::default())
                .unwrap()
                .find(&Buffer::new(text.into()).snapshot(), 0, None)
                .unwrap()
                .is_none()
        );
    }
}

#[test]
fn repetition_counts_require_ascii_decimal_digits_without_a_plus_sign() {
    for pattern in [r"a\{+1}", r"a\{-+1}", r"a\{1,+2}", r"a\{+1,2}"] {
        assert!(
            Regex::compile(pattern, CompileOptions::default()).is_err(),
            "{pattern}"
        );
    }
}

#[test]
fn quoted_zero_is_a_literal_and_named_range_scanning_leaves_the_outer_bracket() {
    for (pattern, text, range) in [
        (r"\0", "0", 0..1),
        ("[a-[:digit:]]", "a]", 0..2),
        ("[a-[:digit:]]", "5]", 0..2),
        ("[[:digit:]-a]", "-", 0..1),
    ] {
        let found = Regex::compile(pattern, CompileOptions::default())
            .unwrap()
            .find(&Buffer::new(text.into()).snapshot(), 0, None)
            .unwrap()
            .unwrap();
        assert_eq!(found.range, range, "{pattern}");
    }
}
