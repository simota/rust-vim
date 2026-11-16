#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NativeCodepoint(u32);

impl NativeCodepoint {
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
