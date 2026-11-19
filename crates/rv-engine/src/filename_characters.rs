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
        // #TODO(agent): UNVERIFIED raw/non-scalar option byte grammar beyond the fixed Native UTF-8 corpus.
        let text = ByteText::from_bytes(value.as_bytes());
        let mut units = Vec::new();
        let mut at = 0;
        while at < text.len() {
            if let Some((value, length)) = text.raw_utf8_at(at) {
                units.push(value);
                at += length;
            } else {
                let c = text.as_str()[at..].chars().next().unwrap();
                units.push(text.raw_byte_at(at).map_or(c as u32, u32::from));
                at += c.len_utf8();
            }
        }
        let mut bytes = [false; 256];
        if filename {
            bytes[160..].fill(true);
        }
        let mut at = 0;
        while at < units.len() {
            let exclude = units[at] == u32::from(b'^') && at + 1 < units.len();
            at += usize::from(exclude);
            let start = number_or_character(&units, &mut at)?;
            let range = units.get(at) == Some(&u32::from(b'-')) && at + 1 < units.len();
            let end = if range {
                at += 1;
                number_or_character(&units, &mut at)?
            } else {
                start
            };
            if start == 0
                || start > end
                || end > 255
                || units.get(at).is_some_and(|c| *c != u32::from(b','))
            {
                return Err("E474: Invalid argument".into());
            }
            if start == u32::from(b'@') && !range {
                for (n, member) in bytes.iter_mut().enumerate().skip(1) {
                    let c = char::from_u32(n as u32).unwrap();
                    if n == 0xdf || rv_regex::case_fold_equivalents(c).any(|other| other != c) {
                        *member = !exclude;
                    }
                }
            } else {
                bytes[start as usize..=end as usize].fill(!exclude);
            }
            let separator = units.get(at) == Some(&u32::from(b','));
            at += usize::from(separator);
            while units.get(at) == Some(&u32::from(b' ')) {
                at += 1;
            }
            if separator && at == units.len() {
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

fn number_or_character(units: &[u32], at: &mut usize) -> Result<u32, String> {
    let first = units[*at];
    *at += 1;
    if !(u32::from(b'0')..=u32::from(b'9')).contains(&first) {
        return Ok(first);
    }
    let mut value = first - u32::from(b'0');
    while let Some(digit) = units
        .get(*at)
        .filter(|c| (u32::from(b'0')..=u32::from(b'9')).contains(c))
    {
        value = value
            .checked_mul(10)
            .and_then(|n| n.checked_add(*digit - u32::from(b'0')))
            .ok_or("E474: Invalid argument")?;
        *at += 1;
    }
    Ok(value)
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
