use crate::Buffer;
use ropey::{Rope, RopeSlice};
use std::{
    borrow::Cow,
    collections::{BTreeMap, BTreeSet},
    sync::OnceLock,
};
use unicode_segmentation::{GraphemeCursor, GraphemeIncomplete};
mod native;

/// LFを含まない借用行。ropeyの型と可変アクセスは外へ公開しない。
#[derive(Clone, Copy)]
pub struct Line<'a> {
    slice: RopeSlice<'a>,
    raw: &'a std::collections::BTreeSet<usize>,
    start: usize,
    mapped: Option<&'a BoundaryLine>,
}

/// 文字境界用の投影。元ropeと位置集合は保存・検索へそのまま渡す。
pub(super) struct BoundaryLine {
    text: Rope,
    source: Vec<std::ops::Range<usize>>,
    logical: Vec<std::ops::Range<usize>>,
}
impl BoundaryLine {
    fn new(slice: RopeSlice<'_>, aliases: &[(usize, Option<u32>, usize)]) -> Self {
        let mut text = Rope::from(slice);
        let mut source = Vec::with_capacity(aliases.len());
        let mut logical = Vec::with_capacity(aliases.len());
        let projected_character = |value: Option<u32>| match value {
            None => '\u{1}',
            Some(value) => char::from_u32(value)
                .filter(|c| !c.is_control())
                .unwrap_or('A'),
        };
        let mut removed = 0;
        for &(byte, value, length) in aliases {
            // Native attaches composing marks even to controls and non-scalars.
            let c = projected_character(value);
            let at = byte - removed;
            source.push(byte..byte + length);
            logical.push(at..at + c.len_utf8());
            removed += length - c.len_utf8();
        }
        for (&(byte, value, length), projected) in aliases.iter().zip(&logical).rev() {
            let character = text.byte_to_char(byte);
            let end = text.byte_to_char(byte + length);
            text.remove(character..end);
            let c = projected_character(value);
            debug_assert_eq!(c.len_utf8(), projected.len());
            text.insert(character, c.encode_utf8(&mut [0; 4]));
        }
        Self {
            text,
            source,
            logical,
        }
    }
    fn logical_offset(&self, source: usize) -> usize {
        let before = self.source.partition_point(|range| range.start < source);
        if before == 0 {
            return source;
        }
        let previous = before - 1;
        if source < self.source[previous].end {
            self.logical[previous].start
        } else {
            source - self.source[previous].end + self.logical[previous].end
        }
    }
    fn source_offset(&self, logical: usize) -> usize {
        let before = self.logical.partition_point(|range| range.start < logical);
        if before == 0 {
            return logical;
        }
        let previous = before - 1;
        if logical < self.logical[previous].end {
            self.source[previous].start
        } else {
            logical - self.logical[previous].end + self.source[previous].end
        }
    }
    fn line(&self) -> Line<'_> {
        static EMPTY: OnceLock<BTreeSet<usize>> = OnceLock::new();
        Line {
            slice: self.text.slice(..),
            raw: EMPTY.get_or_init(BTreeSet::new),
            start: 0,
            mapped: None,
        }
    }
}

