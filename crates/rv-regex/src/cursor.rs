use regex_cursor::Cursor;
use rv_core::Snapshot;
pub(super) struct SnapshotCursor<'a> {
    snapshot: &'a Snapshot,
    chunk: &'a [u8],
    offset: usize,
}
impl<'a> SnapshotCursor<'a> {
    pub fn new(snapshot: &'a Snapshot, start: usize) -> Self {
        let (chunk, offset) = snapshot.chunk_at_byte(start).expect("snapshot start");
        Self {
            snapshot,
            chunk: chunk.as_bytes(),
            offset,
        }
    }
    fn seek(&mut self, at: usize) {
        let (chunk, offset) = self.snapshot.chunk_at_byte(at).expect("snapshot chunk");
        self.chunk = chunk.as_bytes();
        self.offset = offset;
    }
}
impl Cursor for SnapshotCursor<'_> {
    fn chunk(&self) -> &[u8] {
        self.chunk
    }
    fn advance(&mut self) -> bool {
        let next = self.offset + self.chunk.len();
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
        Some(self.snapshot.len_bytes())
    }
    fn offset(&self) -> usize {
        self.offset
    }
}
