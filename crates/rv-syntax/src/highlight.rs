use crate::SyntaxParser;
use rv_core::{HighlightKind, HighlightSpan, Highlights, Snapshot};
use std::ops::{ControlFlow, Range};
use tree_sitter::{QueryCursor, QueryCursorOptions, QueryCursorState, StreamingIterator};

impl SyntaxParser {
    /// Query the last completed tree over the visible byte ranges only.
    pub fn highlights(
        &self,
        viewports: &[Range<usize>],
        cancelled: impl Fn() -> bool,
    ) -> Option<Highlights> {
        let state = self.state.as_ref()?;
        if cancelled() {
            return None;
        }
        let limit = state.snapshot.len_bytes();
        let mut ranges: Vec<_> = viewports
            .iter()
            .filter_map(|range| {
                let end = range.end.min(limit);
                (range.start < end).then_some(range.start..end)
            })
            .collect();
        ranges.sort_unstable_by_key(|range| range.start);
        let mut merged: Vec<Range<usize>> = Vec::new();
        for range in ranges {
            if let Some(previous) = merged.last_mut()
                && range.start <= previous.end
            {
                previous.end = previous.end.max(range.end);
            } else {
                merged.push(range);
            }
        }

        let mut spans: Vec<HighlightSpan> = Vec::new();
        let mut query_cursor = QueryCursor::new();
        for viewport in merged {
            let mut progress = |_: &QueryCursorState| {
                if cancelled() {
                    ControlFlow::Break(())
                } else {
                    ControlFlow::Continue(())
                }
            };
            query_cursor.set_byte_range(viewport.clone());
            let options = QueryCursorOptions::new().progress_callback(&mut progress);
            let mut captures = query_cursor.captures_with_options(
                &self.query,
                state.tree.root_node(),
                |node: tree_sitter::Node<'_>| chunks(&state.snapshot, node.byte_range()),
                options,
            );
            while let Some((matched, index)) = captures.next() {
                let capture = matched.captures()[*index];
                let name = self.query.capture_names()[capture.index as usize];
                let Some(kind) = highlight_kind(name) else {
                    continue;
                };
                let mut start = viewport.start.max(capture.node.start_byte());
                let end = viewport.end.min(capture.node.end_byte());
                if let Some(previous) = spans.last() {
                    start = start.max(previous.range.end);
                }
                if start < end {
                    spans.push(HighlightSpan {
                        range: start..end,
                        kind,
                    });
                }
            }
            if cancelled() {
                return None;
            }
        }
        Highlights::new(spans)
    }
}

fn chunks(snapshot: &Snapshot, mut bytes: Range<usize>) -> impl Iterator<Item = &[u8]> {
    std::iter::from_fn(move || {
        if bytes.is_empty() {
            return None;
        }
        let (chunk, offset) = snapshot.chunk_at_byte(bytes.start)?;
        let end = bytes.end.min(offset + chunk.len());
        let text = &chunk.as_bytes()[bytes.start - offset..end - offset];
        bytes.start = end;
        Some(text)
    })
}

fn highlight_kind(name: &str) -> Option<HighlightKind> {
    match name {
        "text.title" => return Some(HighlightKind::Keyword),
        "text.literal" => return Some(HighlightKind::String),
        "text.uri" | "text.reference" => return Some(HighlightKind::Constant),
        _ => {}
    }
    Some(match name.split('.').next()? {
        "comment" => HighlightKind::Comment,
        "string" => HighlightKind::String,
        "constant" => HighlightKind::Constant,
        "keyword" => HighlightKind::Keyword,
        "type" | "constructor" => HighlightKind::Type,
        "function" => HighlightKind::Function,
        _ => return None,
    })
}
