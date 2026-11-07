use rv_core::Buffer;
use rv_regex::{CompileOptions, Regex};

fn find(pattern: &str, text: &str, options: CompileOptions) -> Option<std::ops::Range<usize>> {
    Regex::compile(pattern, options)
        .unwrap()
        .find(&Buffer::new(text.into()).snapshot(), 0, None)
        .unwrap()
        .map(|m| m.range)
}

#[test]
fn recognized_ascii_classes_do_not_add_unicode_case_equivalents() {
    for text in ["K", "ſ"] {
        assert_eq!(find(r"[a-z]\c", text, CompileOptions::default()), None);
    }
    assert_eq!(find(r"[a-z]\c", "K", CompileOptions::default()), Some(0..1));
}

#[test]
fn literal_and_general_classes_use_the_fixed_native_fold_table() {
    let upper = '\u{1c89}';
    let lower = "\u{1c8a}";
    for pattern in [format!(r"{upper}\c"), format!(r"[{upper}]\c")] {
        assert_eq!(find(&pattern, lower, CompileOptions::default()), None);
    }
    assert_eq!(find(r"[k]\c", "K", CompileOptions::default()), Some(0..3));
}

#[test]
fn smartcase_uses_native_uppercase_including_titlecase() {
    let options = CompileOptions {
        ignore_case: true,
        smart_case: true,
        ..CompileOptions::default()
    };
    for pattern in ["ǅ", "[ǅ]"] {
        assert_eq!(find(pattern, "ǆ", options.clone()), None);
    }
    assert_eq!(find("\u{1c89}a", "\u{1c89}A", options), Some(0..4));
}

#[test]
fn backreferences_keep_native_fold_and_byte_length_constraints() {
    assert_eq!(
        find(r"\(.\)\1\c", "\u{1c89}\u{1c8a}", CompileOptions::default()),
        None
    );
    for text in ["kK", "Kk", "sſ", "ſs", "ßẞ", "ẞß"] {
        assert_eq!(
            find(r"\(.\)\1\c", text, CompileOptions::default()),
            None,
            "{text}"
        );
    }
    assert_eq!(
        find(r"\(.\)\1\c", "Σσ", CompileOptions::default()),
        Some(0..4)
    );
    for text in ["kKKk", "sſſs", "ßẞẞß", "ΣςςΣ"] {
        assert_eq!(
            find(r"\(..\)\1\c", text, CompileOptions::default()),
            Some(0..text.len()),
            "{text}"
        );
    }
}

#[test]
fn literal_fast_path_preserves_native_byte_ends() {
    for (pattern, text, end) in [
        (r"ß\c", "ẞ", 2),
        (r"Å\c", "Å", 2),
        (r"ſ\c", "S", 2),
        (r"K\c", "k", 3),
    ] {
        assert_eq!(
            find(pattern, text, CompileOptions::default()),
            Some(0..end),
            "{pattern} {text}"
        );
    }
    for (pattern, text) in [(r"k\c", "K"), (r"s\c", "ſ"), (r"Åx\c", "Åx")] {
        assert_eq!(
            find(pattern, text, CompileOptions::default()),
            None,
            "{pattern} {text}"
        );
    }
}

#[test]
fn partial_literal_captures_preserve_original_bytes() {
    for (pattern, text, bytes) in [(r"ß\c", "ẞ", vec![0xe1, 0xba]), (r"ſ\c", "S", vec![b'S'])] {
        let snapshot = Buffer::new(text.into()).snapshot();
        let found = Regex::compile(pattern, CompileOptions::default())
            .unwrap()
            .find(&snapshot, 0, None)
            .unwrap()
            .unwrap();
        assert_eq!(found.capture(&snapshot, 0).unwrap().to_bytes(), bytes);
        assert_eq!(snapshot.text(), text);
    }
}

#[test]
fn partial_literal_highlights_continue_at_scalar_and_line_boundaries() {
    for (pattern, text, painted) in [
        (r"ß\c", "ẞẞ", vec![0, 1, 3, 4]),
        (r"ſ\c", "S\nS", vec![0, 2]),
        (r"K\c", "k\nk", vec![0, 2]),
    ] {
        let snapshot = Buffer::new(text.into()).snapshot();
        let map = Regex::compile(pattern, CompileOptions::default())
            .unwrap()
            .highlights(&snapshot, None, || false)
            .unwrap()
            .unwrap();
        assert_eq!(
            (0..snapshot.len_bytes())
                .filter(|&b| map.contains(b))
                .collect::<Vec<_>>(),
            painted
        );
    }
}
