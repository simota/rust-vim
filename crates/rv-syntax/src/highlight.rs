use crate::{Language, SyntaxParser};
use rv_core::{HighlightKind, HighlightSpan, Highlights, Snapshot};
use std::collections::HashMap;
use std::ops::{ControlFlow, Range};
use tree_sitter::{
    Query, QueryCursor, QueryCursorOptions, QueryCursorState, StreamingIterator, Tree,
};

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
        let mut cursor = QueryCursor::new();
        for viewport in merged {
            let mut layer = Vec::new();
            let mut paint_tree =
                |layer: &mut Vec<_>, language: Language, query, tree, range: &Range<usize>| {
                    paint_captures(
                        layer,
                        &mut cursor,
                        Layer {
                            first_pattern_wins: language.first_pattern_wins(),
                            query,
                            tree,
                            snapshot: &state.snapshot,
                        },
                        range,
                        &cancelled,
                    );
                };
            paint_tree(
                &mut layer,
                self.language,
                &self.query,
                &state.tree,
                &viewport,
            );
            for injected in &state.injections {
                let range = injected.content.start.max(viewport.start)
                    ..injected.content.end.min(viewport.end);
                if range.is_empty() {
                    continue;
                }
                paint(&mut layer, range.clone(), None);
                let query = self.injector.query(injected.language);
                paint_tree(&mut layer, injected.language, query, &injected.tree, &range);
            }
            if cancelled() {
                return None;
            }
            spans.append(&mut layer);
        }
        Highlights::new(spans)
    }
}

struct Layer<'a> {
    first_pattern_wins: bool,
    query: &'a Query,
    tree: &'a Tree,
    snapshot: &'a Snapshot,
}

/// Paint one tree's captures: a node takes the first or the last pattern that
/// captures it, as its grammar orders them, and a node nested in another
/// overrides its parent's kind.
fn paint_captures(
    spans: &mut Vec<HighlightSpan>,
    cursor: &mut QueryCursor,
    layer: Layer<'_>,
    viewport: &Range<usize>,
    cancelled: &impl Fn() -> bool,
) {
    let mut progress = |_: &QueryCursorState| {
        if cancelled() {
            ControlFlow::Break(())
        } else {
            ControlFlow::Continue(())
        }
    };
    cursor.set_byte_range(viewport.clone());
    let options = QueryCursorOptions::new().progress_callback(&mut progress);
    let mut captures = cursor.captures_with_options(
        layer.query,
        layer.tree.root_node(),
        |node: tree_sitter::Node<'_>| chunks(layer.snapshot, node.byte_range()),
        options,
    );
    let mut nodes: Vec<(Range<usize>, HighlightKind)> = Vec::new();
    let mut seen = HashMap::<usize, usize>::new();
    while let Some((matched, index)) = captures.next() {
        let capture = matched.captures()[*index];
        let Some(kind) = highlight_kind(layer.query.capture_names()[capture.index as usize]) else {
            continue;
        };
        let node = capture.node;
        if let Some(&at) = seen.get(&node.id()) {
            if !layer.first_pattern_wins {
                nodes[at].1 = kind;
            }
        } else {
            seen.insert(node.id(), nodes.len());
            nodes.push((node.byte_range(), kind));
        }
    }
    nodes.sort_by_key(|(range, _)| (range.start, std::cmp::Reverse(range.end)));
    for (range, kind) in nodes {
        let range = range.start.max(viewport.start)..range.end.min(viewport.end);
        if !range.is_empty() {
            paint(spans, range, Some(kind));
        }
    }
}

/// Overwrite `range` in sorted, disjoint `spans`; `None` leaves it plain.
fn paint(spans: &mut Vec<HighlightSpan>, range: Range<usize>, kind: Option<HighlightKind>) {
    let first = spans.partition_point(|span| span.range.end <= range.start);
    let last = first + spans[first..].partition_point(|span| span.range.start < range.end);
    let mut replacement = Vec::with_capacity(3);
    if let Some(span) = spans.get(first).filter(|_| first < last)
        && span.range.start < range.start
    {
        replacement.push(HighlightSpan {
            range: span.range.start..range.start,
            kind: span.kind,
        });
    }
    if let Some(kind) = kind {
        replacement.push(HighlightSpan {
            range: range.clone(),
            kind,
        });
    }
    if last > first
        && let Some(span) = spans.get(last - 1)
        && span.range.end > range.end
    {
        replacement.push(HighlightSpan {
            range: range.end..span.range.end,
            kind: span.kind,
        });
    }
    spans.splice(first..last, replacement);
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
    use HighlightKind::*;
    match name {
        "text.title" => return Some(Title),
        "text.literal" => return Some(String),
        "text.uri" | "text.reference" => return Some(Underlined),
        "string.escape" | "string.special" | "punctuation.special" => return Some(Special),
        "string.special.key" => return Some(Property),
        "function.macro" => return Some(PreProc),
        _ => {}
    }
    Some(match name.split('.').next()? {
        "comment" => Comment,
        "string" => String,
        "number" | "float" => Number,
        "boolean" => Boolean,
        "constant" => Constant,
        "keyword" | "charset" | "import" | "keyframes" | "media" | "supports" => Keyword,
        "label" => Label,
        "operator" => Operator,
        "type" | "constructor" | "namespace" => Type,
        "function" => Function,
        "variable" => Identifier,
        "property" => Property,
        "punctuation" | "delimiter" => Delimiter,
        "escape" => Special,
        "attribute" => PreProc,
        "tag" => Tag,
        _ => return None,
    })
}
