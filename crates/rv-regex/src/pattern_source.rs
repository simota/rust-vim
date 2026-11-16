use rv_core::{ByteText, NativeCodepoint};

pub(super) struct PatternSource<'a> {
    pub text: &'a ByteText,
    bytes: Vec<u8>,
    original: Vec<usize>,
    stored: Vec<usize>,
}
impl<'a> PatternSource<'a> {
    pub fn new(text: &'a ByteText) -> Self {
        let bytes = text.to_bytes();
        let mut original = vec![0; text.len() + 1];
        let mut stored = vec![0; bytes.len() + 1];
        let mut native = 0;
        for (at, c) in text.as_str().char_indices() {
            let length = if text.raw_byte_at(at).is_some() {
                1
            } else {
                c.len_utf8()
            };
            for offset in 0..c.len_utf8() {
                original[at + offset] = native + offset.min(length - 1);
            }
            for offset in 0..length {
                stored[native + offset] = at + offset;
            }
            native += length;
            original[at + c.len_utf8()] = native;
            stored[native] = at + c.len_utf8();
        }
        Self {
            text,
            bytes,
            original,
            stored,
        }
    }
    pub fn original(&self, stored: usize) -> usize {
        self.original[stored]
    }
    pub fn stored(&self, original: usize) -> usize {
        self.stored[original]
    }
    pub fn unit(&self, at: usize) -> Option<(NativeCodepoint, usize)> {
        let first = *self.bytes.get(at)?;
        let length = match first {
            0xc0..=0xdf => 2,
            0xe0..=0xef => 3,
            0xf0..=0xf7 => 4,
            0xf8..=0xfb => 5,
            0xfc..=0xfd => 6,
            _ => 1,
        };
        let (value, length) = if length > 1
            && self
                .bytes
                .get(at..at + length)
                .is_some_and(|bytes| bytes[1..].iter().all(|b| b & 0xc0 == 0x80))
        {
            let value = self.bytes[at + 1..at + length]
                .iter()
                .fold(u32::from(first & (0xff >> (length + 1))), |value, byte| {
                    value << 6 | u32::from(byte & 0x3f)
                });
            (value, length)
        } else {
            (u32::from(first), 1)
        };
        Some((NativeCodepoint::new(value).expect("31-bit UTF8"), length))
    }
    pub fn composing_length(&self, at: usize) -> usize {
        let Some((mut previous, mut length)) = self.unit(at) else {
            return 0;
        };
        if length == 1 && self.bytes[at] >= 0x80 {
            return 1;
        }
        while let Some((next, width)) = self.unit(at + length) {
            if !next.as_char().is_some_and(|next| {
                previous.as_char().map_or_else(
                    || rv_core::is_composing(next),
                    |previous| crate::composition::joins(previous, next),
                )
            }) {
                break;
            }
            previous = next;
            length += width;
        }
        length
    }
}
