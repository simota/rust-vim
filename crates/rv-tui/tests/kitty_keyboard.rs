use rv_tui::{DecodedInput, InputDecoder, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

#[test]
fn csi_u_preserves_ctrl_i_independently_of_tab_at_every_packet_boundary() {
    let bytes = b"\x1b[105;5u\t\x1b[9u";
    let control_i =
        DecodedInput::KittyKey(KeyEvent::new(KeyCode::Char('i'), KeyModifiers::CONTROL));
    let tab = KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE);
    let expected = [
        control_i,
        DecodedInput::Key(tab),
        DecodedInput::KittyKey(tab),
    ];
    for split in 0..=bytes.len() {
        let mut decoder = InputDecoder::default();
        decoder.set_kitty_keyboard(true);
        let mut result = decoder.push(&bytes[..split]);
        result.extend(decoder.push(&bytes[split..]));
        assert_eq!(result, expected, "{split}");
    }
}

#[test]
fn legacy_escape_and_modified_special_keys_can_share_the_decoder() {
    let mut decoder = InputDecoder::default();
    decoder.set_kitty_keyboard(true);
    assert!(decoder.push(b"\x1b").is_empty());
    assert_eq!(
        decoder.expire(),
        [DecodedInput::Key(KeyEvent::new(
            KeyCode::Esc,
            KeyModifiers::NONE
        ))]
    );
    assert_eq!(
        decoder.push(b"\x1b[A"),
        [DecodedInput::Key(KeyEvent::new(
            KeyCode::Up,
            KeyModifiers::NONE
        ))]
    );
    assert_eq!(
        decoder.push(b"\x1b[57352;5:2u"),
        [DecodedInput::KittyKey(KeyEvent::new_with_kind(
            KeyCode::Up,
            KeyModifiers::CONTROL,
            KeyEventKind::Repeat
        ))]
    );
    assert_eq!(
        decoder.push(b"\x1b[97;1:3u"),
        [DecodedInput::KittyKey(KeyEvent::new_with_kind(
            KeyCode::Char('a'),
            KeyModifiers::NONE,
            KeyEventKind::Release
        ))]
    );
}
