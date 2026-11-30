use crate::{Clipboard, Editor, Effect, Key, KeySource, QueuedKey, RegisterName};

pub(super) struct Recording {
    register: char,
    keys: rv_core::ByteText,
    special_keys: std::collections::BTreeMap<usize, Key>,
}
impl Editor {
    pub(super) fn recording_length(&self) -> Option<usize> {
        self.recording
            .as_ref()
            .map(|recording| recording.keys.len())
    }
    pub fn recording_register(&self) -> Option<char> {
        self.recording.as_ref().map(|recording| recording.register)
    }
    pub fn recording_message(&self) -> Option<String> {
        let register = self.recording_register()?;
        Some(if self.short_message(b'q') {
            "recording".into()
        } else {
            format!("recording @{register}")
        })
    }
    pub(super) fn record_typed_key(&mut self, key: Key) {
        let key = match key {
            Key::Alt(c) if c.is_ascii() && !self.emacs_keeps_meta(key) => {
                Key::Char(char::from(c as u8 | 0x80))
            }
            key => key,
        };
        let Some(recording) = self.recording.as_mut() else {
            return;
        };
        if matches!(
            key,
            Key::Backspace
                | Key::Left
                | Key::Right
                | Key::Up
                | Key::Down
                | Key::Alt(_)
                | Key::Control(_)
                | Key::Modified { .. }
                | Key::Special { .. }
                | Key::Char('\0' | '\x1b' | '\r' | '\x7f')
        ) {
            recording.special_keys.insert(recording.keys.len(), key);
        }
        match key {
            Key::Char('\n') => recording.keys.push('\0'),
            Key::Char('\0') => recording.keys.push_bytes(b"\x80\xffX"),
            Key::Char(c) => recording.keys.push(c),
            Key::Native(value) => recording.keys.push_text(&rv_core::ByteText::from(value)),
            Key::Escape => recording.keys.push('\x1b'),
            Key::Enter => recording.keys.push('\r'),
            Key::Backspace => recording.keys.push_bytes(b"\x80kb"),
            Key::Left => recording.keys.push_bytes(b"\x80kl"),
            Key::Right => recording.keys.push_bytes(b"\x80kr"),
            Key::Up => recording.keys.push_bytes(b"\x80ku"),
            Key::Down => recording.keys.push_bytes(b"\x80kd"),
            Key::Special { name, modifiers } => {
                if modifiers != 0 {
                    recording.keys.push_bytes(&[128, 252, modifiers]);
                }
                recording.keys.push_bytes(&[128, name[0], name[1]]);
            }
            Key::Alt(c) => {
                recording.keys.push_bytes(b"\x80\xfc\x08");
                recording.keys.push(c);
            }
            Key::Modified {
                character,
                modifiers,
            } => {
                recording.keys.push_bytes(&[128, 252, modifiers]);
                recording.keys.push(character);
            }
            Key::Control(c) => {
                recording.keys.push_bytes(b"\x80\xfc\x04");
                recording.keys.push(c);
            }
        }
    }

