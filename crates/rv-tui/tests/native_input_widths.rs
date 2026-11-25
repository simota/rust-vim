use rv_tui::{DecodedInput, InputDecoder, KeyCode, KeyEvent, KeyModifiers};
#[test]
fn native_widths_keep_raw_utf8_escapes_and_legacy_atom_lengths() {
    let mut decoder = InputDecoder::native_utf8();
    let keys = decoder.push(&[
        0, 0xc2, 0x80, 0xc1, 0xa1, 0xfd, b'x', b'x', b'x', b'x', b'x',
    ]);
    assert_eq!(keys.len(), 4);
    assert_eq!(decoder.take_native_widths(), [3, 4, 2, 6]);
    assert_eq!(decoder.native_pending_len(), 0);
    assert!(decoder.push(&[0xc3]).is_empty());
    assert_eq!(decoder.native_pending_len(), 1);
    assert_eq!(decoder.finish(), [DecodedInput::InvalidByte(0xc3)]);
    assert_eq!(decoder.take_native_widths(), [1]);
}
#[test]
fn named_and_protocol_keys_use_normalized_native_widths() {
    let mut decoder = InputDecoder::default();
    decoder
        .bind_fallback(
            b"\x1b[99;5u",
            KeyEvent::new(KeyCode::Char('\x03'), KeyModifiers::NONE),
        )
        .unwrap();
    decoder.set_named_codes([(*b"kl", b"\x1b[1;*D".as_slice()), (*b"zz", b"\x1b[999~")]);
    assert_eq!(decoder.push(b"\x1b[999~").len(), 1);
    assert_eq!(decoder.take_native_widths(), [3]);
    assert_eq!(decoder.push(b"\x1b[1;5D").len(), 1);
    assert_eq!(decoder.take_native_widths(), [6]);
    assert_eq!(decoder.push(b"\x1b[99;5u").len(), 1);
    assert_eq!(decoder.take_native_widths(), [1]);
    assert!(decoder.push(b"\x1b[1;").is_empty());
    assert_eq!(decoder.native_pending_len(), 4);
    assert_eq!(decoder.expire().len(), 4);
    assert_eq!(decoder.take_native_widths(), [1, 1, 1, 1]);
}

#[test]
fn raw_termcode_staging_preserves_bytes_and_defers_expansion_width() {
    let mut decoder = InputDecoder::native_utf8();
    decoder.preserve_raw_termcodes();
    decoder.set_named_codes([(*b"kb", b"\x7f".as_slice())]);
    let output = decoder.push(b"\x7f");
    assert_eq!(
        output,
        vec![DecodedInput::RawTermcode {
            bytes: vec![127],
            decoded: Box::new(DecodedInput::Termcode {
                name: *b"kb",
                modifiers: rv_tui::KeyModifiers::NONE
            }),
        }]
    );
    assert_eq!(decoder.take_native_widths(), vec![1]);
}

#[test]
fn physical_utf8_keeps_complete_non_scalar_keys_across_reads() {
    let mut decoder = InputDecoder::native_utf8();
    for (bytes, value) in [
        (b"\xed\xa0\x80".as_slice(), 0xd800),
        (b"\xf4\x90\x80\x80", 0x110000),
        (b"\xf8\x88\x80\x80\x80", 0x200000),
        (b"\xfd\xbf\xbf\xbf\xbf\xbf", 0x7fffffff),
    ] {
        let (last, prefix) = bytes.split_last().unwrap();
        assert!(decoder.push(prefix).is_empty());
        assert!(!decoder.needs_timeout());
        assert_eq!(
            decoder.push(&[*last]),
            [DecodedInput::NativeCodepoint(value)]
        );
        assert_eq!(
            decoder.take_native_widths(),
            [InputDecoder::native_bytes_len(bytes)]
        );
    }

    assert_eq!(decoder.push(b"\xff"), [DecodedInput::InvalidByte(0xff)]);
}
