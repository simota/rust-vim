use rv_tui::{DecodedInput, InputDecoder, KeyCode, KeyEvent, KeyModifiers};

#[test]
fn focus_reports_are_not_typed_keys_and_survive_every_packet_boundary() {
    let bytes = b"\x1b[I\x1b[O\x1b[105;5uj";
    let expected = [
        DecodedInput::FocusGained,
        DecodedInput::FocusLost,
        DecodedInput::KittyKey(KeyEvent::new(KeyCode::Char('i'), KeyModifiers::CONTROL)),
        DecodedInput::Key(KeyEvent::new(KeyCode::Char('j'), KeyModifiers::NONE)),
    ];
    for split in 0..=bytes.len() {
        let mut decoder = InputDecoder::default();
        decoder.enable_focus_reporting();
        decoder.set_kitty_keyboard(true);
        let mut events = decoder.push(&bytes[..split]);
        events.extend(decoder.push(&bytes[split..]));
        assert_eq!(events, expected, "{split}");
    }
}

#[test]
fn focus_controls_in_a_paste_are_literal_bytes() {
    let mut decoder = InputDecoder::default();
    decoder.enable_focus_reporting();
    decoder.configure_bracketed_paste(b"\x1b[200~", b"\x1b[201~");
    assert_eq!(
        decoder.push(b"\x1b[200~\x1b[I\x1b[O\x1b[201~"),
        [DecodedInput::Paste(b"\x1b[I\x1b[O".to_vec())]
    );
}
