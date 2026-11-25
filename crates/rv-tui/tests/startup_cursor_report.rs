use rv_tui::{DecodedInput, InputDecoder, KeyCode, KeyEvent, KeyModifiers};

fn key(code: KeyCode) -> DecodedInput {
    DecodedInput::Key(KeyEvent::new(code, KeyModifiers::NONE))
}

#[test]
fn terminal_cursor_reports_are_recognized_during_startup() {
    let mut decoder = InputDecoder::default();
    decoder.expect_startup_cursor_reports(true, true);
    let data = b"\x1b[2;3R\x1b[3;1Rx";
    assert_eq!(
        decoder.push(data),
        [
            DecodedInput::CursorPositionReport { row: 2, column: 3 },
            DecodedInput::CursorPositionReport { row: 3, column: 1 },
            key(KeyCode::Char('x')),
        ]
    );
    assert_eq!(decoder.take_raw_lengths(), [6, 6, 1]);
    assert!(
        !decoder
            .push(b"\x1b[2;3R")
            .iter()
            .any(|input| { matches!(input, DecodedInput::CursorPositionReport { .. }) })
    );
}

#[test]
fn split_compatibility_reply_does_not_consume_function_or_user_keys() {
    let mut decoder = InputDecoder::default();
    decoder.expect_startup_cursor_reports(false, true);
    let termcode = b"\x1bOR";
    assert_eq!(decoder.push(termcode), [key(KeyCode::F(3))]);
    for byte in b"\x1b[3;1" {
        assert!(decoder.push(&[*byte]).is_empty());
    }
    assert_eq!(
        decoder.push(b"Ry"),
        [
            DecodedInput::CursorPositionReport { row: 3, column: 1 },
            key(KeyCode::Char('y')),
        ]
    );
    assert!(
        !decoder
            .push(b"\x1b[2;3R")
            .iter()
            .any(|input| { matches!(input, DecodedInput::CursorPositionReport { .. }) })
    );
}

#[test]
fn invalid_or_incomplete_cursor_reply_replays_keys() {
    let mut decoder = InputDecoder::default();
    decoder.expect_startup_cursor_reports(true, true);
    assert!(decoder.push(b"\x1b[2;").is_empty());
    assert_eq!(
        decoder.expire(),
        [
            KeyCode::Esc,
            KeyCode::Char('['),
            KeyCode::Char('2'),
            KeyCode::Char(';')
        ]
        .map(key)
    );
    assert!(
        !decoder
            .push(b"\x1b[2;65536R")
            .iter()
            .any(|input| { matches!(input, DecodedInput::CursorPositionReport { .. }) })
    );
    assert_eq!(
        decoder.push(b"\x9b2;2R"),
        [DecodedInput::CursorPositionReport { row: 2, column: 2 }]
    );
}
