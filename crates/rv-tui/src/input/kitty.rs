use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyEventState, KeyModifiers};

pub(super) enum Match {
    None,
    Partial,
    Key { length: usize, event: KeyEvent },
}

/// Decode CSI-u without consuming legacy CSI sequences or their parameters.
pub(super) fn parse(bytes: &[u8]) -> Match {
    let Some(parameters) = bytes.strip_prefix(b"\x1b[") else {
        return Match::None;
    };
    // The enabled disambiguation level sends a code point and modifier field.
    // Also accept the bounded event-type and alternate-code fields.
    for (index, &byte) in parameters.iter().take(128).enumerate() {
        match byte {
            b'0'..=b'9' | b';' | b':' => {}
            b'u' => {
                return match event(&parameters[..index]) {
                    Some(event) => Match::Key {
                        length: 3 + index,
                        event,
                    },
                    None => Match::None,
                };
            }
            _ => return Match::None,
        }
    }
    if parameters.len() < 128 {
        Match::Partial
    } else {
        Match::None
    }
}

fn event(parameters: &[u8]) -> Option<KeyEvent> {
    let mut fields = std::str::from_utf8(parameters).ok()?.split(';');
    let point = fields.next()?.split(':').next()?.parse::<u32>().ok()?;
    let mut modifier_fields = fields.next().unwrap_or("1").split(':');
    let encoded = modifier_fields.next()?.parse::<u16>().ok()?;
    let mask = encoded.checked_sub(1)?;
    if mask > u8::MAX.into() {
        return None;
    }
    let kind = match modifier_fields.next().unwrap_or("1") {
        "1" => KeyEventKind::Press,
        "2" => KeyEventKind::Repeat,
        "3" => KeyEventKind::Release,
        _ => return None,
    };
    let mut modifiers = KeyModifiers::NONE;
    for (bit, flag) in [
        (1, KeyModifiers::SHIFT),
        (2, KeyModifiers::ALT),
        (4, KeyModifiers::CONTROL),
        (8, KeyModifiers::SUPER),
        (16, KeyModifiers::HYPER),
        (32, KeyModifiers::META),
    ] {
        if mask & bit != 0 {
            modifiers |= flag;
        }
    }
    let (code, mut state) = code(point, modifiers)?;
    if mask & 64 != 0 {
        state |= KeyEventState::CAPS_LOCK;
    }
    if mask & 128 != 0 {
        state |= KeyEventState::NUM_LOCK;
    }
    Some(KeyEvent::new_with_kind_and_state(
        code, modifiers, kind, state,
    ))
}

fn code(point: u32, modifiers: KeyModifiers) -> Option<(KeyCode, KeyEventState)> {
    let mut state = KeyEventState::NONE;
    let code = match point {
        27 | 57344 => KeyCode::Esc,
        13 | 57345 => KeyCode::Enter,
        9 | 57346 if modifiers.contains(KeyModifiers::SHIFT) => KeyCode::BackTab,
        9 | 57346 => KeyCode::Tab,
        127 | 57347 => KeyCode::Backspace,
        57348 => KeyCode::Insert,
        57349 => KeyCode::Delete,
        57350 => KeyCode::Left,
        57351 => KeyCode::Right,
        57352 => KeyCode::Up,
        57353 => KeyCode::Down,
        57354 => KeyCode::PageUp,
        57355 => KeyCode::PageDown,
        57356 => KeyCode::Home,
        57357 => KeyCode::End,
        57364..=57398 => KeyCode::F((point - 57363) as u8),
        57399..=57408 => {
            state = KeyEventState::KEYPAD;
            KeyCode::Char(char::from(b'0' + (point - 57399) as u8))
        }
        57409..=57416 => {
            state = KeyEventState::KEYPAD;
            [
                KeyCode::Char('.'),
                KeyCode::Char('/'),
                KeyCode::Char('*'),
                KeyCode::Char('-'),
                KeyCode::Char('+'),
                KeyCode::Enter,
                KeyCode::Char('='),
                KeyCode::Char(','),
            ][(point - 57409) as usize]
        }
        57417..=57426 => {
            state = KeyEventState::KEYPAD;
            [
                KeyCode::Left,
                KeyCode::Right,
                KeyCode::Up,
                KeyCode::Down,
                KeyCode::PageUp,
                KeyCode::PageDown,
                KeyCode::Home,
                KeyCode::End,
                KeyCode::Insert,
                KeyCode::Delete,
            ][(point - 57417) as usize]
        }
        57358..=57363 | 57427..=57454 => KeyCode::Null,
        point => KeyCode::Char(char::from_u32(point)?),
    };
    Some((code, state))
}
