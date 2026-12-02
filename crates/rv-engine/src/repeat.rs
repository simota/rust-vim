use crate::{
    Command, Editor, InsertEntry, Key, KeySource, Mode, Motion, Operator, QueuedKey, RegisterName,
    Target,
};

pub(super) struct Change {
    command: Command,
    insert: Vec<Key>,
    insert_complete: bool,
    search: Option<rv_core::ByteText>,
    visual: Option<crate::visual::Shape>,
}
impl Editor {
    pub(super) fn begin_change(&mut self, command: Command) {
        let command = match command {
            Command::Operate {
                op,
                target: Target::Motion(Motion::WordForwardBig),
                register,
                count,
            } if self
                .current_input
                .is_some_and(|input| input.key == Key::Control(' ')) =>
            {
                Command::Operate {
                    op,
                    target: Target::Motion(Motion::SpaceRight),
                    register,
                    count,
                }
            }
            Command::Operate {
                op,
                target: Target::Motion(Motion::FirstLine | Motion::LastLineEnd),
                register,
                count,
            } if self.current_input.is_some_and(|input| {
                input
                    .key
                    .line_edge()
                    .is_some_and(|edge| !edge.control && edge.modifiers & 4 != 0)
            }) =>
            {
                // Native prep_redo records cmdchar, without the residual mod_mask.
                let edge = self
                    .current_input
                    .expect("line-edge input")
                    .key
                    .line_edge()
                    .expect("line-edge key");
                Command::Operate {
                    op,
                    target: Target::Motion(if edge.end {
                        Motion::LineEnd
                    } else {
                        Motion::LineStart
                    }),
                    register,
                    count,
                }
            }
            command => command,
        };
        self.pending_change = match command {
            Command::OperateVisual {
                op:
                    Operator::Delete
                    | Operator::Change
                    | Operator::Lowercase
                    | Operator::Uppercase
                    | Operator::SwapCase
                    | Operator::ShiftRight
                    | Operator::ShiftLeft,
                ..
            }
            | Command::Increment { .. }
            | Command::SearchIdent {
                op:
                    Some(
                        Operator::Delete
                        | Operator::Change
                        | Operator::Lowercase
                        | Operator::Uppercase
                        | Operator::SwapCase,
                    ),
                ..
            }
            | Command::StartSearch {
                op:
                    Some(
                        Operator::Delete
                        | Operator::Change
                        | Operator::Lowercase
                        | Operator::Uppercase
                        | Operator::SwapCase,
                    ),
                ..
            }
            | Command::LowercaseVisual { .. }
            | Command::EnterInsert { .. }
            | Command::DeleteChar { .. }
            | Command::Replace { .. }
            | Command::Join { .. }
            | Command::SwapCase { .. }
            | Command::Put { .. }
            | Command::PutAndAdvance { .. }
            | Command::Operate {
                op:
                    Operator::Delete
                    | Operator::Change
                    | Operator::Lowercase
                    | Operator::Uppercase
                    | Operator::SwapCase
                    | Operator::ShiftRight
                    | Operator::ShiftLeft,
                ..
            } => Some(Change {
                command,
                insert: Vec::new(),
                insert_complete: false,
                search: None,
                visual: if matches!(self.mode, Mode::Visual { replay: true, .. }) {
                    self.last_change.as_ref().and_then(|change| change.visual)
                } else {
                    self.visual_shape()
                },
            }),
            _ => None,
        };
    }
    pub(super) fn set_join_redo_count(&mut self, count: u32) {
        if let Some(change) = self.pending_change.as_mut()
            && let Command::Join { count: saved, .. } = &mut change.command
        {
            *saved = Some(count);
        }
    }
    pub(super) fn cancel_change(&mut self) {
        self.pending_change = None;
        self.flush_generated_input();
    }
    pub(super) fn finish_change(&mut self) {
        if self.mode == Mode::Normal
            && self.pending_readonly.is_none()
            && self.command_line.is_none()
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
                    | Command::StartSearch {
                        op: Some(Operator::Change),
                        ..
                    }
                    | Command::OperateVisual {
                        op: Operator::Change,
                        ..
                    }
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
            'R' => InsertEntry::Replace,
            _ => InsertEntry::Insert,
        };
        self.begin_change(Command::EnterInsert { entry, count: None });
    }
    pub(super) fn save_search_change(&mut self, raw: &rv_core::ByteText) {
        if let Some(change) = self.pending_change.as_mut() {
            change.search = Some(raw.to_owned());
        }
    }
    pub(super) fn save_insert_change(&mut self, keys: &[Key]) {
        if let Some(change) = self.pending_change.as_mut() {
            change.insert = keys.to_vec();
            change.insert_complete = true;
        }
    }
    pub(super) fn finish_insert_segment(&mut self, keys: &[Key]) {
        self.save_insert_change(keys);
        if let Some(change) = self.pending_change.take() {
            self.last_change = Some(change);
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
            Command::LowercaseVisual { count: old }
            | Command::OperateVisual { count: old, .. }
            | Command::EnterInsert { count: old, .. }
            | Command::DeleteChar { count: old, .. }
            | Command::Replace { count: old, .. }
            | Command::Join { count: old, .. }
            | Command::SwapCase { count: old }
            | Command::Operate { count: old, .. }
            | Command::Put { count: old, .. }
            | Command::PutAndAdvance { count: old, .. }
            | Command::Increment { count: old, .. }
            | Command::SearchIdent { count: old, .. }
            | Command::StartSearch { count: old, .. } => {
                if count.is_some() {
                    *old = count;
                }
            }
            _ => unreachable!("recorded change command"),
        }
        if let Command::OperateVisual { register, .. }
        | Command::DeleteChar { register, .. }
        | Command::Operate { register, .. }
        | Command::Put { register, .. }
        | Command::PutAndAdvance { register, .. }
        | Command::SearchIdent { register, .. }
        | Command::StartSearch { register, .. } = &mut command
            && let Some(name) = register
            && ('1'..='8').contains(&name.as_char())
        {
            *register = RegisterName::new(char::from(name.as_char() as u8 + 1));
        }
        let insert = change.insert.clone();
        let insert_complete = change.insert_complete;
        let search = change.search.clone();
        let visual = change.visual;
        let mut keys = if let Command::LowercaseVisual { .. } = command {
            self.replay_visual(visual.expect("visual lowercase shape"));
            vec![Key::Char('u')]
        } else if let Command::OperateVisual { op, register, .. } = command {
            self.replay_visual(visual.expect("visual change shape"));
            let mut keys = Vec::new();
            if let Some(register) = register {
                keys.push(Key::Char('"'));
                keys.push(Key::Char(register.as_char()));
            }
            keys.push(Key::Char(match op {
                Operator::Delete => 'd',
                Operator::Change => 'c',
                Operator::Yank => 'y',
                Operator::ShiftRight => '>',
                Operator::ShiftLeft => '<',
                Operator::Uppercase => 'U',
                Operator::SwapCase => '~',
                Operator::Lowercase => unreachable!("Visual u is LowercaseVisual"),
            }));
            keys
        } else if let (Command::Replace { replacement, .. }, Some(shape)) = (command, visual) {
            // Visual r and p are repeated over an area of the same size.
            self.replay_visual(shape);
            vec![Key::Char('r'), Key::from_native(replacement)]
        } else if let (Command::Put { .. } | Command::PutAndAdvance { .. }, Some(shape)) =
            (command, visual)
        {
            // Vim's nv_put runs the delete operator for Visual p, and only that
            // delete is recorded for redo: . deletes an area of the same size.
            self.replay_visual(shape);
            vec![Key::Char('d')]
        } else if let (Command::Join { spaces, .. }, Some(shape)) = (command, visual) {
            // Visual J and gJ are repeated over an area of the same size.
            self.replay_visual(shape);
            if spaces {
                vec![Key::Char('J')]
            } else {
                vec![Key::Char('g'), Key::Char('J')]
            }
        } else {
            command_keys(command, search.as_ref())
        };
        if matches!(
            command,
            Command::EnterInsert { .. }
                | Command::StartSearch {
                    op: Some(Operator::Change),
                    ..
                }
                | Command::OperateVisual {
                    op: Operator::Change,
                    ..
                }
                | Command::Operate {
                    op: Operator::Change,
                    ..
                }
        ) && insert_complete
        {
            keys.extend_from_slice(&insert);
            keys.push(Key::Escape);
        }
        self.redo_keeps_find = matches!(
            command,
            Command::Operate {
                target: Target::Motion(Motion::Find { .. }),
                ..
            }
        )
        .then_some(true);
        self.prepend_script(keys);
    }
}
fn operator_prefix(op: Operator) -> &'static str {
    match op {
        Operator::Delete => "d",
        Operator::Change => "c",
        Operator::Yank => "y",
        Operator::Lowercase => "gu",
        Operator::Uppercase => "gU",
        Operator::SwapCase => "g~",
        Operator::ShiftRight => ">",
        Operator::ShiftLeft => "<",
    }
}
fn command_keys(command: Command, search: Option<&rv_core::ByteText>) -> Vec<Key> {
    let (register, count) = match command {
        Command::DeleteChar { register, count }
        | Command::Operate {
            register, count, ..
        }
        | Command::Put {
            register, count, ..
        }
        | Command::PutAndAdvance {
            register, count, ..
        }
        | Command::StartSearch {
            register, count, ..
        }
        | Command::SearchIdent {
            register, count, ..
        } => (register, count),
        Command::EnterInsert { count, .. }
        | Command::Increment { count, .. }
        | Command::Replace { count, .. }
        | Command::Join { count, .. }
        | Command::SwapCase { count } => (None, count),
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
        Command::SearchIdent {
            forward, whole, op, ..
        } => {
            text.push_str(operator_prefix(op.expect("operator ident search")));
            if !whole {
                text.push('g');
            }
            text.push(if forward { '*' } else { '#' });
        }
        Command::StartSearch { forward, op, .. } => {
            if let Some(op) = op {
                text.push_str(match op {
                    Operator::Delete => "d",
                    Operator::Change => "c",
                    Operator::Yank => "y",
                    Operator::Lowercase => "gu",
                    Operator::Uppercase => "gU",
                    Operator::SwapCase => "g~",
                    Operator::ShiftRight => ">",
                    Operator::ShiftLeft => "<",
                });
            }
            text.push(if forward { '/' } else { '?' });
            let mut keys: Vec<_> = text.chars().map(Key::Char).collect();
            keys.extend(
                crate::ex_normal::native_characters(search.expect("recorded search input"))
                    .map(Key::from_native),
            );
            keys.push(Key::Enter);
            return keys;
        }
        Command::Replace { replacement, .. } => {
            text.push('r');
            let mut keys: Vec<_> = text.chars().map(Key::Char).collect();
            keys.push(Key::from_native(replacement));
            return keys;
        }
        Command::SwapCase { .. } => text.push('~'),
        Command::Increment { subtract, .. } => text.push(if subtract { '\x18' } else { '\x01' }),
        Command::Join { spaces, .. } => text.push_str(if spaces { "J" } else { "gJ" }),
        Command::DeleteChar { .. } => text.push('x'),
        Command::Put { before, .. } | Command::PutAndAdvance { before, .. } => {
            if matches!(command, Command::PutAndAdvance { .. }) {
                text.push('g');
            }
            text.push(if before { 'P' } else { 'p' });
        }
        Command::EnterInsert { entry, .. } => text.push(entry.key()),
        Command::Operate { op, target, .. } => {
            let (prefix, line_key) = match op {
                Operator::Delete => ("d", 'd'),
                Operator::Change => ("c", 'c'),
                Operator::Yank => ("y", 'y'),
                Operator::Lowercase => ("gu", 'u'),
                Operator::Uppercase => ("gU", 'U'),
                Operator::SwapCase => ("g~", '~'),
                Operator::ShiftRight => (">", '>'),
                Operator::ShiftLeft => ("<", '<'),
            };
            text.push_str(prefix);
            match target {
                Target::Line => text.push(line_key),
                Target::RepeatSubstitute { force } => {
                    if let Some(force) = force {
                        text.push(match force {
                            crate::MotionForce::Character => 'v',
                            crate::MotionForce::Line => 'V',
                        });
                    }
                    text.push_str("g&");
                }
                Target::Motion(Motion::Mark { name, linewise }) => {
                    text.push(if linewise { '\'' } else { '`' });
                    text.push(name);
                }
                Target::Motion(Motion::LastLineEnd) => {
                    let mut keys: Vec<_> = text.chars().map(Key::Char).collect();
                    keys.push(Key::from_terminal_code(*b"@7", 4));
                    return keys;
                }
                Target::Motion(Motion::Find {
                    target,
                    forward,
                    till,
                }) => {
                    text.push(match (forward, till) {
                        (true, false) => 'f',
                        (false, false) => 'F',
                        (true, true) => 't',
                        (false, true) => 'T',
                    });
                    text.push(target);
                }
                Target::Motion(motion) => text.push_str(match motion {
                    Motion::Find { .. } => unreachable!("handled find motion"),
                    Motion::RepeatFind { reverse: false } => ";",
                    Motion::RepeatFind { reverse: true } => ",",
                    Motion::RelativeMark { forward, linewise } => match (forward, linewise) {
                        (true, true) => "]'",
                        (true, false) => "]`",
                        (false, true) => "['",
                        (false, false) => "[`",
                    },
                    Motion::UnmatchedParen { forward: true } => "])",
                    Motion::UnmatchedParen { forward: false } => "[(",
                    Motion::UnmatchedBrace { forward: true } => "]}",
                    Motion::UnmatchedBrace { forward: false } => "[{",
                    Motion::Section {
                        forward: true,
                        closing: false,
                    } => "]]",
                    Motion::Section {
                        forward: true,
                        closing: true,
                    } => "][",
                    Motion::Section {
                        forward: false,
                        closing: false,
                    } => "[[",
                    Motion::Section {
                        forward: false,
                        closing: true,
                    } => "[]",
                    Motion::CommentBoundary { forward: true } => "]/",
                    Motion::CommentBoundary { forward: false } => "[/",
                    Motion::ConditionalBoundary { forward: true } => "]#",
                    Motion::ConditionalBoundary { forward: false } => "[#",
                    Motion::WordEndBig => "E",
                    Motion::WordEndBack => "ge",
                    Motion::WordEndBackBig => "gE",
                    Motion::MatchPair | Motion::Percent => "%",
                    Motion::ParagraphForward => "}",
                    Motion::ParagraphBack => "{",
                    Motion::ScreenTop => "H",
                    Motion::ScreenMiddle => "M",
                    Motion::ScreenBottom => "L",
                    Motion::SearchRepeat { reverse: false } => "n",
                    Motion::SearchRepeat { reverse: true } => "N",
                    Motion::Mark { .. } => unreachable!("handled mark motion"),
                    Motion::Left => "h",
                    Motion::Right => "l",
                    Motion::SpaceRight => " ",
                    Motion::Up => "k",
                    Motion::Down => "j",
                    Motion::LineStart => "0",
                    Motion::Column => "|",
                    Motion::FirstNonBlank => "^",
                    Motion::LineEnd => "$",
                    Motion::FirstLine => "gg",
                    Motion::LastLine => "G",
                    Motion::LastLineEnd => unreachable!("handled file-end motion"),
                    Motion::WordForward => "w",
                    Motion::WordForwardBig => "W",
                    Motion::WordBack => "b",
                    Motion::WordBackBig => "B",
                    Motion::WordEnd => "e",
                }),
                Target::TextObject(object) => text.push_str(&object.keys()),
            }
        }
        _ => unreachable!("change command"),
    }
    text.chars().map(Key::Char).collect()
}
