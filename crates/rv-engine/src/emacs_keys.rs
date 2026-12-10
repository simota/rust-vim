use crate::{Editor, Key, Mode, OptionValue};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EmacsKey {
    LineStart,
    LineEnd,
    CharForward,
    CharBackward,
    DeleteChar,
    KillLine,
    WordForward,
    WordBackward,
}

impl EmacsKey {
    pub(crate) fn from_key(key: Key) -> Option<Self> {
        match key {
            Key::Alt('f')
            | Key::Modified {
                character: 'f',
                modifiers: 8,
            } => return Some(Self::WordForward),
            Key::Alt('b')
            | Key::Modified {
                character: 'b',
                modifiers: 8,
            } => return Some(Self::WordBackward),
            _ if key == Key::from_terminal_code(*b"kr", 8) => return Some(Self::WordForward),
            _ if key == Key::from_terminal_code(*b"kl", 8) => return Some(Self::WordBackward),
            _ => {}
        }
        match key.merge_character_modifier().unwrap_or(key) {
            Key::Char('\x01') => Some(Self::LineStart),
            Key::Char('\x05') => Some(Self::LineEnd),
            Key::Char('\x06') => Some(Self::CharForward),
            Key::Char('\x02') => Some(Self::CharBackward),
            Key::Char('\x04') => Some(Self::DeleteChar),
            Key::Char('\x0b') => Some(Self::KillLine),
            _ => None,
        }
    }

    #[allow(
        dead_code,
        reason = "interface for the Insert-mode hook built in the next emacskeys unit"
    )]
    pub(crate) fn insert_key(self) -> Option<Key> {
        match self {
            Self::LineStart => Some(Key::from_terminal_code(*b"kh", 0)),
            Self::LineEnd => Some(Key::from_terminal_code(*b"@7", 0)),
            Self::CharForward => Some(Key::Right),
            Self::CharBackward => Some(Key::Left),
            Self::DeleteChar => Some(Key::from_terminal_code(*b"kD", 0)),
            Self::KillLine => None,
            Self::WordForward => Some(Key::from_terminal_code(*b"kr", 2)),
            Self::WordBackward => Some(Key::from_terminal_code(*b"kl", 2)),
        }
    }
}

impl Editor {
    pub(crate) fn emacs_keys_enabled(&self) -> bool {
        matches!(self.option("emacskeys"), Some(OptionValue::Bool(true)))
    }

    pub(crate) fn emacs_keeps_meta(&self, key: Key) -> bool {
        let reaches_insert = self.mode == Mode::Insert && self.insert_literal.is_none();
        let reaches_command_line = self.command_line.is_some()
            && !self.command_line_literal
            && self.command_line_register.is_none();
        self.emacs_keys_enabled()
            && matches!(
                EmacsKey::from_key(key),
                Some(EmacsKey::WordForward | EmacsKey::WordBackward)
            )
            && (reaches_insert || reaches_command_line)
            && self.message_acknowledgement.is_none()
            && self.history_output.is_none()
    }
}

#[cfg(test)]
mod tests {
    use super::EmacsKey;
    use crate::Key;

    #[test]
    fn control_forms_map_to_the_same_emacs_key() {
        for (letter, code, want) in [
            ('a', '\x01', EmacsKey::LineStart),
            ('e', '\x05', EmacsKey::LineEnd),
            ('f', '\x06', EmacsKey::CharForward),
            ('b', '\x02', EmacsKey::CharBackward),
            ('d', '\x04', EmacsKey::DeleteChar),
            ('k', '\x0b', EmacsKey::KillLine),
        ] {
            for key in [
                Key::Char(code),
                Key::Control(letter),
                Key::Control(letter.to_ascii_uppercase()),
                Key::Modified {
                    character: letter,
                    modifiers: 4,
                },
            ] {
                assert_eq!(EmacsKey::from_key(key), Some(want), "{key:?}");
            }
        }
    }

    #[test]
    fn meta_forms_map_to_word_motions() {
        for (letter, want) in [('f', EmacsKey::WordForward), ('b', EmacsKey::WordBackward)] {
            for key in [
                Key::Alt(letter),
                Key::Modified {
                    character: letter,
                    modifiers: 8,
                },
            ] {
                assert_eq!(EmacsKey::from_key(key), Some(want), "{key:?}");
            }
        }
    }

    #[test]
    fn meta_arrows_map_to_word_motions() {
        for (name, xterm_name, want) in [
            (*b"kr", [253, 68], EmacsKey::WordForward),
            (*b"kl", [253, 67], EmacsKey::WordBackward),
        ] {
            for key in [
                Key::from_terminal_code(name, 8),
                Key::from_terminal_code(xterm_name, 8),
            ] {
                assert_eq!(EmacsKey::from_key(key), Some(want), "{key:?}");
            }
        }
    }

    #[test]
    fn other_keys_are_not_emacs_keys() {
        for key in [
            Key::Char('æ'),
            Key::Char('â'),
            Key::Alt('F'),
            Key::Alt('B'),
            Key::Modified {
                character: 'a',
                modifiers: 6,
            },
            Key::Modified {
                character: 'a',
                modifiers: 12,
            },
            Key::Native(rv_core::NativeCodepoint::new(0x80).expect("native")),
            Key::Char('a'),
            Key::Char('\x0e'),
            Key::Left,
            Key::Right,
            Key::from_terminal_code(*b"kr", 2),
            Key::from_terminal_code(*b"kl", 4),
            Key::from_terminal_code(*b"kr", 12),
        ] {
            assert_eq!(EmacsKey::from_key(key), None, "{key:?}");
        }
    }

    #[test]
    fn insert_stand_ins_follow_the_key_table() {
        assert_eq!(
            EmacsKey::LineStart.insert_key(),
            Some(Key::from_terminal_code(*b"kh", 0))
        );
        assert_eq!(
            EmacsKey::LineEnd.insert_key(),
            Some(Key::from_terminal_code(*b"@7", 0))
        );
        assert_eq!(EmacsKey::CharForward.insert_key(), Some(Key::Right));
        assert_eq!(EmacsKey::CharBackward.insert_key(), Some(Key::Left));
        assert_eq!(
            EmacsKey::DeleteChar.insert_key(),
            Some(Key::from_terminal_code(*b"kD", 0))
        );
        assert_eq!(EmacsKey::KillLine.insert_key(), None);
        assert_eq!(
            EmacsKey::WordForward.insert_key(),
            Some(Key::from_terminal_code(*b"kr", 2))
        );
        assert_eq!(
            EmacsKey::WordBackward.insert_key(),
            Some(Key::from_terminal_code(*b"kl", 2))
        );
    }
}
