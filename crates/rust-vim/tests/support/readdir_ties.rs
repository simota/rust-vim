//! Shared by tests whose fixtures record the directory order Vim saw.

/// Vim's `utf_ptr2char()`: lenient UTF-8 that accepts overlong forms and
/// returns the lead byte for anything it cannot decode.
fn vim_characters(bytes: &[u8]) -> Vec<u32> {
    let mut characters = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        let lead = bytes[at];
        let length = match lead {
            0xc0..=0xdf => 2,
            0xe0..=0xef => 3,
            0xf0..=0xf7 => 4,
            0xf8..=0xfb => 5,
            0xfc..=0xfd => 6,
            _ => 1,
        };
        let tail = bytes.get(at + 1..at + length);
        match tail.filter(|tail| tail.iter().all(|byte| byte & 0xc0 == 0x80)) {
            Some(tail) if length > 1 => {
                let mask = 0x7f >> length;
                let value = tail.iter().fold(u32::from(lead & mask), |value, byte| {
                    (value << 6) | u32::from(byte & 0x3f)
                });
                characters.push(value);
                at += length;
            }
            _ => {
                characters.push(u32::from(lead));
                at += 1;
            }
        }
    }
    characters
}

/// Vim sorts completions with `pathcmp()`, which compares decoded characters,
/// so names such as `bad\xff` and `bad\xc3\xbf` compare equal and keep the
/// directory read order. That order depends on the filesystem that created
/// the fixture, so only the order between different names is compared.
pub fn order_readdir_ties(mut names: Vec<Vec<u8>>) -> Vec<Vec<u8>> {
    let mut start = 0;
    while start < names.len() {
        let key = vim_characters(&names[start]);
        let end = start
            + names[start..]
                .iter()
                .take_while(|name| vim_characters(name) == key)
                .count();
        names[start..end].sort();
        start = end;
    }
    names
}
