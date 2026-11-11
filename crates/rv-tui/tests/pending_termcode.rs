use rv_tui::{DecodedInput, InputDecoder, KeyCode, KeyEvent, KeyModifiers};

fn literal(c: char) -> DecodedInput {
    DecodedInput::Key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE))
}

#[test]
fn consuming_a_raw_mapping_prefix_invalidates_the_original_code() {
    for prefix in [b"a".as_slice(), "λ".as_bytes(), &[0xff]] {
        let mut code = prefix.to_vec();
        code.push(b'l');
        let mut input = InputDecoder::native_utf8();
        input.set_named_codes([(*b"kl", code.as_slice())]);
        input.take_native_widths();
        assert!(input.push(prefix).is_empty());
        assert_eq!(input.pending_bytes(), prefix);
        assert!(input.discard_pending_prefix(prefix.len()).is_empty());
        assert!(!input.needs_timeout());
        assert_eq!(input.push(b"l"), vec![literal('l')]);
        assert_eq!(input.take_native_widths(), vec![1]);
    }
}

#[test]
fn discarded_prefix_can_leave_a_literal_and_a_different_partial_code() {
    let mut input = InputDecoder::native_utf8();
    input.preserve_raw_termcodes();
    input.set_named_codes([(*b"kl", b"abcd".as_slice()), (*b"zz", b"cx".as_slice())]);
    input.take_native_widths();
    assert!(input.push(b"abc").is_empty());
    assert_eq!(input.discard_pending_prefix(1), vec![literal('b')]);
    assert_eq!(input.take_native_widths(), vec![1]);
    assert_eq!(input.pending_bytes(), b"c");
    assert!(input.needs_timeout());
    assert_eq!(
        input.push(b"x"),
        vec![DecodedInput::RawTermcode {
            bytes: b"cx".to_vec(),
            decoded: Box::new(DecodedInput::Termcode {
                name: *b"zz",
                modifiers: KeyModifiers::NONE
            }),
        }]
    );
    assert_eq!(input.take_native_widths(), vec![2]);
    assert!(input.pending_bytes().is_empty());
}

#[test]
fn raw_lengths_keep_legacy_and_invalid_sequences_instead_of_reencoding_keys() {
    let mut input = InputDecoder::native_utf8();
    let keys = input.push(&[0xc1, 0xa1, 0xfd, b'x', b'x', b'x', b'x', b'x', 0xc3]);
    assert_eq!(keys, vec![literal('a'), DecodedInput::InvalidByte(0xfd)]);
    assert_eq!(input.take_raw_lengths(), vec![2, 6]);
    assert_eq!(input.pending_bytes(), &[0xc3]);
    assert_eq!(input.finish(), vec![DecodedInput::InvalidByte(0xc3)]);
    assert_eq!(input.take_raw_lengths(), vec![1]);
}

#[test]
fn raw_lengths_remain_distinct_from_normalized_terminal_widths() {
    let mut input = InputDecoder::native_utf8();
    input.set_named_codes([(*b"kl", b"al".as_slice())]);
    input.take_native_widths();
    input.take_raw_lengths();
    assert_eq!(
        input.push(b"al"),
        vec![DecodedInput::Termcode {
            name: *b"kl",
            modifiers: KeyModifiers::NONE
        }]
    );
    assert_eq!(input.take_native_widths(), vec![3]);
    assert_eq!(input.take_raw_lengths(), vec![2]);
}
