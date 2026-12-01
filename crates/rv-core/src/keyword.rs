//! Vimのiskeyword文字表。Unicodeの文字種はcharacter.rsの固定表を使う。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeywordSet {
    bytes: [u64; 4],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeywordError {
    pub offset: usize,
}
impl std::fmt::Display for KeywordError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "iskeywordの値が不正です（位置{}）", self.offset)
    }
}
impl std::error::Error for KeywordError {}
impl Default for KeywordSet {
    fn default() -> Self {
        Self::parse(Self::VIM_DEFAULT).expect("default keyword list")
    }
}
impl std::str::FromStr for KeywordSet {
    type Err = KeywordError;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::parse(value)
    }
}

fn character(rest: &mut &str) -> Option<u8> {
    let first = rest.chars().next()?;
    if first.is_ascii_digit() {
        let mut number = 0u16;
        while let Some(digit) = rest.chars().next().filter(char::is_ascii_digit) {
            number = number
                .checked_mul(10)?
                .checked_add(digit as u16 - '0' as u16)?;
            if number > 255 {
                return None;
            }
            *rest = &rest[1..];
        }
        u8::try_from(number).ok()
    } else {
        *rest = &rest[first.len_utf8()..];
        u8::try_from(first as u32).ok()
    }
}
fn alphabetic(code: u8) -> bool {
    code.is_ascii_alphabetic() || matches!(code, 181 | 192..=214 | 216..=246 | 248..=255)
}
impl KeywordSet {
    pub const VIM_DEFAULT: &'static str = "@,48-57,_,192-255";

    /// 1～255の文字・10進数・範囲・除外を順に適用する。カンマ自体も文字となる。
    pub fn parse(value: &str) -> Result<Self, KeywordError> {
        Self::parse_with(value, alphabetic)
    }

    /// 'isfname' uses the same syntax, but in Vim its `@` does not take
    /// U+00B5 (observed with `\f` in Vim 9.1).
    pub fn parse_isfname(value: &str) -> Result<Self, KeywordError> {
        Self::parse_with(value, |code| code != 181 && alphabetic(code))
    }

    fn parse_with(value: &str, alphabetic: fn(u8) -> bool) -> Result<Self, KeywordError> {
        let mut set = Self { bytes: [0; 4] };
        let mut rest = value;
        while !rest.is_empty() {
            let offset = value.len() - rest.len();
            let error = || KeywordError { offset };
            let remove = rest.starts_with('^') && rest.len() > 1;
            if remove {
                rest = &rest[1..];
            }
            let first = character(&mut rest)
                .filter(|code| *code > 0)
                .ok_or_else(error)?;
            let range = rest.starts_with('-') && rest.len() > 1;
            let last = if range {
                rest = &rest[1..];
                character(&mut rest)
                    .filter(|code| *code >= first)
                    .ok_or_else(error)?
            } else {
                first
            };
            if !rest.is_empty() && !rest.starts_with(',') {
                return Err(error());
            }
            let letters = first == b'@' && !range;
            let (first, last) = if letters { (1, 255) } else { (first, last) };
            for code in first..=last {
                if !letters || alphabetic(code) {
                    let mask = 1u64 << (code % 64);
                    let word = &mut set.bytes[usize::from(code / 64)];
                    if remove {
                        *word &= !mask;
                    } else {
                        *word |= mask;
                    }
                }
            }
            if let Some(next) = rest.strip_prefix(',') {
                rest = next.trim_start_matches(' ');
                if rest.is_empty() {
                    return Err(error());
                }
            }
        }
        Ok(set)
    }

    pub fn contains(&self, character: char) -> bool {
        let code = character as u32;
        if code >= 256 {
            return crate::word_class(character) >= 2;
        }
        code != 0 && self.bytes[code as usize / 64] & (1 << (code % 64)) != 0
    }

    /// 単語移動/境界の文字種。空白は文字表に加えても空白の種別を保つ。
    pub fn class(&self, character: char) -> u32 {
        if character as u32 >= 256 {
            crate::word_class(character)
        } else if matches!(character, ' ' | '\t' | '\0' | '\u{a0}') {
            0
        } else if self.contains(character) {
            2
        } else {
            1
        }
    }
}
