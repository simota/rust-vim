//! Pure Language Server Protocol state and conversion.

mod client;
mod completion;
mod symbols;
mod workspace;
pub use client::{Action, Client};

use lsp_types::{Position, PositionEncodingKind};
use rv_core::{Pos, Snapshot};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PositionEncoding {
    Utf8,
    Utf16,
}

impl PositionEncoding {
    pub fn supported() -> [PositionEncodingKind; 2] {
        [PositionEncodingKind::UTF8, PositionEncodingKind::UTF16]
    }

    pub fn from_server(kind: Option<&PositionEncodingKind>) -> Option<Self> {
        match kind {
            Some(kind) if *kind == PositionEncodingKind::UTF8 => Some(Self::Utf8),
            Some(kind) if *kind != PositionEncodingKind::UTF16 => None,
            _ => Some(Self::Utf16),
        }
    }

    pub fn encode(self, snapshot: &Snapshot, position: Pos) -> Option<Position> {
        let line = snapshot.line_byte_range(position.line)?;
        let end = line.start.checked_add(position.byte)?;
        if end > line.end || !is_boundary(snapshot, end) {
            return None;
        }
        let character = match self {
            Self::Utf8 => position.byte,
            Self::Utf16 => {
                let mut at = line.start;
                let mut units = 0;
                while at < end {
                    let (chunk, start) = snapshot.chunk_at_byte(at)?;
                    let limit = end.min(start + chunk.len());
                    units += chunk.get(at - start..limit - start)?.encode_utf16().count();
                    at = limit;
                }
                units
            }
        };
        Some(Position::new(
            position.line.try_into().ok()?,
            character.try_into().ok()?,
        ))
    }

    pub fn decode(self, snapshot: &Snapshot, position: Position) -> Option<Pos> {
        let row = position.line as usize;
        let line = snapshot.line_byte_range(row)?;
        let character = position.character as usize;
        let byte = match self {
            Self::Utf8 => {
                let byte = character.min(line.len());
                is_boundary(snapshot, line.start + byte).then_some(byte)?
            }
            Self::Utf16 => {
                let mut at = line.start;
                let mut units = 0;
                while at < line.end && units < character {
                    let (chunk, start) = snapshot.chunk_at_byte(at)?;
                    let limit = line.end.min(start + chunk.len());
                    for scalar in chunk.get(at - start..limit - start)?.chars() {
                        if units == character {
                            break;
                        }
                        units += scalar.len_utf16();
                        if units > character {
                            return None;
                        }
                        at += scalar.len_utf8();
                    }
                }
                at - line.start
            }
        };
        Some(Pos { line: row, byte })
    }
}

fn is_boundary(snapshot: &Snapshot, byte: usize) -> bool {
    snapshot
        .chunk_at_byte(byte)
        .is_some_and(|(chunk, start)| chunk.is_char_boundary(byte - start))
}

#[cfg(test)]
mod tests;
