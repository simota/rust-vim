use crate::Key;

// Native modifier_keys_table order is significant; see docs/third-party.md.
pub fn simplify_terminal_code(name: [u8; 2], modifiers: &mut u8) -> [u8; 2] {
    for &(mask, base, modified) in MODIFIED {
        if name == base && *modifiers & mask != 0 {
            *modifiers &= !mask;
            return modified;
        }
    }
    name
}
impl Key {
    pub fn from_native(value: rv_core::NativeCodepoint) -> Self {
        value.as_char().map_or(Self::Native(value), Self::Char)
    }
    pub(super) fn native_code(self) -> i64 {
        if let Self::Modified {
            character: '\t',
            modifiers,
        } = self
            && modifiers & 2 != 0
        {
            return Self::from_terminal_code(*b"kB", modifiers & !2).native_code();
        }
        let key = self.merge_character_modifier().unwrap_or(self);
        match key {
            Self::Native(value) => i64::from(value.value()),
            Self::Char('\0') => -22783,
            Self::Char(c)
            | Self::Control(c)
            | Self::Alt(c)
            | Self::Modified { character: c, .. } => c as i64,
            Self::Enter => 13,
            Self::Escape => 27,
            Self::Backspace => -25195,
            Self::Left => -27755,
            Self::Right => -29291,
            Self::Up => -30059,
            Self::Down => -25707,
            Self::Special { name, .. } => -(i64::from(name[0]) + 256 * i64::from(name[1])),
        }
    }
    pub fn received_character(character: char, modifiers: u8) -> Self {
        if modifiers != 0 {
            return Self::Modified {
                character,
                modifiers,
            };
        }
        match character {
            '\r' => Self::Enter,
            '\x1b' => Self::Escape,
            c => Self::Char(c),
        }
    }
    pub(super) fn mapping_identity(self) -> Self {
        match self {
            Self::Modified {
                character,
                modifiers: 4,
            } => Self::Control(character),
            Self::Modified {
                character,
                modifiers: 8,
            } => Self::Alt(character),
            key => key,
        }
    }
    pub(super) fn merge_character_modifier(self) -> Option<Self> {
        let (character, mut modifiers) = match self {
            Self::Modified {
                character,
                modifiers,
            } => (character, modifiers),
            Self::Control(c) => (c, 4),
            Self::Alt(c) => (c, 8),
            _ => return None,
        };
        let mut code = character as u32;
        if modifiers & 4 != 0 {
            if (96..=127).contains(&code) || (64..=95).contains(&code) {
                code &= 31;
            } else if code == u32::from(b'6') {
                code = 30;
            }
            if code != character as u32 {
                modifiers &= !4;
            }
        }
        if modifiers & 24 != 0 && code <= 127 {
            code += 128;
            modifiers &= !24;
        }
        (code != character as u32).then(|| {
            Self::received_character(
                char::from_u32(code).expect("merged ASCII modifier"),
                modifiers,
            )
        })
    }

    pub fn from_character(mut character: char, mut modifiers: u8, simplify: bool) -> Self {
        if character == '\t' && modifiers & 2 != 0 {
            return Self::from_terminal_code(*b"kB", modifiers & !2);
        }
        if modifiers & 2 != 0 && character.is_ascii_alphabetic() {
            character = character.to_ascii_uppercase();
            if simplify || matches!(modifiers, 2 | 10 | 18) {
                modifiers &= !2;
            }
        }
        if modifiers & 4 != 0 && character.is_ascii_alphabetic() {
            character = character.to_ascii_uppercase();
        }
        if simplify
            && modifiers & 4 != 0
            && (character.is_ascii_alphabetic() || ('?'..='_').contains(&character))
        {
            character = if character == '?' {
                '\x7f'
            } else {
                char::from(character as u8 & 31)
            };
            modifiers &= !4;
            if character == '\0' {
                return Self::from_terminal_code([255, 88], modifiers);
            }
        }
        if simplify && modifiers & 8 != 0 && character.is_ascii() {
            character = char::from(character as u8 | 128);
            modifiers &= !8;
        }
        match modifiers {
            0 => match character {
                '\r' => Self::Enter,
                '\x1b' => Self::Escape,
                _ => Self::Char(character),
            },
            4 => Self::Control(character),
            8 => Self::Alt(character),
            _ => Self::Modified {
                character,
                modifiers,
            },
        }
    }

