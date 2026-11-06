use regex_cursor::Cursor;
use rv_core::Snapshot;
#[derive(Clone)]
pub(super) struct SnapshotCursor<'a> {
    snapshot: &'a Snapshot,
    chunk: &'a str,
    offset: usize,
    final_newline: bool,
}
impl<'a> SnapshotCursor<'a> {
    pub fn new(snapshot: &'a Snapshot, start: usize, final_newline: bool) -> Self {
        let (chunk, offset) = snapshot.chunk_at_byte(start).expect("snapshot start");
        let mut cursor = Self {
            snapshot,
            chunk,
            offset,
            final_newline,
        };
        if final_newline && start == snapshot.len_bytes() {
            cursor.chunk = "\n";
            cursor.offset = start;
        }
        cursor
    }
    fn seek(&mut self, at: usize) {
        let (chunk, offset) = self.snapshot.chunk_at_byte(at).expect("snapshot chunk");
        self.chunk = chunk;
        self.offset = offset;
    }
    pub fn text(&self) -> &str {
        self.chunk
    }
}
impl Cursor for SnapshotCursor<'_> {
    fn chunk(&self) -> &[u8] {
        self.chunk.as_bytes()
    }
    fn advance(&mut self) -> bool {
        let next = self.offset + self.chunk.len();
        if next == self.snapshot.len_bytes() && self.final_newline {
            self.chunk = "\n";
            self.offset = next;
            return true;
        }
        if next >= self.snapshot.len_bytes() {
            return false;
        }
        self.seek(next);
        true
    }
    fn backtrack(&mut self) -> bool {
        if self.offset == 0 {
            return false;
        }
        self.seek(self.offset - 1);
        true
    }
    fn total_bytes(&self) -> Option<usize> {
        Some(self.snapshot.len_bytes() + usize::from(self.final_newline))
    }
    fn offset(&self) -> usize {
        self.offset
    }
}
