use rv_tui::{DecodedInput, InputDecoder, KeyCode, KeyEvent, KeyModifiers};

const BEGIN: &[u8] = b"\x1b[200~";
const END: &[u8] = b"\x1b[201~";

#[test]
fn a_paste_is_one_literal_event_at_every_packet_boundary() {
    let literal = b"X\x1b[A\n\x1b[201+\xff\tW";
    let packet = [BEGIN, literal, END, b"j"].concat();
    for split in 0..=packet.len() {
        let mut decoder = InputDecoder::default();
        decoder.configure_bracketed_paste(BEGIN, END);
        decoder.preserve_raw_termcodes();
        let mut effects = decoder.push(&packet[..split]);
        let mut lengths = decoder.take_raw_lengths();
        effects.extend(decoder.push(&packet[split..]));
        lengths.extend(decoder.take_raw_lengths());
        assert_eq!(
            effects,
            [
                DecodedInput::Paste(literal.to_vec()),
                DecodedInput::Key(KeyEvent::new(KeyCode::Char('j'), KeyModifiers::NONE)),
            ],
            "{split}"
        );
        assert_eq!(lengths, [packet.len() - 1, 1], "{split}");
    }
}

#[test]
fn active_paste_does_not_use_the_escape_deadline_or_fill_the_key_typeahead() {
    let mut decoder = InputDecoder::default();
    decoder.configure_bracketed_paste(BEGIN, END);
    assert!(decoder.push(b"\x1b[20").is_empty());
    assert!(decoder.needs_timeout());
    assert!(decoder.push(b"0~").is_empty());
    let payload = vec![b'Y'; 8192];
    for chunk in payload.chunks(17) {
        assert!(decoder.push(chunk).is_empty());
        assert!(!decoder.needs_timeout());
        assert!(decoder.expire().is_empty());
        assert_eq!(decoder.native_pending_len(), 0);
    }
    assert_eq!(decoder.push(END), [DecodedInput::Paste(payload)]);
}

#[test]
fn changing_the_markers_does_not_reparse_a_started_paste_as_keys() {
    let mut decoder = InputDecoder::default();
    decoder.configure_bracketed_paste(b"begin", b"end");
    assert!(decoder.push(b"beginliteral").is_empty());
    decoder.configure_bracketed_paste(b"newbegin", b"newend");
    assert_eq!(
        decoder.push(b"end"),
        [DecodedInput::Paste(b"literal".to_vec())]
    );
    assert_eq!(
        decoder.push(b"newbegintextnewend"),
        [DecodedInput::Paste(b"text".to_vec())]
    );
}
