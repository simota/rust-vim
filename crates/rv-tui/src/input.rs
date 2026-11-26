mod kitty;
mod pattern;
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyEventState, KeyModifiers};
use pattern::{CodeMatch, match_code};
use std::collections::BTreeMap;

enum CursorReport {
    None,
    Partial,
    Complete { len: usize, row: u8, column: u16 },
}

fn startup_cursor_report(bytes: &[u8], rows: u8) -> CursorReport {
    let (prefix, report) = if let Some(rest) = bytes.strip_prefix(b"\x1b[") {
        (2, rest)
    } else if let Some(rest) = bytes.strip_prefix(b"\x9b") {
        (1, rest)
    } else if bytes == b"\x1b" {
        return CursorReport::Partial;
    } else {
        return CursorReport::None;
    };
    let Some((&raw_row, report)) = report.split_first() else {
        return CursorReport::Partial;
    };
    if !matches!(raw_row, b'2' | b'3') || rows & (1 << (raw_row - b'0')) == 0 {
        return CursorReport::None;
    }
    let report = match report {
        [] => return CursorReport::Partial,
        [b';', rest @ ..] => rest,
        _ => return CursorReport::None,
    };
    let mut column = 0u16;
    for (index, byte) in report.iter().copied().enumerate() {
        match byte {
            b'0'..=b'9' if index < 5 => {
                let Some(value) = column
                    .checked_mul(10)
                    .and_then(|column| column.checked_add(u16::from(byte - b'0')))
                else {
                    return CursorReport::None;
                };
                column = value;
            }
            b'R' if column != 0 => {
                return CursorReport::Complete {
                    len: prefix + 2 + index + 1,
                    row: raw_row - b'0',
                    column,
                };
            }
            _ => return CursorReport::None,
        }
    }
    CursorReport::Partial
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DecodedInput {
    RawTermcode {
        bytes: Vec<u8>,
        decoded: Box<DecodedInput>,
    },
    Key(KeyEvent),
    KittyKey(KeyEvent),
    FocusGained,
    FocusLost,
    Termcode {
        name: [u8; 2],
        modifiers: KeyModifiers,
    },
    InvalidByte(u8),
    Paste(Vec<u8>),
    CursorPositionReport {
        row: u8,
        column: u16,
    },
    /// A legacy UTF-8 codepoint, or NUL from a direct read.
    NativeCodepoint(u32),
}

struct ActivePaste {
    prefix_len: usize,
    end: Vec<u8>,
    scan_from: usize,
}

/// Incremental terminal codes and UTF-8. The caller owns the deadline and I/O.
/// The default table follows the fixed Vim 8.2 Linux xterm-256color reference;
/// other terminal descriptions and Alt codes must be bound explicitly.
pub struct InputDecoder {
    preserve_raw: bool,
    codes: Vec<(Vec<u8>, DecodedInput)>,
    fallback_codes: Vec<(Vec<u8>, DecodedInput)>,
    pending: Vec<u8>,
    needs_timeout: bool,
    native_utf8: bool,
    direct_read: bool,
    native_widths: Vec<usize>,
    raw_lengths: Vec<usize>,
    startup_cursor_reports: u8,
    escape_cursor_reports_enabled: bool,
    kitty_keyboard: bool,
    focus_reporting: bool,
    paste_markers: (Vec<u8>, Vec<u8>),
    active_paste: Option<ActivePaste>,
}
impl Default for InputDecoder {
    fn default() -> Self {
        let mut codes = Vec::new();
        for (bytes, key) in [
            (b"\x1b[A".as_slice(), KeyCode::Up),
            (b"\x1b[B", KeyCode::Down),
            (b"\x1b[C", KeyCode::Right),
            (b"\x1b[D", KeyCode::Left),
            (b"\x1bOA", KeyCode::Up),
            (b"\x1bOB", KeyCode::Down),
            (b"\x1bOC", KeyCode::Right),
            (b"\x1bOD", KeyCode::Left),
            (b"\x1bOH", KeyCode::Home),
            (b"\x1bOF", KeyCode::End),
            (b"\x1b[7~", KeyCode::Home),
            (b"\x1b[8~", KeyCode::End),
            (b"\x1b[2~", KeyCode::Insert),
            (b"\x1b[3~", KeyCode::Delete),
            (b"\x1b[5~", KeyCode::PageUp),
            (b"\x1b[6~", KeyCode::PageDown),
            (b"\x1b[Z", KeyCode::BackTab),
            (b"\x1bOP", KeyCode::F(1)),
            (b"\x1bOQ", KeyCode::F(2)),
            (b"\x1bOR", KeyCode::F(3)),
            (b"\x1bOS", KeyCode::F(4)),
            (b"\x1b[15~", KeyCode::F(5)),
            (b"\x1b[17~", KeyCode::F(6)),
            (b"\x1b[18~", KeyCode::F(7)),
            (b"\x1b[19~", KeyCode::F(8)),
            (b"\x1b[20~", KeyCode::F(9)),
            (b"\x1b[21~", KeyCode::F(10)),
            (b"\x1b[23~", KeyCode::F(11)),
            (b"\x1b[24~", KeyCode::F(12)),
        ] {
            codes.push((
                bytes.to_vec(),
                DecodedInput::Key(KeyEvent::new(key, KeyModifiers::NONE)),
            ));
        }
        for (bytes, code) in [(b"\x1b[1~", KeyCode::Home), (b"\x1b[4~", KeyCode::End)] {
            codes.push((
                bytes.to_vec(),
                DecodedInput::Key(KeyEvent::new_with_kind_and_state(
                    code,
                    KeyModifiers::NONE,
                    KeyEventKind::Press,
                    KeyEventState::KEYPAD,
                )),
            ));
        }
        Self {
            preserve_raw: false,
            codes,
            fallback_codes: Vec::new(),
            pending: Vec::new(),
            needs_timeout: false,
            native_utf8: false,
            direct_read: false,
            native_widths: Vec::new(),
            raw_lengths: Vec::new(),
            startup_cursor_reports: 0,
            escape_cursor_reports_enabled: true,
            kitty_keyboard: false,
            focus_reporting: false,
            paste_markers: Default::default(),
            active_paste: None,
        }
    }
}
impl InputDecoder {
    /// Vim vgetc collects the lead byte's full width before validating it.
    /// The strict default decoder continues to preserve every invalid byte.
    pub fn native_utf8() -> Self {
        Self {
            native_utf8: true,
            ..Self::default()
        }
    }

    /// Use the active bindings for a direct terminal read with its own byte buffer.
    pub fn direct_read_decoder(&self) -> Self {
        Self {
            codes: self.codes.clone(),
            fallback_codes: self.fallback_codes.clone(),
            native_utf8: self.native_utf8,
            direct_read: true,
            kitty_keyboard: self.kitty_keyboard,
            focus_reporting: self.focus_reporting,
            ..Self::default()
        }
    }

    /// Rebuilds the table by native name. Later entries replace defaults;
    /// empty values remove codes. Pending input is rechecked, never discarded.
    pub fn set_named_codes<'a>(
        &mut self,
        codes: impl IntoIterator<Item = ([u8; 2], &'a [u8])>,
    ) -> Vec<DecodedInput> {
        let mut named = BTreeMap::new();
        for (name, bytes) in codes {
            let end = bytes
                .iter()
                .position(|byte| *byte == 0)
                .unwrap_or(bytes.len());
            named.insert(name, bytes[..end].to_vec());
        }
        self.codes = named
            .into_iter()
            .filter(|(_, bytes)| !bytes.is_empty())
            .map(|(name, bytes)| {
                (
                    bytes,
                    DecodedInput::Termcode {
                        name,
                        modifiers: KeyModifiers::NONE,
                    },
                )
            })
            .collect();
        self.decode(false)
    }
    /// Appends a code in priority order, or updates its existing priority slot.
    pub fn bind(&mut self, bytes: &[u8], key: KeyEvent) -> Result<(), &'static str> {
        if bytes.is_empty() {
            return Err("terminal code must not be empty");
        }
        if let Some((_, value)) = self.codes.iter_mut().find(|(code, _)| code == bytes) {
            *value = DecodedInput::Key(key);
        } else {
            self.codes.push((bytes.to_vec(), DecodedInput::Key(key)));
        }
        Ok(())
    }
    /// Protocol keys considered after named codes; retained across table updates.
    pub fn bind_fallback(&mut self, bytes: &[u8], key: KeyEvent) -> Result<(), &'static str> {
        if bytes.is_empty() {
            return Err("terminal code must not be empty");
        }
        if let Some((_, value)) = self
            .fallback_codes
            .iter_mut()
            .find(|(code, _)| code == bytes)
        {
            *value = DecodedInput::Key(key);
        } else {
            self.fallback_codes
                .push((bytes.to_vec(), DecodedInput::Key(key)));
        }
        Ok(())
    }
    pub fn unbind(&mut self, bytes: &[u8]) -> bool {
        let Some(at) = self.codes.iter().position(|(code, _)| code == bytes) else {
            return false;
        };
        self.codes.remove(at);
        true
    }
    pub fn preserve_raw_termcodes(&mut self) {
        self.preserve_raw = true;
    }
    pub fn enable_focus_reporting(&mut self) {
        self.focus_reporting = true;
    }

    pub fn set_kitty_keyboard(&mut self, enabled: bool) {
        self.kitty_keyboard = enabled;
    }

    pub fn configure_bracketed_paste(&mut self, begin: &[u8], end: &[u8]) {
        self.paste_markers.0 = if end.is_empty() {
            Vec::new()
        } else {
            begin.to_vec()
        };
        self.paste_markers.1 = end.to_vec();
    }

    pub fn expect_startup_cursor_reports(&mut self, width: bool, compatibility: bool) {
        self.startup_cursor_reports = (u8::from(width) << 2) | (u8::from(compatibility) << 3);
    }
    pub fn set_escape_cursor_reports_enabled(&mut self, enabled: bool) {
        self.escape_cursor_reports_enabled = enabled;
    }
    fn expects_startup_cursor_report(&self, bytes: &[u8]) -> bool {
        self.startup_cursor_reports != 0
            && (self.escape_cursor_reports_enabled || bytes.first() != Some(&0x1b))
    }
    pub fn has_partial_startup_cursor_report(&self) -> bool {
        self.expects_startup_cursor_report(&self.pending)
            && matches!(
                startup_cursor_report(&self.pending, self.startup_cursor_reports),
                CursorReport::Partial
            )
    }
    pub fn push(&mut self, bytes: &[u8]) -> Vec<DecodedInput> {
        self.pending.extend_from_slice(bytes);
        self.decode(false)
    }
    /// Encoded raw width in the fixed non-GUI reference's typeahead buffer.
    pub fn native_bytes_len(bytes: &[u8]) -> usize {
        bytes
            .iter()
            .map(|byte| if matches!(*byte, 0 | 0x80) { 3 } else { 1 })
            .sum()
    }
    pub fn clear_pending(&mut self) {
        self.pending.clear();
        self.active_paste = None;
        self.needs_timeout = false;
        self.native_widths.clear();
        self.raw_lengths.clear();
    }
    pub fn pending_bytes(&self) -> &[u8] {
        &self.pending
    }
    /// Remove raw bytes consumed by a mapping, then decode the remaining suffix.
    pub fn discard_pending_prefix(&mut self, bytes: usize) -> Vec<DecodedInput> {
        self.pending.drain(..bytes);
        self.decode(false)
    }
    pub fn native_pending_len(&self) -> usize {
        if self.active_paste.is_some() {
            0
        } else {
            Self::native_bytes_len(&self.pending)
        }
    }
    /// Widths corresponding to the most recent decoding result, after termcodes.
    /// Consumed physical byte counts for the most recent decoding result.
    pub fn take_raw_lengths(&mut self) -> Vec<usize> {
        std::mem::take(&mut self.raw_lengths)
    }
    pub fn take_native_widths(&mut self) -> Vec<usize> {
        std::mem::take(&mut self.native_widths)
    }
    pub fn waiting_for_escape(&self) -> bool {
        self.needs_timeout && self.pending == [0x1b]
    }
    pub fn needs_timeout(&self) -> bool {
        self.needs_timeout
    }
    pub fn expire(&mut self) -> Vec<DecodedInput> {
        self.decode(self.needs_timeout)
    }
    pub fn finish(&mut self) -> Vec<DecodedInput> {
        let mut output = Vec::new();
        let mut widths = Vec::new();
        let mut raw_lengths = Vec::new();
        while !self.pending.is_empty() {
            let before = self.pending.len();
            output.extend(self.decode(true));
            widths.append(&mut self.native_widths);
            raw_lengths.append(&mut self.raw_lengths);
            if self.pending.len() == before {
                if let Some(paste) = self.active_paste.take() {
                    output.push(DecodedInput::Paste(
                        self.pending[paste.prefix_len..].to_vec(),
                    ));
                    widths.push(0);
                    raw_lengths.push(self.pending.len());
                    self.pending.clear();
                    break;
                }
                let byte = self.pending.remove(0);
                output.push(DecodedInput::InvalidByte(byte));
                widths.push(Self::native_bytes_len(&[byte]));
                raw_lengths.push(1);
            }
        }
        self.needs_timeout = false;
        self.native_widths = widths;
        self.raw_lengths = raw_lengths;
        output
    }
    fn decode(&mut self, mut expired: bool) -> Vec<DecodedInput> {
        let mut output = Vec::new();
        let mut consumed = 0;
        let mut widths = Vec::new();
        let mut raw_lengths = Vec::new();
        self.needs_timeout = false;
        while consumed < self.pending.len() {
            let bytes = &self.pending[consumed..];
            let (begin, end) = &self.paste_markers;
            if self.active_paste.is_some() || (!begin.is_empty() && bytes.starts_with(begin)) {
                let paste = self.active_paste.get_or_insert_with(|| ActivePaste {
                    prefix_len: begin.len(),
                    end: end.clone(),
                    scan_from: 0,
                });
                let payload = &bytes[paste.prefix_len..];
                if let Some(offset) = payload[paste.scan_from..]
                    .windows(paste.end.len())
                    .position(|part| part == paste.end)
                {
                    let payload_end = paste.scan_from + offset;
                    let len = paste.prefix_len + payload_end + paste.end.len();
                    output.push(DecodedInput::Paste(payload[..payload_end].to_vec()));
                    widths.push(0);
                    raw_lengths.push(len);
                    self.active_paste = None;
                    consumed += len;
                    expired = false;
                    continue;
                }
                paste.scan_from = payload.len().saturating_sub(paste.end.len() - 1);
                break;
            }
            if !expired && begin.starts_with(bytes) {
                self.needs_timeout = true;
                break;
            }
            if self.focus_reporting
                && let Some(report) = bytes.strip_prefix(b"\x1b[")
            {
                match report.first() {
                    Some(b'I' | b'O') => {
                        output.push(if report[0] == b'I' {
                            DecodedInput::FocusGained
                        } else {
                            DecodedInput::FocusLost
                        });
                        widths.push(0);
                        raw_lengths.push(3);
                        consumed += 3;
                        expired = false;
                        continue;
                    }
                    None if !expired => {
                        self.needs_timeout = true;
                        break;
                    }
                    _ => {}
                }
            }
            let mut complete = None;
            let mut partial = false;
            for (index, (code, key)) in self.codes.iter().chain(&self.fallback_codes).enumerate() {
                match match_code(code, bytes) {
                    CodeMatch::No => {}
                    CodeMatch::Partial => {
                        partial = true;
                        break;
                    }
                    CodeMatch::Full(len, modifiers) => {
                        let mut key = key.clone();
                        if let DecodedInput::Termcode { name, .. } = key
                            && name[0] == b'K'
                            && name[1].is_ascii_digit()
                            && bytes.starts_with(code)
                            && let Some((_, other)) = self.codes[index + 1..]
                                .iter()
                                .find(|(other, _)| other == code)
                        {
                            key = other.clone();
                        }
                        match &mut key {
                            DecodedInput::Key(key) => key.modifiers |= modifiers,
                            DecodedInput::Termcode {
                                modifiers: target, ..
                            } => *target |= modifiers,
                            DecodedInput::InvalidByte(_)
                            | DecodedInput::Paste(_)
                            | DecodedInput::KittyKey(_)
                            | DecodedInput::FocusGained
                            | DecodedInput::FocusLost
                            | DecodedInput::NativeCodepoint(_)
                            | DecodedInput::RawTermcode { .. }
                            | DecodedInput::CursorPositionReport { .. } => {
                                unreachable!("key binding")
                            }
                        }
                        complete = Some((len, key));
                        break;
                    }
                }
            }
            if complete.is_none() && !partial && self.expects_startup_cursor_report(bytes) {
                match startup_cursor_report(bytes, self.startup_cursor_reports) {
                    CursorReport::Complete { len, row, column } => {
                        self.startup_cursor_reports &= !(1 << row);
                        output.push(DecodedInput::CursorPositionReport { row, column });
                        widths.push(Self::native_bytes_len(&bytes[..len]));
                        raw_lengths.push(len);
                        consumed += len;
                        continue;
                    }
                    CursorReport::Partial => partial = true,
                    CursorReport::None => {}
                }
            }
            if complete.is_none() && self.kitty_keyboard {
                match kitty::parse(bytes) {
                    kitty::Match::Key { length, event } => {
                        widths.push(
                            if event.kind == KeyEventKind::Release || event.code == KeyCode::Null {
                                0
                            } else {
                                Self::native_bytes_len(&bytes[..length])
                            },
                        );
                        output.push(DecodedInput::KittyKey(event));
                        raw_lengths.push(length);
                        consumed += length;
                        expired = false;
                        continue;
                    }
                    kitty::Match::Partial => partial = true,
                    kitty::Match::None => {}
                }
            }
            if partial && !expired {
                self.needs_timeout = true;
                break;
            }
            if let Some((len, key)) = complete {
                consumed += len;
                raw_lengths.push(len);
                widths.push(match key {
                    DecodedInput::Termcode { modifiers, .. } => {
                        3 + usize::from(!modifiers.is_empty()) * 3
                    }
                    DecodedInput::Key(key) => {
                        (match key.code {
                            KeyCode::Char(c) => {
                                Self::native_bytes_len(c.encode_utf8(&mut [0; 4]).as_bytes())
                            }
                            KeyCode::Enter | KeyCode::Esc | KeyCode::Backspace | KeyCode::Tab => 1,
                            _ => 3,
                        }) + usize::from(!key.modifiers.is_empty()) * 3
                    }
                    DecodedInput::InvalidByte(_)
                    | DecodedInput::Paste(_)
                    | DecodedInput::KittyKey(_)
                    | DecodedInput::FocusGained
                    | DecodedInput::FocusLost
                    | DecodedInput::NativeCodepoint(_)
                    | DecodedInput::RawTermcode { .. }
                    | DecodedInput::CursorPositionReport { .. } => {
                        unreachable!("binding")
                    }
                });
                if self.preserve_raw {
                    *widths.last_mut().expect("code width") = Self::native_bytes_len(&bytes[..len]);
                    output.push(DecodedInput::RawTermcode {
                        bytes: bytes[..len].to_vec(),
                        decoded: Box::new(key),
                    });
                } else {
                    output.push(key);
                }
            } else {
                if self.native_utf8 && (0xc0..=0xfd).contains(&bytes[0]) {
                    let width = match bytes[0] {
                        0xc0..=0xdf => 2,
                        0xe0..=0xef => 3,
                        0xf0..=0xf7 => 4,
                        0xf8..=0xfb => 5,
                        _ => 6,
                    };
                    let escaped;
                    let (sequence, raw_length) = if self.direct_read {
                        let Some((sequence, length)) = direct_utf8_prefix(bytes, width) else {
                            break;
                        };
                        escaped = sequence;
                        (&escaped[..width], length)
                    } else {
                        let Some(sequence) = bytes.get(..width) else {
                            break;
                        };
                        (sequence, width)
                    };
                    let mut value = u32::from(bytes[0] & (0x7f >> width));
                    let valid = sequence[1..].iter().all(|byte| byte & 0xc0 == 0x80);
                    for byte in &sequence[1..] {
                        value = (value << 6) | u32::from(byte & 63);
                    }
                    let key = if valid
                        && (char::from_u32(value).is_none() || self.direct_read && value == 0)
                    {
                        Some(DecodedInput::NativeCodepoint(value))
                    } else if valid {
                        char::from_u32(value).map(|c| {
                            let code = match c {
                                '\r' => KeyCode::Enter,
                                '\x1b' => KeyCode::Esc,
                                '\t' => KeyCode::Tab,
                                '\x7f' => KeyCode::Backspace,
                                c => KeyCode::Char(c),
                            };
                            DecodedInput::Key(KeyEvent::new(code, KeyModifiers::NONE))
                        })
                    } else {
                        None
                    };
                    output.push(key.unwrap_or(DecodedInput::InvalidByte(bytes[0])));
                    widths.push(Self::native_bytes_len(&bytes[..raw_length]));
                    consumed += raw_length;
                    raw_lengths.push(raw_length);
                    expired = false;
                    continue;
                }
                let width = match bytes[0] {
                    0..=0x7f => 1,
                    0xc2..=0xdf => 2,
                    0xe0..=0xef => 3,
                    0xf0..=0xf4 => 4,
                    _ => {
                        output.push(DecodedInput::InvalidByte(bytes[0]));
                        widths.push(Self::native_bytes_len(&bytes[..1]));
                        consumed += 1;
                        raw_lengths.push(1);
                        expired = false;
                        continue;
                    }
                };
                let prefix = &bytes[..width.min(bytes.len())];
                match std::str::from_utf8(prefix) {
                    Ok(text) => {
                        let code = match bytes[0] {
                            0x1b => KeyCode::Esc,
                            b'\r' => KeyCode::Enter,
                            b'\t' => KeyCode::Tab,
                            0x7f => KeyCode::Backspace,
                            _ => KeyCode::Char(text.chars().next().expect("nonempty input")),
                        };
                        output.push(DecodedInput::Key(KeyEvent::new(code, KeyModifiers::NONE)));
                        widths.push(Self::native_bytes_len(&bytes[..width]));
                        consumed += width;
                        raw_lengths.push(width);
                    }
                    Err(error) if error.error_len().is_none() => break,
                    Err(_) => {
                        output.push(DecodedInput::InvalidByte(bytes[0]));
                        widths.push(Self::native_bytes_len(&bytes[..1]));
                        consumed += 1;
                        raw_lengths.push(1);
                    }
                }
            }
            expired = false;
        }
        self.pending.drain(..consumed);
        self.native_widths = widths;
        self.raw_lengths = raw_lengths;
        output
    }
}

// Vim's direct read runs fix_input_buffer before testing and decoding the width.
fn direct_utf8_prefix(bytes: &[u8], width: usize) -> Option<([u8; 6], usize)> {
    let mut sequence = [0; 6];
    let mut filled = 0;
    for (at, byte) in bytes.iter().enumerate() {
        let escaped = match byte {
            0 => b"\x80\xffX".as_slice(),
            0x80 => b"\x80\xfeX".as_slice(),
            _ => std::slice::from_ref(byte),
        };
        let count = escaped.len().min(width - filled);
        sequence[filled..filled + count].copy_from_slice(&escaped[..count]);
        filled += count;
        if filled == width {
            return Some((sequence, at + 1));
        }
    }
    None
}