    pub(super) fn toggle_recording(&mut self) {
        if self.macro_active {
            return;
        }
        if let Some(mut recording) = self.recording.take() {
            self.command_line_redraw_generation =
                self.command_line_redraw_generation.wrapping_add(1);
            self.command_line_echo = None;
            if let Some(start) = self.current_record_start {
                recording.keys = recording.keys.slice(0..start);
                recording.special_keys.retain(|&at, _| at < start);
            } else if self
                .current_input
                .is_some_and(|input| input.source == KeySource::Typed)
            {
                recording.keys.pop();
            }
            self.registers
                .record_macro(recording.register, recording.keys, recording.special_keys);
        } else {
            self.record_register_pending = true;
        }
    }
    pub(super) fn start_recording(&mut self, key: Key) {
        let key = match key {
            Key::Control(c) | Key::Modified { character: c, .. } => Key::Char(c),
            Key::Alt(c) if !c.is_ascii() => Key::Char(c),
            key => key,
        };
        self.record_register_pending = false;
        if let Key::Char(register) = key
            && (register.is_ascii_alphanumeric() || register == '"')
        {
            self.recording = Some(Recording {
                register,
                keys: "".into(),
                special_keys: Default::default(),
            });
        } else {
            self.flush_generated_input();
            self.message = Some("このレジスタにはマクロを記録できません".into());
        }
    }
    pub(super) fn execute_register(&mut self, register: char, count: u32) -> Vec<Effect> {
        let Some(register) = (if register == '@' {
            self.last_macro
        } else {
            Some(register)
        }) else {
            self.flush_generated_input();
            self.message = Some("実行したレジスタがありません".into());
            return Vec::new();
        };
        if matches!(register, '%' | '#') {
            self.flush_generated_input();
            self.message = Some("このレジスタは実行できません".into());
            return Vec::new();
        }
        self.last_macro = Some(register);
        if let Some(clipboard) = RegisterName::new(register).and_then(Clipboard::from_register) {
            return self.read_macro_clipboard(clipboard, count);
        }
        self.queue_register_macro(register, count);
        Vec::new()
    }
    pub(super) fn queue_register_macro(&mut self, register: char, count: u32) {
        let (keys, remap) = match register {
            '_' => return,
            '.' => (self.last_insert.clone(), true),
            ':' => (
                self.last_command.as_ref().map(|command| {
                    let mut keys = vec![Key::Char(':')];
                    keys.extend(decode(command, &Default::default()));
                    keys.push(Key::Enter);
                    keys
                }),
                false,
            ),
            _ => {
                let name = RegisterName::new(if register == '/' { '0' } else { register })
                    .expect("macro register");
                let keys = self.registers.macro_input(name.as_char());
                if keys.is_some() {
                    self.macro_active = true;
                }
                (keys, true)
            }
        };
        let Some(keys) = keys else {
            self.flush_generated_input();
            self.message = Some("レジスタが空です".into());
            return;
        };
        if keys.is_empty() {
            return;
        }
        if self.input_buffer_events.is_some()
            && self
                .input_context()
                .is_none_or(|key| !key.source.is_internal())
        {
            self.input_buffer_event(crate::InputBufferEvent::Macro {
                keys: keys.clone(),
                count,
            });
        }
        let input = keys
            .iter()
            .map(|&key| QueuedKey {
                key,
                source: KeySource::Macro,
                remap,
            })
            .collect();
        self.input.prepend_macro(input, count);
    }
}
pub(super) fn decode(
    text: &rv_core::ByteText,
    special_keys: &std::collections::BTreeMap<usize, Key>,
) -> Vec<Key> {
    let mut keys = Vec::new();
    let mut chars = text.as_str().char_indices().peekable();
    while let Some((byte, c)) = chars.next() {
        if let Some(&key) = special_keys.get(&byte) {
            let length = match key {
                Key::Backspace | Key::Left | Key::Right | Key::Up | Key::Down | Key::Char('\0') => {
                    3
                }
                Key::Special { modifiers, .. } => {
                    if modifiers == 0 {
                        3
                    } else {
                        6
                    }
                }
                Key::Alt(c) | Key::Control(c) | Key::Modified { character: c, .. } => {
                    3 + c.len_utf8()
                }
                Key::Char(c) => c.len_utf8(),
                _ => unreachable!("encoded macro key"),
            };
            let mut consumed = text.raw_byte_at(byte).map_or(c.len_utf8(), |_| 1);
            while consumed < length
                && let Some((at, suffix)) = chars.next()
            {
                consumed += text.raw_byte_at(at).map_or(suffix.len_utf8(), |_| 1);
            }
            keys.push(key);
            continue;
        }
        if text.raw_byte_at(byte) == Some(0x80) {
            let suffix: Vec<_> = chars.clone().take(2).collect();
            if suffix.len() == 2
                && suffix[0].1 == 'k'
                && let Some(key) = match suffix[1].1 {
                    'b' => Some(Key::Backspace),
                    'l' => Some(Key::Left),
                    'r' => Some(Key::Right),
                    'u' => Some(Key::Up),
                    'd' => Some(Key::Down),
                    _ => None,
                }
            {
                chars.next();
                chars.next();
                keys.push(key);
                continue;
            }
            if suffix.len() == 2
                && text.raw_byte_at(suffix[0].0) == Some(0xff)
                && suffix[1].1 == 'X'
            {
                chars.next();
                chars.next();
                keys.push(Key::Char('\0'));
                continue;
            }
        }
        if let Some((value, length)) = text.raw_utf8_at(byte) {
            while chars.peek().is_some_and(|(at, _)| *at < byte + length) {
                chars.next();
            }
            keys.push(Key::from_native(
                rv_core::NativeCodepoint::new(value).expect("Native UTF8"),
            ));
            continue;
        }
        keys.push(match c {
            '\r' => Key::Enter,
            '\n' | '\0' => Key::Char('\n'),
            '\x1b' => Key::Escape,
            '\x7f' => Key::Backspace,
            c => Key::Char(c),
        });
    }
    keys
}
