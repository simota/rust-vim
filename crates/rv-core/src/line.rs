use crate::Buffer;
use ropey::RopeSlice;
use std::borrow::Cow;
use unicode_segmentation::{GraphemeCursor, GraphemeIncomplete};

/// LFを含まない借用行。ropeyの型と可変アクセスは外へ公開しない。
#[derive(Clone, Copy)]
pub struct Line<'a> {
    slice: RopeSlice<'a>,
    raw: &'a std::collections::BTreeSet<usize>,
    start: usize,
}

impl Buffer {
    pub fn line_content(&self, index: usize) -> Option<Line<'_>> {
        let slice = self.rope.get_line(index)?;
        let length = slice.len_bytes()
            - usize::from(slice.get_char(slice.len_chars().saturating_sub(1)) == Some('\n'));
        Some(Line {
            slice: slice.byte_slice(..length),
            raw: &self.raw,
            start: self.rope.line_to_byte(index),
        })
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
        self.slice.chars()
    }
    pub fn char_indices(self) -> impl Iterator<Item = (usize, char)> + 'a {
        self.chars().scan(0, |offset, c| {
            let byte = *offset;
            *offset += c.len_utf8();
            Some((byte, c))
        })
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
        let (chunk, start, ..) = self.slice.chunk_at_byte(byte);
        Some(Graphemes {
            line: self,
            cursor: GraphemeCursor::new(byte, self.len_bytes(), true),
            chunk,
            start,
        })
    }
}

pub struct Graphemes<'a> {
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
        let text = if from >= self.start && to <= self.start + self.chunk.len() {
            Cow::Borrowed(&self.chunk[from - self.start..to - self.start])
        } else {
            Cow::from(self.line.slice.byte_slice(from..to))
        };
        Some((from, text))
    }
}