impl Buffer {
    fn unmapped_line(&self, index: usize) -> Option<Line<'_>> {
        if index >= self.rope.len_lines() {
            return None;
        }
        // The same range as `get_line` without its LF (the only line break
        // ropey is built to recognize), located with one chunk lookup as in
        // `Rope::line_to_byte` and sliced once.
        let (chunk, chunk_start, _, chunk_line) = self.rope.chunk_at_line_break(index);
        let offset = ropey::str_utils::line_to_byte_idx(chunk, index - chunk_line);
        let start = chunk_start + offset;
        let rest = &chunk[offset..];
        let length = ropey::str_utils::line_to_byte_idx(rest, 1);
        let end = if rest[..length].ends_with('\n') {
            start + length - 1
        } else {
            // The line continues past this chunk.
            let end = self.rope.line_to_byte(index + 1);
            end - usize::from(end > start && self.rope.byte(end - 1) == b'\n')
        };
        Some(Line {
            slice: self.rope.byte_slice(start..end),
            raw: &self.raw,
            start,
            mapped: None,
        })
    }
    /// A line's content without its LF, located once; the same text as
    /// `byte_text` over the line's byte range.
    pub fn line_text(&self, index: usize) -> Option<crate::ByteText> {
        let line = self.unmapped_line(index)?;
        let end = line.start + line.slice.len_bytes();
        Some(crate::ByteText {
            utf8: line.slice.to_string(),
            raw: self
                .raw
                .range(line.start..end)
                .map(|at| at - line.start)
                .collect(),
        })
    }
    pub fn line_content(&self, index: usize) -> Option<Line<'_>> {
        let mut line = self.unmapped_line(index)?;
        if !self.raw.is_empty() || !self.c1_controls.is_empty() {
            let views = self.line_views.get_or_init(|| {
                let mut aliases: BTreeMap<usize, Vec<(usize, Option<u32>, usize)>> =
                    BTreeMap::new();
                let mut covered_until = 0;
                for &byte in self.raw.iter() {
                    if byte < covered_until {
                        continue;
                    }
                    let row = self.rope.byte_to_line(byte);
                    let source = self.unmapped_line(row).unwrap();
                    let at = byte - source.start;
                    if let Some((value, length)) = source.raw_utf8_at(at) {
                        aliases
                            .entry(row)
                            .or_default()
                            .push((at, Some(value), length));
                        covered_until = byte + length;
                    } else {
                        aliases.entry(row).or_default().push((at, None, 2));
                    }
                }
                for &at in self.c1_controls.iter() {
                    let row = self.rope.byte_to_line(at);
                    let c = self.rope.char(self.rope.byte_to_char(at));
                    aliases.entry(row).or_default().push((
                        at - self.rope.line_to_byte(row),
                        Some(c as u32),
                        c.len_utf8(),
                    ));
                }
                for entries in aliases.values_mut() {
                    entries.sort_unstable();
                }
                aliases
                    .into_iter()
                    .map(|(row, aliases)| {
                        let source = self.unmapped_line(row).unwrap();
                        (row, BoundaryLine::new(source.slice, &aliases))
                    })
                    .collect()
            });
            line.mapped = views.get(&index);
        }
        Some(line)
    }
}

