use rv_tui::{DecodedInput, InputDecoder, KeyCode, KeyEvent, KeyModifiers};
fn key(code: KeyCode) -> DecodedInput {
    DecodedInput::Key(KeyEvent::new(code, KeyModifiers::NONE))
}
fn alt(c: char) -> KeyEvent {
    KeyEvent::new(KeyCode::Char(c), KeyModifiers::ALT)
}
#[test]
fn unknown_escape_suffix_is_separate_even_before_expiry() {
    let mut input = InputDecoder::default();
    assert!(input.push(b"\x1b").is_empty());
    assert!(input.needs_timeout());
    assert_eq!(
        input.push(b":"),
        vec![key(KeyCode::Esc), key(KeyCode::Char(':'))]
    );
    assert!(!input.needs_timeout());
}
#[test]
fn a_registered_alt_code_spans_reads_and_expiry_keeps_its_suffix_literal() {
    let mut input = InputDecoder::default();
    input.bind(b"\x1bx", alt('x')).unwrap();
    assert!(input.push(b"\x1b").is_empty());
    assert_eq!(input.push(b"x"), vec![DecodedInput::Key(alt('x'))]);
    assert!(input.push(b"\x1b").is_empty());
    assert_eq!(input.expire(), vec![key(KeyCode::Esc)]);
    assert_eq!(input.push(b"x"), vec![key(KeyCode::Char('x'))]);
}
#[test]
fn all_read_partitions_preserve_codes_unicode_controls_and_literal_escape() {
    let bytes = "\x1b[Aλ\x1bOP\t\r\n\x7f\0\x1b:".as_bytes();
    let expected = vec![
        key(KeyCode::Up),
        key(KeyCode::Char('λ')),
        key(KeyCode::F(1)),
        key(KeyCode::Tab),
        key(KeyCode::Enter),
        key(KeyCode::Char('\n')),
        key(KeyCode::Backspace),
        key(KeyCode::Char('\0')),
        key(KeyCode::Esc),
        key(KeyCode::Char(':')),
    ];
    for cuts in 0..(1usize << (bytes.len() - 1)) {
        let mut input = InputDecoder::default();
        let mut actual = Vec::new();
        let mut start = 0;
        for end in 1..=bytes.len() {
            if end == bytes.len() || cuts & (1 << (end - 1)) != 0 {
                actual.extend(input.push(&bytes[start..end]));
                start = end;
            }
        }
        assert_eq!(actual, expected, "partition {cuts}");
        assert!(!input.needs_timeout());
    }
}
#[test]
fn expiry_of_a_partial_csi_keeps_every_unmatched_byte() {
    let mut input = InputDecoder::default();
    assert!(input.push(b"\x1b[").is_empty());
    assert_eq!(
        input.expire(),
        vec![key(KeyCode::Esc), key(KeyCode::Char('['))]
    );
    assert_eq!(input.push(b"A"), vec![key(KeyCode::Char('A'))]);
}
#[test]
fn utf8_fragments_are_not_termcode_deadlines_and_invalid_bytes_are_lossless() {
    let mut input = InputDecoder::default();
    assert!(input.push(&[0xe6, 0x97]).is_empty());
    assert!(!input.needs_timeout());
    assert!(input.expire().is_empty());
    assert_eq!(
        input.push(&[0xa5, 0xff, 0xc2, b'X']),
        vec![
            key(KeyCode::Char('日')),
            DecodedInput::InvalidByte(0xff),
            DecodedInput::InvalidByte(0xc2),
            key(KeyCode::Char('X'))
        ]
    );
}
#[test]
fn overlapping_codes_follow_priority_and_timeout_does_not_fall_back() {
    let mut short = InputDecoder::default();
    short.bind(b"\x1bx", alt('x')).unwrap();
    short.bind(b"\x1bxy", alt('y')).unwrap();
    assert_eq!(short.push(b"\x1bx"), vec![DecodedInput::Key(alt('x'))]);
    assert_eq!(short.push(b"y"), vec![key(KeyCode::Char('y'))]);
    let mut long = InputDecoder::default();
    long.bind(b"\x1bxy", alt('x')).unwrap();
    long.bind(b"\x1bx", alt('y')).unwrap();
    assert!(long.push(b"\x1bx").is_empty());
    assert_eq!(long.push(b"y"), vec![DecodedInput::Key(alt('x'))]);
    assert!(long.push(b"\x1bx").is_empty());
    assert_eq!(
        long.expire(),
        vec![key(KeyCode::Esc), key(KeyCode::Char('x'))]
    );
    assert!(long.push(b"\x1bx").is_empty());
    assert_eq!(
        long.push(b"z"),
        vec![DecodedInput::Key(alt('y')), key(KeyCode::Char('z'))]
    );
}
#[test]
fn rebinding_and_removal_do_not_leave_an_obsolete_prefix() {
    let mut input = InputDecoder::default();
    assert!(input.bind(b"", alt('x')).is_err());
    input.bind(b"\x1bx", alt('x')).unwrap();
    input.bind(b"\x1bx", alt('z')).unwrap();
    assert_eq!(input.push(b"\x1bx"), vec![DecodedInput::Key(alt('z'))]);
    assert!(input.unbind(b"\x1bx"));
    assert!(!input.unbind(b"\x1bx"));
    assert_eq!(
        input.push(b"\x1bx"),
        vec![key(KeyCode::Esc), key(KeyCode::Char('x'))]
    );
}

#[test]
fn xterm_home_end_codes_preserve_keypad_origin_and_unknown_csi_is_literal() {
    let mut input = InputDecoder::default();
    assert_eq!(
        input.push(b"\x1b[H\x1b[F"),
        vec![
            key(KeyCode::Esc),
            key(KeyCode::Char('[')),
            key(KeyCode::Char('H')),
            key(KeyCode::Esc),
            key(KeyCode::Char('[')),
            key(KeyCode::Char('F'))
        ]
    );
    let result = input.push(b"\x1b[1~\x1b[4~");
    assert_eq!(
        result,
        vec![
            DecodedInput::Key(KeyEvent::new_with_kind_and_state(
                KeyCode::Home,
                KeyModifiers::NONE,
                rv_tui::KeyEventKind::Press,
                rv_tui::KeyEventState::KEYPAD
            )),
            DecodedInput::Key(KeyEvent::new_with_kind_and_state(
                KeyCode::End,
                KeyModifiers::NONE,
                rv_tui::KeyEventKind::Press,
                rv_tui::KeyEventState::KEYPAD
            ))
        ]
    );
}

#[test]
fn end_of_input_flushes_partial_codes_and_truncated_utf8_without_losing_bytes() {
    let mut input = InputDecoder::default();
    assert!(input.push(&[0xe6, 0x97]).is_empty());
    assert_eq!(
        input.finish(),
        vec![
            DecodedInput::InvalidByte(0xe6),
            DecodedInput::InvalidByte(0x97)
        ]
    );
    assert!(!input.needs_timeout());
    assert!(input.push(b"\x1b[").is_empty());
    assert_eq!(
        input.finish(),
        vec![key(KeyCode::Esc), key(KeyCode::Char('['))]
    );
    assert!(input.finish().is_empty());
}
