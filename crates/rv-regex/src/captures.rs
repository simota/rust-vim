use crate::Match;
use rv_core::{ByteText, Snapshot};

impl Match {
    /// 置換用に、末尾の仮想改行を含む捕捉も取得する。
    pub fn capture_in_buffer(&self, snapshot: &Snapshot, group: usize) -> Option<ByteText> {
        let range = self.groups.get(group)?.as_ref()?;
        if range.end == snapshot.len_bytes() + 1 && range.start <= snapshot.len_bytes() {
            let mut text = snapshot.text_range(range.start..snapshot.len_bytes())?;
            text.push_text(&ByteText::from("\n"));
            Some(text)
        } else {
            self.capture(snapshot, group)
        }
    }
    /// 重なりを許す走査では、一致の先頭から1文字進める。
    pub fn next_overlapping_start(&self, snapshot: &Snapshot) -> Option<usize> {
        let at = self.range.start;
        let (chunk, offset) = snapshot.chunk_at_byte(at)?;
        chunk[at - offset..]
            .chars()
            .next()
            .map(|character| at + character.len_utf8())
    }

    /// 次の検索を始めるUTF-8境界。行外へ延びるNative終端は次行へ進める。
    pub fn next_start(&self, snapshot: &Snapshot) -> Option<usize> {
        let mut at = self.range.end;
        if let Some(Some(group)) = self.groups.first()
            && group.end < at
        {
            at = group.end;
            let (chunk, offset) = snapshot.chunk_at_byte(at)?;
            return (chunk.as_bytes().get(at - offset) == Some(&b'\n')).then_some(at + 1);
        }
        let (chunk, offset) = snapshot.chunk_at_byte(at)?;
        while !chunk.is_char_boundary(at - offset) {
            at += 1;
        }
        Some(at)
    }

    /// 捕捉byteを取得する。Nativeのliteral高速経路はUTF-8途中で終わる場合がある。
    /// バッファはUTF-8のまま保ち、不完全な捕捉だけをByteTextのraw byteで表す。
    pub fn capture(&self, snapshot: &Snapshot, group: usize) -> Option<ByteText> {
        let range = self.groups.get(group)?.clone()?;
        if let Some(text) = snapshot.text_range(range.clone()) {
            return Some(text);
        }
        if range.start > range.end || range.end > snapshot.len_bytes() {
            return None;
        }
        let (chunk, offset) = snapshot.chunk_at_byte(range.start)?;
        let mut start = range.start - offset;
        while !chunk.is_char_boundary(start) {
            start -= 1;
        }
        let start = start + offset;
        let (chunk, offset) = snapshot.chunk_at_byte(range.end)?;
        let mut end = range.end - offset;
        while !chunk.is_char_boundary(end) {
            end += 1;
        }
        let text = snapshot.text_range(start..end + offset)?;
        fn byte_offset(text: &ByteText, mut at: usize) -> usize {
            let original = at;
            while !text.as_str().is_char_boundary(at) {
                at -= 1;
            }
            text.native_offset(at)
                + if text.raw_byte_at(at).is_some() {
                    (original - at).min(1)
                } else {
                    original - at
                }
        }
        let bytes = text.to_bytes();
        Some(ByteText::from_bytes(
            &bytes[byte_offset(&text, range.start - start)..byte_offset(&text, range.end - start)],
        ))
    }
}
