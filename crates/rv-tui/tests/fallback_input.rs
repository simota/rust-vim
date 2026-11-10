use rv_tui::{DecodedInput, InputDecoder, KeyCode, KeyEvent, KeyModifiers};
fn interrupt() -> KeyEvent {
    KeyEvent::new(KeyCode::Char('\x03'), KeyModifiers::NONE)
}
#[test]
fn fallback_survives_table_updates_while_a_protocol_code_is_partial() {
    let mut decoder = InputDecoder::default();
    decoder
        .bind_fallback(b"\x1b[27;5;99~", interrupt())
        .unwrap();
    assert!(decoder.push(b"\x1b[27;").is_empty());
    assert!(
        decoder
            .set_named_codes([(*b"zz", b"ABC".as_slice())])
            .is_empty()
    );
    assert_eq!(decoder.push(b"5;99~"), vec![DecodedInput::Key(interrupt())]);
    assert!(!decoder.needs_timeout());
}
#[test]
fn named_codes_override_fallback_and_removing_them_restores_protocol_decoding() {
    let mut decoder = InputDecoder::default();
    let code = b"\x1b[99;5u";
    assert!(decoder.bind_fallback(b"", interrupt()).is_err());
    decoder.bind_fallback(code, interrupt()).unwrap();
    decoder.set_named_codes([(*b"zz", code.as_slice())]);
    assert_eq!(
        decoder.push(code),
        vec![DecodedInput::Termcode {
            name: *b"zz",
            modifiers: KeyModifiers::NONE
        }]
    );
    decoder.set_named_codes([]);
    assert_eq!(decoder.push(code), vec![DecodedInput::Key(interrupt())]);
    assert!(decoder.push(b"\x1b[99;5").is_empty());
    let literal = decoder.expire();
    assert_eq!(literal.len(), 6);
    assert_eq!(
        literal[0],
        DecodedInput::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE))
    );
    assert!(!literal.contains(&DecodedInput::Key(interrupt())));
}
