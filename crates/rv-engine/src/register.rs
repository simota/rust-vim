use crate::{Editor, Operator, RegisterName};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegisterKind {
    Charwise,
    Linewise,
    Blockwise { width: usize },
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Register {
    pub text: String,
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
        self.text.push_str(&incoming.text);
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
    unnamed: char,
}
impl Default for Registers {
    fn default() -> Self {
        Self {
            values: BTreeMap::new(),
            unnamed: '0',
        }
    }
}
impl Registers {
    fn get(&self, name: char) -> Option<&Register> {
        let name = if name == '"' {
            self.unnamed
        } else {
            name.to_ascii_lowercase()
        };
        self.values.get(&name)
    }
    fn write(&mut self, name: char, value: Register, style: WriteStyle) {
        let key = if name == '"' {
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
        }
        self.unnamed = key;
    }
    pub(super) fn record(&mut self, op: Operator, register: Option<RegisterName>, value: Register) {
        let name = register.map(RegisterName::as_char);
        if name == Some('_') {
            return;
        }
        if let Some(name) = name {
            self.write(name, value.clone(), WriteStyle::Operator);
        }
        if op == Operator::Yank {
            if name.is_none() {
                self.write('0', value, WriteStyle::Operator);
            }
        } else if value.kind == RegisterKind::Linewise || value.text.contains('\n') {
            for digit in ('2'..='9').rev() {
                let previous = char::from_u32(digit as u32 - 1).unwrap();
                if let Some(old) = self.values.get(&previous).cloned() {
                    self.values.insert(digit, old);
                } else {
                    self.values.remove(&digit);
                }
            }
            self.values.insert('1', value);
            if !name.is_some_and(|name| name.is_ascii_uppercase()) {
                self.unnamed = '1';
            }
        } else if name.is_none() {
            self.write('-', value, WriteStyle::Operator);
        }
    }
}
impl Editor {
    pub fn register(&self, name: RegisterName) -> Option<&Register> {
        self.registers.get(name.as_char())
    }
    pub fn set_register(&mut self, name: RegisterName, mut value: Register) -> bool {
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
                let value = self.registers.get(name).map_or_else(
                    || [String::new(), String::new()],
                    |reg| [reg.text.clone(), reg.vim_kind()],
                );
                (name.to_string(), value)
            })
            .collect()
    }
    pub(super) fn writable_register(&mut self, register: Option<RegisterName>) -> bool {
        if register.is_some_and(|name| ".:/%#".contains(name.as_char())) {
            self.message = Some("このレジスタには書き込めません".into());
            return false;
        }
        // #TODO(agent): DEFERRED M2 asynchronous clipboard read/write effects.
        if register.is_some_and(|name| "+*".contains(name.as_char())) {
            self.message = Some("クリップボードは未実装です".into());
            return false;
        }
        true
    }
}