    pub fn from_terminal_code(name: [u8; 2], mut modifiers: u8) -> Self {
        // check_termcode canonicalizes x aliases before folding modifiers.
        let name = match name {
            [253, 65] => *b"ku",
            [253, 66] => *b"kd",
            [253, 67] => *b"kl",
            [253, 68] => *b"kr",
            [253, 63 | 64] => *b"kh",
            [253, 61 | 62] => *b"@7",
            [253, 57..=60] => [b'k', name[1] - 57 + b'1'],
            [253, 71..=74] => [253, name[1] - 71 + 6],
            [255, _] => [255, b'X'],
            _ => name,
        };
        let name = simplify_terminal_code(name, &mut modifiers);
        if modifiers == 0 {
            match &name {
                b"kl" => return Self::Left,
                b"kr" => return Self::Right,
                b"ku" => return Self::Up,
                b"kd" => return Self::Down,
                b"kb" => return Self::Backspace,
                [255, 88] => return Self::Char('\0'),
                _ => {}
            }
        }
        Self::Special { name, modifiers }
    }
}
const MODIFIED: &[(u8, [u8; 2], [u8; 2])] = &[
    (2, [64, 49], [38, 57]),
    (2, [64, 50], [38, 48]),
    (2, [64, 52], [42, 49]),
    (2, [64, 53], [42, 50]),
    (2, [64, 54], [42, 51]),
    (2, [107, 68], [42, 52]),
    (2, [107, 76], [42, 53]),
    (2, [64, 55], [42, 55]),
    (4, [64, 55], [253, 88]),
    (2, [64, 57], [42, 57]),
    (2, [64, 48], [42, 48]),
    (2, [37, 49], [35, 49]),
    (2, [107, 104], [35, 50]),
    (4, [107, 104], [253, 87]),
    (2, [107, 73], [35, 51]),
    (2, [107, 108], [35, 52]),
    (4, [107, 108], [253, 85]),
    (2, [37, 51], [37, 97]),
    (2, [37, 52], [37, 98]),
    (2, [37, 53], [37, 99]),
    (2, [37, 55], [37, 100]),
    (2, [37, 56], [37, 101]),
    (2, [37, 57], [37, 102]),
    (2, [37, 48], [37, 103]),
    (2, [38, 51], [37, 104]),
    (2, [107, 114], [37, 105]),
    (4, [107, 114], [253, 86]),
    (2, [38, 53], [37, 106]),
    (2, [38, 54], [33, 49]),
    (2, [38, 55], [33, 50]),
    (2, [38, 56], [33, 51]),
    (2, [107, 117], [253, 4]),
    (2, [107, 100], [253, 5]),
    (2, [253, 57], [253, 71]),
    (2, [253, 58], [253, 72]),
    (2, [253, 59], [253, 73]),
    (2, [253, 60], [253, 74]),
    (2, [107, 49], [253, 6]),
    (2, [107, 50], [253, 7]),
    (2, [107, 51], [253, 8]),
    (2, [107, 52], [253, 9]),
    (2, [107, 53], [253, 10]),
    (2, [107, 54], [253, 11]),
    (2, [107, 55], [253, 12]),
    (2, [107, 56], [253, 13]),
    (2, [107, 57], [253, 14]),
    (2, [107, 59], [253, 15]),
    (2, [70, 49], [253, 16]),
    (2, [70, 50], [253, 17]),
    (2, [70, 51], [253, 18]),
    (2, [70, 52], [253, 19]),
    (2, [70, 53], [253, 20]),
    (2, [70, 54], [253, 21]),
    (2, [70, 55], [253, 22]),
    (2, [70, 56], [253, 23]),
    (2, [70, 57], [253, 24]),
    (2, [70, 65], [253, 25]),
    (2, [70, 66], [253, 26]),
    (2, [70, 67], [253, 27]),
    (2, [70, 68], [253, 28]),
    (2, [70, 69], [253, 29]),
    (2, [70, 70], [253, 30]),
    (2, [70, 71], [253, 31]),
    (2, [70, 72], [253, 32]),
    (2, [70, 73], [253, 33]),
    (2, [70, 74], [253, 34]),
    (2, [70, 75], [253, 35]),
    (2, [70, 76], [253, 36]),
    (2, [70, 77], [253, 37]),
    (2, [70, 78], [253, 38]),
    (2, [70, 79], [253, 39]),
    (2, [70, 80], [253, 40]),
    (2, [70, 81], [253, 41]),
    (2, [70, 82], [253, 42]),
    (2, [253, 54], [107, 66]),
];

pub(super) struct LineEdge {
    pub(super) end: bool,
    pub(super) control: bool,
    pub(super) modifiers: u8,
}
impl Key {
    pub(super) fn horizontal_word(self) -> Option<(bool, bool)> {
        let Self::Special { name, modifiers } = self else {
            return None;
        };
        match &name {
            b"kl" if modifiers & 6 != 0 => Some((false, modifiers & 4 != 0)),
            b"kr" if modifiers & 6 != 0 => Some((true, modifiers & 4 != 0)),
            b"#4" => Some((false, false)),
            b"%i" => Some((true, false)),
            [253, 85] => Some((false, true)),
            [253, 86] => Some((true, true)),
            _ => None,
        }
    }

    pub(super) fn line_edge(self) -> Option<LineEdge> {
        let Self::Special { name, modifiers } = self else {
            return None;
        };
        let (end, control) = match &name {
            b"kh" | b"K1" | b"#2" => (false, false),
            b"@7" | b"K4" | b"*7" => (true, false),
            [253, 87] => (false, true),
            [253, 88] => (true, true),
            _ => return None,
        };
        Some(LineEdge {
            end,
            control,
            modifiers,
        })
    }
}
