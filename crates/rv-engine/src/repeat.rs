use crate::{
    Command, Editor, InsertEntry, Key, KeySource, Mode, Motion, Operator, QueuedKey, RegisterName,
    Target, TextObject,
};

pub(super) struct Change {
    command: Command,
    insert: Vec<Key>,
}
impl Editor {
    pub(super) fn begin_change(&mut self, command: Command) {
        self.pending_change = match command {
            Command::EnterInsert { .. }
            | Command::DeleteChar { .. }
            | Command::Put { .. }
            | Command::Operate {
                op: Operator::Delete | Operator::Change,
                ..
            } => Some(Change {
                command,
                insert: Vec::new(),
            }),
            _ => None,
        };
    }
    pub(super) fn cancel_change(&mut self) {
        self.pending_change = None;
        self.flush_generated_input();
    }
    pub(super) fn finish_change(&mut self) {
        if self.mode == Mode::Normal
            && let Some(change) = self.pending_change.take()
        {
            self.last_change = Some(change);
        }
    }
    pub(super) fn begin_insert_change(&mut self, entry: char) {
        if matches!(
            self.pending_change.as_ref().map(|c| c.command),
            Some(
                Command::EnterInsert { .. }
                    | Command::Operate {
                        op: Operator::Change,
                        ..
                    }
            )
        ) {
            return;
        }
        let entry = match entry {
            'a' => InsertEntry::Append,
            'I' => InsertEntry::FirstNonBlank,
            'A' => InsertEntry::End,
            'o' => InsertEntry::OpenBelow,
            'O' => InsertEntry::OpenAbove,
            _ => InsertEntry::Insert,
        };
        self.begin_change(Command::EnterInsert { entry, count: None });
    }
    pub(super) fn save_insert_change(&mut self, keys: &[Key]) {
        if let Some(change) = self.pending_change.as_mut() {
            change.insert = keys.to_vec();
        }
    }
    pub(super) fn prepend_script(&mut self, keys: Vec<Key>) {
        self.prepend_keys(
            keys.into_iter()
                .map(|key| QueuedKey {
                    key,
                    source: KeySource::Script,
                    remap: false,
                })
                .collect(),
        );
    }
    pub(super) fn repeat_change(&mut self, count: Option<u32>) {
        let Some(change) = self.last_change.as_ref() else {
            self.message = Some("繰り返す変更がありません".into());
            return;
        };
        let mut command = change.command;
        match &mut command {
            Command::EnterInsert { count: old, .. }
            | Command::DeleteChar { count: old, .. }
            | Command::Operate { count: old, .. }
            | Command::Put { count: old, .. } => {
                if count.is_some() {
                    *old = count;
                }
            }
            _ => unreachable!("recorded change command"),
        }
        if let Command::DeleteChar { register, .. }
        | Command::Operate { register, .. }
        | Command::Put { register, .. } = &mut command
            && let Some(name) = register
            && ('1'..='8').contains(&name.as_char())
        {
            *register = RegisterName::new(char::from(name.as_char() as u8 + 1));
        }
        let mut keys = command_keys(command);
        if matches!(
            command,
            Command::EnterInsert { .. }
                | Command::Operate {
                    op: Operator::Change,
                    ..
                }
        ) {
            keys.extend_from_slice(&change.insert);
            keys.push(Key::Escape);
        }
        self.prepend_script(keys);
    }
}
fn command_keys(command: Command) -> Vec<Key> {
    let (register, count) = match command {
        Command::DeleteChar { register, count }
        | Command::Operate {
            register, count, ..
        }
        | Command::Put {
            register, count, ..
        } => (register, count),
        Command::EnterInsert { count, .. } => (None, count),
        _ => unreachable!("change command"),
    };
    let mut text = String::new();
    if let Some(register) = register {
        text.push('"');
        text.push(register.as_char());
    }
    if let Some(count) = count {
        text.push_str(&count.to_string());
    }
    match command {
        Command::DeleteChar { .. } => text.push('x'),
        Command::Put { before, .. } => text.push(if before { 'P' } else { 'p' }),
        Command::EnterInsert { entry, .. } => text.push(entry.key()),
        Command::Operate { op, target, .. } => {
            let op = match op {
                Operator::Delete => 'd',
                Operator::Change => 'c',
                Operator::Yank => 'y',
            };
            text.push(op);
            match target {
                Target::Line => text.push(op),
                Target::Motion(motion) => text.push_str(match motion {
                    Motion::Left => "h",
                    Motion::Right => "l",
                    Motion::Up => "k",
                    Motion::Down => "j",
                    Motion::LineStart => "0",
                    Motion::FirstNonBlank => "^",
                    Motion::LineEnd => "$",
                    Motion::FirstLine => "gg",
                    Motion::LastLine => "G",
                    Motion::WordForward => "w",
                    Motion::WordBack => "b",
                    Motion::WordEnd => "e",
                }),
                Target::TextObject(object) => text.push_str(match object {
                    TextObject::InnerWord => "iw",
                    TextObject::AroundWord => "aw",
                    TextObject::InnerQuote => "i\"",
                    TextObject::AroundQuote => "a\"",
                    TextObject::InnerParen => "i(",
                    TextObject::AroundParen => "a(",
                }),
            }
        }
        _ => unreachable!("change command"),
    }
    text.chars().map(Key::Char).collect()
}
