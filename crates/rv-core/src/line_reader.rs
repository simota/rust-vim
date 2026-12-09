//! Sequential access to a snapshot's lines.
//!
//! Looking a line up by number descends the rope for each line. Bulk commands
//! visit lines in ascending order, so a reader that keeps its place in the
//! chunk list reads each one with a scan for its line feed instead.

use crate::Snapshot;
use ropey::Rope;
use ropey::iter::Chunks;

/// Lines of a [`Snapshot`] in ascending order, from [`Snapshot::line_reader`].
pub struct LineReader<'a> {
    rope: &'a Rope,
    chunks: Chunks<'a>,
    chunk: &'a str,
    /// Byte offset of `chunk` in the text.
    chunk_start: usize,
    /// Byte offset where `line` starts.
    position: usize,
    line: usize,
    /// A line that continues past the end of its chunk.
    scratch: String,
}

/// Lines further ahead than this are found by number instead of by scanning.
const SCAN_AHEAD: usize = 32;

impl Snapshot {
    pub fn line_reader(&self) -> LineReader<'_> {
        LineReader::new(&self.rope)
    }
}

impl<'a> LineReader<'a> {
    pub(crate) fn new(rope: &'a Rope) -> Self {
        let (chunks, chunk_start, _, _) = rope.chunks_at_byte(0);
        let mut reader = LineReader {
            rope,
            chunks,
            chunk: "",
            chunk_start,
            position: 0,
            line: 0,
            scratch: String::new(),
        };
        reader.chunk = reader.chunks.next().unwrap_or("");
        reader
    }

    /// Line `index` and its start offset, with its LF when one follows.
    ///
    /// Panics unless `index` is after every line already read.
    pub fn line(&mut self, index: usize) -> Option<(usize, &str)> {
        assert!(
            index >= self.line,
            "lines are read in strictly ascending order"
        );
        if index >= self.rope.len_lines() {
            return None;
        }
        if index - self.line > SCAN_AHEAD {
            self.seek(index);
        }
        while self.line < index {
            self.read();
        }
        let start = self.position;
        Some((start, self.read().unwrap_or(self.scratch.as_str())))
    }

    fn seek(&mut self, index: usize) {
        let position = self.rope.line_to_byte(index);
        let (mut chunks, chunk_start, _, _) = self.rope.chunks_at_byte(position);
        self.chunk = chunks.next().unwrap_or("");
        self.chunks = chunks;
        self.chunk_start = chunk_start;
        self.position = position;
        self.line = index;
    }

    /// Move past the current line. Returns it when it lies in one chunk;
    /// otherwise it is assembled in `scratch` and `None` is returned.
    fn read(&mut self) -> Option<&'a str> {
        self.line += 1;
        let rest: &'a str = &self.chunk[self.position - self.chunk_start..];
        if let Some(found) = memchr::memchr(b'\n', rest.as_bytes()) {
            self.position += found + 1;
            if found + 1 == rest.len() {
                self.next_chunk();
            }
            return Some(&rest[..=found]);
        }
        self.scratch.clear();
        self.scratch.push_str(rest);
        self.position += rest.len();
        loop {
            self.next_chunk();
            if self.chunk.is_empty() {
                return None;
            }
            if let Some(found) = memchr::memchr(b'\n', self.chunk.as_bytes()) {
                self.scratch.push_str(&self.chunk[..=found]);
                self.position += found + 1;
                if found + 1 == self.chunk.len() {
                    self.next_chunk();
                }
                return None;
            }
            self.scratch.push_str(self.chunk);
            self.position += self.chunk.len();
        }
    }

    fn next_chunk(&mut self) {
        self.chunk_start += self.chunk.len();
        self.chunk = self.chunks.next().unwrap_or("");
    }
}

#[cfg(test)]
mod tests {
    use crate::{Buffer, ByteText};
    use proptest::prelude::*;

    proptest! {
        /// Every ascending sequence of line reads returns the same start and
        /// text as looking each line up by number.
        #[test]
        fn reads_equal_lookups(
            text in "[ab\n\u{e9}]{0,3000}",
            first in 0usize..80,
            steps in prop::collection::vec(1usize..80, 0..60),
        ) {
            let buffer = Buffer::with_empty_buffer(ByteText::from(text.as_str()), false);
            let snapshot = buffer.snapshot();
            let mut reader = snapshot.line_reader();
            let mut index = first;
            for step in std::iter::once(0).chain(steps) {
                index += step;
                let expected = (index < snapshot.line_count()).then(|| {
                    (
                        snapshot.line_byte_range(index).unwrap().start,
                        snapshot.line(index).unwrap(),
                    )
                });
                let actual = reader.line(index).map(|(start, line)| (start, line.to_owned()));
                prop_assert_eq!(actual, expected);
                if index >= snapshot.line_count() {
                    break;
                }
            }
        }
    }
}