impl<'a> Line<'a> {
    /// Whether any byte of the buffer is kept as an undecodable raw byte.
    /// Without raw bytes, every native byte equals the stored UTF-8 byte.
    #[inline]
    pub fn has_raw_bytes(self) -> bool {
        !self.raw.is_empty()
    }
    // The raw-byte accessors are called for every grapheme by width and
    // rendering code in other crates; keep the common no-raw-bytes check
    // inlinable and the lookup out of line.
    #[inline]
    pub fn raw_byte_at(self, byte: usize) -> Option<u8> {
        if self.raw.is_empty() {
            return None;
        }
        self.raw_byte_lookup(byte)
    }
    fn raw_byte_lookup(self, byte: usize) -> Option<u8> {
        self.raw
            .contains(&(self.start + byte))
            .then(|| self.slice.byte_slice(byte..).chars().next().unwrap() as u8)
    }
    #[inline]
    pub fn len_bytes(self) -> usize {
        self.slice.len_bytes()
    }
    #[inline]
    pub fn is_empty(self) -> bool {
        self.len_bytes() == 0
    }
    pub fn chunks(self) -> impl Iterator<Item = &'a str> {
        self.slice.chunks()
    }
    pub fn chars(self) -> impl Iterator<Item = char> + 'a {
        self.char_indices().map(|(_, c)| c)
    }
    pub fn char_indices(self) -> impl Iterator<Item = (usize, char)> + 'a {
        let mut chars = self.slice.chars();
        let mut offset = 0;
        std::iter::from_fn(move || {
            let c = chars.next()?;
            let byte = offset;
            offset += c.len_utf8();
            let c = if let Some((value, length)) = self.raw_utf8_at(byte) {
                for _ in 1..length / 2 {
                    chars.next().unwrap();
                }
                offset = byte + length;
                char::from_u32(value).unwrap_or('\u{fffd}')
            } else {
                c
            };
            Some((byte, c))
        })
    }
    /// 完全な原UTF8列の文字値（非スカラーも含む）と格納byte長。
    #[inline]
    pub fn raw_utf8_at(self, byte: usize) -> Option<(u32, usize)> {
        // Every raw UTF-8 form starts with a raw byte.
        if self.raw.is_empty() {
            return None;
        }
        self.raw_utf8_lookup(byte)
    }
    fn raw_utf8_lookup(self, byte: usize) -> Option<(u32, usize)> {
        crate::byte_text::raw_utf8_at(byte, |at| {
            (at < self.len_bytes())
                .then(|| self.raw_byte_at(at))
                .flatten()
        })
    }
    /// 元の2byteが、位置集合では4byteの代理文字として保持されている場合。
    pub fn overlong_ascii_at(self, byte: usize) -> Option<u8> {
        let first = self.raw_byte_at(byte)?;
        if !matches!(first, 0xc0 | 0xc1) {
            return None;
        }
        let second = self.raw_byte_at(byte + 2)?;
        (0x80..=0xbf)
            .contains(&second)
            .then_some(((first & 1) << 6) | (second & 0x3f))
    }
    /// 文字値の投影。元のbyte範囲は入力の書記素が保持する。
    #[inline]
    pub fn decoded_grapheme<'text>(self, byte: usize, text: Cow<'text, str>) -> Cow<'text, str> {
        if self.raw.is_empty() {
            return text;
        }
        self.decode_raw_grapheme(byte, text)
    }
    fn decode_raw_grapheme<'text>(self, byte: usize, text: Cow<'text, str>) -> Cow<'text, str> {
        let end = byte + text.len();
        if self
            .raw
            .range(self.start + byte..self.start + end)
            .next()
            .is_none()
        {
            return text;
        }
        let mut output = String::with_capacity(text.len());
        let mut at = 0;
        while at < text.len() {
            if let Some((value, length)) = self.raw_utf8_at(byte + at) {
                output.push(char::from_u32(value).unwrap_or('\u{fffd}'));
                at += length;
            } else {
                let c = text[at..].chars().next().unwrap();
                output.push(c);
                at += c.len_utf8();
            }
        }
        Cow::Owned(output)
    }

    pub fn is_char_boundary(self, byte: usize) -> bool {
        // Ropey never splits a character across chunks, so the chunk holding
        // `byte` decides; this avoids building an empty slice to find out.
        self.slice
            .try_chunk_at_byte(byte)
            .is_ok_and(|(chunk, start, ..)| chunk.is_char_boundary(byte - start))
    }
    fn resolve<T>(
        self,
        cursor: &mut GraphemeCursor,
        chunk: &mut &'a str,
        start: &mut usize,
        mut operation: impl FnMut(&mut GraphemeCursor, &str, usize) -> Result<T, GraphemeIncomplete>,
    ) -> T {
        loop {
            match operation(cursor, chunk, *start) {
                Ok(result) => return result,
                Err(GraphemeIncomplete::PreContext(end)) => {
                    let (context, begin, ..) = self.slice.chunk_at_byte(end - 1);
                    cursor.provide_context(&context[..end - begin], begin);
                }
                Err(GraphemeIncomplete::NextChunk) => {
                    let (next, begin, ..) = self.slice.chunk_at_byte(*start + chunk.len());
                    *chunk = next;
                    *start = begin;
                }
                Err(GraphemeIncomplete::PrevChunk) => {
                    let (previous, begin, ..) = self.slice.chunk_at_byte(*start - 1);
                    *chunk = previous;
                    *start = begin;
                }
                Err(GraphemeIncomplete::InvalidOffset) => unreachable!("consistent rope chunks"),
            }
        }
    }
    pub fn is_grapheme_boundary(self, byte: usize) -> bool {
        if !self.is_char_boundary(byte) {
            return false;
        }
        if let Some(mapped) = self.mapped {
            let logical = mapped.logical_offset(byte);
            return mapped.source_offset(logical) == byte
                && mapped.line().is_grapheme_boundary(logical);
        }
        let (mut chunk, mut start, ..) = self.slice.chunk_at_byte(byte);
        let mut cursor = GraphemeCursor::new(byte, self.len_bytes(), true);
        self.resolve(
            &mut cursor,
            &mut chunk,
            &mut start,
            GraphemeCursor::is_boundary,
        )
    }
    pub fn previous_boundary(self, byte: usize) -> Option<usize> {
        if !self.is_char_boundary(byte) {
            return None;
        }
        if let Some(mapped) = self.mapped {
            let logical = mapped.logical_offset(byte);
            return if mapped.source_offset(logical) != byte {
                Some(mapped.source_offset(mapped.line().floor_boundary(logical)))
            } else {
                mapped
                    .line()
                    .previous_boundary(logical)
                    .map(|at| mapped.source_offset(at))
            };
        }
        let (mut chunk, mut start, ..) = self.slice.chunk_at_byte(byte.saturating_sub(1));
        let mut cursor = GraphemeCursor::new(byte, self.len_bytes(), true);
        self.resolve(
            &mut cursor,
            &mut chunk,
            &mut start,
            GraphemeCursor::prev_boundary,
        )
    }
    pub fn next_boundary(self, byte: usize) -> Option<usize> {
        if !self.is_char_boundary(byte) {
            return None;
        }
        if let Some(mapped) = self.mapped {
            return mapped
                .line()
                .next_boundary(mapped.logical_offset(byte))
                .map(|at| mapped.source_offset(at));
        }
        let (mut chunk, mut start, ..) = self.slice.chunk_at_byte(byte);
        let mut cursor = GraphemeCursor::new(byte, self.len_bytes(), true);
        self.resolve(
            &mut cursor,
            &mut chunk,
            &mut start,
            GraphemeCursor::next_boundary,
        )
    }
    pub fn floor_boundary(self, byte: usize) -> usize {
        let byte = byte.min(self.len_bytes());
        let byte = self.slice.char_to_byte(self.slice.byte_to_char(byte));
        if self.is_grapheme_boundary(byte) {
            byte
        } else {
            self.previous_boundary(byte).unwrap_or(0)
        }
    }
    pub fn graphemes(self) -> Graphemes<'a> {
        self.graphemes_from(0).expect("line start")
    }
    pub fn graphemes_from(self, byte: usize) -> Option<Graphemes<'a>> {
        if !self.is_grapheme_boundary(byte) {
            return None;
        }
        let source = self;
        let (line, byte) = self.mapped.map_or((self, byte), |mapped| {
            (mapped.line(), mapped.logical_offset(byte))
        });
        let (chunk, start, ..) = line.slice.chunk_at_byte(byte);
        Some(Graphemes {
            source,
            line,
            cursor: GraphemeCursor::new(byte, line.len_bytes(), true),
            chunk,
            start,
        })
    }
}

