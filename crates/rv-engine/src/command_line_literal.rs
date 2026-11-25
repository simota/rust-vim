use crate::{Editor, Effect, Key};
use rv_core::ByteText;

#[derive(Default)]
pub(super) struct LiteralNumber {
    value: i32,
    digits: u8,
    hex: bool,
    octal: bool,
    unicode: u8,
    pub(super) no_reduce_keys: bool,
}
impl LiteralNumber {
    pub(super) fn start(key: Key) -> Self {
        Self {
            no_reduce_keys: matches!(key, Key::Modified { modifiers, .. } if modifiers & 2 != 0),
            ..Self::default()
        }
    }

    pub(super) fn push(&mut self, code: i32) -> Option<(i32, bool)> {
        if code == i32::from(b'x') || code == i32::from(b'X') {
            self.hex = true;
        } else if code == i32::from(b'o') || code == i32::from(b'O') {
            self.octal = true;
        } else if code == i32::from(b'u') || code == i32::from(b'U') {
            self.unicode = code as u8;
        } else {
            let base = if self.hex || self.unicode != 0 {
                16
            } else if self.octal {
                8
            } else {
                10
            };
            let digit = u32::try_from(code)
                .ok()
                .and_then(char::from_u32)
                .and_then(|c| c.to_digit(base));
            let Some(digit) = digit else {
                let value = if self.digits == 0 {
                    if code == -22783 { 10 } else { code }
                } else {
                    self.value
                };
                return Some((
                    if value == 0 { 10 } else { value },
                    self.digits != 0 && code != 0,
                ));
            };
            self.value = self
                .value
                .wrapping_mul(base as i32)
                .wrapping_add(digit as i32);
            self.digits += 1;
        }
        if self.value > 255 && self.unicode == 0 {
            self.value = 255;
        }
        let limit = if self.hex {
            2
        } else if self.unicode == b'u' {
            4
        } else if self.unicode == b'U' {
            8
        } else {
            3
        };
        (self.digits >= limit).then_some((if self.value == 0 { 10 } else { self.value }, false))
    }
}
impl Editor {
    pub fn insert_literal_preview(&self) -> Option<char> {
        let literal = self.insert_literal.as_ref()?;
        (literal.digits == 0 && !literal.hex && !literal.octal && literal.unicode == 0)
            .then_some('^')
    }

    pub(super) fn consume_literal_protocol(&mut self, code: i32) -> Option<(i32, u8)> {
        if !matches!(code, 27 | 155) {
            return None;
        }
        let mut bytes = vec![code as u8];
        bytes.extend(self.input.keys_before_action().map_while(|input| {
            let code = input.key.native_code();
            u8::try_from(code).ok().filter(u8::is_ascii)
        }));
        let (count, decoded, mask) = literal_terminal_sequence(&bytes)?;
        for _ in 1..count {
            let input = self.input.pop_front().expect("buffered literal protocol");
            if !input.source.is_internal() {
                self.input_buffer_event(crate::InputBufferEvent::Consume(input));
            }
        }
        Some((decoded, mask))
    }

