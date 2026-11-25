#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NativeCodepoint {
    value: u32,
    width: u8,
}

impl NativeCodepoint {
    pub const fn len_utf8(self) -> usize {
        self.width as usize
    }

    const fn canonical_width(value: u32) -> u8 {
        match value {
            0..=0x7f => 1,
            0x80..=0x7ff => 2,
            0x800..=0xffff => 3,
            0x10000..=0x1fffff => 4,
            0x200000..=0x3ffffff => 5,
            _ => 6,
        }
    }
    pub const fn new(value: u32) -> Option<Self> {
        if value <= 0x7fff_ffff {
            Some(Self {
                value,
                width: Self::canonical_width(value),
            })
        } else {
            None
        }
    }

    /// A raw byte emitted for malformed UTF-8 instead of a Unicode scalar.
    pub const fn from_invalid_utf8_byte(byte: u8) -> Option<Self> {
        if byte >= 0x80 {
            Some(Self::from_raw(byte as u32, 1))
        } else {
            None
        }
    }

    pub(crate) const fn from_raw(value: u32, width: u8) -> Self {
        Self { value, width }
    }

    pub const fn has_noncanonical_encoding(self) -> bool {
        self.width != Self::canonical_width(self.value)
    }

    pub const fn value(self) -> u32 {
        self.value
    }

    pub fn as_char(self) -> Option<char> {
        char::from_u32(self.value)
    }
}

impl From<char> for NativeCodepoint {
    fn from(value: char) -> Self {
        Self {
            value: value as u32,
            width: value.len_utf8() as u8,
        }
    }
}
