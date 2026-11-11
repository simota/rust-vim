use rv_engine::{Editor, OptionValue};
#[test]
fn string_filename_replacement_has_no_buffer_newline_or_tilde_semantics() {
    let e = Editor::default();
    assert_eq!(
        e.substitute_filename(b"abc", "b", "\r", false).unwrap(),
        b"a\rc"
    );
    assert_eq!(
        e.substitute_filename(b"foo.foo", "foo", "~&", false)
            .unwrap(),
        b"~foo.foo"
    );
    assert_eq!(
        e.substitute_filename(b"foo.foo", "foo", "X", true).unwrap(),
        b"X.X"
    );
    assert_eq!(
        e.substitute_filename(b"ab", ".", r"\r\n", false).unwrap(),
        b"\r\nb"
    );
}
#[test]
fn string_search_spans_newlines_and_keeps_anchors_at_string_boundaries() {
    let e = Editor::default();
    assert_eq!(
        e.substitute_filename(b"a\nb", ".", "X", true).unwrap(),
        b"XXX"
    );
    assert_eq!(
        e.substitute_filename(b"a\nb", "^", "X", true).unwrap(),
        b"Xa\nb"
    );
    assert_eq!(
        e.substitute_filename(b"a\nb", "$", "X", true).unwrap(),
        b"a\nbX"
    );
    assert_eq!(
        e.substitute_filename(b"a\nb", r"[^\n]", "X", true).unwrap(),
        b"X\nX"
    );
    assert_eq!(
        e.substitute_filename(b"a\nb", r"[\n]", "X", true).unwrap(),
        b"aXb"
    );
}
#[test]
fn filename_substitution_uses_ignorecase_but_never_smartcase_or_editor_history() {
    let mut e = Editor::with_text("body".into());
    e.set_search_pattern("kept".into());
    e.set_option("ignorecase", OptionValue::Bool(true)).unwrap();
    e.set_option("smartcase", OptionValue::Bool(true)).unwrap();
    assert_eq!(
        e.substitute_filename(b"foo", "FOO", "X", false).unwrap(),
        b"X"
    );
    assert_eq!(
        e.register(rv_engine::RegisterName::new('/').unwrap())
            .map(|r| r.text.as_str().to_owned()),
        Some("kept".to_owned())
    );
    assert_eq!(e.buffer().text(), "body");
    assert!(!e.is_modified());
}
#[test]
fn string_replacements_keep_captures_raw_bytes_case_controls_and_zero_width_progress() {
    let e = Editor::default();
    assert_eq!(
        e.substitute_filename(b"ab", r"\(a\)", r"\U\1\E&", false)
            .unwrap(),
        b"Aab"
    );
    assert_eq!(
        e.substitute_filename(b"ab", "", "X", true).unwrap(),
        b"XaXbX"
    );
    assert_eq!(
        e.substitute_filename(b"\xff.txt", "txt", "raw", false)
            .unwrap(),
        b"\xff.raw"
    );
    assert!(e.substitute_filename(b"foo", ".", r"\=1+1", false).is_err());
}
#[test]
fn string_collections_and_empty_match_progress_use_native_overlong_character_boundaries() {
    let e = Editor::default();
    assert_eq!(
        e.substitute_filename(b"\xc0\x8a.foo", "", "X", true)
            .unwrap(),
        b"X\xc0\x8aX.XfXoXoX"
    );
    assert_eq!(
        e.substitute_filename(b"\xc0\x8a.foo", r"[^\n]", "X", false)
            .unwrap(),
        b"\xc0\x8aXfoo"
    );
    assert_eq!(
        e.substitute_filename(b"\xc0\x8a.foo", r"[\n]", "X", false)
            .unwrap(),
        b"X.foo"
    );
    assert_eq!(
        e.substitute_filename(b"\xc0\x8a.foo", r"\n", "X", false)
            .unwrap(),
        b"\xc0\x8a.foo"
    );
}

#[test]
fn string_end_anchor_matches_overlong_nul_before_the_physical_end() {
    let e = Editor::default();
    assert_eq!(
        e.substitute_filename(b"A\xc0\x80B", "$", "X", false)
            .unwrap(),
        b"AX\xc0\x80B"
    );
    assert_eq!(
        e.substitute_filename(b"A\xc0\x80B", "$", "X", true)
            .unwrap(),
        b"AX\xc0\x80BX"
    );
}

#[test]
fn string_overlong_nul_stops_the_match_even_when_a_real_newline_follows() {
    let e = Editor::default();
    assert_eq!(
        e.substitute_filename(b"A\xc0\x80\nB", ".*$", "X", false)
            .unwrap(),
        b"X\xc0\x80\nB"
    );
    assert_eq!(
        e.substitute_filename(b"A\xc0\x80\nB", ".*$", "X", true)
            .unwrap(),
        b"XX\xc0\x80X"
    );
    assert_eq!(
        e.substitute_filename(b"A\xc0\x80\nB", r"\($\)\@!", "X", true)
            .unwrap(),
        b"XA\xc0\x80\nB"
    );
}

#[test]
fn recovering_filename_substitution_reports_invalid_patterns_and_rejects_unsupported_ones() {
    let e = Editor::with_text("body".into());
    let result = e
        .substitute_filename_with_diagnostic(b"name.txt", r"\(", "X", false)
        .unwrap();
    assert_eq!(result.value, b"name.txt");
    assert!(result.diagnostic.is_some());
    assert!(
        e.substitute_filename(b"name.txt", r"\(", "X", false)
            .is_err()
    );
    assert!(
        e.substitute_filename_with_diagnostic(b"name.txt", r"\k", "X", false)
            .is_err()
    );
    assert!(
        e.substitute_filename_with_diagnostic(b"name.txt", ".", r"\=1+1", false)
            .is_err()
    );
    assert_eq!(e.buffer().text(), "body");
    assert!(!e.is_modified());
}

#[test]
fn string_empty_match_progress_skips_complete_native_units_and_their_marks() {
    let editor = Editor::default();
    for unit in [
        b"\xe0\x80\x80".as_slice(),
        b"\xf8\x88\x80\x80\x80",
        b"\xfc\x84\x80\x80\x80\x80",
    ] {
        let mut expected = b"X".to_vec();
        expected.extend_from_slice(unit);
        expected.extend_from_slice("\u{301}X".as_bytes());
        let mut input = unit.to_vec();
        input.extend_from_slice("\u{301}".as_bytes());
        assert_eq!(
            editor.substitute_filename(&input, "", "X", true).unwrap(),
            expected
        );
    }
    assert_eq!(
        editor
            .substitute_filename(b"A\xc0\x80\xcc\x81B", ".*$", "X", true)
            .unwrap(),
        b"XX\xc0\x80\xcc\x81X"
    );
}
