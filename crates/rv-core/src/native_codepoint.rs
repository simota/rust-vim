#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NativeCodepoint(u32);

impl NativeCodepoint {
    pub const fn len_utf8(self) -> usize {
        match self.0 {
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
            Some(Self(value))
        } else {
            None
        }
    }

    pub const fn value(self) -> u32 {
        self.0
    }

    pub fn as_char(self) -> Option<char> {
        char::from_u32(self.0)
    }
}

impl From<char> for NativeCodepoint {
    fn from(value: char) -> Self {
        Self(value as u32)
    }
}