pub struct Graphemes<'a> {
    source: Line<'a>,
    line: Line<'a>,
    cursor: GraphemeCursor,
    chunk: &'a str,
    start: usize,
}
impl Graphemes<'_> {
    /// UAX #29 always breaks between two ASCII characters except CR LF, so an
    /// ASCII character followed by ASCII in the same chunk is a whole grapheme.
    #[inline]
    fn ascii_step(&mut self, from: usize) -> Option<usize> {
        let at = from.checked_sub(self.start)?;
        let [first, second] = *self.chunk.as_bytes().get(at..at + 2)? else {
            return None;
        };
        if !first.is_ascii() || !second.is_ascii() || (first == b'\r' && second == b'\n') {
            return None;
        }
        self.cursor.set_cursor(from + 1);
        Some(from + 1)
    }
}
impl<'a> Iterator for Graphemes<'a> {
    type Item = (usize, Cow<'a, str>);
    fn next(&mut self) -> Option<Self::Item> {
        let from = self.cursor.cur_cursor();
        let to = if let Some(to) = self.ascii_step(from) {
            to
        } else {
            self.line.resolve(
                &mut self.cursor,
                &mut self.chunk,
                &mut self.start,
                GraphemeCursor::next_boundary,
            )?
        };
        if let Some(mapped) = self.source.mapped {
            let from = mapped.source_offset(from);
            let to = mapped.source_offset(to);
            return Some((from, Cow::from(self.source.slice.byte_slice(from..to))));
        }
        let text = if from >= self.start && to <= self.start + self.chunk.len() {
            Cow::Borrowed(&self.chunk[from - self.start..to - self.start])
        } else {
            Cow::from(self.line.slice.byte_slice(from..to))
        };
        Some((from, text))
    }
}

#[cfg(test)]
mod unmapped_line_tests {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn lines_match_the_rope_lines_without_their_lf(
            pieces in proptest::collection::vec(
                prop_oneof![
                    Just("\n"), Just("a"), Just("é"), Just("日"), Just("\r"), Just("\0"),
                    Just("😀"), Just("\r\n"), Just("\u{2028}"), Just("\u{85}"),
                ],
                0..200,
            ),
            // Repeat to span several rope chunks.
            copies in 1usize..12,
        ) {
            let text: String = pieces.concat().repeat(copies);
            let buffer = Buffer::new(text);
            for index in 0..buffer.rope.len_lines() + 2 {
                let expected = buffer.rope.get_line(index).map(|line| {
                    let text = line.to_string();
                    let text = text.strip_suffix('\n').unwrap_or(&text).to_owned();
                    (text, buffer.rope.line_to_byte(index))
                });
                let actual = buffer
                    .unmapped_line(index)
                    .map(|line| (line.slice.to_string(), line.start));
                prop_assert_eq!(actual, expected);
            }
        }

        #[test]
        fn char_boundaries_match_empty_slices(
            pieces in proptest::collection::vec(
                prop_oneof![Just("a"), Just("é"), Just("日"), Just("😀"), Just("\n")],
                0..300,
            ),
            copies in 1usize..8,
            line in 0usize..4,
        ) {
            let buffer = Buffer::new(pieces.concat().repeat(copies));
            let Some(text) = buffer.unmapped_line(line) else {
                return Ok(());
            };
            for byte in 0..text.len_bytes() + 3 {
                prop_assert_eq!(
                    text.is_char_boundary(byte),
                    text.slice.get_byte_slice(byte..byte).is_some(),
                    "byte {}", byte
                );
            }
        }
    }
}
