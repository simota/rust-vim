use std::{borrow::Cow, collections::BTreeSet, ops::Range};

/// UTF-8 text plus the positions of bytes that could not be decoded.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ByteText {
    pub(super) utf8: String,
    pub(super) raw: BTreeSet<usize>,
}
impl From<crate::NativeCodepoint> for ByteText {
    fn from(character: crate::NativeCodepoint) -> Self {
        if !character.has_noncanonical_encoding()
            && let Some(c) = character.as_char()
        {
            return c.to_string().into();
        }
        let value = character.value();
        let length = character.len_utf8();
        if length == 1 {
            return Self::from_bytes(&[value as u8]);
        }
        let mut bytes = vec![(0xffu8 << (8 - length)) | (value >> (6 * (length - 1))) as u8];
        for index in (0..length - 1).rev() {
            bytes.push(0x80 | ((value >> (6 * index)) & 0x3f) as u8);
        }
        Self::from_bytes(&bytes)
    }
}
impl ByteText {
    /// Encode Vim's legacy 31-bit UTF-8, retaining non-scalar byte sequences.
    pub fn from_native_codepoint(value: u32) -> Option<Self> {
        crate::NativeCodepoint::new(value).map(Self::from)
    }
    pub(super) fn c1_controls(&self) -> BTreeSet<usize> {
        // U+0080..=U+009F are exactly the UTF-8 sequences C2 80..=C2 9F, and
        // C2 is always a lead byte, so a byte scan finds the same characters
        // as decoding every char. Chunks without C2 are skipped in bulk.
        const CHUNK: usize = 64;
        let bytes = self.utf8.as_bytes();
        let mut found = BTreeSet::new();
        for (index, chunk) in bytes.chunks(CHUNK).enumerate() {
            if !chunk.iter().fold(false, |any, &byte| any | (byte == 0xc2)) {
                continue;
            }
            let base = index * CHUNK;
            for (offset, _) in chunk.iter().enumerate().filter(|(_, byte)| **byte == 0xc2) {
                let at = base + offset;
                if bytes
                    .get(at + 1)
                    .is_some_and(|next| (0x80..=0x9f).contains(next))
                    && !self.raw.contains(&at)
                {
                    found.insert(at);
                }
            }
        }
        found
    }
    pub fn from_bytes(bytes: &[u8]) -> Self {
        let mut value = Self {
            utf8: String::new(),
            raw: BTreeSet::new(),
        };
        let mut rest = bytes;
        while !rest.is_empty() {
            match std::str::from_utf8(rest) {
                Ok(text) => {
                    value.utf8.push_str(text);
                    break;
                }
                Err(error) => {
                    let good = error.valid_up_to();
                    value
                        .utf8
                        .push_str(std::str::from_utf8(&rest[..good]).unwrap());
                    value.raw.insert(value.utf8.len());
                    value.utf8.push(char::from(rest[good]));
                    rest = &rest[good + 1..];
                }
            }
        }
        value
    }
    /// [`ByteText::from_bytes`], reusing the buffer when it is UTF-8.
    pub fn from_byte_vec(bytes: Vec<u8>) -> Self {
        match String::from_utf8(bytes) {
            Ok(utf8) => utf8.into(),
            Err(error) => Self::from_bytes(error.as_bytes()),
        }
    }
    /// Construct internal UTF-8 text with explicitly marked raw bytes.
    pub fn from_marked_utf8(utf8: String, offsets: Vec<usize>) -> Option<Self> {
        let mut raw = BTreeSet::new();
        for offset in offsets {
            let character = utf8.get(offset..)?.chars().next()?;
            if !('\u{80}'..='\u{ff}').contains(&character) || !raw.insert(offset) {
                return None;
            }
        }
        Some(Self { utf8, raw })
    }

    /// Byte offsets of the raw-byte markers in the internal UTF-8 string.
    pub fn raw_offsets(&self) -> impl ExactSizeIterator<Item = usize> + '_ {
        self.raw.iter().copied()
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        if self.raw.is_empty() {
            return self.utf8.as_bytes().to_vec();
        }
        let mut bytes = Vec::new();
        for (at, c) in self.utf8.char_indices() {
            if self.raw.contains(&at) {
                bytes.push(u8::try_from(c as u32).unwrap());
            } else {
                let mut encoded = [0; 4];
                bytes.extend_from_slice(c.encode_utf8(&mut encoded).as_bytes());
            }
        }
        bytes
    }
    pub fn slice(&self, range: Range<usize>) -> Self {
        Self {
            utf8: self.utf8[range.clone()].into(),
            raw: self
                .raw
                .range(range.clone())
                .map(|byte| byte - range.start)
                .collect(),
        }
    }
    pub fn push_text(&mut self, text: &Self) {
        let offset = self.utf8.len();
        self.utf8.push_str(&text.utf8);
        self.raw.extend(text.raw.iter().map(|at| at + offset));
    }
    pub fn repeat(&self, count: usize) -> Self {
        if self.raw.is_empty() {
            return self.utf8.repeat(count).into();
        }
        let mut value = Self::from_bytes(&[]);
        for _ in 0..count {
            value.push_text(self);
        }
        value
    }
    pub fn native_offset(&self, internal: usize) -> usize {
        assert!(self.utf8.is_char_boundary(internal));
        internal - self.raw.range(..internal).count()
    }
}

