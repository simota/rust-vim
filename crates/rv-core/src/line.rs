use crate::Buffer;
use ropey::{Rope, RopeSlice};
use std::{
    borrow::Cow,
    collections::{BTreeMap, BTreeSet},
    sync::OnceLock,
};
use unicode_segmentation::{GraphemeCursor, GraphemeIncomplete};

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
    source: Vec<usize>,
    logical: Vec<usize>,
}
impl BoundaryLine {
    fn new(slice: RopeSlice<'_>, aliases: &[(usize, u8)]) -> Self {
        let mut text = Rope::from(slice);
        for &(byte, value) in aliases.iter().rev() {
            let character = text.byte_to_char(byte);
            text.remove(character..character + 2);
            // Native attaches composing marks even to overlong controls.
            let boundary_value = if value.is_ascii_control() {
                b'A'
            } else {
                value
            };
            text.insert(
                character,
                char::from(boundary_value).encode_utf8(&mut [0; 4]),
            );
        }
        Self {
            text,
            source: aliases.iter().map(|&(byte, _)| byte).collect(),
            logical: aliases
                .iter()
                .enumerate()
                .map(|(n, &(byte, _))| byte - 3 * n)
                .collect(),
        }
    }
    fn logical_offset(&self, source: usize) -> usize {
        let before = self.source.partition_point(|&byte| byte < source);
        if before > 0 && source < self.source[before - 1] + 4 {
            self.logical[before - 1]
        } else {
            source - 3 * before
        }
    }
    fn source_offset(&self, logical: usize) -> usize {
        logical + 3 * self.logical.partition_point(|&byte| byte < logical)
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
        let slice = self.rope.get_line(index)?;
        let length = slice.len_bytes()
            - usize::from(slice.get_char(slice.len_chars().saturating_sub(1)) == Some('\n'));
        Some(Line {
            slice: slice.byte_slice(..length),
            raw: &self.raw,
            start: self.rope.line_to_byte(index),
            mapped: None,
        })
    }
    pub fn line_content(&self, index: usize) -> Option<Line<'_>> {
        let mut line = self.unmapped_line(index)?;
        if !self.raw.is_empty() {
            let views = self.line_views.get_or_init(|| {
                let mut aliases: BTreeMap<usize, Vec<(usize, u8)>> = BTreeMap::new();
                for &byte in self.raw.iter() {
                    let first = self.rope.char(self.rope.byte_to_char(byte));
                    if !matches!(first, 'À' | 'Á') {
                        continue;
                    }
                    let row = self.rope.byte_to_line(byte);
                    let source = self.unmapped_line(row).unwrap();
                    let at = byte - source.start;
                    if let Some(value) = source.overlong_ascii_at(at) {
                        aliases.entry(row).or_default().push((at, value));
                    }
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
    pub fn raw_byte_at(self, byte: usize) -> Option<u8> {
        self.raw
            .contains(&(self.start + byte))
            .then(|| self.slice.byte_slice(byte..).chars().next().unwrap() as u8)
    }
    pub fn len_bytes(self) -> usize {
        self.slice.len_bytes()
    }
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
            let c = if let Some(value) = self.overlong_ascii_at(byte) {
                offset += chars.next().unwrap().len_utf8();
                char::from(value)
            } else {
                c
            };
            Some((byte, c))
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
    pub fn decoded_grapheme<'text>(self, byte: usize, text: Cow<'text, str>) -> Cow<'text, str> {
        if let Some(value) = self.overlong_ascii_at(byte) {
            Cow::Owned(format!("{}{}", char::from(value), &text[4..]))
        } else {
            text
        }
    }
    pub fn is_char_boundary(self, byte: usize) -> bool {
        self.slice.get_byte_slice(byte..byte).is_some()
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
impl<'a> Iterator for Graphemes<'a> {
    type Item = (usize, Cow<'a, str>);
    fn next(&mut self) -> Option<Self::Item> {
        let from = self.cursor.cur_cursor();
        let to = self.line.resolve(
            &mut self.cursor,
            &mut self.chunk,
            &mut self.start,
            GraphemeCursor::next_boundary,
        )?;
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
