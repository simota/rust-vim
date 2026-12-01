use crate::{Editor, Operator, RegisterName};
use rv_core::ByteText;
use std::{borrow::Cow, collections::BTreeMap};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegisterKind {
    Charwise,
    Linewise,
    Blockwise { width: usize },
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Register {
    pub text: ByteText,
    pub kind: RegisterKind,
}
#[derive(Clone, Copy)]
enum WriteStyle {
    Operator,
    Prepare,
}
impl Register {
    fn append(&mut self, mut incoming: Self, style: WriteStyle) {
        let old = self.kind;
        let kind = match style {
            WriteStyle::Operator => {
                if incoming.kind == RegisterKind::Linewise {
                    RegisterKind::Linewise
                } else {
                    old
                }
            }
            WriteStyle::Prepare => incoming.kind,
        };
        let merge = match style {
            WriteStyle::Operator => kind == RegisterKind::Charwise,
            WriteStyle::Prepare => {
                old == RegisterKind::Charwise
                    && !matches!(incoming.kind, RegisterKind::Blockwise { .. })
            }
        };
        if old == RegisterKind::Linewise {
            self.text.pop();
        }
        if incoming.kind == RegisterKind::Linewise {
            incoming.text.pop();
        }
        if !merge {
            self.text.push('\n');
        }
        self.text.push_text(&incoming.text);
        if kind == RegisterKind::Linewise {
            self.text.push('\n');
        }
        self.kind = kind;
    }
    fn vim_kind(&self) -> String {
        match self.kind {
            RegisterKind::Charwise => "v".into(),
            RegisterKind::Linewise => "V".into(),
            RegisterKind::Blockwise { width } => format!("\u{16}{width}"),
        }
    }
}
pub(super) struct Registers {
    values: BTreeMap<char, Register>,
    pub(super) clipboard_writes: Vec<(crate::Clipboard, Register)>,
    unnamed: char,
    special_keys: BTreeMap<char, std::collections::BTreeMap<usize, crate::Key>>,
}
/// Saved register contents, for commands that put a register's old value
/// after an edit changed it (Visual `p`).
pub(super) struct RegisterSnapshot {
    values: BTreeMap<char, Register>,
    unnamed: char,
    special_keys: BTreeMap<char, std::collections::BTreeMap<usize, crate::Key>>,
}
impl Registers {
    pub(super) fn snapshot(&self) -> RegisterSnapshot {
        RegisterSnapshot {
            values: self.values.clone(),
            unnamed: self.unnamed,
            special_keys: self.special_keys.clone(),
        }
    }
    pub(super) fn restore(&mut self, snapshot: RegisterSnapshot) {
        self.values = snapshot.values;
        self.unnamed = snapshot.unnamed;
        self.special_keys = snapshot.special_keys;
    }
}
impl Default for Registers {
    fn default() -> Self {
        Self {
            values: BTreeMap::new(),
            clipboard_writes: Vec::new(),
            unnamed: '0',
            special_keys: BTreeMap::new(),
        }
    }
}
impl Registers {
    pub(super) fn macro_input(&self, name: char) -> Option<Vec<crate::Key>> {
        let key = if name == '"' {
            self.unnamed
        } else {
            name.to_ascii_lowercase()
        };
        self.get(name).map(|value| {
            crate::macros::decode(
                &value.text,
                self.special_keys.get(&key).unwrap_or(&Default::default()),
            )
        })
    }
    pub(super) fn record_macro(
        &mut self,
        name: char,
        text: ByteText,
        special_keys: std::collections::BTreeMap<usize, crate::Key>,
    ) {
        let key = if name == '"' {
            '0'
        } else {
            name.to_ascii_lowercase()
        };
        if name.is_ascii_uppercase()
            && let Some(old) = self.values.get_mut(&key)
        {
            let linewise = old.kind == RegisterKind::Linewise;
            if linewise {
                old.text.pop();
            }
            let offset = old.text.len();
            old.text.push_text(&text);
            if linewise {
                old.text.push('\n');
            }
            self.special_keys.entry(key).or_default().extend(
                special_keys
                    .into_iter()
                    .map(|(byte, key)| (byte + offset, key)),
            );
        } else {
            self.values.insert(
                key,
                Register {
                    text,
                    kind: RegisterKind::Charwise,
                },
            );
            if special_keys.is_empty() {
                self.special_keys.remove(&key);
            } else {
                self.special_keys.insert(key, special_keys);
            }
        }
    }
    pub(super) fn lose_clipboard(&mut self, clipboard: crate::Clipboard) {
        self.values.remove(&clipboard.register().as_char());
        self.special_keys.remove(&clipboard.register().as_char());
    }
    fn get(&self, name: char) -> Option<&Register> {
        let name = if name == '"' {
            self.unnamed
        } else {
            name.to_ascii_lowercase()
        };
        self.values.get(&name)
    }
    fn buffer_register(&self, name: char) -> Option<Cow<'_, Register>> {
        let value = self.get(name)?;
        let key = if name == '"' {
            self.unnamed
        } else {
            name.to_ascii_lowercase()
        };
        let Some(codes) = self.special_keys.get(&key) else {
            return Some(Cow::Borrowed(value));
        };
        let mut nuls = std::collections::BTreeSet::new();
        for (&start, key) in codes {
            let length = match key {
                crate::Key::Special { modifiers, .. } => {
                    if *modifiers == 0 {
                        3
                    } else {
                        6
                    }
                }
                crate::Key::Modified { .. } | crate::Key::Control(_) | crate::Key::Alt(_) => 4,
                _ => continue,
            };
            for (offset, c) in value.text.as_str()[start..].char_indices().take(length) {
                if c == '\n' {
                    nuls.insert(start + offset);
                }
            }
        }
        if nuls.is_empty() {
            return Some(Cow::Borrowed(value));
        }
        let mut text: ByteText = "".into();
        let mut from = 0;
        for at in nuls {
            text.push_text(&value.text.slice(from..at));
            text.push('\0');
            from = at + 1;
        }
        text.push_text(&value.text.slice(from..value.text.len()));
        Some(Cow::Owned(Register {
            text,
            kind: value.kind,
        }))
    }
    fn write(&mut self, name: char, value: Register, style: WriteStyle) {
        let key = if matches!(name, '"' | '#') {
            '0'
        } else {
            name.to_ascii_lowercase()
        };
        if name.is_ascii_uppercase()
            && let Some(old) = self.values.get_mut(&key)
        {
            old.append(value, style);
        } else {
            self.values.insert(key, value);
            self.special_keys.remove(&key);
        }
        self.unnamed = key;
    }
    pub(super) fn record(&mut self, op: Operator, register: Option<RegisterName>, value: Register) {
        self.record_with_numbered(op, register, value, false);
    }
    pub(super) fn record_with_numbered(
        &mut self,
        op: Operator,
        register: Option<RegisterName>,
        value: Register,
        numbered: bool,
    ) {
        let name = register.map(RegisterName::as_char);
        if name == Some('_') {
            return;
        }
        if let Some(clipboard) = register.and_then(crate::Clipboard::from_register) {
            self.clipboard_writes.push((clipboard, value.clone()));
        }
        if let Some(name) = name {
            self.write(name, value.clone(), WriteStyle::Operator);
        }
        if op == Operator::Yank {
            if name.is_none() {
                self.write('0', value, WriteStyle::Operator);
            }
        } else {
            let multiline = value.kind == RegisterKind::Linewise || value.text.contains('\n');
            if multiline || numbered {
                for digit in ('2'..='9').rev() {
                    let previous = char::from_u32(digit as u32 - 1).unwrap();
                    if let Some(codes) = self.special_keys.get(&previous).cloned() {
                        self.special_keys.insert(digit, codes);
                    } else {
                        self.special_keys.remove(&digit);
                    }
                    if let Some(old) = self.values.get(&previous).cloned() {
                        self.values.insert(digit, old);
                    } else {
                        self.values.remove(&digit);
                    }
                }
                self.values.insert('1', value.clone());
                self.special_keys.remove(&'1');
                if !name.is_some_and(|name| name.is_ascii_uppercase()) {
                    self.unnamed = '1';
                }
            }
            if !multiline && name.is_none() {
                self.write('-', value, WriteStyle::Operator);
            }
        }
    }
}
impl Editor {
    pub fn register(&self, name: RegisterName) -> Option<Cow<'_, Register>> {
        if ".:/%#".contains(name.as_char()) {
            self.special_register(name.as_char()).map(Cow::Owned)
        } else {
            self.registers.get(name.as_char()).map(Cow::Borrowed)
        }
    }
    /// Buffer form of a register; recorded key-code LF bytes are inline NUL.
    /// `register()` retains the original bytes for macro replay and inspection.
    pub fn register_for_buffer(&self, name: RegisterName) -> Option<Cow<'_, Register>> {
        if ".:/%#".contains(name.as_char()) {
            self.register(name)
        } else {
            self.registers.buffer_register(name.as_char())
        }
    }
    pub fn special_registers(&self) -> BTreeMap<String, [String; 2]> {
        ".:/%#"
            .chars()
            .map(|name| {
                (
                    name.to_string(),
                    [
                        self.special_register(name)
                            .map_or_else(String::new, |r| r.text.as_str().to_owned()),
                        "v".into(),
                    ],
                )
            })
            .collect()
    }
    pub fn set_register(&mut self, name: RegisterName, mut value: Register) -> bool {
        if name.as_char() == '/' {
            self.search_pattern_magic = true;
            self.search_pattern = (!value.text.is_empty()).then_some(value.text);
            self.remember_search_slot();
            self.resume_search_highlights();
            return true;
        }
        if name.as_char() == '#' {
            return self.select_alternate(value.text.as_str());
        }
        if !self.writable_register(Some(name)) {
            return false;
        }
        if value.kind == RegisterKind::Linewise && !value.text.ends_with('\n') {
            value.text.push('\n');
        }
        if name.as_char() != '_' {
            let unnamed = self.registers.unnamed;
            self.registers
                .write(name.as_char(), value, WriteStyle::Prepare);
            if name.as_char() != '"' {
                self.registers.unnamed = unnamed;
            }
        }
        true
    }
    pub fn registers(&self) -> BTreeMap<String, [String; 2]> {
        "\"0123456789-abcdefghijklmnopqrstuvwxyz"
            .chars()
            .map(|name| {
                let value = self.registers.buffer_register(name).map_or_else(
                    || [String::new(), String::new()],
                    |reg| [reg.text.as_str().to_owned(), reg.vim_kind()],
                );
                (name.to_string(), value)
            })
            .collect()
    }
    pub(super) fn writable_register(&mut self, register: Option<RegisterName>) -> bool {
        if register.is_some_and(|name| ".:/%".contains(name.as_char())) {
            self.flush_generated_input();
            self.message = Some("このレジスタには書き込めません".into());
            return false;
        }
        true
    }
}
