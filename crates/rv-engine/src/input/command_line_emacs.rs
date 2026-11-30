use super::{KeySource, command_boundaries};
use crate::{Editor, Effect, Key, emacs_keys::EmacsKey};

impl Editor {
    pub(super) fn command_line_emacs_key(&self, key: Key) -> Option<EmacsKey> {
        if self.command_line.is_none()
            || self.command_line_literal
            || self.command_line_register.is_some()
            || !self.emacs_keys_enabled()
        {
            return None;
        }
        EmacsKey::from_key(key)
    }

    pub(super) fn edit_command_line_emacs(&mut self, edit: EmacsKey) -> Vec<Effect> {
        let len = self.command_line.as_ref().expect("command line").len();
        let cursor = self.command_line_cursor.unwrap_or(len).min(len);
        let changes_text = match edit {
            EmacsKey::DeleteChar => len > 0,
            EmacsKey::KillLine => cursor < len,
            _ => false,
        };
        self.begin_command_line_key(changes_text.then(|| Key::from_terminal_code(*b"kD", 0)));
        self.discard_command_completion();
        if self
            .current_input
            .is_some_and(|input| input.source == KeySource::Typed)
        {
            self.command_line_typed = true;
        }
        let command = self.command_line.as_mut().expect("command line");
        let boundaries = command_boundaries(command);
        let next = |at: usize| boundaries.iter().copied().find(|&b| b > at).unwrap_or(len);
        let previous = |at: usize| {
            boundaries
                .iter()
                .copied()
                .take_while(|&b| b < at)
                .last()
                .unwrap_or(0)
        };
        let new_cursor = match edit {
            EmacsKey::DeleteChar if len == 0 => cursor,
            EmacsKey::DeleteChar if cursor == len => {
                let start = previous(len);
                command.truncate(start);
                start
            }
            EmacsKey::DeleteChar => {
                command.replace_range(cursor..next(cursor), &rv_core::ByteText::default());
                cursor
            }
            EmacsKey::KillLine => {
                command.truncate(cursor);
                cursor
            }
            EmacsKey::WordForward => {
                let mut at = cursor;
                if at < len {
                    at = next(at);
                    while at < len && !command.as_str()[at..].starts_with(' ') {
                        at = next(at);
                    }
                }
                at
            }
            EmacsKey::WordBackward => {
                let mut at = cursor;
                if at > 0 {
                    at = previous(at);
                    while at > 0 && !command.as_str()[..at].ends_with(' ') {
                        at = previous(at);
                    }
                }
                at
            }
            EmacsKey::LineStart
            | EmacsKey::LineEnd
            | EmacsKey::CharForward
            | EmacsKey::CharBackward => {
                unreachable!("consume_key turns {edit:?} into a command-line key")
            }
        };
        let new_len = command.len();
        if self.command_line_cursor.is_some() || new_cursor != new_len {
            self.command_line_cursor = Some(new_cursor);
        }
        if changes_text {
            self.redraw_command_line_echo_from(0);
        }
        self.sync_command_line_cursor();
        Vec::new()
    }
}
