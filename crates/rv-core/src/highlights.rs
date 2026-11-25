use std::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HighlightKind {
    Comment,
    String,
    Constant,
    Keyword,
    Type,
    Function,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HighlightSpan {
    pub range: Range<usize>,
    pub kind: HighlightKind,
}

/// Non-overlapping syntax spans in internal buffer byte coordinates.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Highlights(Vec<HighlightSpan>);

impl Highlights {
    pub fn new(mut spans: Vec<HighlightSpan>) -> Option<Self> {
        spans.sort_unstable_by_key(|span| span.range.start);
        if spans.iter().any(|span| span.range.is_empty())
            || spans
                .windows(2)
                .any(|pair| pair[0].range.end > pair[1].range.start)
        {
            return None;
        }
        Some(Self(spans))
    }

    pub fn intersecting(&self, range: Range<usize>) -> Option<HighlightKind> {
        if range.is_empty() {
            return None;
        }
        let index = self.0.partition_point(|span| span.range.end <= range.start);
        self.0
            .get(index)
            .filter(|span| span.range.start < range.end)
            .map(|span| span.kind)
    }
}