impl ByteText {
    pub fn as_str(&self) -> &str {
        &self.utf8
    }
    /// 観測用の本文。構造上のLFと行内NULを区別し、元の値は変更しない。
    pub fn buffer_text(&self) -> Cow<'_, str> {
        if self.raw.is_empty() {
            return Cow::Borrowed(&self.utf8);
        }
        let mut decoded = String::with_capacity(self.utf8.len());
        let mut at = 0;
        while at < self.utf8.len() {
            if let Some((value, length)) = raw_utf8_at(at, |byte| self.raw_byte_at(byte))
                && let Some(c) = char::from_u32(value)
            {
                decoded.push(if c == '\n' { '\0' } else { c });
                at += length;
            } else {
                let c = self.utf8[at..].chars().next().unwrap();
                decoded.push(c);
                at += c.len_utf8();
            }
        }
        Cow::Owned(decoded)
    }
    pub fn len(&self) -> usize {
        self.utf8.len()
    }
    pub fn is_empty(&self) -> bool {
        self.utf8.is_empty()
    }
}
impl AsRef<str> for ByteText {
    fn as_ref(&self) -> &str {
        &self.utf8
    }
}
impl From<String> for ByteText {
    fn from(utf8: String) -> Self {
        Self {
            utf8,
            raw: BTreeSet::new(),
        }
    }
}
impl From<Box<str>> for ByteText {
    fn from(text: Box<str>) -> Self {
        text.into_string().into()
    }
}
impl From<&str> for ByteText {
    fn from(text: &str) -> Self {
        text.to_owned().into()
    }
}

impl ByteText {
    pub fn replace_range(&mut self, range: Range<usize>, text: &Self) {
        let mut raw: BTreeSet<_> = self.raw.range(..range.start).copied().collect();
        raw.extend(text.raw.iter().map(|at| range.start + at));
        raw.extend(
            self.raw
                .range(range.end..)
                .map(|at| range.start + text.len() + (at - range.end)),
        );
        self.utf8.replace_range(range, text.as_str());
        self.raw = raw;
    }
    pub fn insert_text(&mut self, at: usize, text: &Self) {
        self.replace_range(at..at, text);
    }
    pub fn insert(&mut self, at: usize, character: char) {
        self.insert_text(at, &Self::from(character.to_string()));
    }
    pub fn insert_str(&mut self, at: usize, text: &str) {
        self.insert_text(at, &Self::from(text));
    }
    pub fn truncate(&mut self, at: usize) {
        self.utf8.truncate(at);
        self.raw.retain(|at| *at < self.utf8.len());
    }
    pub fn push(&mut self, c: char) {
        self.utf8.push(c);
    }
    pub fn pop(&mut self) -> Option<char> {
        let c = self.utf8.pop()?;
        self.raw.remove(&self.utf8.len());
        Some(c)
    }
    pub fn push_bytes(&mut self, bytes: &[u8]) {
        self.push_text(&Self::from_bytes(bytes));
    }
    /// 完全な原UTF8列の値と格納byte長。原byteの由来がある列だけを読む。
    pub fn raw_utf8_at(&self, byte: usize) -> Option<(u32, usize)> {
        raw_utf8_at(byte, |at| self.raw_byte_at(at))
    }