    pub(super) fn consume_command_line_literal(&mut self, key: Key) -> Vec<Effect> {
        let mut code = key.native_code() as i32;
        let mut protocol = false;
        let mut modifiers = match key {
            Key::Special { modifiers, .. } | Key::Modified { modifiers, .. } => modifiers,
            Key::Control(_) => 4,
            Key::Alt(_) => 8,
            _ => 0,
        };
        if !self.command_line_literal_number.no_reduce_keys
            && let Some((decoded, mask)) = self.consume_literal_protocol(code)
        {
            protocol = true;
            code = decoded;
            modifiers = mask;
        }
        let Some((value, replay)) = self.command_line_literal_number.push(code) else {
            return Vec::new();
        };
        self.command_line_literal = false;
        self.command_line_literal_number = Default::default();
        if value < 0x200000 || modifiers != 0 {
            self.remove_command_line_register_echo();
        }
        self.insert_command_line_literal(value, modifiers);
        if replay {
            if !protocol {
                return self.consume_key(key);
            }
            if code == -1 {
                return Vec::new();
            }
            if let Some(c) = u32::try_from(code).ok().and_then(char::from_u32) {
                return self.consume_key(Key::received_character(c, modifiers));
            }
            if let Some(identity) = code.checked_neg().and_then(|code| u16::try_from(code).ok()) {
                let key = Key::from_terminal_code(identity.to_le_bytes(), modifiers);
                if !matches!(key, Key::Special { .. })
                    || key.line_edge().is_some()
                    || key == Key::from_terminal_code(*b"kB", 0)
                {
                    return self.consume_key(key);
                }
            }
            let typed = self
                .current_input
                .is_some_and(|input| input.source == crate::KeySource::Typed);
            let wild = typed
                && self.option("wildchar") == Some(&crate::OptionValue::Int(i64::from(code)))
                || code != 0
                    && self.option("wildcharm") == Some(&crate::OptionValue::Int(i64::from(code)));
            if wild
                && self.search_input.is_none()
                && let Some(effects) =
                    self.complete_command_line(crate::command_line_completion::CompletionKey::Wild)
            {
                self.command_line_wild_escape = false;
                return effects;
            }
            // #TODO(agent): UNVERIFIED remaining protocol modifier/alias/input-source intersections.
            self.insert_command_line_literal(code, modifiers);
        }
        Vec::new()
    }
    fn insert_command_line_literal(&mut self, value: i32, modifiers: u8) {
        let text = if value < 0 || modifiers != 0 {
            self.ex_handler
                .as_ref()
                .and_then(|handler| handler.command_line_special_key(value, modifiers))
                .unwrap_or_default()
        } else {
            ByteText::from_native_codepoint(value as u32).expect("nonnegative literal character")
        };
        self.insert_command_line_text(&text);
    }
    pub(super) fn insert_command_line_text(&mut self, text: &ByteText) {
        let command = self.command_line.as_mut().expect("literal command input");
        let start = self
            .command_line_cursor
            .unwrap_or(command.len())
            .min(command.len());
        let tail = start == command.len();
        command.replace_range(start..start, text);
        if self.command_line_cursor.is_some() {
            self.command_line_cursor = Some(start + text.len());
        }
        if tail {
            self.append_command_line_echo(start);
        } else {
            self.redraw_command_line_echo_from(start);
        }
        self.sync_command_line_cursor();
    }
    pub fn literal_terminal_input_pending(&self) -> bool {
        self.command_line_literal && !self.command_line_literal_number.no_reduce_keys
            || self
                .insert_literal
                .as_ref()
                .is_some_and(|literal| !literal.no_reduce_keys)
    }

    pub fn raw_literal_terminal_input_pending(&self) -> bool {
        self.command_line_literal && self.command_line_literal_number.no_reduce_keys
            || self
                .insert_literal
                .as_ref()
                .is_some_and(|literal| literal.no_reduce_keys)
    }

    pub fn accepts_terminal_insert_quote(&self) -> bool {
        self.mode == crate::Mode::Insert
            && self.insert_literal.is_none()
            && self.insert_uses_escape_termcodes()
    }
}

/// Recognize the complete protocol already buffered after a literal ESC/CSI.
pub fn literal_terminal_sequence(bytes: &[u8]) -> Option<(usize, i32, u8)> {
    let (mut at, lead) = match bytes {
        [27, b'[', ..] => (2, 1),
        [155, ..] => (1, 1),
        [0xc2, 0x9b, ..] => (2, 2),
        _ => return None,
    };
    if bytes.len() - lead < 4 {
        return None;
    }
    let form = usize::from(bytes.get(at..at + 3) == Some(b"27;"));
    if form == 1 {
        at += 3;
    }
    let mut arguments = [0i32; 2];
    let mut index = 0;
    while let Some(&byte) = bytes.get(at) {
        if index >= 2 {
            break;
        }
        if byte == b';' {
            index += 1;
        } else if byte.is_ascii_digit() {
            arguments[index] = arguments[index]
                .wrapping_mul(10)
                .wrapping_add(i32::from(byte - b'0'));
        } else {
            break;
        }
        at += 1;
    }
    if index != 1 || bytes.get(at) != Some(if form == 1 { &b'~' } else { &b'u' }) {
        return None;
    }
    let flags = arguments[1 - form].wrapping_sub(1);
    let mut modifiers = 0;
    for (bit, mask) in [(1, 2), (2, 8), (4, 4), (8, 16)] {
        if flags & bit != 0 {
            modifiers |= mask;
        }
    }
    let mut code = arguments[form];
    let original = code;
    if modifiers & 4 != 0 {
        if (96..=127).contains(&code) || (64..=95).contains(&code) {
            code &= 31;
        } else if code == 54 {
            code = 30;
        }
        if code != original {
            modifiers &= !4;
        }
    }
    if modifiers & 24 != 0 && (0..=127).contains(&code) {
        code += 128;
        modifiers &= !24;
    }
    Some((at + 1, code, modifiers))
}
