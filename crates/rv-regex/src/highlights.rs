use crate::{Error, Regex};
use rv_core::Snapshot;
use std::ops::{Range, RangeInclusive};

/// スナップショットのUTF-8バイト位置ごとの描画領域。EOFの仮想1文字も含む。
/// 一致ごとの配列を持たず、100 MBの本文なら約12.5 MBに収まる。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HighlightMap {
    words: Vec<u64>,
    bytes: Range<usize>,
}

impl HighlightMap {
    fn new(bytes: Range<usize>) -> Self {
        Self {
            words: vec![0; bytes.len().div_ceil(64)],
            bytes,
        }
    }

    pub fn contains(&self, byte: usize) -> bool {
        if !self.bytes.contains(&byte) {
            return false;
        }
        let byte = byte - self.bytes.start;
        self.words[byte / 64] & (1 << (byte % 64)) != 0
    }

    /// graphemeの一部が一致していれば、その表示セル全体を塗るための照会。
    pub fn intersects(&self, bytes: Range<usize>) -> bool {
        let start = bytes.start.max(self.bytes.start);
        let end = bytes.end.min(self.bytes.end);
        if start >= end {
            return false;
        }
        let start = start - self.bytes.start;
        let end = end - self.bytes.start;
        let first = start / 64;
        let last = (end - 1) / 64;
        let head = u64::MAX << (start % 64);
        let tail = u64::MAX >> (63 - (end - 1) % 64);
        if first == last {
            self.words[first] & head & tail != 0
        } else {
            self.words[first] & head != 0
                || self.words[last] & tail != 0
                || self.words[first + 1..last].iter().any(|word| *word != 0)
        }
    }

    /// 一致数に依存しないビット集合の大きさ。Vec自身の固定長headerは含まない。
    pub fn storage_bytes(&self) -> usize {
        self.words.len() * std::mem::size_of::<u64>()
    }

    fn paint(&mut self, bytes: Range<usize>) {
        let start = bytes.start.max(self.bytes.start);
        let end = bytes.end.min(self.bytes.end);
        if start >= end {
            return;
        }
        let start = start - self.bytes.start;
        let end = end - self.bytes.start;
        let first = start / 64;
        let last = (end - 1) / 64;
        let head = u64::MAX << (start % 64);
        let tail = u64::MAX >> (63 - (end - 1) % 64);
        if first == last {
            self.words[first] |= head & tail;
        } else {
            self.words[first] |= head;
            self.words[first + 1..last].fill(u64::MAX);
            self.words[last] |= tail;
        }
    }
}

impl Regex {
    /// ワーカー用の全文走査。取消はOk(None)、成功はOk(Some(map))を返す。
    /// 取消とエラーの場合は途中までの描画領域を公開しない。
    ///
    /// 取消は各findの前後に検査する。単一のfind中は中断できず、線形matcherは
    /// 残りの本文の長さ、行単位matcherはbacktrack_limitの制限で終了する。
    pub fn highlights(
        &self,
        snapshot: &Snapshot,
        visual: Option<RangeInclusive<usize>>,
        cancelled: impl FnMut() -> bool,
    ) -> Result<Option<HighlightMap>, Error> {
        self.highlights_with_overlap(snapshot, visual, false, cancelled)
    }

    pub fn highlights_with_overlap(
        &self,
        snapshot: &Snapshot,
        visual: Option<RangeInclusive<usize>>,
        allow_overlap: bool,
        cancelled: impl FnMut() -> bool,
    ) -> Result<Option<HighlightMap>, Error> {
        self.highlights_in_lines(
            snapshot,
            0..snapshot.len_bytes() + 1,
            visual,
            allow_overlap,
            cancelled,
        )
    }

    /// Draw complete visible lines. The range starts at a line boundary and
    /// includes the virtual final newline when the last line is visible.
    pub fn highlights_in_lines(
        &self,
        snapshot: &Snapshot,
        bytes: Range<usize>,
        visual: Option<RangeInclusive<usize>>,
        allow_overlap: bool,
        mut cancelled: impl FnMut() -> bool,
    ) -> Result<Option<HighlightMap>, Error> {
        if cancelled() {
            return Ok(None);
        }
        let end = bytes.end.min(snapshot.len_bytes() + 1);
        let bytes = bytes.start.min(end)..end;
        let mut start = if self.may_match_newline() {
            0
        } else {
            bytes.start
        };
        let mut result = HighlightMap::new(bytes);
        if result.bytes.is_empty() {
            return Ok(Some(result));
        }
        loop {
            if cancelled() {
                return Ok(None);
            }
            let found =
                self.find_with_final_newline(snapshot, start, visual.clone(), true, None)?;
            if cancelled() {
                return Ok(None);
            }
            let Some(found) = found else {
                return Ok(Some(result));
            };
            // 仮想LFの後に実在する行はない。
            if found.range.start >= result.bytes.end {
                return Ok(Some(result));
            }
            if found.range.is_empty() {
                let byte = found.range.start;
                let next = found.next_overlapping_start(snapshot);
                // 行末LFとEOFは、view側で行末の仮想スペースとして描く。
                result.paint(byte..next.unwrap_or(byte + 1));
                let Some(next) = next else {
                    return Ok(Some(result));
                };
                start = next;
            } else {
                let end = found.groups[0].as_ref().expect("whole capture").end;
                result.paint(found.range.start..end.min(snapshot.len_bytes() + 1));
                let next = if allow_overlap {
                    found.next_overlapping_start(snapshot)
                } else {
                    found.next_start(snapshot)
                };
                let Some(next) = next else {
                    return Ok(Some(result));
                };
                start = next;
            }
        }
    }
}