    pub fn raw_codepoint_at(&self, at: usize) -> Option<(crate::NativeCodepoint, usize)> {
        if let Some((value, len)) = self.raw_utf8_at(at) {
            Some((
                crate::NativeCodepoint::from_raw(value, (len / 2) as u8),
                len,
            ))
        } else {
            let value = self.raw_byte_at(at)?;
            Some((crate::NativeCodepoint::from_raw(u32::from(value), 1), 2))
        }
    }
    pub fn raw_byte_at(&self, byte: usize) -> Option<u8> {
        self.raw
            .contains(&byte)
            .then(|| self.utf8[byte..].chars().next().unwrap() as u8)
    }
    pub fn contains(&self, c: char) -> bool {
        self.utf8.contains(c)
    }
    pub fn starts_with(&self, c: char) -> bool {
        self.utf8.starts_with(c)
    }
    pub fn ends_with(&self, c: char) -> bool {
        self.utf8.ends_with(c)
    }
    pub fn split(&self, separator: char) -> impl Iterator<Item = Self> + '_ {
        self.split_ranges(separator)
            .map(move |range| self.slice(range))
    }
    /// Byte ranges of the pieces `split` yields, without copying them.
    pub fn split_ranges(&self, separator: char) -> impl Iterator<Item = Range<usize>> + '_ {
        let mut next = Some(0);
        std::iter::from_fn(move || {
            let start = next?;
            let end = self.utf8[start..]
                .find(separator)
                .map(|n| start + n)
                .unwrap_or(self.len());
            next = if end == self.len() {
                None
            } else {
                Some(end + separator.len_utf8())
            };
            Some(start..end)
        })
    }
    /// The number of pieces `split` yields, without copying them.
    pub fn split_count(&self, separator: char) -> usize {
        // Raw bytes are stored as U+0080..=U+00FF, so they never match an
        // ASCII separator; counting its bytes equals counting the pieces.
        if let Ok(byte) = u8::try_from(separator)
            && byte.is_ascii()
        {
            // Count per chunk in a u8 so the comparison loop vectorizes.
            let count: usize = self
                .utf8
                .as_bytes()
                .chunks(255)
                .map(|chunk| {
                    usize::from(
                        chunk
                            .iter()
                            .fold(0u8, |count, &b| count + u8::from(b == byte)),
                    )
                })
                .sum();
            return count + 1;
        }
        self.split_ranges(separator).count()
    }
    pub fn strip_suffix(&self, c: char) -> Option<Self> {
        self.utf8
            .strip_suffix(c)
            .map(|text| self.slice(0..text.len()))
    }
    pub fn replace(&self, from: char, to: &str) -> Self {
        if self.raw.is_empty() {
            return self.utf8.replace(from, to).into();
        }
        let mut result = Self::from("");
        for (n, part) in self.split(from).enumerate() {
            if n > 0 {
                result.push_text(&Self::from(to));
            }
            result.push_text(&part);
        }
        result
    }
}

impl ByteText {
    pub fn has_raw_bytes(&self) -> bool {
        !self.raw.is_empty()
    }
    pub fn into_bytes(self) -> Vec<u8> {
        if self.raw.is_empty() {
            self.utf8.into_bytes()
        } else {
            self.to_bytes()
        }
    }
}

impl From<&ByteText> for ByteText {
    fn from(text: &ByteText) -> Self {
        text.clone()
    }
}
impl From<&String> for ByteText {
    fn from(text: &String) -> Self {
        text.as_str().into()
    }
}

/// 完全なNative UTF8形を原byteの位置だけから読む。長さは格納表現のbyte数。
pub(super) fn raw_utf8_at(
    at: usize,
    mut raw_byte: impl FnMut(usize) -> Option<u8>,
) -> Option<(u32, usize)> {
    let first = raw_byte(at)?;
    let width = match first {
        0xc0..=0xdf => 2,
        0xe0..=0xef => 3,
        0xf0..=0xf7 => 4,
        0xf8..=0xfb => 5,
        0xfc..=0xfd => 6,
        _ => return None,
    };
    let mut value = u32::from(first & (0x7f >> width));
    for n in 1..width {
        let next = raw_byte(at + 2 * n)?;
        if !(0x80..=0xbf).contains(&next) {
            return None;
        }
        value = (value << 6) | u32::from(next & 63);
    }
    Some((value, 2 * width))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The original per-character scan, kept as the reference behavior.
    fn reference_c1_controls(text: &ByteText) -> BTreeSet<usize> {
        text.utf8
            .char_indices()
            .filter_map(|(at, c)| {
                (('\u{80}'..='\u{9f}').contains(&c) && !text.raw.contains(&at)).then_some(at)
            })
            .collect()
    }

    fn samples() -> Vec<ByteText> {
        let mut long = "x".repeat(63);
        long.push('\u{85}');
        long.push_str(&"あ".repeat(30));
        long.push('\u{9f}');
        long.push('\u{a0}');
        long.push('\u{7f}');
        long.push('\u{80}');
        let mut values = vec![
            ByteText::from(""),
            ByteText::from("\n"),
            ByteText::from("a\nb\n"),
            ByteText::from("日本語\n\u{80}\u{9f}\u{a0}\u{c2}\n😀"),
            ByteText::from(long),
            ByteText::from_bytes(b"\xc2\x80\x80\xc2\n\xff\x9f\xc2"),
            ByteText::from_bytes(b"\xc2\n\x85"),
        ];
        // Place a C1 control on each side of every chunk boundary.
        for at in 60..70 {
            let mut text = "a".repeat(at);
            text.push('\u{81}');
            text.push_str("b\nc");
            values.push(ByteText::from(text));
        }
        values
    }

    #[test]
    fn c1_controls_match_the_character_scan() {
        for text in samples() {
            assert_eq!(text.c1_controls(), reference_c1_controls(&text), "{text:?}");
        }
    }

    #[test]
    fn split_count_and_ranges_match_split() {
        for text in samples() {
            for separator in ['\n', 'a', '\u{80}', 'あ', '\u{c2}'] {
                let pieces: Vec<_> = text.split(separator).collect();
                assert_eq!(text.split_count(separator), pieces.len(), "{text:?}");
                let sliced: Vec<_> = text
                    .split_ranges(separator)
                    .map(|range| text.slice(range))
                    .collect();
                assert_eq!(sliced, pieces, "{text:?}");
            }
        }
    }
}
