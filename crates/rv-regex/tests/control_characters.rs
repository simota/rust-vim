use rv_core::Buffer;
use rv_regex::{CompileOptions, Regex};

fn find(pattern: &str, text: &str) -> Option<std::ops::Range<usize>> {
    Regex::compile(pattern, CompileOptions::default())
        .unwrap()
        .find(&Buffer::new(text.into()).snapshot(), 0, None)
        .unwrap()
        .map(|m| m.range)
}

#[test]
fn raw_pattern_lf_and_nul_match_buffer_nul_while_escaped_n_matches_a_separator() {
    for pattern in ["\n", "\0", "\\\n"] {
        assert_eq!(find(pattern, "x\0y\nz"), Some(1..2), "{pattern:?}");
        assert_eq!(find(pattern, "x\ny"), None, "{pattern:?}");
    }
    assert_eq!(find(r"\n", "x\0y\nz"), Some(3..4));
}

#[test]
fn raw_collection_lf_belongs_to_nul_and_not_to_a_line_separator() {
    assert_eq!(find("[\n]", "a\0b\nc"), Some(1..2));
    assert_eq!(find("[\0]", "a\0b\nc"), Some(1..2));
    assert_eq!(find("[^\n]", "\0\nx"), Some(2..3));
    assert_eq!(find("[^\0]", "\0\nx"), Some(2..3));
}

#[test]
fn character_ranges_use_vims_internal_nl_code_for_buffer_nul() {
    for pattern in ["[\u{1}-z]", "[\t-\n]", "[\t-\0]", "[\n-z]", "[\0-z]"] {
        assert_eq!(find(pattern, "\0"), Some(0..1), "{pattern:?}");
        assert_eq!(find(pattern, "\n"), None, "{pattern:?}");
    }
    assert_eq!(find("[\n-z]", "\u{1}\tz"), Some(2..3));
    for pattern in ["[\0-\t]", "[\n-\t]"] {
        assert!(
            Regex::compile(pattern, CompileOptions::default()).is_err(),
            "{pattern:?}"
        );
    }
}

#[test]
fn newline_collections_preserve_literal_anchor_context() {
    assert_eq!(find("[\\n]^", "a\n^"), Some(1..3));
    assert_eq!(find("$[\\n]", "$\nx"), Some(0..2));
    assert_eq!(find("[\\n]^", "a\nb"), None);
}
