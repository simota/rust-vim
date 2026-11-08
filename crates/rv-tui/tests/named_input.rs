use rv_tui::{DecodedInput, InputDecoder, KeyCode, KeyEvent, KeyModifiers};
fn code(name: [u8; 2], modifiers: KeyModifiers) -> DecodedInput {
    DecodedInput::Termcode { name, modifiers }
}
fn plain(c: char) -> DecodedInput {
    DecodedInput::Key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE))
}
#[test]
fn native_names_determine_priority_and_identical_bytes_keep_distinct_names() {
    let mut input = InputDecoder::default();
    input.set_named_codes([(*b"zz", b"abc".as_slice()), (*b"aa", b"ab".as_slice())]);
    assert_eq!(
        input.push(b"abc"),
        vec![code(*b"aa", KeyModifiers::NONE), plain('c')]
    );
    input.set_named_codes([(*b"zz", b"ab".as_slice()), (*b"aa", b"ab".as_slice())]);
    assert_eq!(input.push(b"ab"), vec![code(*b"aa", KeyModifiers::NONE)]);
}
#[test]
fn later_values_override_defaults_by_name_and_empty_or_nul_values_remove_codes() {
    let mut input = InputDecoder::default();
    input.set_named_codes([
        (*b"aa", b"abc".as_slice()),
        (*b"aa", b"XY\0ignored".as_slice()),
        (*b"zz", b"foo".as_slice()),
        (*b"zz", b"".as_slice()),
    ]);
    assert_eq!(
        input.push(b"XYabcfoo"),
        vec![
            code(*b"aa", KeyModifiers::NONE),
            plain('a'),
            plain('b'),
            plain('c'),
            plain('f'),
            plain('o'),
            plain('o')
        ]
    );
}
#[test]
fn reconfiguration_rechecks_pending_bytes_without_losing_a_prefix() {
    let mut input = InputDecoder::default();
    input.set_named_codes([(*b"aa", b"abc".as_slice())]);
    assert!(input.push(b"ab").is_empty());
    assert!(input.needs_timeout());
    assert_eq!(
        input.set_named_codes([(*b"aa", b"ab".as_slice())]),
        vec![code(*b"aa", KeyModifiers::NONE)]
    );
    assert!(!input.needs_timeout());
    assert!(input.push(b"a").is_empty());
    assert_eq!(
        input.set_named_codes([(*b"aa", b"".as_slice())]),
        vec![plain('a')]
    );
}
#[test]
fn native_keypad_literal_duplicate_prefers_the_later_equivalent_code() {
    let mut input = InputDecoder::default();
    input.set_named_codes([(*b"K1", b"xyz".as_slice()), (*b"kh", b"xyz".as_slice())]);
    assert_eq!(input.push(b"xyz"), vec![code(*b"kh", KeyModifiers::NONE)]);
}
#[test]
fn optional_xterm_modifiers_and_literal_star_work_across_every_split() {
    for (pattern, unmodified, shifted) in [
        (
            b"\x1bO*Z".as_slice(),
            b"\x1bOZ".as_slice(),
            b"\x1bO2Z".as_slice(),
        ),
        (b"\x1b[5;*Z", b"\x1b[5Z", b"\x1b[5;2Z"),
        (b"\x1b[@;*Z", b"\x1b[Z", b"\x1b[1;2Z"),
    ] {
        for (bytes, modifiers) in [
            (unmodified, KeyModifiers::NONE),
            (shifted, KeyModifiers::SHIFT),
            (pattern, KeyModifiers::NONE),
        ] {
            for split in 0..=bytes.len() {
                let mut input = InputDecoder::default();
                input.set_named_codes([(*b"aa", pattern)]);
                let mut actual = input.push(&bytes[..split]);
                actual.extend(input.push(&bytes[split..]));
                assert_eq!(
                    actual,
                    vec![code(*b"aa", modifiers)],
                    "{pattern:?} {bytes:?} {split}"
                );
            }
        }
    }
}
#[test]
fn all_modifier_bits_and_partial_numbers_are_retained_until_the_final_byte() {
    for number in 1..=16 {
        let mut input = InputDecoder::default();
        input.set_named_codes([(*b"aa", b"\x1bO*Z".as_slice())]);
        assert!(input.push(format!("\x1bO{number}").as_bytes()).is_empty());
        assert!(input.needs_timeout());
        let mut modifiers = KeyModifiers::NONE;
        let bits = number - 1;
        for (bit, flag) in [
            (1, KeyModifiers::SHIFT),
            (2, KeyModifiers::ALT),
            (4, KeyModifiers::CONTROL),
            (8, KeyModifiers::META),
        ] {
            if bits & bit != 0 {
                modifiers |= flag;
            }
        }
        assert_eq!(input.push(b"Z"), vec![code(*b"aa", modifiers)]);
    }
}
#[test]
fn expiry_returns_unfinished_modifier_sequences_as_literal_keys() {
    let mut input = InputDecoder::default();
    input.set_named_codes([(*b"aa", b"\x1b[5;*Z".as_slice())]);
    assert!(input.push(b"\x1b[5;12").is_empty());
    assert_eq!(
        input.expire(),
        vec![
            DecodedInput::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
            plain('['),
            plain('5'),
            plain(';'),
            plain('1'),
            plain('2')
        ]
    );
}
