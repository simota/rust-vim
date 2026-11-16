use rv_core::{Buffer, ByteText};
use rv_regex::{CompileOptions, Regex};

#[test]
fn native_pattern_bytes_follow_the_fixed_lexing_corpus() {
    type Case = (
        &'static str,
        &'static [u8],
        &'static [u8],
        Option<(usize, usize)>,
    );
    let cases: &[Case] = include!("fixtures/native_pattern_lexing.rs");
    assert_eq!(cases.len(), 32);
    let mut failures = Vec::new();
    for &(name, pattern, text, expected) in cases {
        let regex =
            Regex::compile_string_text(&ByteText::from_bytes(pattern), CompileOptions::default())
                .unwrap_or_else(|error| panic!("{name}: {error}"));
        let text = ByteText::from_bytes(text);
        let snapshot = Buffer::with_empty_buffer(text.clone(), false).snapshot();
        let found = regex.find(&snapshot, 0, None).unwrap();
        let actual = found.as_ref().map(|found| {
            (
                text.native_offset(found.range.start),
                text.native_offset(found.range.end),
            )
        });
        if actual != expected {
            failures.push(format!("{name}: {actual:?} != {expected:?}"));
        }
        if let Some(found) = found {
            let (start, end) = actual.unwrap();
            assert_eq!(
                found.capture(&snapshot, 0).unwrap().to_bytes(),
                text.to_bytes()[start..end],
                "{name}"
            );
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn native_pattern_values_are_checked_in_backtracking_patterns() {
    for pattern in [b"\xed\xa0\x80\\@=".as_slice(), b"\\(\xed\xa0\x80\\)\\1"] {
        let regex =
            Regex::compile_text(&ByteText::from_bytes(pattern), CompileOptions::default()).unwrap();
        for bytes in [b"aa".as_slice(), b"\xed\xa0\x81\xed\xa0\x81"] {
            let snapshot = Buffer::with_empty_buffer(ByteText::from_bytes(bytes), false).snapshot();
            assert!(regex.find(&snapshot, 0, None).unwrap().is_none());
        }
        let snapshot =
            Buffer::with_empty_buffer(ByteText::from_bytes(b"\xed\xa0\x80\xed\xa0\x80"), false)
                .snapshot();
        assert!(regex.find(&snapshot, 0, None).unwrap().is_some());
    }
}

#[test]
fn a_native_literal_keeps_the_native_start_hint_past_a_noncanonical_nul() {
    let regex = Regex::compile_text(
        &ByteText::from_bytes(b"\xed\xa0\x80"),
        CompileOptions::default(),
    )
    .unwrap();
    let text = ByteText::from_bytes(b"x\xc0\x80\xed\xa0\x80");
    let snapshot = Buffer::with_empty_buffer(text.clone(), false).snapshot();
    let found = regex.find(&snapshot, 0, None).unwrap().unwrap();
    assert_eq!(
        (
            text.native_offset(found.range.start),
            text.native_offset(found.range.end)
        ),
        (3, 6)
    );
}

#[test]
fn byte_text_parsing_keeps_the_existing_unicode_ast() {
    for pattern in [
        r"\v(a|b)+",
        "ÿ\u{301}",
        r"[^a-z]\@=\(x\)\1",
        r"\V[\c",
        "[z-a]",
    ] {
        let text = ByteText::from(pattern);
        assert_eq!(rv_regex::parse_text(&text), rv_regex::parse(pattern));
        assert_eq!(
            rv_regex::parse_string_text(&text),
            rv_regex::parse_string(pattern)
        );
    }
}

#[test]
fn noncanonical_marks_keep_atom_binding_for_negative_lookahead() {
    for (head, text, expected) in [
        (b".".as_slice(), b"a\xcc\x81".as_slice(), Some((0, 0))),
        (b"*".as_slice(), b"*\xcc\x81".as_slice(), Some((0, 0))),
        (b"a".as_slice(), b"a\xcc\x81".as_slice(), Some((0, 0))),
        (b"\\.".as_slice(), b".\xcc\x81".as_slice(), None),
    ] {
        let pattern = ByteText::from_bytes(&[head, b"\xf0\x80\x8c\x81\\@!"].concat());
        let regex = Regex::compile_string_text(&pattern, CompileOptions::default()).unwrap();
        let text = ByteText::from_bytes(text);
        let snapshot = Buffer::with_empty_buffer(text.clone(), false).snapshot();
        let actual = regex.find(&snapshot, 0, None).unwrap().map(|found| {
            (
                text.native_offset(found.range.start),
                text.native_offset(found.range.end),
            )
        });
        assert_eq!(actual, expected, "{head:?}");
    }
}

#[test]
fn native_class_literals_preserve_smartcase_and_byte_provenance() {
    let pattern = ByteText::from_bytes(b"[\xc1\x81]");
    let ast = rv_regex::parse_text(&pattern).unwrap();
    assert!(ast.has_uppercase);
    let regex = Regex::compile_text(
        &pattern,
        CompileOptions {
            ignore_case: true,
            smart_case: true,
            ..Default::default()
        },
    )
    .unwrap();
    let snapshot = Buffer::with_empty_buffer("a\nA", false).snapshot();
    assert_eq!(regex.find(&snapshot, 0, None).unwrap().unwrap().range, 2..3);
    let mut chunks = ByteText::from("[");
    chunks.push_bytes(b"\xc3");
    chunks.push_bytes(b"\x96");
    chunks.push(']');
    assert_eq!(
        rv_regex::parse_text(&chunks).unwrap(),
        rv_regex::parse("[Ö]").unwrap()
    );
}

#[test]
fn native_noncanonical_composition_keeps_pattern_and_input_step_sizes() {
    type Case = (
        &'static str,
        &'static [u8],
        &'static [u8],
        Option<(usize, usize)>,
        &'static [u8],
    );
    let cases: &[Case] = include!("fixtures/native_string_composition.rs");
    assert_eq!(cases.len(), 48);
    let mut failures = Vec::new();
    for &(name, pattern, data, span, captured) in cases {
        let regex =
            Regex::compile_string_text(&ByteText::from_bytes(pattern), CompileOptions::default())
                .unwrap();
        let text = ByteText::from_bytes(data);
        let snapshot = Buffer::with_empty_buffer(text.clone(), false).snapshot();
        let found = regex.find(&snapshot, 0, None).unwrap();
        let actual_span = found.as_ref().map(|found| {
            (
                text.native_offset(found.range.start),
                text.native_offset(found.range.end),
            )
        });
        let actual_capture = found
            .as_ref()
            .map(|found| found.capture(&snapshot, 0).unwrap().to_bytes())
            .unwrap_or_default();
        if actual_span != span || actual_capture != captured {
            failures.push(format!(
                "{name}: {actual_span:?}/{actual_capture:?} != {span:?}/{captured:?}"
            ));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
