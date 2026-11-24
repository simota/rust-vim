use rv_core::ByteText;
use std::{ffi::OsStr, os::unix::ffi::OsStrExt};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FilenameCharacters {
    bytes: [bool; 256],
}
impl FilenameCharacters {
    pub fn parse(value: &OsStr) -> Result<Self, String> {
        Self::parse_with_filename_defaults(value, true)
    }
    fn parse_with_filename_defaults(value: &OsStr, filename: bool) -> Result<Self, String> {
        let text = ByteText::from_bytes(value.as_bytes());
        let source = text.as_str().as_bytes();
        let mut bytes = [false; 256];
        if filename {
            bytes[160..].fill(true);
        }
        let mut at = 0;
        while at < source.len() {
            let exclude = source[at] == b'^' && at + 1 < source.len();
            at += usize::from(exclude);
            let start = number_or_character(&text, &mut at);
            let mut end = -1;
            if source.get(at) == Some(&b'-') && at + 1 < source.len() {
                at += 1;
                end = number_or_character(&text, &mut at);
            }
            if !(1..=255).contains(&start)
                || (end != -1 && !(start..=255).contains(&end))
                || source.get(at).is_some_and(|&byte| byte != b',')
            {
                return Err("E474: Invalid argument".into());
            }
            if start == i32::from(b'@') && end == -1 {
                for (n, member) in bytes.iter_mut().enumerate().skip(1) {
                    let c = char::from_u32(n as u32).unwrap();
                    if n == 0xdf || rv_regex::case_fold_equivalents(c).any(|other| other != c) {
                        *member = !exclude;
                    }
                }
            } else {
                bytes[start as usize..=end.max(start) as usize].fill(!exclude);
            }
            let separator = source.get(at) == Some(&b',');
            at += usize::from(separator);
            while source.get(at) == Some(&b' ') {
                at += 1;
            }
            if separator && at == source.len() {
                return Err("E474: Invalid argument".into());
            }
        }
        Ok(Self { bytes })
    }
    pub fn contains(&self, codepoint: u32) -> bool {
        codepoint >= 256 || self.bytes[codepoint as usize]
    }
}

impl Default for FilenameCharacters {
    fn default() -> Self {
        Self::parse(OsStr::new("@,48-57,/,.,-,_,+,,,#,$,%,~,=")).expect("default isfname")
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IdentifierCharacters(FilenameCharacters);
impl IdentifierCharacters {
    pub fn parse(value: &OsStr) -> Result<Self, String> {
        FilenameCharacters::parse_with_filename_defaults(value, false).map(Self)
    }
    pub fn contains(&self, codepoint: u32) -> bool {
        codepoint < 256 && self.0.contains(codepoint)
    }
}

fn number_or_character(text: &ByteText, at: &mut usize) -> i32 {
    let source = text.as_str().as_bytes();
    if source[*at].is_ascii_digit() {
        let mut value = 0i64;
        while let Some(&digit) = source.get(*at).filter(|byte| byte.is_ascii_digit()) {
            value = value
                .saturating_mul(10)
                .saturating_add(i64::from(digit - b'0'));
            *at += 1;
        }
        // Vim reads a long, then uses a signed int for each range endpoint.
        return value as i32;
    }
    let (value, width, valid) = option_character(text, *at);
    *at += width;
    if valid {
        while source.get(*at).is_some_and(|byte| !byte.is_ascii()) {
            let (next, width, _) = option_character(text, *at);
            if !char::from_u32(next).is_some_and(rv_core::is_composing) {
                break;
            }
            *at += width;
        }
    }
    value as i32
}

fn option_character(text: &ByteText, at: usize) -> (u32, usize, bool) {
    if let Some((value, width)) = text.raw_utf8_at(at) {
        return (value, width, true);
    }
    let c = text.as_str()[at..]
        .chars()
        .next()
        .expect("option character");
    match text.raw_byte_at(at) {
        Some(byte) => (u32::from(byte), c.len_utf8(), false),
        None => (u32::from(c), c.len_utf8(), true),
    }
}

impl Default for IdentifierCharacters {
    fn default() -> Self {
        Self::parse(OsStr::new("@,48-57,_,192-255")).expect("default isident")
    }
}
impl crate::Editor {
    pub fn filename_characters(&self) -> FilenameCharacters {
        let Some(crate::OptionValue::Str(value)) = self.option("isfname") else {
            unreachable!("isfname type")
        };
        FilenameCharacters::parse(value).expect("validated isfname")
    }

    pub fn identifier_characters(&self) -> IdentifierCharacters {
        let Some(crate::OptionValue::Str(value)) = self.option("isident") else {
            unreachable!("isident type")
        };
        IdentifierCharacters::parse(value).expect("validated isident")
    }
}
