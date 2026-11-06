use crate::{Clipboard, Editor, Effect, Key, KeySource, QueuedKey, RegisterName};

pub(super) struct Recording {
    register: char,
    keys: String,
    special_keys: std::collections::BTreeMap<usize, Key>,
}
impl Editor {
    pub fn recording_register(&self) -> Option<char> {
        self.recording.as_ref().map(|recording| recording.register)
    }
    pub(super) fn record_typed_key(&mut self, key: Key) {
        let Some(recording) = self.recording.as_mut() else {
            return;
        };
        if matches!(
            key,
            Key::Backspace | Key::Alt(_) | Key::Char('\0' | '\x1b' | '\r' | '\x7f')
        ) {
            recording.special_keys.insert(recording.keys.len(), key);
        }
        match key {
            Key::Char('\n') => recording.keys.push('\0'),
            Key::Char('\0') => recording.keys.push_str("\u{80}ÿX"),
            Key::Char(c) => recording.keys.push(c),
            Key::Escape => recording.keys.push('\x1b'),
            Key::Enter => recording.keys.push('\r'),
            Key::Backspace => recording.keys.push_str("\u{80}kb"),
            Key::Alt(c) => {
                recording.keys.push('\x1b');
                recording.keys.push(c);
            }
        }
    }

    pub(super) fn toggle_recording(&mut self) {
        if self.macro_active {
            return;
        }
        if let Some(mut recording) = self.recording.take() {
            if self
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
        self.record_register_pending = false;
        if let Key::Char(register) = key
            && (register.is_ascii_alphanumeric() || register == '"')
        {
            self.recording = Some(Recording {
                register,
                keys: String::new(),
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
        let mut input = Vec::new();
        for _ in 0..count {
            input.extend(keys.iter().map(|&key| QueuedKey {
                key,
                source: KeySource::Macro,
                remap,
            }));
        }
        self.prepend_keys(input);
    }
}
pub(super) fn decode(
    text: &str,
    special_keys: &std::collections::BTreeMap<usize, Key>,
) -> Vec<Key> {
    let mut keys = Vec::new();
    let mut chars = text.char_indices().peekable();
    while let Some((byte, c)) = chars.next() {
        if let Some(&key) = special_keys.get(&byte) {
            let length = match key {
                Key::Backspace | Key::Char('\0') => 3,
                Key::Alt(_) => 2,
                Key::Char(_) => 1,
                _ => unreachable!("encoded macro key"),
            };
            for _ in 1..length {
                chars.next().expect("encoded macro key suffix");
            }
            keys.push(key);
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
