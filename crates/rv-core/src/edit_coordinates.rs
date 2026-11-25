use crate::{Edit, Pos, Snapshot};
use std::ops::Range;

/// The two endpoints in the old text and the new endpoint in the edited text.
/// Coordinates use UTF-8 byte offsets and zero-based LF-delimited rows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditCoordinates {
    pub old: Range<usize>,
    pub new_end_byte: usize,
    pub start: Pos,
    pub old_end: Pos,
    pub new_end: Pos,
}

impl Snapshot {
    /// Convert sequential edits in their transaction coordinates.
    pub fn edit_coordinates(&self, edits: &[Edit]) -> Option<Vec<EditCoordinates>> {
        let mut rope = self.rope.clone();
        let mut coordinates = Vec::with_capacity(edits.len());
        for (index, edit) in edits.iter().enumerate() {
            let old = &edit.range;
            if old.start > old.end || old.end > rope.len_bytes() {
                return None;
            }
            let start_char = rope.byte_to_char(old.start);
            let end_char = rope.byte_to_char(old.end);
            if rope.char_to_byte(start_char) != old.start || rope.char_to_byte(end_char) != old.end
            {
                return None;
            }
            let position = |byte| {
                let line = rope.byte_to_line(byte);
                Pos {
                    line,
                    byte: byte - rope.line_to_byte(line),
                }
            };
            let start = position(old.start);
            let old_end = position(old.end);
            let text = edit.text.as_str();
            let new_end = match text.rsplit_once('\n') {
                Some((prefix, last)) => Pos {
                    line: start.line + 1 + prefix.bytes().filter(|&byte| byte == b'\n').count(),
                    byte: last.len(),
                },
                None => Pos {
                    line: start.line,
                    byte: start.byte + text.len(),
                },
            };
            coordinates.push(EditCoordinates {
                old: old.clone(),
                new_end_byte: old.start.checked_add(text.len())?,
                start,
                old_end,
                new_end,
            });
            if index + 1 < edits.len() {
                rope.remove(start_char..end_char);
                rope.insert(start_char, text);
            }
        }
        Some(coordinates)
    }
}
