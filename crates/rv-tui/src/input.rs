use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyEventState, KeyModifiers};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecodedInput {
    Key(KeyEvent),
    InvalidByte(u8),
}

/// Incremental terminal codes and UTF-8. The caller owns the deadline and I/O.
/// The default table follows the fixed Vim 8.2 Linux xterm-256color reference;
/// other terminal descriptions and Alt codes must be bound explicitly.
pub struct InputDecoder {
    codes: Vec<(Vec<u8>, KeyEvent)>,
    pending: Vec<u8>,
    needs_timeout: bool,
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
            codes.push((bytes.to_vec(), KeyEvent::new(key, KeyModifiers::NONE)));
        }
        for (bytes, code) in [(b"\x1b[1~", KeyCode::Home), (b"\x1b[4~", KeyCode::End)] {
            codes.push((
                bytes.to_vec(),
                KeyEvent::new_with_kind_and_state(
                    code,
                    KeyModifiers::NONE,
                    KeyEventKind::Press,
                    KeyEventState::KEYPAD,
                ),
            ));
        }
        Self {
            codes,
            pending: Vec::new(),
            needs_timeout: false,
        }
    }
}
impl InputDecoder {
    /// Appends a code in priority order, or updates its existing priority slot.
    pub fn bind(&mut self, bytes: &[u8], key: KeyEvent) -> Result<(), &'static str> {
        if bytes.is_empty() {
            return Err("terminal code must not be empty");
        }
        if let Some((_, value)) = self.codes.iter_mut().find(|(code, _)| code == bytes) {
            *value = key;
        } else {
            self.codes.push((bytes.to_vec(), key));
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
    pub fn push(&mut self, bytes: &[u8]) -> Vec<DecodedInput> {
        self.pending.extend_from_slice(bytes);
        self.decode(false)
    }
    pub fn needs_timeout(&self) -> bool {
        self.needs_timeout
    }
    pub fn expire(&mut self) -> Vec<DecodedInput> {
        self.decode(self.needs_timeout)
    }
    pub fn finish(&mut self) -> Vec<DecodedInput> {
        let mut output = Vec::new();
        while !self.pending.is_empty() {
            let before = self.pending.len();
            output.extend(self.decode(true));
            if self.pending.len() == before {
                output.push(DecodedInput::InvalidByte(self.pending.remove(0)));
            }
        }
        self.needs_timeout = false;
        output
    }
    fn decode(&mut self, mut expired: bool) -> Vec<DecodedInput> {
        let mut output = Vec::new();
        let mut consumed = 0;
        self.needs_timeout = false;
        while consumed < self.pending.len() {
            let bytes = &self.pending[consumed..];
            let mut complete = None;
            let mut partial = false;
            for (code, key) in &self.codes {
                if bytes.starts_with(code) {
                    complete = Some((code.len(), *key));
                    break;
                } else if code.starts_with(bytes) {
                    partial = true;
                    break;
                }
            }
            if partial && !expired {
                self.needs_timeout = true;
                break;
            }
            if let Some((len, key)) = complete {
                consumed += len;
                output.push(DecodedInput::Key(key));
            } else {
                let width = match bytes[0] {
                    0..=0x7f => 1,
                    0xc2..=0xdf => 2,
                    0xe0..=0xef => 3,
                    0xf0..=0xf4 => 4,
                    _ => {
                        output.push(DecodedInput::InvalidByte(bytes[0]));
                        consumed += 1;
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
                        consumed += width;
                    }
                    Err(error) if error.error_len().is_none() => break,
                    Err(_) => {
                        output.push(DecodedInput::InvalidByte(bytes[0]));
                        consumed += 1;
                    }
                }
            }
            expired = false;
        }
        self.pending.drain(..consumed);
        output
    }
}
