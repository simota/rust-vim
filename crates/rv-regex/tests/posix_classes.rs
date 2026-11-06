use rv_core::Buffer;
use rv_regex::{CompileOptions, Regex};

fn belongs(name: &str, text: &str, negated: bool, ignore_case: bool) -> bool {
    Regex::compile(
        &format!("[{}[:{name}:]]", if negated { "^" } else { "" }),
        CompileOptions {
            ignore_case,
            ..CompileOptions::default()
        },
    )
    .unwrap()
    .find(&Buffer::new(text.into()).snapshot(), 0, None)
    .unwrap()
    .is_some()
}

#[test]
fn named_lower_uses_native_simple_case_conversion() {
    for (text, expected) in [
        ("é", true),
        ("µ", true),
        ("σ", true),
        ("ς", true),
        ("ß", true),
        ("ǅ", true),
        ("ⅰ", true),
        ("ı", true),
        ("É", false),
        ("ª", false),
        ("º", false),
        ("ᵃ", false),
        ("日", false),
    ] {
        for ignore in [false, true] {
            assert_eq!(belongs("lower", text, false, ignore), expected, "{text}");
            assert_eq!(belongs("lower", text, true, ignore), !expected, "{text}");
        }
    }
}

#[test]
fn named_upper_includes_titlecase_and_non_ascii_uppercase() {
    for (text, expected) in [
        ("É", true),
        ("Σ", true),
        ("K", true),
        ("Å", true),
        ("ǅ", true),
        ("İ", true),
        ("ẞ", true),
        ("Ⅰ", true),
        ("é", false),
        ("ı", false),
        ("ß", false),
        ("日", false),
    ] {
        for ignore in [false, true] {
            assert_eq!(belongs("upper", text, false, ignore), expected, "{text}");
            assert_eq!(belongs("upper", text, true, ignore), !expected, "{text}");
        }
    }
}

#[test]
fn named_print_preserves_native_printable_and_nonprintable_ranges() {
    for (text, expected) in [
        ("é", true),
        ("日", true),
        ("😀", true),
        ("\u{a0}", true),
        ("\u{85}", false),
        ("\u{200b}", false),
        ("\u{2060}", false),
    ] {
        assert_eq!(belongs("print", text, false, false), expected, "{text:?}");
        assert_eq!(belongs("print", text, true, false), !expected, "{text:?}");
    }
    assert!(!belongs("print", "\0", false, false));
    assert!(!belongs("print", "\n", false, false));
}
